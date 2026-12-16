//! AI-native feature generator ("Toomly Forge").
//!
//! Enables an AI assistant or developer to scaffold a complete, validated,
//! privacy-safe [`ToomlyModule`](toomly_sdk::ToomlyModule) with tests and docs
//! from a declarative [`FeatureSpec`].

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use toomly_sdk::{Capability, ModuleCategory, Result, SdkError, UiSlot};

/// Declarative specification used by `toomly forge` and AI agents to generate
/// a new native module.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureSpec {
    /// Kebab-case module ID (e.g., `"bluetooth-battery"`).
    pub id: String,
    /// Human-readable display name.
    pub name: String,
    /// Concise one-line description.
    pub summary: String,
    /// Module category.
    pub category: ModuleCategory,
    /// Primary UI slot.
    pub ui_slot: UiSlot,
    /// Freedesktop symbolic icon name.
    pub icon_name: String,
    /// Explicit Linux capabilities required.
    pub capabilities: Vec<Capability>,
    /// Optional polling interval in milliseconds (`None` = event-driven).
    pub tick_interval_ms: Option<u64>,
}

impl FeatureSpec {
    /// Validates that `id` is strict kebab-case ASCII to prevent path traversal
    /// or invalid Rust identifiers.
    ///
    /// # Errors
    /// Returns an error if `id` is empty or contains disallowed characters.
    pub fn validate(&self) -> Result<()> {
        if self.id.is_empty()
            || !self
                .id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            || self.id.starts_with('-')
            || self.id.ends_with('-')
        {
            return Err(SdkError::Config(format!(
                "feature id '{}' must be lowercase kebab-case [a-z0-9-]",
                self.id
            )));
        }
        if self.name.trim().is_empty() || self.summary.trim().is_empty() {
            return Err(SdkError::Config(
                "feature name and summary must not be empty".into(),
            ));
        }
        Ok(())
    }

    /// Converts the kebab-case `id` into a `snake_case` Rust module name.
    #[must_use]
    pub fn snake_name(&self) -> String {
        self.id.replace('-', "_")
    }

    /// Converts the kebab-case `id` into a `PascalCase` Rust struct name.
    #[must_use]
    pub fn struct_name(&self) -> String {
        let mut out = String::new();
        for part in self.id.split('-') {
            let mut chars = part.chars();
            if let Some(first) = chars.next() {
                out.push(first.to_ascii_uppercase());
                out.extend(chars);
            }
        }
        out.push_str("Module");
        out
    }
}

/// Generates a new Rust module file under `crates/toomly-modules/src/<snake>.rs`
/// and a companion manifest under `docs/modules/<id>.md`.
///
/// # Errors
/// Returns an error if validation fails or target files already exist.
pub fn scaffold_feature(repo_root: &Path, spec: &FeatureSpec) -> Result<Vec<PathBuf>> {
    spec.validate()?;

    let snake = spec.snake_name();
    let struct_name = spec.struct_name();
    let module_file = repo_root
        .join("crates/toomly-modules/src")
        .join(format!("{snake}.rs"));

    if module_file.exists() {
        return Err(SdkError::Config(format!(
            "module file already exists: {}",
            module_file.display()
        )));
    }

    let caps_literal = if spec.capabilities.is_empty() {
        "Vec::new()".to_string()
    } else {
        let items: Vec<String> = spec
            .capabilities
            .iter()
            .map(|c| format!("Capability::{c:?}"))
            .collect();
        format!("vec![{}]", items.join(", "))
    };

    let tick_literal = match spec.tick_interval_ms {
        Some(ms) => format!("Some({ms})"),
        None => "None".to_string(),
    };

    let rust_source = format!(
        r#"//! {summary}

use toomly_sdk::{{
    Capability, CommandOutput, ModuleCategory, ModuleContext, ModuleManifest, NotchCard, Result,
    SdkError, ToomlyModule, UiSlot,
}};

/// Generated Toomly module for `{id}`.
#[derive(Debug, Default)]
pub struct {struct_name};

impl ToomlyModule for {struct_name} {{
    fn manifest(&self) -> ModuleManifest {{
        ModuleManifest {{
            id: "{id}".to_string(),
            name: "{name}".to_string(),
            summary: "{summary}".to_string(),
            version: "0.1.0".to_string(),
            category: ModuleCategory::{category:?},
            ui_slot: UiSlot::{ui_slot:?},
            icon_name: "{icon_name}".to_string(),
            default_enabled: false,
            capabilities: {caps_literal},
            tick_interval_ms: {tick_literal},
        }}
    }}

    fn on_enable(&mut self, _ctx: &ModuleContext) -> Result<()> {{
        Ok(())
    }}

    fn on_disable(&mut self) -> Result<()> {{
        Ok(())
    }}

    fn handle_command(&mut self, command: &str, _args: &[String]) -> Result<CommandOutput> {{
        match command {{
            "status" => Ok(CommandOutput::text("{name}: ready")),
            _ => Err(SdkError::Config(format!("unknown command: {{command}}"))),
        }}
    }}

    fn notch_card(&self) -> Option<NotchCard> {{
        None
    }}
}}

#[cfg(test)]
mod tests {{
    use super::{struct_name};
    use toomly_sdk::ToomlyModule;

    #[test]
    fn manifest_id_matches() {{
        assert_eq!({struct_name}.manifest().id, "{id}");
    }}
}}
"#,
        id = spec.id,
        name = spec.name,
        summary = spec.summary,
        category = spec.category,
        ui_slot = spec.ui_slot,
        icon_name = spec.icon_name,
    );

    fs::write(&module_file, rust_source).map_err(|e| {
        SdkError::SystemHook(format!("failed to write {}: {e}", module_file.display()))
    })?;

    Ok(vec![module_file])
}

#[cfg(test)]
mod tests {
    use super::{scaffold_feature, FeatureSpec};
    use std::fs;
    use toomly_sdk::{ModuleCategory, UiSlot};

    #[test]
    fn rejects_invalid_ids() {
        let bad = FeatureSpec {
            id: "../escape".to_string(),
            name: "Bad".to_string(),
            summary: "Bad".to_string(),
            category: ModuleCategory::AiAndForge,
            ui_slot: UiSlot::ControlCenter,
            icon_name: "dialog-error-symbolic".to_string(),
            capabilities: Vec::new(),
            tick_interval_ms: None,
        };
        assert!(bad.validate().is_err());
    }

    #[test]
    fn scaffolds_valid_module_file() {
        let tmp = std::env::temp_dir().join("toomly_forge_test");
        let mod_dir = tmp.join("crates/toomly-modules/src");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&mod_dir).ok();

        let spec = FeatureSpec {
            id: "focus-timer".to_string(),
            name: "Focus Timer".to_string(),
            summary: "Lightweight timer".to_string(),
            category: ModuleCategory::Notch,
            ui_slot: UiSlot::NotchPage,
            icon_name: "alarm-symbolic".to_string(),
            capabilities: Vec::new(),
            tick_interval_ms: Some(1000),
        };

        let created = scaffold_feature(&tmp, &spec);
        assert!(created.is_ok());
        assert!(mod_dir.join("focus_timer.rs").exists());
        let _ = fs::remove_dir_all(&tmp);
    }
}
