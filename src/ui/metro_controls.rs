//! Missing Metro / Windows Phone 7–8 / WinRT core interactive, layout, and media controls:
//! - [`RepeatButton`]: press-and-hold auto-repeating Metro button
//! - [`SplitButton`] & [`SplitButtonItem`]: split primary action + dropdown menu button
//! - [`DropDownButton`]: unified dropdown action button
//! - [`RangeSlider`]: dual-thumb Metro range slider
//! - [`SearchBox`]: Windows 8 / Metro search input with suggestions, history, and clear action
//! - [`TimeZonePicker`] & [`TimeZoneOption`]: WP8 `date+time` classic time zone picker
//! - [`CalendarDatePicker`]: WP8.1 / WinRT compact date field + anchored [`Calendar`] popover
//! - [`PipsPager`]: Metro minimal page indicator pips with sliding window and nav buttons
//! - [`VariableSizedWrapGrid`] & [`VariableSizedWrapGridItem`]: Win8 Start Screen multi-span wrap grid
//! - [`ParallaxView`]: general Metro parallax scrolling backdrop container
//! - [`SuperImage`] & [`ImageCropper`]: placeholder fade-in image box and WP8 photo/avatar cropper

use std::{cell::Cell, rc::Rc, time::Duration};

use chrono::NaiveDate;
use nsh_base::{CalendarValue, Date, PopoverEvent, popover as base_popover};
use nsh_core::{
    AccessibilityState, KeyEvent, TouchEvent, TouchPhase,
    element::{JsObject, overlay},
    prelude::*,
};

use crate::{
    foundation::{
        drag_scroll::{claim_pointer, release_pointer, wp_scroll},
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        interaction::{ime_bottom_inset, safe_bottom, safe_left, safe_right, safe_top, touch_hit_slop},
        motion::{
            WpPresence, control_tilt, duration_fast, norm_from_point, press_tilt, transition_colors,
        },
        shorthand::ButtonVariant,
        typography::{body, caption, kicker, reset_inherited},
    },
    theme::{WpThemeHandle, on_accent_for, scoped_theme},
    tokens,
    ui::{
        fields::{InputVariant, input},
        pickers::{calendar, metro_appbar_circle_button},
    },
};

// ===========================================================================
// Shared Internal Styling Helpers (Zero Hardcoded Colors)
// ===========================================================================

fn on_danger(t: WpThemeHandle) -> AdaptiveColor {
    let bg = t.danger();
    AdaptiveColor::new(on_accent_for(bg.light), on_accent_for(bg.dark))
}

fn btn_rest_bg(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Primary => t.accent(),
        ButtonVariant::Secondary => t.surface(),
        ButtonVariant::Default | ButtonVariant::Ghost | ButtonVariant::Danger | ButtonVariant::Link => {
            AdaptiveColor::TRANSPARENT
        }
    }
}

fn btn_rest_border(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Default => t.control_border(),
        ButtonVariant::Primary => t.accent(),
        ButtonVariant::Secondary => t.border(),
        ButtonVariant::Ghost | ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
        ButtonVariant::Danger => t.danger(),
    }
}

fn btn_rest_fg(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Primary => t.on_accent(),
        ButtonVariant::Danger => t.danger(),
        ButtonVariant::Link => t.accent(),
        ButtonVariant::Default | ButtonVariant::Secondary | ButtonVariant::Ghost => t.foreground(),
    }
}

fn btn_hover_bg(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Primary => t.accent_dark(),
        ButtonVariant::Danger => t.danger().opacity(0.14),
        ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
        ButtonVariant::Default | ButtonVariant::Secondary | ButtonVariant::Ghost => {
            t.foreground().opacity(0.08)
        }
    }
}

fn btn_hover_border(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Default => t.accent(),
        ButtonVariant::Primary => t.accent_dark(),
        ButtonVariant::Secondary => t.control_border(),
        ButtonVariant::Ghost | ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
        ButtonVariant::Danger => t.danger(),
    }
}

fn btn_active_bg(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Primary => t.accent_dark(),
        ButtonVariant::Danger => t.danger(),
        ButtonVariant::Link => t.foreground().opacity(0.12),
        ButtonVariant::Default | ButtonVariant::Secondary | ButtonVariant::Ghost => t.accent(),
    }
}

fn btn_active_border(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Primary => t.accent_dark(),
        ButtonVariant::Danger => t.danger(),
        ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
        ButtonVariant::Default | ButtonVariant::Secondary | ButtonVariant::Ghost => t.accent(),
    }
}

fn btn_active_fg(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Primary => t.on_accent(),
        ButtonVariant::Danger => on_danger(t),
        ButtonVariant::Link => t.accent_light(),
        ButtonVariant::Default | ButtonVariant::Secondary | ButtonVariant::Ghost => t.on_accent(),
    }
}

fn btn_disabled_border(t: WpThemeHandle, variant: ButtonVariant) -> AdaptiveColor {
    match variant {
        ButtonVariant::Ghost | ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
        _ => t.border(),
    }
}

fn format_compact_number(v: f64) -> String {
    if !v.is_finite() {
        return "0".to_string();
    }
    let rounded = v.round();
    if (v - rounded).abs() < 1e-6 {
        format!("{}", rounded as i64)
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

// ===========================================================================
// 1. RepeatButton (Windows.UI.Xaml.Controls.Primitives.RepeatButton)
// ===========================================================================

/// Props for [`RepeatButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RepeatButtonProps {
    /// Optional visible label text on the button.
    #[prop(default)]
    pub label: Prop<Option<SharedString>>,
    /// Optional leading Windows Phone icon rendered before the label.
    #[prop(default)]
    pub icon: Prop<Option<IconName>>,
    /// Visual style variant (defaults to Metro `2px` outline [`ButtonVariant::Default`]).
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Delay in milliseconds after press before repeating begins (default `400`).
    #[prop(default = 400)]
    pub delay_ms: Prop<u32>,
    /// Interval in milliseconds between repeated `Click` events while held (default `100`).
    #[prop(default = 100)]
    pub interval_ms: Prop<u32>,
    /// Disables presses, cancels active repeat timers, and dims the button.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional child elements rendered inside the button.
    pub children: Prop<Children>,
}

/// Events emitted by [`RepeatButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RepeatButtonEvent {
    /// Emitted immediately on press-down and repeatedly at `interval_ms` after `delay_ms`.
    Click,
}

/// Windows Phone / WinRT `RepeatButton` (`Windows.UI.Xaml.Controls.Primitives.RepeatButton`):
/// fires [`RepeatButtonEvent::Click`] immediately when pressed and continues firing
/// periodically while held down after `delay_ms` at `interval_ms`, using authentic Metro
/// `0px` corners, `2px` border, `44pt` minimum height, reverse-video press feedback, and
/// [`control_tilt`].
#[component]
pub fn RepeatButton(props: RepeatButtonProps, cx: Scope<RepeatButtonEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let label = props.label;
    let variant = props.variant;
    let disabled = props.disabled;

    let norm = signal((0.0_f32, 0.0_f32));
    let measured = signal((0.0_f32, 0.0_f32));
    let is_holding = signal(false);

    let repeat_gen = signal(0_u64);
    let delay_task: Stored<Option<Spawned<()>>> = stored(None);
    let interval_task: Stored<Option<Spawned<()>>> = stored(None);

    let stop_repeating = move || {
        repeat_gen.update(|g| *g = g.wrapping_add(1));
        if let Some(task) = delay_task.replace(None) {
            task.cancel();
        }
        if let Some(task) = interval_task.replace(None) {
            task.cancel();
        }
        is_holding.set(false);
    };

    let start_repeating = move || {
        if disabled.get_untracked() || is_holding.get_untracked() {
            return;
        }
        stop_repeating();
        is_holding.set(true);
        let generation = repeat_gen.get_untracked();
        trigger_haptic(WpHaptic::Selection);
        cx.emit(RepeatButtonEvent::Click);

        if try_os().is_none() {
            return;
        }
        let delay = u64::from(props.delay_ms.get_untracked().max(1));
        let interval = u64::from(props.interval_ms.get_untracked().max(1));
        let t_delay = set_timeout(Duration::from_millis(delay), move || {
            if repeat_gen.try_get() != Some(generation)
                || disabled.get_untracked()
                || !is_holding.get_untracked()
            {
                return;
            }
            cx.emit(RepeatButtonEvent::Click);
            let t_int = set_interval(Duration::from_millis(interval), move || {
                if repeat_gen.try_get() != Some(generation)
                    || disabled.get_untracked()
                    || !is_holding.get_untracked()
                {
                    if let Some(task) = interval_task.replace(None) {
                        task.cancel();
                    }
                    return;
                }
                cx.emit(RepeatButtonEvent::Click);
            });
            if let Some(old) = interval_task.replace(Some(t_int)) {
                old.cancel();
            }
        });
        if let Some(old) = delay_task.replace(Some(t_delay)) {
            old.cancel();
        }
    };

    effect(move || {
        if disabled.get() {
            stop_repeating();
        }
    });

    cleanup(move || {
        if let Some(task) = delay_task.replace(None) {
            task.cancel();
        }
        if let Some(task) = interval_task.replace(None) {
            task.cancel();
        }
    });

    let is_disabled = move || disabled.get();

    view()
        .role(AccessibilityRole::Button)
        .focusable(move || !is_disabled())
        .disabled(is_disabled)
        .cursor(move || {
            if is_disabled() {
                Cursor::Default
            } else {
                Cursor::Pointer
            }
        })
        .optional_label(move || label.get())
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .min_h(px(tokens::TOUCH_TARGET))
        .px(px(tokens::SPACE_4))
        .gap(px(tokens::SPACE_2))
        .rounded(px(tokens::RADIUS))
        .border(move || {
            if variant.get() == ButtonVariant::Link {
                px(0.0)
            } else {
                px(tokens::BORDER)
            }
        })
        .border_color(move || {
            if is_holding.get() && !is_disabled() {
                btn_active_border(t, variant.get())
            } else {
                btn_rest_border(t, variant.get())
            }
        })
        .bg(move || {
            if is_holding.get() && !is_disabled() {
                btn_active_bg(t, variant.get())
            } else {
                btn_rest_bg(t, variant.get())
            }
        })
        .text_color(move || {
            if is_holding.get() && !is_disabled() {
                btn_active_fg(t, variant.get())
            } else {
                btn_rest_fg(t, variant.get())
            }
        })
        .font_family(tokens::font_body())
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(tokens::TYPE_BODY))
        .transition()
        .duration(duration_fast)
        .ease_bezier(
            crate::foundation::motion::EASE_OUT_BEZIER.0,
            crate::foundation::motion::EASE_OUT_BEZIER.1,
            crate::foundation::motion::EASE_OUT_BEZIER.2,
            crate::foundation::motion::EASE_OUT_BEZIER.3,
        )
        .hover(move |s| {
            s.bg(move || btn_hover_bg(t, variant.get()))
                .border_color(move || btn_hover_border(t, variant.get()))
        })
        .focus_visible(move |s| s.border_color(move || t.accent()))
        .active(move |s| {
            control_tilt(s, move || norm.get(), is_disabled)
                .bg(move || btn_active_bg(t, variant.get()))
                .border_color(move || btn_active_border(t, variant.get()))
                .text_color(move || btn_active_fg(t, variant.get()))
        })
        .disabled_style(move |s| {
            s.bg(AdaptiveColor::TRANSPARENT)
                .border_color(move || btn_disabled_border(t, variant.get()))
                .text_color(move || t.disabled())
                .scale(1.0)
                .cursor(Cursor::Default)
        })
        .on_layout(move |b: &Bounds<Points>| {
            measured.set((b.size.width.0, b.size.height.0));
        })
        .on_mouse_move(move |ev: &MouseEvent| {
            let (w, h) = measured.get_untracked();
            norm.set(norm_from_point(ev.position.x.0, ev.position.y.0, w, h));
        })
        .on_press_down(move |ev: &PressEvent| {
            let (w, h) = measured.get_untracked();
            norm.set(norm_from_point(ev.position.x.0, ev.position.y.0, w, h));
            start_repeating();
        })
        .on_press_up(move |_: &PressEvent| {
            norm.set((0.0, 0.0));
            stop_repeating();
        })
        .on_mouse_up(move |_: &MouseEvent| {
            norm.set((0.0, 0.0));
            stop_repeating();
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            norm.set((0.0, 0.0));
            stop_repeating();
        })
        .on_touch(move |ev: &TouchEvent| match ev.phase {
            TouchPhase::Start => start_repeating(),
            TouchPhase::End | TouchPhase::Cancel => {
                norm.set((0.0, 0.0));
                stop_repeating();
            }
            TouchPhase::Move => {}
        })
        .on_key_down(move |ev: &KeyEvent| {
            if is_disabled() {
                return;
            }
            if matches!(ev.key.as_str(), "Enter" | " ") {
                cx.emit(RepeatButtonEvent::Click);
            }
        })
        .child(dynamic(move || {
            props
                .icon
                .get()
                .map(|ic| icon(ic).size(px(18.0)).into_element())
        }))
        .child(dynamic(move || {
            label.get().map(|text_val| text(text_val).into_element())
        }))
        .child(props.children)
}

// ===========================================================================
// 2 & 3. SplitButton, DropDownButton & SplitButtonItem
// ===========================================================================

/// Menu item shared by [`SplitButton`] and [`DropDownButton`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct SplitButtonItem {
    /// Unique identifier reported by `onSelect` when the item is activated.
    pub id: SharedString,
    /// Visible label text rendered in the Metro dropdown menu.
    pub label: SharedString,
    /// Optional leading Windows Phone icon displayed before the label.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// Disables activation and dims this menu item when `true`.
    #[prop(default)]
    pub disabled: bool,
}

impl SplitButtonItem {
    /// Creates an enabled [`SplitButtonItem`] with `id` and display `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }

    /// Sets an optional leading icon.
    pub fn icon(mut self, icon_name: IconName) -> Self {
        self.icon = Some(icon_name);
        self
    }

    /// Marks this menu item disabled when `true`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

fn render_metro_dropdown_items(
    t: WpThemeHandle,
    items: Prop<Vec<SplitButtonItem>>,
    on_select: Rc<dyn Fn(SharedString)>,
) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Menu)
        .min_w(px(188.0))
        .flex_col()
        .bg(move || t.chrome())
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .border_color(move || t.control_border())
        .py(px(tokens::SPACE_1))
        .child(dynamic(move || {
            let list = items.get();
            if list.is_empty() {
                return view()
                    .px(px(tokens::SPACE_3))
                    .py(px(tokens::SPACE_2))
                    .child(caption(text("No actions")).text_color(move || t.subtle()))
                    .into_element();
            }
            let on_select = Rc::clone(&on_select);
            view()
                .flex_col()
                .children(list.into_iter().map(move |item| {
                    let id = item.id.clone();
                    let label = item.label.clone();
                    let item_icon = item.icon;
                    let item_disabled = item.disabled;
                    let cb = Rc::clone(&on_select);
                    transition_colors(view())
                        .role(AccessibilityRole::Menuitem)
                        .label(label.clone())
                        .disabled(item_disabled)
                        .focusable(!item_disabled)
                        .cursor(if item_disabled {
                            Cursor::Default
                        } else {
                            Cursor::Pointer
                        })
                        .min_h(px(tokens::TOUCH_TARGET))
                        .px(px(tokens::SPACE_3))
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_2))
                        .bg(AdaptiveColor::TRANSPARENT)
                        .text_color(move || {
                            if item_disabled {
                                t.disabled()
                            } else {
                                t.foreground()
                            }
                        })
                        .hover(move |s| {
                            s.bg(move || {
                                if item_disabled {
                                    AdaptiveColor::TRANSPARENT
                                } else {
                                    t.accent()
                                }
                            })
                            .text_color(move || {
                                if item_disabled {
                                    t.disabled()
                                } else {
                                    t.on_accent()
                                }
                            })
                        })
                        .active(move |s| {
                            s.bg(move || {
                                if item_disabled {
                                    AdaptiveColor::TRANSPARENT
                                } else {
                                    t.contrast_bg()
                                }
                            })
                            .text_color(move || {
                                if item_disabled {
                                    t.disabled()
                                } else {
                                    t.contrast_fg()
                                }
                            })
                        })
                        .on_press(move || {
                            if !item_disabled {
                                trigger_haptic(WpHaptic::Selection);
                                play_sound(WpSound::Tap);
                                cb(id.clone());
                            }
                        })
                        .child(item_icon.map(|ic| icon(ic).size(px(16.0))))
                        .child(
                            body(text(label))
                                .flex_1()
                                .min_w(px(0.0))
                                .number_of_lines(1),
                        )
                }))
                .into_element()
        }))
}

/// Props for [`SplitButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SplitButtonProps {
    /// Primary button label text.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Optional leading Windows Phone icon displayed in the primary segment.
    #[prop(default)]
    pub icon: Prop<Option<IconName>>,
    /// Visual style variant (defaults to Metro `2px` outline [`ButtonVariant::Default`]).
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Secondary dropdown menu actions.
    #[prop(default)]
    pub items: Prop<Vec<SplitButtonItem>>,
    /// Disables both primary and dropdown segments.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Controlled open state for the dropdown menu.
    pub open: Prop<Option<bool>>,
}

/// Events emitted by [`SplitButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SplitButtonEvent {
    /// Emitted when the primary action segment is pressed.
    Click,
    /// Emitted when a secondary dropdown menu item is selected (passes `item.id`).
    #[args(id)]
    Select(SharedString),
    /// Emitted when the dropdown menu opens or closes.
    #[args(open)]
    OpenChange(bool),
}

/// Metro / WinRT split action button combining a primary action segment, a
/// `2px` vertical divider, and a `44pt`-wide dropdown toggle segment opening a
/// sharp `0px` `PhoneChromeBrush` menu.
#[component]
pub fn SplitButton(props: SplitButtonProps, cx: Scope<SplitButtonEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let variant = props.variant;
    let disabled = props.disabled;
    let own_open = signal(false);
    let is_open = move || props.open.get().unwrap_or_else(|| own_open.get());

    let set_open = move |next: bool| {
        if next && disabled.get_untracked() {
            return;
        }
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(SplitButtonEvent::OpenChange(next));
    };

    let is_disabled = move || disabled.get();

    let primary_btn = transition_colors(view())
        .role(AccessibilityRole::Button)
        .label(move || props.label.get())
        .focusable(move || !is_disabled())
        .disabled(is_disabled)
        .cursor(move || {
            if is_disabled() {
                Cursor::Default
            } else {
                Cursor::Pointer
            }
        })
        .flex_row()
        .items_center()
        .justify_center()
        .min_h(px(tokens::TOUCH_TARGET))
        .px(px(tokens::SPACE_4))
        .gap(px(tokens::SPACE_2))
        .bg(move || btn_rest_bg(t, variant.get()))
        .text_color(move || {
            if is_disabled() {
                t.disabled()
            } else {
                btn_rest_fg(t, variant.get())
            }
        })
        .hover(move |s| {
            s.bg(move || {
                if is_disabled() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    btn_hover_bg(t, variant.get())
                }
            })
        })
        .active(move |s| {
            press_tilt(s, is_disabled)
                .bg(move || btn_active_bg(t, variant.get()))
                .text_color(move || btn_active_fg(t, variant.get()))
        })
        .on_press(move || {
            if !is_disabled() {
                trigger_haptic(WpHaptic::Selection);
                cx.emit(SplitButtonEvent::Click);
            }
        })
        .child(dynamic(move || {
            props
                .icon
                .get()
                .map(|ic| icon(ic).size(px(18.0)).into_element())
        }))
        .child(
            text(move || props.label.get())
                .font_family(tokens::font_body())
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(tokens::TYPE_BODY)),
        );

    let divider = view()
        .w(px(tokens::BORDER))
        .self_stretch()
        .bg(move || {
            if is_disabled() {
                t.border()
            } else if variant.get() == ButtonVariant::Primary {
                t.on_accent().opacity(0.35)
            } else {
                btn_rest_border(t, variant.get())
            }
        });

    let toggle_btn = transition_colors(view())
        .role(AccessibilityRole::Button)
        .label(move || {
            let lbl = props.label.get();
            if lbl.is_empty() {
                SharedString::from("More options")
            } else {
                SharedString::from(format!("{lbl} menu"))
            }
        })
        .focusable(move || !is_disabled())
        .disabled(is_disabled)
        .accessibility_state(move || AccessibilityState {
            expanded: Some(is_open()),
            has_popup: true,
            disabled: is_disabled(),
            ..AccessibilityState::default()
        })
        .cursor(move || {
            if is_disabled() {
                Cursor::Default
            } else {
                Cursor::Pointer
            }
        })
        .min_w(px(tokens::TOUCH_TARGET))
        .min_h(px(tokens::TOUCH_TARGET))
        .items_center()
        .justify_center()
        .bg(move || {
            if is_open() && !is_disabled() {
                btn_active_bg(t, variant.get())
            } else {
                btn_rest_bg(t, variant.get())
            }
        })
        .text_color(move || {
            if is_disabled() {
                t.disabled()
            } else if is_open() {
                btn_active_fg(t, variant.get())
            } else {
                btn_rest_fg(t, variant.get())
            }
        })
        .hover(move |s| {
            s.bg(move || {
                if is_disabled() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    btn_hover_bg(t, variant.get())
                }
            })
        })
        .active(move |s| {
            s.bg(move || btn_active_bg(t, variant.get()))
                .text_color(move || btn_active_fg(t, variant.get()))
        })
        .on_press(move || {
            if !is_disabled() {
                set_open(!is_open());
            }
        })
        .child(icon(IconName::ChevronDown).size(px(16.0)));

    let trigger = view()
        .flex_row()
        .flex_shrink_0()
        .items_stretch()
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .border_color(move || {
            if is_disabled() {
                btn_disabled_border(t, variant.get())
            } else if is_open() {
                t.accent()
            } else {
                btn_rest_border(t, variant.get())
            }
        })
        .child(primary_btn)
        .child(divider)
        .child(toggle_btn);

    let on_select: Rc<dyn Fn(SharedString)> = Rc::new(move |id: SharedString| {
        cx.emit(SplitButtonEvent::Select(id));
        set_open(false);
    });

    base_popover()
        .open(move || Some(is_open()))
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(px(tokens::SPACE_1))
        .popup_style(|s| s.p(px(0.0)).bg(AdaptiveColor::TRANSPARENT))
        .on_open_change(move |ev: &PopoverEvent| {
            if let PopoverEvent::OpenChange(next, _) = ev {
                set_open(*next);
            }
        })
        .trigger(trigger)
        .child(render_metro_dropdown_items(t, props.items, on_select))
}

/// Props for [`DropDownButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropDownButtonProps {
    /// Visible label text on the dropdown button.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Optional leading Windows Phone icon rendered before the label.
    #[prop(default)]
    pub icon: Prop<Option<IconName>>,
    /// Visual style variant (defaults to Metro `2px` outline [`ButtonVariant::Default`]).
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Menu items displayed when the dropdown opens.
    #[prop(default)]
    pub items: Prop<Vec<SplitButtonItem>>,
    /// Disables pressing and opening the dropdown menu.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Controlled open state for the dropdown menu.
    pub open: Prop<Option<bool>>,
}

/// Events emitted by [`DropDownButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropDownButtonEvent {
    /// Emitted when a menu item is selected (passes `item.id`).
    #[args(id)]
    Select(SharedString),
    /// Emitted when the dropdown menu opens or closes.
    #[args(open)]
    OpenChange(bool),
}

/// Metro / WinRT dropdown action button: unified `2px`-bordered rectangular
/// button with trailing [`IconName::ChevronDown`] glyph opening a sharp `0px`
/// `PhoneChromeBrush` menu.
#[component]
pub fn DropDownButton(
    props: DropDownButtonProps,
    cx: Scope<DropDownButtonEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let variant = props.variant;
    let disabled = props.disabled;
    let own_open = signal(false);
    let is_open = move || props.open.get().unwrap_or_else(|| own_open.get());

    let set_open = move |next: bool| {
        if next && disabled.get_untracked() {
            return;
        }
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(DropDownButtonEvent::OpenChange(next));
    };

    let is_disabled = move || disabled.get();

    let trigger = transition_colors(view())
        .role(AccessibilityRole::Button)
        .label(move || props.label.get())
        .focusable(move || !is_disabled())
        .disabled(is_disabled)
        .accessibility_state(move || AccessibilityState {
            expanded: Some(is_open()),
            has_popup: true,
            disabled: is_disabled(),
            ..AccessibilityState::default()
        })
        .cursor(move || {
            if is_disabled() {
                Cursor::Default
            } else {
                Cursor::Pointer
            }
        })
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .min_h(px(tokens::TOUCH_TARGET))
        .px(px(tokens::SPACE_4))
        .gap(px(tokens::SPACE_2))
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .border_color(move || {
            if is_disabled() {
                btn_disabled_border(t, variant.get())
            } else if is_open() {
                t.accent()
            } else {
                btn_rest_border(t, variant.get())
            }
        })
        .bg(move || {
            if is_open() && !is_disabled() {
                btn_active_bg(t, variant.get())
            } else {
                btn_rest_bg(t, variant.get())
            }
        })
        .text_color(move || {
            if is_disabled() {
                t.disabled()
            } else if is_open() {
                btn_active_fg(t, variant.get())
            } else {
                btn_rest_fg(t, variant.get())
            }
        })
        .hover(move |s| {
            s.bg(move || {
                if is_disabled() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    btn_hover_bg(t, variant.get())
                }
            })
            .border_color(move || {
                if is_disabled() {
                    btn_disabled_border(t, variant.get())
                } else {
                    btn_hover_border(t, variant.get())
                }
            })
        })
        .active(move |s| {
            press_tilt(s, is_disabled)
                .bg(move || btn_active_bg(t, variant.get()))
                .border_color(move || btn_active_border(t, variant.get()))
                .text_color(move || btn_active_fg(t, variant.get()))
        })
        .on_press(move || {
            if !is_disabled() {
                set_open(!is_open());
            }
        })
        .child(dynamic(move || {
            props
                .icon
                .get()
                .map(|ic| icon(ic).size(px(18.0)).into_element())
        }))
        .child(
            text(move || props.label.get())
                .font_family(tokens::font_body())
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(tokens::TYPE_BODY)),
        )
        .child(icon(IconName::ChevronDown).size(px(16.0)));

    let on_select: Rc<dyn Fn(SharedString)> = Rc::new(move |id: SharedString| {
        cx.emit(DropDownButtonEvent::Select(id));
        set_open(false);
    });

    base_popover()
        .open(move || Some(is_open()))
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(px(tokens::SPACE_1))
        .popup_style(|s| s.p(px(0.0)).bg(AdaptiveColor::TRANSPARENT))
        .on_open_change(move |ev: &PopoverEvent| {
            if let PopoverEvent::OpenChange(next, _) = ev {
                set_open(*next);
            }
        })
        .trigger(trigger)
        .child(render_metro_dropdown_items(t, props.items, on_select))
}

// ===========================================================================
// 4. RangeSlider (Dual-Thumb Metro Range Selector)
// ===========================================================================

const RANGE_RAIL_H: f32 = 4.0;
const RANGE_THUMB_W: f32 = 12.0;
const RANGE_THUMB_H: f32 = 30.0;

fn snap_range_value(value: f64, min: f64, max: f64, step: f64) -> f64 {
    let hi = max.max(min);
    let clamped = value.clamp(min, hi);
    if step > 0.0 && step.is_finite() {
        let steps = ((clamped - min) / step).round();
        let snapped = (min + steps * step).clamp(min, hi);
        (snapped * 1_000_000.0).round() / 1_000_000.0
    } else {
        clamped
    }
}

fn clamp_range_pair(raw_start: f64, raw_end: f64, min: f64, max: f64, step: f64) -> (f64, f64) {
    let s = snap_range_value(raw_start, min, max, step);
    let e = snap_range_value(raw_end, min, max, step);
    if s <= e { (s, e) } else { (e, e) }
}

/// Props for [`RangeSlider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RangeSliderProps {
    /// Minimum bound of the range (default `0.0`).
    #[prop(default)]
    pub min: Prop<f64>,
    /// Maximum bound of the range (default `100.0`).
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Step increment for snapping values (default `1.0`).
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// Controlled lower bound value.
    pub start: Prop<Option<f64>>,
    /// Controlled upper bound value.
    pub end: Prop<Option<f64>>,
    /// Initial lower bound when uncontrolled (default `20.0`).
    #[prop(default = 20.0)]
    pub default_start: Prop<f64>,
    /// Initial upper bound when uncontrolled (default `80.0`).
    #[prop(default = 80.0)]
    pub default_end: Prop<f64>,
    /// Optional label rendered above the range slider.
    #[prop(default)]
    pub label: Prop<Option<SharedString>>,
    /// Shows the `tabular_nums` formatted range readout when `true` (default `true`).
    #[prop(default = true)]
    pub show_values: Prop<bool>,
    /// Disables dragging, nudge buttons, and keyboard input.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`RangeSlider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RangeSliderEvent {
    /// Emitted whenever either range bound changes (always satisfies `start <= end`).
    Change {
        /// Updated lower bound of the selected range.
        start: f64,
        /// Updated upper bound of the selected range.
        end: f64,
    },
}

/// Dual-thumb Windows Phone Metro range selector with `inset` background rail,
/// `accent` selected span, two `12x30` sharp `contrast_bg` thumbs (`44pt` hit
/// area), nearest-thumb pointer/touch drag, step snapping, nudge buttons, and
/// `tabular_nums` numeric readout.
#[component]
pub fn RangeSlider(props: RangeSliderProps, cx: Scope<RangeSliderEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let disabled = props.disabled;
    let init_pair = clamp_range_pair(
        props.default_start.get_untracked(),
        props.default_end.get_untracked(),
        props.min.get_untracked(),
        props.max.get_untracked(),
        props.step.get_untracked(),
    );
    let own_start = signal(init_pair.0);
    let own_end = signal(init_pair.1);

    let effective_pair = computed(move || {
        let min_v = props.min.get();
        let max_v = props.max.get().max(min_v);
        let step_v = props.step.get();
        let s = props.start.get().unwrap_or_else(|| own_start.get());
        let e = props.end.get().unwrap_or_else(|| own_end.get());
        clamp_range_pair(s, e, min_v, max_v, step_v)
    });

    let emit_pair = move |next_s: f64, next_e: f64| {
        if disabled.get_untracked() {
            return;
        }
        let min_v = props.min.get_untracked();
        let max_v = props.max.get_untracked().max(min_v);
        let step_v = props.step.get_untracked();
        let s = snap_range_value(next_s, min_v, max_v, step_v);
        let e = snap_range_value(next_e, min_v, max_v, step_v);
        let (clamped_s, clamped_e) = if s <= e { (s, e) } else { (e, e) };
        let (cur_s, cur_e) = effective_pair.get_untracked();
        if (clamped_s - cur_s).abs() < 1e-9 && (clamped_e - cur_e).abs() < 1e-9 {
            return;
        }
        if props.start.get_untracked().is_none() {
            own_start.set(clamped_s);
        }
        if props.end.get_untracked().is_none() {
            own_end.set(clamped_e);
        }
        trigger_haptic(WpHaptic::Selection);
        cx.emit(RangeSliderEvent::Change {
            start: clamped_s,
            end: clamped_e,
        });
    };

    let nudge_start = move |delta_steps: f64| {
        let min_v = props.min.get_untracked();
        let max_v = props.max.get_untracked().max(min_v);
        let raw_step = props.step.get_untracked();
        let step_v = if raw_step > 0.0 {
            raw_step
        } else {
            (max_v - min_v) / 20.0
        };
        let (cur_s, cur_e) = effective_pair.get_untracked();
        let target = (cur_s + delta_steps * step_v).clamp(min_v, cur_e);
        emit_pair(target, cur_e);
    };

    let nudge_end = move |delta_steps: f64| {
        let min_v = props.min.get_untracked();
        let max_v = props.max.get_untracked().max(min_v);
        let raw_step = props.step.get_untracked();
        let step_v = if raw_step > 0.0 {
            raw_step
        } else {
            (max_v - min_v) / 20.0
        };
        let (cur_s, cur_e) = effective_pair.get_untracked();
        let target = (cur_e + delta_steps * step_v).clamp(cur_s, max_v);
        emit_pair(cur_s, target);
    };

    let track_width = signal(280.0_f32);
    let active_thumb: Rc<Cell<Option<u8>>> = Rc::new(Cell::new(None));

    let value_from_x = move |x: f32| -> f64 {
        let w = track_width.get_untracked().max(1.0);
        let frac = (x / w).clamp(0.0, 1.0) as f64;
        let min_v = props.min.get_untracked();
        let max_v = props.max.get_untracked().max(min_v);
        min_v + frac * (max_v - min_v)
    };

    let apply_drag = move |thumb: u8, val: f64| {
        let (cur_s, cur_e) = effective_pair.get_untracked();
        if thumb == 0 {
            emit_pair(val.min(cur_e), cur_e);
        } else {
            emit_pair(cur_s, val.max(cur_s));
        }
    };

    let start_frac = computed(move || {
        let min_v = props.min.get();
        let span = (props.max.get() - min_v).max(1e-9);
        let (s, _) = effective_pair.get();
        ((s - min_v) / span).clamp(0.0, 1.0) as f32
    });

    let end_frac = computed(move || {
        let min_v = props.min.get();
        let span = (props.max.get() - min_v).max(1e-9);
        let (_, e) = effective_pair.get();
        ((e - min_v) / span).clamp(0.0, 1.0) as f32
    });

    let is_disabled = move || disabled.get();
    let has_label = move || props.label.with(|l| l.as_ref().is_some_and(|s| !s.is_empty()));
    let has_header = move || has_label() || props.show_values.get();

    let thumb_down = Rc::clone(&active_thumb);
    let thumb_move = Rc::clone(&active_thumb);
    let thumb_up = Rc::clone(&active_thumb);
    let thumb_leave = Rc::clone(&active_thumb);
    let thumb_touch = Rc::clone(&active_thumb);

    let mini_step_btn = move |lbl: &'static str, glyph: IconName, on_step: Rc<dyn Fn()>| {
        transition_colors(view())
            .role(AccessibilityRole::Button)
            .label(lbl)
            .focusable(move || !is_disabled())
            .disabled(is_disabled)
            .cursor(move || {
                if is_disabled() {
                    Cursor::Default
                } else {
                    Cursor::Pointer
                }
            })
            .w(px(28.0))
            .h(px(24.0))
            .hit_slop(touch_hit_slop(28.0, 24.0))
            .rounded(px(tokens::RADIUS))
            .border(px(tokens::HAIRLINE))
            .border_color(move || {
                if is_disabled() {
                    t.border()
                } else {
                    t.control_border()
                }
            })
            .items_center()
            .justify_center()
            .text_color(move || {
                if is_disabled() {
                    t.disabled()
                } else {
                    t.foreground()
                }
            })
            .hover(move |s| {
                s.bg(move || {
                    if is_disabled() {
                        AdaptiveColor::TRANSPARENT
                    } else {
                        t.foreground().opacity(0.08)
                    }
                })
            })
            .active(move |s| {
                s.bg(move || t.accent())
                    .border_color(move || t.accent())
                    .text_color(move || t.on_accent())
            })
            .on_press(move || {
                if !is_disabled() {
                    on_step();
                }
            })
            .child(icon(glyph).size(px(12.0)))
    };

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_1))
        .child(when(has_header, move || {
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .style_when(move || !has_label(), |s| s.justify_end())
                .gap(px(tokens::SPACE_2))
                .child(when(has_label, move || {
                    text(move || props.label.get().unwrap_or_default())
                        .flex_1()
                        .min_w(px(0.0))
                        .font_family(tokens::font_body())
                        .text_size(px(tokens::TYPE_BODY))
                        .text_color(move || {
                            if is_disabled() {
                                t.disabled()
                            } else {
                                t.subtle()
                            }
                        })
                }))
                .child(when(props.show_values, move || {
                    text(move || {
                        let (s, e) = effective_pair.get();
                        format!(
                            "{} \u{2013} {}",
                            format_compact_number(s),
                            format_compact_number(e)
                        )
                    })
                    .tabular_nums()
                    .font_family(tokens::font_body())
                    .text_size(px(tokens::TYPE_BODY))
                    .text_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else {
                            t.foreground()
                        }
                    })
                }))
        }))
        .child(
            view()
                .relative()
                .w_full()
                .h(px(tokens::TOUCH_TARGET))
                .justify_center()
                .cursor(move || {
                    if is_disabled() {
                        Cursor::Default
                    } else {
                        Cursor::Pointer
                    }
                })
                .on_layout(move |b: &Bounds<Points>| {
                    track_width.set(b.size.width.0.max(1.0));
                })
                .on_press_down(move |ev: &PressEvent| {
                    if is_disabled() {
                        return;
                    }
                    let val = value_from_x(ev.position.x.0);
                    let (cur_s, cur_e) = effective_pair.get_untracked();
                    let ds = (val - cur_s).abs();
                    let de = (val - cur_e).abs();
                    let chosen = if ds < de || ((ds - de).abs() < 1e-6 && val <= cur_s) {
                        0
                    } else {
                        1
                    };
                    thumb_down.set(Some(chosen));
                    apply_drag(chosen, val);
                })
                .on_mouse_move(move |ev: &MouseEvent| {
                    if let Some(chosen) = thumb_move.get() {
                        let val = value_from_x(ev.position.x.0);
                        apply_drag(chosen, val);
                    }
                })
                .on_press_up(move |_: &PressEvent| thumb_up.set(None))
                .on_mouse_leave(move |_: &MouseEvent| thumb_leave.set(None))
                .on_touch(move |ev: &TouchEvent| {
                    if is_disabled() {
                        thumb_touch.set(None);
                        return;
                    }
                    let Some(pt) = ev.points.first() else {
                        return;
                    };
                    match ev.phase {
                        TouchPhase::Start => {
                            claim_pointer(pt.id);
                            let val = value_from_x(pt.location.x.0);
                            let (cur_s, cur_e) = effective_pair.get_untracked();
                            let ds = (val - cur_s).abs();
                            let de = (val - cur_e).abs();
                            let chosen = if ds < de || ((ds - de).abs() < 1e-6 && val <= cur_s) {
                                0
                            } else {
                                1
                            };
                            thumb_touch.set(Some(chosen));
                            apply_drag(chosen, val);
                        }
                        TouchPhase::Move => {
                            if let Some(chosen) = thumb_touch.get() {
                                let val = value_from_x(pt.location.x.0);
                                apply_drag(chosen, val);
                            }
                        }
                        TouchPhase::End | TouchPhase::Cancel => {
                            release_pointer(pt.id);
                            thumb_touch.set(None);
                        }
                    }
                })
                .child(
                    view()
                        .relative()
                        .w_full()
                        .h(px(RANGE_RAIL_H))
                        .rounded(px(tokens::RADIUS))
                        .bg(move || t.inset())
                        .child(
                            view()
                                .absolute()
                                .top_0()
                                .h_full()
                                .left(move || relative(start_frac.get()))
                                .w(move || relative((end_frac.get() - start_frac.get()).max(0.0)))
                                .bg(move || t.accent())
                                .opacity(move || if is_disabled() { 0.4_f32 } else { 1.0_f32 }),
                        ),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Adjustable)
                        .label("Range start")
                        .focusable(move || !is_disabled())
                        .disabled(is_disabled)
                        .absolute()
                        .top(px((tokens::TOUCH_TARGET - RANGE_THUMB_H) * 0.5))
                        .left(move || {
                            let w = track_width.get();
                            px((start_frac.get() * w - RANGE_THUMB_W * 0.5)
                                .clamp(0.0, (w - RANGE_THUMB_W).max(0.0)))
                        })
                        .w(px(RANGE_THUMB_W))
                        .h(px(RANGE_THUMB_H))
                        .hit_slop(touch_hit_slop(RANGE_THUMB_W, RANGE_THUMB_H))
                        .rounded(px(tokens::RADIUS))
                        .bg(move || t.contrast_bg())
                        .border(px(tokens::BORDER))
                        .border_color(move || t.background())
                        .opacity(move || if is_disabled() { 0.4_f32 } else { 1.0_f32 })
                        .focus_visible(move |s| s.border_color(move || t.accent()))
                        .on_key_down(move |ev: &KeyEvent| match ev.key.as_str() {
                            "ArrowLeft" | "ArrowDown" => nudge_start(-1.0),
                            "ArrowRight" | "ArrowUp" => nudge_start(1.0),
                            "Home" => {
                                let (_, cur_e) = effective_pair.get_untracked();
                                emit_pair(props.min.get_untracked(), cur_e);
                            }
                            "End" => {
                                let (_, cur_e) = effective_pair.get_untracked();
                                emit_pair(cur_e, cur_e);
                            }
                            _ => {}
                        }),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Adjustable)
                        .label("Range end")
                        .focusable(move || !is_disabled())
                        .disabled(is_disabled)
                        .absolute()
                        .top(px((tokens::TOUCH_TARGET - RANGE_THUMB_H) * 0.5))
                        .left(move || {
                            let w = track_width.get();
                            px((end_frac.get() * w - RANGE_THUMB_W * 0.5)
                                .clamp(0.0, (w - RANGE_THUMB_W).max(0.0)))
                        })
                        .w(px(RANGE_THUMB_W))
                        .h(px(RANGE_THUMB_H))
                        .hit_slop(touch_hit_slop(RANGE_THUMB_W, RANGE_THUMB_H))
                        .rounded(px(tokens::RADIUS))
                        .bg(move || t.contrast_bg())
                        .border(px(tokens::BORDER))
                        .border_color(move || t.background())
                        .opacity(move || if is_disabled() { 0.4_f32 } else { 1.0_f32 })
                        .focus_visible(move |s| s.border_color(move || t.accent()))
                        .on_key_down(move |ev: &KeyEvent| match ev.key.as_str() {
                            "ArrowLeft" | "ArrowDown" => nudge_end(-1.0),
                            "ArrowRight" | "ArrowUp" => nudge_end(1.0),
                            "Home" => {
                                let (cur_s, _) = effective_pair.get_untracked();
                                emit_pair(cur_s, cur_s);
                            }
                            "End" => {
                                let (cur_s, _) = effective_pair.get_untracked();
                                emit_pair(cur_s, props.max.get_untracked());
                            }
                            _ => {}
                        }),
                ),
        )
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_1))
                        .child(mini_step_btn(
                            "Decrease start",
                            IconName::Minus,
                            Rc::new(move || nudge_start(-1.0)),
                        ))
                        .child(mini_step_btn(
                            "Increase start",
                            IconName::Plus,
                            Rc::new(move || nudge_start(1.0)),
                        )),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_1))
                        .child(mini_step_btn(
                            "Decrease end",
                            IconName::Minus,
                            Rc::new(move || nudge_end(-1.0)),
                        ))
                        .child(mini_step_btn(
                            "Increase end",
                            IconName::Plus,
                            Rc::new(move || nudge_end(1.0)),
                        )),
                ),
        )
}

// ===========================================================================
// 5. SearchBox (Windows.UI.Xaml.Controls.SearchBox)
// ===========================================================================

/// Props for [`SearchBox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SearchBoxProps {
    /// Controlled query text value.
    pub value: Prop<Option<SharedString>>,
    /// Initial query text when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder text rendered when the query is empty (default `"search"`).
    #[prop(default = SharedString::from("search"))]
    pub placeholder: Prop<SharedString>,
    /// Candidate search suggestions filtered live as the user types.
    #[prop(default)]
    pub suggestions: Prop<Vec<SharedString>>,
    /// Recent search history entries shown when the query is empty and focused.
    #[prop(default)]
    pub history: Prop<Vec<SharedString>>,
    /// Maximum number of suggestions or history rows shown (default `5`).
    #[prop(default = 5)]
    pub max_suggestions: Prop<u32>,
    /// Disables input, clear, and search submission.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`SearchBox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchBoxEvent {
    /// Emitted whenever the search query text changes.
    #[args(value)]
    Change(SharedString),
    /// Emitted when the user submits the query via Enter or the search icon button.
    #[args(query)]
    QuerySubmitted(SharedString),
    /// Emitted when the user clicks a suggestion or history row.
    #[args(suggestion)]
    SuggestionChosen(SharedString),
    /// Emitted when the inline clear button clears the query.
    Clear,
}

/// Windows 8 / Metro `SearchBox` (`Windows.UI.Xaml.Controls.SearchBox`):
/// high-contrast text field with inline clear button, accent/reverse-video
/// magnifying-glass submit button, recent history list when focused and empty,
/// and live-filtered suggestions dropdown.
#[component]
pub fn SearchBox(props: SearchBoxProps, cx: Scope<SearchBoxEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let disabled = props.disabled;
    let own_val = signal(props.default_value.get_untracked());
    let focused = signal(false);
    let dropdown_open = signal(false);

    let current_val = computed(move || props.value.get().unwrap_or_else(|| own_val.get()));
    let is_disabled = move || disabled.get();

    let set_value = move |next: SharedString| {
        if props.value.get_untracked().is_none() {
            own_val.set(next.clone());
        }
        cx.emit(SearchBoxEvent::Change(next));
    };

    let submit_query = move || {
        if is_disabled() {
            return;
        }
        dropdown_open.set(false);
        let q = current_val.get_untracked();
        trigger_haptic(WpHaptic::Selection);
        cx.emit(SearchBoxEvent::QuerySubmitted(q));
    };

    let visible_entries = computed(move || {
        let limit = props.max_suggestions.get() as usize;
        if limit == 0 {
            return (false, Vec::<SharedString>::new());
        }
        let q = current_val.get();
        let trimmed = q.trim().to_lowercase();
        if trimmed.is_empty() {
            let list = props.history.with(|h| h.iter().take(limit).cloned().collect());
            (true, list)
        } else {
            let list = props.suggestions.with(|s| {
                s.iter()
                    .filter(|item| item.to_lowercase().contains(&trimmed))
                    .take(limit)
                    .cloned()
                    .collect()
            });
            (false, list)
        }
    });

    let show_dropdown = move || {
        !is_disabled()
            && dropdown_open.get()
            && visible_entries.with(|(_, items)| !items.is_empty())
    };

    view()
        .w_full()
        .flex_col()
        .child(
            transition_colors(view())
                .w_full()
                .min_h(px(tokens::TOUCH_TARGET))
                .flex_row()
                .items_stretch()
                .rounded(px(tokens::RADIUS))
                .border(move || {
                    if focused.get() {
                        px(tokens::ACCENT_BAR)
                    } else {
                        px(tokens::BORDER)
                    }
                })
                .border_color(move || {
                    if is_disabled() {
                        t.border()
                    } else if focused.get() {
                        t.accent()
                    } else {
                        t.control_border()
                    }
                })
                .bg(move || {
                    if is_disabled() {
                        t.inset()
                    } else if focused.get() {
                        t.input_bg()
                    } else {
                        t.input_idle()
                    }
                })
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .px(px(tokens::SPACE_3))
                        .justify_center()
                        .child(
                            input()
                                .variant(InputVariant::Unstyled)
                                .value(move || Some(current_val.get()))
                                .placeholder(move || Some(props.placeholder.get()))
                                .disabled(is_disabled)
                                .return_key_type(ReturnKeyType::Search)
                                .on_focus(move || {
                                    focused.set(true);
                                    dropdown_open.set(true);
                                })
                                .on_blur(move || {
                                    focused.set(false);
                                })
                                .on_change(move |next: &SharedString| {
                                    dropdown_open.set(true);
                                    set_value(next.clone());
                                })
                                .on_submit(move |_: &SharedString| {
                                    submit_query();
                                }),
                        ),
                )
                .child(when(
                    move || !is_disabled() && !current_val.with(|s| s.is_empty()),
                    move || {
                        transition_colors(view())
                            .role(AccessibilityRole::Button)
                            .label("Clear search")
                            .focusable(true)
                            .cursor_pointer()
                            .w(px(36.0))
                            .self_stretch()
                            .items_center()
                            .justify_center()
                            .text_color(move || t.input_fg())
                            .hover(move |s| s.bg(move || t.foreground().opacity(0.10)))
                            .active(move |s| {
                                s.bg(move || t.contrast_bg())
                                    .text_color(move || t.contrast_fg())
                            })
                            .on_press(move || {
                                set_value(SharedString::default());
                                cx.emit(SearchBoxEvent::Clear);
                                dropdown_open.set(true);
                            })
                            .child(icon(IconName::Close).size(px(14.0)))
                    },
                ))
                .child(
                    transition_colors(view())
                        .role(AccessibilityRole::Button)
                        .label("Submit search")
                        .focusable(move || !is_disabled())
                        .disabled(is_disabled)
                        .cursor(move || {
                            if is_disabled() {
                                Cursor::Default
                            } else {
                                Cursor::Pointer
                            }
                        })
                        .w(px(tokens::TOUCH_TARGET))
                        .self_stretch()
                        .items_center()
                        .justify_center()
                        .bg(move || {
                            if is_disabled() {
                                AdaptiveColor::TRANSPARENT
                            } else if focused.get() {
                                t.accent()
                            } else {
                                t.contrast_bg()
                            }
                        })
                        .text_color(move || {
                            if is_disabled() {
                                t.disabled()
                            } else if focused.get() {
                                t.on_accent()
                            } else {
                                t.contrast_fg()
                            }
                        })
                        .hover(move |s| {
                            s.bg(move || {
                                if is_disabled() {
                                    AdaptiveColor::TRANSPARENT
                                } else {
                                    t.accent_dark()
                                }
                            })
                            .text_color(move || {
                                if is_disabled() {
                                    t.disabled()
                                } else {
                                    t.on_accent()
                                }
                            })
                        })
                        .active(move |s| {
                            s.bg(move || t.accent())
                                .text_color(move || t.on_accent())
                        })
                        .on_press(move || {
                            submit_query();
                        })
                        .child(icon(IconName::Search).size(px(18.0))),
                ),
        )
        .child(when(show_dropdown, move || {
            on_key("escape", move |_| {
                if dropdown_open.get_untracked() {
                    dropdown_open.set(false);
                }
            });
            view()
                .w_full()
                .mt(px(-tokens::BORDER))
                .flex_col()
                .rounded(px(tokens::RADIUS))
                .border(px(tokens::BORDER))
                .border_color(move || t.accent())
                .bg(move || t.chrome())
                .child(dynamic(move || {
                    let (is_history, items) = visible_entries.get();
                    view()
                        .role(AccessibilityRole::Listbox)
                        .w_full()
                        .flex_col()
                        .child(is_history.then(move || {
                            view()
                                .px(px(tokens::SPACE_3))
                                .pt(px(tokens::SPACE_2))
                                .pb(px(tokens::SPACE_1))
                                .child(
                                    caption(text("RECENT"))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || t.subtle()),
                                )
                        }))
                        .children(items.into_iter().map(move |entry| {
                            let val = entry.clone();
                            transition_colors(view())
                                .role(AccessibilityRole::Option)
                                .label(val.clone())
                                .focusable(true)
                                .cursor_pointer()
                                .w_full()
                                .min_h(px(tokens::TOUCH_TARGET))
                                .px(px(tokens::SPACE_3))
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_2))
                                .text_color(move || t.foreground())
                                .hover(move |s| {
                                    s.bg(move || t.accent())
                                        .text_color(move || t.on_accent())
                                })
                                .active(move |s| {
                                    s.bg(move || t.contrast_bg())
                                        .text_color(move || t.contrast_fg())
                                })
                                .on_press(move || {
                                    trigger_haptic(WpHaptic::Selection);
                                    dropdown_open.set(false);
                                    set_value(val.clone());
                                    cx.emit(SearchBoxEvent::SuggestionChosen(val.clone()));
                                })
                                .child(
                                    icon(if is_history {
                                        IconName::Clock
                                    } else {
                                        IconName::Search
                                    })
                                    .size(px(15.0)),
                                )
                                .child(
                                    body(text(entry))
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .number_of_lines(1),
                                )
                        }))
                        .into_element()
                }))
        }))
}

// ===========================================================================
// 6. TimeZonePicker & TimeZoneOption (WP8 Settings -> date+time)
// ===========================================================================

/// One selectable time zone entry for [`TimeZonePicker`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct TimeZoneOption {
    /// IANA or Windows time zone identifier (e.g. `"Asia/Shanghai"`).
    pub id: SharedString,
    /// Formatted UTC offset label (e.g. `"UTC+08:00"`).
    pub offset_label: SharedString,
    /// Display city / region name (e.g. `"Beijing, Hong Kong, Singapore, Taipei"`).
    pub name: SharedString,
    /// Offset from UTC in minutes (e.g. `480` for UTC+08:00, `-300` for UTC-05:00).
    pub offset_minutes: i32,
}

impl TimeZoneOption {
    /// Creates a new [`TimeZoneOption`].
    pub fn new(
        id: impl Into<SharedString>,
        offset_label: impl Into<SharedString>,
        name: impl Into<SharedString>,
        offset_minutes: i32,
    ) -> Self {
        Self {
            id: id.into(),
            offset_label: offset_label.into(),
            name: name.into(),
            offset_minutes,
        }
    }
}

/// Returns the built-in WP8 standard time zone catalog spanning UTC-12:00 to UTC+14:00.
pub fn wp_builtin_time_zones() -> Vec<TimeZoneOption> {
    vec![
        TimeZoneOption::new("Etc/GMT+12", "UTC-12:00", "International Date Line West", -720),
        TimeZoneOption::new("Pacific/Pago_Pago", "UTC-11:00", "Coordinated Universal Time-11", -660),
        TimeZoneOption::new("Pacific/Honolulu", "UTC-10:00", "Hawaii (Honolulu)", -600),
        TimeZoneOption::new("America/Anchorage", "UTC-09:00", "Alaska (Anchorage)", -540),
        TimeZoneOption::new("America/Los_Angeles", "UTC-08:00", "Pacific Time (Los Angeles)", -480),
        TimeZoneOption::new("America/Denver", "UTC-07:00", "Mountain Time (Denver)", -420),
        TimeZoneOption::new("America/Chicago", "UTC-06:00", "Central Time (Chicago)", -360),
        TimeZoneOption::new("America/New_York", "UTC-05:00", "Eastern Time (New York)", -300),
        TimeZoneOption::new("America/Halifax", "UTC-04:00", "Atlantic Time (Halifax)", -240),
        TimeZoneOption::new("America/Sao_Paulo", "UTC-03:00", "Brasilia, Sao Paulo", -180),
        TimeZoneOption::new("Atlantic/South_Georgia", "UTC-02:00", "Coordinated Universal Time-02", -120),
        TimeZoneOption::new("Atlantic/Azores", "UTC-01:00", "Azores", -60),
        TimeZoneOption::new("Europe/London", "UTC+00:00", "Dublin, Edinburgh, Lisbon, London", 0),
        TimeZoneOption::new("Europe/Paris", "UTC+01:00", "Amsterdam, Berlin, Brussels, Paris", 60),
        TimeZoneOption::new("Africa/Cairo", "UTC+02:00", "Athens, Cairo, Helsinki, Jerusalem", 120),
        TimeZoneOption::new("Europe/Moscow", "UTC+03:00", "Moscow, St. Petersburg, Riyadh", 180),
        TimeZoneOption::new("Asia/Dubai", "UTC+04:00", "Abu Dhabi, Dubai, Muscat", 240),
        TimeZoneOption::new("Asia/Karachi", "UTC+05:00", "Islamabad, Karachi, Tashkent", 300),
        TimeZoneOption::new("Asia/Kolkata", "UTC+05:30", "Chennai, Kolkata, Mumbai, New Delhi", 330),
        TimeZoneOption::new("Asia/Dhaka", "UTC+06:00", "Astana, Dhaka", 360),
        TimeZoneOption::new("Asia/Bangkok", "UTC+07:00", "Bangkok, Hanoi, Jakarta", 420),
        TimeZoneOption::new(
            "Asia/Shanghai",
            "UTC+08:00",
            "Beijing, Hong Kong, Singapore, Taipei",
            480,
        ),
        TimeZoneOption::new("Asia/Tokyo", "UTC+09:00", "Osaka, Sapporo, Seoul, Tokyo", 540),
        TimeZoneOption::new("Australia/Adelaide", "UTC+09:30", "Adelaide, Darwin", 570),
        TimeZoneOption::new("Australia/Sydney", "UTC+10:00", "Canberra, Melbourne, Sydney", 600),
        TimeZoneOption::new("Pacific/Guadalcanal", "UTC+11:00", "Solomon Is., New Caledonia", 660),
        TimeZoneOption::new("Pacific/Auckland", "UTC+12:00", "Auckland, Wellington", 720),
        TimeZoneOption::new("Pacific/Apia", "UTC+13:00", "Nuku'alofa, Samoa", 780),
        TimeZoneOption::new("Pacific/Kiritimati", "UTC+14:00", "Kiritimati Island", 840),
    ]
}

/// Props for [`TimeZonePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimeZonePickerProps {
    /// Controlled selected time zone `id`.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected time zone `id` when uncontrolled (default `"Asia/Shanghai"`).
    #[prop(default = SharedString::from("Asia/Shanghai"))]
    pub default_value: Prop<SharedString>,
    /// Custom list of time zones; uses [`wp_builtin_time_zones`] when empty.
    #[prop(default)]
    pub options: Prop<Vec<TimeZoneOption>>,
    /// Optional subtle header label rendered above the trigger.
    #[prop(default)]
    pub label: Prop<Option<SharedString>>,
    /// Shows a live search input inside the full-screen picker overlay (default `true`).
    #[prop(default = true)]
    pub searchable: Prop<bool>,
    /// Disables opening the time zone picker.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`TimeZonePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimeZonePickerEvent {
    /// Emitted when the user picks a time zone (passes `option.id`).
    #[args(id)]
    Change(SharedString),
}

/// Classic Windows Phone 8 `date+time` time zone selector: compact trigger
/// showing the active `tabular_nums` UTC offset and city name, opening a
/// full-screen Metro `CHOOSE TIME ZONE` overlay with search filtering,
/// accent-highlighted active selection, and bottom circular AppBar cancel button.
#[component]
pub fn TimeZonePicker(
    props: TimeZonePickerProps,
    cx: Scope<TimeZonePickerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let disabled = props.disabled;
    let own_val = signal(props.default_value.get_untracked());
    let open = signal(false);
    let search_query = signal(SharedString::default());
    let presence = WpPresence::new(move || open.get(), 180.0, tokens::DURATION_FAST);

    let effective_options = computed(move || {
        props.options.with(|opts| {
            if opts.is_empty() {
                wp_builtin_time_zones()
            } else {
                opts.clone()
            }
        })
    });

    let current_id = computed(move || props.value.get().unwrap_or_else(|| own_val.get()));

    let active_option = computed(move || {
        let id = current_id.get();
        effective_options.with(|list| {
            list.iter()
                .find(|o| o.id == id)
                .cloned()
                .or_else(|| list.first().cloned())
        })
    });

    let is_disabled = move || disabled.get();

    let choose = move |id: SharedString| {
        if props.value.get_untracked().is_none() {
            own_val.set(id.clone());
        }
        trigger_haptic(WpHaptic::Selection);
        cx.emit(TimeZonePickerEvent::Change(id));
        open.set(false);
    };

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_1))
        .child(dynamic(move || {
            props
                .label
                .get()
                .filter(|s| !s.is_empty())
                .map(|lbl| {
                    body(text(lbl))
                        .text_color(move || if is_disabled() { t.disabled() } else { t.subtle() })
                        .into_element()
                })
        }))
        .child(
            transition_colors(view())
                .role(AccessibilityRole::Combobox)
                .label(move || {
                    props
                        .label
                        .get()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| SharedString::from("Time zone"))
                })
                .focusable(move || !is_disabled())
                .disabled(is_disabled)
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(open.get()),
                    has_popup: true,
                    disabled: is_disabled(),
                    ..AccessibilityState::default()
                })
                .cursor(move || {
                    if is_disabled() {
                        Cursor::Default
                    } else {
                        Cursor::Pointer
                    }
                })
                .w_full()
                .min_h(px(tokens::TOUCH_TARGET))
                .px(px(tokens::SPACE_3))
                .py(px(tokens::SPACE_2))
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_2))
                .rounded(px(tokens::RADIUS))
                .border(px(tokens::BORDER))
                .border_color(move || {
                    if is_disabled() {
                        t.border()
                    } else if open.get() {
                        t.accent()
                    } else {
                        t.control_border()
                    }
                })
                .bg(move || if is_disabled() { t.inset() } else { t.background() })
                .on_press(move || {
                    if !is_disabled() {
                        search_query.set(SharedString::default());
                        open.set(true);
                    }
                })
                .child(
                    icon(IconName::Globe)
                        .size(px(16.0))
                        .text_color(move || if is_disabled() { t.disabled() } else { t.accent() }),
                )
                .child(
                    text(move || {
                        active_option
                            .get()
                            .map(|o| o.offset_label)
                            .unwrap_or_else(|| SharedString::from("UTC+00:00"))
                    })
                    .tabular_nums()
                    .font_family(tokens::font_body())
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(tokens::TYPE_BODY))
                    .text_color(move || if is_disabled() { t.disabled() } else { t.accent() }),
                )
                .child(
                    text(move || {
                        active_option
                            .get()
                            .map(|o| o.name)
                            .unwrap_or_else(|| SharedString::from("Select time zone"))
                    })
                    .flex_1()
                    .min_w(px(0.0))
                    .number_of_lines(1)
                    .font_family(tokens::font_body())
                    .text_size(px(tokens::TYPE_BODY))
                    .text_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else {
                            t.foreground()
                        }
                    }),
                )
                .child(
                    icon(IconName::ChevronDown)
                        .size(px(14.0))
                        .text_color(move || if is_disabled() { t.disabled() } else { t.subtle() }),
                ),
        )
        .child(when(
            move || presence.mounted.get(),
            move || {
                overlay()
                    .absolute()
                    .inset_0()
                    .role(AccessibilityRole::Dialog)
                    .label("Choose time zone")
                    .pointer_events(move || presence.pointer_events())
                    .on_cancel(move || open.set(false))
                    .child(
                        reset_inherited(view())
                            .size_full()
                            .bind_opacity(&presence.progress)
                            .pointer_events(move || presence.pointer_events())
                            .bg(move || t.chrome())
                            .text_color(move || t.foreground())
                            .flex_col()
                            .pt(move || safe_top(tokens::SPACE_4))
                            .pb(move || ime_bottom_inset(0.0))
                            .pl(move || safe_left(0.0))
                            .pr(move || safe_right(0.0))
                            .child(
                                view()
                                    .flex_1()
                                    .min_h(px(0.0))
                                    .px(px(tokens::SPACE_6))
                                    .pt(px(tokens::SPACE_2))
                                    .flex_col()
                                    .gap(px(tokens::SPACE_4))
                                    .child(
                                        kicker(text("CHOOSE TIME ZONE"))
                                            .text_color(move || t.foreground()),
                                    )
                                    .child(when(props.searchable, move || {
                                        input()
                                            .value(move || Some(search_query.get()))
                                            .placeholder("Filter time zones...")
                                            .return_key_type(ReturnKeyType::Search)
                                            .on_change(move |q: &SharedString| {
                                                search_query.set(q.clone());
                                            })
                                    }))
                                    .child(wp_scroll().flex_1().w_full().child(dynamic(move || {
                                        let q = search_query.get().trim().to_lowercase();
                                        let cur = current_id.get();
                                        let filtered: Vec<TimeZoneOption> =
                                            effective_options.with(|all| {
                                                all.iter()
                                                    .filter(|tz| {
                                                        q.is_empty()
                                                            || tz.name.to_lowercase().contains(&q)
                                                            || tz.id.to_lowercase().contains(&q)
                                                            || tz
                                                                .offset_label
                                                                .to_lowercase()
                                                                .contains(&q)
                                                    })
                                                    .cloned()
                                                    .collect()
                                            });
                                        if filtered.is_empty() {
                                            return view()
                                                .py(px(tokens::SPACE_4))
                                                .child(
                                                    body(text("No matching time zones"))
                                                        .text_color(move || t.subtle()),
                                                )
                                                .into_element();
                                        }
                                        view()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_1))
                                            .children(filtered.into_iter().map(move |tz| {
                                                let id = tz.id.clone();
                                                let is_sel = cur == id;
                                                let row_label =
                                                    format!("{} {}", tz.offset_label, tz.name);
                                                transition_colors(view())
                                                    .role(AccessibilityRole::Option)
                                                    .label(row_label)
                                                    .focusable(true)
                                                    .cursor_pointer()
                                                    .accessibility_state(move || {
                                                        AccessibilityState {
                                                            selected: is_sel,
                                                            ..AccessibilityState::default()
                                                        }
                                                    })
                                                    .w_full()
                                                    .min_h(px(52.0))
                                                    .px(px(tokens::SPACE_2))
                                                    .py(px(tokens::SPACE_2))
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap(px(tokens::SPACE_3))
                                                    .hover(move |s| s.bg(move || t.surface()))
                                                    .on_press(move || choose(id.clone()))
                                                    .child(
                                                        view()
                                                            .flex_1()
                                                            .min_w(px(0.0))
                                                            .flex_col()
                                                            .gap(px(2.0))
                                                            .child(
                                                                text(tz.offset_label)
                                                                    .tabular_nums()
                                                                    .font_family(
                                                                        tokens::font_body(),
                                                                    )
                                                                    .font_weight(
                                                                        FontWeight::SEMIBOLD,
                                                                    )
                                                                    .text_size(px(
                                                                        tokens::TYPE_BODY,
                                                                    ))
                                                                    .text_color(move || {
                                                                        if is_sel {
                                                                            t.accent()
                                                                        } else {
                                                                            t.subtle()
                                                                        }
                                                                    }),
                                                            )
                                                            .child(
                                                                text(tz.name)
                                                                    .font_family(
                                                                        tokens::font_body(),
                                                                    )
                                                                    .text_size(px(
                                                                        tokens::TYPE_SUBTITLE,
                                                                    ))
                                                                    .text_color(move || {
                                                                        if is_sel {
                                                                            t.accent()
                                                                        } else {
                                                                            t.foreground()
                                                                        }
                                                                    }),
                                                            ),
                                                    )
                                                    .child(is_sel.then(move || {
                                                        icon(IconName::Check)
                                                            .size(px(18.0))
                                                            .text_color(move || t.accent())
                                                    }))
                                            }))
                                            .into_element()
                                    }))),
                            )
                            .child(
                                view()
                                    .w_full()
                                    .h(px(tokens::APPBAR_H))
                                    .pb(move || safe_bottom(0.0))
                                    .bg(move || t.chrome())
                                    .border_t_1()
                                    .border_color(move || t.border())
                                    .flex_row()
                                    .items_center()
                                    .justify_center()
                                    .child(metro_appbar_circle_button(
                                        t,
                                        IconName::Close,
                                        || SharedString::from("cancel"),
                                        move || open.set(false),
                                    )),
                            ),
                    )
            },
        ))
}

// ===========================================================================
// 7. CalendarDatePicker (WP8.1 / WinRT Compact Date Field + Calendar Popover)
// ===========================================================================

fn parse_iso_date(raw: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d").ok()
}

fn format_iso_date(d: NaiveDate) -> SharedString {
    SharedString::from(d.format("%Y-%m-%d").to_string())
}

/// Props for [`CalendarDatePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalendarDatePickerProps {
    /// Controlled ISO date string (`"YYYY-MM-DD"`).
    pub value: Prop<Option<SharedString>>,
    /// Initial ISO date string when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<Option<SharedString>>,
    /// Optional subtle header label rendered above the date field.
    #[prop(default)]
    pub label: Prop<Option<SharedString>>,
    /// Placeholder text displayed when no date is selected (default `"select a date"`).
    #[prop(default = SharedString::from("select a date"))]
    pub placeholder: Prop<SharedString>,
    /// Disables opening the calendar popup.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`CalendarDatePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CalendarDatePickerEvent {
    /// Emitted when the user picks a date from the dropdown calendar (`"YYYY-MM-DD"`).
    #[args(value)]
    Change(SharedString),
    /// Emitted when the dropdown calendar opens or closes.
    #[args(open)]
    OpenChange(bool),
}

/// Windows Phone 8.1 / WinRT `CalendarDatePicker`: compact `2px`-bordered Metro
/// date trigger (`tabular_nums` ISO date + trailing calendar glyph) opening an
/// anchored [`Calendar`](crate::ui::pickers::Calendar) month grid popover.
#[component]
pub fn CalendarDatePicker(
    props: CalendarDatePickerProps,
    cx: Scope<CalendarDatePickerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let disabled = props.disabled;
    let own_val = signal(props.default_value.get_untracked());
    let open = signal(false);

    let current_str = computed(move || props.value.get().or_else(|| own_val.get()));
    let current_date = computed(move || {
        current_str
            .get()
            .and_then(|s| parse_iso_date(&s))
            .map(Date::from)
            .unwrap_or_default()
    });

    let is_disabled = move || disabled.get();

    let set_open = move |next: bool| {
        if next && is_disabled() {
            return;
        }
        open.set(next);
        cx.emit(CalendarDatePickerEvent::OpenChange(next));
    };

    let trigger = transition_colors(view())
        .role(AccessibilityRole::Combobox)
        .label(move || {
            props
                .label
                .get()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| SharedString::from("Calendar date picker"))
        })
        .focusable(move || !is_disabled())
        .disabled(is_disabled)
        .accessibility_state(move || AccessibilityState {
            expanded: Some(open.get()),
            has_popup: true,
            disabled: is_disabled(),
            ..AccessibilityState::default()
        })
        .cursor(move || {
            if is_disabled() {
                Cursor::Default
            } else {
                Cursor::Pointer
            }
        })
        .w_full()
        .min_h(px(tokens::TOUCH_TARGET))
        .px(px(tokens::SPACE_3))
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(tokens::SPACE_2))
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .border_color(move || {
            if is_disabled() {
                t.border()
            } else if open.get() {
                t.accent()
            } else {
                t.control_border()
            }
        })
        .bg(move || if is_disabled() { t.inset() } else { t.background() })
        .on_press(move || {
            if !is_disabled() {
                set_open(!open.get_untracked());
            }
        })
        .child(
            text(move || {
                current_str
                    .get()
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| props.placeholder.get())
            })
            .tabular_nums()
            .flex_1()
            .min_w(px(0.0))
            .number_of_lines(1)
            .font_family(tokens::font_body())
            .text_size(px(tokens::TYPE_BODY))
            .text_color(move || {
                if is_disabled() {
                    t.disabled()
                } else if current_str.with(|v| v.as_ref().is_some_and(|s| !s.is_empty())) {
                    t.foreground()
                } else {
                    t.subtle()
                }
            }),
        )
        .child(
            icon(IconName::Calendar)
                .size(px(18.0))
                .text_color(move || {
                    if is_disabled() {
                        t.disabled()
                    } else if open.get() {
                        t.accent()
                    } else {
                        t.foreground()
                    }
                }),
        );

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_1))
        .child(dynamic(move || {
            props
                .label
                .get()
                .filter(|s| !s.is_empty())
                .map(|lbl| {
                    body(text(lbl))
                        .text_color(move || if is_disabled() { t.disabled() } else { t.subtle() })
                        .into_element()
                })
        }))
        .child(
            base_popover()
                .open(move || Some(open.get()))
                .placement(Placement::Bottom)
                .align(Align::Start)
                .offset(px(tokens::SPACE_1))
                .popup_style(|s| s.p(px(0.0)).bg(AdaptiveColor::TRANSPARENT))
                .on_open_change(move |ev: &PopoverEvent| {
                    if let PopoverEvent::OpenChange(next, _) = ev {
                        set_open(*next);
                    }
                })
                .trigger(trigger)
                .child(
                    calendar()
                        .value(move || CalendarValue::Controlled(current_date.get()))
                        .on_change(move |picked: &Date| {
                            if let Some(d) = picked.start() {
                                let iso = format_iso_date(d);
                                if props.value.get_untracked().is_none() {
                                    own_val.set(Some(iso.clone()));
                                }
                                cx.emit(CalendarDatePickerEvent::Change(iso));
                                set_open(false);
                            }
                        }),
                ),
        )
}

// ===========================================================================
// 8. PipsPager (Metro / WP Pagination Indicator Pips)
// ===========================================================================

/// Layout axis for [`PipsPager`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum PipsPagerOrientation {
    /// Horizontal strip of page pips with left/right arrows (default).
    #[default]
    Horizontal,
    /// Vertical column of page pips with up/down arrows.
    Vertical,
}

/// Props for [`PipsPager`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PipsPagerProps {
    /// Total number of pages (default `5`).
    #[prop(default = 5)]
    pub number_of_pages: Prop<u32>,
    /// Controlled 0-based selected page index.
    pub selected_page_index: Prop<Option<u32>>,
    /// Initial 0-based selected page index when uncontrolled (default `0`).
    #[prop(default)]
    pub default_selected_page_index: Prop<u32>,
    /// Maximum number of pips displayed simultaneously in the sliding window (default `7`).
    #[prop(default = 7)]
    pub max_visible_pips: Prop<u32>,
    /// Layout orientation (`horizontal` or `vertical`, default `horizontal`).
    #[prop(default)]
    pub orientation: Prop<PipsPagerOrientation>,
    /// Shows previous/next navigation arrow buttons when `true` (default `true`).
    #[prop(default = true)]
    pub show_buttons: Prop<bool>,
}

/// Events emitted by [`PipsPager`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PipsPagerEvent {
    /// Emitted when the active page index changes (0-based).
    #[args(index)]
    SelectedIndexChanged(u32),
}

/// Metro / Windows Phone `PipsPager`: minimal sharp square indicator pips with
/// `accent` active pip, `dim` inactive pips, sliding window when
/// `number_of_pages > max_visible_pips`, direct pip tap, and previous/next buttons.
#[component]
pub fn PipsPager(props: PipsPagerProps, cx: Scope<PipsPagerEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_index = signal(props.default_selected_page_index.get_untracked());

    let total_pages = computed(move || props.number_of_pages.get().max(1));
    let selected_index = computed(move || {
        let max_idx = total_pages.get().saturating_sub(1);
        props
            .selected_page_index
            .get()
            .unwrap_or_else(|| own_index.get())
            .min(max_idx)
    });

    let select_page = move |idx: u32| {
        let max_idx = total_pages.get_untracked().saturating_sub(1);
        let clamped = idx.min(max_idx);
        if clamped == selected_index.get_untracked() {
            return;
        }
        if props.selected_page_index.get_untracked().is_none() {
            own_index.set(clamped);
        }
        trigger_haptic(WpHaptic::Selection);
        cx.emit(PipsPagerEvent::SelectedIndexChanged(clamped));
    };

    let is_vertical = move || props.orientation.get() == PipsPagerOrientation::Vertical;

    let nav_button = move |is_next: bool| {
        let can_step = move || {
            if is_next {
                selected_index.get() + 1 < total_pages.get()
            } else {
                selected_index.get() > 0
            }
        };
        transition_colors(view())
            .role(AccessibilityRole::Button)
            .label(if is_next { "Next page" } else { "Previous page" })
            .focusable(can_step)
            .disabled(move || !can_step())
            .cursor(move || {
                if can_step() {
                    Cursor::Pointer
                } else {
                    Cursor::Default
                }
            })
            .w(px(28.0))
            .h(px(28.0))
            .hit_slop(touch_hit_slop(28.0, 28.0))
            .rounded(px(tokens::RADIUS))
            .items_center()
            .justify_center()
            .text_color(move || if can_step() { t.foreground() } else { t.disabled() })
            .hover(move |s| {
                s.bg(move || {
                    if can_step() {
                        t.foreground().opacity(0.08)
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                })
            })
            .active(move |s| {
                s.bg(move || t.accent())
                    .text_color(move || t.on_accent())
            })
            .on_press(move || {
                let cur = selected_index.get_untracked();
                if is_next {
                    select_page(cur.saturating_add(1));
                } else if cur > 0 {
                    select_page(cur - 1);
                }
            })
            .child(dynamic(move || {
                let ic = match (is_vertical(), is_next) {
                    (false, false) => IconName::ChevronLeft,
                    (false, true) => IconName::ChevronRight,
                    (true, false) => IconName::ChevronUp,
                    (true, true) => IconName::ChevronDown,
                };
                icon(ic).size(px(14.0)).into_element()
            }))
    };

    view()
        .role(AccessibilityRole::Group)
        .label("Page indicator")
        .focusable(true)
        .items_center()
        .justify_center()
        .gap(px(tokens::SPACE_1))
        .style_with(move |s| {
            if is_vertical() {
                s.flex_col()
            } else {
                s.flex_row()
            }
        })
        .on_key_down(move |ev: &KeyEvent| {
            let cur = selected_index.get_untracked();
            match (is_vertical(), ev.key.as_str()) {
                (false, "ArrowLeft") | (true, "ArrowUp") => {
                    if cur > 0 {
                        select_page(cur - 1);
                    }
                }
                (false, "ArrowRight") | (true, "ArrowDown") => {
                    select_page(cur.saturating_add(1));
                }
                (_, "Home") => select_page(0),
                (_, "End") => select_page(total_pages.get_untracked().saturating_sub(1)),
                _ => {}
            }
        })
        .child(when(props.show_buttons, move || nav_button(false)))
        .child(dynamic(move || {
            let total = total_pages.get();
            let sel = selected_index.get();
            let max_vis = props.max_visible_pips.get().max(1).min(total);
            let half = max_vis / 2;
            let start = sel.saturating_sub(half).min(total.saturating_sub(max_vis));
            let end = (start + max_vis).min(total);

            view()
                .items_center()
                .justify_center()
                .gap(px(tokens::SPACE_1))
                .style_with(move |s| {
                    if is_vertical() {
                        s.flex_col()
                    } else {
                        s.flex_row()
                    }
                })
                .children((start..end).map(move |idx| {
                    let is_sel = idx == sel;
                    let is_edge = (idx == start && start > 0) || (idx + 1 == end && end < total);
                    let pip_side = if is_sel {
                        10.0
                    } else if is_edge {
                        4.0
                    } else {
                        6.0
                    };
                    view()
                        .role(AccessibilityRole::Button)
                        .label(format!("Page {}", idx + 1))
                        .focusable(true)
                        .cursor_pointer()
                        .accessibility_state(move || AccessibilityState {
                            selected: is_sel,
                            ..AccessibilityState::default()
                        })
                        .w(px(20.0))
                        .h(px(20.0))
                        .hit_slop(touch_hit_slop(20.0, 20.0))
                        .items_center()
                        .justify_center()
                        .on_press(move || select_page(idx))
                        .child(
                            transition_colors(view())
                                .w(px(pip_side))
                                .h(px(pip_side))
                                .rounded(px(tokens::RADIUS))
                                .bg(move || if is_sel { t.accent() } else { t.dim() }),
                        )
                }))
                .into_element()
        }))
        .child(when(props.show_buttons, move || nav_button(true)))
}

// ===========================================================================
// 9. VariableSizedWrapGrid & VariableSizedWrapGridItem (Win8 Start Screen Grid)
// ===========================================================================

#[derive(Clone, Copy)]
struct VariableSizedWrapGridContext {
    item_width: Prop<f32>,
    item_height: Prop<f32>,
    gap: Prop<f32>,
    columns: Prop<u32>,
}

/// Props for [`VariableSizedWrapGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VariableSizedWrapGridProps {
    /// Base cell width in points for a `1x1` unit (default `84.0`).
    #[prop(default = 84.0)]
    pub item_width: Prop<f32>,
    /// Base cell height in points for a `1x1` unit (default `84.0`).
    #[prop(default = 84.0)]
    pub item_height: Prop<f32>,
    /// Uniform horizontal and vertical gap between tiles in points (default `8.0`).
    #[prop(default = 8.0)]
    pub gap: Prop<f32>,
    /// Maximum number of base columns per row (default `4`).
    #[prop(default = 4)]
    pub columns: Prop<u32>,
    /// [`VariableSizedWrapGridItem`] children forming mixed `1x1` / `2x2` / `4x2` / `4x4` grids.
    pub children: Prop<Children>,
}

/// Windows 8 Start Screen `VariableSizedWrapGrid`: passes base cell geometry
/// (`item_width`, `item_height`, `gap`, `columns`) through context so each
/// [`VariableSizedWrapGridItem`] computes exact multi-span pixel dimensions.
#[component]
pub fn VariableSizedWrapGrid(
    props: VariableSizedWrapGridProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    provide_context(Some(VariableSizedWrapGridContext {
        item_width: props.item_width,
        item_height: props.item_height,
        gap: props.gap,
        columns: props.columns,
    }));

    view()
        .flex_row()
        .flex_wrap()
        .items_start()
        .content_start()
        .gap(move || px(props.gap.get().max(0.0)))
        .w(move || {
            let cols = props.columns.get().max(1) as f32;
            let iw = props.item_width.get().max(1.0);
            let g = props.gap.get().max(0.0);
            px(cols * iw + (cols - 1.0) * g)
        })
        .child(props.children)
}

/// Props for [`VariableSizedWrapGridItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VariableSizedWrapGridItemProps {
    /// Number of base columns spanned (clamped to `1..=columns`, default `1`).
    #[prop(default = 1)]
    pub col_span: Prop<u32>,
    /// Number of base rows spanned (minimum `1`, default `1`).
    #[prop(default = 1)]
    pub row_span: Prop<u32>,
    /// Tile or card content inside the sized cell.
    pub children: Prop<Children>,
}

/// One multi-span cell inside a [`VariableSizedWrapGrid`], computing exact
/// width `col_span * item_width + (col_span - 1) * gap` and height
/// `row_span * item_height + (row_span - 1) * gap`.
#[component]
pub fn VariableSizedWrapGridItem(
    props: VariableSizedWrapGridItemProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let grid = use_context::<Option<VariableSizedWrapGridContext>>().flatten();
    let calc_width = move || {
        let (iw, g, cols) = match grid {
            Some(ctx) => (
                ctx.item_width.get().max(1.0),
                ctx.gap.get().max(0.0),
                ctx.columns.get().max(1),
            ),
            None => (84.0, 8.0, 4),
        };
        let cs = props.col_span.get().clamp(1, cols) as f32;
        cs * iw + (cs - 1.0) * g
    };
    let calc_height = move || {
        let (ih, g) = match grid {
            Some(ctx) => (ctx.item_height.get().max(1.0), ctx.gap.get().max(0.0)),
            None => (84.0, 8.0),
        };
        let rs = props.row_span.get().max(1) as f32;
        rs * ih + (rs - 1.0) * g
    };

    view()
        .w(move || px(calc_width()))
        .h(move || px(calc_height()))
        .flex_shrink_0()
        .overflow_hidden()
        .child(props.children)
}

// ===========================================================================
// 10. ParallaxView (Metro Parallax Scrolling Backdrop Container)
// ===========================================================================

/// Props for [`ParallaxView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ParallaxViewProps {
    /// Parallax translation multiplier in `0.0..=1.0` (default `0.25`).
    #[prop(default = 0.25)]
    pub ratio: Prop<f32>,
    /// Current horizontal scroll offset in points (default `0.0`).
    #[prop(default)]
    pub scroll_x: Prop<f32>,
    /// Current vertical scroll offset in points (default `0.0`).
    #[prop(default)]
    pub scroll_y: Prop<f32>,
    /// Maximum backdrop shift in points along either axis (default `120.0`).
    #[prop(default = 120.0)]
    pub max_shift: Prop<f32>,
    /// Optional background slot translated at `-scroll * ratio` behind foreground content.
    pub backdrop: Prop<Option<Slot>>,
    /// Foreground content rendered over the parallax backdrop.
    pub children: Prop<Children>,
}

/// Metro parallax container: renders `backdrop` behind foreground `children`
/// with automatic edge bleed and `-scroll * ratio` translation clamped to
/// `[-max_shift, max_shift]` (respecting `reduce_motion()`).
#[component]
pub fn ParallaxView(props: ParallaxViewProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let shift_x = move || {
        if reduce_motion() {
            return 0.0;
        }
        let r = props.ratio.get().clamp(0.0, 1.0);
        let lim = props.max_shift.get().max(0.0);
        (-props.scroll_x.get() * r).clamp(-lim, lim)
    };
    let shift_y = move || {
        if reduce_motion() {
            return 0.0;
        }
        let r = props.ratio.get().clamp(0.0, 1.0);
        let lim = props.max_shift.get().max(0.0);
        (-props.scroll_y.get() * r).clamp(-lim, lim)
    };

    view()
        .relative()
        .w_full()
        .overflow_hidden()
        .child(dynamic(move || {
            props.backdrop.get().map(|slot| {
                view()
                    .absolute()
                    .top(move || px(-props.max_shift.get().max(0.0)))
                    .bottom(move || px(-props.max_shift.get().max(0.0)))
                    .left(move || px(-props.max_shift.get().max(0.0)))
                    .right(move || px(-props.max_shift.get().max(0.0)))
                    .pointer_events(PointerEvents::None)
                    .translate_x(move || px(shift_x()))
                    .translate_y(move || px(shift_y()))
                    .slot(Some(slot), |s| s)
                    .into_element()
            })
        }))
        .child(view().relative().w_full().child(props.children))
}

// ===========================================================================
// 11a. SuperImage (Coding4Fun / WP Placeholder Fade-In Image Frame)
// ===========================================================================

/// Props for [`SuperImage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SuperImageProps {
    /// Optional image source URI or asset path.
    pub src: Prop<Option<SharedString>>,
    /// Accessible description of the image.
    pub alt: Prop<Option<SharedString>>,
    /// Placeholder Metro icon shown while empty or loading (default `Some(IconName::Image)`).
    #[prop(default = Some(IconName::Image))]
    pub placeholder_icon: Prop<Option<IconName>>,
    /// Optional caption displayed beneath the placeholder icon.
    pub placeholder_label: Prop<Option<SharedString>>,
    /// Box width in points (default `176.0`).
    #[prop(default = 176.0)]
    pub width: Prop<f32>,
    /// Box height in points (default `176.0`).
    #[prop(default = 176.0)]
    pub height: Prop<f32>,
    /// Displays the placeholder surface when `src` is `None` or empty (default `true`).
    #[prop(default = true)]
    pub show_placeholder_on_empty: Prop<bool>,
}

/// Windows Phone / Coding4Fun `SuperImage`: sharp `0px`-corner image container
/// showing a `surface` placeholder with centered Metro icon and optional label
/// when empty or failed, and crisp cover-fit image rendering when `src` is set.
#[component]
pub fn SuperImage(props: SuperImageProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let failed = signal(false);

    effect(move || {
        let _ = props.src.get();
        failed.set(false);
    });

    let has_src = computed(move || {
        !failed.get() && props.src.with(|s| s.as_ref().is_some_and(|v| !v.is_empty()))
    });

    let show_placeholder = move || !has_src.get() && props.show_placeholder_on_empty.get();

    view()
        .relative()
        .role(AccessibilityRole::Image)
        .optional_label(move || props.alt.get().or_else(|| props.placeholder_label.get()))
        .w(move || px(props.width.get().max(1.0)))
        .h(move || px(props.height.get().max(1.0)))
        .flex_shrink_0()
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::HAIRLINE))
        .border_color(move || t.border())
        .bg(move || t.surface())
        .overflow_hidden()
        .child(when(show_placeholder, move || {
            view()
                .absolute()
                .inset_0()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(tokens::SPACE_2))
                .p(px(tokens::SPACE_3))
                .child(dynamic(move || {
                    props.placeholder_icon.get().map(|ic| {
                        icon(ic)
                            .size(px(32.0))
                            .text_color(move || t.subtle())
                            .into_element()
                    })
                }))
                .child(dynamic(move || {
                    props
                        .placeholder_label
                        .get()
                        .filter(|s| !s.is_empty())
                        .map(|lbl| {
                            caption(text(lbl))
                                .text_center()
                                .text_color(move || t.subtle())
                                .into_element()
                        })
                }))
        }))
        .child(dynamic(move || {
            if !has_src.get() {
                return None;
            }
            props.src.get().filter(|s| !s.is_empty()).map(|url| {
                image(url)
                    .size_full()
                    .object_fit(ResizeMode::Cover)
                    .on_error(move |_: &str| failed.set(true))
                    .into_element()
            })
        }))
}

// ===========================================================================
// 11b. ImageCropper (WP8 Avatar / Wallpaper Photo Cropper)
// ===========================================================================

/// Aspect ratio constraint for [`ImageCropper`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CropAspectRatio {
    /// Unconstrained free-form rectangle.
    Free,
    /// `1:1` square avatar crop (default).
    #[default]
    Square,
    /// `16:9` widescreen wallpaper / cover crop.
    Wide16x9,
    /// `4:5` portrait crop.
    Portrait4x5,
}

impl CropAspectRatio {
    fn ratio(self) -> Option<f32> {
        match self {
            Self::Free => None,
            Self::Square => Some(1.0),
            Self::Wide16x9 => Some(16.0 / 9.0),
            Self::Portrait4x5 => Some(4.0 / 5.0),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Free => "Free",
            Self::Square => "1:1",
            Self::Wide16x9 => "16:9",
            Self::Portrait4x5 => "4:5",
        }
    }
}

/// Normalized crop rectangle (`0.0..=1.0` coordinates relative to the image bounds).
#[derive(Debug, Clone, Copy, PartialEq, JsObject)]
pub struct CropRect {
    /// Normalized left coordinate (`0.0..=1.0`).
    pub x: f32,
    /// Normalized top coordinate (`0.0..=1.0`).
    pub y: f32,
    /// Normalized width (`0.0..=1.0`).
    pub width: f32,
    /// Normalized height (`0.0..=1.0`).
    pub height: f32,
}

impl Default for CropRect {
    fn default() -> Self {
        Self {
            x: 0.1,
            y: 0.1,
            width: 0.8,
            height: 0.8,
        }
    }
}

impl CropRect {
    /// Creates a new normalized [`CropRect`] clamped into valid `0.0..=1.0` bounds.
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
        .normalized()
    }

    /// Clamps coordinates and dimensions so `x, y >= 0`, `width, height >= 0.1`,
    /// and `x + width <= 1.0`, `y + height <= 1.0`.
    pub fn normalized(self) -> Self {
        let w = if self.width.is_finite() {
            self.width.clamp(0.1, 1.0)
        } else {
            0.8
        };
        let h = if self.height.is_finite() {
            self.height.clamp(0.1, 1.0)
        } else {
            0.8
        };
        let x = if self.x.is_finite() {
            self.x.clamp(0.0, (1.0 - w).max(0.0))
        } else {
            0.0
        };
        let y = if self.y.is_finite() {
            self.y.clamp(0.0, (1.0 - h).max(0.0))
        } else {
            0.0
        };
        Self {
            x,
            y,
            width: w,
            height: h,
        }
    }

    /// Computes a centered [`CropRect`] fitting `aspect` inside a stage of `stage_w x stage_h`.
    pub fn for_aspect(aspect: CropAspectRatio, stage_w: f32, stage_h: f32) -> Self {
        let sw = stage_w.max(1.0);
        let sh = stage_h.max(1.0);
        let Some(target) = aspect.ratio() else {
            return Self::new(0.1, 0.1, 0.8, 0.8);
        };
        let stage_aspect = sw / sh;
        let (w, h) = if target >= stage_aspect {
            let nw = 0.82_f32;
            let nh = (nw * stage_aspect / target).clamp(0.15, 0.82);
            (nw, nh)
        } else {
            let nh = 0.82_f32;
            let nw = (nh * target / stage_aspect).clamp(0.15, 0.82);
            (nw, nh)
        };
        Self::new((1.0 - w) * 0.5, (1.0 - h) * 0.5, w, h)
    }
}

/// Props for [`ImageCropper`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageCropperProps {
    /// Optional image source URI or asset path to crop.
    pub src: Prop<Option<SharedString>>,
    /// Active aspect ratio constraint (default [`CropAspectRatio::Square`]).
    #[prop(default)]
    pub aspect_ratio: Prop<CropAspectRatio>,
    /// Controlled normalized [`CropRect`].
    pub crop: Prop<Option<CropRect>>,
    /// Stage width in points (default `320.0`).
    #[prop(default = 320.0)]
    pub width: Prop<f32>,
    /// Stage height in points (default `240.0`).
    #[prop(default = 240.0)]
    pub height: Prop<f32>,
    /// Displays rule-of-thirds grid lines inside the crop frame (default `true`).
    #[prop(default = true)]
    pub show_grid: Prop<bool>,
    /// Displays aspect-ratio switcher, zoom/reset nudges, and confirm/cancel buttons (default `true`).
    #[prop(default = true)]
    pub show_controls: Prop<bool>,
}

/// Events emitted by [`ImageCropper`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageCropperEvent {
    /// Emitted whenever the crop rectangle is moved, resized, or reset.
    #[args(crop)]
    Change(CropRect),
    /// Emitted when the user confirms the current normalized crop rectangle.
    #[args(crop)]
    Confirm(CropRect),
    /// Emitted when the user cancels cropping.
    Cancel,
}

/// Windows Phone 8 avatar & wallpaper [`ImageCropper`]: dimmed theme `scrim`
/// surrounding an `accent`-framed sharp `0px` crop box with four `contrast_bg`
/// corner handles, optional rule-of-thirds grid, drag-to-reposition, aspect
/// ratio switching (`Free`, `1:1`, `16:9`, `4:5`), zoom/reset controls, and
/// normalized [`CropRect`] callbacks.
#[component]
pub fn ImageCropper(props: ImageCropperProps, cx: Scope<ImageCropperEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_aspect = signal(props.aspect_ratio.get_untracked());
    let own_crop = signal(CropRect::for_aspect(
        props.aspect_ratio.get_untracked(),
        props.width.get_untracked(),
        props.height.get_untracked(),
    ));

    let last_prop_aspect = signal(props.aspect_ratio.get_untracked());
    effect(move || {
        let next = props.aspect_ratio.get();
        if next != last_prop_aspect.get_untracked() {
            last_prop_aspect.set(next);
            own_aspect.set(next);
            if props.crop.get_untracked().is_none() {
                own_crop.set(CropRect::for_aspect(
                    next,
                    props.width.get_untracked(),
                    props.height.get_untracked(),
                ));
            }
        }
    });

    let current_crop = computed(move || {
        props
            .crop
            .get()
            .unwrap_or_else(|| own_crop.get())
            .normalized()
    });

    let update_crop = move |next: CropRect| {
        let clamped = next.normalized();
        if props.crop.get_untracked().is_none() {
            own_crop.set(clamped);
        }
        cx.emit(ImageCropperEvent::Change(clamped));
    };

    let switch_aspect = move |aspect: CropAspectRatio| {
        own_aspect.set(aspect);
        let next = CropRect::for_aspect(
            aspect,
            props.width.get_untracked(),
            props.height.get_untracked(),
        );
        trigger_haptic(WpHaptic::Selection);
        update_crop(next);
    };

    let scale_crop = move |factor: f32| {
        let cur = current_crop.get_untracked();
        let cx_mid = cur.x + cur.width * 0.5;
        let cy_mid = cur.y + cur.height * 0.5;
        let mut nw = (cur.width * factor).clamp(0.15, 1.0);
        let mut nh = (cur.height * factor).clamp(0.15, 1.0);
        if let Some(target) = own_aspect.get_untracked().ratio() {
            let stage_aspect = props.width.get_untracked().max(1.0)
                / props.height.get_untracked().max(1.0);
            nh = (nw * stage_aspect / target).clamp(0.15, 1.0);
            nw = (nh * target / stage_aspect).clamp(0.15, 1.0);
        }
        update_crop(CropRect::new(cx_mid - nw * 0.5, cy_mid - nh * 0.5, nw, nh));
    };

    let mouse_drag_origin = stored(None::<(f32, f32, CropRect)>);
    let touch_drag_origin = stored(None::<(f32, f32, CropRect)>);

    let stage = view()
        .relative()
        .w(move || px(props.width.get().max(80.0)))
        .h(move || px(props.height.get().max(80.0)))
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .border_color(move || t.border())
        .bg(move || t.inset())
        .overflow_hidden()
        .child(dynamic(move || {
            if let Some(url) = props.src.get().filter(|s| !s.is_empty()) {
                image(url)
                    .size_full()
                    .object_fit(ResizeMode::Cover)
                    .into_element()
            } else {
                view()
                    .size_full()
                    .items_center()
                    .justify_center()
                    .child(
                        icon(IconName::Image)
                            .size(px(40.0))
                            .text_color(move || t.dim()),
                    )
                    .into_element()
            }
        }))
        // Top scrim mask
        .child(
            view()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(move || relative(current_crop.get().y))
                .bg(move || t.scrim())
                .pointer_events(PointerEvents::None),
        )
        // Bottom scrim mask
        .child(
            view()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(move || {
                    let c = current_crop.get();
                    relative((1.0 - c.y - c.height).max(0.0))
                })
                .bg(move || t.scrim())
                .pointer_events(PointerEvents::None),
        )
        // Left scrim mask
        .child(
            view()
                .absolute()
                .top(move || relative(current_crop.get().y))
                .h(move || relative(current_crop.get().height))
                .left_0()
                .w(move || relative(current_crop.get().x))
                .bg(move || t.scrim())
                .pointer_events(PointerEvents::None),
        )
        // Right scrim mask
        .child(
            view()
                .absolute()
                .top(move || relative(current_crop.get().y))
                .h(move || relative(current_crop.get().height))
                .right_0()
                .w(move || {
                    let c = current_crop.get();
                    relative((1.0 - c.x - c.width).max(0.0))
                })
                .bg(move || t.scrim())
                .pointer_events(PointerEvents::None),
        )
        // Active crop rectangle + rule-of-thirds + corner handles
        .child(
            view()
                .absolute()
                .label("Crop selection")
                .left(move || relative(current_crop.get().x))
                .top(move || relative(current_crop.get().y))
                .w(move || relative(current_crop.get().width))
                .h(move || relative(current_crop.get().height))
                .border(px(tokens::BORDER))
                .border_color(move || t.accent())
                .cursor_pointer()
                .on_press_down(move |ev: &PressEvent| {
                    mouse_drag_origin.replace(Some((
                        ev.page_position.x.0,
                        ev.page_position.y.0,
                        current_crop.get_untracked(),
                    )));
                })
                .on_mouse_move(move |ev: &MouseEvent| {
                    if let Some((sx, sy, base)) = mouse_drag_origin.get() {
                        let sw = props.width.get_untracked().max(1.0);
                        let sh = props.height.get_untracked().max(1.0);
                        let dx = (ev.page_position.x.0 - sx) / sw;
                        let dy = (ev.page_position.y.0 - sy) / sh;
                        update_crop(CropRect::new(base.x + dx, base.y + dy, base.width, base.height));
                    }
                })
                .on_mouse_up(move |_: &MouseEvent| {
                    mouse_drag_origin.replace(None);
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    mouse_drag_origin.replace(None);
                })
                .on_touch(move |ev: &TouchEvent| {
                    let Some(pt) = ev.points.first() else {
                        return;
                    };
                    match ev.phase {
                        TouchPhase::Start => {
                            claim_pointer(pt.id);
                            touch_drag_origin.replace(Some((
                                pt.page.x.0,
                                pt.page.y.0,
                                current_crop.get_untracked(),
                            )));
                        }
                        TouchPhase::Move => {
                            if let Some((sx, sy, base)) = touch_drag_origin.get() {
                                let sw = props.width.get_untracked().max(1.0);
                                let sh = props.height.get_untracked().max(1.0);
                                let dx = (pt.page.x.0 - sx) / sw;
                                let dy = (pt.page.y.0 - sy) / sh;
                                update_crop(CropRect::new(
                                    base.x + dx,
                                    base.y + dy,
                                    base.width,
                                    base.height,
                                ));
                            }
                        }
                        TouchPhase::End | TouchPhase::Cancel => {
                            touch_drag_origin.replace(None);
                            release_pointer(pt.id);
                        }
                    }
                })
                .child(when(props.show_grid, move || {
                    view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::None)
                        .child(
                            view()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left(relative(1.0 / 3.0))
                                .w(px(tokens::HAIRLINE))
                                .bg(move || t.contrast_bg().opacity(0.45)),
                        )
                        .child(
                            view()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left(relative(2.0 / 3.0))
                                .w(px(tokens::HAIRLINE))
                                .bg(move || t.contrast_bg().opacity(0.45)),
                        )
                        .child(
                            view()
                                .absolute()
                                .left_0()
                                .right_0()
                                .top(relative(1.0 / 3.0))
                                .h(px(tokens::HAIRLINE))
                                .bg(move || t.contrast_bg().opacity(0.45)),
                        )
                        .child(
                            view()
                                .absolute()
                                .left_0()
                                .right_0()
                                .top(relative(2.0 / 3.0))
                                .h(px(tokens::HAIRLINE))
                                .bg(move || t.contrast_bg().opacity(0.45)),
                        )
                }))
                // Four Metro corner handles
                .child(
                    view()
                        .absolute()
                        .top(px(-4.0))
                        .left(px(-4.0))
                        .size(px(10.0))
                        .bg(move || t.contrast_bg())
                        .border(px(tokens::HAIRLINE))
                        .border_color(move || t.accent())
                        .pointer_events(PointerEvents::None),
                )
                .child(
                    view()
                        .absolute()
                        .top(px(-4.0))
                        .right(px(-4.0))
                        .size(px(10.0))
                        .bg(move || t.contrast_bg())
                        .border(px(tokens::HAIRLINE))
                        .border_color(move || t.accent())
                        .pointer_events(PointerEvents::None),
                )
                .child(
                    view()
                        .absolute()
                        .bottom(px(-4.0))
                        .left(px(-4.0))
                        .size(px(10.0))
                        .bg(move || t.contrast_bg())
                        .border(px(tokens::HAIRLINE))
                        .border_color(move || t.accent())
                        .pointer_events(PointerEvents::None),
                )
                .child(
                    view()
                        .absolute()
                        .bottom(px(-4.0))
                        .right(px(-4.0))
                        .size(px(10.0))
                        .bg(move || t.contrast_bg())
                        .border(px(tokens::HAIRLINE))
                        .border_color(move || t.accent())
                        .pointer_events(PointerEvents::None),
                ),
        );

    let cropper_btn = move |lbl: &'static str, primary: bool, on_click: Rc<dyn Fn()>| {
        transition_colors(view())
            .role(AccessibilityRole::Button)
            .label(lbl)
            .focusable(true)
            .cursor_pointer()
            .min_h(px(36.0))
            .px(px(tokens::SPACE_3))
            .rounded(px(tokens::RADIUS))
            .border(px(tokens::BORDER))
            .border_color(move || if primary { t.accent() } else { t.control_border() })
            .bg(move || {
                if primary {
                    t.accent()
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .text_color(move || if primary { t.on_accent() } else { t.foreground() })
            .items_center()
            .justify_center()
            .hover(move |s| {
                s.bg(move || {
                    if primary {
                        t.accent_dark()
                    } else {
                        t.foreground().opacity(0.08)
                    }
                })
            })
            .active(move |s| {
                s.bg(move || t.contrast_bg())
                    .border_color(move || t.contrast_bg())
                    .text_color(move || t.contrast_fg())
            })
            .on_press(move || on_click())
            .child(caption(text(lbl)).font_weight(FontWeight::SEMIBOLD))
    };

    view()
        .w(move || px(props.width.get().max(80.0)))
        .flex_col()
        .gap(px(tokens::SPACE_3))
        .child(stage)
        .child(when(props.show_controls, move || {
            let ratios = [
                CropAspectRatio::Free,
                CropAspectRatio::Square,
                CropAspectRatio::Wide16x9,
                CropAspectRatio::Portrait4x5,
            ];
            view()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_2))
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(tokens::SPACE_1))
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_1))
                                .children(ratios.into_iter().map(move |aspect| {
                                    let is_active = move || own_aspect.get() == aspect;
                                    transition_colors(view())
                                        .role(AccessibilityRole::Button)
                                        .label(aspect.label())
                                        .focusable(true)
                                        .cursor_pointer()
                                        .min_h(px(32.0))
                                        .px(px(tokens::SPACE_2))
                                        .rounded(px(tokens::RADIUS))
                                        .border(px(tokens::BORDER))
                                        .border_color(move || {
                                            if is_active() {
                                                t.accent()
                                            } else {
                                                t.border()
                                            }
                                        })
                                        .bg(move || {
                                            if is_active() {
                                                t.accent()
                                            } else {
                                                AdaptiveColor::TRANSPARENT
                                            }
                                        })
                                        .text_color(move || {
                                            if is_active() {
                                                t.on_accent()
                                            } else {
                                                t.foreground()
                                            }
                                        })
                                        .items_center()
                                        .justify_center()
                                        .on_press(move || switch_aspect(aspect))
                                        .child(
                                            caption(text(aspect.label()))
                                                .font_weight(FontWeight::SEMIBOLD),
                                        )
                                })),
                        )
                        .child(
                            caption(text(move || {
                                let c = current_crop.get();
                                format!(
                                    "{}% \u{00d7} {}%",
                                    (c.width * 100.0).round() as i32,
                                    (c.height * 100.0).round() as i32
                                )
                            }))
                            .tabular_nums()
                            .text_color(move || t.subtle()),
                        ),
                )
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_1))
                                .child(cropper_btn(
                                    "Zoom In",
                                    false,
                                    Rc::new(move || scale_crop(0.85)),
                                ))
                                .child(cropper_btn(
                                    "Zoom Out",
                                    false,
                                    Rc::new(move || scale_crop(1.15)),
                                ))
                                .child(cropper_btn(
                                    "Reset",
                                    false,
                                    Rc::new(move || {
                                        let next = CropRect::for_aspect(
                                            own_aspect.get_untracked(),
                                            props.width.get_untracked(),
                                            props.height.get_untracked(),
                                        );
                                        update_crop(next);
                                    }),
                                )),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_1))
                                .child(cropper_btn(
                                    "Cancel",
                                    false,
                                    Rc::new(move || {
                                        cx.emit(ImageCropperEvent::Cancel);
                                    }),
                                ))
                                .child(cropper_btn(
                                    "Crop",
                                    true,
                                    Rc::new(move || {
                                        trigger_haptic(WpHaptic::Selection);
                                        cx.emit(ImageCropperEvent::Confirm(
                                            current_crop.get_untracked(),
                                        ));
                                    }),
                                )),
                        ),
                )
        }))
}

// ===========================================================================
// TSX Registration
// ===========================================================================

/// Registers all Metro / WP7–8 core interactive, layout, and media controls for TSX.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<RepeatButton>()
        .register::<SplitButton>()
        .register::<DropDownButton>()
        .register::<RangeSlider>()
        .register::<SearchBox>()
        .register::<TimeZonePicker>()
        .register::<CalendarDatePicker>()
        .register::<PipsPager>()
        .register::<VariableSizedWrapGrid>()
        .register::<VariableSizedWrapGridItem>()
        .register::<ParallaxView>()
        .register::<SuperImage>()
        .register::<ImageCropper>();
}

// ===========================================================================
// Headless Unit Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use nsh_core::{Size as Viewport, geometry::point};
    use nsh_engine::EngineConfig;
    use nsh_testing::{DragOptions, Headless};

    fn start_harness<C: Component<Props = (), Event = NoEvent>>() -> Headless {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(440.0), px(820.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<C>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();
        app
    }

    // -----------------------------------------------------------------------
    // 1. RepeatButton tests
    // -----------------------------------------------------------------------

    #[component]
    fn RepeatButtonHarness() -> impl IntoElement {
        crate::init();
        let count = signal(0_u32);
        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || format!("repeat_count={}", count.get())))
            .child(
                repeat_button()
                    .label(Some("Hold Increment".into()))
                    .delay_ms(200)
                    .interval_ms(80)
                    .on_click(move || count.update(|n| *n += 1)),
            )
    }

    #[test]
    fn repeat_button_fires_immediately_repeats_while_held_and_stops_on_release() {
        let mut app = start_harness::<RepeatButtonHarness>();
        app.wait_for("text:repeat_count=0").unwrap();

        // Press and hold: fires immediately once
        app.drag_and_hold(
            "role:button[Hold Increment]",
            point(px(0.0), px(0.0)),
            DragOptions::default(),
        )
        .unwrap();
        app.wait_for("text:repeat_count=1").unwrap();

        // Advance past delay_ms (200) + 2 * interval_ms (160) -> should fire multiple times (>= 3)
        app.run_for(Duration::from_millis(420)).unwrap();
        let held_count: u32 = app
            .screen()
            .texts()
            .into_iter()
            .find_map(|s| s.strip_prefix("repeat_count=")?.parse().ok())
            .expect("repeat_count text not found");
        assert!(
            held_count >= 3,
            "expected >= 3 clicks while held, got {held_count}"
        );

        // Release -> must stop repeating immediately
        app.drop_held().unwrap();
        let after_release: u32 = app
            .screen()
            .texts()
            .into_iter()
            .find_map(|s| s.strip_prefix("repeat_count=")?.parse().ok())
            .unwrap();
        app.run_for(Duration::from_millis(500)).unwrap();
        let later_count: u32 = app
            .screen()
            .texts()
            .into_iter()
            .find_map(|s| s.strip_prefix("repeat_count=")?.parse().ok())
            .unwrap();
        assert_eq!(
            after_release, later_count,
            "RepeatButton kept firing after release"
        );
    }

    // -----------------------------------------------------------------------
    // 2. SplitButton & DropDownButton tests
    // -----------------------------------------------------------------------

    #[component]
    fn SplitAndDropDownHarness() -> impl IntoElement {
        crate::init();
        let primary_clicks = signal(0_u32);
        let split_selected = signal(SharedString::from("none"));
        let drop_selected = signal(SharedString::from("none"));
        let bg_clicks = signal(0_u32);

        let items = vec![
            SplitButtonItem::new("draft", "Save draft").icon(IconName::Save),
            SplitButtonItem::new("pdf", "Export PDF"),
        ];
        let drop_items = vec![
            SplitButtonItem::new("sort-name", "Sort by name"),
            SplitButtonItem::new("sort-date", "Sort by date"),
        ];

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || {
                format!(
                    "p={} split={} drop={} bg={}",
                    primary_clicks.get(),
                    split_selected.get(),
                    drop_selected.get(),
                    bg_clicks.get()
                )
            }))
            .child(
                split_button()
                    .label("Save")
                    .items(items)
                    .on_click(move || primary_clicks.update(|n| *n += 1))
                    .on_select(move |id: &SharedString| split_selected.set(id.clone())),
            )
            .child(
                drop_down_button()
                    .label("Sort")
                    .items(drop_items)
                    .on_select(move |id: &SharedString| drop_selected.set(id.clone())),
            )
            .child(
                crate::button("BackgroundBtn")
                    .on_press(move || bg_clicks.update(|n| *n += 1)),
            )
    }

    #[test]
    fn split_button_and_dropdown_button_actions_and_menu_selection() {
        let mut app = start_harness::<SplitAndDropDownHarness>();

        // Click SplitButton primary segment
        app.press("role:button[Save]").unwrap();
        app.wait_for("text:p=1 split=none drop=none bg=0").unwrap();

        // Open SplitButton dropdown and select item
        app.press("role:button[Save menu]").unwrap();
        app.wait_for("text:Export PDF").unwrap();
        app.press("label:Export PDF").unwrap();
        app.wait_for("text:p=1 split=pdf drop=none bg=0").unwrap();
        app.wait_for_gone("text:Export PDF", Duration::from_millis(300))
            .unwrap();

        // Open DropDownButton and select item
        app.press("role:button[Sort]").unwrap();
        app.wait_for("text:Sort by date").unwrap();
        app.press("label:Sort by date").unwrap();
        app.wait_for("text:p=1 split=pdf drop=sort-date bg=0")
            .unwrap();
        app.wait_for_gone("text:Sort by date", Duration::from_millis(300))
            .unwrap();

        // Underlying button clickable after menus close
        app.press("role:button[BackgroundBtn]").unwrap();
        app.wait_for("text:p=1 split=pdf drop=sort-date bg=1")
            .unwrap();
    }

    // -----------------------------------------------------------------------
    // 3. RangeSlider tests
    // -----------------------------------------------------------------------

    #[component]
    fn RangeSliderHarness() -> impl IntoElement {
        crate::init();
        let last = signal(SharedString::from("20..80"));
        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || format!("range={}", last.get())))
            .child(
                range_slider()
                    .label(Some("Price".into()))
                    .min(0.0)
                    .max(100.0)
                    .step(10.0)
                    .default_start(20.0)
                    .default_end(30.0)
                    .on_change(move |ev: &RangeSliderEvent| {
                        let RangeSliderEvent::Change { start, end } = ev;
                        last.set(format!("{}..{}", *start as i64, *end as i64).into());
                    }),
            )
    }

    #[test]
    fn range_slider_steps_and_enforces_start_le_end() {
        let mut app = start_harness::<RangeSliderHarness>();
        app.wait_for("text:20 \u{2013} 30").unwrap();

        // Increase start by +10 -> 30..30
        app.press("role:button[Increase start]").unwrap();
        app.wait_for("text:range=30..30").unwrap();
        app.wait_for("text:30 \u{2013} 30").unwrap();

        // Increasing start again must stay clamped to start <= end (30..30)
        app.press("role:button[Increase start]").unwrap();
        app.run_for(Duration::from_millis(50)).unwrap();
        assert!(app.shows("range=30..30"));

        // Increase end by +10 -> 30..40
        app.press("role:button[Increase end]").unwrap();
        app.wait_for("text:range=30..40").unwrap();
        app.wait_for("text:30 \u{2013} 40").unwrap();
    }

    // -----------------------------------------------------------------------
    // 4. SearchBox tests
    // -----------------------------------------------------------------------

    #[component]
    fn SearchBoxHarness() -> impl IntoElement {
        crate::init();
        let val = signal(SharedString::default());
        let submitted = signal(SharedString::from("none"));
        let chosen = signal(SharedString::from("none"));
        let clears = signal(0_u32);

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || {
                format!(
                    "val={} sub={} chosen={} clr={}",
                    val.get(),
                    submitted.get(),
                    chosen.get(),
                    clears.get()
                )
            }))
            .child(
                search_box()
                    .placeholder("Find settings")
                    .suggestions(vec![
                        "Wi-Fi networks".into(),
                        "Wi-Fi Sense".into(),
                        "Bluetooth".into(),
                    ])
                    .history(vec!["Battery Saver".into()])
                    .on_change(move |v: &SharedString| val.set(v.clone()))
                    .on_query_submitted(move |q: &SharedString| submitted.set(q.clone()))
                    .on_suggestion_chosen(move |s: &SharedString| chosen.set(s.clone()))
                    .on_clear(move || clears.update(|n| *n += 1)),
            )
    }

    #[test]
    fn search_box_filters_suggestions_chooses_submits_and_clears() {
        let mut app = start_harness::<SearchBoxHarness>();

        // Type "wi-fi" -> shows filtered suggestions and hides Bluetooth
        app.type_text("text:Find settings", "wi-fi").unwrap();
        app.wait_for("text:Wi-Fi networks").unwrap();
        assert!(!app.shows("Bluetooth"));

        // Click suggestion -> triggers SuggestionChosen and updates query
        app.press("label:Wi-Fi Sense").unwrap();
        app.wait_for("text:val=Wi-Fi Sense sub=none chosen=Wi-Fi Sense clr=0")
            .unwrap();

        // Click submit magnifying glass -> triggers QuerySubmitted
        app.press("role:button[Submit search]").unwrap();
        app.wait_for("text:val=Wi-Fi Sense sub=Wi-Fi Sense chosen=Wi-Fi Sense clr=0")
            .unwrap();

        // Click clear button -> empties query and triggers Clear
        app.press("role:button[Clear search]").unwrap();
        app.wait_for("text:val= sub=Wi-Fi Sense chosen=Wi-Fi Sense clr=1")
            .unwrap();
    }

    // -----------------------------------------------------------------------
    // 5. TimeZonePicker & CalendarDatePicker tests
    // -----------------------------------------------------------------------

    #[component]
    fn TimeZoneAndCalendarDateHarness() -> impl IntoElement {
        crate::init();
        let tz = signal(SharedString::from("Asia/Shanghai"));
        let date = signal(SharedString::from("2025-05-10"));

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || format!("tz={} date={}", tz.get(), date.get())))
            .child(
                time_zone_picker()
                    .label(Some("Time zone".into()))
                    .default_value("Asia/Shanghai")
                    .on_change(move |id: &SharedString| tz.set(id.clone())),
            )
            .child(
                calendar_date_picker()
                    .label(Some("Reminder date".into()))
                    .default_value(Some("2025-05-10".into()))
                    .on_change(move |d: &SharedString| date.set(d.clone())),
            )
    }

    #[test]
    fn time_zone_picker_and_calendar_date_picker_select_and_close() {
        let mut app = start_harness::<TimeZoneAndCalendarDateHarness>();
        app.wait_for("text:tz=Asia/Shanghai date=2025-05-10")
            .unwrap();

        // Open TimeZonePicker, filter for Tokyo, select it
        app.press("role:combobox[Time zone]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:CHOOSE TIME ZONE").unwrap();
        app.type_text("text:Filter time zones...", "Tokyo").unwrap();
        app.wait_for("text:Osaka, Sapporo, Seoul, Tokyo").unwrap();
        app.press("text:Osaka, Sapporo, Seoul, Tokyo").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:tz=Asia/Tokyo date=2025-05-10").unwrap();
        app.wait_for_gone("text:CHOOSE TIME ZONE", Duration::from_millis(300))
            .unwrap();

        // Open CalendarDatePicker, pick day 15 in May 2025 -> 2025-05-15 & closes
        app.press("role:combobox[Reminder date]").unwrap();
        app.wait_for("text:15").unwrap();
        app.press("text:15").unwrap();
        app.wait_for("text:tz=Asia/Tokyo date=2025-05-15").unwrap();
    }

    // -----------------------------------------------------------------------
    // 6. PipsPager tests
    // -----------------------------------------------------------------------

    #[component]
    fn PipsPagerHarness() -> impl IntoElement {
        crate::init();
        let page = signal(0_u32);
        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || format!("page={}", page.get())))
            .child(
                pips_pager()
                    .number_of_pages(5)
                    .default_selected_page_index(0)
                    .on_selected_index_changed(move |idx: &u32| page.set(*idx)),
            )
    }

    #[test]
    fn pips_pager_dot_click_and_nav_buttons() {
        let mut app = start_harness::<PipsPagerHarness>();
        app.wait_for("text:page=0").unwrap();

        app.press("role:button[Next page]").unwrap();
        app.wait_for("text:page=1").unwrap();

        app.press("role:button[Page 4]").unwrap();
        app.wait_for("text:page=3").unwrap();

        app.press("role:button[Previous page]").unwrap();
        app.wait_for("text:page=2").unwrap();
    }

    // -----------------------------------------------------------------------
    // 7. VariableSizedWrapGrid & ParallaxView tests
    // -----------------------------------------------------------------------

    #[component]
    fn GridAndParallaxHarness() -> impl IntoElement {
        crate::init();
        let sizes = signal(SharedString::from("pending"));
        let wide_size = signal((0.0_f32, 0.0_f32));
        let unit_size = signal((0.0_f32, 0.0_f32));
        effect(move || {
            let (ww, wh) = wide_size.get();
            let (uw, uh) = unit_size.get();
            if ww > 0.0 && uw > 0.0 {
                sizes.set(format!("wide={}x{} unit={}x{}", ww as i32, wh as i32, uw as i32, uh as i32).into());
            }
        });

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_4))
            .child(text(move || format!("grid={}", sizes.get())))
            .child(
                variable_sized_wrap_grid()
                    .item_width(80.0)
                    .item_height(80.0)
                    .gap(8.0)
                    .columns(4)
                    .child(
                        variable_sized_wrap_grid_item()
                            .col_span(2)
                            .row_span(2)
                            .child(
                                view()
                                    .size_full()
                                    .on_layout(move |b: &Bounds<Points>| {
                                        wide_size.set((b.size.width.0, b.size.height.0));
                                    })
                                    .child(text("Tile 2x2")),
                            ),
                    )
                    .child(
                        variable_sized_wrap_grid_item()
                            .col_span(1)
                            .row_span(1)
                            .child(
                                view()
                                    .size_full()
                                    .on_layout(move |b: &Bounds<Points>| {
                                        unit_size.set((b.size.width.0, b.size.height.0));
                                    })
                                    .child(text("Tile 1x1")),
                            ),
                    ),
            )
            .child(
                parallax_view()
                    .ratio(0.25)
                    .scroll_x(100.0)
                    .scroll_y(80.0)
                    .max_shift(120.0)
                    .backdrop(
                        view()
                            .size_full()
                            .items_center()
                            .justify_center()
                            .child(text("ParallaxBackdrop")),
                    )
                    .child(view().h(px(120.0)).child(text("ParallaxForeground"))),
            )
    }

    #[test]
    fn variable_sized_wrap_grid_and_parallax_view_render_exact_spans() {
        let mut app = start_harness::<GridAndParallaxHarness>();
        // 2*80 + 8 = 168, 1*80 = 80
        app.wait_for("text:grid=wide=168x168 unit=80x80").unwrap();
        app.wait_for("text:ParallaxBackdrop").unwrap();
        app.wait_for("text:ParallaxForeground").unwrap();
    }

    // -----------------------------------------------------------------------
    // 8. SuperImage & ImageCropper tests
    // -----------------------------------------------------------------------

    #[component]
    fn SuperImageAndCropperHarness() -> impl IntoElement {
        crate::init();
        let confirmed = signal(SharedString::from("none"));
        let changed = signal(0_u32);
        let last_x = signal(0_i32);

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || format!("crop_chg={}", changed.get())))
            .child(text(move || format!("crop_x={}", last_x.get())))
            .child(text(move || format!("crop_ok={}", confirmed.get())))
            .child(
                super_image()
                    .placeholder_label(Some("No album art".into()))
                    .width(120.0)
                    .height(120.0),
            )
            .child(
                image_cropper()
                    .aspect_ratio(CropAspectRatio::Square)
                    .width(300.0)
                    .height(200.0)
                    .on_change(move |r: &CropRect| {
                        changed.update(|n| *n += 1);
                        last_x.set((r.x * 1000.0).round() as i32);
                    })
                    .on_confirm(move |r: &CropRect| {
                        let valid = r.x >= 0.0
                            && r.y >= 0.0
                            && r.width > 0.0
                            && r.height > 0.0
                            && r.x + r.width <= 1.001
                            && r.y + r.height <= 1.001;
                        confirmed.set(
                            format!("valid={valid} w>{}", if r.width > r.height { "h" } else { "le" })
                                .into(),
                        );
                    }),
            )
    }

    #[test]
    fn super_image_placeholder_and_image_cropper_aspect_confirm() {
        let mut app = start_harness::<SuperImageAndCropperHarness>();
        app.wait_for("text:No album art").unwrap();

        // Switch aspect ratio to 16:9 -> emits Change and yields wider rect on 300x200 stage
        app.press("role:button[16:9]").unwrap();
        app.wait_for("text:crop_chg=1").unwrap();

        // Confirm crop -> valid normalized CropRect with width > height
        app.press("role:button[Crop]").unwrap();
        app.wait_for("text:crop_ok=valid=true w>h").unwrap();

        // Switch back to Square (leaving horizontal room to drag) and drag right by 45pt
        // (~0.15 of 300pt width). Using page coordinates prevents local-coordinate snapback.
        app.press("role:button[1:1]").unwrap();
        app.run_for(Duration::from_millis(16)).unwrap();
        let before_x = app
            .screen()
            .texts()
            .into_iter()
            .find_map(|s| {
                s.split_whitespace()
                    .find_map(|tok| tok.strip_prefix("crop_x="))
                    .and_then(|v| v.parse::<i32>().ok())
            })
            .expect("crop_x text before drag");

        app.drag(
            "label:Crop selection",
            nsh_core::prelude::point(px(45.0), px(0.0)),
            nsh_testing::DragOptions::default(),
        )
        .unwrap();
        app.run_for(Duration::from_millis(16)).unwrap();

        let after_x = app
            .screen()
            .texts()
            .into_iter()
            .find_map(|s| {
                s.split_whitespace()
                    .find_map(|tok| tok.strip_prefix("crop_x="))
                    .and_then(|v| v.parse::<i32>().ok())
            })
            .expect("crop_x text after drag");

        let delta_milli = after_x - before_x;
        assert!(
            delta_milli >= 110,
            "expected crop.x to advance by ~0.15 (150 milli) on 45pt drag without snapback; before={before_x}, after={after_x}"
        );
    }
}
