//! Window tiling, snapping, and GNOME dock behavior hooks.

use toomly_platform::gnome;
use toomly_sdk::{
    Capability, CommandOutput, ModuleCategory, ModuleContext, ModuleManifest, Result, SdkError,
    ToomlyModule, UiSlot,
};

/// Configures GNOME window edge-tiling, maximize behavior, and dock click actions.
#[derive(Debug, Default)]
pub struct WindowDockModule;

impl ToomlyModule for WindowDockModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "window-dock".to_string(),
            name: "Windows & Dock".to_string(),
            summary: "Edge tiling, maximize shortcuts, and dock click behavior on GNOME"
                .to_string(),
            version: "0.1.0".to_string(),
            category: ModuleCategory::WindowsAndDock,
            ui_slot: UiSlot::ControlCenter,
            icon_name: "view-grid-symbolic".to_string(),
            default_enabled: true,
            capabilities: vec![Capability::GSettings],
            tick_interval_ms: None,
        }
    }

    fn on_enable(&mut self, ctx: &ModuleContext) -> Result<()> {
        if ctx.desktop_id == "gnome" {
            let _ = gnome::gsettings_set("org.gnome.mutter", "edge-tiling", "true");
        }
        Ok(())
    }

    fn on_disable(&mut self) -> Result<()> {
        Ok(())
    }

    fn handle_command(&mut self, command: &str, args: &[String]) -> Result<CommandOutput> {
        match command {
            "edge-tiling" => {
                let on = args.first().is_some_and(|a| a == "on" || a == "true");
                gnome::gsettings_set(
                    "org.gnome.mutter",
                    "edge-tiling",
                    if on { "true" } else { "false" },
                )?;
                Ok(CommandOutput::text(format!("Edge tiling: {on}")))
            }
            "dock-minimize" => {
                let on = args.first().is_some_and(|a| a == "on" || a == "true");
                let action = if on {
                    "'minimize-or-previews'"
                } else {
                    "'focus-or-previews'"
                };
                gnome::gsettings_set(
                    "org.gnome.shell.extensions.dash-to-dock",
                    "click-action",
                    action,
                )?;
                Ok(CommandOutput::text(format!("Dock click action: {action}")))
            }
            _ => Err(SdkError::Config(format!(
                "unknown window-dock command: {command}"
            ))),
        }
    }
}
