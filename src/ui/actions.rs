//! Windows Phone (Metro & Modern UI) action controls: [`Button`], [`IconButton`],
//! [`ButtonGroup`], [`ButtonGroupSeparator`], [`ButtonGroupText`], [`Link`]
//! ([`HyperlinkButton`]), [`Toggle`], [`ToggleGroup`], and [`ToggleGroupItem`].
//!
//! All controls adhere to Metro sharp `0px` geometry (with `40pt` circular
//! `2px`-bordered [`IconButton`] rings), reverse-video press inversion,
//! [`press_tilt`] sink feedback, WP lowercase default button casing (overridable
//! via `preserve_case`), and reactive [`ThemeScope`](crate::ThemeScope) tokens.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use nsh_base::{
    LinkOpenWith, button as base_button, link as base_link, toggle as base_toggle,
    toggle_group as base_toggle_group,
};
use nsh_core::{AccessibilityState, Checked, KeyEvent, geometry::Axis, prelude::*};

use crate::foundation::feedback::{WpHaptic, trigger_haptic};
use crate::foundation::icons::{IconName, icon};
use crate::foundation::interaction::touch_hit_slop;
use crate::foundation::motion::{
    control_tilt, duration_fast, norm_from_point, press_tilt, spin_loop,
};
use crate::foundation::shorthand::{ButtonVariant, ControlSize};
use crate::theme::WpThemeHandle;
use crate::tokens;

#[derive(Clone, Default)]
struct ButtonGroupFocus {
    items: Rc<RefCell<Vec<ElementRef>>>,
    active_index: Rc<Cell<Option<usize>>>,
}

impl ButtonGroupFocus {
    fn register(&self, node: ElementRef) {
        self.items.borrow_mut().push(node);
        let list = self.items.clone();
        cleanup(move || {
            list.borrow_mut().retain(|el| *el != node);
        });
    }

    fn handle_key(&self, ev: &KeyEvent, orientation: Axis) {
        let items = self.items.borrow();
        let len = items.len();
        if len == 0 {
            return;
        }
        let next = match (orientation, ev.key.as_str()) {
            (Axis::Horizontal, "ArrowRight") | (Axis::Vertical, "ArrowDown") => {
                match self.active_index.get() {
                    Some(i) => (i + 1) % len,
                    None => 0,
                }
            }
            (Axis::Horizontal, "ArrowLeft") | (Axis::Vertical, "ArrowUp") => {
                match self.active_index.get() {
                    Some(i) => (i + len - 1) % len,
                    None => len - 1,
                }
            }
            (_, "Home") => 0,
            (_, "End") => len - 1,
            _ => return,
        };
        self.active_index.set(Some(next));
        if let Some(el) = items.get(next) {
            el.focus();
        }
    }
}

// ---------------------------------------------------------------------------
// ButtonGroup Context & Shared Helpers
// ---------------------------------------------------------------------------

/// Shared context propagated by [`ButtonGroup`] to its child buttons and text cells.
#[derive(Clone, Copy)]
pub(crate) struct ButtonGroupContext {
    pub(crate) size: Prop<ControlSize>,
    pub(crate) disabled: Prop<bool>,
    pub(crate) orientation: Prop<Axis>,
}

fn button_height(size: ControlSize) -> f32 {
    match size {
        ControlSize::Small => 32.0,
        ControlSize::Medium => tokens::TOUCH_TARGET,
        ControlSize::Large => 52.0,
    }
}

fn button_padding_x(size: ControlSize) -> f32 {
    match size {
        ControlSize::Small => tokens::SPACE_3,
        ControlSize::Medium => tokens::SPACE_4,
        ControlSize::Large => tokens::SPACE_6,
    }
}

fn button_text_size(size: ControlSize) -> f32 {
    match size {
        ControlSize::Small => 13.0,
        ControlSize::Medium => tokens::TYPE_BODY,
        ControlSize::Large => 18.0,
    }
}

fn button_gap(size: ControlSize) -> f32 {
    match size {
        ControlSize::Small => tokens::SPACE_1,
        ControlSize::Medium | ControlSize::Large => tokens::SPACE_2,
    }
}

fn button_icon_size(size: ControlSize) -> f32 {
    match size {
        ControlSize::Small => 16.0,
        ControlSize::Medium => 18.0,
        ControlSize::Large => 22.0,
    }
}

fn icon_button_side(size: ControlSize) -> f32 {
    match size {
        ControlSize::Small => 32.0,
        ControlSize::Medium => 40.0,
        ControlSize::Large => 48.0,
    }
}

fn join_group_edge<E: Styled>(el: E, group: Option<ButtonGroupContext>) -> E {
    match group {
        Some(g) => el
            .style_when(
                move || g.orientation.get() == Axis::Horizontal,
                |s| s.ml(px(-tokens::HAIRLINE)),
            )
            .style_when(
                move || g.orientation.get() == Axis::Vertical,
                |s| s.mt(px(-tokens::HAIRLINE)),
            ),
        None => el,
    }
}

fn on_danger(t: WpThemeHandle) -> AdaptiveColor {
    let bg = t.danger();
    AdaptiveColor::new(
        crate::theme::on_accent_for(bg.light),
        crate::theme::on_accent_for(bg.dark),
    )
}

fn rest_bg(t: WpThemeHandle, variant: ButtonVariant, selected: bool) -> AdaptiveColor {
    if selected {
        return match variant {
            ButtonVariant::Danger => t.danger(),
            _ => t.accent(),
        };
    }
    match variant {
        ButtonVariant::Default | ButtonVariant::Ghost | ButtonVariant::Danger | ButtonVariant::Link => {
            AdaptiveColor::TRANSPARENT
        }
        ButtonVariant::Primary => t.accent(),
        ButtonVariant::Secondary => t.inset(),
    }
}

fn rest_border(t: WpThemeHandle, variant: ButtonVariant, selected: bool) -> AdaptiveColor {
    if selected {
        return match variant {
            ButtonVariant::Danger => t.danger(),
            _ => t.accent(),
        };
    }
    match variant {
        ButtonVariant::Default => t.foreground().opacity(0.45),
        ButtonVariant::Primary => t.accent(),
        ButtonVariant::Secondary => t.border(),
        ButtonVariant::Ghost | ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
        ButtonVariant::Danger => t.danger(),
    }
}

fn rest_fg(t: WpThemeHandle, variant: ButtonVariant, selected: bool) -> AdaptiveColor {
    if selected {
        return match variant {
            ButtonVariant::Danger => on_danger(t),
            _ => t.on_accent(),
        };
    }
    match variant {
        ButtonVariant::Default | ButtonVariant::Secondary | ButtonVariant::Ghost => t.foreground(),
        ButtonVariant::Primary => t.on_accent(),
        ButtonVariant::Danger => t.danger(),
        ButtonVariant::Link => t.accent(),
    }
}

fn hover_bg(t: WpThemeHandle, variant: ButtonVariant, selected: bool) -> AdaptiveColor {
    if selected {
        return match variant {
            ButtonVariant::Danger => t.danger(),
            _ => t.accent_dark(),
        };
    }
    match variant {
        ButtonVariant::Default | ButtonVariant::Ghost => t.foreground().opacity(0.08),
        ButtonVariant::Primary => t.accent_dark(),
        ButtonVariant::Secondary => t.foreground().opacity(0.20),
        ButtonVariant::Danger => t.danger().opacity(0.14),
        ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
    }
}

fn hover_border(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Default => t.accent(),
        ButtonVariant::Primary => t.accent_dark(),
        ButtonVariant::Secondary => t.foreground().opacity(0.55),
        ButtonVariant::Ghost | ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
        ButtonVariant::Danger => t.danger(),
    }
}

fn hover_fg(t: WpThemeHandle, variant: ButtonVariant, selected: bool) -> AdaptiveColor {
    if selected {
        return match variant {
            ButtonVariant::Danger => on_danger(t),
            _ => t.on_accent(),
        };
    }
    match variant {
        ButtonVariant::Link => t.accent_light(),
        _ => rest_fg(t, variant, false),
    }
}

fn active_bg(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Primary => t.accent_dark(),
        ButtonVariant::Danger => t.danger(),
        ButtonVariant::Link => t.foreground().opacity(0.12),
        ButtonVariant::Default | ButtonVariant::Secondary | ButtonVariant::Ghost => t.contrast_bg(),
    }
}

fn active_border(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Primary => t.accent_dark(),
        ButtonVariant::Danger => t.danger(),
        ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
        ButtonVariant::Default | ButtonVariant::Secondary | ButtonVariant::Ghost => t.contrast_bg(),
    }
}

fn active_fg(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Primary => t.on_accent(),
        ButtonVariant::Danger => on_danger(t),
        ButtonVariant::Link => t.accent_light(),
        ButtonVariant::Default | ButtonVariant::Secondary | ButtonVariant::Ghost => t.contrast_fg(),
    }
}

fn disabled_border(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Ghost | ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
        _ => t.border(),
    }
}

fn button_leading_icon(
    icon_name: Prop<Option<IconName>>,
    loading: Prop<bool>,
    size: impl Fn() -> ControlSize + Copy + 'static,
) -> impl IntoElement {
    dynamic(move || {
        let px_size = button_icon_size(size());
        if loading.get() {
            Some(
                spin_loop(
                    icon(IconName::Refresh).size(px(px_size)),
                    move || loading.get(),
                    900.0,
                )
                .into_element(),
            )
        } else {
            icon_name
                .get()
                .map(|name| icon(name).size(px(px_size)).into_element())
        }
    })
}

/// Visual geometry and framing variant for [`IconButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum IconButtonVariant {
    /// Authentic Windows Phone circular `2px` border ring (`40pt` default).
    #[default]
    Circle,
    /// Default Windows Phone circular `2px` border ring (`40pt` default).
    Default,
    /// Solid `PhoneAccentBrush` circular fill button.
    Primary,
    /// Muted surface fill with circular `2px` border.
    Secondary,
    /// Borderless circular icon button until hovered, focused, or pressed.
    Ghost,
    /// Destructive crimson-accented circular icon button.
    Danger,
    /// Sharp `0px`-radius square `2px` border button.
    Square,
}

/// Destination handling mode when a [`Link`] (`HyperlinkButton`) is activated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum LinkTarget {
    /// Opens external URLs (`https:`, `mailto:`, etc.) via the system handler (default).
    #[default]
    System,
    /// Leaves navigation to the application's `onOpen` / `onPress` / `onClick` handler.
    App,
}

/// Visual framing variant for [`Toggle`] and [`ToggleGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ToggleVariant {
    /// Sharp `2px` high-contrast border outline (Metro default).
    #[default]
    Default,
    /// Borderless at rest, revealing border and wash on hover/focus/pressed.
    Ghost,
}

#[derive(Clone, Copy)]
struct ToggleGroupContext {
    value: Memo<Vec<SharedString>>,
    size: Prop<ControlSize>,
    variant: Prop<ToggleVariant>,
    disabled: Prop<bool>,
    joined: Memo<bool>,
    orientation: Prop<Axis>,
    request: Stored<Box<dyn Fn(SharedString, bool)>>,
}

macro_rules! toggle_look {
    ($el:expr, $t:expr, $pressed:expr, $variant:expr, $size:expr, $disabled:expr, $preserve_case:expr, $joined:expr, $orientation:expr) => {{
        let t = $t;
        let pressed = $pressed;
        let variant = $variant;
        let size = $size;
        let disabled = $disabled;
        let preserve_case = $preserve_case;
        let joined = $joined;
        let orientation = $orientation;
        $el.flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .min_h(move || px(button_height(size())))
            .px(move || px(button_padding_x(size())))
            .gap(move || px(button_gap(size())))
            .rounded(px(tokens::RADIUS))
            .border(move || {
                if joined() {
                    px(0.0)
                } else {
                    px(tokens::HAIRLINE)
                }
            })
            .border_l(move || {
                if !joined()
                    || (variant() != ToggleVariant::Ghost && orientation() == Axis::Horizontal)
                {
                    px(tokens::HAIRLINE)
                } else {
                    px(0.0)
                }
            })
            .border_t(move || {
                if !joined()
                    || (variant() != ToggleVariant::Ghost && orientation() == Axis::Vertical)
                {
                    px(tokens::HAIRLINE)
                } else {
                    px(0.0)
                }
            })
            .border_color(move || {
                if joined() {
                    if variant() == ToggleVariant::Ghost {
                        AdaptiveColor::TRANSPARENT
                    } else {
                        t.border()
                    }
                } else if pressed() {
                    t.accent()
                } else if variant() == ToggleVariant::Ghost {
                    AdaptiveColor::TRANSPARENT
                } else {
                    t.foreground().opacity(0.45)
                }
            })
            .bg(move || {
                if pressed() {
                    t.accent()
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .text_color(move || {
                if pressed() {
                    t.on_accent()
                } else {
                    t.foreground()
                }
            })
            .font_family(tokens::font_body())
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(move || px(button_text_size(size())))
            .style_when(move || !preserve_case(), |s| s.lowercase())
            .transition()
            .duration(duration_fast)
            .ease_bezier(
                crate::foundation::motion::EASE_OUT_BEZIER.0,
                crate::foundation::motion::EASE_OUT_BEZIER.1,
                crate::foundation::motion::EASE_OUT_BEZIER.2,
                crate::foundation::motion::EASE_OUT_BEZIER.3,
            )
            .hover(move |s| {
                s.bg(move || {
                    if pressed() {
                        t.accent_dark()
                    } else {
                        t.foreground().opacity(0.08)
                    }
                })
                .border_color(move || {
                    if joined() {
                        if variant() == ToggleVariant::Ghost {
                            AdaptiveColor::TRANSPARENT
                        } else {
                            t.border()
                        }
                    } else if pressed() {
                        t.accent_dark()
                    } else {
                        t.accent()
                    }
                })
            })
            .focus_visible(move |s| s.border_color(move || t.accent()).z_index(2))
            .active(move |s| {
                press_tilt(s, disabled)
                    .bg(move || t.contrast_bg())
                    .border_color(move || t.contrast_bg())
                    .text_color(move || t.contrast_fg())
            })
            .disabled_style(move |s| {
                s.bg(move || {
                    if pressed() {
                        t.accent().opacity(0.4)
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                })
                .border_color(move || t.border())
                .text_color(move || t.disabled())
                .scale(1.0)
                .cursor(Cursor::Default)
            })
    }};
}

mod components {
    use super::*;

    /// Props of [`Button`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct ButtonProps {
        /// Visible label text on the button (preserves original casing by default unless `preserve_case` is set to `false`).
        #[prop(default)]
        pub label: Prop<Option<SharedString>>,
        /// Visual style variant (`default`, `primary`, `secondary`, `ghost`, `danger`, `link`).
        #[prop(default)]
        pub variant: Prop<ButtonVariant>,
        /// Control size tier (`sm`, `md`, `lg`).
        #[prop(default)]
        pub size: Prop<ControlSize>,
        /// Optional leading Windows Phone icon rendered before the label.
        #[prop(default)]
        pub icon: Prop<Option<IconName>>,
        /// Keeps the original letter casing (default `true`); set to `false` for classic Windows Phone lowercase styling.
        #[prop(default = true)]
        pub preserve_case: Prop<bool>,
        /// Displays an animated wait glyph before the label and suppresses presses.
        #[prop(default)]
        pub loading: Prop<bool>,
        /// Disables presses, hover/focus feedback, and dims the button with `PhoneDisabledBrush`.
        #[prop(default)]
        pub disabled: Prop<bool>,
        /// Marks the button as actively selected (accent fill).
        #[prop(default)]
        pub selected: Prop<bool>,
        /// Override accessible label read by screen readers.
        #[prop(default)]
        pub accessibility_label: Prop<Option<SharedString>>,
        /// Optional child elements rendered after the label.
        pub children: Prop<Children>,
    }

    /// Events emitted by [`Button`] and [`IconButton`].
    #[derive(Debug, Clone, PartialEq, Event)]
    pub enum ButtonEvent {
        /// Emitted when the button is activated via pointer press/tap or keyboard Enter/Space.
        Press,
        /// Alias of [`ButtonEvent::Press`] for `onClick` / `.on_click(...)` ergonomics.
        Click,
    }

    /// Windows Phone (Metro & Modern UI) rectangular sharp-edged button (`0px` radius, `2px` border,
    /// reverse-video press inversion with [`press_tilt`], and WP lowercase default text).
    #[component]
    pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let label = props.label;
        let variant = props.variant;
        let preserve_case = props.preserve_case;
        let loading = props.loading;
        let selected = props.selected;

        let group = use_context::<ButtonGroupContext>();
        let group_focus = use_context::<ButtonGroupFocus>();
        let btn_ref = element_ref();
        if let Some(gf) = group_focus {
            gf.register(btn_ref);
        }
        let size = move || group.map_or_else(|| props.size.get(), |g| g.size.get());
        let off = move || props.disabled.get() || group.is_some_and(|g| g.disabled.get());
        let disabled = move || off() || loading.get();
        let norm = signal((0.0_f32, 0.0_f32));
        let measured = signal((0.0_f32, 0.0_f32));

        let v = base_button()
            .element_ref(&btn_ref)
            .disabled(disabled)
            .selected(selected)
            .busy(loading)
            .on_layout(move |b: &Bounds<Points>| {
                measured.set((b.size.width.0, b.size.height.0));
            })
            .on_mouse_move(move |ev: &MouseEvent| {
                let (w, h) = measured.get_untracked();
                norm.set(norm_from_point(ev.position.x.0, ev.position.y.0, w, h));
            })
            .on_mouse_up(move |_: &MouseEvent| norm.set((0.0, 0.0)))
            .on_press_up(move |_: &()| norm.set((0.0, 0.0)))
            .on_mouse_leave(move |_: &MouseEvent| norm.set((0.0, 0.0)))
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .min_h(move || px(button_height(size())))
            .px(move || {
                if variant.get() == ButtonVariant::Link {
                    px(tokens::SPACE_2)
                } else {
                    px(button_padding_x(size()))
                }
            })
            .gap(move || px(button_gap(size())))
            .rounded(px(tokens::RADIUS))
            .border(move || {
                if variant.get() == ButtonVariant::Link {
                    px(0.0)
                } else if group.is_some()
                    || matches!(
                        variant.get(),
                        ButtonVariant::Default | ButtonVariant::Secondary | ButtonVariant::Danger
                    )
                {
                    px(tokens::HAIRLINE)
                } else {
                    px(tokens::BORDER)
                }
            })
            .style_when(move || group.is_some() && selected.get(), |s| s.z_index(1))
            .border_color(move || rest_border(t, variant.get(), selected.get()))
            .bg(move || rest_bg(t, variant.get(), selected.get()))
            .text_color(move || rest_fg(t, variant.get(), selected.get()))
            .font_family(tokens::font_body())
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(move || px(button_text_size(size())))
            .style_when(move || !preserve_case.get(), |s| s.lowercase())
            .transition()
            .duration(duration_fast)
            .ease_bezier(
                crate::foundation::motion::EASE_OUT_BEZIER.0,
                crate::foundation::motion::EASE_OUT_BEZIER.1,
                crate::foundation::motion::EASE_OUT_BEZIER.2,
                crate::foundation::motion::EASE_OUT_BEZIER.3,
            )
            .hover(move |s| {
                s.bg(move || hover_bg(t, variant.get(), selected.get()))
                    .border_color(move || hover_border(t, variant.get()))
                    .text_color(move || hover_fg(t, variant.get(), selected.get()))
                    .style_when(move || variant.get() == ButtonVariant::Link, |s| s.underline())
                    .style_when(move || group.is_some(), |s| s.z_index(1))
            })
            .focus_visible(move |s| {
                s.border_color(move || t.accent())
                    .style_when(move || variant.get() == ButtonVariant::Link, |s| s.underline())
                    .style_when(move || group.is_some(), |s| s.z_index(1))
            })
            .active(move |s| {
                control_tilt(s, move || norm.get(), disabled)
                    .bg(move || active_bg(t, variant.get()))
                    .border_color(move || active_border(t, variant.get()))
                    .text_color(move || active_fg(t, variant.get()))
            })
            .disabled_style(move |s| {
                s.bg(AdaptiveColor::TRANSPARENT)
                    .border_color(move || disabled_border(t, variant.get()))
                    .text_color(move || t.disabled())
                    .scale(1.0)
                    .cursor(Cursor::Default)
            })
            .accessibility_label(move || {
                props
                    .accessibility_label
                    .get()
                    .or_else(|| label.get())
            })
            .on_press(move |_: &()| {
                cx.emit(ButtonEvent::Press);
                cx.emit(ButtonEvent::Click);
            })
            .child(button_leading_icon(props.icon, loading, size))
            .child(dynamic(move || {
                label.get().map(|text_val| {
                    text(text_val)
                        .style_when(move || !preserve_case.get(), |s| s.lowercase())
                        .into_element()
                })
            }))
            .child(props.children);

        join_group_edge(v, group)
    }

    /// Props of [`IconButton`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct IconButtonProps {
        /// Windows Phone monochrome icon to render.
        #[prop(default = IconName::Add)]
        pub icon: Prop<IconName>,
        /// Visual framing (`circle`/`default`, `primary`, `secondary`, `ghost`, `danger`, or `square`).
        #[prop(default)]
        pub variant: Prop<IconButtonVariant>,
        /// Renders a sharp `0px` square frame instead of the circular ring when `true`.
        #[prop(default)]
        pub square: Prop<bool>,
        /// Control size tier (`sm` `32pt`, `md` `40pt`, `lg` `48pt`).
        #[prop(default)]
        pub size: Prop<ControlSize>,
        /// Optional tooltip hint shown on pointer hover or keyboard focus.
        #[prop(default)]
        pub tooltip: Prop<Option<SharedString>>,
        /// Accessible name read by screen readers (falls back to `tooltip` or the icon name).
        #[prop(default)]
        pub label: Prop<Option<SharedString>>,
        /// Disables presses and dims the button.
        #[prop(default)]
        pub disabled: Prop<bool>,
        /// Marks the button as actively selected.
        #[prop(default)]
        pub selected: Prop<bool>,
        /// Shows an animated spinner in place of the icon and suppresses presses.
        #[prop(default)]
        pub loading: Prop<bool>,
    }

    /// Windows Phone icon-only action button (`40pt` circular `2px` ring by default
    /// across `circle`, `default`, `primary`, `secondary`, `ghost`, and `danger` variants,
    /// or `0px` square when `square` / `variant="square"` is set) with reverse-video press feedback.
    #[component]
    pub fn IconButton(props: IconButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let variant = props.variant;
        let square = props.square;
        let tooltip = props.tooltip;
        let label = props.label;
        let selected = props.selected;
        let loading = props.loading;
        let glyph = props.icon;

        let group = use_context::<ButtonGroupContext>();
        let group_focus = use_context::<ButtonGroupFocus>();
        let btn_ref = element_ref();
        if let Some(gf) = group_focus {
            gf.register(btn_ref);
        }
        let size = move || group.map_or_else(|| props.size.get(), |g| g.size.get());
        let off = move || props.disabled.get() || group.is_some_and(|g| g.disabled.get());
        let disabled = move || off() || loading.get();
        let is_square = move || square.get() || variant.get() == IconButtonVariant::Square;

        let v = base_button()
            .element_ref(&btn_ref)
            .disabled(disabled)
            .selected(selected)
            .busy(loading)
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .size(move || px(icon_button_side(size())))
            .hit_slop(move || {
                let s = icon_button_side(size());
                touch_hit_slop(s, s)
            })
            .style_when(is_square, |s| s.rounded(px(tokens::RADIUS)))
            .style_when(move || !is_square(), |s| s.rounded_full())
            .border(move || {
                if variant.get() == IconButtonVariant::Ghost {
                    px(0.0)
                } else if group.is_some() {
                    px(tokens::HAIRLINE)
                } else {
                    px(tokens::BORDER)
                }
            })
            .style_when(move || group.is_some() && selected.get(), |s| s.z_index(1))
            .border_color(move || {
                if selected.get() {
                    match variant.get() {
                        IconButtonVariant::Danger => t.danger(),
                        _ => t.accent(),
                    }
                } else {
                    match variant.get() {
                        IconButtonVariant::Circle
                        | IconButtonVariant::Default
                        | IconButtonVariant::Square => t.control_border(),
                        IconButtonVariant::Secondary => t.border(),
                        IconButtonVariant::Ghost => AdaptiveColor::TRANSPARENT,
                        IconButtonVariant::Primary => t.accent(),
                        IconButtonVariant::Danger => t.danger(),
                    }
                }
            })
            .bg(move || {
                if selected.get() {
                    match variant.get() {
                        IconButtonVariant::Danger => t.danger(),
                        _ => t.accent(),
                    }
                } else {
                    match variant.get() {
                        IconButtonVariant::Primary => t.accent(),
                        IconButtonVariant::Secondary => t.surface(),
                        _ => AdaptiveColor::TRANSPARENT,
                    }
                }
            })
            .text_color(move || {
                if selected.get() && variant.get() == IconButtonVariant::Danger {
                    on_danger(t)
                } else if selected.get() || variant.get() == IconButtonVariant::Primary {
                    t.on_accent()
                } else if variant.get() == IconButtonVariant::Danger {
                    t.danger()
                } else {
                    t.foreground()
                }
            })
            .transition()
            .duration(duration_fast)
            .ease_bezier(
                crate::foundation::motion::EASE_OUT_BEZIER.0,
                crate::foundation::motion::EASE_OUT_BEZIER.1,
                crate::foundation::motion::EASE_OUT_BEZIER.2,
                crate::foundation::motion::EASE_OUT_BEZIER.3,
            )
            .hover(move |s| {
                s.bg(move || {
                    if selected.get() {
                        match variant.get() {
                            IconButtonVariant::Danger => t.danger(),
                            _ => t.accent_dark(),
                        }
                    } else {
                        match variant.get() {
                            IconButtonVariant::Primary => t.accent_dark(),
                            IconButtonVariant::Secondary => t.inset(),
                            IconButtonVariant::Danger => t.danger().opacity(0.14),
                            _ => t.foreground().opacity(0.10),
                        }
                    }
                })
                .border_color(move || match variant.get() {
                    IconButtonVariant::Ghost => AdaptiveColor::TRANSPARENT,
                    IconButtonVariant::Primary => t.accent_dark(),
                    IconButtonVariant::Secondary => t.control_border(),
                    IconButtonVariant::Danger => t.danger(),
                    _ => t.accent(),
                })
                .style_when(move || group.is_some(), |s| s.z_index(1))
            })
            .focus_visible(move |s| {
                s.border_color(move || t.accent())
                    .style_when(move || group.is_some(), |s| s.z_index(1))
            })
            .active(move |s| {
                press_tilt(s, disabled)
                    .bg(move || match variant.get() {
                        IconButtonVariant::Primary => t.accent_dark(),
                        IconButtonVariant::Danger => t.danger(),
                        _ => t.contrast_bg(),
                    })
                    .border_color(move || match variant.get() {
                        IconButtonVariant::Primary => t.accent_dark(),
                        IconButtonVariant::Danger => t.danger(),
                        _ => t.contrast_bg(),
                    })
                    .text_color(move || match variant.get() {
                        IconButtonVariant::Primary => t.on_accent(),
                        IconButtonVariant::Danger => on_danger(t),
                        _ => t.contrast_fg(),
                    })
            })
            .disabled_style(move |s| {
                s.bg(AdaptiveColor::TRANSPARENT)
                    .border_color(move || match variant.get() {
                        IconButtonVariant::Ghost => AdaptiveColor::TRANSPARENT,
                        _ => t.border(),
                    })
                    .text_color(move || t.disabled())
                    .scale(1.0)
                    .cursor(Cursor::Default)
            })
            .accessibility_label(move || {
                Some(
                    label
                        .get()
                        .or_else(|| tooltip.get())
                        .unwrap_or_else(|| SharedString::from(glyph.get().name())),
                )
            })
            .tooltip(
                nsh_base::tooltip()
                    .disabled(move || tooltip.get().is_none())
                    .bg(move || t.chrome())
                    .border(px(tokens::HAIRLINE))
                    .border_color(move || t.control_border())
                    .px(px(tokens::SPACE_2))
                    .py(px(tokens::SPACE_1))
                    .rounded(px(tokens::RADIUS))
                    .child(
                        text(move || tooltip.get().unwrap_or_default())
                            .font_family(tokens::font_body())
                            .text_size(px(tokens::TYPE_CAPTION))
                            .text_color(move || t.foreground()),
                    ),
            )
            .on_press(move |_: &()| {
                cx.emit(ButtonEvent::Press);
                cx.emit(ButtonEvent::Click);
            })
            .child(button_leading_icon(
                Prop::bind(move || Some(glyph.get())),
                loading,
                size,
            ));

        join_group_edge(v, group)
    }

    /// Props of [`ButtonGroup`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct ButtonGroupProps {
        /// Axis along which joined items are arranged (`horizontal` or `vertical`).
        #[prop(default = Axis::Horizontal)]
        pub orientation: Prop<Axis>,
        /// Shared control size propagated to child buttons and text cells.
        #[prop(default)]
        pub size: Prop<ControlSize>,
        /// Disables every button inside the group.
        #[prop(default)]
        pub disabled: Prop<bool>,
        /// Accessible label describing the group.
        #[prop(default)]
        pub accessibility_label: Prop<Option<SharedString>>,
        /// Direct child buttons, [`ButtonGroupSeparator`], or [`ButtonGroupText`].
        pub children: Prop<Children>,
    }

    /// Joined sharp-edged strip of [`Button`], [`IconButton`], [`ButtonGroupSeparator`],
    /// and [`ButtonGroupText`] items overlapping borders by `-HAIRLINE` (`-1px`).
    #[component]
    pub fn ButtonGroup(props: ButtonGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let orientation = props.orientation;
        let focus_ctx = ButtonGroupFocus::default();
        provide_context(ButtonGroupContext {
            size: props.size,
            disabled: props.disabled,
            orientation,
        });
        provide_context(focus_ctx.clone());
        view()
            .role(AccessibilityRole::Group)
            .optional_label(props.accessibility_label)
            .items_stretch()
            .on_key_down(move |ev: &KeyEvent| {
                focus_ctx.handle_key(ev, orientation.get_untracked());
            })
            .style_when(
                move || orientation.get() == Axis::Horizontal,
                |s| s.flex_row().pl(px(tokens::HAIRLINE)),
            )
            .style_when(
                move || orientation.get() == Axis::Vertical,
                |s| s.flex_col().pt(px(tokens::HAIRLINE)),
            )
            .child(props.children)
    }

    /// Props of [`ButtonGroupSeparator`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct ButtonGroupSeparatorProps {}

    /// Sharp `1px` divider placed between items inside a [`ButtonGroup`].
    #[component]
    pub fn ButtonGroupSeparator(
        _props: ButtonGroupSeparatorProps,
        _cx: Scope<NoEvent>,
    ) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let group = use_context::<ButtonGroupContext>();
        let vertical = move || group.is_some_and(|g| g.orientation.get() == Axis::Vertical);
        let v = view()
            .flex_shrink_0()
            .self_stretch()
            .z_index(1)
            .style_when(move || !vertical(), |s| s.w(px(tokens::HAIRLINE)))
            .style_when(vertical, |s| s.h(px(tokens::HAIRLINE)))
            .bg(move || t.border())
            .accessibility_elements_hidden(true);
        match group {
            Some(g) => v
                .style_when(
                    move || g.orientation.get() == Axis::Horizontal,
                    |s| s.ml(px(-tokens::HAIRLINE)),
                )
                .style_when(
                    move || g.orientation.get() == Axis::Vertical,
                    |s| s.mt(px(-tokens::HAIRLINE)),
                ),
            None => v,
        }
    }

    /// Props of [`ButtonGroupText`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct ButtonGroupTextProps {
        /// Static text shown inside the joined cell (optional when children are passed).
        #[prop(default)]
        pub text: Prop<Option<SharedString>>,
        /// Control size tier (`sm`, `md`, `lg`); inherits from [`ButtonGroup`] when present.
        #[prop(default)]
        pub size: Prop<ControlSize>,
        /// Optional child elements inside the text cell.
        pub children: Prop<Children>,
    }

    /// Non-interactive label cell joined into a [`ButtonGroup`] strip.
    #[component]
    pub fn ButtonGroupText(props: ButtonGroupTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let group = use_context::<ButtonGroupContext>();
        let size = move || group.map_or_else(|| props.size.get(), |g| g.size.get());
        let text_prop = props.text;

        let v = view()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .min_h(move || px(button_height(size())))
            .px(move || px(button_padding_x(size())))
            .gap(move || px(button_gap(size())))
            .rounded(px(tokens::RADIUS))
            .border(px(tokens::HAIRLINE))
            .border_color(move || t.control_border())
            .bg(move || t.surface())
            .text_color(move || t.foreground())
            .font_family(tokens::font_body())
            .text_size(move || px(button_text_size(size())))
            .child(dynamic(move || {
                text_prop.get().map(|s| text(s).into_element())
            }))
            .child(props.children);

        join_group_edge(v, group)
    }

    /// Props of [`Link`] (and Rust alias [`HyperlinkButton`]).
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct LinkProps {
        /// Visible link label text (optional when custom children are provided).
        #[prop(default)]
        pub label: Prop<Option<SharedString>>,
        /// Target URL or in-app route path.
        #[prop(default)]
        pub href: Prop<Option<SharedString>>,
        /// How `href` is opened (`system` or `app`).
        #[prop(default)]
        pub open_with: Prop<LinkTarget>,
        /// Disables the link and dims it with `PhoneDisabledBrush`.
        #[prop(default)]
        pub disabled: Prop<bool>,
        /// Marks the link as representing the current page (`aria-current="page"`).
        #[prop(default)]
        pub current: Prop<bool>,
        /// Accessible name read by screen readers.
        #[prop(default)]
        pub accessibility_label: Prop<Option<SharedString>>,
        /// Optional children rendered inside the link.
        pub children: Prop<Children>,
    }

    /// Events emitted by [`Link`] / [`HyperlinkButton`].
    #[derive(Debug, Clone, PartialEq, Event)]
    pub enum LinkEvent {
        /// Emitted with the destination `href` when activated.
        #[args(href)]
        Open(SharedString),
        /// Emitted when activated via pointer or keyboard.
        Press,
        /// Alias of [`LinkEvent::Press`] for `onClick` / `.on_click(...)` ergonomics.
        Click,
    }

    /// Windows Phone `HyperlinkButton` / [`Link`]: accent text, `44pt` minimum
    /// touch target height, underline on hover and focus, and reverse-video press.
    #[component]
    pub fn Link(props: LinkProps, cx: Scope<LinkEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let label = props.label;
        let disabled = props.disabled;
        base_link()
            .href(props.href)
            .open_with(move || match props.open_with.get() {
                LinkTarget::App => LinkOpenWith::App,
                LinkTarget::System => LinkOpenWith::System,
            })
            .disabled(disabled)
            .current(props.current)
            .accessibility_label(props.accessibility_label)
            .flex_row()
            .items_center()
            .min_h(px(tokens::TOUCH_TARGET))
            .px(px(tokens::SPACE_1))
            .gap(px(tokens::SPACE_1))
            .rounded(px(tokens::RADIUS))
            .border(px(tokens::BORDER))
            .border_color(AdaptiveColor::TRANSPARENT)
            .bg(AdaptiveColor::TRANSPARENT)
            .font_family(tokens::font_body())
            .text_size(px(tokens::TYPE_BODY))
            .text_color(move || t.accent())
            .no_underline()
            .cursor_pointer()
            .transition()
            .duration(duration_fast)
            .hover(move |s| s.underline().text_color(move || t.accent_light()))
            .focus_visible(move |s| {
                s.underline()
                    .border_color(move || t.accent())
                    .bg(move || t.foreground().opacity(0.08))
            })
            .active(move |s| {
                press_tilt(s, move || disabled.get())
                    .underline()
                    .bg(move || t.contrast_bg())
                    .text_color(move || t.contrast_fg())
            })
            .disabled_style(move |s| {
                s.bg(AdaptiveColor::TRANSPARENT)
                    .border_color(AdaptiveColor::TRANSPARENT)
                    .text_color(move || t.disabled())
                    .no_underline()
                    .scale(1.0)
            })
            .on_open(move |href: &SharedString| cx.emit(LinkEvent::Open(href.clone())))
            .on_press(move || {
                cx.emit(LinkEvent::Press);
                cx.emit(LinkEvent::Click);
            })
            .child(dynamic(move || {
                label.get().map(|s| text(s).into_element())
            }))
            .child(props.children)
    }

    /// Props of [`Toggle`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct ToggleProps {
        /// Visible toggle label (optional when children are passed).
        #[prop(default)]
        pub label: Prop<Option<SharedString>>,
        /// Controlled pressed state; omit to manage state internally from `default_pressed`.
        #[prop(default)]
        pub pressed: Prop<Option<bool>>,
        /// Initial pressed state when `pressed` is omitted (uncontrolled).
        #[prop(default)]
        pub default_pressed: Prop<bool>,
        /// Visual framing (`default` `2px` border or `ghost`).
        #[prop(default)]
        pub variant: Prop<ToggleVariant>,
        /// Control size tier (`sm`, `md`, `lg`).
        #[prop(default)]
        pub size: Prop<ControlSize>,
        /// Optional leading Windows Phone icon.
        #[prop(default)]
        pub icon: Prop<Option<IconName>>,
        /// Keeps original casing (default `true`); set to `false` for classic Windows Phone lowercase styling.
        #[prop(default = true)]
        pub preserve_case: Prop<bool>,
        /// Disables toggling and dims the control.
        #[prop(default)]
        pub disabled: Prop<bool>,
        /// Identifier when used directly inside a [`ToggleGroup`].
        #[prop(default)]
        pub value: Prop<Option<SharedString>>,
        /// Override accessible label read by screen readers.
        #[prop(default)]
        pub accessibility_label: Prop<Option<SharedString>>,
        /// Optional child elements.
        pub children: Prop<Children>,
    }

    /// Events emitted by [`Toggle`].
    #[derive(Debug, Clone, PartialEq, Event)]
    pub enum ToggleEvent {
        /// Emitted when toggled with the requested `pressed` state.
        #[args(pressed)]
        Change(bool),
        /// Emitted whenever pressed via pointer or keyboard.
        Press,
    }

    /// Sharp-edged Metro two-state toggle button supporting controlled (`pressed`),
    /// uncontrolled (`default_pressed`), and [`ToggleGroup`] modes.
    #[component]
    pub fn Toggle(props: ToggleProps, cx: Scope<ToggleEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let label = props.label;
        let pressed_prop = props.pressed;
        let glyph = props.icon;
        let value_prop = props.value;
        let preserve_case = props.preserve_case;

        let group = use_context::<ToggleGroupContext>();
        let own = signal(props.default_pressed.get_untracked());
        let on = computed(move || match (group, value_prop.get()) {
            (Some(g), Some(v)) => g.value.with(|vals| vals.contains(&v)),
            _ => pressed_prop.get().unwrap_or_else(|| own.get()),
        });

        let size = move || group.map_or_else(|| props.size.get(), |g| g.size.get());
        let variant = move || group.map_or_else(|| props.variant.get(), |g| g.variant.get());
        let disabled = move || props.disabled.get() || group.is_some_and(|g| g.disabled.get());

        let request = move |next: bool| {
            trigger_haptic(WpHaptic::Selection);
            match (group, value_prop.get_untracked()) {
                (Some(g), Some(v)) => g.request.with(|f| f(v, next)),
                _ if pressed_prop.get_untracked().is_none() => own.set(next),
                _ => {}
            }
            cx.emit(ToggleEvent::Change(next));
            cx.emit(ToggleEvent::Press);
        };

        let icon_child = dynamic(move || {
            glyph
                .get()
                .map(|name| icon(name).size(px(button_icon_size(size()))).into_element())
        });
        let label_child = dynamic(move || {
            label.get().map(|s| {
                text(s)
                    .style_when(move || !preserve_case.get(), |el| el.lowercase())
                    .into_element()
            })
        });

        if let Some(g) = group {
            let joined = g.joined;
            let orient = g.orientation;
            toggle_look!(
                base_toggle(),
                t,
                move || on.get(),
                variant,
                size,
                disabled,
                move || preserve_case.get(),
                move || joined.get(),
                move || orient.get()
            )
            .pressed(move || on.get())
            .disabled(disabled)
            .accessibility_label(move || props.accessibility_label.get().or_else(|| label.get()))
            .on_change(move |next: &bool| request(*next))
            .child(icon_child)
            .child(label_child)
            .child(props.children)
            .into_element()
        } else {
            toggle_look!(
                view(),
                t,
                move || on.get(),
                variant,
                size,
                disabled,
                move || preserve_case.get(),
                || false,
                || Axis::Horizontal
            )
            .role(AccessibilityRole::Button)
            .focusable(move || !disabled())
            .cursor_pointer()
            .disabled(disabled)
            .focus_visible(move |s| {
                s.outline(px(tokens::BORDER))
                    .outline_color(move || t.accent())
            })
            .optional_label(move || props.accessibility_label.get().or_else(|| label.get()))
            .accessibility_state(move || AccessibilityState {
                pressed: Some(if on.get() { Checked::True } else { Checked::False }),
                ..AccessibilityState::default()
            })
            .on_press(move || request(!on.get_untracked()))
            .child(icon_child)
            .child(label_child)
            .child(props.children)
            .into_element()
        }
    }

    /// Props of [`ToggleGroup`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct ToggleGroupProps {
        /// Controlled list of active item values; omit to use uncontrolled `default_value`.
        #[prop(default)]
        pub value: Prop<Option<Vec<SharedString>>>,
        /// Initial selected values when `value` is omitted (uncontrolled).
        #[prop(default)]
        pub default_value: Prop<Vec<SharedString>>,
        /// Allows selecting multiple items simultaneously (`false` by default = single selection).
        #[prop(default)]
        pub multiple: Prop<bool>,
        /// Shared visual variant for child items (`default` or `ghost`).
        #[prop(default)]
        pub variant: Prop<ToggleVariant>,
        /// Shared size tier for child items (`sm`, `md`, `lg`).
        #[prop(default)]
        pub size: Prop<ControlSize>,
        /// Layout orientation (`horizontal` or `vertical`).
        #[prop(default = Axis::Horizontal)]
        pub orientation: Prop<Axis>,
        /// Gap between items in points (`0.0` by default joins items into a sharp `1px`-framed strip).
        #[prop(default)]
        pub spacing: Prop<f32>,
        /// Disables every item in the group.
        #[prop(default)]
        pub disabled: Prop<bool>,
        /// Accessible name read by screen readers for the group.
        #[prop(default)]
        pub accessibility_label: Prop<Option<SharedString>>,
        /// [`ToggleGroupItem`] or [`Toggle`] children.
        pub children: Prop<Children>,
    }

    /// Events emitted by [`ToggleGroup`].
    #[derive(Debug, Clone, PartialEq, Event)]
    pub enum ToggleGroupEvent {
        /// Emitted when selection changes with the updated list of selected values.
        #[args(value)]
        Change(Vec<SharedString>),
    }

    /// Sharp-edged Metro toggle strip supporting single (`multiple = false`) and
    /// multi-item (`multiple = true`) selection with roving arrow-key focus.
    ///
    /// Windows Phone (WP7/WP8) and UWP did not ship a native iOS-style segmented
    /// picker: use `ToggleGroup` for toolbar toggle commands (e.g. bold/italic/align),
    /// and prefer [`ListPicker`](crate::ui::pickers::ListPicker) (`Select`) or
    /// [`RadioGroup`](crate::ui::choices::RadioGroup) for mutually exclusive settings.
    #[component]
    pub fn ToggleGroup(props: ToggleGroupProps, cx: Scope<ToggleGroupEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let value_prop = props.value;
        let variant = props.variant;
        let multiple = props.multiple;
        let spacing = props.spacing;
        let orientation = props.orientation;

        let own = signal(props.default_value.get_untracked());
        let current = computed(move || value_prop.get().unwrap_or_else(|| own.get()));
        let joined = computed(move || spacing.get() <= 0.0);

        let req_fn: Box<dyn Fn(SharedString, bool)> = Box::new(move |id: SharedString, next_on: bool| {
            let allow_multi = multiple.get_untracked();
            let mut next: Vec<SharedString> = if next_on && !allow_multi {
                Vec::new()
            } else {
                current
                    .get_untracked()
                    .into_iter()
                    .filter(|v| *v != id)
                    .collect()
            };
            if next_on {
                next.push(id);
            }
            if value_prop.get_untracked().is_none() {
                own.set(next.clone());
            }
            cx.emit(ToggleGroupEvent::Change(next));
        });

        provide_context(ToggleGroupContext {
            value: current,
            size: props.size,
            variant,
            disabled: props.disabled,
            joined,
            orientation,
            request: stored(req_fn),
        });

        let axis = Some(orientation.get_untracked());

        view()
            .role(AccessibilityRole::Group)
            .optional_label(props.accessibility_label)
            .style_when(
                move || orientation.get() == Axis::Horizontal,
                |s| s.flex_row(),
            )
            .style_when(
                move || orientation.get() == Axis::Vertical,
                |s| s.flex_col(),
            )
            .style_when(
                move || joined.get() && variant.get() != ToggleVariant::Ghost,
                |s| {
                    s.border(px(tokens::HAIRLINE))
                        .border_color(move || t.foreground().opacity(0.35))
                        .overflow_hidden()
                },
            )
            .child(
                base_toggle_group()
                    .axis(axis)
                    .disabled(props.disabled)
                    .style_when(
                        move || orientation.get() == Axis::Horizontal && !joined.get(),
                        |s| s.flex_row().flex_wrap(),
                    )
                    .style_when(
                        move || orientation.get() == Axis::Horizontal && joined.get(),
                        |s| s.flex_row().ml(px(-tokens::HAIRLINE)),
                    )
                    .style_when(
                        move || orientation.get() == Axis::Vertical && !joined.get(),
                        |s| s.flex_col(),
                    )
                    .style_when(
                        move || orientation.get() == Axis::Vertical && joined.get(),
                        |s| s.flex_col().mt(px(-tokens::HAIRLINE)),
                    )
                    .items_center()
                    .gap(move || px(spacing.get().max(0.0)))
                    .child(props.children),
            )
    }

    /// Props of [`ToggleGroupItem`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct ToggleGroupItemProps {
        /// Unique value identifying this item within its [`ToggleGroup`].
        #[prop(default)]
        pub value: Prop<SharedString>,
        /// Optional visible label text.
        #[prop(default)]
        pub label: Prop<Option<SharedString>>,
        /// Optional leading Windows Phone icon.
        #[prop(default)]
        pub icon: Prop<Option<IconName>>,
        /// Keeps original casing (default `true`); set to `false` for classic Windows Phone lowercase styling.
        #[prop(default = true)]
        pub preserve_case: Prop<bool>,
        /// Disables this item independently.
        #[prop(default)]
        pub disabled: Prop<bool>,
        /// Override accessible label read by screen readers.
        #[prop(default)]
        pub accessibility_label: Prop<Option<SharedString>>,
        /// Child content inside the item.
        pub children: Prop<Children>,
    }

    /// Selectable item inside a [`ToggleGroup`].
    #[component]
    pub fn ToggleGroupItem(props: ToggleGroupItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let group = use_context::<ToggleGroupContext>();
        let mine = props.value;
        let label = props.label;
        let glyph = props.icon;
        let preserve_case = props.preserve_case;

        let pressed = move || {
            group.is_some_and(|g| g.value.with(|vals| vals.contains(&mine.get())))
        };
        let size = move || group.map_or(ControlSize::Medium, |g| g.size.get());
        let variant = move || group.map_or(ToggleVariant::Default, |g| g.variant.get());
        let disabled = move || props.disabled.get() || group.is_some_and(|g| g.disabled.get());
        let joined = move || group.is_some_and(|g| g.joined.get());
        let orientation = move || group.map_or(Axis::Horizontal, |g| g.orientation.get());

        toggle_look!(
            base_toggle(),
            t,
            pressed,
            variant,
            size,
            disabled,
            move || preserve_case.get(),
            joined,
            orientation
        )
        .pressed(pressed)
        .disabled(disabled)
        .accessibility_label(move || props.accessibility_label.get().or_else(|| label.get()))
        .on_change(move |next: &bool| {
            if let Some(g) = group {
                g.request.with(|f| f(mine.get_untracked(), *next));
            }
        })
        .child(dynamic(move || {
            glyph
                .get()
                .map(|name| icon(name).size(px(button_icon_size(size()))).into_element())
        }))
        .child(dynamic(move || {
            label.get().map(|s| {
                text(s)
                    .style_when(move || !preserve_case.get(), |el| el.lowercase())
                    .into_element()
            })
        }))
        .child(props.children)
    }
}

pub use components::{
    Button, ButtonElement, ButtonEvent, ButtonGroup, ButtonGroupElement, ButtonGroupProps,
    ButtonGroupSeparator, ButtonGroupSeparatorElement, ButtonGroupSeparatorProps,
    ButtonGroupText, ButtonGroupTextElement, ButtonGroupTextProps, ButtonProps, IconButton,
    IconButtonElement, IconButtonProps, Link, LinkElement, LinkEvent, LinkProps, Toggle,
    ToggleElement, ToggleEvent, ToggleGroup, ToggleGroupElement, ToggleGroupEvent,
    ToggleGroupItem, ToggleGroupItemElement, ToggleGroupItemProps, ToggleGroupProps, ToggleProps,
    button_group, button_group_separator, toggle_group,
};

// ---------------------------------------------------------------------------
// Rust Ergonomic Constructors & Aliases
// ---------------------------------------------------------------------------

/// Creates a standard Windows Phone [`Button`] with `label`.
pub fn button(label: impl IntoReactive<SharedString>) -> ButtonElement {
    let label: Prop<SharedString> = label.into_reactive().into();
    components::button().label(move || Some(label.get()))
}

/// Creates a primary accent [`Button`] with `label`.
pub fn button_primary(label: impl IntoReactive<SharedString>) -> ButtonElement {
    button(label).variant(ButtonVariant::Primary)
}

/// Creates a secondary surface [`Button`] with `label`.
pub fn button_secondary(label: impl IntoReactive<SharedString>) -> ButtonElement {
    button(label).variant(ButtonVariant::Secondary)
}

/// Creates a borderless ghost [`Button`] with `label`.
pub fn button_ghost(label: impl IntoReactive<SharedString>) -> ButtonElement {
    button(label).variant(ButtonVariant::Ghost)
}

/// Creates a destructive danger [`Button`] with `label`.
pub fn button_danger(label: impl IntoReactive<SharedString>) -> ButtonElement {
    button(label).variant(ButtonVariant::Danger)
}

/// Creates a link-styled [`Button`] with `label`.
pub fn button_link(label: impl IntoReactive<SharedString>) -> ButtonElement {
    button(label).variant(ButtonVariant::Link)
}

crate::wp_button_variants!(ButtonElement);
crate::wp_sizable!(ButtonElement);

/// Creates a circular Windows Phone [`IconButton`] for `icon_name` with accessible `label`.
pub fn icon_button(
    icon_name: IconName,
    label: impl IntoReactive<SharedString>,
) -> IconButtonElement {
    let label: Prop<SharedString> = label.into_reactive().into();
    components::icon_button()
        .icon(icon_name)
        .label(move || Some(label.get()))
}

impl IconButtonElement {
    /// Uses the authentic Windows Phone circular `2px` ring (`IconButtonVariant::Circle`).
    pub fn circle(self) -> Self {
        self.variant(IconButtonVariant::Circle)
    }
    /// Uses a borderless circular icon button (`IconButtonVariant::Ghost`).
    pub fn ghost(self) -> Self {
        self.variant(IconButtonVariant::Ghost)
    }
    /// Uses a solid accent circular fill (`IconButtonVariant::Primary`).
    pub fn primary(self) -> Self {
        self.variant(IconButtonVariant::Primary)
    }
    /// Uses a muted surface circular fill (`IconButtonVariant::Secondary`).
    pub fn secondary(self) -> Self {
        self.variant(IconButtonVariant::Secondary)
    }
    /// Uses a destructive crimson circular ring (`IconButtonVariant::Danger`).
    pub fn danger(self) -> Self {
        self.variant(IconButtonVariant::Danger)
    }
}

crate::wp_sizable!(IconButtonElement);
crate::wp_sizable!(ButtonGroupElement);

impl ButtonGroupElement {
    /// Arranges joined items horizontally (`.orientation(Axis::Horizontal)`).
    pub fn horizontal(self) -> Self {
        self.orientation(Axis::Horizontal)
    }
    /// Arranges joined items vertically (`.orientation(Axis::Vertical)`).
    pub fn vertical(self) -> Self {
        self.orientation(Axis::Vertical)
    }
}

/// Creates a [`ButtonGroupText`] cell displaying `label`.
pub fn button_group_text(label: impl IntoReactive<SharedString>) -> ButtonGroupTextElement {
    let label: Prop<SharedString> = label.into_reactive().into();
    components::button_group_text().text(move || Some(label.get()))
}

crate::wp_sizable!(ButtonGroupTextElement);

/// Rust alias for [`Link`], matching the Windows Phone `HyperlinkButton` control name.
pub type HyperlinkButton = Link;
/// Rust element builder alias for [`LinkElement`].
pub type HyperlinkButtonElement = LinkElement;
/// Rust props alias for [`LinkProps`].
pub type HyperlinkButtonProps = LinkProps;
/// Rust event alias for [`LinkEvent`].
pub type HyperlinkButtonEvent = LinkEvent;

/// Creates a Windows Phone [`Link`] (`HyperlinkButton`) with `label` and `href`.
pub fn link(
    label: impl IntoReactive<SharedString>,
    href: impl IntoReactive<SharedString>,
) -> LinkElement {
    let label: Prop<SharedString> = label.into_reactive().into();
    let href: Prop<SharedString> = href.into_reactive().into();
    components::link()
        .label(move || Some(label.get()))
        .href(move || Some(href.get()))
}

/// Creates a [`HyperlinkButton`] with `label` and `href` (alias of [`link`]).
pub fn hyperlink_button(
    label: impl IntoReactive<SharedString>,
    href: impl IntoReactive<SharedString>,
) -> LinkElement {
    link(label, href)
}

/// Creates a Metro [`Toggle`] with `label`.
pub fn toggle(label: impl IntoReactive<SharedString>) -> ToggleElement {
    let label: Prop<SharedString> = label.into_reactive().into();
    components::toggle().label(move || Some(label.get()))
}

crate::wp_sizable!(ToggleElement);
crate::wp_sizable!(ToggleGroupElement);

impl ToggleGroupElement {
    /// Arranges toggles horizontally (`.orientation(Axis::Horizontal)`).
    pub fn horizontal(self) -> Self {
        self.orientation(Axis::Horizontal)
    }
    /// Arranges toggles vertically (`.orientation(Axis::Vertical)`).
    pub fn vertical(self) -> Self {
        self.orientation(Axis::Vertical)
    }
}

/// Creates a [`ToggleGroupItem`] bound to `value` and displaying `label`.
pub fn toggle_group_item(
    value: impl IntoReactive<SharedString>,
    label: impl IntoReactive<SharedString>,
) -> ToggleGroupItemElement {
    let value: Prop<SharedString> = value.into_reactive().into();
    let label: Prop<SharedString> = label.into_reactive().into();
    components::toggle_group_item()
        .value(value)
        .label(move || Some(label.get()))
}

// ---------------------------------------------------------------------------
// TSX Registration
// ---------------------------------------------------------------------------

/// Registers all M2 action components for TSX (`import { ... } from "nsh-wpui"`).
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<Button>()
        .register::<IconButton>()
        .register::<ButtonGroup>()
        .register::<ButtonGroupSeparator>()
        .register::<ButtonGroupText>()
        .register::<Link>()
        .register::<Toggle>()
        .register::<ToggleGroup>()
        .register::<ToggleGroupItem>();
}
