//! Local-first clipboard history and URL tracking parameter sanitizer.

use std::collections::VecDeque;

use toomly_sdk::{
    Capability, CommandOutput, ModuleCategory, ModuleContext, ModuleManifest, Result, SdkError,
    ToomlyModule, UiSlot,
};

const MAX_HISTORY: usize = 50;

const TRACKING_PARAMS: &[&str] = &[
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "utm_term",
    "utm_content",
    "fbclid",
    "gclid",
    "mc_cid",
    "mc_eid",
    "igshid",
];

/// Stores local-only clipboard entries in memory and strips URL tracking parameters.
#[derive(Debug, Default)]
pub struct ClipboardCleanerModule {
    history: VecDeque<String>,
}

impl ClipboardCleanerModule {
    /// Removes common tracking query parameters from a URL string.
    #[must_use]
    pub fn clean_url(input: &str) -> String {
        let Some((base, query)) = input.split_once('?') else {
            return input.to_string();
        };
        let (query_part, fragment) = match query.split_once('#') {
            Some((q, f)) => (q, Some(f)),
            None => (query, None),
        };

        let kept: Vec<&str> = query_part
            .split('&')
            .filter(|pair| {
                let key = pair.split('=').next().unwrap_or("");
                !TRACKING_PARAMS.contains(&key)
            })
            .collect();

        let mut out = String::from(base);
        if !kept.is_empty() {
            out.push('?');
            out.push_str(&kept.join("&"));
        }
        if let Some(frag) = fragment {
            out.push('#');
            out.push_str(frag);
        }
        out
    }

    fn push_entry(&mut self, item: String) {
        if self.history.front().is_some_and(|front| front == &item) {
            return;
        }
        self.history.push_front(item);
        while self.history.len() > MAX_HISTORY {
            self.history.pop_back();
        }
    }
}

impl ToomlyModule for ClipboardCleanerModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "clipboard-cleaner".to_string(),
            name: "Clipboard & Link Cleaner".to_string(),
            summary: "Local-first clipboard history with automatic URL tracking-param removal"
                .to_string(),
            version: "0.1.0".to_string(),
            category: ModuleCategory::Productivity,
            ui_slot: UiSlot::CommandBar,
            icon_name: "edit-paste-symbolic".to_string(),
            default_enabled: true,
            capabilities: vec![Capability::ClipboardLocal],
            tick_interval_ms: None,
        }
    }

    fn on_enable(&mut self, _ctx: &ModuleContext) -> Result<()> {
        Ok(())
    }

    fn on_disable(&mut self) -> Result<()> {
        self.history.clear();
        Ok(())
    }

    fn handle_command(&mut self, command: &str, args: &[String]) -> Result<CommandOutput> {
        match command {
            "clean-url" => {
                let raw = args
                    .first()
                    .ok_or_else(|| SdkError::Config("missing URL argument".into()))?;
                let cleaned = Self::clean_url(raw);
                self.push_entry(cleaned.clone());
                Ok(CommandOutput::text(cleaned))
            }
            "clean-clipboard" => {
                let raw = toomly_platform::clipboard::read_text().ok_or_else(|| {
                    SdkError::SystemHook("clipboard is empty or unavailable".into())
                })?;
                let cleaned = Self::clean_url(raw.trim());
                toomly_platform::clipboard::write_text(&cleaned)?;
                self.push_entry(cleaned.clone());
                Ok(CommandOutput::text(cleaned))
            }
            "push" => {
                let text = args.join(" ");
                self.push_entry(text);
                Ok(CommandOutput::text(format!(
                    "Clipboard history items: {}",
                    self.history.len()
                )))
            }
            "history" => {
                let items: Vec<String> = self.history.iter().cloned().collect();
                Ok(CommandOutput {
                    message: format!("{} entries", items.len()),
                    data: Some(serde_json::json!(items)),
                })
            }
            _ => Err(SdkError::Config(format!(
                "unknown clipboard command: {command}"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ClipboardCleanerModule;

    #[test]
    fn strips_tracking_params_preserving_real_query_and_fragment() {
        let dirty = "https://example.com/post?id=42&utm_source=x&fbclid=abc#section";
        let clean = ClipboardCleanerModule::clean_url(dirty);
        assert_eq!(clean, "https://example.com/post?id=42#section");
    }
}
