//! CSS design tokens and theme loader for the Toomly Notch Bubble & Control Center.

use gtk4::gdk;
use gtk4::CssProvider;

const STYLESHEET: &str = include_str!("style.css");

/// Loads the embedded Toomly stylesheet at application priority.
pub fn load_css() {
    let provider = CssProvider::new();
    provider.load_from_string(STYLESHEET);

    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}
