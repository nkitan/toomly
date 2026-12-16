//! Native libadwaita Control Center & Command Bar window.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Label, Orientation, SearchEntry};
use libadwaita as adw;
use libadwaita::prelude::*;
use toomly_modules::command_bar::CommandBarModule;
use toomly_modules::ModuleRegistry;
use toomly_sdk::ModuleCategory;

/// Builds the main Toomly Control Center window with integrated Command Bar.
#[must_use]
pub fn build_control_center(
    app: &adw::Application,
    registry: &Rc<RefCell<ModuleRegistry>>,
) -> adw::ApplicationWindow {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Toomly")
        .default_width(680)
        .default_height(740)
        .build();

    let toast_overlay = adw::ToastOverlay::new();
    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&adw::HeaderBar::new());

    let root = GtkBox::new(Orientation::Vertical, 12);
    root.set_margin_top(12);
    root.set_margin_bottom(18);
    root.set_margin_start(18);
    root.set_margin_end(18);

    let (search, cmd_result) = build_command_bar(registry, &toast_overlay);
    let prefs_page = build_preferences_page(registry, &toast_overlay);
    prefs_page.set_vexpand(true);
    root.append(&search);
    root.append(&cmd_result);
    root.append(&prefs_page);

    toolbar_view.set_content(Some(&root));
    toast_overlay.set_child(Some(&toolbar_view));
    window.set_content(Some(&toast_overlay));
    window
}

fn build_command_bar(
    registry: &Rc<RefCell<ModuleRegistry>>,
    toast_overlay: &adw::ToastOverlay,
) -> (SearchEntry, Label) {
    let search = SearchEntry::builder()
        .placeholder_text(
            "Command Bar ('10 km to mi', '24 * 60', '> keep-awake toggle', 'screenshot')…",
        )
        .build();
    let cmd_result = Label::new(None);
    cmd_result.add_css_class("dim-label");
    cmd_result.set_halign(gtk4::Align::Start);

    {
        let cmd_result = cmd_result.clone();
        search.connect_search_changed(move |entry| {
            let query = entry.text();
            if query.trim().is_empty() {
                cmd_result.set_text("");
            } else if query.trim().starts_with('>') {
                cmd_result.set_text("Press Enter to run module command");
            } else if let Some(ans) = CommandBarModule::evaluate_query(&query) {
                cmd_result.set_text(&format!("= {ans}"));
            } else {
                cmd_result
                    .set_text("Press Enter to execute or type a conversion / math expression");
            }
        });
    }

    {
        let reg = Rc::clone(registry);
        let toast_overlay = toast_overlay.clone();
        let cmd_result = cmd_result.clone();
        search.connect_activate(move |entry| {
            let raw = entry.text().trim().to_string();
            if raw.is_empty() {
                return;
            }
            if let Some(cmd_str) = raw.strip_prefix('>') {
                let parts: Vec<String> = cmd_str.split_whitespace().map(str::to_string).collect();
                if parts.len() >= 2 {
                    match reg
                        .borrow_mut()
                        .dispatch_command(&parts[0], &parts[1], &parts[2..])
                    {
                        Ok(out) => {
                            cmd_result.set_text(&out.message);
                            toast_overlay.add_toast(adw::Toast::new(&out.message));
                        }
                        Err(err) => {
                            let msg = format!("Error: {err}");
                            cmd_result.set_text(&msg);
                            toast_overlay.add_toast(adw::Toast::new(&msg));
                        }
                    }
                }
            } else if raw.eq_ignore_ascii_case("screenshot") {
                match reg
                    .borrow_mut()
                    .dispatch_command("command-bar", "screenshot", &[])
                {
                    Ok(out) => toast_overlay.add_toast(adw::Toast::new(&out.message)),
                    Err(err) => toast_overlay.add_toast(adw::Toast::new(&err.to_string())),
                }
            } else if let Some(ans) = CommandBarModule::evaluate_query(&raw) {
                cmd_result.set_text(&format!("= {ans}"));
            }
        });
    }

    (search, cmd_result)
}

fn build_preferences_page(
    registry: &Rc<RefCell<ModuleRegistry>>,
    toast_overlay: &adw::ToastOverlay,
) -> adw::PreferencesPage {
    let prefs_page = adw::PreferencesPage::new();

    let platform_summary = {
        let reg = registry.borrow();
        let p = reg.platform();
        format!(
            "Distro: {}  •  Desktop: {}  •  Session: {:?}",
            p.distro.id(),
            p.desktop.id(),
            p.session
        )
    };

    let env_group = adw::PreferencesGroup::builder()
        .title("Linux Environment")
        .description(&platform_summary)
        .build();
    prefs_page.add(&env_group);

    let mut grouped: BTreeMap<String, Vec<(toomly_sdk::ModuleManifest, bool)>> = BTreeMap::new();
    for (manifest, enabled) in registry.borrow().list() {
        grouped
            .entry(category_order_key(manifest.category).to_string())
            .or_default()
            .push((manifest, enabled));
    }

    for (_key, items) in grouped {
        let Some((first, _)) = items.first() else {
            continue;
        };
        let group = adw::PreferencesGroup::builder()
            .title(gtk4::glib::markup_escape_text(first.category.label()))
            .build();

        for (manifest, enabled) in items {
            let row = adw::SwitchRow::builder()
                .title(gtk4::glib::markup_escape_text(&manifest.name))
                .subtitle(gtk4::glib::markup_escape_text(&manifest.summary))
                .active(enabled)
                .build();

            let reg = Rc::clone(registry);
            let module_id = manifest.id.clone();
            let toast = toast_overlay.clone();
            row.connect_active_notify(move |switch| {
                let mut r = reg.borrow_mut();
                let res = if switch.is_active() {
                    r.enable(&module_id)
                } else {
                    r.disable(&module_id)
                };
                if let Err(err) = res {
                    toast.add_toast(adw::Toast::new(&format!("{module_id}: {err}")));
                }
            });

            group.add(&row);
        }
        prefs_page.add(&group);
    }

    prefs_page
}

const fn category_order_key(cat: ModuleCategory) -> &'static str {
    match cat {
        ModuleCategory::Notch => "01-notch",
        ModuleCategory::WindowsAndDock => "02-windows",
        ModuleCategory::Input => "03-input",
        ModuleCategory::SystemAndAudio => "04-system",
        ModuleCategory::Productivity => "05-productivity",
        ModuleCategory::AiAndForge => "06-ai",
    }
}
