//! Real-time system monitor backed directly by `/proc` and `/sys`.

use toomly_platform::procfs::{ProcSampler, SystemSnapshot};
use toomly_sdk::notch::NotchAction;
use toomly_sdk::{
    Capability, CommandOutput, ModuleCategory, ModuleContext, ModuleManifest, NotchCard,
    NotchMetric, Result, SdkError, ToomlyModule, UiSlot,
};

/// Samples CPU, memory, thermal zones, fan RPM, backlight, and network rates.
#[derive(Debug, Default)]
pub struct SystemVitalsModule {
    sampler: ProcSampler,
    latest: SystemSnapshot,
}

impl ToomlyModule for SystemVitalsModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "system-vitals".to_string(),
            name: "System Vitals".to_string(),
            summary: "Zero-daemon CPU, RAM, thermal, fan, and network telemetry via /proc and /sys"
                .to_string(),
            version: "0.1.0".to_string(),
            category: ModuleCategory::SystemAndAudio,
            ui_slot: UiSlot::NotchPage,
            icon_name: "utilities-system-monitor-symbolic".to_string(),
            default_enabled: true,
            capabilities: vec![Capability::ProcSysFs],
            tick_interval_ms: Some(1500),
        }
    }

    fn on_enable(&mut self, _ctx: &ModuleContext) -> Result<()> {
        self.latest = self.sampler.sample();
        Ok(())
    }

    fn on_disable(&mut self) -> Result<()> {
        self.latest = SystemSnapshot::default();
        Ok(())
    }

    fn on_tick(&mut self, _ctx: &ModuleContext) -> Result<()> {
        self.latest = self.sampler.sample();
        Ok(())
    }

    fn handle_command(&mut self, command: &str, _args: &[String]) -> Result<CommandOutput> {
        match command {
            "sample" => {
                self.latest = self.sampler.sample();
                Ok(CommandOutput::text(format!(
                    "CPU {:.1}% | RAM {}/{} MiB | Net ↓{}/s ↑{}/s",
                    self.latest.cpu_percent,
                    self.latest.mem_used_mib,
                    self.latest.mem_total_mib,
                    format_rate(self.latest.net_rx_bytes_per_sec),
                    format_rate(self.latest.net_tx_bytes_per_sec),
                )))
            }
            _ => Err(SdkError::Config(format!("unknown command: {command}"))),
        }
    }

    fn notch_card(&self) -> Option<NotchCard> {
        let mem_ratio = if self.latest.mem_total_mib > 0 {
            Some((self.latest.mem_used_mib as f64) / (self.latest.mem_total_mib as f64))
        } else {
            None
        };

        let mut metrics = vec![
            NotchMetric {
                label: "CPU".to_string(),
                value: format!("{:.0}%", self.latest.cpu_percent),
                progress: Some((self.latest.cpu_percent / 100.0).clamp(0.0, 1.0)),
            },
            NotchMetric {
                label: "RAM".to_string(),
                value: format!(
                    "{:.1} / {:.1} GiB",
                    (self.latest.mem_used_mib as f64) / 1024.0,
                    (self.latest.mem_total_mib as f64) / 1024.0
                ),
                progress: mem_ratio,
            },
            NotchMetric {
                label: "Net".to_string(),
                value: format!(
                    "↓{}  ↑{}",
                    format_rate(self.latest.net_rx_bytes_per_sec),
                    format_rate(self.latest.net_tx_bytes_per_sec)
                ),
                progress: None,
            },
        ];

        if let Some(temp) = self.latest.max_temp_celsius {
            metrics.push(NotchMetric {
                label: "Temp".to_string(),
                value: format!("{temp:.0}°C"),
                progress: Some((temp / 100.0).clamp(0.0, 1.0)),
            });
        }
        if let Some(rpm) = self.latest.fan_rpm {
            metrics.push(NotchMetric {
                label: "Fan".to_string(),
                value: format!("{rpm} RPM"),
                progress: None,
            });
        }
        if let Some(pct) = self.latest.backlight_percent {
            metrics.push(NotchMetric {
                label: "Display".to_string(),
                value: format!("{pct}%"),
                progress: Some(f64::from(pct) / 100.0),
            });
        }

        Some(NotchCard {
            module_id: "system-vitals".to_string(),
            pill_summary: format!("CPU {:.0}%", self.latest.cpu_percent),
            title: "System Vitals".to_string(),
            subtitle: Some("Direct /proc & /sys telemetry".to_string()),
            icon_name: "utilities-system-monitor-symbolic".to_string(),
            metrics,
            actions: vec![NotchAction {
                command: "sample".to_string(),
                icon_name: "view-refresh-symbolic".to_string(),
                label: "Refresh Vitals".to_string(),
            }],
        })
    }
}

fn format_rate(bytes_per_sec: u64) -> String {
    if bytes_per_sec >= 1024 * 1024 {
        format!("{:.1} MB", bytes_per_sec as f64 / (1024.0 * 1024.0))
    } else if bytes_per_sec >= 1024 {
        format!("{} KB", bytes_per_sec / 1024)
    } else {
        format!("{bytes_per_sec} B")
    }
}
