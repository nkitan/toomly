//! Distro-aware package orphan and cache inspector.

use toomly_platform::packages::{CleanerReport, PackageBackend, PacmanAdapter};
use toomly_sdk::notch::NotchAction;
use toomly_sdk::{
    Capability, CommandOutput, ModuleCategory, ModuleContext, ModuleManifest, NotchCard,
    NotchMetric, Result, SdkError, ToomlyModule, UiSlot,
};

/// Inspects reclaimable package cache and orphaned dependencies.
#[derive(Debug, Default)]
pub struct PackageCleanerModule {
    last_report: Option<CleanerReport>,
}

impl ToomlyModule for PackageCleanerModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "package-cleaner".to_string(),
            name: "System & Package Cleaner".to_string(),
            summary: "Inspects orphaned packages and cache size via native package adapters"
                .to_string(),
            version: "0.1.0".to_string(),
            category: ModuleCategory::SystemAndAudio,
            ui_slot: UiSlot::ControlCenter,
            icon_name: "user-trash-symbolic".to_string(),
            default_enabled: false,
            capabilities: vec![Capability::PackageManager],
            tick_interval_ms: None,
        }
    }

    fn on_enable(&mut self, ctx: &ModuleContext) -> Result<()> {
        if ctx.distro_id == "arch" {
            self.last_report = PacmanAdapter.inspect_cleanable().ok();
        }
        Ok(())
    }

    fn on_disable(&mut self) -> Result<()> {
        self.last_report = None;
        Ok(())
    }

    fn handle_command(&mut self, command: &str, _args: &[String]) -> Result<CommandOutput> {
        match command {
            "scan" => {
                let report = PacmanAdapter.inspect_cleanable()?;
                let msg = format!(
                    "{}: {} orphan(s), {} MiB package cache",
                    report.backend, report.orphan_count, report.cache_mib
                );
                self.last_report = Some(report);
                Ok(CommandOutput::text(msg))
            }
            _ => Err(SdkError::Config(format!(
                "unknown cleaner command: {command}"
            ))),
        }
    }

    fn notch_card(&self) -> Option<NotchCard> {
        let report = self.last_report.as_ref()?;
        Some(NotchCard {
            module_id: "package-cleaner".to_string(),
            pill_summary: format!("{} MiB cache", report.cache_mib),
            title: "Package Cleaner".to_string(),
            subtitle: Some(format!("Backend: {}", report.backend)),
            icon_name: "user-trash-symbolic".to_string(),
            metrics: vec![
                NotchMetric {
                    label: "Orphans".to_string(),
                    value: report.orphan_count.to_string(),
                    progress: None,
                },
                NotchMetric {
                    label: "Cache".to_string(),
                    value: format!("{} MiB", report.cache_mib),
                    progress: None,
                },
            ],
            actions: vec![NotchAction {
                command: "scan".to_string(),
                icon_name: "view-refresh-symbolic".to_string(),
                label: "Rescan Packages".to_string(),
            }],
        })
    }
}
