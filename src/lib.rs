//! Windows Phone (Metro) UI component library and whole-system shell for NSH
//! (Rust + TSX).
//!
//! Call [`init`] once inside the root component body to apply the default true
//! OLED Dark (`#000000`) + WP8 Cyan (`#1BA1E2`) theme, or [`init_with`] to pick a
//! specific [`ThemeMode`] and [`WpAccent`].

pub mod foundation;
pub mod theme;
pub mod tokens;
pub mod ui;

pub use chrono;
pub use foundation::*;
pub use nsh_base::SliderValue;
pub use theme::*;

pub use ui::actions::*;
pub use ui::choices::*;
pub use ui::display::*;
pub use ui::feedback::*;
pub use ui::fields::*;
pub use ui::menus::*;
pub use ui::navigation::*;
pub use ui::overlays::*;
pub use ui::pickers::*;
pub use ui::shells::*;
pub use ui::tiles_data::*;
#[cfg(feature = "chart")]
pub use ui::charts::*;

// Resolve intentional name overlaps at crate root:
// - Display component constructors (`subheader`, `title`, `subtitle`, `body`, `caption`)
//   take precedence over `foundation::typography` style helpers (still available at
//   `nsh_wpui::foundation::typography::*`).
pub use ui::display::{body, caption, subheader, subtitle, title};
// - Both `ui::menus` and `ui::navigation` define `MenuItemVariant`; expose
//   `MenuItemVariant` from `ui::menus` and alias `ui::navigation`'s variant.
pub use ui::menus::MenuItemVariant;
pub use ui::navigation::MenuItemVariant as MenubarItemVariant;

use nsh_core::prelude::*;

/// Applies the default Windows Phone theme (OLED Dark `#000000` + WP8 Cyan `#1BA1E2`)
/// globally to the running NSH surface. Call once in the root component body.
pub fn init() {
    Theme::default().apply();
}

/// Applies a Windows Phone theme with `mode` and official WP8 `accent` globally.
pub fn init_with(mode: ThemeMode, accent: WpAccent) {
    Theme::new(mode, accent).apply();
}

/// Native module entrypoint exporting all `nsh-wpui` components, `WpTheme`, and
/// `ThemeScope` to TSX (`import { ... } from "nsh-wpui"`).
#[native_module("nsh-wpui")]
fn native(registry: &mut Registry) {
    ui::register(registry);
}
