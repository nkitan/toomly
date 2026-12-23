//! Native libadwaita NavigationSplitView Control Center & Command Bar.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, Image, Label, ListBox, Orientation, SearchEntry, Switch};
use libadwaita as adw;
use libadwaita::prelude::*;
use toomly_modules::command_bar::CommandBarModule;
use toomly_modules::ModuleRegistry;
use toomly_sdk::{ModuleCategory, ModuleManifest};

/// Builds the main Toomly Control Center window with sidebar navigation and Command Bar.
#[must_use]
pub fn build_control_center(
    app: &adw::Application,
    registry: &Rc<RefCell<ModuleRegistry>>,
) -> adw::ApplicationWindow {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Toomly")
        .default_width(860)
        .default_height(640)
        .build();

    let toast_overlay = adw::ToastOverlay::new();
    let split = adw::NavigationSplitView::new();

    let content_stack = gtk4::Stack::builder()
        .transition_type(gtk4::StackTransitionType::Crossfade)
        .transition_duration(160)
        .build();

    // Build pages for "all" and each category
    let pages = build_category_pages(registry, &toast_overlay);
    for (key, page) in &pages {
        content_stack.add_named(page, Some(key));
    }

    // Sidebar
    let sidebar_toolbar = adw::ToolbarView::new();
    sidebar_toolbar.add_top_bar(&adw::HeaderBar::new());
    let sidebar_list = ListBox::new();
    sidebar_list.add_css_class("navigation-sidebar");

    let nav_items: Vec<(&str, &str, &str)> = vec![
        ("all", "All Modules", "view-grid-symbolic"),
        ("01-notch", "Notch & HUD", "sparkles-symbolic"),
        ("02-windows", "Windows & Dock", "focus-windows-symbolic"),
        ("03-input", "Mouse & Keyboard", "input-mouse-symbolic"),
        (
            "04-system",
            "System & Audio",
            "utilities-system-monitor-symbolic",
        ),
        (
            "05-productivity",
            "Clipboard & Shelf",
            "edit-paste-symbolic",
        ),
        ("06-ai", "AI & Forge", "applications-science-symbolic"),
    ];

    for (key, label, icon_name) in &nav_items {
        let row = adw::ActionRow::builder()
            .title(glib::markup_escape_text(label))
            .build();
        row.add_prefix(&Image::from_icon_name(icon_name));
        row.set_widget_name(key);
        sidebar_list.append(&row);
    }

    if let Some(first_row) = sidebar_list.row_at_index(0) {
        sidebar_list.select_row(Some(&first_row));
    }

    {
        let stack = content_stack.clone();
        sidebar_list.connect_row_selected(move |_, row| {
            if let Some(row) = row {
                let key = row.widget_name();
                stack.set_visible_child_name(&key);
            }
        });
    }

    sidebar_toolbar.set_content(Some(&sidebar_list));
    let sidebar_page = adw::NavigationPage::builder()
        .title("Toomly")
        .child(&sidebar_toolbar)
        .build();

    // Right Content Pane
    let content_toolbar = adw::ToolbarView::new();
    content_toolbar.add_top_bar(&adw::HeaderBar::new());

    let right_box = GtkBox::new(Orientation::Vertical, 10);
    right_box.set_margin_top(10);
    right_box.set_margin_bottom(12);
    right_box.set_margin_start(16);
    right_box.set_margin_end(16);

    let (search, cmd_result) = build_command_bar(registry, &toast_overlay);
    content_stack.set_vexpand(true);

    right_box.append(&search);
    right_box.append(&cmd_result);
    right_box.append(&content_stack);

    content_toolbar.set_content(Some(&right_box));
    let content_page = adw::NavigationPage::builder()
        .title("Modules")
        .child(&content_toolbar)
        .build();

    split.set_sidebar(Some(&sidebar_page));
    split.set_content(Some(&content_page));

    toast_overlay.set_child(Some(&split));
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
    cmd_result.set_halign(Align::Start);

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

fn build_category_pages(
    registry: &Rc<RefCell<ModuleRegistry>>,
    toast_overlay: &adw::ToastOverlay,
) -> Vec<(String, adw::PreferencesPage)> {
    let mut grouped: BTreeMap<String, Vec<(ModuleManifest, bool)>> = BTreeMap::new();
    for (manifest, enabled) in registry.borrow().list() {
        grouped
            .entry(category_order_key(manifest.category).to_string())
            .or_default()
            .push((manifest, enabled));
    }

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

    let mut result = Vec::new();

    // "all" page
    let all_page = adw::PreferencesPage::new();
    let env_group = adw::PreferencesGroup::builder()
        .title("Linux Environment")
        .description(glib::markup_escape_text(&platform_summary))
        .build();
    all_page.add(&env_group);

    for items in grouped.values() {
        if let Some((first, _)) = items.first() {
            let group = adw::PreferencesGroup::builder()
                .title(glib::markup_escape_text(first.category.label()))
                .build();
            for (manifest, enabled) in items {
                group.add(&build_module_row(
                    registry,
                    toast_overlay,
                    manifest,
                    *enabled,
                ));
            }
            all_page.add(&group);
        }
    }
    result.push(("all".to_string(), all_page));

    // Individual category pages
    for (key, items) in grouped {
        let page = adw::PreferencesPage::new();
        if let Some((first, _)) = items.first() {
            let group = adw::PreferencesGroup::builder()
                .title(glib::markup_escape_text(first.category.label()))
                .build();
            for (manifest, enabled) in &items {
                group.add(&build_module_row(
                    registry,
                    toast_overlay,
                    manifest,
                    *enabled,
                ));
            }
            page.add(&group);
        }
        result.push((key, page));
    }

    result
}

fn build_module_row(
    registry: &Rc<RefCell<ModuleRegistry>>,
    toast_overlay: &adw::ToastOverlay,
    manifest: &ModuleManifest,
    enabled: bool,
) -> adw::ActionRow {
    let row = adw::ActionRow::builder()
        .title(glib::markup_escape_text(&manifest.name))
        .subtitle(glib::markup_escape_text(&manifest.summary))
        .build();
    row.add_prefix(&Image::from_icon_name(&manifest.icon_name));

    if let Some((cmd, label)) = quick_action_for(&manifest.id) {
        let btn = Button::with_label(label);
        btn.add_css_class("flat");
        btn.set_valign(Align::Center);
        let reg = Rc::clone(registry);
        let id = manifest.id.clone();
        let toast = toast_overlay.clone();
        btn.connect_clicked(
            move |_| match reg.borrow_mut().dispatch_command(&id, cmd, &[]) {
                Ok(out) => toast.add_toast(adw::Toast::new(&out.message)),
                Err(err) => toast.add_toast(adw::Toast::new(&err.to_string())),
            },
        );
        row.add_suffix(&btn);
    }

    let switch = Switch::builder()
        .active(enabled)
        .valign(Align::Center)
        .build();
    let reg = Rc::clone(registry);
    let id = manifest.id.clone();
    let toast = toast_overlay.clone();
    switch.connect_state_set(move |_, active| {
        let mut r = reg.borrow_mut();
        let res = if active {
            r.enable(&id)
        } else {
            r.disable(&id)
        };
        if let Err(err) = res {
            toast.add_toast(adw::Toast::new(&format!("{id}: {err}")));
        }
        glib::Propagation::Proceed
    });
    row.add_suffix(&switch);

    row
}

fn quick_action_for(id: &str) -> Option<(&'static str, &'static str)> {
    match id {
        "system-vitals" => Some(("sample", "Sample")),
        "package-cleaner" | "ai-monitor" => Some(("scan", "Scan")),
        "keep-awake" => Some(("toggle", "Toggle")),
        "clipboard-cleaner" => Some(("clean-clipboard", "Clean URL")),
        "file-shelf" => Some(("new-note", "New Note")),
        _ => None,
    }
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
