//! Mouse, touchpad, and keyboard ergonomics via native Linux/GNOME hooks.

use std::collections::BTreeMap;

use toomly_platform::gnome;
use toomly_sdk::{
    Capability, CommandOutput, ModuleCategory, ModuleContext, ModuleManifest, Result, SdkError,
    ToomlyModule, UiSlot,
};

/// Tunes mouse scroll direction, pointer acceleration, focus-follows-mouse,
/// touchpad middle-click, and local text snippet expansion.
#[derive(Debug, Default)]
pub struct InputTunerModule {
    snippets: BTreeMap<String, String>,
}

impl ToomlyModule for InputTunerModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "input-tuner".to_string(),
            name: "Input & Mouse Tuner".to_string(),
            summary: "Invert mouse scroll, disable accel, focus-follows-mouse, and text snippets"
                .to_string(),
            version: "0.1.0".to_string(),
            category: ModuleCategory::Input,
            ui_slot: UiSlot::ControlCenter,
            icon_name: "input-mouse-symbolic".to_string(),
            default_enabled: false,
            capabilities: vec![Capability::GSettings, Capability::InputTuning],
            tick_interval_ms: None,
        }
    }

    fn on_enable(&mut self, ctx: &ModuleContext) -> Result<()> {
        if ctx.desktop_id == "gnome" {
            if ctx.config.get_bool("invert_mouse_scroll", false) {
                gnome::set_mouse_natural_scroll(true)?;
            }
            if ctx.config.get_bool("disable_mouse_accel", false) {
                gnome::set_mouse_accel_disabled(true)?;
            }
            if ctx.config.get_bool("focus_follows_mouse", false) {
                gnome::set_focus_follows_mouse(true)?;
            }
            if ctx.config.get_bool("touchpad_middle_click", false) {
                gnome::set_touchpad_middle_click(true)?;
            }
        }
        Ok(())
    }

    fn on_disable(&mut self) -> Result<()> {
        Ok(())
    }

    fn handle_command(&mut self, command: &str, args: &[String]) -> Result<CommandOutput> {
        match command {
            "invert-scroll" => {
                let on = args.first().is_some_and(|a| a == "on" || a == "true");
                gnome::set_mouse_natural_scroll(on)?;
                Ok(CommandOutput::text(format!("Mouse natural scroll: {on}")))
            }
            "disable-accel" => {
                let on = args.first().is_some_and(|a| a == "on" || a == "true");
                gnome::set_mouse_accel_disabled(on)?;
                Ok(CommandOutput::text(format!("Mouse accel disabled: {on}")))
            }
            "focus-follows-mouse" => {
                let on = args.first().is_some_and(|a| a == "on" || a == "true");
                gnome::set_focus_follows_mouse(on)?;
                Ok(CommandOutput::text(format!("Focus follows mouse: {on}")))
            }
            "middle-click" => {
                let on = args.first().is_some_and(|a| a == "on" || a == "true");
                gnome::set_touchpad_middle_click(on)?;
                Ok(CommandOutput::text(format!("Touchpad middle-click: {on}")))
            }
            "add-snippet" => {
                let trigger = args
                    .first()
                    .ok_or_else(|| SdkError::Config("missing snippet trigger".into()))?;
                let expansion = args
                    .get(1)
                    .ok_or_else(|| SdkError::Config("missing snippet expansion".into()))?;
                self.snippets.insert(trigger.clone(), expansion.clone());
                Ok(CommandOutput::text(format!("Saved snippet '{trigger}'")))
            }
            "expand" => {
                let trigger = args
                    .first()
                    .ok_or_else(|| SdkError::Config("missing snippet trigger".into()))?;
                let expanded = self
                    .snippets
                    .get(trigger)
                    .cloned()
                    .ok_or_else(|| SdkError::Config(format!("unknown snippet: {trigger}")))?;
                Ok(CommandOutput::text(expanded))
            }
            _ => Err(SdkError::Config(format!(
                "unknown input command: {command}"
            ))),
        }
    }
}
