//! GTK4 + libadwaita + gtk4-layer-shell user interface for Toomly.
//!
//! Provides two primary surfaces:
//! 1. **Notch Bubble**: A lightweight top-center dynamic pill that expands
//!    into live module cards (media, vitals, file shelf, keep-awake).
//! 2. **Control Center**: A native libadwaita preferences & command-bar window
//!    for enabling/disabling modules with zero background overhead.

pub mod control_center;
pub mod notch_bubble;
pub mod theme;

use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use libadwaita as adw;
use toomly_modules::ModuleRegistry;

/// Application ID following reverse-DNS Freedesktop conventions.
pub const APP_ID: &str = "org.toomly.App";

/// Launches the Toomly GTK4/libadwaita application.
///
/// # Returns
/// Process exit code from `adw::Application::run`.
#[must_use]
pub fn run_app(registry: ModuleRegistry) -> i32 {
    let app = adw::Application::builder().application_id(APP_ID).build();
    let shared_registry = Rc::new(RefCell::new(registry));

    app.connect_activate(move |app| {
        theme::load_css();
        let notch = notch_bubble::build_notch_window(app, Rc::clone(&shared_registry));
        let control = control_center::build_control_center(app, Rc::clone(&shared_registry));

        notch.present();
        control.present();
    });

    app.run().value()
}
