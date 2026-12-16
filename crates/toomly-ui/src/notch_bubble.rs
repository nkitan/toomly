//! Top-center interactive Notch Bubble using `gtk4-layer-shell` with fallback.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, Image, Label, Orientation, ProgressBar, Revealer,
    RevealerTransitionType,
};
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use libadwaita as adw;
use toomly_modules::ModuleRegistry;
use toomly_sdk::NotchCard;

/// Builds the top-center Notch Bubble window.
///
/// Uses `gtk4-layer-shell` (`Layer::Overlay`, anchored `Edge::Top`) on Wayland
/// compositors that support `wlr-layer-shell`, and gracefully falls back to a
/// sleek floating top-center window on GNOME/Mutter or X11.
#[must_use]
pub fn build_notch_window(
    app: &adw::Application,
    registry: Rc<RefCell<ModuleRegistry>>,
) -> gtk4::ApplicationWindow {
    let window = gtk4::ApplicationWindow::builder()
        .application(app)
        .title("Toomly Notch")
        .decorated(false)
        .resizable(false)
        .build();

    window.add_css_class("toomly-notch-window");

    let is_wayland =
        gtk4::gdk::Display::default().is_some_and(|d| d.type_().name() == "GdkWaylandDisplay");
    if is_wayland && gtk4_layer_shell::is_supported() {
        window.init_layer_shell();
        window.set_layer(Layer::Overlay);
        window.set_anchor(Edge::Top, true);
        window.set_margin(Edge::Top, 8);
        window.set_namespace("toomly-notch");
    }

    let root = GtkBox::new(Orientation::Vertical, 6);
    root.add_css_class("toomly-notch-pill");
    root.set_halign(Align::Center);

    let header_row = GtkBox::new(Orientation::Horizontal, 10);
    header_row.set_halign(Align::Center);

    let status_dot = GtkBox::new(Orientation::Horizontal, 0);
    status_dot.add_css_class("toomly-status-dot");
    status_dot.set_valign(Align::Center);

    let pill_label = Label::new(Some("Toomly"));
    pill_label.add_css_class("toomly-notch-title");

    let shot_btn = Button::from_icon_name("camera-photo-symbolic");
    shot_btn.add_css_class("flat");
    shot_btn.add_css_class("toomly-action-btn");
    shot_btn.set_tooltip_text(Some("Interactive Screenshot"));
    {
        let reg = Rc::clone(&registry);
        shot_btn.connect_clicked(move |_| {
            let _ = reg
                .borrow_mut()
                .dispatch_command("command-bar", "screenshot", &[]);
        });
    }

    let clean_clip_btn = Button::from_icon_name("edit-clear-symbolic");
    clean_clip_btn.add_css_class("flat");
    clean_clip_btn.add_css_class("toomly-action-btn");
    clean_clip_btn.set_tooltip_text(Some("Clean URL Trackers in Clipboard"));
    {
        let reg = Rc::clone(&registry);
        clean_clip_btn.connect_clicked(move |_| {
            let _ = reg
                .borrow_mut()
                .dispatch_command("clipboard-cleaner", "clean-clipboard", &[]);
        });
    }

    let expand_btn = Button::from_icon_name("pan-down-symbolic");
    expand_btn.add_css_class("flat");
    expand_btn.add_css_class("toomly-action-btn");
    expand_btn.set_tooltip_text(Some("Expand Notch Bubble"));

    header_row.append(&status_dot);
    header_row.append(&pill_label);
    header_row.append(&shot_btn);
    header_row.append(&clean_clip_btn);
    header_row.append(&expand_btn);

    let revealer = Revealer::builder()
        .transition_type(RevealerTransitionType::SlideDown)
        .transition_duration(260)
        .reveal_child(false)
        .build();

    let cards_box = GtkBox::new(Orientation::Vertical, 8);
    cards_box.set_margin_top(6);
    revealer.set_child(Some(&cards_box));

    root.append(&header_row);
    root.append(&revealer);
    window.set_child(Some(&root));

    let expanded = Rc::new(Cell::new(false));
    {
        let expanded = Rc::clone(&expanded);
        let revealer = revealer.clone();
        let btn = expand_btn.clone();
        let reg = Rc::clone(&registry);
        let pill = pill_label.clone();
        let cards = cards_box.clone();
        expand_btn.connect_clicked(move |_| {
            let next = !expanded.get();
            expanded.set(next);
            if next {
                refresh_notch_contents(&reg, &pill, &cards, true);
            }
            revealer.set_reveal_child(next);
            btn.set_icon_name(if next {
                "pan-up-symbolic"
            } else {
                "pan-down-symbolic"
            });
        });
    }

    refresh_notch_contents(&registry, &pill_label, &cards_box, false);

    glib::timeout_add_local(Duration::from_millis(1500), move || {
        registry.borrow_mut().tick_enabled();
        refresh_notch_contents(&registry, &pill_label, &cards_box, expanded.get());
        glib::ControlFlow::Continue
    });

    window
}

fn refresh_notch_contents(
    registry: &Rc<RefCell<ModuleRegistry>>,
    pill_label: &Label,
    cards_box: &GtkBox,
    is_expanded: bool,
) {
    let cards = registry.borrow().notch_cards();

    if cards.is_empty() {
        pill_label.set_text("Toomly • Idle");
    } else {
        let summary: Vec<String> = cards
            .iter()
            .take(2)
            .map(|c| c.pill_summary.clone())
            .collect();
        pill_label.set_text(&summary.join("  •  "));
    }

    // Skip rebuilding expanded card widgets when collapsed to minimize idle work.
    if !is_expanded {
        return;
    }

    while let Some(child) = cards_box.first_child() {
        cards_box.remove(&child);
    }

    for card in cards {
        cards_box.append(&build_card_widget(registry, &card));
    }
}

fn build_card_widget(registry: &Rc<RefCell<ModuleRegistry>>, card: &NotchCard) -> GtkBox {
    let container = GtkBox::new(Orientation::Vertical, 6);
    container.add_css_class("toomly-notch-card");
    container.set_width_request(360);

    let top = GtkBox::new(Orientation::Horizontal, 8);
    let icon = Image::from_icon_name(&card.icon_name);
    let title = Label::new(Some(&card.title));
    title.add_css_class("toomly-notch-title");
    title.set_halign(Align::Start);
    title.set_hexpand(true);

    top.append(&icon);
    top.append(&title);
    container.append(&top);

    if let Some(sub) = &card.subtitle {
        let sub_label = Label::new(Some(sub));
        sub_label.add_css_class("toomly-notch-subtitle");
        sub_label.set_halign(Align::Start);
        container.append(&sub_label);
    }

    for metric in &card.metrics {
        let row = GtkBox::new(Orientation::Horizontal, 8);
        let k = Label::new(Some(&metric.label));
        k.add_css_class("toomly-notch-subtitle");
        k.set_halign(Align::Start);
        k.set_hexpand(true);

        let v = Label::new(Some(&metric.value));
        v.add_css_class("toomly-metric-value");
        v.set_halign(Align::End);

        row.append(&k);
        row.append(&v);
        container.append(&row);

        if let Some(fraction) = metric.progress {
            let bar = ProgressBar::new();
            bar.set_fraction(fraction.clamp(0.0, 1.0));
            bar.add_css_class("toomly-progress");
            container.append(&bar);
        }
    }

    if !card.actions.is_empty() {
        let actions_row = GtkBox::new(Orientation::Horizontal, 6);
        actions_row.set_halign(Align::End);
        for action in &card.actions {
            let btn = Button::from_icon_name(&action.icon_name);
            btn.add_css_class("flat");
            btn.add_css_class("toomly-action-btn");
            btn.set_tooltip_text(Some(&action.label));

            let reg = Rc::clone(registry);
            let module_id = card.module_id.clone();
            let cmd = action.command.clone();
            btn.connect_clicked(move |_| {
                let _ = reg.borrow_mut().dispatch_command(&module_id, &cmd, &[]);
            });
            actions_row.append(&btn);
        }
        container.append(&actions_row);
    }

    container
}
