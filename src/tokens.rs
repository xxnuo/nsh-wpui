//! Design tokens and Metro geometry, typography, and motion constants.
//!
//! Color getters here resolve dynamically from the nearest enclosing
//! [`ThemeScope`](crate::ThemeScope) when called synchronously in a component body,
//! or from the global active Windows Phone theme (`Theme::apply()` /
//! `themes/wpui.json`). Inside reactive closures (`.bg(move || ...)`), capture
//! `let t = crate::theme::scoped_theme();` in the component body and read
//! `move || t.background()` (or `move || tokens::in_scope(t, WpColorRole::Background)`)
//! so subtree `<ThemeScope>` overrides follow reactively.

use nsh_core::element::{AdaptiveColor, SharedString};

use crate::theme::{WpColorRole, WpThemeHandle, scoped_theme};

// ---- Semantic Surfaces ----------------------------------------------------

/// `PhoneBackgroundBrush` (`#000000` dark / `#FFFFFF` light).
pub fn background() -> AdaptiveColor {
    scoped_theme().background()
}

/// Secondary tile / elevated surface (`#1A1A1A` dark / `#F2F2F2` light).
pub fn surface() -> AdaptiveColor {
    scoped_theme().surface()
}

/// Recessed surface for tracks, skeletons, and wells (`#282828` dark / `#E2E2E2` light).
pub fn inset() -> AdaptiveColor {
    scoped_theme().inset()
}

/// `PhoneChromeBrush` for AppBar, Dialog, and StatusBar (`#1F1F1F` dark / `#E6E6E6` light).
pub fn chrome() -> AdaptiveColor {
    scoped_theme().chrome()
}

// ---- Semantic Text & Contrast ---------------------------------------------

/// `PhoneForegroundBrush` (`#FFFFFF` dark / `#000000` light).
pub fn foreground() -> AdaptiveColor {
    scoped_theme().foreground()
}

/// `PhoneSubtleBrush` for secondary labels and descriptions.
pub fn subtle() -> AdaptiveColor {
    scoped_theme().subtle()
}

/// Dimmed foreground for inactive Pivot headers and placeholders.
pub fn dim() -> AdaptiveColor {
    scoped_theme().dim()
}

/// `PhoneDisabledBrush` (`foreground` at 40% opacity).
pub fn disabled() -> AdaptiveColor {
    scoped_theme().disabled()
}

/// `PhoneContrastBackgroundBrush` (`#FFFFFF` dark / `#000000` light).
pub fn contrast_bg() -> AdaptiveColor {
    scoped_theme().contrast_bg()
}

/// `PhoneContrastForegroundBrush` (`#000000` dark / `#FFFFFF` light).
pub fn contrast_fg() -> AdaptiveColor {
    scoped_theme().contrast_fg()
}

// ---- Accent & Status ------------------------------------------------------

/// `PhoneAccentBrush` (default WP8 Cyan `#1BA1E2`).
pub fn accent() -> AdaptiveColor {
    scoped_theme().accent()
}

/// `-25%` darkened pressed/hover accent variant.
pub fn accent_dark() -> AdaptiveColor {
    scoped_theme().accent_dark()
}

/// `+30%` lightened highlight accent variant.
pub fn accent_light() -> AdaptiveColor {
    scoped_theme().accent_light()
}

/// High-contrast text/icon color (`#FFFFFF` or `#000000`) drawn over [`accent()`].
pub fn on_accent() -> AdaptiveColor {
    scoped_theme().on_accent()
}

/// Validation error / destructive action brush (WP8 Red `#E51400`).
pub fn danger() -> AdaptiveColor {
    scoped_theme().danger()
}

/// Warning semantic brush.
pub fn warning() -> AdaptiveColor {
    scoped_theme().warning()
}

/// Success semantic brush.
pub fn success() -> AdaptiveColor {
    scoped_theme().success()
}

/// Informational semantic brush.
pub fn info() -> AdaptiveColor {
    scoped_theme().info()
}

/// Chart series color `index` (`0..5`, wraps).
pub fn chart(index: usize) -> AdaptiveColor {
    scoped_theme().chart(index)
}

// ---- Borders, Inputs & Overlays -------------------------------------------

/// Subtle hairline divider border.
pub fn border() -> AdaptiveColor {
    scoped_theme().border()
}

/// High-contrast `2px` border for buttons, checkboxes, and toggles.
pub fn control_border() -> AdaptiveColor {
    scoped_theme().control_border()
}

/// Focused text box background (`PhoneTextBoxEditBackgroundBrush`).
pub fn input_bg() -> AdaptiveColor {
    scoped_theme().input_bg()
}

/// Idle text box surface (`PhoneTextBoxBrush`).
pub fn input_idle() -> AdaptiveColor {
    scoped_theme().input_idle()
}

/// Idle text box border (transparent on solid light-gray block in dark, subtle dark stroke in light).
pub fn input_idle_border() -> AdaptiveColor {
    scoped_theme().input_idle_border()
}

/// Text box foreground (`PhoneTextBoxForegroundBrush`).
pub fn input_fg() -> AdaptiveColor {
    scoped_theme().input_fg()
}

/// `PhoneSemitransparentBrush` modal backdrop scrim.
pub fn scrim() -> AdaptiveColor {
    scoped_theme().scrim()
}

// ---- Interaction & Scoped Helpers -----------------------------------------

/// Subtle hover tint derived from `foreground()`.
pub fn hover_fill() -> AdaptiveColor {
    foreground().opacity(0.08)
}

/// Pressed tint derived from `foreground()`.
pub fn pressed_fill() -> AdaptiveColor {
    foreground().opacity(0.18)
}

/// Persistent list/item selection tint derived from `accent()`.
pub fn selected_fill() -> AdaptiveColor {
    accent().opacity(0.22)
}

/// Visible focus border (`accent()`).
pub fn focus_border() -> AdaptiveColor {
    accent()
}

/// Subtle separator hairline (`border()`).
pub fn divider() -> AdaptiveColor {
    border()
}

/// Resolves `role` inside a captured [`WpThemeHandle`] (safe inside reactive closures).
pub fn in_scope(handle: WpThemeHandle, role: WpColorRole) -> AdaptiveColor {
    handle.color(role)
}

// ---- Geometry & Spacing Constants (points) --------------------------------

/// Metro borderless geometry: strictly square `0px` corners.
pub const RADIUS: f32 = 0.0;
/// Standard control outline thickness (`2px`).
pub const BORDER: f32 = 2.0;
/// Accent, focus, and validation error stripe thickness (`3px`).
pub const ACCENT_BAR: f32 = 3.0;
/// Subtle separator hairline thickness (`1px`).
pub const HAIRLINE: f32 = 1.0;

/// 4pt spacing unit.
pub const SPACE_1: f32 = 4.0;
/// 8pt spacing unit.
pub const SPACE_2: f32 = 8.0;
/// 12pt intra-group WP spacing rhythm.
pub const SPACE_3: f32 = 12.0;
/// 16pt spacing unit.
pub const SPACE_4: f32 = 16.0;
/// 24pt page margin and inter-group spacing.
pub const SPACE_6: f32 = 24.0;

/// Minimum touch target height (`44pt`).
pub const TOUCH_TARGET: f32 = 44.0;
/// Top `StatusBar` / `SystemTray` height (`32pt`).
pub const STATUSBAR_H: f32 = 32.0;
/// Bottom `ApplicationBar` standard height (`72pt`, authentic WP7/WP8 spec).
pub const APPBAR_H: f32 = 72.0;
/// Bottom `ApplicationBar` compact/mini height (`29pt`).
pub const APPBAR_MINI_H: f32 = 29.0;

// ---- Typography Scale (points) --------------------------------------------

/// Panorama hero title size (`96pt`, Light 300, authentic WP7/WP8 overscaled header).
pub const TYPE_PANORAMA: f32 = 96.0;
/// Page title / Pivot tab header size (`54pt`, Light 300, authentic WP7/WP8 scale).
pub const TYPE_HEADER: f32 = 54.0;
/// Panorama section header size (`34pt`, Light 300).
pub const TYPE_SUBHEADER: f32 = 34.0;
/// Dialog / List primary item / Group header size (`24pt`, Light 300).
pub const TYPE_TITLE: f32 = 24.0;
/// Toggle label / AppBar menu item / Subhead size (`20pt`, Regular 400).
pub const TYPE_SUBTITLE: f32 = 20.0;
/// Standard body / Input / Button text size (`15pt`, Regular 400).
pub const TYPE_BODY: f32 = 15.0;
/// `APPLICATION TITLE` uppercase kicker size (`16pt`, Semibold 600, authentic WP7/WP8 app title).
pub const TYPE_KICKER: f32 = 16.0;
/// Subtle metadata / timestamp / counter size (`12pt`, Regular 400).
pub const TYPE_CAPTION: f32 = 12.0;

/// Body sans-serif font stack.
pub fn font_body() -> SharedString {
    crate::foundation::typography::FONT_BODY.into()
}

/// Display Light font stack.
pub fn font_display() -> SharedString {
    crate::foundation::typography::FONT_DISPLAY.into()
}

/// Monospace font stack.
pub fn font_mono() -> SharedString {
    crate::foundation::typography::FONT_MONO.into()
}

// ---- Motion Constants -----------------------------------------------------

/// Micro-interaction duration (`140ms`: press, focus, toggle switch).
pub const DURATION_FAST: f32 = 140.0;
/// Standard panel and list transition duration (`250ms`).
pub const DURATION_NORMAL: f32 = 250.0;
/// Full-page Turnstile / Swivel 3D transition duration (`360ms`).
pub const DURATION_SLOW: f32 = 360.0;
/// Press sink scale (`0.97`).
pub const PRESS_SCALE: f32 = 0.97;

// ---- Theme-role Tailwind Classes ------------------------------------------

/// Tailwind utility classes mapped to Windows Phone theme tokens for `nsh-base` parts.
pub mod classes {
    /// Subtle hover fill class.
    pub const HOVER: &str = "hover:bg-foreground/8";
    /// Active press fill class.
    pub const PRESSED: &str = "active:bg-foreground/18";
    /// Highlighted list row class.
    pub const HIGHLIGHT: &str = "focus:bg-foreground/8";
    /// Keyboard focus-visible row fill class.
    pub const FOCUS_FILL: &str = "focus-visible:bg-foreground/8";
    /// Transparent border reserved for focus coloring.
    pub const CLEAR_BORDER: &str = "border-transparent";
    /// Control `2px` border token class.
    pub const CONTROL_BORDER: &str = "border-control-border";
    /// Accent border on keyboard focus-visible.
    pub const FOCUS_VISIBLE_BORDER: &str = "focus-visible:border-wp-accent";
    /// Accent border on focus.
    pub const FOCUS_BORDER: &str = "focus:border-wp-accent";
    /// Disabled opacity (`40%`).
    pub const DISABLED: &str = "disabled:opacity-40";
    /// Placeholder subtle color.
    pub const PLACEHOLDER: &str = "placeholder:text-subtle";
}
