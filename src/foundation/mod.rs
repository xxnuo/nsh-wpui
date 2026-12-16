//! Foundation layer of `nsh-wpui`: `WindowsIcons` SVG catalog, Metro motion
//! curves and transitions, Type Ramp typography helpers, subtree [`ThemeScope`],
//! and shared control enums/shorthands.

/// Official `WindowsIcons` SVG catalog (`IconName`, `icon`, `labeled_icon`).
pub mod icons;
/// Windows Phone easing curves, `Turnstile`/`Swivel`/`Continuum`/`Slide`/`Tilt`, and `loops_paused`.
pub mod motion;
/// Shared control enums (`ControlSize`, `ButtonVariant`) and builder shorthand macros.
pub mod shorthand;
/// Subtree `ThemeScope` component and TSX runtime `WpTheme` module.
pub mod theme_scope;
/// Windows Phone font stacks and Type Ramp styling helpers.
pub mod typography;

pub use icons::{ICON_SIZE, IconName, icon, labeled_icon};
pub use motion::{
    EASE_IN_BEZIER, EASE_OUT_BEZIER, SlideDirection, TILE_TILT_MAX_DEG, continuum_in,
    continuum_out, duration_fast, duration_ms, duration_normal, duration_slow, loops_paused,
    play_motion, press_tilt, set_loops_paused, slide_in, slide_out, spin_loop, swivel_in,
    swivel_out, tile_tilt, timing_fast, timing_normal, transition_all, transition_colors,
    transition_transform, turnstile_in, turnstile_out, wp_ease_in, wp_ease_out,
};
pub use shorthand::{ButtonVariant, ControlSize};
pub use theme_scope::{
    ThemeInfo, ThemeScope, ThemeScopeElement, ThemeScopeProps, WpTheme, on_theme_change,
    provide_theme_scope, provide_theme_scope_with, theme_scope,
};
pub use typography::{
    FONT_BODY, FONT_DISPLAY, FONT_MONO, WpTypeScale, apply_type_ramp, body, caption, header,
    kicker, label_or_as_is, line_height, panorama_title, reset_inherited, subheader, subtitle,
    title,
};
