//! Windows Phone (Metro) font stacks and Type Ramp helpers.
//!
//! Metro typography pairs oversized `Light` (`300`) display headers with crisp
//! `Regular` (`400`) body copy, `uppercase` `APPLICATION TITLE` kickers,
//! `lowercase` WP7/WP8 interactive labels/tabs, and `tabular_nums` on numeric
//! counters, timers, and data tables.

use nsh_core::{
    geometry::{Points, px},
    prelude::*,
};

use crate::tokens;

/// Standard Windows Phone body sans-serif font stack.
pub const FONT_BODY: &str = "Segoe WP, Segoe UI, Noto Sans, Liberation Sans, sans-serif";

/// Light display font stack for Page titles, Pivot tabs, and Panorama headers.
pub const FONT_DISPLAY: &str = "Segoe WP Light, Segoe UI Light, Noto Sans Light, Noto Sans, sans-serif";

/// Monospace font stack for code, keycaps, and tabular telemetry.
pub const FONT_MONO: &str = "Cascadia Code, JetBrains Mono, DejaVu Sans Mono, monospace";

/// Windows Phone Type Ramp levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum WpTypeScale {
    /// Panorama hero title (`72pt`, Light 300).
    Panorama,
    /// Page title / Pivot tab header (`46pt`, Light 300, line-height `52pt`).
    Header,
    /// Panorama section header (`34pt`, Light 300, line-height `40pt`).
    Subheader,
    /// Dialog / List primary item / Group header (`24pt`, Light 300, line-height `28pt`).
    Title,
    /// Toggle label / AppBar menu item / Subhead (`20pt`, Regular 400, line-height `24pt`).
    Subtitle,
    /// Standard body / Input / Button text (`15pt`, Regular 400, line-height `20pt`).
    #[default]
    Body,
    /// `APPLICATION TITLE` uppercase kicker (`13pt`, Semibold 600).
    Kicker,
    /// Subtle metadata / timestamp / counter (`12pt`, Regular 400, line-height `16pt`).
    Caption,
}

impl WpTypeScale {
    /// Font size in points for this Type Ramp level.
    pub const fn font_size(self) -> f32 {
        match self {
            Self::Panorama => tokens::TYPE_PANORAMA,
            Self::Header => tokens::TYPE_HEADER,
            Self::Subheader => tokens::TYPE_SUBHEADER,
            Self::Title => tokens::TYPE_TITLE,
            Self::Subtitle => tokens::TYPE_SUBTITLE,
            Self::Body => tokens::TYPE_BODY,
            Self::Kicker => tokens::TYPE_KICKER,
            Self::Caption => tokens::TYPE_CAPTION,
        }
    }

    /// Line height in points paired with this Type Ramp level.
    pub const fn line_height(self) -> f32 {
        match self {
            Self::Panorama => 78.0,
            Self::Header => 52.0,
            Self::Subheader => 40.0,
            Self::Title => 28.0,
            Self::Subtitle => 24.0,
            Self::Body => 20.0,
            Self::Kicker => 18.0,
            Self::Caption => 16.0,
        }
    }

    /// Canonical [`FontWeight`] for this Type Ramp level.
    pub const fn font_weight(self) -> FontWeight {
        match self {
            Self::Panorama | Self::Header | Self::Subheader | Self::Title => FontWeight::LIGHT,
            Self::Subtitle | Self::Body | Self::Caption => FontWeight::NORMAL,
            Self::Kicker => FontWeight::SEMIBOLD,
        }
    }

    /// Canonical font family stack for this Type Ramp level.
    pub const fn font_family(self) -> &'static str {
        match self {
            Self::Panorama | Self::Header | Self::Subheader | Self::Title => FONT_DISPLAY,
            Self::Subtitle | Self::Body | Self::Kicker | Self::Caption => FONT_BODY,
        }
    }
}

/// Returns the canonical WP line height in points for any `font_size`.
pub fn line_height(font_size: Points) -> Points {
    let f = f32::from(font_size);
    let lh = if (f - tokens::TYPE_PANORAMA).abs() < 0.5 {
        78.0
    } else if (f - tokens::TYPE_HEADER).abs() < 0.5 {
        52.0
    } else if (f - tokens::TYPE_SUBHEADER).abs() < 0.5 {
        40.0
    } else if (f - tokens::TYPE_TITLE).abs() < 0.5 {
        28.0
    } else if (f - tokens::TYPE_SUBTITLE).abs() < 0.5 {
        24.0
    } else if (f - tokens::TYPE_BODY).abs() < 0.5 {
        20.0
    } else if (f - tokens::TYPE_KICKER).abs() < 0.5 {
        18.0
    } else if (f - tokens::TYPE_CAPTION).abs() < 0.5 {
        16.0
    } else {
        (f * 1.25).round().max(f + 2.0)
    };
    px(lh)
}

/// Applies the font family, size, line height, and weight of `scale` to `el`.
pub fn apply_type_ramp<E: Styled>(el: E, scale: WpTypeScale) -> E {
    let styled = el
        .font_family(scale.font_family())
        .font_weight(scale.font_weight())
        .text_size(px(scale.font_size()))
        .line_height(px(scale.line_height()));
    if matches!(scale, WpTypeScale::Kicker) {
        styled.uppercase()
    } else {
        styled
    }
}

/// Styles `el` as a `72pt` Light Panorama hero title (flush-left, tight line height).
pub fn panorama_title<E: Styled>(el: E) -> E {
    apply_type_ramp(el, WpTypeScale::Panorama)
}

/// Styles `el` as a `46pt` Light WP page/Pivot header.
pub fn header<E: Styled>(el: E) -> E {
    apply_type_ramp(el, WpTypeScale::Header)
}

/// Styles `el` as a `34pt` Light Panorama section header.
pub fn subheader<E: Styled>(el: E) -> E {
    apply_type_ramp(el, WpTypeScale::Subheader)
}

/// Styles `el` as a `24pt` Light dialog/list title.
pub fn title<E: Styled>(el: E) -> E {
    apply_type_ramp(el, WpTypeScale::Title)
}

/// Styles `el` as a `20pt` Regular subtitle/toggle label.
pub fn subtitle<E: Styled>(el: E) -> E {
    apply_type_ramp(el, WpTypeScale::Subtitle)
}

/// Styles `el` as standard `15pt` WP body copy.
pub fn body<E: Styled>(el: E) -> E {
    apply_type_ramp(el, WpTypeScale::Body)
}

/// Styles `el` as an uppercase `13pt` Semibold `APPLICATION TITLE` kicker.
pub fn kicker<E: Styled>(el: E) -> E {
    apply_type_ramp(el, WpTypeScale::Kicker)
}

/// Styles `el` as `12pt` caption metadata.
pub fn caption<E: Styled>(el: E) -> E {
    apply_type_ramp(el, WpTypeScale::Caption)
}

/// Resets inherited text styles on floating overlays/portals before setting surface styles.
pub fn reset_inherited<E: Styled>(el: E) -> E {
    el.whitespace_normal()
        .font_weight(FontWeight::NORMAL)
        .no_underline()
        .normal_case()
        .letter_spacing(px(0.0))
}

/// Wraps text children in `label()` while passing non-text children (icons/badges) through as-is.
pub fn label_or_as_is(child: Child, label: impl FnOnce() -> Text) -> AnyElement {
    if child.is_text() {
        label().child(child).into_element()
    } else {
        child.into_element()
    }
}
