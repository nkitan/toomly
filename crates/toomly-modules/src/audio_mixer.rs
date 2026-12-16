//! Per-application PipeWire / PulseAudio volume mixer.

use toomly_platform::audio::{list_app_streams, set_app_volume, AppAudioStream};
use toomly_sdk::{
    Capability, CommandOutput, ModuleCategory, ModuleContext, ModuleManifest, NotchCard,
    NotchMetric, Result, SdkError, ToomlyModule, UiSlot,
};

/// Exposes per-application audio volume controls without an external mixer daemon.
#[derive(Debug, Default)]
pub struct AudioMixerModule {
    streams: Vec<AppAudioStream>,
}

impl ToomlyModule for AudioMixerModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "audio-mixer".to_string(),
            name: "Per-App Audio Mixer".to_string(),
            summary: "PipeWire/PulseAudio per-application volume control and routing".to_string(),
            version: "0.1.0".to_string(),
            category: ModuleCategory::SystemAndAudio,
            ui_slot: UiSlot::ControlCenter,
            icon_name: "audio-volume-high-symbolic".to_string(),
            default_enabled: false,
            capabilities: vec![Capability::AudioControl],
            tick_interval_ms: Some(3000),
        }
    }

    fn on_enable(&mut self, _ctx: &ModuleContext) -> Result<()> {
        self.streams = list_app_streams().unwrap_or_default();
        Ok(())
    }

    fn on_disable(&mut self) -> Result<()> {
        self.streams.clear();
        Ok(())
    }

    fn on_tick(&mut self, _ctx: &ModuleContext) -> Result<()> {
        if let Ok(streams) = list_app_streams() {
            self.streams = streams;
        }
        Ok(())
    }

    fn handle_command(&mut self, command: &str, args: &[String]) -> Result<CommandOutput> {
        match command {
            "list" => {
                self.streams = list_app_streams()?;
                let names: Vec<String> = self
                    .streams
                    .iter()
                    .map(|s| format!("#{}: {} ({}%)", s.id, s.app_name, s.volume_percent))
                    .collect();
                Ok(CommandOutput::text(if names.is_empty() {
                    "No active app audio streams".to_string()
                } else {
                    names.join(", ")
                }))
            }
            "set-volume" => {
                let id: u32 = args
                    .first()
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| SdkError::Config("missing stream id".into()))?;
                let pct: u32 = args
                    .get(1)
                    .and_then(|s| s.parse().ok())
                    .ok_or_else(|| SdkError::Config("missing volume percent".into()))?;
                set_app_volume(id, pct)?;
                Ok(CommandOutput::text(format!("Set stream #{id} to {pct}%")))
            }
            _ => Err(SdkError::Config(format!(
                "unknown audio command: {command}"
            ))),
        }
    }

    fn notch_card(&self) -> Option<NotchCard> {
        if self.streams.is_empty() {
            return None;
        }
        let metrics = self
            .streams
            .iter()
            .take(3)
            .map(|s| NotchMetric {
                label: s.app_name.clone(),
                value: if s.muted {
                    "Muted".to_string()
                } else {
                    format!("{}%", s.volume_percent)
                },
                progress: Some((f64::from(s.volume_percent) / 100.0).clamp(0.0, 1.0)),
            })
            .collect();

        Some(NotchCard {
            module_id: "audio-mixer".to_string(),
            pill_summary: format!("{} audio apps", self.streams.len()),
            title: "Per-App Audio".to_string(),
            subtitle: Some("PipeWire / PulseAudio streams".to_string()),
            icon_name: "audio-volume-high-symbolic".to_string(),
            metrics,
            actions: Vec::new(),
        })
    }
}
