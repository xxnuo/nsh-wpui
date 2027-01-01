//! UI component modules and `#[native_module]` registration for `nsh-wpui`.

pub mod actions;
#[cfg(feature = "chart")]
pub mod charts;
pub mod choices;
pub mod contract_pickers;
pub mod display;
pub mod feedback;
pub mod fields;
pub mod flyouts;
pub mod media;
pub mod menus;
pub mod metro_controls;
pub mod metro_shell;
pub mod navigation;
pub mod overlays;
pub mod pickers;
pub mod shell_hud;
pub mod shells;
pub mod soft_input;
pub mod tiles_data;
pub mod toolkit;
pub mod toolkit_ext;
pub mod wp_controls;
pub mod wp_experience;
pub mod wp_gadgets;

use nsh_core::prelude::*;

/// Registers every `nsh-wpui` component and module for TSX (`import { ... } from "nsh-wpui"`).
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<crate::foundation::theme_scope::ThemeScope>()
        .module::<crate::foundation::theme_scope::WpTheme>();

    crate::foundation::register(registry);
    crate::kernel::register(registry);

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
    flyouts::register(registry);
    menus::register(registry);
    media::register(registry);
    metro_controls::register(registry);
    metro_shell::register(registry);
    wp_controls::register(registry);
    wp_experience::register(registry);
    wp_gadgets::register(registry);
    soft_input::register(registry);
    contract_pickers::register(registry);
    shell_hud::register(registry);
    toolkit::register(registry);
    toolkit_ext::register(registry);
}
