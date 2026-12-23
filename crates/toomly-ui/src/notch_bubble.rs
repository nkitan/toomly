//! Top-center interactive Dynamic Island / Notch Bubble.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, EventControllerScroll, EventControllerScrollFlags, Grid, Image,
    Label, Orientation, ProgressBar, Revealer, RevealerTransitionType, Stack, StackTransitionType,
};
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use libadwaita as adw;
use toomly_modules::ModuleRegistry;
use toomly_sdk::NotchCard;

/// Builds the top-center Dynamic Island / Notch Bubble window.
///
/// Uses `gtk4-layer-shell` (`Layer::Overlay`, anchored `Edge::Top`) on Wayland
/// compositors that support `wlr-layer-shell`, and relies on the GNOME Shell
/// positioner extension or floating window fallback on GNOME/X11.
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

    let (header_row, pill_label, expand_btn) = build_notch_header(&registry);

    let revealer = Revealer::builder()
        .transition_type(RevealerTransitionType::SlideDown)
        .transition_duration(240)
        .reveal_child(false)
        .build();

    let drawer = GtkBox::new(Orientation::Vertical, 8);
    drawer.set_margin_top(6);
    drawer.set_width_request(430);

    let tabs_row = GtkBox::new(Orientation::Horizontal, 6);
    tabs_row.set_halign(Align::Center);

    let stack = Stack::builder()
        .transition_type(StackTransitionType::SlideLeftRight)
        .transition_duration(200)
        .build();

    drawer.append(&tabs_row);
    drawer.append(&stack);
    revealer.set_child(Some(&drawer));

    root.append(&header_row);
    root.append(&revealer);
    window.set_child(Some(&root));

    let active_idx = Rc::new(Cell::new(0_usize));
    let expanded = Rc::new(Cell::new(false));

    attach_scroll_controller(
        &drawer,
        &registry,
        &pill_label,
        &tabs_row,
        &stack,
        &active_idx,
        &expanded,
    );

    {
        let expanded = Rc::clone(&expanded);
        let revealer = revealer.clone();
        let btn = expand_btn.clone();
        let reg = Rc::clone(&registry);
        let pill = pill_label.clone();
        let tabs = tabs_row.clone();
        let st = stack.clone();
        let idx = Rc::clone(&active_idx);
        expand_btn.connect_clicked(move |_| {
            let next = !expanded.get();
            expanded.set(next);
            if next {
                refresh_notch_contents(&reg, &pill, &tabs, &st, &idx, true);
            }
            revealer.set_reveal_child(next);
            btn.set_icon_name(if next {
                "pan-up-symbolic"
            } else {
                "pan-down-symbolic"
            });
        });
    }

    refresh_notch_contents(
        &registry,
        &pill_label,
        &tabs_row,
        &stack,
        &active_idx,
        false,
    );

    glib::timeout_add_local(Duration::from_millis(1500), move || {
        registry.borrow_mut().tick_enabled();
        refresh_notch_contents(
            &registry,
            &pill_label,
            &tabs_row,
            &stack,
            &active_idx,
            expanded.get(),
        );
        glib::ControlFlow::Continue
    });

    window
}

fn attach_scroll_controller(
    drawer: &GtkBox,
    registry: &Rc<RefCell<ModuleRegistry>>,
    pill_label: &Label,
    tabs_row: &GtkBox,
    stack: &Stack,
    active_idx: &Rc<Cell<usize>>,
    expanded: &Rc<Cell<bool>>,
) {
    let scroll = EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
    let reg = Rc::clone(registry);
    let pill = pill_label.clone();
    let tabs = tabs_row.clone();
    let st = stack.clone();
    let idx = Rc::clone(active_idx);
    let exp = Rc::clone(expanded);
    scroll.connect_scroll(move |_, _dx, dy| {
        if !exp.get() {
            return glib::Propagation::Proceed;
        }
        let count = reg.borrow().notch_cards().len();
        if count > 1 {
            let cur = idx.get();
            let next = if dy > 0.0 {
                (cur + 1) % count
            } else {
                (cur + count - 1) % count
            };
            idx.set(next);
            refresh_notch_contents(&reg, &pill, &tabs, &st, &idx, true);
        }
        glib::Propagation::Stop
    });
    drawer.add_controller(scroll);
}

fn build_notch_header(registry: &Rc<RefCell<ModuleRegistry>>) -> (GtkBox, Label, Button) {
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
        let reg = Rc::clone(registry);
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
        let reg = Rc::clone(registry);
        clean_clip_btn.connect_clicked(move |_| {
            let _ = reg
                .borrow_mut()
                .dispatch_command("clipboard-cleaner", "clean-clipboard", &[]);
        });
    }

    let expand_btn = Button::from_icon_name("pan-down-symbolic");
    expand_btn.add_css_class("flat");
    expand_btn.add_css_class("toomly-action-btn");
    expand_btn.set_tooltip_text(Some("Expand Dynamic Island"));

    header_row.append(&status_dot);
    header_row.append(&pill_label);
    header_row.append(&shot_btn);
    header_row.append(&clean_clip_btn);
    header_row.append(&expand_btn);

    (header_row, pill_label, expand_btn)
}

fn refresh_notch_contents(
    registry: &Rc<RefCell<ModuleRegistry>>,
    pill_label: &Label,
    tabs_row: &GtkBox,
    stack: &Stack,
    active_idx: &Rc<Cell<usize>>,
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

    if !is_expanded {
        return;
    }

    while let Some(child) = tabs_row.first_child() {
        tabs_row.remove(&child);
    }
    while let Some(child) = stack.first_child() {
        stack.remove(&child);
    }

    if cards.is_empty() {
        let empty = Label::new(Some("No active Notch cards"));
        empty.add_css_class("toomly-notch-subtitle");
        stack.add_named(&empty, Some("empty"));
        return;
    }

    let current = active_idx.get().min(cards.len().saturating_sub(1));
    active_idx.set(current);

    for (i, card) in cards.iter().enumerate() {
        let tab = Button::with_label(&card.title);
        tab.add_css_class("toomly-page-tab");
        if i == current {
            tab.add_css_class("toomly-page-tab-active");
        }
        let st = stack.clone();
        let idx = Rc::clone(active_idx);
        let name = card.module_id.clone();
        let tabs_ref = tabs_row.clone();
        tab.connect_clicked(move |clicked| {
            idx.set(i);
            st.set_visible_child_name(&name);
            let mut child = tabs_ref.first_child();
            while let Some(w) = child {
                w.remove_css_class("toomly-page-tab-active");
                child = w.next_sibling();
            }
            clicked.add_css_class("toomly-page-tab-active");
        });
        tabs_row.append(&tab);

        let widget = build_card_widget(registry, card);
        stack.add_named(&widget, Some(&card.module_id));
    }

    if let Some(target) = cards.get(current) {
        stack.set_visible_child_name(&target.module_id);
    }
}

fn build_card_widget(registry: &Rc<RefCell<ModuleRegistry>>, card: &NotchCard) -> GtkBox {
    let container = GtkBox::new(Orientation::Vertical, 8);
    container.add_css_class("toomly-notch-card");

    let top = GtkBox::new(Orientation::Horizontal, 8);
    let icon = Image::from_icon_name(&card.icon_name);
    let title = Label::new(Some(&card.title));
    title.add_css_class("toomly-notch-title");
    title.set_halign(Align::Start);
    title.set_hexpand(true);

    top.append(&icon);
    top.append(&title);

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
        top.append(&btn);
    }

    container.append(&top);

    if let Some(sub) = &card.subtitle {
        let sub_label = Label::new(Some(sub));
        sub_label.add_css_class("toomly-notch-subtitle");
        sub_label.set_halign(Align::Start);
        container.append(&sub_label);
    }

    if !card.metrics.is_empty() {
        let grid = Grid::builder()
            .column_spacing(8)
            .row_spacing(8)
            .column_homogeneous(true)
            .build();

        for (idx, metric) in card.metrics.iter().enumerate() {
            let tile = GtkBox::new(Orientation::Vertical, 4);
            tile.add_css_class("toomly-metric-tile");

            let row = GtkBox::new(Orientation::Horizontal, 6);
            let k = Label::new(Some(&metric.label));
            k.add_css_class("toomly-notch-subtitle");
            k.set_halign(Align::Start);
            k.set_hexpand(true);

            let v = Label::new(Some(&metric.value));
            v.add_css_class("toomly-metric-value");
            v.set_halign(Align::End);

            row.append(&k);
            row.append(&v);
            tile.append(&row);

            if let Some(fraction) = metric.progress {
                let bar = ProgressBar::new();
                bar.set_fraction(fraction.clamp(0.0, 1.0));
                bar.add_css_class("toomly-progress");
                tile.append(&bar);
            }

            let col = i32::try_from(idx % 2).unwrap_or(0);
            let row_idx = i32::try_from(idx / 2).unwrap_or(0);
            grid.attach(&tile, col, row_idx, 1, 1);
        }
        container.append(&grid);
    }

    container
}
