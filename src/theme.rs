//! Windows Phone 7/8 (Metro UI) palettes, official WP8/WP7 accents, semantic brushes,
//! `themes/wpui.json` export, and subtree scope resolution.
//!
//! By default `nsh-wpui` uses true OLED Dark (`#000000`) with WP8 `Cyan`
//! (`#1BA1E2`) accent. Call [`Theme::apply`], [`set_mode`], [`set_accent`], or
//! [`set_custom_accent`] at runtime to switch appearance across the whole app, or
//! wrap a subtree in [`ThemeScope`](crate::ThemeScope) to override mode/accent/tokens
//! locally without leaking to siblings.

use std::{
    collections::HashMap,
    fmt,
    sync::{Arc, OnceLock},
};

use nsh_base::Theme as BaseTheme;
use nsh_core::{
    Color, JsonValue,
    color::{Hsla, rgb, rgba},
    element::{
        AdaptiveColor, Memo, SharedString, Tokens, tokens, use_context,
    },
    prelude::*,
};

/// Whether a Windows Phone palette is drawn on an OLED dark or pure white light canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum ThemeMode {
    /// True OLED dark (`#000000` background, `#FFFFFF` foreground).
    #[default]
    Dark,
    /// Pure white light (`#FFFFFF` background, `#000000` foreground).
    Light,
}

/// Windows Phone era preset controlling Start Screen density, tile capabilities,
/// and classic Metro typography proportions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, PropEnum)]
#[non_exhaustive]
pub enum WpEra {
    /// Windows Phone 7 / 7.5 Mango (2-column Start tiles, Medium/Wide only, 10 classic accents, solid tiles).
    Wp7,
    /// Windows Phone 8 (4-column Start tiles, Small/Medium/Wide, 20 accents, solid tiles).
    Wp8,
    /// Windows Phone 8.1 (6-column Start tiles, Small/Medium/Wide/Large, transparent tiles, Live Folders, Action Center).
    #[default]
    Wp81,
}

impl WpEra {
    /// Default Start Screen tile column count for this era (`2` for WP7, `4` for WP8, `6` for WP8.1).
    pub const fn start_columns(self) -> u8 {
        match self {
            Self::Wp7 => 2,
            Self::Wp8 => 4,
            Self::Wp81 => 6,
        }
    }

    /// Whether wallpaper-passthrough transparent tiles are supported (`true` on WP8.1).
    pub const fn supports_transparent_tiles(self) -> bool {
        matches!(self, Self::Wp81)
    }

    /// Whether `1x1` Small tiles are supported (`true` on WP8 and WP8.1).
    pub const fn supports_small_tiles(self) -> bool {
        matches!(self, Self::Wp8 | Self::Wp81)
    }

    /// Whether `4x4` Large tiles are supported (`true` on WP8.1).
    pub const fn supports_large_tiles(self) -> bool {
        matches!(self, Self::Wp81)
    }

    /// Whether Start Screen Live Folders are supported (`true` on WP8.1).
    pub const fn supports_live_folders(self) -> bool {
        matches!(self, Self::Wp81)
    }

    /// Panorama hero title point size (`72.0` on WP7, `96.0` on WP8 / WP8.1).
    pub const fn panorama_title_size(self) -> f32 {
        match self {
            Self::Wp7 => 72.0,
            Self::Wp8 | Self::Wp81 => 96.0,
        }
    }

    /// Default official accent preset for this era.
    pub const fn default_accent(self) -> WpAccent {
        match self {
            Self::Wp7 | Self::Wp8 | Self::Wp81 => WpAccent::Cyan,
        }
    }
}

/// The 20 official Windows Phone 8 accent colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, PropEnum)]
#[non_exhaustive]
pub enum WpAccent {
    /// Lime (`#A4C400`).
    Lime,
    /// Green (`#60A917`).
    Green,
    /// Emerald (`#008A00`).
    Emerald,
    /// Teal (`#00ABA9`).
    Teal,
    /// Cyan (`#1BA1E2`), the default Windows Phone 8 accent.
    #[default]
    Cyan,
    /// Cobalt (`#0050EF`).
    Cobalt,
    /// Indigo (`#6A00FF`).
    Indigo,
    /// Violet (`#AA00FF`).
    Violet,
    /// Pink (`#F472D0`).
    Pink,
    /// Magenta (`#D80073`).
    Magenta,
    /// Crimson (`#A20025`).
    Crimson,
    /// Red (`#E51400`).
    Red,
    /// Orange (`#FA6800`).
    Orange,
    /// Amber (`#F0A30A`).
    Amber,
    /// Yellow (`#E3C800`).
    Yellow,
    /// Brown (`#825A2C`).
    Brown,
    /// Olive (`#6D8764`).
    Olive,
    /// Steel (`#647687`).
    Steel,
    /// Mauve (`#76608A`).
    Mauve,
    /// Taupe (`#87794E`).
    Taupe,
}

impl WpAccent {
    /// All 20 official Windows Phone 8 accent presets in canonical order.
    pub const ALL: &'static [WpAccent] = &[
        Self::Lime,
        Self::Green,
        Self::Emerald,
        Self::Teal,
        Self::Cyan,
        Self::Cobalt,
        Self::Indigo,
        Self::Violet,
        Self::Pink,
        Self::Magenta,
        Self::Crimson,
        Self::Red,
        Self::Orange,
        Self::Amber,
        Self::Yellow,
        Self::Brown,
        Self::Olive,
        Self::Steel,
        Self::Mauve,
        Self::Taupe,
    ];

    /// Packed `0xRRGGBB` value of this accent.
    pub const fn rgb_u32(self) -> u32 {
        match self {
            Self::Lime => 0xA4C400,
            Self::Green => 0x60A917,
            Self::Emerald => 0x008A00,
            Self::Teal => 0x00ABA9,
            Self::Cyan => 0x1BA1E2,
            Self::Cobalt => 0x0050EF,
            Self::Indigo => 0x6A00FF,
            Self::Violet => 0xAA00FF,
            Self::Pink => 0xF472D0,
            Self::Magenta => 0xD80073,
            Self::Crimson => 0xA20025,
            Self::Red => 0xE51400,
            Self::Orange => 0xFA6800,
            Self::Amber => 0xF0A30A,
            Self::Yellow => 0xE3C800,
            Self::Brown => 0x825A2C,
            Self::Olive => 0x6D8764,
            Self::Steel => 0x647687,
            Self::Mauve => 0x76608A,
            Self::Taupe => 0x87794E,
        }
    }

    /// Uppercase hex string (`#RRGGBB`) of this accent.
    pub const fn hex(self) -> &'static str {
        match self {
            Self::Lime => "#A4C400",
            Self::Green => "#60A917",
            Self::Emerald => "#008A00",
            Self::Teal => "#00ABA9",
            Self::Cyan => "#1BA1E2",
            Self::Cobalt => "#0050EF",
            Self::Indigo => "#6A00FF",
            Self::Violet => "#AA00FF",
            Self::Pink => "#F472D0",
            Self::Magenta => "#D80073",
            Self::Crimson => "#A20025",
            Self::Red => "#E51400",
            Self::Orange => "#FA6800",
            Self::Amber => "#F0A30A",
            Self::Yellow => "#E3C800",
            Self::Brown => "#825A2C",
            Self::Olive => "#6D8764",
            Self::Steel => "#647687",
            Self::Mauve => "#76608A",
            Self::Taupe => "#87794E",
        }
    }

    /// Canonical lowercase name of this accent.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Lime => "lime",
            Self::Green => "green",
            Self::Emerald => "emerald",
            Self::Teal => "teal",
            Self::Cyan => "cyan",
            Self::Cobalt => "cobalt",
            Self::Indigo => "indigo",
            Self::Violet => "violet",
            Self::Pink => "pink",
            Self::Magenta => "magenta",
            Self::Crimson => "crimson",
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Amber => "amber",
            Self::Yellow => "yellow",
            Self::Brown => "brown",
            Self::Olive => "olive",
            Self::Steel => "steel",
            Self::Mauve => "mauve",
            Self::Taupe => "taupe",
        }
    }

    /// `Hsla` color of this accent.
    pub const fn hsla(self) -> Hsla {
        rgb(self.rgb_u32()).to_hsla()
    }
}

/// The 10 classic Windows Phone 7 accent color presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum Wp7Accent {
    /// WP7 Purple (`#A200FF`).
    Purple,
    /// WP7 Lime (`#8CBF26`).
    Lime,
    /// WP7 Blue (`#1BA1E2`).
    Blue,
    /// WP7 Teal (`#00ABA9`).
    Teal,
    /// WP7 Green (`#339933`).
    Green,
    /// WP7 Orange (`#F09609`).
    Orange,
    /// WP7 Magenta (`#FF0097`).
    Magenta,
    /// WP7 Pink (`#E671B8`).
    Pink,
    /// WP7 Red (`#E51400`).
    Red,
    /// WP7 Brown (`#996600`).
    Brown,
}

/// Static list of the 10 classic Windows Phone 7 accent presets (`(name, hex, rgb)`).
pub const WP7_ACCENTS: &[(&str, &str, u32)] = &[
    ("purple", "#A200FF", 0xA200FF),
    ("lime", "#8CBF26", 0x8CBF26),
    ("blue", "#1BA1E2", 0x1BA1E2),
    ("teal", "#00ABA9", 0x00ABA9),
    ("green", "#339933", 0x339933),
    ("orange", "#F09609", 0xF09609),
    ("magenta", "#FF0097", 0xFF0097),
    ("pink", "#E671B8", 0xE671B8),
    ("red", "#E51400", 0xE51400),
    ("brown", "#996600", 0x996600),
];

impl Wp7Accent {
    /// All 10 classic WP7 accent presets.
    pub const ALL: &'static [Wp7Accent] = &[
        Self::Purple,
        Self::Lime,
        Self::Blue,
        Self::Teal,
        Self::Green,
        Self::Orange,
        Self::Magenta,
        Self::Pink,
        Self::Red,
        Self::Brown,
    ];

    /// Packed `0xRRGGBB` value of this WP7 accent.
    pub const fn rgb_u32(self) -> u32 {
        match self {
            Self::Purple => 0xA200FF,
            Self::Lime => 0x8CBF26,
            Self::Blue => 0x1BA1E2,
            Self::Teal => 0x00ABA9,
            Self::Green => 0x339933,
            Self::Orange => 0xF09609,
            Self::Magenta => 0xFF0097,
            Self::Pink => 0xE671B8,
            Self::Red => 0xE51400,
            Self::Brown => 0x996600,
        }
    }

    /// Hex string of this WP7 accent.
    pub const fn hex(self) -> &'static str {
        match self {
            Self::Purple => "#A200FF",
            Self::Lime => "#8CBF26",
            Self::Blue => "#1BA1E2",
            Self::Teal => "#00ABA9",
            Self::Green => "#339933",
            Self::Orange => "#F09609",
            Self::Magenta => "#FF0097",
            Self::Pink => "#E671B8",
            Self::Red => "#E51400",
            Self::Brown => "#996600",
        }
    }

    /// Canonical lowercase name of this WP7 accent.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Purple => "purple",
            Self::Lime => "lime",
            Self::Blue => "blue",
            Self::Teal => "teal",
            Self::Green => "green",
            Self::Orange => "orange",
            Self::Magenta => "magenta",
            Self::Pink => "pink",
            Self::Red => "red",
            Self::Brown => "brown",
        }
    }

    /// `Hsla` color of this WP7 accent.
    pub const fn hsla(self) -> Hsla {
        rgb(self.rgb_u32()).to_hsla()
    }
}

/// Errors produced when configuring a custom Windows Phone theme or accent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThemeError {
    /// Provided hex string is not a valid `#RGB` or `#RRGGBB` color.
    InvalidHex(String),
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidHex(raw) => {
                write!(
                    f,
                    "invalid hex accent color `{raw}`: expected `#RGB` or `#RRGGBB`"
                )
            }
        }
    }
}

impl std::error::Error for ThemeError {}

/// Parses a `#RGB` or `#RRGGBB` hex string into an opaque [`Hsla`] color.
pub fn parse_hex_color(hex: &str) -> Result<Hsla, ThemeError> {
    let trimmed = hex.trim();
    let Some(digits) = trimmed.strip_prefix('#') else {
        return Err(ThemeError::InvalidHex(hex.to_string()));
    };
    if !matches!(digits.len(), 3 | 6) || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ThemeError::InvalidHex(hex.to_string()));
    }
    let normalized = if digits.len() == 3 {
        let b = digits.as_bytes();
        format!(
            "#{}{}{}{}{}{}",
            b[0] as char, b[0] as char, b[1] as char, b[1] as char, b[2] as char, b[2] as char
        )
    } else {
        format!("#{digits}")
    };
    Color::parse(&normalized)
        .map(Hsla::from)
        .ok_or_else(|| ThemeError::InvalidHex(hex.to_string()))
}

const fn c(hex: u32) -> Hsla {
    rgb(hex).to_hsla()
}

const fn ca(hex: u32) -> Hsla {
    rgba(hex).to_hsla()
}

/// Computes WCAG 2.1 relative luminance (`0.0` black .. `1.0` white) of `color`.
pub fn relative_luminance(color: Hsla) -> f32 {
    color.luminance()
}

/// Computes WCAG 2.1 contrast ratio (`1.0` .. `21.0`) between two colors.
pub fn contrast_ratio(a: Hsla, b: Hsla) -> f32 {
    a.contrast_ratio(b)
}

/// Picks `#000000` when `accent` relative luminance exceeds `0.35` (`Yellow`,
/// `Lime`, `Amber`, `Pink`, or bright custom hexes), and `#FFFFFF` otherwise.
pub fn on_accent_for(accent: Hsla) -> Hsla {
    if relative_luminance(accent) > 0.35 {
        c(0x000000)
    } else {
        c(0xFFFFFF)
    }
}

/// Derives the `-25%` darkened pressed/hover accent shade in sRGB.
pub fn derive_accent_dark(accent: Hsla) -> Hsla {
    let c = accent.to_rgb();
    nsh_core::color::Rgba {
        r: (c.r * 0.75).clamp(0.0, 1.0),
        g: (c.g * 0.75).clamp(0.0, 1.0),
        b: (c.b * 0.75).clamp(0.0, 1.0),
        a: c.a,
    }
    .to_hsla()
}

/// Derives the `+30%` lightened highlight accent tint in sRGB.
pub fn derive_accent_light(accent: Hsla) -> Hsla {
    let c = accent.to_rgb();
    nsh_core::color::Rgba {
        r: (c.r + (1.0 - c.r) * 0.30).clamp(0.0, 1.0),
        g: (c.g + (1.0 - c.g) * 0.30).clamp(0.0, 1.0),
        b: (c.b + (1.0 - c.b) * 0.30).clamp(0.0, 1.0),
        a: c.a,
    }
    .to_hsla()
}

/// A complete Windows Phone 7/8 (Metro UI) semantic color palette.
///
/// Built with [`Theme::dark`], [`Theme::light`], [`Theme::new`],
/// [`Theme::with_wp7_accent`], or [`Theme::with_accent_hex`], and applied to the
/// running app via [`Theme::apply`].
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub(crate) mode: ThemeMode,
    pub(crate) high_contrast: bool,
    pub(crate) era: WpEra,
    pub(crate) accent_name: SharedString,
    pub(crate) accent_preset: Option<WpAccent>,
    pub(crate) source_accent: Hsla,
    pub(crate) background: Hsla,
    pub(crate) surface: Hsla,
    pub(crate) inset: Hsla,
    pub(crate) chrome: Hsla,
    pub(crate) foreground: Hsla,
    pub(crate) subtle: Hsla,
    pub(crate) dim: Hsla,
    pub(crate) disabled: Hsla,
    pub(crate) contrast_bg: Hsla,
    pub(crate) contrast_fg: Hsla,
    pub(crate) accent: Hsla,
    pub(crate) accent_dark: Hsla,
    pub(crate) accent_light: Hsla,
    pub(crate) on_accent: Hsla,
    pub(crate) border: Hsla,
    pub(crate) control_border: Hsla,
    pub(crate) input_bg: Hsla,
    pub(crate) input_idle: Hsla,
    pub(crate) input_idle_border: Hsla,
    pub(crate) input_fg: Hsla,
    pub(crate) danger: Hsla,
    pub(crate) warning: Hsla,
    pub(crate) success: Hsla,
    pub(crate) info: Hsla,
    pub(crate) scrim: Hsla,
    pub(crate) chart: [Hsla; 5],
}

impl Theme {
    /// Creates a Windows Phone theme for `mode` and official WP8 `accent`.
    pub fn new(mode: ThemeMode, accent: WpAccent) -> Self {
        Self::build(
            mode,
            accent.name().into(),
            Some(accent),
            accent.hsla(),
            false,
            WpEra::default(),
        )
    }

    /// Creates a Dark (`#000000` OLED) Windows Phone theme with `accent`.
    pub fn dark(accent: WpAccent) -> Self {
        Self::new(ThemeMode::Dark, accent)
    }

    /// Creates a Light (`#FFFFFF`) Windows Phone theme with `accent`.
    pub fn light(accent: WpAccent) -> Self {
        Self::new(ThemeMode::Light, accent)
    }

    /// Creates a Windows Phone High Contrast Black theme (`Dark` + `high_contrast = true`).
    pub fn high_contrast_black() -> Self {
        Self::dark(WpAccent::Cyan).with_high_contrast(true)
    }

    /// Creates a Windows Phone High Contrast White theme (`Light` + `high_contrast = true`).
    pub fn high_contrast_white() -> Self {
        Self::light(WpAccent::Cyan).with_high_contrast(true)
    }

    /// Creates a Windows Phone theme using one of the 10 classic WP7 accent presets.
    pub fn with_wp7_accent(mode: ThemeMode, accent: Wp7Accent) -> Self {
        Self::build(
            mode,
            accent.name().into(),
            None,
            accent.hsla(),
            false,
            WpEra::default(),
        )
    }

    /// Creates a Windows Phone theme using a custom `#RGB` or `#RRGGBB` hex accent.
    pub fn with_accent_hex(mode: ThemeMode, hex: &str) -> Result<Self, ThemeError> {
        let accent = parse_hex_color(hex)?;
        let normalized: SharedString = accent.to_hex().to_lowercase().into();
        Ok(Self::build(
            mode,
            normalized,
            None,
            accent,
            false,
            WpEra::default(),
        ))
    }

    fn build(
        mode: ThemeMode,
        accent_name: SharedString,
        accent_preset: Option<WpAccent>,
        source_accent: Hsla,
        high_contrast: bool,
        era: WpEra,
    ) -> Self {
        if high_contrast {
            return match mode {
                ThemeMode::Dark => {
                    let accent = c(0xFFFF00);
                    Self {
                        mode,
                        high_contrast: true,
                        era,
                        accent_name,
                        accent_preset,
                        source_accent,
                        background: c(0x000000),
                        surface: c(0x000000),
                        inset: c(0x000000),
                        chrome: c(0x000000),
                        foreground: c(0xFFFFFF),
                        subtle: c(0xFFFFFF),
                        dim: c(0x3FF23F),
                        disabled: c(0x3FF23F),
                        contrast_bg: c(0xFFFFFF),
                        contrast_fg: c(0x000000),
                        accent,
                        accent_dark: derive_accent_dark(accent),
                        accent_light: derive_accent_light(accent),
                        on_accent: c(0x000000),
                        border: c(0xFFFFFF),
                        control_border: c(0xFFFFFF),
                        input_bg: c(0x000000),
                        input_idle: c(0x000000),
                        input_idle_border: c(0xFFFFFF),
                        input_fg: c(0xFFFFFF),
                        danger: c(0xFF4040),
                        warning: c(0xFFFF00),
                        success: c(0x3FF23F),
                        info: c(0x1AEBFF),
                        scrim: ca(0x000000EB),
                        chart: [accent, c(0x3FF23F), c(0x1AEBFF), c(0xFF4040), c(0xFFFFFF)],
                    }
                }
                ThemeMode::Light => {
                    let accent = c(0x00009F);
                    Self {
                        mode,
                        high_contrast: true,
                        era,
                        accent_name,
                        accent_preset,
                        source_accent,
                        background: c(0xFFFFFF),
                        surface: c(0xFFFFFF),
                        inset: c(0xFFFFFF),
                        chrome: c(0xFFFFFF),
                        foreground: c(0x000000),
                        subtle: c(0x000000),
                        dim: c(0x600000),
                        disabled: c(0x600000),
                        contrast_bg: c(0x000000),
                        contrast_fg: c(0xFFFFFF),
                        accent,
                        accent_dark: derive_accent_dark(accent),
                        accent_light: derive_accent_light(accent),
                        on_accent: c(0xFFFFFF),
                        border: c(0x000000),
                        control_border: c(0x000000),
                        input_bg: c(0xFFFFFF),
                        input_idle: c(0xFFFFFF),
                        input_idle_border: c(0x000000),
                        input_fg: c(0x000000),
                        danger: c(0xA00000),
                        warning: c(0x604000),
                        success: c(0x006000),
                        info: c(0x00009F),
                        scrim: ca(0xFFFFFFEB),
                        chart: [accent, c(0x006000), c(0x604000), c(0xA00000), c(0x000000)],
                    }
                }
            };
        }

        let accent = source_accent;
        let accent_dark = derive_accent_dark(accent);
        let accent_light = derive_accent_light(accent);
        let on_accent = on_accent_for(accent);

        match mode {
            ThemeMode::Dark => {
                let foreground = c(0xFFFFFF);
                Self {
                    mode,
                    high_contrast: false,
                    era,
                    accent_name,
                    accent_preset,
                    source_accent,
                    background: c(0x000000),
                    surface: c(0x1A1A1A),
                    inset: c(0x282828),
                    chrome: c(0x1F1F1F),
                    foreground,
                    subtle: ca(0xFFFFFFAD),
                    dim: ca(0xFFFFFF5C),
                    disabled: foreground.opacity(0.40),
                    contrast_bg: c(0xFFFFFF),
                    contrast_fg: c(0x000000),
                    accent,
                    accent_dark,
                    accent_light,
                    on_accent,
                    border: ca(0xFFFFFF38),
                    control_border: c(0xFFFFFF),
                    input_bg: c(0xFFFFFF),
                    input_idle: ca(0xFFFFFFD6),
                    input_idle_border: ca(0x00000000),
                    input_fg: c(0x000000),
                    danger: c(0xE51400),
                    warning: c(0xF09609),
                    success: c(0x339933),
                    info: c(0x1BA1E2),
                    scrim: ca(0x000000AD),
                    chart: [accent, c(0x60A917), c(0xFA6800), c(0xAA00FF), c(0xF0A30A)],
                }
            }
            ThemeMode::Light => {
                let foreground = c(0x000000);
                Self {
                    mode,
                    high_contrast: false,
                    era,
                    accent_name,
                    accent_preset,
                    source_accent,
                    background: c(0xFFFFFF),
                    surface: c(0xF2F2F2),
                    inset: c(0xE2E2E2),
                    chrome: c(0xE6E6E6),
                    foreground,
                    subtle: ca(0x0000009E),
                    dim: ca(0x00000057),
                    disabled: foreground.opacity(0.40),
                    contrast_bg: c(0x000000),
                    contrast_fg: c(0xFFFFFF),
                    accent,
                    accent_dark,
                    accent_light,
                    on_accent,
                    border: ca(0x00000033),
                    control_border: c(0x000000),
                    input_bg: c(0xFFFFFF),
                    input_idle: ca(0x00000014),
                    input_idle_border: ca(0x0000009E),
                    input_fg: c(0x000000),
                    danger: c(0xE51400),
                    warning: c(0xF09609),
                    success: c(0x339933),
                    info: c(0x1BA1E2),
                    scrim: ca(0xFFFFFFB8),
                    chart: [accent, c(0x008A00), c(0xFA6800), c(0x6A00FF), c(0xD80073)],
                }
            }
        }
    }

    /// Returns a clone of this theme with `mode` replaced while preserving the active
    /// accent, high-contrast setting, and era preset.
    pub fn with_mode(&self, mode: ThemeMode) -> Self {
        Self::build(
            mode,
            self.accent_name.clone(),
            self.accent_preset,
            self.source_accent,
            self.high_contrast,
            self.era,
        )
    }

    /// Returns a clone of this theme with official WP8 `accent` replaced while preserving
    /// `mode`, high-contrast setting, and era preset.
    pub fn with_accent(&self, accent: WpAccent) -> Self {
        Self::build(
            self.mode,
            accent.name().into(),
            Some(accent),
            accent.hsla(),
            self.high_contrast,
            self.era,
        )
    }

    /// Returns a clone of this theme with high-contrast accessibility mode toggled.
    pub fn with_high_contrast(&self, enabled: bool) -> Self {
        Self::build(
            self.mode,
            self.accent_name.clone(),
            self.accent_preset,
            self.source_accent,
            enabled,
            self.era,
        )
    }

    /// Returns a clone of this theme with the Windows Phone [`WpEra`] preset replaced.
    pub fn with_era(&self, era: WpEra) -> Self {
        Self::build(
            self.mode,
            self.accent_name.clone(),
            self.accent_preset,
            self.source_accent,
            self.high_contrast,
            era,
        )
    }

    /// Active theme mode (`Dark` or `Light`).
    pub fn mode(&self) -> ThemeMode {
        self.mode
    }

    /// Returns `true` when Windows Phone high-contrast accessibility mode is active.
    pub fn is_high_contrast(&self) -> bool {
        self.high_contrast
    }

    /// Active Windows Phone era preset (`Wp7`, `Wp8`, or `Wp81`).
    pub fn era(&self) -> WpEra {
        self.era
    }

    /// Active accent name (preset name or lowercase hex).
    pub fn accent_name(&self) -> &str {
        &self.accent_name
    }

    /// Official WP8 accent preset if one of the 20 presets is active, else `None`.
    pub fn accent_preset(&self) -> Option<WpAccent> {
        self.accent_preset
    }

    /// `PhoneBackgroundBrush` (`#000000` dark / `#FFFFFF` light).
    pub fn background(&self) -> Hsla {
        self.background
    }

    /// Elevated secondary tile/surface (`#1A1A1A` dark / `#F2F2F2` light).
    pub fn surface(&self) -> Hsla {
        self.surface
    }

    /// Recessed surface for tracks, skeletons, and wells (`#282828` dark / `#E2E2E2` light).
    pub fn inset(&self) -> Hsla {
        self.inset
    }

    /// `PhoneChromeBrush` for AppBar, Dialog, and StatusBar (`#1F1F1F` dark / `#E6E6E6` light).
    pub fn chrome(&self) -> Hsla {
        self.chrome
    }

    /// `PhoneForegroundBrush` (`#FFFFFF` dark / `#000000` light).
    pub fn foreground(&self) -> Hsla {
        self.foreground
    }

    /// `PhoneSubtleBrush` for secondary labels and metadata.
    pub fn subtle(&self) -> Hsla {
        self.subtle
    }

    /// Dimmed foreground for inactive Pivot headers and placeholders.
    pub fn dim(&self) -> Hsla {
        self.dim
    }

    /// `PhoneDisabledBrush` (`foreground` at 40% opacity).
    pub fn disabled(&self) -> Hsla {
        self.disabled
    }

    /// `PhoneContrastBackgroundBrush` (`#FFFFFF` dark / `#000000` light).
    pub fn contrast_bg(&self) -> Hsla {
        self.contrast_bg
    }

    /// `PhoneContrastForegroundBrush` (`#000000` dark / `#FFFFFF` light).
    pub fn contrast_fg(&self) -> Hsla {
        self.contrast_fg
    }

    /// `PhoneAccentBrush`.
    pub fn accent(&self) -> Hsla {
        self.accent
    }

    /// `-25%` pressed/shaded accent variant.
    pub fn accent_dark(&self) -> Hsla {
        self.accent_dark
    }

    /// `+30%` highlighted/tinted accent variant.
    pub fn accent_light(&self) -> Hsla {
        self.accent_light
    }

    /// High-contrast foreground (`#FFFFFF` or `#000000`) for text/icons on [`Self::accent`].
    pub fn on_accent(&self) -> Hsla {
        self.on_accent
    }

    /// Subtle hairline divider border.
    pub fn border(&self) -> Hsla {
        self.border
    }

    /// High-contrast `2px` border for buttons, checkboxes, and toggles.
    pub fn control_border(&self) -> Hsla {
        self.control_border
    }

    /// `PhoneTextBoxEditBackgroundBrush` (`#FFFFFF` in both dark and light themes).
    pub fn input_bg(&self) -> Hsla {
        self.input_bg
    }

    /// `PhoneTextBoxBrush` idle text box surface (`#FFFFFFD6` dark / `#00000014` light).
    pub fn input_idle(&self) -> Hsla {
        self.input_idle
    }

    /// Idle text box border (transparent on solid idle block in dark / high-contrast stroke in light).
    pub fn input_idle_border(&self) -> Hsla {
        self.input_idle_border
    }

    /// `PhoneTextBoxForegroundBrush` (`#000000` in both dark and light themes).
    pub fn input_fg(&self) -> Hsla {
        self.input_fg
    }

    /// Validation error and destructive action brush (official WP8 Red `#E51400`).
    pub fn danger(&self) -> Hsla {
        self.danger
    }

    /// Warning semantic brush.
    pub fn warning(&self) -> Hsla {
        self.warning
    }

    /// Success semantic brush.
    pub fn success(&self) -> Hsla {
        self.success
    }

    /// Informational semantic brush.
    pub fn info(&self) -> Hsla {
        self.info
    }

    /// `PhoneSemitransparentBrush` modal backdrop scrim.
    pub fn scrim(&self) -> Hsla {
        self.scrim
    }

    /// Five Metro chart series colors.
    pub fn chart(&self) -> [Hsla; 5] {
        self.chart
    }

    /// All token name-value pairs written into `Tokens` and `themes/wpui.json`.
    pub(crate) fn roles(&self) -> Vec<(String, Hsla)> {
        [
            // Standard shadcn / nsh-base roles
            ("background", self.background),
            ("foreground", self.foreground),
            ("card", self.surface),
            ("card-foreground", self.foreground),
            ("popover", self.chrome),
            ("popover-foreground", self.foreground),
            ("primary", self.accent),
            ("primary-foreground", self.on_accent),
            ("secondary", self.surface),
            ("secondary-foreground", self.foreground),
            ("muted", self.inset),
            ("muted-foreground", self.subtle),
            ("accent", self.accent),
            ("accent-foreground", self.on_accent),
            ("destructive", self.danger),
            ("border", self.border),
            ("input", self.control_border),
            ("ring", self.accent),
            ("chart-1", self.chart[0]),
            ("chart-2", self.chart[1]),
            ("chart-3", self.chart[2]),
            ("chart-4", self.chart[3]),
            ("chart-5", self.chart[4]),
            ("sidebar", self.chrome),
            ("sidebar-foreground", self.foreground),
            ("sidebar-primary", self.accent),
            ("sidebar-primary-foreground", self.on_accent),
            ("sidebar-accent", self.surface),
            ("sidebar-accent-foreground", self.foreground),
            ("sidebar-border", self.border),
            ("sidebar-ring", self.accent),
            // Windows Phone / Metro semantic tokens
            ("surface", self.surface),
            ("inset", self.inset),
            ("chrome", self.chrome),
            ("subtle", self.subtle),
            ("dim", self.dim),
            ("disabled", self.disabled),
            ("contrast-bg", self.contrast_bg),
            ("contrast-fg", self.contrast_fg),
            ("wp-accent", self.accent),
            ("wp-accent-dark", self.accent_dark),
            ("wp-accent-light", self.accent_light),
            ("on-accent", self.on_accent),
            ("control-border", self.control_border),
            ("input-bg", self.input_bg),
            ("input-idle", self.input_idle),
            ("input-idle-border", self.input_idle_border),
            ("input-fg", self.input_fg),
            ("danger", self.danger),
            ("warning", self.warning),
            ("success", self.success),
            ("info", self.info),
            ("scrim", self.scrim),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v))
        .collect()
    }

    /// Converts this theme into `nsh_core` design [`Tokens`] with `radius = 0.0`.
    pub(crate) fn to_tokens(&self) -> Tokens {
        let same = |h: Hsla| AdaptiveColor::new(h, h);
        let mut t = BaseTheme::default();
        for (name, color) in self.roles() {
            t.set_color(&name, same(color));
        }
        t.set_number("radius", 0.0);
        t.set_font("font-sans", crate::foundation::typography::FONT_BODY);
        t.set_font("font-mono", crate::foundation::typography::FONT_MONO);
        t.into_tokens()
    }

    /// Generates an NSH `cssVars` theme JSON file (`themes/wpui.json`) from `light`
    /// and `dark` palettes, setting `radius` to `0rem` and default `font-sans` / `font-mono`.
    pub fn theme_json(light: &Theme, dark: &Theme) -> String {
        let section = |theme: &Theme| {
            theme
                .roles()
                .iter()
                .map(|(name, color)| {
                    format!("      \"{name}\": \"{}\"", color.to_hex().to_lowercase())
                })
                .collect::<Vec<_>>()
                .join(",\n")
        };
        format!(
            "{{\n  \"name\": \"Windows Phone UI\",\n  \"cssVars\": {{\n    \"theme\": {{\n      \"radius\": \"0rem\",\n      \"font-sans\": \"{}\",\n      \"font-mono\": \"{}\"\n    }},\n    \"light\": {{\n{}\n    }},\n    \"dark\": {{\n{}\n    }}\n  }}\n}}\n",
            crate::foundation::typography::FONT_BODY,
            crate::foundation::typography::FONT_MONO,
            section(light),
            section(dark)
        )
    }

    /// Applies this palette globally to the NSH surface (`set_color_scheme`,
    /// `set_tokens`, `ActiveWpTheme`, and [`WpTheme`](crate::WpTheme) listeners).
    pub fn apply(self) {
        crate::foundation::typography::ensure_runtime_fonts();
        if nsh_core::prelude::try_global::<ActiveWpTheme>().is_some() {
            nsh_core::prelude::set_color_scheme(match self.mode {
                ThemeMode::Dark => nsh_core::platform::Appearance::Dark,
                ThemeMode::Light => nsh_core::platform::Appearance::Light,
            });
            nsh_core::prelude::set_tokens(self.to_tokens());
            nsh_core::prelude::global::<ActiveWpTheme>().set(ActiveWpTheme(Some(self.clone())));
        }
        crate::foundation::theme_scope::theme_applied(&self);
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark(WpAccent::Cyan)
    }
}

/// Global signal slot holding the active Windows Phone palette (`None` before first apply).
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) struct ActiveWpTheme(pub(crate) Option<Theme>);

/// Returns the currently active global Windows Phone [`Theme`] (defaults to
/// Dark + Cyan before [`Theme::apply`] is called).
///
/// Reading this inside a reactive closure subscribes to theme changes.
pub fn active_theme() -> Theme {
    nsh_core::prelude::try_global::<ActiveWpTheme>()
        .and_then(|s| s.with(|t| t.0.clone()))
        .unwrap_or_default()
}

/// Switches the global theme mode (`Dark` or `Light`) while preserving the active accent.
pub fn set_mode(mode: ThemeMode) {
    active_theme().with_mode(mode).apply();
}

/// Switches the global accent preset while preserving the active mode (`Dark` or `Light`).
pub fn set_accent(accent: WpAccent) {
    active_theme().with_accent(accent).apply();
}

/// Switches the global accent to a custom `#RGB` or `#RRGGBB` hex color while
/// preserving the active mode, high-contrast setting, and era preset.
pub fn set_custom_accent(hex: &str) -> Result<(), ThemeError> {
    let cur = active_theme();
    Theme::with_accent_hex(cur.mode(), hex)?
        .with_high_contrast(cur.is_high_contrast())
        .with_era(cur.era())
        .apply();
    Ok(())
}

/// Enables or disables global Windows Phone high-contrast mode while preserving
/// the active mode, accent, and era preset.
pub fn set_high_contrast(enabled: bool) {
    active_theme().with_high_contrast(enabled).apply();
}

/// Returns `true` when global Windows Phone high-contrast mode is active.
pub fn high_contrast() -> bool {
    active_theme().is_high_contrast()
}

/// Switches the global Windows Phone era preset (`Wp7`, `Wp8`, or `Wp81`) while
/// preserving the active mode, accent, and high-contrast setting.
pub fn set_era(era: WpEra) {
    active_theme().with_era(era).apply();
}

/// Returns the currently active global Windows Phone [`WpEra`] preset.
pub fn active_era() -> WpEra {
    active_theme().era()
}

/// Converts HSV (`h_deg` in `0..360`, `s`/`v` in `0..=1`) into an [`AdaptiveColor`]
/// swatch and uppercase `#RRGGBB` hex string for color pickers such as `ColorHexagonPicker`.
pub fn swatch_from_hsv(h_deg: f32, s: f32, v: f32) -> (AdaptiveColor, SharedString) {
    let h = h_deg.rem_euclid(360.0);
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    let r = (r1 + m).clamp(0.0, 1.0);
    let g = (g1 + m).clamp(0.0, 1.0);
    let b = (b1 + m).clamp(0.0, 1.0);
    let hex: SharedString = format!(
        "#{:02X}{:02X}{:02X}",
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8
    )
    .into();
    let hsla = nsh_core::color::Rgba { r, g, b, a: 1.0 }.to_hsla();
    (AdaptiveColor::new(hsla, hsla), hex)
}

// ---------------------------------------------------------------------------
// Subtree ThemeScope & Reactive Token Resolution
// ---------------------------------------------------------------------------

/// Custom token overrides passed to `<ThemeScope tokens={...}>`.
///
/// Values follow CSS/NSH conventions (`"#1BA1E2"`, `"0px"`, `12`, or `{ light, dark }`).
#[derive(Debug, Clone, Default)]
pub struct ScopeTokens(Arc<TokensInner>);

#[derive(Debug, Clone, Default)]
struct TokensInner {
    json: JsonValue,
    parsed: OnceLock<Arc<ScopedLayer>>,
}

impl PartialEq for ScopeTokens {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.json == other.0.json
    }
}

impl ScopeTokens {
    /// Creates an empty scope token override table.
    pub fn new() -> Self {
        Self::of(JsonValue::Object(Default::default()))
    }

    pub(crate) fn of(json: JsonValue) -> Self {
        Self(Arc::new(TokensInner {
            json,
            parsed: OnceLock::new(),
        }))
    }

    /// Sets `name` to `value` (color string, length/number, or JSON value).
    pub fn set(mut self, name: &str, value: impl Into<JsonValue>) -> Self {
        let inner = Arc::make_mut(&mut self.0);
        inner.parsed = OnceLock::new();
        if !inner.json.is_object() {
            inner.json = JsonValue::Object(Default::default());
        }
        if let JsonValue::Object(map) = &mut inner.json {
            map.insert(name.to_owned(), value.into());
        }
        self
    }

    /// Sets `name` to distinct light and dark CSS color strings.
    pub fn set_light_dark(self, name: &str, light: &str, dark: &str) -> Self {
        let mut pair = serde_json::Map::new();
        pair.insert("light".into(), light.into());
        pair.insert("dark".into(), dark.into());
        self.set(name, JsonValue::Object(pair))
    }

    fn parsed(&self) -> &Arc<ScopedLayer> {
        self.0
            .parsed
            .get_or_init(|| Arc::new(ScopedLayer::parse(&self.0.json)))
    }
}

impl nsh_core::element::JsValue for ScopeTokens {
    fn ts_type(_types: &mut nsh_core::element::TsTypes) -> String {
        "Record<string, string | number | { light: string; dark: string }>".into()
    }

    fn from_js(value: nsh_core::element::JsIn<'_>) -> Result<Self, nsh_core::element::PropError> {
        JsonValue::from_js(value).map(Self::of)
    }

    fn to_js<'a>(
        &self,
        host: &'a dyn nsh_core::element::JsHost,
    ) -> Result<nsh_core::element::JsOwned<'a>, nsh_core::element::PropError> {
        self.0.json.to_js(host)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ScopedLayer {
    colors: HashMap<Box<str>, AdaptiveColor>,
    numbers: HashMap<Box<str>, f32>,
}

enum ParsedVal {
    Color(AdaptiveColor),
    Number(f32),
}

fn parse_scope_number(s: &str) -> Option<f32> {
    let s = s.trim();
    let (n, scale) = if let Some(n) = s.strip_suffix("rem") {
        (n, 16.0)
    } else if let Some(n) = s.strip_suffix("px") {
        (n, 1.0)
    } else if let Some(n) = s.strip_suffix("ms") {
        (n, 1.0)
    } else {
        (s, 1.0)
    };
    n.trim()
        .parse::<f32>()
        .ok()
        .filter(|n| n.is_finite())
        .map(|n| n * scale)
}

fn parse_scope_value(value: &JsonValue) -> Option<ParsedVal> {
    match value {
        JsonValue::Number(n) => n.as_f64().map(|n| ParsedVal::Number(n as f32)),
        JsonValue::String(s) => Color::parse(s)
            .map(|c| ParsedVal::Color(Hsla::from(c).into()))
            .or_else(|| parse_scope_number(s).map(ParsedVal::Number)),
        JsonValue::Object(pair) => {
            let light = Color::parse(pair.get("light")?.as_str()?).map(Hsla::from)?;
            let dark = Color::parse(pair.get("dark")?.as_str()?).map(Hsla::from)?;
            Some(ParsedVal::Color(AdaptiveColor::new(light, dark)))
        }
        _ => None,
    }
}

impl ScopedLayer {
    fn parse(tokens: &JsonValue) -> Self {
        let mut out = Self::default();
        if let JsonValue::Object(map) = tokens {
            for (name, value) in map {
                match parse_scope_value(value) {
                    Some(ParsedVal::Color(c)) => {
                        out.numbers.remove(name.as_str());
                        out.colors.insert(name.as_str().into(), c);
                    }
                    Some(ParsedVal::Number(n)) => {
                        out.colors.remove(name.as_str());
                        out.numbers.insert(name.as_str().into(), n);
                    }
                    None => log::warn!(
                        "nsh-wpui: scope token `{name}`: {value} is neither color nor number, ignored"
                    ),
                }
            }
        } else if !tokens.is_null() {
            log::warn!("nsh-wpui: ThemeScope `tokens` must be an object, ignored");
        }
        out
    }
}

/// Resolved scope node shared across a [`ThemeScope`](crate::ThemeScope) subtree.
#[derive(Debug, Clone, PartialEq)]
pub struct WpScope {
    pub(crate) mode: Option<ThemeMode>,
    pub(crate) accent: Option<WpAccent>,
    pub(crate) accent_hex: Option<Hsla>,
    pub(crate) high_contrast: Option<bool>,
    pub(crate) era: Option<WpEra>,
    pub(crate) layer: Arc<ScopedLayer>,
    pub(crate) parent: Option<Arc<WpScope>>,
}

impl WpScope {
    /// Builds a new scope over an optional parent scope.
    pub fn over(
        parent: Option<Arc<WpScope>>,
        mode: Option<ThemeMode>,
        accent: Option<WpAccent>,
        accent_hex: Option<Hsla>,
        tokens: &ScopeTokens,
    ) -> Arc<Self> {
        Self::over_with(parent, mode, accent, accent_hex, None, None, tokens)
    }

    /// Builds a new scope over an optional parent scope with optional high-contrast
    /// and [`WpEra`] overrides.
    pub fn over_with(
        parent: Option<Arc<WpScope>>,
        mode: Option<ThemeMode>,
        accent: Option<WpAccent>,
        accent_hex: Option<Hsla>,
        high_contrast: Option<bool>,
        era: Option<WpEra>,
        tokens: &ScopeTokens,
    ) -> Arc<Self> {
        Arc::new(Self {
            mode,
            accent,
            accent_hex,
            high_contrast,
            era,
            layer: tokens.parsed().clone(),
            parent,
        })
    }

    fn effective_mode(&self) -> Option<ThemeMode> {
        self.mode
            .or_else(|| self.parent.as_deref().and_then(Self::effective_mode))
    }

    fn effective_high_contrast(&self) -> Option<bool> {
        self.high_contrast
            .or_else(|| self.parent.as_deref().and_then(Self::effective_high_contrast))
    }

    fn effective_era(&self) -> Option<WpEra> {
        self.era
            .or_else(|| self.parent.as_deref().and_then(Self::effective_era))
    }

    fn effective_accent_spec(&self) -> Option<(Option<WpAccent>, Hsla, SharedString)> {
        if let Some(hex) = self.accent_hex {
            return Some((None, hex, hex.to_hex().to_lowercase().into()));
        }
        if let Some(preset) = self.accent {
            return Some((Some(preset), preset.hsla(), preset.name().into()));
        }
        self.parent
            .as_deref()
            .and_then(Self::effective_accent_spec)
    }

    fn layer_color(&self, name: &str) -> Option<AdaptiveColor> {
        if let Some(c) = self.layer.colors.get(name) {
            return Some(*c);
        }
        if self.layer.numbers.contains_key(name) {
            return None;
        }
        self.parent.as_deref().and_then(|p| p.layer_color(name))
    }

    fn layer_number(&self, name: &str) -> Option<f32> {
        if let Some(n) = self.layer.numbers.get(name) {
            return Some(*n);
        }
        if self.layer.colors.contains_key(name) {
            return None;
        }
        self.parent.as_deref().and_then(|p| p.layer_number(name))
    }

    /// Resolves the effective [`Theme`] inside this scope given the global fallback `base`.
    pub fn resolve_theme(&self, base: &Theme) -> Theme {
        let mode = self.effective_mode().unwrap_or(base.mode);
        let high_contrast = self.effective_high_contrast().unwrap_or(base.high_contrast);
        let era = self.effective_era().unwrap_or(base.era);
        let (preset, source_accent, accent_name) = self.effective_accent_spec().unwrap_or((
            base.accent_preset,
            base.source_accent,
            base.accent_name.clone(),
        ));
        Theme::build(mode, accent_name, preset, source_accent, high_contrast, era)
    }
}

/// Context key carrying the active subtree [`WpScope`] memo.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WpScopeContext(pub(crate) Memo<Arc<WpScope>>);

/// Captured `Copy` handle to the nearest enclosing [`ThemeScope`](crate::ThemeScope)
/// (or global theme when unscoped).
///
/// Capture synchronously inside a `#[component]` body via [`scoped_theme()`], then
/// read colors inside reactive closures (`move || t.background()`, `move || t.accent()`).
#[derive(Debug, Clone, Copy, Default)]
pub struct WpThemeHandle {
    scope: Option<Memo<Arc<WpScope>>>,
}

/// Captures the nearest enclosing [`ThemeScope`](crate::ThemeScope) synchronously in a
/// component body (safe to call outside a runtime, where it returns an unscoped handle).
pub fn scoped_theme() -> WpThemeHandle {
    let scope = if nsh_core::prelude::try_global::<ActiveWpTheme>().is_some() {
        use_context::<WpScopeContext>().map(|c| c.0)
    } else {
        None
    };
    WpThemeHandle { scope }
}

/// Semantic color roles resolved dynamically through [`WpThemeHandle`] or [`crate::tokens`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WpColorRole {
    /// `PhoneBackgroundBrush`.
    Background,
    /// Secondary surface (`#1A1A1A` / `#F2F2F2`).
    Surface,
    /// Recessed inset surface (`#282828` / `#E2E2E2`).
    Inset,
    /// `PhoneChromeBrush`.
    Chrome,
    /// `PhoneForegroundBrush`.
    Foreground,
    /// `PhoneSubtleBrush`.
    Subtle,
    /// Dimmed text/headers.
    Dim,
    /// `PhoneDisabledBrush`.
    Disabled,
    /// `PhoneContrastBackgroundBrush`.
    ContrastBg,
    /// `PhoneContrastForegroundBrush`.
    ContrastFg,
    /// `PhoneAccentBrush`.
    Accent,
    /// `-25%` darkened accent.
    AccentDark,
    /// `+30%` lightened accent.
    AccentLight,
    /// High-contrast foreground on accent.
    OnAccent,
    /// Hairline divider border.
    Border,
    /// `2px` high-contrast control stroke.
    ControlBorder,
    /// Focused text box background.
    InputBg,
    /// Idle text box background.
    InputIdle,
    /// Idle text box border.
    InputIdleBorder,
    /// Text box foreground.
    InputFg,
    /// Error / destructive brush.
    Danger,
    /// Warning brush.
    Warning,
    /// Success brush.
    Success,
    /// Info brush.
    Info,
    /// Modal scrim brush.
    Scrim,
    /// Chart series color (`0..5`).
    Chart(usize),
}

impl WpColorRole {
    fn token_name(self) -> &'static str {
        match self {
            Self::Background => "background",
            Self::Surface => "surface",
            Self::Inset => "inset",
            Self::Chrome => "chrome",
            Self::Foreground => "foreground",
            Self::Subtle => "subtle",
            Self::Dim => "dim",
            Self::Disabled => "disabled",
            Self::ContrastBg => "contrast-bg",
            Self::ContrastFg => "contrast-fg",
            Self::Accent => "wp-accent",
            Self::AccentDark => "wp-accent-dark",
            Self::AccentLight => "wp-accent-light",
            Self::OnAccent => "on-accent",
            Self::Border => "border",
            Self::ControlBorder => "control-border",
            Self::InputBg => "input-bg",
            Self::InputIdle => "input-idle",
            Self::InputIdleBorder => "input-idle-border",
            Self::InputFg => "input-fg",
            Self::Danger => "danger",
            Self::Warning => "warning",
            Self::Success => "success",
            Self::Info => "info",
            Self::Scrim => "scrim",
            Self::Chart(i) => match i % 5 {
                0 => "chart-1",
                1 => "chart-2",
                2 => "chart-3",
                3 => "chart-4",
                _ => "chart-5",
            },
        }
    }

    fn from_theme(self, t: &Theme) -> Hsla {
        match self {
            Self::Background => t.background,
            Self::Surface => t.surface,
            Self::Inset => t.inset,
            Self::Chrome => t.chrome,
            Self::Foreground => t.foreground,
            Self::Subtle => t.subtle,
            Self::Dim => t.dim,
            Self::Disabled => t.disabled,
            Self::ContrastBg => t.contrast_bg,
            Self::ContrastFg => t.contrast_fg,
            Self::Accent => t.accent,
            Self::AccentDark => t.accent_dark,
            Self::AccentLight => t.accent_light,
            Self::OnAccent => t.on_accent,
            Self::Border => t.border,
            Self::ControlBorder => t.control_border,
            Self::InputBg => t.input_bg,
            Self::InputIdle => t.input_idle,
            Self::InputIdleBorder => t.input_idle_border,
            Self::InputFg => t.input_fg,
            Self::Danger => t.danger,
            Self::Warning => t.warning,
            Self::Success => t.success,
            Self::Info => t.info,
            Self::Scrim => t.scrim,
            Self::Chart(i) => t.chart[i % 5],
        }
    }
}

fn active_or_tokens_color(role: WpColorRole) -> AdaptiveColor {
    if let Some(sig) = nsh_core::prelude::try_global::<ActiveWpTheme>() {
        if let Some(theme) = sig.with(|t| t.0.clone()) {
            let c = role.from_theme(&theme);
            return AdaptiveColor::new(c, c);
        }
        // If `themes/wpui.json` was loaded via `nsh.json` without calling `Theme::apply()`,
        // respect those tokens if present; otherwise use default WP OLED Dark + Cyan.
        let surface_tokens = tokens();
        if surface_tokens.color("wp-accent").is_some()
            && let Some(c) = surface_tokens.color(role.token_name())
        {
            return c;
        }
    }
    let c = role.from_theme(&Theme::default());
    AdaptiveColor::new(c, c)
}

impl WpThemeHandle {
    pub(crate) fn of_scope(scope: Memo<Arc<WpScope>>) -> Self {
        Self { scope: Some(scope) }
    }

    fn scoped(&self) -> Option<Arc<WpScope>> {
        self.scope.and_then(|s| s.try_get())
    }

    /// Resolves the effective [`Theme`] for this handle (subscribing to scope and global state).
    pub fn theme(&self) -> Theme {
        let base = active_theme();
        match self.scoped() {
            Some(scope) => scope.resolve_theme(&base),
            None => base,
        }
    }

    /// Resolves any [`WpColorRole`] inside this handle's scope, falling back to global tokens.
    pub fn color(&self, role: WpColorRole) -> AdaptiveColor {
        if let Some(scope) = self.scoped() {
            if let Some(override_c) = scope.layer_color(role.token_name()) {
                return match scope.effective_mode() {
                    Some(ThemeMode::Dark) => AdaptiveColor::new(override_c.dark, override_c.dark),
                    Some(ThemeMode::Light) => {
                        AdaptiveColor::new(override_c.light, override_c.light)
                    }
                    None => override_c,
                };
            }
            if matches!(role, WpColorRole::Accent)
                && let Some(primary) = scope.layer_color("primary")
            {
                return primary;
            }
            let base = active_theme();
            let resolved = scope.resolve_theme(&base);
            let c = role.from_theme(&resolved);
            return AdaptiveColor::new(c, c);
        }
        active_or_tokens_color(role)
    }

    /// Resolves a custom token name from `ThemeScope` overrides, surface tokens, or `None`.
    pub fn named_color(&self, name: &str) -> Option<AdaptiveColor> {
        if let Some(scope) = self.scoped()
            && let Some(c) = scope.layer_color(name)
        {
            return Some(c);
        }
        if nsh_core::prelude::try_global::<ActiveWpTheme>().is_some() {
            return tokens().color(name);
        }
        None
    }

    /// Resolves a numeric token from `ThemeScope` overrides or surface tokens.
    pub fn number(&self, name: &str) -> Option<f32> {
        if let Some(scope) = self.scoped()
            && let Some(n) = scope.layer_number(name)
        {
            return Some(n);
        }
        if nsh_core::prelude::try_global::<ActiveWpTheme>().is_some() {
            return tokens().number(name);
        }
        None
    }

    /// Active [`ThemeMode`] for this scope or global app.
    pub fn mode(&self) -> ThemeMode {
        self.theme().mode
    }

    /// Returns `true` when high-contrast mode is active for this scope or global app.
    pub fn is_high_contrast(&self) -> bool {
        self.theme().high_contrast
    }

    /// Active [`WpEra`] preset for this scope or global app.
    pub fn era(&self) -> WpEra {
        self.theme().era
    }

    /// `PhoneBackgroundBrush`.
    pub fn background(&self) -> AdaptiveColor {
        self.color(WpColorRole::Background)
    }
    /// Secondary surface (`#1A1A1A` / `#F2F2F2`).
    pub fn surface(&self) -> AdaptiveColor {
        self.color(WpColorRole::Surface)
    }
    /// Recessed inset surface (`#282828` / `#E2E2E2`).
    pub fn inset(&self) -> AdaptiveColor {
        self.color(WpColorRole::Inset)
    }
    /// `PhoneChromeBrush`.
    pub fn chrome(&self) -> AdaptiveColor {
        self.color(WpColorRole::Chrome)
    }
    /// `PhoneForegroundBrush`.
    pub fn foreground(&self) -> AdaptiveColor {
        self.color(WpColorRole::Foreground)
    }
    /// `PhoneSubtleBrush`.
    pub fn subtle(&self) -> AdaptiveColor {
        self.color(WpColorRole::Subtle)
    }
    /// Dimmed text/headers.
    pub fn dim(&self) -> AdaptiveColor {
        self.color(WpColorRole::Dim)
    }
    /// `PhoneDisabledBrush`.
    pub fn disabled(&self) -> AdaptiveColor {
        self.color(WpColorRole::Disabled)
    }
    /// `PhoneContrastBackgroundBrush`.
    pub fn contrast_bg(&self) -> AdaptiveColor {
        self.color(WpColorRole::ContrastBg)
    }
    /// `PhoneContrastForegroundBrush`.
    pub fn contrast_fg(&self) -> AdaptiveColor {
        self.color(WpColorRole::ContrastFg)
    }
    /// `PhoneAccentBrush`.
    pub fn accent(&self) -> AdaptiveColor {
        self.color(WpColorRole::Accent)
    }
    /// `-25%` darkened accent.
    pub fn accent_dark(&self) -> AdaptiveColor {
        self.color(WpColorRole::AccentDark)
    }
    /// `+30%` lightened accent.
    pub fn accent_light(&self) -> AdaptiveColor {
        self.color(WpColorRole::AccentLight)
    }
    /// High-contrast text on accent.
    pub fn on_accent(&self) -> AdaptiveColor {
        self.color(WpColorRole::OnAccent)
    }
    /// Subtle hairline border.
    pub fn border(&self) -> AdaptiveColor {
        self.color(WpColorRole::Border)
    }
    /// High-contrast `2px` control border.
    pub fn control_border(&self) -> AdaptiveColor {
        self.color(WpColorRole::ControlBorder)
    }
    /// Focused text box background.
    pub fn input_bg(&self) -> AdaptiveColor {
        self.color(WpColorRole::InputBg)
    }
    /// Idle text box background.
    pub fn input_idle(&self) -> AdaptiveColor {
        self.color(WpColorRole::InputIdle)
    }
    /// Idle text box border.
    pub fn input_idle_border(&self) -> AdaptiveColor {
        self.color(WpColorRole::InputIdleBorder)
    }
    /// Text box foreground.
    pub fn input_fg(&self) -> AdaptiveColor {
        self.color(WpColorRole::InputFg)
    }
    /// Error / destructive brush.
    pub fn danger(&self) -> AdaptiveColor {
        self.color(WpColorRole::Danger)
    }
    /// Warning brush.
    pub fn warning(&self) -> AdaptiveColor {
        self.color(WpColorRole::Warning)
    }
    /// Success brush.
    pub fn success(&self) -> AdaptiveColor {
        self.color(WpColorRole::Success)
    }
    /// Info brush.
    pub fn info(&self) -> AdaptiveColor {
        self.color(WpColorRole::Info)
    }
    /// Modal scrim brush.
    pub fn scrim(&self) -> AdaptiveColor {
        self.color(WpColorRole::Scrim)
    }
    /// Chart series color `index` (`0..5`, wraps).
    pub fn chart(&self, index: usize) -> AdaptiveColor {
        self.color(WpColorRole::Chart(index))
    }
}
