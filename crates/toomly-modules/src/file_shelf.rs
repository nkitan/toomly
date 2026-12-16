//! Temporary drag-and-drop File Shelf stored in `$XDG_DATA_HOME/toomly/shelf`.

use std::fs;
use std::path::PathBuf;

use toomly_platform::paths;
use toomly_sdk::{
    Capability, CommandOutput, ModuleCategory, ModuleContext, ModuleManifest, NotchCard,
    NotchMetric, Result, SdkError, ToomlyModule, UiSlot,
};

/// Manages a lightweight staging shelf for parked files and quick templates.
#[derive(Debug, Default)]
pub struct FileShelfModule {
    shelf_path: PathBuf,
}

impl FileShelfModule {
    fn list_files(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(&self.shelf_path) else {
            return Vec::new();
        };
        entries
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .collect()
    }
}

impl ToomlyModule for FileShelfModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest {
            id: "file-shelf".to_string(),
            name: "File Shelf".to_string(),
            summary: "Temporary drag-and-drop tray for parking files and quick templates"
                .to_string(),
            version: "0.1.0".to_string(),
            category: ModuleCategory::Productivity,
            ui_slot: UiSlot::NotchPage,
            icon_name: "folder-drag-accept-symbolic".to_string(),
            default_enabled: true,
            capabilities: vec![Capability::FileShelf],
            tick_interval_ms: None,
        }
    }

    fn on_enable(&mut self, _ctx: &ModuleContext) -> Result<()> {
        self.shelf_path = paths::shelf_dir();
        fs::create_dir_all(&self.shelf_path)
            .map_err(|e| SdkError::SystemHook(format!("failed to create shelf dir: {e}")))?;
        Ok(())
    }

    fn on_disable(&mut self) -> Result<()> {
        Ok(())
    }

    fn handle_command(&mut self, command: &str, args: &[String]) -> Result<CommandOutput> {
        match command {
            "list" => {
                let files = self.list_files();
                Ok(CommandOutput {
                    message: format!("{} parked file(s)", files.len()),
                    data: Some(serde_json::json!(files)),
                })
            }
            "new-note" => {
                let name = args.first().map_or("note.md", String::as_str);
                let safe_name = name.replace(['/', '\\'], "_");
                let target = self.shelf_path.join(safe_name);
                fs::write(&target, "# Quick Note\n\n")
                    .map_err(|e| SdkError::SystemHook(format!("failed to create note: {e}")))?;
                Ok(CommandOutput::text(format!(
                    "Created {}",
                    target.display()
                )))
            }
            _ => Err(SdkError::Config(format!("unknown shelf command: {command}"))),
        }
    }

    fn notch_card(&self) -> Option<NotchCard> {
        let files = self.list_files();
        Some(NotchCard {
            module_id: "file-shelf".to_string(),
            pill_summary: format!("{} shelf", files.len()),
            title: "File Shelf".to_string(),
            subtitle: Some("Drop files here to park them across workspaces".to_string()),
            icon_name: "folder-drag-accept-symbolic".to_string(),
            metrics: vec![NotchMetric {
                label: "Parked".to_string(),
                value: format!("{} items", files.len()),
                progress: None,
            }],
            actions: Vec::new(),
        })
    }
}
