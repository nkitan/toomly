//! Opt-in local AI agent activity monitor (strictly privacy-preserving, no PII).

use std::fs;
use std::path::PathBuf;

use toomly_sdk::{
    Capability, CommandOutput, ModuleCategory, ModuleContext, ModuleManifest, NotchCard,
    NotchMetric, Result, SdkError, ToomlyModule, UiSlot,
};

/// Tracks local coding-agent workspace activity without reading prompts or secrets.
#[derive(Debug, Default)]
pub struct AiMonitorModule {
    detected_tools: Vec<String>,
}

impl AiMonitorModule {
    fn probe_local_agents() -> Vec<String> {
        let Some(home) = dirs_home() else {
            return Vec::new();
        };
        let candidates = [
            (".gemini", "Gemini / Antigravity"),
            (".claude", "Claude Code"),
            (".codex", "Codex CLI"),
            (".config/opencode", "OpenCode"),
        ];
        candidates
            .iter()
            .filter(|(rel, _)| home.join(rel).exists())
            .map(|(_, label)| (*label).to_string())
            .collect()
    }
}

fn dirs_home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

impl ToomlyModule for AiMonitorModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "ai-monitor".to_string(),
            name: "AI Agent Monitor".to_string(),
            summary: "Opt-in local indicator for active developer AI tools (no prompt/PII access)"
                .to_string(),
            version: "0.1.0".to_string(),
            category: ModuleCategory::AiAndForge,
            ui_slot: UiSlot::NotchPage,
            icon_name: "applications-science-symbolic".to_string(),
            default_enabled: false,
            capabilities: vec![Capability::LocalAgentTelemetry],
            tick_interval_ms: Some(5000),
        }
    }

    fn on_enable(&mut self, _ctx: &ModuleContext) -> Result<()> {
        self.detected_tools = Self::probe_local_agents();
        Ok(())
    }

    fn on_disable(&mut self) -> Result<()> {
        self.detected_tools.clear();
        Ok(())
    }

    fn on_tick(&mut self, _ctx: &ModuleContext) -> Result<()> {
        self.detected_tools = Self::probe_local_agents();
        Ok(())
    }

    fn handle_command(&mut self, command: &str, _args: &[String]) -> Result<CommandOutput> {
        match command {
            "scan" => {
                self.detected_tools = Self::probe_local_agents();
                let count = self.detected_tools.len();
                let _ = fs::metadata("/proc/self");
                Ok(CommandOutput::text(format!(
                    "Detected {count} local AI tool config(s)"
                )))
            }
            _ => Err(SdkError::Config(format!(
                "unknown ai-monitor command: {command}"
            ))),
        }
    }

    fn notch_card(&self) -> Option<NotchCard> {
        Some(NotchCard {
            module_id: "ai-monitor".to_string(),
            pill_summary: format!("{} AI", self.detected_tools.len()),
            title: "Local AI Agents".to_string(),
            subtitle: Some("Privacy-preserving presence check".to_string()),
            icon_name: "applications-science-symbolic".to_string(),
            metrics: vec![NotchMetric {
                label: "Configured".to_string(),
                value: if self.detected_tools.is_empty() {
                    "None".to_string()
                } else {
                    self.detected_tools.join(", ")
                },
                progress: None,
            }],
            actions: Vec::new(),
        })
    }
}
