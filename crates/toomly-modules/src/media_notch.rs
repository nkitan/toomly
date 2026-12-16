//! Live MPRIS2 media playback controls for the Notch Bubble.

use toomly_platform::media::{query_now_playing, send_transport, MediaNowPlaying};
use toomly_sdk::notch::NotchAction;
use toomly_sdk::{
    Capability, CommandOutput, ModuleCategory, ModuleContext, ModuleManifest, NotchCard, Result,
    SdkError, ToomlyModule, UiSlot,
};

/// Displays active MPRIS2 media track info and transport controls.
#[derive(Debug, Default)]
pub struct MediaNotchModule {
    now_playing: Option<MediaNowPlaying>,
}

impl ToomlyModule for MediaNotchModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "media-notch".to_string(),
            name: "Media Notch".to_string(),
            summary: "Live MPRIS2 playback controls and track pill in the Notch Bubble".to_string(),
            version: "0.1.0".to_string(),
            category: ModuleCategory::Notch,
            ui_slot: UiSlot::NotchPage,
            icon_name: "audio-x-generic-symbolic".to_string(),
            default_enabled: true,
            capabilities: vec![Capability::DBusSession],
            tick_interval_ms: Some(2000),
        }
    }

    fn on_enable(&mut self, _ctx: &ModuleContext) -> Result<()> {
        self.now_playing = query_now_playing();
        Ok(())
    }

    fn on_disable(&mut self) -> Result<()> {
        self.now_playing = None;
        Ok(())
    }

    fn on_tick(&mut self, _ctx: &ModuleContext) -> Result<()> {
        self.now_playing = query_now_playing();
        Ok(())
    }

    fn handle_command(&mut self, command: &str, _args: &[String]) -> Result<CommandOutput> {
        match command {
            "play-pause" | "next" | "previous" => {
                send_transport(command)?;
                self.now_playing = query_now_playing();
                Ok(CommandOutput::text(format!("media: {command}")))
            }
            _ => Err(SdkError::Config(format!(
                "unknown media command: {command}"
            ))),
        }
    }

    fn notch_card(&self) -> Option<NotchCard> {
        let info = self.now_playing.as_ref()?;
        if info.status == "Stopped" {
            return None;
        }
        Some(NotchCard {
            module_id: "media-notch".to_string(),
            pill_summary: info.title.clone(),
            title: info.title.clone(),
            subtitle: if info.artist.is_empty() {
                Some(info.player.clone())
            } else {
                Some(format!("{} — {}", info.artist, info.player))
            },
            icon_name: "audio-x-generic-symbolic".to_string(),
            metrics: Vec::new(),
            actions: vec![
                NotchAction {
                    command: "previous".to_string(),
                    icon_name: "media-skip-backward-symbolic".to_string(),
                    label: "Previous Track".to_string(),
                },
                NotchAction {
                    command: "play-pause".to_string(),
                    icon_name: if info.status == "Playing" {
                        "media-playback-pause-symbolic".to_string()
                    } else {
                        "media-playback-start-symbolic".to_string()
                    },
                    label: "Play / Pause".to_string(),
                },
                NotchAction {
                    command: "next".to_string(),
                    icon_name: "media-skip-forward-symbolic".to_string(),
                    label: "Next Track".to_string(),
                },
            ],
        })
    }
}
