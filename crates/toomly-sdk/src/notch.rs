//! Notch Bubble data model and spring-physics motion parameters.
//!
//! Designed around critically damped springs by default (damping = 1.0)
//! with subtle momentum overshoot (damping ~0.8) only for fling/swipe gestures.

use serde::{Deserialize, Serialize};

/// Spring physics parameters following fluid-interface conventions.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SpringParams {
    /// Damping ratio (`1.0` = critically damped, `< 1.0` = gentle overshoot).
    pub damping_ratio: f64,
    /// Response time in seconds (lower = snappier).
    pub response_secs: f64,
}

impl SpringParams {
    /// Critically damped default for expanding/collapsing the notch bubble.
    pub const CRITICALLY_DAMPED: Self = Self {
        damping_ratio: 1.0,
        response_secs: 0.34,
    };

    /// Momentum-aware spring for swipe/fling page transitions.
    pub const MOMENTUM_SWIPE: Self = Self {
        damping_ratio: 0.82,
        response_secs: 0.30,
    };
}

/// A single key-value metric rendered inside a notch card.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotchMetric {
    /// Short label (e.g., `"CPU"` or `"RAM"`).
    pub label: String,
    /// Formatted value (e.g., `"14%"` or `"6.2 / 32 GiB"`).
    pub value: String,
    /// Optional normalized progress in `0.0..=1.0` for subtle progress bars.
    pub progress: Option<f64>,
}

/// An interactive action button exposed inside an expanded notch card.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotchAction {
    /// Command string dispatched to the owning module's `handle_command`.
    pub command: String,
    /// Freedesktop symbolic icon name.
    pub icon_name: String,
    /// Accessible label / tooltip.
    pub label: String,
}

/// Structured view model emitted by a module for the Notch Bubble.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotchCard {
    /// Owning module ID.
    pub module_id: String,
    /// Compact pill text shown when the notch is collapsed.
    pub pill_summary: String,
    /// Card headline shown when the notch is expanded.
    pub title: String,
    /// Secondary subtitle (e.g., artist name, device, or status).
    pub subtitle: Option<String>,
    /// Symbolic icon name.
    pub icon_name: String,
    /// Live metrics shown in the expanded card.
    pub metrics: Vec<NotchMetric>,
    /// Quick actions rendered at the bottom of the card.
    pub actions: Vec<NotchAction>,
}

/// A swipeable page in the expanded Notch Bubble.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotchPage {
    /// Page title.
    pub title: String,
    /// Cards displayed on this page.
    pub cards: Vec<NotchCard>,
}
