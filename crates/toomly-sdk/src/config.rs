//! Per-module configuration store backed by XDG config directories.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Arbitrary key-value configuration scoped to a single module.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModuleConfig {
    /// Whether this module is currently enabled.
    pub enabled: bool,
    /// Typed settings map serialized as TOML/JSON values.
    #[serde(default)]
    pub settings: BTreeMap<String, serde_json::Value>,
}

impl ModuleConfig {
    /// Creates a new configuration with the specified initial enabled state.
    #[must_use]
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            settings: BTreeMap::new(),
        }
    }

    /// Reads a boolean setting or returns `default` if absent/wrong type.
    #[must_use]
    pub fn get_bool(&self, key: &str, default: bool) -> bool {
        self.settings
            .get(key)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(default)
    }

    /// Reads a string setting or returns `default` if absent/wrong type.
    #[must_use]
    pub fn get_str<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.settings
            .get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or(default)
    }

    /// Reads an integer setting or returns `default` if absent/wrong type.
    #[must_use]
    pub fn get_i64(&self, key: &str, default: i64) -> i64 {
        self.settings
            .get(key)
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(default)
    }

    /// Stores a setting value.
    pub fn set(&mut self, key: impl Into<String>, value: serde_json::Value) {
        self.settings.insert(key.into(), value);
    }
}
