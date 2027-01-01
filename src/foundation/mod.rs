//! Foundation layer of `nsh-wpui`: `WindowsIcons` SVG catalog, Metro motion
//! curves and transitions, Type Ramp typography helpers, subtree [`ThemeScope`],
//! Metro sound & haptic feedback, and shared control enums/shorthands.

/// Mouse-drag scroll adaptation and pointer-claim coordination.
pub mod drag_scroll;
/// Metro sound effects, DTMF dialer tones, and haptic feedback.
pub mod feedback;
/// Native NSH internationalization (`i18n`), locale-aware formatting, and `WpI18n` TSX module.
pub mod i18n;
/// Official `WindowsIcons` SVG catalog (`IconName`, `icon`, `labeled_icon`, `WpIcons`).
pub mod icons;
mod icons_catalog;
/// Cross-platform mobile and desktop gestures, navigation, IME, and safe-area helpers.
pub mod interaction;
/// Windows Phone easing curves, `Turnstile`/`Swivel`/`Continuum`/`Slide`/`Tilt`, and `loops_paused`.
pub mod motion;
/// Shared control enums (`ControlSize`, `ButtonVariant`) and builder shorthand macros.
pub mod shorthand;
/// Subtree `ThemeScope` component and TSX runtime `WpTheme` module.
pub mod theme_scope;
/// Windows Phone font stacks and Type Ramp styling helpers.
pub mod typography;

pub use drag_scroll::{
    claim_pointer, enable_mouse_drag_scroll, is_pointer_claimed, release_pointer, wp_scroll,
    wp_scroll_x,
};
pub use feedback::{
    WpFeedback, WpHaptic, WpSound, builtin_ringtones, feedback_prefs, play_dtmf, play_sound,
    set_feedback_prefs, trigger_haptic,
};
pub use i18n::{
    LocaleInfo, WpI18n, active_language, active_locale, builtin_wpui_translations, format_currency,
    format_date_long, format_meridiem, format_month_full, format_month_short, format_number,
    format_time_localized, format_weekday_full, format_weekday_header, format_weekday_short,
    is_chinese, is_rtl, is_traditional_chinese, set_app_locale, wp_text, wp_text_args,
};
pub use icons::{ICON_SIZE, IconName, WpIcons, icon, labeled_icon};
pub use interaction::{
    EDGE_SWIPE_THRESHOLD, EDGE_SWIPE_VELOCITY, EDGE_SWIPE_ZONE, MIN_TOUCH_TARGET,
    attach_drum_gestures, attach_nav_gestures, attach_pinch_zoom, attach_wheel_step,
    bind_predictive_back, bind_system_back, bind_system_navigation, ime_bottom_inset, safe_bottom,
    safe_left, safe_right, safe_top, touch_hit_slop, wheel_delta_points,
};
pub use motion::{
    CONTROL_TILT_MAX_DEG, EASE_IN_BEZIER, EASE_OUT_BEZIER, SlideDirection, TILE_TILT_MAX_DEG,
    VelocityTracker, WpPresence, continuum_in, continuum_out, control_tilt, duration_fast,
    duration_ms, duration_normal, duration_slow, escalator_in, escalator_out, loops_paused,
    norm_from_point, play_motion, popup_in, popup_out, press_tilt, roll_in, rotate_in,
    set_loops_paused, slide_in, slide_out, spin_loop, splash_out, swivel_in, swivel_out,
    tile_tilt, timing_fast, timing_normal, transition_all, transition_colors,
    transition_transform, trigger_wp_layout_spring, turnstile_back_in, turnstile_back_out,
    turnstile_forward_in, turnstile_forward_out, turnstile_in, turnstile_out, wp_ease_in,
    wp_ease_out, wp_layout_spring, wp_perspective_stage, wp_spring_gesture, wp_spring_snappy,
};
pub use shorthand::{ButtonVariant, ControlSize};
pub use theme_scope::{
    ThemeInfo, ThemeScope, ThemeScopeElement, ThemeScopeProps, WpTheme, on_theme_change,
    provide_theme_scope, provide_theme_scope_full, provide_theme_scope_with, theme_scope,
};
pub use typography::{
    FONT_BODY, FONT_DISPLAY, FONT_MONO, WpTypeScale, apply_type_ramp, body, caption, header,
    kicker, label_or_as_is, line_height, panorama_title, reset_inherited, subheader, subtitle,
    title, with_fonts,
};

/// Registers foundation runtime modules (`WpIcons`, `WpFeedback`) in the `nsh-wpui`
/// native module registry.
#[allow(dead_code)]
pub(crate) fn register(registry: &mut nsh_core::prelude::Registry) {
    icons::register(registry);
    feedback::register(registry);
    i18n::register(registry);
}
