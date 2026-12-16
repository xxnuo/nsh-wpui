//! Shared control enums and ergonomic fluent builder shorthands for Rust consumers.

use nsh_core::prelude::*;

/// Standard Windows Phone control size tiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum ControlSize {
    /// Compact desktop/dense tier (`28pt` height).
    #[prop(rename = "sm")]
    Small,
    /// Standard Windows Phone touch-friendly tier (`44pt` touch target / `36pt` desktop).
    #[default]
    #[prop(rename = "md")]
    Medium,
    /// Prominent hero/tile tier (`48pt` height).
    #[prop(rename = "lg")]
    Large,
}

/// Visual variants for Windows Phone buttons and interactive actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum ButtonVariant {
    /// Standard WP rectangular `2px` border outline with reverse-video press.
    #[default]
    Default,
    /// Solid `PhoneAccentBrush` fill with high-contrast `on_accent` foreground.
    Primary,
    /// Secondary `surface` fill without outer border.
    Secondary,
    /// Borderless action until hovered/focused/pressed.
    Ghost,
    /// Destructive `danger` accent outline/fill.
    Danger,
    /// Hyperlink-style accent text button.
    Link,
}

/// Generates `.small()`, `.medium()`, and `.large()` shorthands for elements with `size: ControlSize`.
#[macro_export]
#[doc(hidden)]
macro_rules! wp_sizable {
    ($($element:ty),+ $(,)?) => {$(
        impl $element {
            /// Compact size tier: `.size(ControlSize::Small)`.
            pub fn small(self) -> Self {
                self.size($crate::foundation::shorthand::ControlSize::Small)
            }
            /// Standard touch-friendly size tier: `.size(ControlSize::Medium)`.
            pub fn medium(self) -> Self {
                self.size($crate::foundation::shorthand::ControlSize::Medium)
            }
            /// Large prominent size tier: `.size(ControlSize::Large)`.
            pub fn large(self) -> Self {
                self.size($crate::foundation::shorthand::ControlSize::Large)
            }
        }
    )+};
}

/// Generates `.primary()`, `.secondary()`, `.ghost()`, `.danger()`, and `.link()`
/// shorthands for elements with `variant: ButtonVariant`.
#[macro_export]
#[doc(hidden)]
macro_rules! wp_button_variants {
    ($($element:ty),+ $(,)?) => {$(
        impl $element {
            /// Solid accent fill: `.variant(ButtonVariant::Primary)`.
            pub fn primary(self) -> Self {
                self.variant($crate::foundation::shorthand::ButtonVariant::Primary)
            }
            /// Secondary surface fill: `.variant(ButtonVariant::Secondary)`.
            pub fn secondary(self) -> Self {
                self.variant($crate::foundation::shorthand::ButtonVariant::Secondary)
            }
            /// Borderless until hovered/focused: `.variant(ButtonVariant::Ghost)`.
            pub fn ghost(self) -> Self {
                self.variant($crate::foundation::shorthand::ButtonVariant::Ghost)
            }
            /// Destructive danger variant: `.variant(ButtonVariant::Danger)`.
            pub fn danger(self) -> Self {
                self.variant($crate::foundation::shorthand::ButtonVariant::Danger)
            }
            /// Accent link variant: `.variant(ButtonVariant::Link)`.
            pub fn link(self) -> Self {
                self.variant($crate::foundation::shorthand::ButtonVariant::Link)
            }
        }
    )+};
}

/// Generates `.horizontal()` and `.vertical()` shorthands for elements with `orientation: Orientation`.
#[macro_export]
#[doc(hidden)]
macro_rules! wp_axis_shorthands {
    ($($element:ty),+ $(,)?) => {$(
        impl $element {
            /// Horizontal orientation: `.orientation(Orientation::Horizontal)`.
            pub fn horizontal(self) -> Self {
                self.orientation(Orientation::Horizontal)
            }
            /// Vertical orientation: `.orientation(Orientation::Vertical)`.
            pub fn vertical(self) -> Self {
                self.orientation(Orientation::Vertical)
            }
        }
    )+};
}
