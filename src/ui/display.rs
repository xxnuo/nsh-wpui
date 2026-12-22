//! Windows Phone (Metro & Modern UI) display controls:
//! - Typography ramp: [`Heading`], [`Subheader`], [`Title`], [`Subtitle`],
//!   [`Body`], [`Caption`], [`Code`], and [`Markdown`]
//! - Icon & Indicators: [`Icon`], [`Badge`], [`FilterChip`]
//! - Keycaps & Shortcuts: [`Kbd`], [`KbdGroup`], [`Shortcut`]
//! - People Hub Avatars: [`Avatar`], [`AvatarBadge`], [`AvatarGroup`], [`AvatarGroupCount`]
//! - Flat Borderless Surfaces: [`Card`], [`CardHeader`], [`CardTitle`],
//!   [`CardDescription`], [`CardAction`], [`CardContent`], [`CardFooter`],
//!   [`Panel`], [`Surface`], and [`ImageCard`]
//! - Layout & Dividers: [`AspectRatio`], [`Marquee`], [`Separator`]
//! - Empty / Instructional State: [`Empty`] ([`EmptyState`]), [`EmptyHeader`],
//!   [`EmptyMedia`], [`EmptyTitle`], [`EmptyDescription`], [`EmptyContent`]

use std::sync::atomic::{AtomicU8, Ordering};

use nsh_base::{
    TextViewLinkPressEvent, TextViewPart as Part, TextViewParts, avatar as base_avatar,
    avatar_group as base_avatar_group, text_view,
};
use nsh_core::{
    AccessibilityState, Checked,
    element::{ImageSrc, IntoProp, StyleRefinement, try_apple_keys},
    geometry::{Axis, Bounds},
    prelude::*,
};

use crate::foundation::icons::{ICON_SIZE, IconName, icon as wp_icon_svg};
use crate::foundation::motion::{duration_fast, loops_paused, press_tilt};
use crate::foundation::shorthand::ControlSize;
use crate::foundation::typography::{FONT_BODY, FONT_DISPLAY, FONT_MONO, WpTypeScale};
use crate::theme::WpThemeHandle;
use crate::tokens;

// ---------------------------------------------------------------------------
// Public Enums & Internal Helpers
// ---------------------------------------------------------------------------

/// Semantic color tone option for [`Icon`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum IconColor {
    /// Inherit text color from the enclosing component (default).
    #[default]
    Inherit,
    /// `PhoneForegroundBrush`.
    Foreground,
    /// `PhoneSubtleBrush`.
    Subtle,
    /// Dimmed foreground (`dim`).
    Dim,
    /// `PhoneAccentBrush`.
    Accent,
    /// High-contrast foreground over `accent` (`on_accent`).
    OnAccent,
    /// Error / destructive semantic brush (`danger`).
    Danger,
    /// Warning semantic brush (`warning`).
    Warning,
    /// Success semantic brush (`success`).
    Success,
    /// Info semantic brush (`info`).
    Info,
}

impl IconColor {
    fn resolve(self, t: WpThemeHandle) -> Option<AdaptiveColor> {
        match self {
            Self::Inherit => None,
            Self::Foreground => Some(t.foreground()),
            Self::Subtle => Some(t.subtle()),
            Self::Dim => Some(t.dim()),
            Self::Accent => Some(t.accent()),
            Self::OnAccent => Some(t.on_accent()),
            Self::Danger => Some(t.danger()),
            Self::Warning => Some(t.warning()),
            Self::Success => Some(t.success()),
            Self::Info => Some(t.info()),
        }
    }
}

/// Semantic color variant for [`Badge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum BadgeVariant {
    /// Neutral Metro surface with `control_border` outline.
    #[default]
    Default,
    /// `PhoneAccentBrush` highlight badge.
    Accent,
    /// Alias of [`BadgeVariant::Accent`].
    Primary,
    /// Success semantic status badge.
    Success,
    /// Warning semantic status badge.
    Warning,
    /// Danger / error semantic status badge.
    Danger,
    /// Informational semantic status badge.
    Info,
}

impl BadgeVariant {
    fn color(self, t: WpThemeHandle) -> AdaptiveColor {
        match self {
            Self::Default => t.control_border(),
            Self::Accent | Self::Primary => t.accent(),
            Self::Success => t.success(),
            Self::Warning => t.warning(),
            Self::Danger => t.danger(),
            Self::Info => t.info(),
        }
    }

    fn text_on_fill(self, t: WpThemeHandle) -> AdaptiveColor {
        match self {
            Self::Default => t.foreground(),
            Self::Accent | Self::Primary => t.on_accent(),
            _ => {
                let bg = self.color(t);
                AdaptiveColor::new(
                    crate::theme::on_accent_for(bg.light),
                    crate::theme::on_accent_for(bg.dark),
                )
            }
        }
    }
}

/// Size tier for [`Avatar`], [`AvatarBadge`], and [`AvatarGroupCount`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AvatarSize {
    /// Compact `24pt` People Hub tile.
    Sm,
    /// Standard `36pt` People Hub tile (default).
    #[default]
    Default,
    /// Large `48pt` People Hub tile.
    Lg,
    /// Hero `64pt` profile tile.
    Xl,
}

impl AvatarSize {
    fn side(self) -> f32 {
        match self {
            Self::Sm => 24.0,
            Self::Default => 36.0,
            Self::Lg => 48.0,
            Self::Xl => 64.0,
        }
    }

    fn text_size(self) -> f32 {
        match self {
            Self::Sm => 11.0,
            Self::Default => 14.0,
            Self::Lg => 18.0,
            Self::Xl => 24.0,
        }
    }

    fn badge_side(self) -> f32 {
        match self {
            Self::Sm => 8.0,
            Self::Default => 10.0,
            Self::Lg => 12.0,
            Self::Xl => 14.0,
        }
    }
}

/// Presence or status color for [`AvatarBadge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AvatarBadgeStatus {
    /// Active accent indicator.
    #[default]
    Accent,
    /// Online / available (`success`).
    Online,
    /// Away / busy (`warning`).
    Away,
    /// Do not disturb / error (`danger`).
    Busy,
    /// Offline (`dim`).
    Offline,
}

impl AvatarBadgeStatus {
    fn color(self, t: WpThemeHandle) -> AdaptiveColor {
        match self {
            Self::Accent => t.accent(),
            Self::Online => t.success(),
            Self::Away => t.warning(),
            Self::Busy => t.danger(),
            Self::Offline => t.dim(),
        }
    }
}

/// Semantic surface tone for [`Surface`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SurfaceLevel {
    /// `PhoneBackgroundBrush` (`#000000` / `#FFFFFF`).
    Background,
    /// Elevated flat tile surface (`#1A1A1A` / `#F2F2F2`, default).
    #[default]
    Surface,
    /// Recessed inset surface (`#282828` / `#E2E2E2`).
    Inset,
    /// `PhoneChromeBrush` (`#1F1F1F` / `#E6E6E6`).
    Chrome,
}

impl SurfaceLevel {
    fn bg(self, t: WpThemeHandle) -> AdaptiveColor {
        match self {
            Self::Background => t.background(),
            Self::Surface => t.surface(),
            Self::Inset => t.inset(),
            Self::Chrome => t.chrome(),
        }
    }
}

/// Visual framing variant for [`Panel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum PanelVariant {
    /// Flat borderless `surface` fill (default).
    #[default]
    Fill,
    /// Transparent canvas with `2px` `control_border` outline.
    Outline,
}

/// Visual framing variant for [`EmptyMedia`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum EmptyMediaVariant {
    /// Unframed media or icon (default).
    #[default]
    Default,
    /// `48pt` flat `0px` Metro surface tile enclosing the icon.
    Icon,
}

#[derive(Clone, Copy)]
struct AvatarContext {
    size: Prop<AvatarSize>,
    circle: Prop<bool>,
}

static APPLE_KEYS: AtomicU8 = AtomicU8::new(0);

fn is_apple_platform() -> bool {
    match try_apple_keys() {
        Some(apple) => {
            APPLE_KEYS.store(if apple { 2 } else { 1 }, Ordering::Relaxed);
            apple
        }
        None => match APPLE_KEYS.load(Ordering::Relaxed) {
            1 => false,
            2 => true,
            _ => cfg!(any(target_os = "macos", target_os = "ios")),
        },
    }
}

fn format_shortcut(keys: &str) -> String {
    let apple = is_apple_platform();
    keys.split(['+', '-', ' '])
        .filter(|k| !k.is_empty())
        .map(|raw| {
            let key = raw.to_lowercase();
            match (key.as_str(), apple) {
                ("mod", true) | ("cmd" | "command" | "meta" | "⌘", _) => "cmd".to_owned(),
                ("mod", false) | ("control" | "⌃", _) => "ctrl".to_owned(),
                ("alt" | "option" | "⌥", true) => "option".to_owned(),
                ("option" | "⌥", false) => "alt".to_owned(),
                ("escape", _) => "esc".to_owned(),
                ("return", _) => "enter".to_owned(),
                ("delete", false) => "del".to_owned(),
                ("del", true) => "delete".to_owned(),
                ("⇧", _) => "shift".to_owned(),
                _ => key,
            }
        })
        .collect::<Vec<_>>()
        .join("-")
}

fn kbd_cap(t: WpThemeHandle, key_text: impl IntoReactive<SharedString>) -> View {
    view()
        .role(AccessibilityRole::KeyboardKey)
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .h(px(22.0))
        .min_w(px(22.0))
        .px(px(tokens::SPACE_1 * 1.5))
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::HAIRLINE))
        .border_color(move || t.control_border())
        .bg(move || t.inset())
        .child(
            text(key_text)
                .font_family(FONT_MONO)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(tokens::TYPE_CAPTION))
                .tabular_nums()
                .text_color(move || t.foreground()),
        )
}

fn wp_prose_parts(t: WpThemeHandle) -> TextViewParts {
    let heading_style = |size: f32, lh: f32| {
        move |s: StyleRefinement| {
            s.font_family(FONT_DISPLAY)
                .font_weight(FontWeight::LIGHT)
                .text_size(px(size))
                .line_height(px(lh))
                .text_color(move || t.foreground())
        }
    };
    TextViewParts::new()
        .part(Part::Root, move |s| {
            s.gap(px(tokens::SPACE_3))
                .font_family(FONT_BODY)
                .text_size(px(tokens::TYPE_BODY))
                .line_height(px(22.0))
                .text_color(move || t.foreground())
        })
        .part(Part::Heading1, heading_style(tokens::TYPE_HEADER, 52.0))
        .part(Part::Heading2, heading_style(tokens::TYPE_SUBHEADER, 40.0))
        .part(Part::Heading3, heading_style(tokens::TYPE_TITLE, 28.0))
        .part(Part::Heading4, heading_style(tokens::TYPE_SUBTITLE, 24.0))
        .part(Part::Heading5, heading_style(tokens::TYPE_BODY, 20.0))
        .part(Part::Heading6, heading_style(tokens::TYPE_KICKER, 18.0))
        .part(Part::Link, move |s| s.text_color(move || t.accent()))
        .part(Part::Strong, move |s| s.text_color(move || t.foreground()))
        .part(Part::Code, move |s| {
            s.font_family(FONT_MONO)
                .text_size(px(13.0))
                .tabular_nums()
                .bg(move || t.inset())
        })
        .part(Part::Keyboard, move |s| {
            s.font_family(FONT_MONO)
                .text_size(px(tokens::TYPE_CAPTION))
                .bg(move || t.inset())
        })
        .part(Part::CodeBlock, move |s| {
            s.rounded(px(tokens::RADIUS))
                .border_1()
                .border_color(move || t.border())
                .bg(move || t.surface())
        })
        .part(Part::CodeBlockCode, |s| {
            s.font_family(FONT_MONO)
                .text_size(px(13.0))
                .line_height(px(20.0))
                .tabular_nums()
                .p(px(tokens::SPACE_3))
        })
        .part(Part::Blockquote, move |s| {
            s.border_color(move || t.accent())
                .text_color(move || t.subtle())
        })
        .part(Part::Alert, |s| s.rounded(px(tokens::RADIUS)))
        .part(Part::ListMarker, move |s| s.text_color(move || t.subtle()))
        .part(Part::TaskMarker, move |s| {
            s.size(px(16.0))
                .mt(px(3.0))
                .rounded(px(tokens::RADIUS))
                .border(px(tokens::BORDER))
                .border_color(move || t.control_border())
                .bg(AdaptiveColor::TRANSPARENT)
        })
        .part(Part::TaskMarkerChecked, move |s| {
            s.bg(move || t.accent())
                .border_color(move || t.accent())
                .text_color(move || t.on_accent())
        })
        .part(Part::Table, move |s| {
            s.rounded(px(tokens::RADIUS))
                .border_color(move || t.border())
        })
        .part(Part::TableHead, move |s| s.bg(move || t.surface()))
        .part(Part::TableRow, move |s| s.border_color(move || t.border()))
        .part(Part::TableCell, |s| {
            s.text_size(px(tokens::TYPE_BODY)).line_height(px(20.0))
        })
        .part(Part::TableHeaderCell, move |s| {
            s.font_weight(FontWeight::SEMIBOLD)
                .text_color(move || t.foreground())
        })
        .part(Part::Rule, move |s| s.border_color(move || t.border()))
        .part(Part::Highlight, move |s| s.bg(move || t.accent().opacity(0.24)))
        .part(Part::Footnotes, move |s| {
            s.text_size(px(tokens::TYPE_CAPTION))
                .text_color(move || t.subtle())
        })
}

mod components {
    use super::*;

    /// Props shared by the Windows Phone type ramp components ([`Heading`],
    /// [`Subheader`], [`Title`], [`Subtitle`], [`Body`], [`Caption`], [`Code`]).
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct TypeProps {
        /// Optional text string (rendered alongside or instead of `children`).
        #[prop(default)]
        pub text: Prop<Option<SharedString>>,
        /// Optional override of the [`WpTypeScale`] tier.
        #[prop(default)]
        pub scale: Prop<Option<WpTypeScale>>,
        /// Enables `tabular-nums` alignment for numeric counters, timers, and columns.
        #[prop(default)]
        pub numeric: Prop<bool>,
        /// Forces authentic Windows Phone lowercase styling on the text.
        #[prop(default)]
        pub lowercase: Prop<bool>,
        /// Forces uppercase styling (for `APPLICATION TITLE` kickers and labels).
        #[prop(default)]
        pub uppercase: Prop<bool>,
        /// Text content or inline spans.
        pub children: Prop<Children>,
    }

    fn wp_type_element(
        props: TypeProps,
        default_scale: WpTypeScale,
        role: Option<AccessibilityRole>,
        color: impl Fn() -> AdaptiveColor + 'static,
    ) -> Text {
        let text_prop = props.text;
        let scale_prop = props.scale;
        let numeric = props.numeric;
        let lower = props.lowercase;
        let upper = props.uppercase;
        let effective = move || scale_prop.get().unwrap_or(default_scale);

        let mut el = text(move || text_prop.get().unwrap_or_default())
            .font_family(move || SharedString::from(effective().font_family()))
            .style_with(move |s| s.font_weight(effective().font_weight()))
            .text_size(move || px(effective().font_size()))
            .line_height(move || px(effective().line_height()))
            .text_color(color)
            .style_when(move || numeric.get(), |s| s.tabular_nums())
            .style_when(move || lower.get(), |s| s.lowercase())
            .style_when(
                move || upper.get() || (!lower.get() && effective() == WpTypeScale::Kicker),
                |s| s.uppercase(),
            )
            .child(props.children);
        if let Some(r) = role {
            el = el.role(r);
        }
        el
    }

    /// Windows Phone Page / Pivot Header (`46pt` Light `300`, `52pt` line height).
    #[component]
    pub fn Heading(props: TypeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        wp_type_element(
            props,
            WpTypeScale::Header,
            Some(AccessibilityRole::Header),
            move || t.foreground(),
        )
    }

    /// Windows Phone Panorama Section Subheader (`34pt` Light `300`, `40pt` line height).
    #[component]
    pub fn Subheader(props: TypeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        wp_type_element(
            props,
            WpTypeScale::Subheader,
            Some(AccessibilityRole::Header),
            move || t.foreground(),
        )
    }

    /// Windows Phone Dialog / List Group Title (`24pt` Light `300`, `28pt` line height).
    #[component]
    pub fn Title(props: TypeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        wp_type_element(
            props,
            WpTypeScale::Title,
            Some(AccessibilityRole::Header),
            move || t.foreground(),
        )
    }

    /// Windows Phone Subtitle / Toggle Label (`20pt` Regular `400`, `24pt` line height).
    #[component]
    pub fn Subtitle(props: TypeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        wp_type_element(props, WpTypeScale::Subtitle, None, move || t.foreground())
    }

    /// Windows Phone Body Copy (`15pt` Regular `400`, `20pt` line height).
    #[component]
    pub fn Body(props: TypeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        wp_type_element(props, WpTypeScale::Body, None, move || t.foreground())
    }

    /// Windows Phone Caption / Subtle Metadata (`12pt` Regular `400`, `16pt` line height, `PhoneSubtleBrush`).
    #[component]
    pub fn Caption(props: TypeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        wp_type_element(props, WpTypeScale::Caption, None, move || t.subtle())
    }

    /// Inline monospace code span styled on the recessed Metro `inset` surface with `tabular_nums()`.
    #[component]
    pub fn Code(props: TypeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let text_prop = props.text;
        text(move || text_prop.get().unwrap_or_default())
            .font_family(FONT_MONO)
            .text_size(px(13.0))
            .line_height(px(18.0))
            .tabular_nums()
            .px(px(tokens::SPACE_1))
            .rounded(px(tokens::RADIUS))
            .bg(move || t.inset())
            .text_color(move || t.foreground())
            .child(props.children)
    }

    /// Props of [`Markdown`].
    #[derive(Clone, PartialEq, Props)]
    pub struct MarkdownProps {
        /// CommonMark / GFM source text rendered using Windows Phone theme tokens.
        pub source: Prop<SharedString>,
        /// Allows selecting and copying text inside the rendered document (`true` by default).
        #[prop(default = true)]
        pub selectable: Prop<bool>,
    }

    /// Events emitted by [`Markdown`].
    #[derive(Debug, Clone, PartialEq, Event)]
    pub enum MarkdownEvent {
        /// Emitted with the target URL when a link inside the document is pressed.
        #[args(url)]
        LinkPress(SharedString),
    }

    /// Renders CommonMark / GFM `source` styled with Windows Phone typography and
    /// semantic theme colors (`PhoneAccentBrush` links, `surface` code blocks, `0px` corners).
    #[component]
    pub fn Markdown(props: MarkdownProps, cx: Scope<MarkdownEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        provide_context(wp_prose_parts(t));
        text_view()
            .markdown(move || Some(props.source.get()))
            .selectable(props.selectable)
            .on_link_press(move |event: &TextViewLinkPressEvent| {
                cx.emit(MarkdownEvent::LinkPress(SharedString::from(
                    event.url.to_string(),
                )))
            })
    }

    /// Props of [`Icon`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct IconProps {
        /// Official `WindowsIcons` glyph name (e.g. `"home"`, `"search"`, `"settings"`).
        #[prop(default = IconName::Info)]
        pub name: Prop<IconName>,
        /// Width and height in points (`20.0` by default).
        #[prop(default = ICON_SIZE)]
        pub size: Prop<f32>,
        /// Semantic tint (`inherit` by default, or `foreground`, `subtle`, `accent`, etc.).
        #[prop(default)]
        pub color: Prop<IconColor>,
        /// Optional accessible description; when omitted the icon is treated as decorative.
        #[prop(default)]
        pub label: Prop<Option<SharedString>>,
    }

    /// Renders an official monochrome `WindowsIcons` glyph inheriting the surrounding
    /// text color (`currentColor`) or a semantic [`IconColor`].
    #[component]
    pub fn Icon(props: IconProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let name = props.name;
        let size = props.size;
        let color = props.color;
        let label = props.label;

        svg(move || ImageSrc::svg_markup(&name.get().svg_markup()))
            .size(move || px(size.get()))
            .flex_shrink_0()
            .style_when(
                move || color.get() != IconColor::Inherit,
                move |s| {
                    s.text_color(move || {
                        color
                            .get()
                            .resolve(t)
                            .unwrap_or_else(|| t.foreground())
                    })
                },
            )
            .accessible(move || label.get().is_some())
            .accessibility_elements_hidden(move || label.get().is_none())
            .role(AccessibilityRole::Image)
            .label(move || label.get().unwrap_or_default())
    }

    /// Props of [`Badge`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct BadgeProps {
        /// Short status or count text (optional when children are passed).
        #[prop(default)]
        pub label: Prop<Option<SharedString>>,
        /// Semantic color variant (`default`, `accent`, `primary`, `success`, `warning`, `danger`, `info`).
        #[prop(default)]
        pub variant: Prop<BadgeVariant>,
        /// Renders an outlined `0px` badge instead of a solid fill.
        #[prop(default)]
        pub outline: Prop<bool>,
        /// Badge size tier (`sm`, `md`, `lg`).
        #[prop(default)]
        pub size: Prop<ControlSize>,
        /// Uses `tabular-nums` spacing for numeric counters.
        #[prop(default = true)]
        pub numeric: Prop<bool>,
        /// Preserves the original letter casing (default `true`); set to `false` to uppercase `label`.
        #[prop(default = true)]
        pub preserve_case: Prop<bool>,
        /// Optional child content.
        pub children: Prop<Children>,
    }

    /// Sharp `0px` Metro status or counter badge.
    #[component]
    pub fn Badge(props: BadgeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let label = props.label;
        let variant = props.variant;
        let outline = props.outline;
        let size = props.size;
        let numeric = props.numeric;
        let preserve_case = props.preserve_case;

        view()
            .flex_row()
            .flex_shrink_0()
            .self_start()
            .items_center()
            .justify_center()
            .h(move || {
                px(match size.get() {
                    ControlSize::Small => 18.0,
                    ControlSize::Medium => 22.0,
                    ControlSize::Large => 26.0,
                })
            })
            .px(move || {
                px(match size.get() {
                    ControlSize::Small => tokens::SPACE_1,
                    ControlSize::Medium => tokens::SPACE_2,
                    ControlSize::Large => tokens::SPACE_3,
                })
            })
            .rounded(px(tokens::RADIUS))
            .border(px(tokens::HAIRLINE))
            .border_color(move || {
                if outline.get() || variant.get() == BadgeVariant::Default {
                    variant.get().color(t)
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .bg(move || {
                if outline.get() {
                    AdaptiveColor::TRANSPARENT
                } else if variant.get() == BadgeVariant::Default {
                    t.surface()
                } else {
                    variant.get().color(t)
                }
            })
            .text_color(move || {
                if outline.get() {
                    if variant.get() == BadgeVariant::Default {
                        t.foreground()
                    } else {
                        variant.get().color(t)
                    }
                } else {
                    variant.get().text_on_fill(t)
                }
            })
            .font_family(FONT_BODY)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(move || {
                px(match size.get() {
                    ControlSize::Large => 13.0,
                    _ => tokens::TYPE_CAPTION,
                })
            })
            .style_when(move || numeric.get(), |s| s.tabular_nums())
            .child(dynamic(move || {
                label.get().map(|l| {
                    text(l)
                        .style_when(move || !preserve_case.get(), |s| s.uppercase())
                        .letter_spacing(px(0.3))
                        .into_element()
                })
            }))
            .child(props.children)
    }

    /// Props of [`FilterChip`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct FilterChipProps {
        /// Filter category label (e.g. `"status"`, `"unread"`).
        #[prop(default)]
        pub label: Prop<SharedString>,
        /// Optional applied value text shown after `label:` (e.g. `"active"`).
        #[prop(default)]
        pub value_text: Prop<Option<SharedString>>,
        /// Controlled selected state; omit to manage state internally from `default_selected`.
        #[prop(default)]
        pub selected: Prop<Option<bool>>,
        /// Initial selected state when `selected` is omitted (uncontrolled).
        #[prop(default)]
        pub default_selected: Prop<bool>,
        /// Displays an explicit dismiss (`×`) button on the chip that emits `Dismiss`/`Clear`.
        #[prop(default)]
        pub dismissible: Prop<bool>,
        /// Optional leading Windows Phone icon.
        #[prop(default)]
        pub icon: Prop<Option<IconName>>,
        /// Size tier (`sm`, `md`, `lg`).
        #[prop(default)]
        pub size: Prop<ControlSize>,
        /// Disables chip toggling and dismissal.
        #[prop(default)]
        pub disabled: Prop<bool>,
        /// Accessible name read by screen readers.
        #[prop(default)]
        pub accessibility_label: Prop<Option<SharedString>>,
    }

    /// Events emitted by [`FilterChip`].
    #[derive(Debug, Clone, PartialEq, Event)]
    pub enum FilterChipEvent {
        /// Emitted when the chip is toggled with the new `selected` boolean.
        #[args(selected)]
        Change(bool),
        /// Emitted when the chip is pressed.
        Press,
        /// Emitted when the dismiss button is clicked.
        Dismiss,
        /// Alias of [`FilterChipEvent::Dismiss`].
        Clear,
    }

    /// Interactive sharp `0px` Metro filter chip supporting controlled/uncontrolled
    /// toggle selection and optional dismiss button.
    #[component]
    pub fn FilterChip(props: FilterChipProps, cx: Scope<FilterChipEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let label = props.label;
        let value_text = props.value_text;
        let selected_prop = props.selected;
        let dismissible = props.dismissible;
        let glyph = props.icon;
        let size = props.size;
        let disabled = props.disabled;

        let own = signal(
            props.default_selected.get_untracked() || props.value_text.get_untracked().is_some(),
        );
        let is_selected = computed(move || selected_prop.get().unwrap_or_else(|| own.get()));

        let height = move || match size.get() {
            ControlSize::Small => 28.0,
            ControlSize::Medium => 36.0,
            ControlSize::Large => 44.0,
        };

        view()
            .flex_row()
            .flex_shrink_0()
            .self_start()
            .items_center()
            .h(move || px(height()))
            .rounded(px(tokens::RADIUS))
            .border(px(tokens::BORDER))
            .border_color(move || {
                if is_selected.get() {
                    t.accent()
                } else {
                    t.control_border()
                }
            })
            .bg(move || {
                if is_selected.get() {
                    t.accent()
                } else {
                    t.surface()
                }
            })
            .text_color(move || {
                if is_selected.get() {
                    t.on_accent()
                } else {
                    t.foreground()
                }
            })
            .transition()
            .duration(duration_fast)
            .child(
                view()
                    .role(AccessibilityRole::Button)
                    .disabled(disabled)
                    .accessibility_state(move || AccessibilityState {
                        pressed: Some(if is_selected.get() {
                            Checked::True
                        } else {
                            Checked::False
                        }),
                        ..AccessibilityState::default()
                    })
                    .label(move || {
                        props.accessibility_label.get().unwrap_or_else(|| {
                            match value_text.get() {
                                Some(v) => SharedString::from(format!("{}: {v}", label.get())),
                                None => label.get(),
                            }
                        })
                    })
                    .flex_row()
                    .items_center()
                    .h_full()
                    .px(px(tokens::SPACE_3))
                    .gap(px(tokens::SPACE_2))
                    .cursor_pointer()
                    .active(move |s| press_tilt(s, move || disabled.get()))
                    .disabled_style(move |s| {
                        s.text_color(move || t.disabled())
                            .cursor(Cursor::Default)
                            .scale(1.0)
                    })
                    .on_press(move || {
                        let next = !is_selected.get_untracked();
                        if selected_prop.get_untracked().is_none() {
                            own.set(next);
                        }
                        cx.emit(FilterChipEvent::Change(next));
                        cx.emit(FilterChipEvent::Press);
                    })
                    .child(dynamic(move || {
                        glyph
                            .get()
                            .map(|name| wp_icon_svg(name).size(px(14.0)).into_element())
                    }))
                    .child(
                        text(move || match value_text.get() {
                            Some(v) => SharedString::from(format!("{}: {v}", label.get())),
                            None => label.get(),
                        })
                        .font_family(FONT_BODY)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(13.0))
                        .lowercase(),
                    ),
            )
            .child(dynamic(move || {
                dismissible.get().then(|| {
                    view()
                        .role(AccessibilityRole::Button)
                        .disabled(disabled)
                        .label("Dismiss")
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .h_full()
                        .px(px(tokens::SPACE_2))
                        .border_s(px(tokens::HAIRLINE))
                        .border_color(move || {
                            if is_selected.get() {
                                t.on_accent().opacity(0.35)
                            } else {
                                t.border()
                            }
                        })
                        .cursor_pointer()
                        .hover(move |s| s.bg(move || t.contrast_bg().opacity(0.18)))
                        .on_press(move || {
                            cx.emit(FilterChipEvent::Dismiss);
                            cx.emit(FilterChipEvent::Clear);
                        })
                        .child(wp_icon_svg(IconName::Close).size(px(12.0)))
                        .into_element()
                })
            }))
    }

    /// Props of [`Kbd`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct KbdProps {
        /// Key label (e.g. `"Ctrl"`, `"Esc"`, `"F2"`).
        #[prop(default)]
        pub key: Prop<Option<SharedString>>,
        /// Optional Windows Phone icon inside the keycap.
        #[prop(default)]
        pub icon: Prop<Option<IconName>>,
        /// Override accessible label read by screen readers.
        #[prop(default)]
        pub accessibility_label: Prop<Option<SharedString>>,
        /// Optional additional content inside the keycap.
        pub children: Prop<Children>,
    }

    /// Sharp `0px` Metro keyboard keycap for desktop Zune / Metro shortcuts.
    #[component]
    pub fn Kbd(props: KbdProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let key_prop = props.key;
        let glyph = props.icon;

        view()
            .accessible(true)
            .role(AccessibilityRole::KeyboardKey)
            .label(move || {
                props
                    .accessibility_label
                    .get()
                    .or_else(|| key_prop.get())
                    .unwrap_or_default()
            })
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .h(px(22.0))
            .min_w(px(22.0))
            .px(px(tokens::SPACE_1 * 1.5))
            .gap(px(tokens::SPACE_1))
            .rounded(px(tokens::RADIUS))
            .border(px(tokens::HAIRLINE))
            .border_color(move || t.control_border())
            .bg(move || t.inset())
            .text_color(move || t.foreground())
            .font_family(FONT_MONO)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(tokens::TYPE_CAPTION))
            .child(dynamic(move || {
                glyph
                    .get()
                    .map(|name| wp_icon_svg(name).size(px(12.0)).into_element())
            }))
            .child(dynamic(move || {
                key_prop
                    .get()
                    .map(|k| text(k).tabular_nums().into_element())
            }))
            .child(props.children)
    }

    /// Props of [`KbdGroup`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct KbdGroupProps {
        /// Keycaps and separators arranged in a row.
        pub children: Prop<Children>,
    }

    /// Horizontal row of [`Kbd`] keycaps forming a shortcut chord.
    #[component]
    pub fn KbdGroup(props: KbdGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        view()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .gap(px(tokens::SPACE_1))
            .child(props.children)
    }

    /// Props of [`Shortcut`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct ShortcutProps {
        /// Key chord string separated by `-`, `+`, or spaces (e.g. `"mod-shift-p"`).
        pub keys: Prop<SharedString>,
    }

    /// Renders a platform-normalized Metro shortcut chord (`"mod-shift-p"`) as sharp keycaps.
    #[component]
    pub fn Shortcut(props: ShortcutProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let keys = props.keys;
        let parts = move || -> Vec<SharedString> {
            format_shortcut(&keys.get())
                .split('-')
                .filter(|s| !s.is_empty())
                .map(|k| SharedString::from(k.to_owned()))
                .collect()
        };

        view()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .gap(px(tokens::SPACE_1))
            .accessible(true)
            .label(move || SharedString::from(parts().join(" ")))
            .child(each(
                parts,
                |k: &SharedString| k.clone(),
                move |k, _| kbd_cap(t, move || k.get()),
            ))
    }

    /// Props of [`Avatar`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct AvatarProps {
        /// Person's display name (used for initials fallback and accessibility).
        #[prop(default)]
        pub name: Prop<Option<SharedString>>,
        /// Image source URL, asset URI, or data URI.
        #[prop(default)]
        pub src: Prop<Option<ImageSrc>>,
        /// Explicit fallback string overriding derived initials.
        #[prop(default)]
        pub fallback: Prop<Option<SharedString>>,
        /// Accessible alt description overriding `name`.
        #[prop(default)]
        pub alt: Prop<Option<SharedString>>,
        /// People Hub tile size (`sm`, `default`, `lg`, `xl`).
        #[prop(default)]
        pub size: Prop<AvatarSize>,
        /// Renders a circular avatar when `true`; square WP People Hub tile (`0px`) by default.
        #[prop(default)]
        pub circle: Prop<bool>,
        /// Optional overlay badges (e.g. [`AvatarBadge`]).
        pub children: Prop<Children>,
    }

    fn avatar_initials(name: &str) -> SharedString {
        let mut words = name.split_whitespace();
        let Some(first) = words.next() else {
            return SharedString::default();
        };
        let lead = |word: &str| word.chars().next();
        let picked: String = match words.next() {
            Some(second) => lead(first).into_iter().chain(lead(second)).collect(),
            None => {
                let cased = lead(first).is_some_and(|c| c.is_lowercase() || c.is_uppercase());
                first.chars().take(if cased { 2 } else { 1 }).collect()
            }
        };
        SharedString::from(picked.to_uppercase())
    }

    /// Square Windows Phone People Hub contact tile avatar (or optional `circle` shape)
    /// with automatic initials fallback and status badge support.
    #[component]
    pub fn Avatar(props: AvatarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let size = props.size;
        let circle = props.circle;
        let name = props.name;
        let fallback = props.fallback;

        provide_context(AvatarContext { size, circle });

        let radius = move || {
            if circle.get() {
                px(size.get().side() * 0.5)
            } else {
                px(tokens::RADIUS)
            }
        };

        base_avatar()
            .name(name)
            .src(props.src)
            .accessibility_label(props.alt)
            .relative()
            .flex_shrink_0()
            .overflow_hidden()
            .size(move || px(size.get().side()))
            .rounded(radius)
            .bg(move || t.accent())
            .image_style(move |s| s.object_fit(ResizeMode::Cover).rounded(radius))
            .fallback_style(move |s| {
                s.flex_row()
                    .items_center()
                    .justify_center()
                    .bg(move || t.accent())
                    .font_family(FONT_BODY)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(move || px(size.get().text_size()))
                    .text_color(move || t.on_accent())
            })
            .fallback(text(move || {
                fallback
                    .get()
                    .unwrap_or_else(|| avatar_initials(&name.get().unwrap_or_default()))
            }))
            .child(props.children)
    }

    /// Props of [`AvatarBadge`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct AvatarBadgeProps {
        /// Presence / status color (`accent`, `online`, `away`, `busy`, `offline`).
        #[prop(default)]
        pub status: Prop<AvatarBadgeStatus>,
        /// Optional small glyph inside the badge.
        #[prop(default)]
        pub icon: Prop<Option<IconName>>,
        /// Custom content inside the badge.
        pub children: Prop<Children>,
    }

    /// Corner presence badge anchored to the bottom-right of an [`Avatar`].
    #[component]
    pub fn AvatarBadge(props: AvatarBadgeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let ctx = use_context::<AvatarContext>();
        let status = props.status;
        let glyph = props.icon;

        let side = move || {
            ctx.map_or(AvatarSize::Default, |c| c.size.get())
                .badge_side()
        };
        let is_circle = move || ctx.is_some_and(|c| c.circle.get());

        view()
            .absolute()
            .bottom_0()
            .right_0()
            .z_index(1)
            .flex_row()
            .items_center()
            .justify_center()
            .size(move || px(side()))
            .rounded(move || {
                if is_circle() {
                    px(side() * 0.5)
                } else {
                    px(tokens::RADIUS)
                }
            })
            .border(px(tokens::BORDER))
            .border_color(move || t.background())
            .bg(move || status.get().color(t))
            .text_color(move || t.on_accent())
            .child(dynamic(move || {
                glyph
                    .get()
                    .map(|name| wp_icon_svg(name).size(px((side() - 4.0).max(6.0))).into_element())
            }))
            .child(props.children)
    }

    /// Props of [`AvatarGroup`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct AvatarGroupProps {
        /// Maximum number of avatars shown before truncating (`4` by default).
        #[prop(default = 4)]
        pub limit: Prop<u32>,
        /// Total count represented by the group (when children only include visible ones).
        #[prop(default)]
        pub total: Prop<Option<u32>>,
        /// Accessible description of the group.
        #[prop(default)]
        pub accessibility_label: Prop<Option<SharedString>>,
        /// [`Avatar`] and optional [`AvatarGroupCount`] children.
        pub children: Prop<Children>,
    }

    /// Row of Windows Phone People Hub [`Avatar`] tiles.
    #[component]
    pub fn AvatarGroup(props: AvatarGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        base_avatar_group()
            .limit(props.limit)
            .total(props.total)
            .accessibility_label(props.accessibility_label)
            .flex_row()
            .items_center()
            .gap(px(tokens::SPACE_1))
            .child(props.children)
    }

    /// Props of [`AvatarGroupCount`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct AvatarGroupCountProps {
        /// Overflow count text (e.g. `"+4"`).
        #[prop(default)]
        pub count: Prop<Option<SharedString>>,
        /// Tile size matching the sibling avatars.
        #[prop(default)]
        pub size: Prop<AvatarSize>,
        /// Renders a circular tile when `true`; square `0px` by default.
        #[prop(default)]
        pub circle: Prop<bool>,
        /// Optional icon shown instead of or alongside `count`.
        #[prop(default)]
        pub icon: Prop<Option<IconName>>,
        /// Optional child content.
        pub children: Prop<Children>,
    }

    /// Overflow counter tile placed at the end of an [`AvatarGroup`].
    #[component]
    pub fn AvatarGroupCount(props: AvatarGroupCountProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let count = props.count;
        let size = props.size;
        let circle = props.circle;
        let glyph = props.icon;

        view()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(move || px(size.get().side()))
            .rounded(move || {
                if circle.get() {
                    px(size.get().side() * 0.5)
                } else {
                    px(tokens::RADIUS)
                }
            })
            .bg(move || t.inset())
            .text_color(move || t.foreground())
            .font_family(FONT_BODY)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(move || px(size.get().text_size() * 0.85))
            .tabular_nums()
            .child(dynamic(move || {
                glyph
                    .get()
                    .map(|name| wp_icon_svg(name).size(px(16.0)).into_element())
            }))
            .child(dynamic(move || {
                count.get().map(|c| text(c).into_element())
            }))
            .child(props.children)
    }

    /// Props of [`Card`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct CardProps {
        /// Optional `3px` left `PhoneAccentBrush` bar.
        #[prop(default)]
        pub accent_bar: Prop<bool>,
        /// Optional `1px` subtle hairline border (off by default for flat Metro borderless surfaces).
        #[prop(default)]
        pub bordered: Prop<bool>,
        /// Card parts ([`CardHeader`], [`CardContent`], [`CardFooter`], or custom content).
        pub children: Prop<Children>,
    }

    /// Flat, borderless `0px` Windows Phone card surface with zero drop-shadow and
    /// an optional `3px` left accent bar.
    #[component]
    pub fn Card(props: CardProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let accent_bar = props.accent_bar;
        let bordered = props.bordered;

        view()
            .flex_col()
            .min_w(px(0.0))
            .gap(px(tokens::SPACE_3))
            .py(px(tokens::SPACE_4))
            .rounded(px(tokens::RADIUS))
            .bg(move || t.surface())
            .text_color(move || t.foreground())
            .style_when(
                move || bordered.get() && !accent_bar.get(),
                move |s| s.border(px(tokens::HAIRLINE)).border_color(move || t.border()),
            )
            .style_when(
                move || accent_bar.get(),
                move |s| {
                    s.border_s(px(tokens::ACCENT_BAR))
                        .border_color(move || t.accent())
                },
            )
            .child(props.children)
    }

    /// Props of [`CardHeader`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct CardHeaderProps {
        /// Optional [`CardAction`] placed on the top-right edge of the header.
        #[prop(default)]
        pub action: Prop<Option<Slot>>,
        /// [`CardTitle`] and [`CardDescription`] children.
        pub children: Prop<Children>,
    }

    /// Header block inside a [`Card`], aligning title/description with an optional top-right [`CardAction`].
    #[component]
    pub fn CardHeader(props: CardHeaderProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let action = props.action;
        view()
            .flex_row()
            .items_start()
            .justify_between()
            .gap(px(tokens::SPACE_3))
            .px(px(tokens::SPACE_4))
            .child(
                view()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.0))
                    .gap(px(tokens::SPACE_1))
                    .child(props.children),
            )
            .child(action.place(|slot| slot))
    }

    /// Props of [`CardTitle`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct CardTitleProps {
        /// Optional title text.
        #[prop(default)]
        pub title: Prop<Option<SharedString>>,
        /// Optional inline content.
        pub children: Prop<Children>,
    }

    /// Title inside a [`CardHeader`].
    #[component]
    pub fn CardTitle(props: CardTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let title = props.title;
        text(move || title.get().unwrap_or_default())
            .role(AccessibilityRole::Header)
            .font_family(FONT_DISPLAY)
            .font_weight(FontWeight::LIGHT)
            .text_size(px(tokens::TYPE_TITLE))
            .line_height(px(28.0))
            .text_color(move || t.foreground())
            .child(props.children)
    }

    /// Props of [`CardDescription`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct CardDescriptionProps {
        /// Optional description text.
        #[prop(default)]
        pub description: Prop<Option<SharedString>>,
        /// Optional inline content.
        pub children: Prop<Children>,
    }

    /// Muted description line inside a [`CardHeader`].
    #[component]
    pub fn CardDescription(props: CardDescriptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let description = props.description;
        text(move || description.get().unwrap_or_default())
            .font_family(FONT_BODY)
            .text_size(px(tokens::TYPE_BODY))
            .line_height(px(20.0))
            .text_color(move || t.subtle())
            .child(props.children)
    }

    /// Props shared by [`CardAction`], [`CardContent`], and [`CardFooter`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct CardPartProps {
        /// Child content inside the card section.
        pub children: Prop<Children>,
    }

    /// Top-right action slot container passed to [`CardHeader`]'s `action` prop.
    #[component]
    pub fn CardAction(props: CardPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        view()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .self_start()
            .child(props.children)
    }

    /// Main body container of a [`Card`].
    #[component]
    pub fn CardContent(props: CardPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        view()
            .flex_col()
            .min_w(px(0.0))
            .gap(px(tokens::SPACE_2))
            .px(px(tokens::SPACE_4))
            .child(props.children)
    }

    /// Bottom action row of a [`Card`].
    #[component]
    pub fn CardFooter(props: CardPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        view()
            .flex_row()
            .items_center()
            .justify_end()
            .gap(px(tokens::SPACE_2))
            .px(px(tokens::SPACE_4))
            .pt(px(tokens::SPACE_3))
            .border_t(px(tokens::HAIRLINE))
            .border_color(move || t.border())
            .child(props.children)
    }

    /// Props of [`Panel`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct PanelProps {
        /// Section title displayed at the top of the panel.
        #[prop(default)]
        pub title: Prop<Option<SharedString>>,
        /// Visual framing (`fill` or `outline`).
        #[prop(default)]
        pub variant: Prop<PanelVariant>,
        /// Optional `3px` left `PhoneAccentBrush` bar.
        #[prop(default)]
        pub accent_bar: Prop<bool>,
        /// Content inside the panel.
        pub children: Prop<Children>,
    }

    /// Titled flat Metro section panel (`0px` radius, zero drop-shadow).
    #[component]
    pub fn Panel(props: PanelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let title = props.title;
        let variant = props.variant;
        let accent_bar = props.accent_bar;

        view()
            .flex_col()
            .min_w(px(0.0))
            .gap(px(tokens::SPACE_3))
            .p(px(tokens::SPACE_4))
            .rounded(px(tokens::RADIUS))
            .bg(move || match variant.get() {
                PanelVariant::Fill => t.surface(),
                PanelVariant::Outline => AdaptiveColor::TRANSPARENT,
            })
            .style_when(
                move || variant.get() == PanelVariant::Outline && !accent_bar.get(),
                move |s| {
                    s.border(px(tokens::BORDER))
                        .border_color(move || t.control_border())
                },
            )
            .style_when(
                move || accent_bar.get(),
                move |s| {
                    s.border_s(px(tokens::ACCENT_BAR))
                        .border_color(move || t.accent())
                },
            )
            .text_color(move || t.foreground())
            .child(dynamic(move || {
                title.get().map(|heading_text| {
                    text(heading_text)
                        .role(AccessibilityRole::Header)
                        .font_family(FONT_DISPLAY)
                        .font_weight(FontWeight::LIGHT)
                        .text_size(px(tokens::TYPE_TITLE))
                        .line_height(px(28.0))
                        .text_color(move || t.foreground())
                        .into_element()
                })
            }))
            .child(props.children)
    }

    /// Props of [`Surface`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct SurfaceProps {
        /// Semantic Metro surface tone (`background`, `surface`, `inset`, `chrome`).
        #[prop(default)]
        pub level: Prop<SurfaceLevel>,
        /// Optional `3px` left `PhoneAccentBrush` bar.
        #[prop(default)]
        pub accent_bar: Prop<bool>,
        /// Optional `1px` hairline border.
        #[prop(default)]
        pub bordered: Prop<bool>,
        /// Child content inside the surface.
        pub children: Prop<Children>,
    }

    /// Flat `0px` Metro surface container bound to semantic theme levels.
    #[component]
    pub fn Surface(props: SurfaceProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let level = props.level;
        let accent_bar = props.accent_bar;
        let bordered = props.bordered;

        view()
            .flex_col()
            .min_w(px(0.0))
            .p(px(tokens::SPACE_4))
            .rounded(px(tokens::RADIUS))
            .bg(move || level.get().bg(t))
            .text_color(move || t.foreground())
            .style_when(
                move || bordered.get() && !accent_bar.get(),
                move |s| s.border(px(tokens::HAIRLINE)).border_color(move || t.border()),
            )
            .style_when(
                move || accent_bar.get(),
                move |s| {
                    s.border_s(px(tokens::ACCENT_BAR))
                        .border_color(move || t.accent())
                },
            )
            .child(props.children)
    }

    /// Props of [`ImageCard`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct ImageCardProps {
        /// Primary image source (`ImageSrc`).
        #[prop(default)]
        pub src: Prop<Option<ImageSrc>>,
        /// Convenience string URL alias for `src`.
        #[prop(default)]
        pub image_url: Prop<Option<SharedString>>,
        /// Primary caption line below the image.
        #[prop(default)]
        pub caption: Prop<Option<SharedString>>,
        /// Optional secondary subtle metadata below `caption`.
        #[prop(default)]
        pub subtitle: Prop<Option<SharedString>>,
        /// Accessible image description (falls back to `caption`).
        #[prop(default)]
        pub alt: Prop<Option<SharedString>>,
        /// Width-to-height aspect ratio of the media frame (`4.0 / 3.0` by default).
        #[prop(default = 4.0 / 3.0)]
        pub ratio: Prop<f32>,
        /// Optional `3px` left `PhoneAccentBrush` stripe on the caption strip.
        #[prop(default)]
        pub accent_bar: Prop<bool>,
        /// Optional custom elements rendered in the caption strip.
        pub children: Prop<Children>,
    }

    /// Flat `0px` Windows Phone media card with aspect-locked image and caption strip
    /// (zero drop-shadow).
    #[component]
    pub fn ImageCard(props: ImageCardProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let src_prop = props.src;
        let url_prop = props.image_url;
        let caption_prop = props.caption;
        let subtitle_prop = props.subtitle;
        let alt_prop = props.alt;
        let accent_bar = props.accent_bar;

        let resolved_src = move || {
            src_prop
                .get()
                .or_else(|| url_prop.get().map(ImageSrc::from))
        };

        view()
            .flex_col()
            .min_w(px(0.0))
            .overflow_hidden()
            .rounded(px(tokens::RADIUS))
            .bg(move || t.surface())
            .text_color(move || t.foreground())
            .child(
                view()
                    .w_full()
                    .aspect_ratio(props.ratio)
                    .bg(move || t.inset())
                    .overflow_hidden()
                    .child(dynamic(move || {
                        resolved_src().map(|source| {
                            image(source)
                                .size_full()
                                .object_fit(ResizeMode::Cover)
                                .optional_label(move || alt_prop.get().or_else(|| caption_prop.get()))
                                .into_element()
                        })
                    })),
            )
            .child(
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_1))
                    .p(px(tokens::SPACE_3))
                    .style_when(
                        move || accent_bar.get(),
                        move |s| {
                            s.border_s(px(tokens::ACCENT_BAR))
                                .border_color(move || t.accent())
                        },
                    )
                    .child(dynamic(move || {
                        caption_prop.get().map(|cap| {
                            text(cap)
                                .font_family(FONT_BODY)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(tokens::TYPE_BODY))
                                .line_height(px(20.0))
                                .text_color(move || t.foreground())
                                .into_element()
                        })
                    }))
                    .child(dynamic(move || {
                        subtitle_prop.get().map(|sub| {
                            text(sub)
                                .font_family(FONT_BODY)
                                .text_size(px(tokens::TYPE_CAPTION))
                                .line_height(px(16.0))
                                .text_color(move || t.subtle())
                                .into_element()
                        })
                    }))
                    .child(props.children),
            )
    }

    /// Props of [`AspectRatio`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct AspectRatioProps {
        /// Width-to-height ratio (`1.0` square by default; e.g. `16.0 / 9.0`).
        #[prop(default = 1.0)]
        pub ratio: Prop<f32>,
        /// Content displayed inside the ratio-constrained box.
        pub children: Prop<Children>,
    }

    /// Container that constrains its height to maintain a fixed `ratio` of its width.
    #[component]
    pub fn AspectRatio(props: AspectRatioProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        view()
            .relative()
            .w_full()
            .aspect_ratio(props.ratio)
            .child(props.children)
    }

    /// Props of [`Marquee`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct MarqueeProps {
        /// Text entries rendered as Metro headline items when `children` are omitted.
        #[prop(default)]
        pub items: Prop<Vec<SharedString>>,
        /// Scroll speed in points per second (`60.0` by default; `<= 0` pauses).
        #[prop(default = 60.0)]
        pub speed: Prop<f32>,
        /// Reverses scroll direction when `true`.
        #[prop(default)]
        pub reverse: Prop<bool>,
        /// Gap in points between repeated items (`24.0` by default).
        #[prop(default = tokens::SPACE_6)]
        pub gap: Prop<f32>,
        /// Pauses the ticker in place while the pointer hovers over it.
        #[prop(default)]
        pub pause_on_hover: Prop<bool>,
        /// Custom content repeated in the ticker track (overrides `items` when non-empty).
        pub children: Prop<Children>,
    }

    /// Smooth horizontal Windows Phone Metro ticker honoring `reduce_motion()` and [`loops_paused()`].
    #[component]
    pub fn Marquee(props: MarqueeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let items = props.items;
        let speed = props.speed;
        let reverse = props.reverse;
        let gap = props.gap;
        let pause_on_hover = props.pause_on_hover;

        let offset = animated_value(0.0);
        let track_width = signal(0.0_f32);
        let hovered = signal(false);

        let still = computed(move || reduce_motion() || loops_paused() || speed.get() <= 0.0);

        effect(move || {
            let w = track_width.get();
            let spd = speed.get();
            let rev = reverse.get();
            let paused = still.get() || (pause_on_hover.get() && hovered.get());

            if paused || w <= 0.0 || spd <= 0.0 {
                offset.stop();
                if still.get() {
                    offset.set(0.0);
                }
                return;
            }
            let duration_ms = ((w / spd) * 1000.0).max(200.0);
            let (from, to) = if rev { (-w, 0.0) } else { (0.0, -w) };
            let _ = offset.keyframes(
                [Keyframe::at(0.0, from), Keyframe::at(1.0, to)],
                KeyframeTiming::new(duration_ms).easing(Easing::Linear).infinite(),
            );
        });

        let render_items = move || {
            let list = items.get();
            view()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .gap(move || px(gap.get()))
                .pr(move || px(gap.get()))
                .children(list.into_iter().map(|item| {
                    text(item)
                        .font_family(FONT_DISPLAY)
                        .font_weight(FontWeight::LIGHT)
                        .text_size(px(tokens::TYPE_TITLE))
                        .text_color(move || t.foreground())
                        .into_element()
                }))
        };

        view()
            .overflow_hidden()
            .w_full()
            .py(px(tokens::SPACE_3))
            .bg(move || t.surface())
            .border_y(px(tokens::HAIRLINE))
            .border_color(move || t.border())
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .bind_translate_x(&offset)
                    .child(
                        render_items()
                            .on_layout(move |b: &Bounds<Points>| {
                                let w = b.size.width.0;
                                if w.is_finite() && (w - track_width.get_untracked()).abs() > 0.5 {
                                    track_width.set(w);
                                }
                            })
                            .child(props.children),
                    )
                    .child(
                        render_items()
                            .accessibility_elements_hidden(true)
                            .style_when(move || still.get(), |s| s.hidden()),
                    ),
            )
    }

    /// Props of [`Separator`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct SeparatorProps {
        /// Divider axis (`horizontal` or `vertical`).
        #[prop(default = Axis::Horizontal)]
        pub orientation: Prop<Axis>,
        /// Stroke thickness in points (`1.0` hairline by default; `2.0` for heavy dividers).
        #[prop(default = tokens::HAIRLINE)]
        pub thickness: Prop<f32>,
        /// Marks the rule as purely visual (`true` by default).
        #[prop(default = true)]
        pub decorative: Prop<bool>,
    }

    /// Sharp `1px` or `2px` hairline divider (`Horizontal` or `Vertical`).
    #[component]
    pub fn Separator(props: SeparatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let orientation = props.orientation;
        let thickness = props.thickness;
        let vertical = move || orientation.get() == Axis::Vertical;

        view()
            .flex_shrink_0()
            .self_stretch()
            .w(move || -> Length {
                if vertical() {
                    px(thickness.get()).into()
                } else {
                    Length::Auto
                }
            })
            .h(move || -> Length {
                if vertical() {
                    Length::Auto
                } else {
                    px(thickness.get()).into()
                }
            })
            .bg(move || t.border())
            .accessibility_elements_hidden(props.decorative)
    }

    /// Props of [`Empty`] (and Rust alias [`EmptyState`]).
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct EmptyProps {
        /// Shorthand title rendered when using `<Empty title="..." />` without [`EmptyHeader`].
        #[prop(default)]
        pub title: Prop<Option<SharedString>>,
        /// Shorthand description rendered below `title`.
        #[prop(default)]
        pub description: Prop<Option<SharedString>>,
        /// Shorthand Windows Phone icon rendered above `title`.
        #[prop(default)]
        pub icon: Prop<Option<IconName>>,
        /// Preserves original casing on `title` (default `true`); set to `false` for WP lowercase styling.
        #[prop(default = true)]
        pub preserve_case: Prop<bool>,
        /// Composable children ([`EmptyHeader`], [`EmptyContent`], or action buttons).
        pub children: Prop<Children>,
    }

    /// Windows Phone instructional / empty state container, supporting both
    /// composable parts ([`EmptyHeader`], [`EmptyMedia`], [`EmptyTitle`],
    /// [`EmptyDescription`], [`EmptyContent`]) and shorthand `title`/`description`/`icon` props.
    #[component]
    pub fn Empty(props: EmptyProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let title = props.title;
        let description = props.description;
        let glyph = props.icon;
        let preserve_case = props.preserve_case;

        view()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(tokens::SPACE_3))
            .p(px(tokens::SPACE_6))
            .rounded(px(tokens::RADIUS))
            .border(px(tokens::HAIRLINE))
            .border_dashed()
            .border_color(move || t.border())
            .child(dynamic(move || {
                glyph.get().map(|name| {
                    wp_icon_svg(name)
                        .size(px(32.0))
                        .text_color(move || t.subtle())
                        .into_element()
                })
            }))
            .child(dynamic(move || {
                title.get().map(|heading_text| {
                    text(heading_text)
                        .role(AccessibilityRole::Header)
                        .font_family(FONT_DISPLAY)
                        .font_weight(FontWeight::LIGHT)
                        .text_size(px(tokens::TYPE_TITLE))
                        .line_height(px(28.0))
                        .text_center()
                        .style_when(move || !preserve_case.get(), |s| s.lowercase())
                        .text_color(move || t.foreground())
                        .into_element()
                })
            }))
            .child(dynamic(move || {
                description.get().map(|desc| {
                    text(desc)
                        .font_family(FONT_BODY)
                        .text_size(px(tokens::TYPE_BODY))
                        .line_height(px(20.0))
                        .text_center()
                        .text_color(move || t.subtle())
                        .into_element()
                })
            }))
            .child(props.children)
    }

    /// Props shared by [`EmptyHeader`] and [`EmptyContent`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct EmptyPartProps {
        /// Children inside the empty-state section.
        pub children: Prop<Children>,
    }

    /// Centered header container for [`EmptyMedia`], [`EmptyTitle`], and [`EmptyDescription`].
    #[component]
    pub fn EmptyHeader(props: EmptyPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        view()
            .flex_col()
            .items_center()
            .gap(px(tokens::SPACE_2))
            .w_full()
            .max_w(relative(1.0))
            .child(props.children)
    }

    /// Props of [`EmptyMedia`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct EmptyMediaProps {
        /// Framing variant (`default` or `icon` tile).
        #[prop(default)]
        pub variant: Prop<EmptyMediaVariant>,
        /// Optional Windows Phone icon displayed in the media slot.
        #[prop(default)]
        pub icon: Prop<Option<IconName>>,
        /// Custom media content (avatar, illustration).
        pub children: Prop<Children>,
    }

    /// Media / icon slot inside [`EmptyHeader`].
    #[component]
    pub fn EmptyMedia(props: EmptyMediaProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let variant = props.variant;
        let glyph = props.icon;

        view()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .mb(px(tokens::SPACE_1))
            .rounded(px(tokens::RADIUS))
            .style_when(
                move || variant.get() == EmptyMediaVariant::Icon,
                move |s| {
                    s.size(px(48.0))
                        .bg(move || t.surface())
                        .border(px(tokens::HAIRLINE))
                        .border_color(move || t.border())
                },
            )
            .text_color(move || t.subtle())
            .child(dynamic(move || {
                glyph
                    .get()
                    .map(|name| wp_icon_svg(name).size(px(28.0)).into_element())
            }))
            .child(props.children)
    }

    /// Props of [`EmptyTitle`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct EmptyTitleProps {
        /// Title text.
        #[prop(default)]
        pub title: Prop<Option<SharedString>>,
        /// Preserves original casing (default `true`); set to `false` for WP lowercase styling.
        #[prop(default = true)]
        pub preserve_case: Prop<bool>,
        /// Optional inline content.
        pub children: Prop<Children>,
    }

    /// Title inside [`EmptyHeader`] (WP Light lowercase by default).
    #[component]
    pub fn EmptyTitle(props: EmptyTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let title = props.title;
        let preserve_case = props.preserve_case;

        text(move || title.get().unwrap_or_default())
            .role(AccessibilityRole::Header)
            .font_family(FONT_DISPLAY)
            .font_weight(FontWeight::LIGHT)
            .text_size(px(tokens::TYPE_TITLE))
            .line_height(px(28.0))
            .text_center()
            .style_when(move || !preserve_case.get(), |s| s.lowercase())
            .text_color(move || t.foreground())
            .child(props.children)
    }

    /// Props of [`EmptyDescription`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct EmptyDescriptionProps {
        /// Description text.
        #[prop(default)]
        pub description: Prop<Option<SharedString>>,
        /// Optional inline content.
        pub children: Prop<Children>,
    }

    /// Instructional description text inside [`EmptyHeader`].
    #[component]
    pub fn EmptyDescription(props: EmptyDescriptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let description = props.description;

        text(move || description.get().unwrap_or_default())
            .font_family(FONT_BODY)
            .text_size(px(tokens::TYPE_BODY))
            .line_height(px(20.0))
            .text_center()
            .text_color(move || t.subtle())
            .child(props.children)
    }

    /// Action area placed below [`EmptyHeader`].
    #[component]
    pub fn EmptyContent(props: EmptyPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        view()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_center()
            .gap(px(tokens::SPACE_2))
            .child(props.children)
    }

    // -----------------------------------------------------------------------
    // MetroSection (Windows Phone Content / Settings Group)
    // -----------------------------------------------------------------------

    /// Props of [`MetroSection`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct MetroSectionProps {
        /// Primary `20pt` Metro section title.
        pub title: Prop<SharedString>,
        /// Optional `12pt` subtle description below `title`.
        pub description: Prop<Option<SharedString>>,
        /// Renders a `1px` bottom border divider below the section body (default `true`).
        #[prop(default = true)]
        pub divider: Prop<bool>,
        /// Optional trailing header action slot.
        pub action: Prop<Option<Slot>>,
        /// Section body content.
        pub children: Prop<Children>,
    }

    /// Windows Phone content / settings group section with accent `20pt` title,
    /// optional subtle description, trailing action slot, and optional bottom divider.
    #[component]
    pub fn MetroSection(props: MetroSectionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let title = props.title;
        let description = props.description;
        let divider = props.divider;
        let action = props.action;

        view()
            .w_full()
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .child(
                view()
                    .w_full()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        view()
                            .w_full()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                text(move || title.get())
                                    .role(AccessibilityRole::Header)
                                    .font_family(FONT_DISPLAY)
                                    .font_weight(FontWeight::NORMAL)
                                    .text_size(px(tokens::TYPE_SUBTITLE))
                                    .line_height(px(24.0))
                                    .text_color(move || t.accent()),
                            )
                            .child(dynamic(move || {
                                action.get().map(|slot| view().slot(Some(slot), |s| s))
                            })),
                    )
                    .child(dynamic(move || {
                        description.get().map(|desc| {
                            text(desc)
                                .font_family(FONT_BODY)
                                .text_size(px(tokens::TYPE_CAPTION))
                                .line_height(px(16.0))
                                .text_color(move || t.subtle())
                                .into_element()
                        })
                    })),
            )
            .child(
                view()
                    .w_full()
                    .flex_col()
                    .gap(px(tokens::SPACE_3))
                    .pt(px(tokens::SPACE_1))
                    .style_when(
                        move || divider.get(),
                        move |s| {
                            s.pb(px(tokens::SPACE_3))
                                .border_b_1()
                                .border_color(move || t.border())
                        },
                    )
                    .child(props.children),
            )
    }

    // -----------------------------------------------------------------------
    // IconCatalog (Searchable 1,263 WindowsIcons Browser & Picker)
    // -----------------------------------------------------------------------

    /// Props of [`IconCatalog`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct IconCatalogProps {
        /// Controlled search query filtering the `WindowsIcons` catalog.
        pub query: Prop<Option<SharedString>>,
        /// Initial search query when uncontrolled (default `""`).
        #[prop(default)]
        pub default_query: Prop<SharedString>,
        /// Optional field label above the search input (defaults to `"search icons"`).
        pub search_label: Prop<Option<SharedString>>,
        /// Optional placeholder inside the search input.
        pub placeholder: Prop<Option<SharedString>>,
        /// Controlled selected icon name.
        pub selected: Prop<Option<SharedString>>,
        /// Maximum number of matching glyphs rendered in the grid (default `24`).
        #[prop(default = 24)]
        pub limit: Prop<u32>,
    }

    /// Events emitted by [`IconCatalog`].
    #[derive(Debug, Clone, PartialEq, Event)]
    pub enum IconCatalogEvent {
        /// User selected an icon glyph tile from the catalog grid.
        #[args(icon)]
        Select(IconName),
        /// Search query text changed.
        #[args(query)]
        QueryChange(SharedString),
    }

    /// Searchable Windows Phone (`WindowsIcons` 1,263 glyphs) icon browser and picker grid.
    #[component]
    pub fn IconCatalog(props: IconCatalogProps, cx: Scope<IconCatalogEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let own_query = signal(props.default_query.get_untracked());
        let own_selected = signal(SharedString::from("Home"));

        let cur_query = computed(move || props.query.get().unwrap_or_else(|| own_query.get()));
        let cur_selected =
            computed(move || props.selected.get().unwrap_or_else(|| own_selected.get()));
        let limit = props.limit;

        view()
            .w_full()
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(
                crate::ui::fields::field()
                    .label(move || {
                        Some(
                            props
                                .search_label
                                .get()
                                .unwrap_or_else(|| SharedString::from("search icons")),
                        )
                    })
                    .child(
                        crate::ui::fields::input()
                            .placeholder(move || {
                                Some(props.placeholder.get().unwrap_or_else(|| {
                                    SharedString::from(
                                        "try: camera, wifi, mail, battery, music...",
                                    )
                                }))
                            })
                            .value(move || Some(cur_query.get()))
                            .on_change(move |v: &SharedString| {
                                if props.query.get_untracked().is_none() {
                                    own_query.set(v.clone());
                                }
                                cx.emit(IconCatalogEvent::QueryChange(v.clone()));
                            }),
                    ),
            )
            .child(
                text(move || {
                    let q = cur_query.get();
                    let matches = IconName::search(q.as_ref());
                    format!(
                        "{} matches · selected: {}",
                        matches.len(),
                        cur_selected.get()
                    )
                })
                .font_family(FONT_BODY)
                .text_size(px(tokens::TYPE_CAPTION))
                .line_height(px(16.0))
                .text_color(move || t.subtle()),
            )
            .child(dynamic(move || {
                let q = cur_query.get();
                let max_items = limit.get().max(1) as usize;
                let matches = IconName::search(q.as_ref());
                if matches.is_empty() {
                    return super::empty_state("no matching icons").into_element();
                }
                let mut grid = view().w_full().flex_row().flex_wrap().gap(px(tokens::SPACE_2));
                for ic in matches.into_iter().take(max_items) {
                    let name: SharedString = format!("{ic:?}").into();
                    let name_press = name.clone();
                    let name_cmp = name.clone();
                    let is_sel = move || cur_selected.get() == name_cmp;
                    grid = grid.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(name_press.clone())
                            .focusable(true)
                            .cursor_pointer()
                            .w(px(86.0))
                            .py(px(tokens::SPACE_2))
                            .px(px(tokens::SPACE_1))
                            .bg(move || t.surface())
                            .border_1()
                            .border_color(move || {
                                if is_sel() {
                                    t.accent()
                                } else {
                                    t.border()
                                }
                            })
                            .active(|s| press_tilt(s, || false))
                            .flex_col()
                            .items_center()
                            .gap(px(4.0))
                            .on_press(move || {
                                crate::foundation::feedback::play_sound(
                                    crate::foundation::feedback::WpSound::Tap,
                                );
                                if props.selected.get_untracked().is_none() {
                                    own_selected.set(name_press.clone());
                                }
                                cx.emit(IconCatalogEvent::Select(ic));
                            })
                            .child(
                                wp_icon_svg(ic)
                                    .size(px(20.0))
                                    .text_color(move || t.foreground()),
                            )
                            .child(
                                text(name.clone())
                                    .font_family(FONT_BODY)
                                    .text_size(px(11.0))
                                    .line_height(px(14.0))
                                    .number_of_lines(1)
                                    .text_color(move || t.subtle()),
                            ),
                    );
                }
                grid.into_element()
            }))
    }
}

pub use components::{
    AspectRatio, AspectRatioElement, AspectRatioProps, Avatar, AvatarBadge, AvatarBadgeElement,
    AvatarBadgeProps, AvatarElement, AvatarGroup, AvatarGroupCount, AvatarGroupCountElement,
    AvatarGroupCountProps, AvatarGroupElement, AvatarGroupProps, AvatarProps, Badge, BadgeElement,
    BadgeProps, Body, BodyElement, Caption, CaptionElement, Card, CardAction, CardActionElement,
    CardContent, CardContentElement, CardDescription, CardDescriptionElement, CardDescriptionProps,
    CardElement, CardFooter, CardFooterElement, CardHeader, CardHeaderElement, CardHeaderProps,
    CardPartProps, CardProps, CardTitle, CardTitleElement, CardTitleProps, Code, CodeElement,
    Empty, EmptyContent, EmptyContentElement, EmptyDescription, EmptyDescriptionElement,
    EmptyDescriptionProps, EmptyElement, EmptyHeader, EmptyHeaderElement, EmptyMedia,
    EmptyMediaElement, EmptyMediaProps, EmptyPartProps, EmptyProps, EmptyTitle, EmptyTitleElement,
    EmptyTitleProps, FilterChip, FilterChipElement, FilterChipEvent, FilterChipProps, Heading,
    HeadingElement, Icon, IconCatalog, IconCatalogElement, IconCatalogEvent, IconCatalogProps,
    IconElement, IconProps, ImageCard, ImageCardElement, ImageCardProps, Kbd, KbdElement,
    KbdGroup, KbdGroupElement, KbdGroupProps, KbdProps, Markdown, MarkdownElement, MarkdownEvent,
    MarkdownProps, Marquee, MarqueeElement, MarqueeProps, MetroSection, MetroSectionElement,
    MetroSectionProps, Panel, PanelElement, PanelProps, Separator, SeparatorElement,
    SeparatorProps, Shortcut, ShortcutElement, ShortcutProps, Subheader, SubheaderElement,
    Subtitle, SubtitleElement, Surface, SurfaceElement, SurfaceProps, Title, TitleElement,
    TypeProps, avatar_group, card, card_action, card_content, card_footer, card_header, empty,
    empty_content, empty_header, empty_media, icon_catalog, image_card, kbd_group, metro_section,
    separator, surface,
};

// ---------------------------------------------------------------------------
// Rust Ergonomic Constructors & Aliases
// ---------------------------------------------------------------------------

/// Creates a Windows Phone [`Heading`] (`46pt` Light).
pub fn heading(content: impl IntoReactive<SharedString>) -> HeadingElement {
    let content: Prop<SharedString> = content.into_reactive().into();
    components::heading().text(move || Some(content.get()))
}

/// Creates a Windows Phone [`Subheader`] (`34pt` Light).
pub fn subheader(content: impl IntoReactive<SharedString>) -> SubheaderElement {
    let content: Prop<SharedString> = content.into_reactive().into();
    components::subheader().text(move || Some(content.get()))
}

/// Creates a Windows Phone [`Title`] (`24pt` Light).
pub fn title(content: impl IntoReactive<SharedString>) -> TitleElement {
    let content: Prop<SharedString> = content.into_reactive().into();
    components::title().text(move || Some(content.get()))
}

/// Creates a Windows Phone [`Subtitle`] (`20pt` Regular).
pub fn subtitle(content: impl IntoReactive<SharedString>) -> SubtitleElement {
    let content: Prop<SharedString> = content.into_reactive().into();
    components::subtitle().text(move || Some(content.get()))
}

/// Creates a Windows Phone [`Body`] (`15pt` Regular).
pub fn body(content: impl IntoReactive<SharedString>) -> BodyElement {
    let content: Prop<SharedString> = content.into_reactive().into();
    components::body().text(move || Some(content.get()))
}

/// Creates a Windows Phone [`Caption`] (`12pt` Subtle).
pub fn caption(content: impl IntoReactive<SharedString>) -> CaptionElement {
    let content: Prop<SharedString> = content.into_reactive().into();
    components::caption().text(move || Some(content.get()))
}

/// Creates an inline monospace [`Code`] span.
pub fn code(content: impl IntoReactive<SharedString>) -> CodeElement {
    let content: Prop<SharedString> = content.into_reactive().into();
    components::code().text(move || Some(content.get()))
}

/// Creates a Windows Phone [`Markdown`] view for `source`.
pub fn markdown<M>(source: impl IntoProp<SharedString, M>) -> MarkdownElement {
    components::markdown().source(source)
}

/// Creates a `20pt` [`Icon`] component element for `name`.
pub fn wp_icon(name: IconName) -> IconElement {
    components::icon().name(name)
}

/// Creates a sharp Metro [`Badge`] with `label`.
pub fn badge(label: impl IntoReactive<SharedString>) -> BadgeElement {
    let label: Prop<SharedString> = label.into_reactive().into();
    components::badge().label(move || Some(label.get()))
}

crate::wp_sizable!(BadgeElement);

/// Creates a Metro [`FilterChip`] with `label`.
pub fn filter_chip<M>(label: impl IntoProp<SharedString, M>) -> FilterChipElement {
    components::filter_chip().label(label)
}

crate::wp_sizable!(FilterChipElement);

/// Creates a sharp Metro [`Kbd`] keycap displaying `key`.
pub fn kbd(key: impl IntoReactive<SharedString>) -> KbdElement {
    let key: Prop<SharedString> = key.into_reactive().into();
    components::kbd().key(move || Some(key.get()))
}

/// Creates a Metro [`Shortcut`] keycap row from `keys` (e.g. `"mod-s"`).
pub fn shortcut<M>(keys: impl IntoProp<SharedString, M>) -> ShortcutElement {
    components::shortcut().keys(keys)
}

/// Creates a square People Hub [`Avatar`] for `name`.
pub fn avatar(name: impl IntoReactive<SharedString>) -> AvatarElement {
    let name: Prop<SharedString> = name.into_reactive().into();
    components::avatar().name(move || Some(name.get()))
}

/// Creates an [`AvatarBadge`] with `status`.
pub fn avatar_badge(status: AvatarBadgeStatus) -> AvatarBadgeElement {
    components::avatar_badge().status(status)
}

/// Creates an [`AvatarGroupCount`] tile showing `count` (e.g. `"+3"`).
pub fn avatar_group_count(count: impl IntoReactive<SharedString>) -> AvatarGroupCountElement {
    let count: Prop<SharedString> = count.into_reactive().into();
    components::avatar_group_count().count(move || Some(count.get()))
}

/// Creates a [`CardTitle`] displaying `title`.
pub fn card_title(title: impl IntoReactive<SharedString>) -> CardTitleElement {
    let title: Prop<SharedString> = title.into_reactive().into();
    components::card_title().title(move || Some(title.get()))
}

/// Creates a [`CardDescription`] displaying `description`.
pub fn card_description(description: impl IntoReactive<SharedString>) -> CardDescriptionElement {
    let description: Prop<SharedString> = description.into_reactive().into();
    components::card_description().description(move || Some(description.get()))
}

/// Creates a titled Metro [`Panel`].
pub fn panel(title: impl IntoReactive<SharedString>) -> PanelElement {
    let title: Prop<SharedString> = title.into_reactive().into();
    components::panel().title(move || Some(title.get()))
}

/// Creates an [`AspectRatio`] box with `ratio`.
pub fn aspect_ratio(ratio: f32) -> AspectRatioElement {
    components::aspect_ratio().ratio(ratio)
}

/// Creates a Metro [`Marquee`] ticker displaying `items`.
pub fn marquee<M>(items: impl IntoProp<Vec<SharedString>, M>) -> MarqueeElement {
    components::marquee().items(items)
}

impl SeparatorElement {
    /// Uses a thicker `2px` Metro stroke (`tokens::BORDER`).
    pub fn thick(self) -> Self {
        self.thickness(tokens::BORDER)
    }
    /// Horizontal divider (`.orientation(Axis::Horizontal)`).
    pub fn horizontal(self) -> Self {
        self.orientation(Axis::Horizontal)
    }
    /// Vertical divider (`.orientation(Axis::Vertical)`).
    pub fn vertical(self) -> Self {
        self.orientation(Axis::Vertical)
    }
}

/// Rust alias for [`Empty`].
pub type EmptyState = Empty;
/// Rust element builder alias for [`EmptyElement`].
pub type EmptyStateElement = EmptyElement;
/// Rust props alias for [`EmptyProps`].
pub type EmptyStateProps = EmptyProps;

/// Creates a shorthand [`EmptyState`] container displaying `title`.
pub fn empty_state(title: impl IntoReactive<SharedString>) -> EmptyElement {
    let title: Prop<SharedString> = title.into_reactive().into();
    components::empty().title(move || Some(title.get()))
}

/// Creates an [`EmptyTitle`] displaying `title`.
pub fn empty_title(title: impl IntoReactive<SharedString>) -> EmptyTitleElement {
    let title: Prop<SharedString> = title.into_reactive().into();
    components::empty_title().title(move || Some(title.get()))
}

/// Creates an [`EmptyDescription`] displaying `description`.
pub fn empty_description(description: impl IntoReactive<SharedString>) -> EmptyDescriptionElement {
    let description: Prop<SharedString> = description.into_reactive().into();
    components::empty_description().description(move || Some(description.get()))
}

// ---------------------------------------------------------------------------
// TSX Registration
// ---------------------------------------------------------------------------

/// Registers all M2 display components for TSX (`import { ... } from "nsh-wpui"`).
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<Heading>()
        .register::<Subheader>()
        .register::<Title>()
        .register::<Subtitle>()
        .register::<Body>()
        .register::<Caption>()
        .register::<Code>()
        .register::<Markdown>()
        .register::<Icon>()
        .register::<Badge>()
        .register::<FilterChip>()
        .register::<Kbd>()
        .register::<KbdGroup>()
        .register::<Shortcut>()
        .register::<Avatar>()
        .register::<AvatarBadge>()
        .register::<AvatarGroup>()
        .register::<AvatarGroupCount>()
        .register::<Card>()
        .register::<CardHeader>()
        .register::<CardTitle>()
        .register::<CardDescription>()
        .register::<CardAction>()
        .register::<CardContent>()
        .register::<CardFooter>()
        .register::<Panel>()
        .register::<Surface>()
        .register::<ImageCard>()
        .register::<AspectRatio>()
        .register::<Marquee>()
        .register::<Separator>()
        .register::<Empty>()
        .register::<EmptyHeader>()
        .register::<EmptyMedia>()
        .register::<EmptyTitle>()
        .register::<EmptyDescription>()
        .register::<EmptyContent>()
        .register::<MetroSection>()
        .register::<IconCatalog>();
}
