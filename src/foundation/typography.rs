//! Windows Phone 7/8 (Metro UI) font stacks and Type Ramp helpers.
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

/// Standard Windows Phone sans-serif font stack (`Segoe WP` prioritized first for
/// authentic WP7/WP8 rendering, with bundled cross-platform `Open Sans` fallback and
/// platform/system-ui CJK faces ahead of `Noto Sans CJK SC`).
pub const FONT_BODY: &str = "Segoe WP, Open Sans, Segoe UI, system-ui, PingFang SC, Microsoft YaHei UI, Microsoft YaHei, sans-serif, Noto Sans CJK SC, Noto Sans, Liberation Sans";

/// Light display font stack for Page titles, Pivot tabs, and Panorama headers
/// (uses unified family with `FontWeight::LIGHT` 300 so Light faces never mismatch).
pub const FONT_DISPLAY: &str = FONT_BODY;

/// Monospace font stack for code, keycaps, and tabular telemetry.
pub const FONT_MONO: &str = "JetBrains Mono, Cascadia Code, Fira Code, Noto Sans Mono, DejaVu Sans Mono, monospace";

const OPEN_SANS_LIGHT_TTF: &[u8] = include_bytes!("../../assets/fonts/OpenSans-Light.ttf");
const OPEN_SANS_REGULAR_TTF: &[u8] = include_bytes!("../../assets/fonts/OpenSans-Regular.ttf");
const OPEN_SANS_SEMIBOLD_TTF: &[u8] = include_bytes!("../../assets/fonts/OpenSans-SemiBold.ttf");
const OPEN_SANS_BOLD_TTF: &[u8] = include_bytes!("../../assets/fonts/OpenSans-Bold.ttf");

/// Attaches the bundled cross-platform Windows Phone Metro font weights (`Open Sans`
/// Light 300, Regular 400, SemiBold 600, Bold 700) to a standalone NSH
/// [`nsh_core::element::Root`] so they are registered before the first frame.
pub fn with_fonts(root: nsh_core::element::Root) -> nsh_core::element::Root {
    root.font(OPEN_SANS_LIGHT_TTF)
        .font(OPEN_SANS_REGULAR_TTF)
        .font(OPEN_SANS_SEMIBOLD_TTF)
        .font(OPEN_SANS_BOLD_TTF)
}

/// Registers the bundled Metro fonts on the active NSH runtime if not already queued
/// on this thread (safety net when a host binary calls `wp::init()` without [`with_fonts`]).
pub(crate) fn ensure_runtime_fonts() {
    thread_local! {
        static QUEUED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if nsh_core::prelude::try_global::<crate::theme::ActiveWpTheme>().is_none() {
        return;
    }
    if QUEUED.with(|q| q.replace(true)) {
        return;
    }
    nsh_core::prelude::spawn(async {
        for bytes in [
            OPEN_SANS_LIGHT_TTF,
            OPEN_SANS_REGULAR_TTF,
            OPEN_SANS_SEMIBOLD_TTF,
            OPEN_SANS_BOLD_TTF,
        ] {
            let _ = nsh_core::prelude::register_font(bytes.to_vec()).await;
        }
    });
}

/// Windows Phone Type Ramp levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum WpTypeScale {
    /// Panorama hero title (`96pt`, Light 300, line-height `102pt`, lowercase).
    Panorama,
    /// Page title / Pivot tab header (`54pt`, Light 300, line-height `60pt`, lowercase).
    Header,
    /// Panorama section header (`34pt`, Light 300, line-height `40pt`, lowercase).
    Subheader,
    /// Dialog / List primary item / Group header (`24pt`, Light 300, line-height `28pt`).
    Title,
    /// Toggle label / AppBar menu item / Subhead (`20pt`, Regular 400, line-height `24pt`).
    Subtitle,
    /// Standard body / Input / Button text (`15pt`, Regular 400, line-height `20pt`).
    #[default]
    Body,
    /// `APPLICATION TITLE` uppercase kicker (`16pt`, Semibold 600, line-height `20pt`).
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
            Self::Panorama => 102.0,
            Self::Header => 60.0,
            Self::Subheader => 40.0,
            Self::Title => 28.0,
            Self::Subtitle => 24.0,
            Self::Body => 20.0,
            Self::Kicker => 20.0,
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

    /// Optical tracking (`letter-spacing` in `pt`) calibrated to Metro Type Ramp.
    pub const fn letter_spacing(self) -> f32 {
        match self {
            Self::Panorama => -1.5,
            Self::Header => -0.8,
            Self::Subheader => -0.4,
            Self::Title => -0.2,
            Self::Subtitle | Self::Body => 0.0,
            Self::Kicker => 0.8,
            Self::Caption => 0.1,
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
        102.0
    } else if (f - tokens::TYPE_HEADER).abs() < 0.5 {
        60.0
    } else if (f - tokens::TYPE_SUBHEADER).abs() < 0.5 {
        40.0
    } else if (f - tokens::TYPE_TITLE).abs() < 0.5 {
        28.0
    } else if (f - tokens::TYPE_SUBTITLE).abs() < 0.5 {
        24.0
    } else if (f - tokens::TYPE_BODY).abs() < 0.5 {
        20.0
    } else if (f - tokens::TYPE_KICKER).abs() < 0.5 {
        20.0
    } else if (f - tokens::TYPE_CAPTION).abs() < 0.5 {
        16.0
    } else {
        (f * 1.25).round().max(f + 2.0)
    };
    px(lh)
}

/// Applies the font family, size, line height, weight, optical tracking, and WP7/WP8
/// casing rules (`UPPERCASE` on `Kicker`, `lowercase` on `Panorama`/`Header`/`Subheader`)
/// of `scale` to `el`.
pub fn apply_type_ramp<E: Styled>(el: E, scale: WpTypeScale) -> E {
    let styled = el
        .font_family(scale.font_family())
        .font_weight(scale.font_weight())
        .text_size(px(scale.font_size()))
        .line_height(px(scale.line_height()))
        .letter_spacing(px(scale.letter_spacing()));
    match scale {
        WpTypeScale::Kicker => styled.uppercase(),
        WpTypeScale::Panorama | WpTypeScale::Header | WpTypeScale::Subheader => styled.lowercase(),
        _ => styled,
    }
}

/// Styles `el` as a `96pt` Light lowercase Panorama hero title (flush-left, tight line height).
pub fn panorama_title<E: Styled>(el: E) -> E {
    apply_type_ramp(el, WpTypeScale::Panorama)
}

/// Styles `el` as a `54pt` Light lowercase WP7/WP8 page/Pivot header.
pub fn header<E: Styled>(el: E) -> E {
    apply_type_ramp(el, WpTypeScale::Header)
}

/// Styles `el` as a `34pt` Light lowercase Panorama section header.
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

/// Styles `el` as an uppercase `16pt` Semibold `APPLICATION TITLE` kicker.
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
