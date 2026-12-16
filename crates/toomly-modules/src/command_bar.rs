//! Command Bar evaluator supporting unit conversions, arithmetic, and quick actions.

use toomly_platform::capture;
use toomly_sdk::{
    CommandOutput, ModuleCategory, ModuleContext, ModuleManifest, Result, SdkError, ToomlyModule,
    UiSlot,
};

/// Fast local Command Bar backend (no background daemon required).
#[derive(Debug, Default)]
pub struct CommandBarModule;

impl CommandBarModule {
    /// Evaluates unit conversions (e.g., `"10 km to mi"`) or basic arithmetic (`"24 * 60"`).
    #[must_use]
    pub fn evaluate_query(query: &str) -> Option<String> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return None;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() == 4 && parts[2].eq_ignore_ascii_case("to") {
            let val: f64 = parts[0].parse().ok()?;
            let from = parts[1].to_ascii_lowercase();
            let to = parts[3].to_ascii_lowercase();
            return convert_units(val, &from, &to);
        }
        eval_arithmetic(trimmed).map(|v| {
            if (v.fract()).abs() < 1e-9 {
                format!("{v:.0}")
            } else {
                format!("{v:.4}")
                    .trim_end_matches('0')
                    .trim_end_matches('.')
                    .to_string()
            }
        })
    }
}

fn eval_arithmetic(expr: &str) -> Option<f64> {
    let tokens: Vec<&str> = expr.split_whitespace().collect();
    if tokens.len() == 3 {
        let a: f64 = tokens[0].parse().ok()?;
        let b: f64 = tokens[2].parse().ok()?;
        return match tokens[1] {
            "+" => Some(a + b),
            "-" => Some(a - b),
            "*" | "x" => Some(a * b),
            "/" if b != 0.0 => Some(a / b),
            "%" if b != 0.0 => Some(a % b),
            _ => None,
        };
    }
    None
}

fn convert_units(val: f64, from: &str, to: &str) -> Option<String> {
    match (from, to) {
        ("km", "mi") => Some(format!("{:.3} mi", val * 0.621_371)),
        ("mi", "km") => Some(format!("{:.3} km", val * 1.609_344)),
        ("c", "f") => Some(format!("{:.1} °F", val * 9.0 / 5.0 + 32.0)),
        ("f", "c") => Some(format!("{:.1} °C", (val - 32.0) * 5.0 / 9.0)),
        ("gib", "mib") => Some(format!("{:.0} MiB", val * 1024.0)),
        ("mib", "gib") => Some(format!("{:.2} GiB", val / 1024.0)),
        ("kg", "lb") => Some(format!("{:.2} lb", val * 2.204_623)),
        ("lb", "kg") => Some(format!("{:.2} kg", val / 2.204_623)),
        _ => None,
    }
}

impl ToomlyModule for CommandBarModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "command-bar".to_string(),
            name: "Command Bar".to_string(),
            summary: "Instant launcher, calculator, unit converter, and screenshot trigger"
                .to_string(),
            version: "0.1.0".to_string(),
            category: ModuleCategory::Productivity,
            ui_slot: UiSlot::CommandBar,
            icon_name: "system-search-symbolic".to_string(),
            default_enabled: true,
            capabilities: Vec::new(),
            tick_interval_ms: None,
        }
    }

    fn on_enable(&mut self, _ctx: &ModuleContext) -> Result<()> {
        Ok(())
    }

    fn on_disable(&mut self) -> Result<()> {
        Ok(())
    }

    fn handle_command(&mut self, command: &str, args: &[String]) -> Result<CommandOutput> {
        match command {
            "eval" => {
                let query = args.join(" ");
                let answer = Self::evaluate_query(&query)
                    .unwrap_or_else(|| format!("No built-in conversion for '{query}'"));
                Ok(CommandOutput::text(answer))
            }
            "screenshot" => {
                let msg = capture::take_screenshot_interactive()?;
                Ok(CommandOutput::text(msg))
            }
            _ => Err(SdkError::Config(format!(
                "unknown command-bar action: {command}"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CommandBarModule;

    #[test]
    fn converts_temperature_distance_and_math() {
        assert_eq!(
            CommandBarModule::evaluate_query("100 c to f").as_deref(),
            Some("212.0 °F")
        );
        assert_eq!(
            CommandBarModule::evaluate_query("10 km to mi").as_deref(),
            Some("6.214 mi")
        );
        assert_eq!(
            CommandBarModule::evaluate_query("24 * 60").as_deref(),
            Some("1440")
        );
    }
}
