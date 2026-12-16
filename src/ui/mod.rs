//! UI component modules and `#[native_module]` registration for `nsh-wpui`.

pub mod actions;
#[cfg(feature = "chart")]
pub mod charts;
pub mod choices;
pub mod display;
pub mod feedback;
pub mod fields;
pub mod menus;
pub mod navigation;
pub mod overlays;
pub mod pickers;
pub mod shells;
pub mod tiles_data;

use nsh_core::prelude::*;

/// Registers every `nsh-wpui` component and module for TSX (`import { ... } from "nsh-wpui"`).
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<crate::foundation::theme_scope::ThemeScope>()
        .module::<crate::foundation::theme_scope::WpTheme>();

    actions::register(registry);
    display::register(registry);
    feedback::register(registry);
    fields::register(registry);
    choices::register(registry);
    pickers::register(registry);
    shells::register(registry);
    navigation::register(registry);
    tiles_data::register(registry);
    #[cfg(feature = "chart")]
    charts::register(registry);
    overlays::register(registry);
    menus::register(registry);
}
