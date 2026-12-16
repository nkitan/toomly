//! Central module lifecycle registry and XDG config persistence.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use toomly_platform::{paths, PlatformInfo};
use toomly_sdk::{
    CommandOutput, ModuleConfig, ModuleContext, ModuleManifest, NotchCard, Result, SdkError,
    ToomlyModule,
};

use crate::{
    ai_monitor::AiMonitorModule, audio_mixer::AudioMixerModule,
    clipboard_cleaner::ClipboardCleanerModule, command_bar::CommandBarModule,
    file_shelf::FileShelfModule, input_tuner::InputTunerModule, keep_awake::KeepAwakeModule,
    media_notch::MediaNotchModule, package_cleaner::PackageCleanerModule,
    system_vitals::SystemVitalsModule, window_dock::WindowDockModule,
};

/// Persisted TOML configuration for all modules.
#[derive(Debug, Default, Serialize, Deserialize)]
struct PersistedConfig {
    #[serde(default)]
    modules: BTreeMap<String, ModuleConfig>,
}

struct RegisteredModule {
    module: Box<dyn ToomlyModule>,
    config: ModuleConfig,
    last_tick: Option<Instant>,
}

/// Manages all registered Toomly modules, enforcing zero-overhead when disabled.
pub struct ModuleRegistry {
    platform: PlatformInfo,
    config_path: PathBuf,
    entries: BTreeMap<String, RegisteredModule>,
}

impl ModuleRegistry {
    /// Creates a registry pre-populated with all built-in modules, loads XDG
    /// config, and initializes all initially-enabled modules.
    #[must_use]
    pub fn with_builtins() -> Self {
        let platform = PlatformInfo::detect();
        let config_path = paths::config_file();
        let mut registry = Self {
            platform,
            config_path,
            entries: BTreeMap::new(),
        };

        let builtins: Vec<Box<dyn ToomlyModule>> = vec![
            Box::new(SystemVitalsModule::default()),
            Box::new(MediaNotchModule::default()),
            Box::new(AudioMixerModule::default()),
            Box::new(KeepAwakeModule::default()),
            Box::new(InputTunerModule::default()),
            Box::new(WindowDockModule::default()),
            Box::new(ClipboardCleanerModule::default()),
            Box::new(FileShelfModule::default()),
            Box::new(CommandBarModule::default()),
            Box::new(PackageCleanerModule::default()),
            Box::new(AiMonitorModule::default()),
        ];

        for module in builtins {
            registry.register(module);
        }
        registry.load_config();
        registry.init_enabled();
        registry
    }

    /// Registers a module using its manifest's `default_enabled` state.
    pub fn register(&mut self, module: Box<dyn ToomlyModule>) {
        let manifest = module.manifest();
        let config = ModuleConfig::new(manifest.default_enabled);
        self.entries.insert(
            manifest.id,
            RegisteredModule {
                module,
                config,
                last_tick: None,
            },
        );
    }

    /// Returns metadata and current enabled state for all modules.
    #[must_use]
    pub fn list(&self) -> Vec<(ModuleManifest, bool)> {
        self.entries
            .values()
            .map(|entry| (entry.module.manifest(), entry.config.enabled))
            .collect()
    }

    /// Enables a module by ID and runs its `on_enable` hook.
    ///
    /// # Errors
    /// Returns an error if the module ID is unknown or `on_enable` fails.
    pub fn enable(&mut self, id: &str) -> Result<()> {
        let ctx = self.context_for(id)?;
        let entry = self
            .entries
            .get_mut(id)
            .ok_or_else(|| SdkError::ModuleNotFound(id.to_string()))?;
        entry.config.enabled = true;
        entry.last_tick = Some(Instant::now());
        entry.module.on_enable(&ctx)?;
        self.save_config();
        Ok(())
    }

    /// Disables a module by ID and runs its `on_disable` hook.
    ///
    /// # Errors
    /// Returns an error if the module ID is unknown or `on_disable` fails.
    pub fn disable(&mut self, id: &str) -> Result<()> {
        let entry = self
            .entries
            .get_mut(id)
            .ok_or_else(|| SdkError::ModuleNotFound(id.to_string()))?;
        entry.config.enabled = false;
        entry.last_tick = None;
        entry.module.on_disable()?;
        self.save_config();
        Ok(())
    }

    /// Ticks only enabled modules whose `tick_interval_ms` has elapsed.
    pub fn tick_enabled(&mut self) {
        let now = Instant::now();
        let due_ids: Vec<String> = self
            .entries
            .iter()
            .filter_map(|(id, entry)| {
                if !entry.config.enabled {
                    return None;
                }
                let interval_ms = entry.module.manifest().tick_interval_ms?;
                let elapsed_ok = entry
                    .last_tick
                    .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(interval_ms));
                elapsed_ok.then(|| id.clone())
            })
            .collect();

        for id in due_ids {
            if let Ok(ctx) = self.context_for(&id) {
                if let Some(entry) = self.entries.get_mut(&id) {
                    entry.last_tick = Some(now);
                    if let Err(err) = entry.module.on_tick(&ctx) {
                        tracing::warn!(module = %id, error = %err, "module tick failed");
                    }
                }
            }
        }
    }

    /// Dispatches a command to a specific module.
    ///
    /// # Errors
    /// Returns an error if the module is missing or rejects the command.
    pub fn dispatch_command(
        &mut self,
        id: &str,
        command: &str,
        args: &[String],
    ) -> Result<CommandOutput> {
        let entry = self
            .entries
            .get_mut(id)
            .ok_or_else(|| SdkError::ModuleNotFound(id.to_string()))?;
        entry.module.handle_command(command, args)
    }

    /// Collects live Notch Bubble cards from all enabled modules.
    #[must_use]
    pub fn notch_cards(&self) -> Vec<NotchCard> {
        self.entries
            .values()
            .filter(|e| e.config.enabled)
            .filter_map(|e| e.module.notch_card())
            .collect()
    }

    /// Returns detected platform information.
    #[must_use]
    pub fn platform(&self) -> &PlatformInfo {
        &self.platform
    }

    fn init_enabled(&mut self) {
        let enabled_ids: Vec<String> = self
            .entries
            .iter()
            .filter(|(_, e)| e.config.enabled)
            .map(|(id, _)| id.clone())
            .collect();

        for id in enabled_ids {
            if let Ok(ctx) = self.context_for(&id) {
                if let Some(entry) = self.entries.get_mut(&id) {
                    if let Err(err) = entry.module.on_enable(&ctx) {
                        tracing::warn!(module = %id, error = %err, "startup on_enable failed");
                    } else {
                        entry.last_tick = Some(Instant::now());
                    }
                }
            }
        }
    }

    fn context_for(&self, id: &str) -> Result<ModuleContext> {
        let entry = self
            .entries
            .get(id)
            .ok_or_else(|| SdkError::ModuleNotFound(id.to_string()))?;
        Ok(ModuleContext {
            config: entry.config.clone(),
            distro_id: self.platform.distro.id().to_string(),
            desktop_id: self.platform.desktop.id().to_string(),
        })
    }

    fn load_config(&mut self) {
        let Ok(raw) = fs::read_to_string(&self.config_path) else {
            return;
        };
        let Ok(parsed) = toml::from_str::<PersistedConfig>(&raw) else {
            return;
        };
        for (id, cfg) in parsed.modules {
            if let Some(entry) = self.entries.get_mut(&id) {
                entry.config = cfg;
            }
        }
    }

    fn save_config(&self) {
        let mut persisted = PersistedConfig::default();
        for (id, entry) in &self.entries {
            persisted.modules.insert(id.clone(), entry.config.clone());
        }
        if let Some(parent) = self.config_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(serialized) = toml::to_string_pretty(&persisted) {
            let _ = fs::write(&self.config_path, serialized);
        }
    }
}
