//! Keep Awake (Caffeine) module backed by `systemd-inhibit` / `logind`.

use toomly_platform::power::SleepInhibitor;
use toomly_sdk::notch::NotchAction;
use toomly_sdk::{
    Capability, CommandOutput, ModuleCategory, ModuleContext, ModuleManifest, NotchCard, Result,
    SdkError, ToomlyModule, UiSlot,
};

/// Prevents idle sleep using native Linux `systemd-inhibit`.
#[derive(Debug, Default)]
pub struct KeepAwakeModule {
    inhibitor: Option<SleepInhibitor>,
}

impl ToomlyModule for KeepAwakeModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "keep-awake".to_string(),
            name: "Keep Awake".to_string(),
            summary: "Prevents system sleep and screen idle via native systemd-inhibit".to_string(),
            version: "0.1.0".to_string(),
            category: ModuleCategory::SystemAndAudio,
            ui_slot: UiSlot::ControlCenter,
            icon_name: "preferences-desktop-screensaver-symbolic".to_string(),
            default_enabled: false,
            capabilities: vec![Capability::DBusSystem],
            tick_interval_ms: None,
        }
    }

    fn on_enable(&mut self, _ctx: &ModuleContext) -> Result<()> {
        self.inhibitor = Some(SleepInhibitor::acquire("Toomly Keep Awake active")?);
        Ok(())
    }

    fn on_disable(&mut self) -> Result<()> {
        if let Some(mut lock) = self.inhibitor.take() {
            lock.release();
        }
        Ok(())
    }

    fn handle_command(&mut self, command: &str, _args: &[String]) -> Result<CommandOutput> {
        match command {
            "toggle" => {
                if let Some(mut lock) = self.inhibitor.take() {
                    lock.release();
                    Ok(CommandOutput::text("Keep Awake: OFF"))
                } else {
                    self.inhibitor = Some(SleepInhibitor::acquire("Toomly Keep Awake active")?);
                    Ok(CommandOutput::text("Keep Awake: ON"))
                }
            }
            _ => Err(SdkError::Config(format!(
                "unknown keep-awake command: {command}"
            ))),
        }
    }

    fn notch_card(&self) -> Option<NotchCard> {
        self.inhibitor.as_ref()?;
        Some(NotchCard {
            module_id: "keep-awake".to_string(),
            pill_summary: "Awake".to_string(),
            title: "Keep Awake Active".to_string(),
            subtitle: Some("systemd-inhibit idle:sleep".to_string()),
            icon_name: "preferences-desktop-screensaver-symbolic".to_string(),
            metrics: Vec::new(),
            actions: vec![NotchAction {
                command: "toggle".to_string(),
                icon_name: "system-shutdown-symbolic".to_string(),
                label: "Release Sleep Lock".to_string(),
            }],
        })
    }
}
