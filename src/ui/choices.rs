//! Windows Phone (Metro UI) choice controls: [`Checkbox`], [`Switch`]
//! ([`ToggleSwitch`]), [`RadioGroup`], [`Radio`] ([`RadioGroupItem`]),
//! [`Slider`], [`Rating`], and [`ColorPicker`].

use std::{cell::Cell, rc::Rc};

use nsh_base::{
    checkbox as base_checkbox, radio as base_radio, radio_group as base_radio_group,
    slider as base_slider,
};
use nsh_core::{
    AccessibilityState, Checked, KeyEvent, TouchEvent, TouchPhase,
    element::layout_rtl,
    geometry::Axis,
    keymap::When,
    prelude::*,
};

use crate::{
    foundation::{
        drag_scroll::{claim_pointer, release_pointer},
        feedback::{WpHaptic, trigger_haptic},
        icons::{IconName, icon},
        interaction::{attach_wheel_step, touch_hit_slop},
        motion,
        shorthand::ControlSize,
    },
    theme::{Theme, WpAccent, on_accent_for, parse_hex_color, scoped_theme},
    tokens,
    ui::fields::{Controllable, current_field, input, spoken_label},
};

pub use nsh_base::{SliderScale, SliderValue};

// ===========================================================================
// Checkbox
// ===========================================================================

const CHECKBOX_BOX: f32 = 30.0;

/// Props for [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// Visible label text beside the checkbox.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Controlled checked state. Omit for uncontrolled state starting at `defaultChecked`.
    pub checked: Prop<Option<bool>>,
    /// Initial checked state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// Mixed / partial selection state (takes visual precedence over `checked`).
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// Disables presses and dims the control.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Marks the checkbox invalid (`danger` border).
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional inline label children used when `label` prop is empty.
    pub children: Prop<Children>,
}

/// Events emitted by [`Checkbox`] and [`Switch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckedEvent {
    /// Fired when the user toggles the control with the requested boolean value.
    #[args(checked)]
    Change(bool),
}

/// Windows Phone `CheckBox`: `30x30` sharp square with `2px` border,
/// `accent` fill and [`IconName::Check`] mark when checked, and a `44pt`
/// touch-friendly hit row.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckedEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let state = Controllable::new(props.checked, props.default_checked.get_untracked());
    let disabled = computed(move || {
        props.disabled.get() || field_cx.is_some_and(|f| f.disabled.get())
    });
    let invalid = computed(move || props.invalid.get() || field_cx.is_some_and(|f| f.invalid.get()));
    let checked = move || state.get();
    let indeterminate = props.indeterminate;
    let shows_check = move || checked() && !indeterminate.get();
    let marked = move || checked() || indeterminate.get();
    let has_children = !props.children.get_untracked().is_empty();
    let fallback_label = spoken_label(props.accessibility_label);

    if let Some(f) = field_cx {
        f.register_activate(move || {
            if !untracked(|| disabled.get()) {
                let next = indeterminate.get_untracked() || !state.get_untracked();
                state.set(next);
                cx.emit(CheckedEvent::Change(next));
            }
        });
    }

    base_checkbox()
        .checked(checked)
        .indeterminate(indeterminate)
        .disabled(move || disabled.get())
        .invalid(move || invalid.get())
        .accessibility_label(move || {
            fallback_label()
                .or_else(|| Some(props.label.get()).filter(|s| !s.is_empty()))
        })
        .accessibility_described_by(move || field_cx.and_then(|f| f.described_by.get()))
        .on_change(move |next: &bool| {
            trigger_haptic(WpHaptic::Selection);
            state.set(*next);
            cx.emit(CheckedEvent::Change(*next));
        })
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_3))
        .min_h(px(tokens::TOUCH_TARGET))
        .indicator_style(move |s| {
            motion::transition_colors(
                s.w(px(CHECKBOX_BOX))
                    .h(px(CHECKBOX_BOX))
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(px(tokens::RADIUS))
                    .border(px(tokens::BORDER))
                    .border_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else if invalid.get() {
                            t.danger()
                        } else if indeterminate.get() || checked() {
                            t.accent()
                        } else {
                            t.control_border()
                        }
                    })
                    .bg(move || {
                        if disabled.get() {
                            AdaptiveColor::TRANSPARENT
                        } else if indeterminate.get() || checked() {
                            t.accent()
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    }),
            )
        })
        .indicator(
            view()
                .items_center()
                .justify_center()
                .child(when(shows_check, move || {
                    icon(IconName::Check).size(px(18.0)).text_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else {
                            t.on_accent()
                        }
                    })
                }))
                .child(when(indeterminate, move || {
                    view().w(px(14.0)).h(px(3.0)).bg(move || {
                        if disabled.get() {
                            t.disabled()
                        } else {
                            t.on_accent()
                        }
                    })
                })),
        )
        .child(when(
            move || !props.label.get().is_empty(),
            move || {
                text(move || props.label.get())
                    .font_family(tokens::font_body())
                    .text_size(px(tokens::TYPE_BODY))
                    .line_height(px(20.0))
                    .text_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else {
                            t.foreground()
                        }
                    })
            },
        ))
        .when(has_children, move |el| {
            el.child(
                view()
                    .text_size(px(tokens::TYPE_BODY))
                    .text_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else if marked() {
                            t.foreground()
                        } else {
                            t.foreground()
                        }
                    })
                    .child(props.children),
            )
        })
}

// ===========================================================================
// Switch / ToggleSwitch
// ===========================================================================

const SWITCH_TRACK_W: f32 = 86.0;
const SWITCH_TRACK_H: f32 = 38.0;
const SWITCH_FRAME_H: f32 = 34.0;
const SWITCH_BORDER: f32 = tokens::ACCENT_BAR;
const SWITCH_CAVITY_W: f32 = SWITCH_TRACK_W - SWITCH_BORDER * 2.0;
const SWITCH_CAVITY_H: f32 = SWITCH_FRAME_H - SWITCH_BORDER * 2.0;
const SWITCH_FILL_INSET: f32 = 3.0;
const SWITCH_FILL_H: f32 = SWITCH_CAVITY_H - SWITCH_FILL_INSET * 2.0;
const SWITCH_THUMB_W: f32 = 20.0;
const SWITCH_TRAVEL: f32 = SWITCH_TRACK_W - SWITCH_THUMB_W;
const SWITCH_FILL_W: f32 = SWITCH_TRAVEL - SWITCH_BORDER - SWITCH_FILL_INSET * 2.0;

const SWITCH_SM_TRACK_W: f32 = 44.0;
const SWITCH_SM_TRACK_H: f32 = 22.0;
const SWITCH_SM_FRAME_H: f32 = 20.0;
const SWITCH_SM_BORDER: f32 = tokens::BORDER;
const SWITCH_SM_CAVITY_W: f32 = SWITCH_SM_TRACK_W - SWITCH_SM_BORDER * 2.0;
const SWITCH_SM_CAVITY_H: f32 = SWITCH_SM_FRAME_H - SWITCH_SM_BORDER * 2.0;
const SWITCH_SM_FILL_INSET: f32 = 2.0;
const SWITCH_SM_FILL_H: f32 = SWITCH_SM_CAVITY_H - SWITCH_SM_FILL_INSET * 2.0;
const SWITCH_SM_THUMB_W: f32 = 12.0;
const SWITCH_SM_TRAVEL: f32 = SWITCH_SM_TRACK_W - SWITCH_SM_THUMB_W;
const SWITCH_SM_FILL_W: f32 = SWITCH_SM_TRAVEL - SWITCH_SM_BORDER - SWITCH_SM_FILL_INSET * 2.0;

/// Props for [`Switch`] (`ToggleSwitch`).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    /// Optional WPToolkit `Header` label displayed above the toggle row in `PhoneTextSubtleStyle` (takes precedence over `label` when non-empty).
    pub header: Prop<Option<SharedString>>,
    /// Optional header / setting title displayed above the switch when `header` is omitted.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Optional subtle description text rendered below the toggle row.
    pub description: Prop<Option<SharedString>>,
    /// Controlled checked state (`true` = On, `false` = Off).
    pub checked: Prop<Option<bool>>,
    /// Initial checked state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// Disables toggling and dims the control to `0.4` opacity.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Size tier (`sm` renders a compact inline desktop toggle; `md`/`lg` keep the classic WP `ToggleSwitch`).
    #[prop(default)]
    pub size: Prop<ControlSize>,
    /// Text shown beside the track when checked (default `"On"`).
    #[prop(default = SharedString::from("On"))]
    pub on_label: Prop<SharedString>,
    /// Text shown beside the track when unchecked (default `"Off"`).
    #[prop(default = SharedString::from("Off"))]
    pub off_label: Prop<SharedString>,
    /// Hides the `"On"` / `"Off"` state text beside the track when `false`.
    #[prop(default = true)]
    pub show_state_label: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Authentic Windows Phone `ToggleSwitch` & `ToggleSwitchButton`: subtle
/// `PhoneTextSubtleStyle` header, large light `"On"` / `"Off"` content label
/// beside an `86x38` outer track (`86x34` `3px`-bordered frame, accent fill
/// when checked, spring-animated `20x38` rectangular thumb, `0.4` disabled opacity).
#[component]
pub fn Switch(props: SwitchProps, cx: Scope<CheckedEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let state = Controllable::new(props.checked, props.default_checked.get_untracked());
    let disabled = computed(move || {
        props.disabled.get() || field_cx.is_some_and(|f| f.disabled.get())
    });
    let checked = move || state.get();
    let fallback_label = spoken_label(props.accessibility_label);
    let is_small = move || props.size.get() == ControlSize::Small;
    let travel = move || {
        if is_small() {
            SWITCH_SM_TRAVEL
        } else {
            SWITCH_TRAVEL
        }
    };
    let effective_header = move || {
        props
            .header
            .get()
            .filter(|s| !s.is_empty())
            .or_else(|| Some(props.label.get()).filter(|s| !s.is_empty()))
    };
    let state_text = move || {
        if checked() {
            props.on_label.get()
        } else {
            props.off_label.get()
        }
    };

    let thumb_x = animated_value(if state.get_untracked() {
        if props.size.get_untracked() == ControlSize::Small {
            SWITCH_SM_TRAVEL
        } else {
            SWITCH_TRAVEL
        }
    } else {
        0.0
    });
    let last_checked = signal(state.get_untracked());
    let last_small = signal(props.size.get_untracked() == ControlSize::Small);
    effect(move || {
        let is_on = checked();
        let small = is_small();
        let target = if is_on { travel() } else { 0.0 };
        if reduce_motion()
            || (is_on == last_checked.get_untracked() && small != last_small.get_untracked())
            || is_on == last_checked.get_untracked()
        {
            thumb_x.set(target);
        } else {
            let _ = thumb_x.spring(target, Spring::new(180.0));
        }
        last_checked.set(is_on);
        last_small.set(small);
    });

    if let Some(f) = field_cx {
        f.register_activate(move || {
            if !untracked(|| disabled.get()) {
                let next = !state.get_untracked();
                state.set(next);
                cx.emit(CheckedEvent::Change(next));
            }
        });
    }

    let thumb = motion::transition_colors(
        view()
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .w(move || px(if is_small() { SWITCH_SM_THUMB_W } else { SWITCH_THUMB_W }))
            .h(move || px(if is_small() { SWITCH_SM_TRACK_H } else { SWITCH_TRACK_H }))
            .rounded(px(tokens::RADIUS))
            .bg(move || t.contrast_bg()),
    )
    .bind_translate_x(&thumb_x);

    let fill_bar = motion::transition_colors(
        view()
            .absolute()
            .top(px(0.0))
            .left(move || {
                px(-(if is_small() { SWITCH_SM_TRAVEL } else { SWITCH_TRAVEL }) - 4.0)
            })
            .h_full()
            .w(move || {
                px((if is_small() { SWITCH_SM_FILL_W } else { SWITCH_FILL_W }) + 4.0)
            })
            .bg(move || {
                if disabled.get() {
                    t.control_border()
                } else {
                    t.accent()
                }
            }),
    )
    .bind_translate_x(&thumb_x);

    let fill_clip = view()
        .absolute()
        .top(move || px(if is_small() { SWITCH_SM_FILL_INSET } else { SWITCH_FILL_INSET }))
        .left(move || px(if is_small() { SWITCH_SM_FILL_INSET } else { SWITCH_FILL_INSET }))
        .w(move || px(if is_small() { SWITCH_SM_FILL_W } else { SWITCH_FILL_W }))
        .h(move || px(if is_small() { SWITCH_SM_FILL_H } else { SWITCH_FILL_H }))
        .overflow_hidden()
        .child(fill_bar);

    let frame = motion::transition_colors(
        view()
            .w(move || px(if is_small() { SWITCH_SM_TRACK_W } else { SWITCH_TRACK_W }))
            .h(move || px(if is_small() { SWITCH_SM_FRAME_H } else { SWITCH_FRAME_H }))
            .p(px(0.0))
            .rounded(px(tokens::RADIUS))
            .border(move || px(if is_small() { SWITCH_SM_BORDER } else { SWITCH_BORDER }))
            .border_color(move || t.control_border())
            .bg(move || t.background()),
    )
    .child(
        view()
            .relative()
            .w(move || px(if is_small() { SWITCH_SM_CAVITY_W } else { SWITCH_CAVITY_W }))
            .h(move || px(if is_small() { SWITCH_SM_CAVITY_H } else { SWITCH_CAVITY_H }))
            .child(fill_clip),
    );

    let track = view()
        .relative()
        .w(move || px(if is_small() { SWITCH_SM_TRACK_W } else { SWITCH_TRACK_W }))
        .h(move || px(if is_small() { SWITCH_SM_TRACK_H } else { SWITCH_TRACK_H }))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(frame)
        .child(thumb);

    let dragged = Rc::new(Cell::new(false));
    let dragged_press = dragged.clone();
    let dragged_touch = dragged;

    let toggle = view()
        .role(AccessibilityRole::Switch)
        .focusable(move || !disabled.get())
        .cursor_pointer()
        .disabled(move || disabled.get())
        .optional_label(move || fallback_label().or_else(effective_header))
        .accessibility_described_by_target(move || field_cx.and_then(|f| f.described_by.get()))
        .accessibility_state(move || AccessibilityState {
            checked: Some(if checked() {
                Checked::True
            } else {
                Checked::False
            }),
            ..AccessibilityState::default()
        })
        .focus_visible(move |s| {
            s.outline(px(tokens::BORDER))
                .outline_color(move || t.accent())
        })
        .on_key_down(move |ev: &KeyEvent| {
            if untracked(|| disabled.get()) {
                return;
            }
            let rtl = layout_rtl();
            let desired = match ev.key.as_str() {
                "ArrowRight" => Some(!rtl),
                "ArrowLeft" => Some(rtl),
                _ => None,
            };
            if let Some(next) = desired
                && state.get_untracked() != next
            {
                trigger_haptic(WpHaptic::Selection);
                state.set(next);
                cx.emit(CheckedEvent::Change(next));
            }
        })
        .on_press(move || {
            if dragged_press.replace(false) {
                return;
            }
            if !untracked(|| disabled.get()) {
                trigger_haptic(WpHaptic::Selection);
                let next = !state.get_untracked();
                state.set(next);
                cx.emit(CheckedEvent::Change(next));
            }
        })
        .on_touch({
            let drag_start = Cell::new(None::<(u32, f32, f32, f32, bool)>);
            move |ev: &TouchEvent| {
                if untracked(|| disabled.get()) {
                    drag_start.set(None);
                    return;
                }
                let Some(pt) = ev.points.first() else {
                    return;
                };
                let x = f32::from(pt.page.x);
                let y = f32::from(pt.page.y);
                match ev.phase {
                    TouchPhase::Start => {
                        dragged_touch.set(false);
                        let base = if state.get_untracked() {
                            untracked(travel)
                        } else {
                            0.0
                        };
                        drag_start.set(Some((pt.id, x, y, base, false)));
                    }
                    TouchPhase::Move => {
                        if let Some((pid, sx, sy, base, mut claimed)) = drag_start.get()
                            && pid == pt.id
                        {
                            let dx = x - sx;
                            let dy = y - sy;
                            if !claimed && dx.abs() > 8.0 && dx.abs() > dy.abs() {
                                claimed = true;
                                claim_pointer(pid);
                                dragged_touch.set(true);
                                drag_start.set(Some((pid, sx, sy, base, true)));
                            }
                            if claimed {
                                let max_travel = untracked(travel);
                                let live = (base + dx).clamp(0.0, max_travel);
                                thumb_x.set(live);
                            }
                        }
                    }
                    TouchPhase::End | TouchPhase::Cancel => {
                        if let Some((pid, sx, _, base, claimed)) = drag_start.replace(None)
                            && claimed
                        {
                            release_pointer(pid);
                            let max_travel = untracked(travel);
                            let live = (base + (x - sx)).clamp(0.0, max_travel);
                            let desired = live >= max_travel * 0.5;
                            let target = if desired { max_travel } else { 0.0 };
                            if reduce_motion() {
                                thumb_x.set(target);
                            } else {
                                let _ = thumb_x.spring(target, Spring::new(180.0));
                            }
                            if state.get_untracked() != desired {
                                trigger_haptic(WpHaptic::Selection);
                                state.set(desired);
                                cx.emit(CheckedEvent::Change(desired));
                            }
                        }
                    }
                }
            }
        })
        .flex_row()
        .items_center()
        .style_when(is_small, |s| s.min_h(px(32.0)).gap(px(tokens::SPACE_2)))
        .style_when(move || !is_small(), |s| {
            s.w_full()
                .min_h(px(tokens::TOUCH_TARGET))
                .gap(px(tokens::SPACE_3))
                .justify_between()
                .style_when(move || !props.show_state_label.get(), |s| s.justify_end())
        })
        .child(when(
            move || is_small() && effective_header().is_some(),
            move || {
                text(move || effective_header().unwrap_or_default())
                    .font_family(tokens::font_body())
                    .text_size(px(13.0))
                    .line_height(px(18.0))
                    .number_of_lines(1)
                    .text_color(move || t.subtle())
            },
        ))
        .child(when(
            move || !is_small() && props.show_state_label.get(),
            move || {
                text(state_text)
                    .font_family(crate::foundation::typography::FONT_DISPLAY)
                    .font_weight(FontWeight::LIGHT)
                    .text_size(px(30.0))
                    .line_height(px(34.0))
                    .text_color(move || t.foreground())
            },
        ))
        .child(track)
        .child(when(
            move || is_small() && props.show_state_label.get() && !state_text().is_empty(),
            move || {
                text(state_text)
                    .font_family(tokens::font_body())
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(tokens::TYPE_CAPTION))
                    .line_height(px(16.0))
                    .number_of_lines(1)
                    .text_color(move || if checked() { t.accent() } else { t.subtle() })
            },
        ));

    view()
        .style_when(move || !is_small(), |s| s.w_full().max_w(relative(1.0)))
        .flex_col()
        .gap(px(tokens::SPACE_1))
        .opacity(move || if disabled.get() { 0.4_f32 } else { 1.0_f32 })
        .child(dynamic(move || {
            (!is_small()).then(effective_header).flatten().map(|hdr| {
                text(hdr)
                    .font_family(tokens::font_body())
                    .text_size(px(tokens::TYPE_BODY))
                    .line_height(px(20.0))
                    .text_color(move || t.subtle())
                    .into_element()
            })
        }))
        .child(toggle)
        .child(dynamic(move || {
            props.description.get().map(|desc| {
                text(desc)
                    .font_family(tokens::font_body())
                    .text_size(px(tokens::TYPE_CAPTION))
                    .line_height(px(18.0))
                    .text_color(move || t.subtle())
                    .into_element()
            })
        }))
}

crate::wp_sizable!(SwitchElement);

/// Rust alias for [`Switch`] (Windows Phone `ToggleSwitch`).
pub type ToggleSwitch = Switch;
/// Rust alias for [`SwitchElement`].
pub type ToggleSwitchElement = SwitchElement;

/// Rust alias constructor for [`switch`] (`ToggleSwitch`).
pub fn toggle_switch(label: impl Into<SharedString>) -> SwitchElement {
    switch().label(label.into())
}

// ===========================================================================
// RadioGroup & Radio (plus RadioGroupItem alias)
// ===========================================================================

const RADIO_CIRCLE: f32 = 30.0;
const RADIO_DOT: f32 = 14.0;

#[derive(Clone)]
struct WpRadiosCx {
    value: Memo<Option<SharedString>>,
    disabled: Memo<bool>,
    invalid: Memo<bool>,
    choose: Rc<dyn Fn(SharedString)>,
}

/// Props for [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioGroupProps {
    /// Controlled selected radio value. Omit for uncontrolled state starting at `defaultValue`.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Layout orientation (`vertical` or `horizontal`).
    #[prop(default = Axis::Vertical)]
    pub orientation: Prop<Axis>,
    /// Disables every [`Radio`] inside this group.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Marks all radios in the group invalid (`danger` border).
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Accessible name read by screen readers for the radio group.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Nested [`Radio`] items.
    pub children: Prop<Children>,
}

/// Events emitted by [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioGroupEvent {
    /// Fired when a radio item is chosen.
    #[args(value)]
    Change(SharedString),
}

/// Windows Phone radio group supporting roving arrow-key navigation and
/// controlled/uncontrolled selection.
///
/// Recommended for 2-7 mutually exclusive options that should remain visible
/// at once (matching Windows Phone WP7/WP8 selection guidance); use
/// [`ListPicker`](crate::ui::pickers::ListPicker) (`Select`) when screen space
/// is compact or when there are more than 5 options.
#[component]
pub fn RadioGroup(props: RadioGroupProps, cx: Scope<RadioGroupEvent>) -> impl IntoElement {
    let field_cx = current_field();
    let own = signal(props.default_value.get_untracked());
    let value = computed(move || props.value.get().or_else(|| own.get()));
    let disabled = computed(move || {
        props.disabled.get() || field_cx.is_some_and(|f| f.disabled.get())
    });
    let invalid = computed(move || props.invalid.get() || field_cx.is_some_and(|f| f.invalid.get()));

    provide_context(Some(WpRadiosCx {
        value,
        disabled,
        invalid,
        choose: Rc::new(move |next: SharedString| {
            trigger_haptic(WpHaptic::Selection);
            if props.value.get_untracked().is_none() {
                own.set(Some(next.clone()));
            }
            cx.emit(RadioGroupEvent::Change(next));
        }),
    }));

    let orientation = props.orientation;
    base_radio_group()
        .axis(move || Some(orientation.get()))
        .accessibility_label(spoken_label(props.accessibility_label))
        .accessibility_described_by(move || field_cx.and_then(|f| f.described_by.get()))
        .gap(px(tokens::SPACE_2))
        .style_with(move |s| match orientation.get() {
            Axis::Horizontal => s.flex_row().flex_wrap().gap(px(tokens::SPACE_4)),
            Axis::Vertical => s.flex_col(),
        })
        .child(props.children)
}

impl RadioGroupElement {
    /// Arranges radio options horizontally in a wrapping row.
    pub fn horizontal(self) -> Self {
        self.orientation(Axis::Horizontal)
    }

    /// Arranges radio options vertically in a column.
    pub fn vertical(self) -> Self {
        self.orientation(Axis::Vertical)
    }
}

/// Props for [`Radio`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioProps {
    /// Option value matched against the enclosing [`RadioGroup`]'s `value`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Visible label text beside the radio circle.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Disables this radio option.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional inline label children used when `label` prop is empty.
    pub children: Prop<Children>,
}

/// One option inside a [`RadioGroup`]: `30x30` circle with `2px` border and
/// `14px` solid center dot when selected.
#[component]
pub fn Radio(props: RadioProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let group = use_context::<Option<WpRadiosCx>>().flatten();
    let group_val = group.as_ref().map(|g| g.value);
    let group_disabled = group.as_ref().map(|g| g.disabled);
    let group_invalid = group.as_ref().map(|g| g.invalid);
    let choose = group.map(|g| g.choose);
    let val = props.value;
    let checked = computed(move || {
        group_val.is_some_and(|gv| {
            let cur = gv.get();
            cur.as_ref() == Some(&val.get())
        })
    });
    let disabled = computed(move || {
        props.disabled.get() || group_disabled.is_some_and(|gd| gd.get())
    });
    let invalid = move || group_invalid.is_some_and(|gi| gi.get());
    let has_children = !props.children.get_untracked().is_empty();

    base_radio()
        .checked(move || checked.get())
        .disabled(move || disabled.get())
        .accessibility_label(move || Some(props.label.get()).filter(|s| !s.is_empty()))
        .on_change(move |_: &bool| {
            if let Some(choose) = &choose {
                choose(val.get_untracked());
            }
        })
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_3))
        .min_h(px(tokens::TOUCH_TARGET))
        .child(
            motion::transition_colors(
                view()
                    .w(px(RADIO_CIRCLE))
                    .h(px(RADIO_CIRCLE))
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .border(px(tokens::BORDER))
                    .border_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else if invalid() {
                            t.danger()
                        } else if checked.get() {
                            t.accent()
                        } else {
                            t.control_border()
                        }
                    }),
            )
            .child(
                motion::transition_all(
                    view()
                        .w(px(RADIO_DOT))
                        .h(px(RADIO_DOT))
                        .rounded_full()
                        .bg(move || {
                            if disabled.get() {
                                t.disabled()
                            } else {
                                t.accent()
                            }
                        })
                        .opacity(move || if checked.get() { 1.0_f32 } else { 0.0 }),
                ),
            ),
        )
        .child(when(
            move || !props.label.get().is_empty(),
            move || {
                text(move || props.label.get())
                    .font_family(tokens::font_body())
                    .text_size(px(tokens::TYPE_BODY))
                    .line_height(px(20.0))
                    .text_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else {
                            t.foreground()
                        }
                    })
            },
        ))
        .when(has_children, move |el| {
            el.child(
                view()
                    .text_size(px(tokens::TYPE_BODY))
                    .text_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else {
                            t.foreground()
                        }
                    })
                    .child(props.children),
            )
        })
}

/// Rust alias for [`Radio`].
pub type RadioGroupItem = Radio;
/// Rust alias for [`RadioElement`].
pub type RadioGroupItemElement = RadioElement;

/// Rust alias constructor for [`radio`] (`RadioGroupItem`).
pub fn radio_group_item(
    value: impl Into<SharedString>,
    label: impl Into<SharedString>,
) -> RadioElement {
    radio().value(value.into()).label(label.into())
}

// ===========================================================================
// Slider
// ===========================================================================

const SLIDER_RAIL_H: f32 = 4.0;
const SLIDER_THUMB_W: f32 = 12.0;
const SLIDER_THUMB_H: f32 = 30.0;

/// Props for [`Slider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    /// Controlled single value or `[start, end]` range.
    pub value: Prop<Option<SliderValue>>,
    /// Initial value when uncontrolled (default `0.0`).
    #[prop(default)]
    pub default_value: Prop<SliderValue>,
    /// Minimum slider value (default `0.0`).
    #[prop(default)]
    pub min: Prop<f64>,
    /// Maximum slider value (default `100.0`).
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Step increment (default `1.0`; `0.0` allows continuous values).
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// Value scale (`linear` or `logarithmic`).
    #[prop(default)]
    pub scale: Prop<SliderScale>,
    /// Disables dragging and keyboard steps.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Displays the current value in `tabular_nums` beside the slider.
    #[prop(default)]
    pub show_value: Prop<bool>,
    /// Optional label displayed above the slider.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Slider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    /// Fired continuously as the slider thumb moves.
    #[args(value)]
    Change(SliderValue),
    /// Fired when a drag or keyboard interaction finishes.
    #[args(value)]
    ChangeEnd(SliderValue),
}

fn slider_value_text(val: SliderValue) -> SharedString {
    match val {
        SliderValue::Single(v) => format!("{v}").into(),
        SliderValue::Range(a, b) => format!("{a} \u{2013} {b}").into(),
    }
}

/// Windows Phone slider with accent track fill, `12x30` sharp rectangular thumb,
/// and `44pt` touch hit-box.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let disabled = computed(move || {
        props.disabled.get() || field_cx.is_some_and(|f| f.disabled.get())
    });
    let own = signal(props.default_value.get_untracked());
    let value = computed(move || props.value.get().unwrap_or_else(|| own.get()));
    let fallback_label = spoken_label(props.accessibility_label);

    let has_label = move || !props.label.get().is_empty();
    let has_header = move || has_label() || props.show_value.get();

    let slider_el = base_slider()
        .flex_row()
        .items_center()
        .w_full()
        .value(move || Some(value.get()))
        .min(props.min)
        .max(props.max)
        .step(props.step)
        .scale(props.scale)
        .disabled(move || disabled.get())
        .accessibility_label(move || {
            fallback_label().or_else(|| Some(props.label.get()).filter(|s| !s.is_empty()))
        })
        .accessibility_described_by(move || field_cx.and_then(|f| f.described_by.get()))
        .on_change(move |next: &SliderValue| {
            if props.value.get_untracked().is_none() {
                own.set(*next);
            }
            cx.emit(SliderEvent::Change(*next));
        })
        .on_change_end(move |next: &SliderValue| {
            trigger_haptic(WpHaptic::Selection);
            cx.emit(SliderEvent::ChangeEnd(*next));
        })
        .track_style(|s| {
            s.flex_1()
                .h(px(tokens::TOUCH_TARGET))
                .justify_center()
                .px(px(0.0))
        })
        .indicator_style(move |s| {
            s.h(px(SLIDER_RAIL_H))
                .rounded(px(tokens::RADIUS))
                .bg(move || t.inset())
        })
        .range_class(None::<SharedString>)
        .range_style(move |s| {
            s.rounded(px(tokens::RADIUS))
                .bg(move || t.accent())
                .opacity(if disabled.get() { 0.4_f32 } else { 1.0_f32 })
        })
        .thumb_class(None::<SharedString>)
        .thumb_style(move |s| {
            s.w(px(SLIDER_THUMB_W))
                .h(px(SLIDER_THUMB_H))
                .rounded(px(tokens::RADIUS))
                .bg(move || t.contrast_bg())
                .border(px(tokens::BORDER))
                .border_color(move || t.background())
                .opacity(if disabled.get() { 0.4_f32 } else { 1.0_f32 })
        });

    attach_wheel_step(
        view()
            .w_full()
            .max_w(relative(1.0))
            .flex_col()
            .gap(px(tokens::SPACE_1)),
        false,
        move |dir| {
            if disabled.get_untracked() {
                return;
            }
            let min_v = props.min.get_untracked();
            let max_v = props.max.get_untracked().max(min_v);
            let raw_step = props.step.get_untracked();
            let step_v = if raw_step > 0.0 {
                raw_step
            } else {
                (max_v - min_v) / 20.0
            };
            let delta = if dir < 0 { step_v } else { -step_v };
            let next = match value.get_untracked() {
                SliderValue::Single(v) => SliderValue::Single((v + delta).clamp(min_v, max_v)),
                SliderValue::Range(a, b) => {
                    let nb = (b + delta).clamp(a, max_v);
                    SliderValue::Range(a, nb)
                }
            };
            if props.value.get_untracked().is_none() {
                own.set(next);
            }
            trigger_haptic(WpHaptic::Selection);
            cx.emit(SliderEvent::Change(next));
            cx.emit(SliderEvent::ChangeEnd(next));
        },
    )
        .child(when(has_header, move || {
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .style_when(move || !has_label(), |s| s.justify_end())
                .gap(px(tokens::SPACE_2))
                .child(when(has_label, move || {
                    text(move || props.label.get())
                        .flex_1()
                        .min_w(px(0.0))
                        .font_family(tokens::font_body())
                        .text_size(px(tokens::TYPE_BODY))
                        .text_color(move || {
                            if disabled.get() {
                                t.disabled()
                            } else {
                                t.subtle()
                            }
                        })
                }))
                .child(when(props.show_value, move || {
                    text(move || slider_value_text(value.get()))
                        .text_right()
                        .tabular_nums()
                        .font_family(tokens::font_body())
                        .text_size(px(tokens::TYPE_BODY))
                        .text_color(move || {
                            if disabled.get() {
                                t.disabled()
                            } else {
                                t.foreground()
                            }
                        })
                }))
        }))
        .child(slider_el)
}

// ===========================================================================
// Rating
// ===========================================================================

/// Props for [`Rating`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RatingProps {
    /// Controlled star rating value (`0.0..=max`).
    pub value: Prop<Option<f64>>,
    /// Initial rating when uncontrolled (default `0.0`).
    #[prop(default)]
    pub default_value: Prop<f64>,
    /// Maximum number of stars (default `5`).
    #[prop(default = 5)]
    pub max: Prop<u32>,
    /// Enables half-star (`0.5`) increments when tapping, scrubbing, or stepping with arrow keys (WPToolkit `AllowHalfItemIncrement`).
    #[prop(default)]
    pub allow_half_item: Prop<bool>,
    /// Read-only display mode (disables interactive clicks and hover preview while still rendering fractional star clipping).
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Disables interaction and dims the control to `0.4` opacity.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Star size tier (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<ControlSize>,
    /// Shows numeric `x / max` readout beside stars with `tabular_nums`.
    #[prop(default)]
    pub show_value: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Rating`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RatingEvent {
    /// Fired when the user selects a star rating.
    #[args(value)]
    Change(f64),
}

fn star_size(size: ControlSize) -> f32 {
    match size {
        ControlSize::Small => 18.0,
        ControlSize::Medium => 24.0,
        ControlSize::Large => 32.0,
    }
}

/// Computes the clipped fill ratio (`0.0..=1.0`) for 1-based star `idx` at `rating`.
fn star_fill_ratio(rating: f64, idx: u32) -> f32 {
    (rating - (idx as f64 - 1.0)).clamp(0.0, 1.0) as f32
}

/// Quantizes a normalized horizontal scrub fraction (`0.0..=1.0`) into whole or half stars.
fn quantize_rating(fraction: f64, count: u32, allow_half: bool) -> f64 {
    let clamped = fraction.clamp(0.0, 1.0);
    if clamped <= 0.0 || count == 0 {
        return 0.0;
    }
    if allow_half {
        let steps = (clamped * (count as f64 * 2.0)).ceil();
        (steps * 0.5).clamp(0.0, count as f64)
    } else {
        (clamped * count as f64).ceil().clamp(0.0, count as f64)
    }
}

/// Windows Phone Store / Marketplace 5-star rating control (interactive or
/// read-only, controlled or uncontrolled) matching WPToolkit `Rating` /
/// `RatingItem` with fractional clipped fill, optional `allow_half_item`
/// increments, touch scrubbing, and `0.4` disabled opacity.
#[component]
pub fn Rating(props: RatingProps, cx: Scope<RatingEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let state = Controllable::new(props.value, props.default_value.get_untracked());
    let hovered_val = signal(None::<f64>);
    let focused = signal(false);
    let row_bounds = signal(None::<Bounds<Points>>);
    let disabled = computed(move || {
        props.disabled.get() || field_cx.is_some_and(|f| f.disabled.get())
    });
    let interactive = move || !disabled.get() && !props.readonly.get();
    let max_stars = move || props.max.get().max(1);

    let set_rating = move |next: f64| {
        if !untracked(interactive) {
            return;
        }
        let clamped = next.clamp(0.0, untracked(max_stars) as f64);
        if (state.get_untracked() - clamped).abs() > 0.001 {
            trigger_haptic(WpHaptic::Selection);
        }
        state.set(clamped);
        cx.emit(RatingEvent::Change(clamped));
    };

    effect(move || {
        if !focused.get() || !interactive() {
            return;
        }
        let (dec_key, inc_key) = if layout_rtl() {
            ("right", "left")
        } else {
            ("left", "right")
        };
        for (key, delta) in [(dec_key, -1.0_f64), (inc_key, 1.0_f64), ("down", -1.0), ("up", 1.0)] {
            on_key_with(
                key,
                KeyOptions {
                    when: When::Always,
                    repeat: true,
                    ..Default::default()
                },
                move |_| {
                    let step = if props.allow_half_item.get_untracked() {
                        0.5_f64
                    } else {
                        1.0_f64
                    };
                    let cur = if props.allow_half_item.get_untracked() {
                        (state.get_untracked() * 2.0).round() * 0.5
                    } else {
                        state.get_untracked().round()
                    };
                    set_rating((cur + delta * step).clamp(0.0, max_stars() as f64));
                },
            );
        }
    });

    let label = spoken_label(props.accessibility_label);

    attach_wheel_step(
        view()
            .role(AccessibilityRole::Adjustable)
            .focusable(interactive)
            .cursor_pointer()
            .disabled(move || disabled.get())
            .optional_label(move || label().or_else(|| Some(SharedString::from("Rating"))))
            .focus_visible(move |s| {
                s.outline(px(tokens::BORDER))
                    .outline_color(move || t.accent())
            })
            .on_key_down(move |ev: &KeyEvent| {
                if !untracked(interactive) {
                    return;
                }
                match ev.key.as_str() {
                    "Home" => set_rating(0.0),
                    "End" => set_rating(untracked(max_stars) as f64),
                    k if k.len() == 1 => {
                        if let Some(d) = k.chars().next().and_then(|c| c.to_digit(10)) {
                            let max_v = untracked(max_stars);
                            if d <= max_v {
                                set_rating(d as f64);
                            }
                        }
                    }
                    _ => {}
                }
            })
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .flex_row()
            .items_center()
            .min_h(px(tokens::TOUCH_TARGET))
            .gap(px(tokens::SPACE_1))
            .opacity(move || if disabled.get() { 0.4_f32 } else { 1.0_f32 })
            .on_mouse_leave(move |_: &MouseEvent| hovered_val.set(None)),
        false,
        move |dir| {
            if !untracked(interactive) {
                return;
            }
            let step = if props.allow_half_item.get_untracked() {
                0.5_f64
            } else {
                1.0_f64
            };
            let delta = if dir < 0 { step } else { -step };
            set_rating((state.get_untracked() + delta).clamp(0.0, untracked(max_stars) as f64));
        },
    )
        .child(dynamic(move || {
            let count = max_stars();
            let sz = star_size(props.size.get());
            view()
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_1))
                .on_layout(move |b: &Bounds<Points>| {
                    row_bounds.set(Some(*b));
                })
                .on_touch({
                    let scrub = Cell::new(None::<(u32, f32, f32, bool)>);
                    move |ev: &TouchEvent| {
                        if !untracked(interactive) {
                            scrub.set(None);
                            return;
                        }
                        let Some(pt) = ev.points.first() else {
                            return;
                        };
                        let x = f32::from(pt.page.x);
                        let y = f32::from(pt.page.y);
                        let apply_scrub = |px_x: f32| {
                            if let Some(b) = row_bounds.get_untracked() {
                                let w = f32::from(b.size.width);
                                if w > 1.0 {
                                    let mut frac = ((px_x - f32::from(b.origin.x)) / w) as f64;
                                    if layout_rtl() {
                                        frac = 1.0 - frac;
                                    }
                                    let next = quantize_rating(
                                        frac,
                                        count,
                                        props.allow_half_item.get_untracked(),
                                    );
                                    if (state.get_untracked() - next).abs() > 0.001 {
                                        set_rating(next);
                                    }
                                }
                            }
                        };
                        match ev.phase {
                            TouchPhase::Start => {
                                scrub.set(Some((pt.id, x, y, false)));
                            }
                            TouchPhase::Move => {
                                if let Some((pid, sx, sy, mut claimed)) = scrub.get()
                                    && pid == pt.id
                                {
                                    let dx = (x - sx).abs();
                                    let dy = (y - sy).abs();
                                    if !claimed && dx > 4.0 && dx >= dy {
                                        claimed = true;
                                        claim_pointer(pid);
                                        scrub.set(Some((pid, sx, sy, true)));
                                    }
                                    if claimed {
                                        apply_scrub(x);
                                    }
                                }
                            }
                            TouchPhase::End | TouchPhase::Cancel => {
                                if let Some((pid, _, _, claimed)) = scrub.replace(None)
                                    && claimed
                                {
                                    release_pointer(pid);
                                }
                            }
                        }
                    }
                })
                .children((1..=count).map(move |idx| {
                    let is_hovered = move || hovered_val.get().is_some_and(|h| (idx as f64 - 1.0) < h);
                    let fill_ratio = move || {
                        let effective = hovered_val.get().unwrap_or_else(|| state.get());
                        star_fill_ratio(effective, idx)
                    };
                    motion::transition_colors(
                        view()
                            .role(AccessibilityRole::Button)
                            .focusable(false)
                            .label(format!("{idx} of {count} stars"))
                            .min_w(px(sz + 8.0))
                            .min_h(px(tokens::TOUCH_TARGET))
                            .hit_slop(touch_hit_slop(sz + 8.0, tokens::TOUCH_TARGET))
                            .cursor_pointer()
                            .items_start()
                            .justify_center()
                            .on_mouse_enter(move |_: &MouseEvent| {
                                if interactive() {
                                    hovered_val.set(Some(idx as f64));
                                }
                            })
                            .on_press(move || {
                                if interactive() {
                                    let cur = state.get_untracked();
                                    let full = idx as f64;
                                    let half = full - 0.5;
                                    let next = if props.allow_half_item.get_untracked() {
                                        if (cur - full).abs() < 0.01 {
                                            half
                                        } else if (cur - half).abs() < 0.01 {
                                            0.0
                                        } else {
                                            full
                                        }
                                    } else if (cur - full).abs() < 0.01 {
                                        0.0
                                    } else {
                                        full
                                    };
                                    set_rating(next);
                                }
                            }),
                    )
                    .child(
                        view()
                            .relative()
                            .w(px(sz))
                            .h(px(sz))
                            .child(
                                icon(IconName::Star)
                                    .size(px(sz))
                                    .text_color(move || t.dim()),
                            )
                            .child(
                                view()
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .h(px(sz))
                                    .w(move || px((sz * fill_ratio()).clamp(0.0, sz)))
                                    .overflow_hidden()
                                    .child(
                                        icon(IconName::Star)
                                            .size(px(sz))
                                            .text_color(move || {
                                                if is_hovered() {
                                                    t.accent_light()
                                                } else {
                                                    t.accent()
                                                }
                                            }),
                                    ),
                            ),
                    )
                }))
                .into_element()
        }))
        .child(when(props.show_value, move || {
            text(move || format!("{:.1} / {}", state.get(), max_stars()))
                .tabular_nums()
                .ps(px(tokens::SPACE_2))
                .text_size(px(tokens::TYPE_BODY))
                .text_color(move || t.subtle())
        }))
}

crate::wp_sizable!(RatingElement);

// ===========================================================================
// ColorPicker (20 WP8 Official Accent Tiles + Custom Hex Swatch)
// ===========================================================================

/// Props for [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorPickerProps {
    /// Controlled hex color string (e.g. `"#1ba1e2"`).
    pub value: Prop<Option<SharedString>>,
    /// Initial hex color when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Optional official [`WpAccent`] preset synced with the picker.
    pub accent: Prop<Option<WpAccent>>,
    /// When `true`, picking a color also updates the global Windows Phone theme accent.
    #[prop(default)]
    pub apply_theme: Prop<bool>,
    /// Shows the custom hex swatch and input row below the 20-tile WP grid.
    #[prop(default = true)]
    pub show_hex_input: Prop<bool>,
    /// Disables tile selection and hex editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorPickerEvent {
    /// Fired when an accent tile is clicked or a valid hex color is submitted.
    #[args(value)]
    Change(SharedString),
}

/// Windows Phone 20-tile official [`WpAccent`] color grid with optional custom
/// hex swatch input and live theme accent synchronization.
#[component]
pub fn ColorPicker(props: ColorPickerProps, cx: Scope<ColorPickerEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let disabled = computed(move || {
        props.disabled.get() || field_cx.is_some_and(|f| f.disabled.get())
    });

    let initial_hex = props
        .default_value
        .get_untracked()
        .or_else(|| props.accent.get_untracked().map(|a| SharedString::from(a.hex().to_lowercase())))
        .unwrap_or_else(|| SharedString::from(WpAccent::Cyan.hex().to_lowercase()));
    let own = signal(initial_hex);

    let current_hex = computed(move || {
        if let Some(v) = props.value.get() {
            v
        } else if let Some(preset) = props.accent.get() {
            SharedString::from(preset.hex().to_lowercase())
        } else {
            own.get()
        }
    });

    let hex_draft = signal(current_hex.get_untracked());
    let hex_invalid = signal(false);
    effect(move || {
        hex_draft.set(current_hex.get());
        hex_invalid.set(false);
    });

    let select_hex = move |hex: SharedString, preset: Option<WpAccent>| {
        if disabled.get_untracked() {
            return;
        }
        let normalized = SharedString::from(hex.trim().to_lowercase());
        if props.value.get_untracked().is_none() {
            own.set(normalized.clone());
        }
        hex_draft.set(normalized.clone());
        hex_invalid.set(false);
        if props.apply_theme.get_untracked() {
            if let Some(p) = preset {
                crate::theme::set_accent(p);
            } else {
                let _ = crate::theme::set_custom_accent(&normalized);
            }
        }
        trigger_haptic(WpHaptic::Selection);
        cx.emit(ColorPickerEvent::Change(normalized));
    };

    let active_hsla = computed(move || {
        parse_hex_color(&current_hex.get())
            .unwrap_or_else(|_| Theme::dark(WpAccent::Cyan).accent())
    });

    view()
        .role(AccessibilityRole::Group)
        .optional_label(move || {
            spoken_label(props.accessibility_label)()
                .or_else(|| Some(SharedString::from("Accent color")))
        })
        .w_full()
        .max_w(relative(1.0))
        .overflow_hidden()
        .flex_col()
        .gap(px(tokens::SPACE_3))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap(px(tokens::SPACE_2))
                .on_key_down(move |ev: &KeyEvent| {
                    if disabled.get_untracked() {
                        return;
                    }
                    let all = WpAccent::ALL;
                    let cur_hex = current_hex.get_untracked();
                    let cur_i = all
                        .iter()
                        .position(|p| p.hex().eq_ignore_ascii_case(cur_hex.trim()))
                        .unwrap_or(0);
                    let next_i = match ev.key.as_str() {
                        "ArrowRight" => (cur_i + 1) % all.len(),
                        "ArrowLeft" => (cur_i + all.len() - 1) % all.len(),
                        "ArrowDown" => (cur_i + 5).min(all.len() - 1),
                        "ArrowUp" => cur_i.saturating_sub(5),
                        "Home" => 0,
                        "End" => all.len() - 1,
                        _ => return,
                    };
                    let preset = all[next_i];
                    select_hex(SharedString::from(preset.hex()), Some(preset));
                })
                .children(WpAccent::ALL.iter().copied().map(move |preset| {
                    let tile_hsla = Theme::dark(preset).accent();
                    let tile_color = AdaptiveColor::new(tile_hsla, tile_hsla);
                    let check_hsla = on_accent_for(tile_hsla);
                    let check_color = AdaptiveColor::new(check_hsla, check_hsla);
                    let is_selected = move || {
                        current_hex.get().trim().eq_ignore_ascii_case(preset.hex())
                    };
                    motion::transition_all(
                        view()
                            .role(AccessibilityRole::Button)
                            .focusable(move || !disabled.get())
                            .cursor_pointer()
                            .disabled(move || disabled.get())
                            .label(preset.name())
                            .w(px(40.0))
                            .h(px(40.0))
                            .hit_slop(touch_hit_slop(40.0, 40.0))
                            .rounded(px(tokens::RADIUS))
                            .items_center()
                            .justify_center()
                            .bg(tile_color)
                            .border(px(tokens::BORDER))
                            .border_color(move || {
                                if is_selected() {
                                    t.contrast_bg()
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                            .focus_visible(move |s| {
                                s.outline(px(tokens::BORDER))
                                    .outline_color(move || t.accent())
                            })
                            .opacity(move || if disabled.get() { 0.4_f32 } else { 1.0 })
                            .on_press(move || {
                                select_hex(SharedString::from(preset.hex()), Some(preset));
                            }),
                    )
                    .child(when(is_selected, move || {
                        icon(IconName::Check).size(px(18.0)).text_color(check_color)
                    }))
                })),
        )
        .child(when(props.show_hex_input, move || {
            view()
                .w_full()
                .max_w(relative(1.0))
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_2))
                .child(
                    view()
                        .w(px(40.0))
                        .h(px(40.0))
                        .flex_shrink_0()
                        .rounded(px(tokens::RADIUS))
                        .border(px(tokens::BORDER))
                        .border_color(move || t.control_border())
                        .bg(move || {
                            let c = active_hsla.get();
                            AdaptiveColor::new(c, c)
                        }),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(
                            input()
                                .value(move || Some(hex_draft.get()))
                                .disabled(move || disabled.get())
                                .invalid(move || hex_invalid.get())
                                .accessibility_label("Custom hex color")
                                .on_change(move |v: &SharedString| {
                                    hex_draft.set(v.clone());
                                    if parse_hex_color(v).is_ok() {
                                        hex_invalid.set(false);
                                        select_hex(v.clone(), None);
                                    }
                                })
                                .on_submit(move |v: &SharedString| {
                                    if parse_hex_color(v).is_ok() {
                                        select_hex(v.clone(), None);
                                    } else {
                                        hex_invalid.set(true);
                                    }
                                }),
                        ),
                )
        }))
}

// ===========================================================================
// TSX Registration
// ===========================================================================

/// Registers all choice components for TSX.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<Checkbox>()
        .register::<Switch>()
        .register::<RadioGroup>()
        .register::<Radio>()
        .register::<Slider>()
        .register::<Rating>()
        .register::<ColorPicker>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn AlignmentHarness() -> impl IntoElement {
        crate::init();
        view()
            .w_full()
            .h_full()
            .px(px(tokens::SPACE_6))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(
                switch()
                    .test_id("sw")
                    .label("Wi-Fi")
                    .default_checked(false),
            )
            .child(
                slider()
                    .test_id("sl")
                    .label("Volume")
                    .default_value(42.0)
                    .show_value(true),
            )
            .child(
                view()
                    .w_full()
                    .flex_col()
                    .child(text("Rating").test_id("rt-label"))
                    .child(rating().test_id("rt").default_value(3.0)),
            )
    }

    #[test]
    fn switch_slider_rating_fill_phone_width_and_align_left_edge() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(412.0), px(800.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<AlignmentHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        let expected_w = 412.0 - tokens::SPACE_6 * 2.0; // 364.0

        let sw_b = app.screen().layout("id:sw").unwrap().unwrap().bounds;
        assert!(
            (sw_b.size.width.0 - expected_w).abs() < 0.5,
            "Switch width should fill {expected_w}, got {}",
            sw_b.size.width.0
        );
        assert!(
            (sw_b.origin.x.0 - tokens::SPACE_6).abs() < 0.5,
            "Switch left edge should align at 24pt, got {}",
            sw_b.origin.x.0
        );

        let nodes = app.screen().layout_nodes();
        let track_node = nodes
            .iter()
            .find(|n| {
                (n.bounds.size.width.0 - SWITCH_TRACK_W).abs() < 0.5
                    && (n.bounds.size.height.0 - SWITCH_TRACK_H).abs() < 0.5
            })
            .expect("Switch 86x38 outer track missing");
        let frame_node = nodes
            .iter()
            .find(|n| {
                n.parent == track_node.id
                    && (n.bounds.size.width.0 - SWITCH_TRACK_W).abs() < 0.5
                    && (n.bounds.size.height.0 - SWITCH_FRAME_H).abs() < 0.5
            })
            .expect("Switch 86x34 bordered frame missing");
        let _cavity_node = nodes
            .iter()
            .find(|n| {
                n.parent == frame_node.id
                    && (n.bounds.size.width.0 - SWITCH_CAVITY_W).abs() < 0.5
                    && (n.bounds.size.height.0 - SWITCH_CAVITY_H).abs() < 0.5
            })
            .expect("Switch 80x28 inner cavity missing");
        let thumb_node = nodes
            .iter()
            .find(|n| {
                n.parent == track_node.id
                    && (n.bounds.size.width.0 - SWITCH_THUMB_W).abs() < 0.5
                    && (n.bounds.size.height.0 - SWITCH_TRACK_H).abs() < 0.5
            })
            .expect("Switch 20x38 thumb missing");
        assert!(
            (thumb_node.bounds.origin.x.0 - track_node.bounds.origin.x.0).abs() < 0.5,
            "Thumb layout left {} should align with track.x ({})",
            thumb_node.bounds.origin.x.0,
            track_node.bounds.origin.x.0
        );
        assert!(
            (thumb_node.bounds.origin.y.0 - track_node.bounds.origin.y.0).abs() < 0.5,
            "Thumb layout top {} should align with track.y ({})",
            thumb_node.bounds.origin.y.0,
            track_node.bounds.origin.y.0
        );

        // Toggle switch on and verify state updates cleanly.
        app.press("role:switch[Wi-Fi]").unwrap();
        app.wait_for("text:On").unwrap();

        let sl_b = app.screen().layout("id:sl").unwrap().unwrap().bounds;
        assert!(
            (sl_b.size.width.0 - expected_w).abs() < 0.5,
            "Slider width should fill {expected_w}, got {}",
            sl_b.size.width.0
        );
        let sl_lbl_b = app.screen().layout("text:Volume").unwrap().unwrap().bounds;
        let sl_val_b = app.screen().layout("text:42").unwrap().unwrap().bounds;
        assert!(
            (sl_lbl_b.origin.x.0 - tokens::SPACE_6).abs() < 0.5,
            "Slider label left edge {} != 24.0",
            sl_lbl_b.origin.x.0
        );
        assert!(
            (sl_val_b.origin.y.0 - sl_lbl_b.origin.y.0).abs() < 4.0,
            "Slider value readout should sit on the title row"
        );
        assert!(
            (sl_val_b.origin.x.0 + sl_val_b.size.width.0 - (tokens::SPACE_6 + expected_w)).abs()
                < 1.5,
            "Slider value readout right edge should align with container right"
        );

        let rt_lbl_b = app.screen().layout("id:rt-label").unwrap().unwrap().bounds;
        let star1_b = app
            .screen()
            .layout("label:1 of 5 stars")
            .unwrap()
            .unwrap()
            .bounds;
        assert!(
            (star1_b.origin.x.0 - rt_lbl_b.origin.x.0).abs() < 0.5,
            "Rating first star container left {} != label left {}",
            star1_b.origin.x.0,
            rt_lbl_b.origin.x.0
        );
    }

    #[component]
    fn XamlCalibrationHarness() -> impl IntoElement {
        crate::init();
        let half_val = signal(3.5_f64);
        let sw_checked = signal(false);
        view()
            .w_full()
            .h_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(text(move || format!("half={:.1}", half_val.get())))
            .child(text(move || format!("hdr_sw={}", sw_checked.get())))
            .child(
                switch()
                    .header("Cellular Data")
                    .on_label("Enabled")
                    .off_label("Disabled")
                    .checked(move || Some(sw_checked.get()))
                    .on_change(move |v: &bool| sw_checked.set(*v)),
            )
            .child(
                switch()
                    .header("Locked Toggle")
                    .disabled(true)
                    .default_checked(true),
            )
            .child(
                rating()
                    .allow_half_item(true)
                    .value(move || Some(half_val.get()))
                    .show_value(true)
                    .on_change(move |v: &f64| half_val.set(*v)),
            )
    }

    #[test]
    fn switch_header_and_rating_half_item_match_wptoolkit_xaml() {
        assert!((star_fill_ratio(3.5, 1) - 1.0).abs() < 1e-6);
        assert!((star_fill_ratio(3.5, 4) - 0.5).abs() < 1e-6);
        assert!((star_fill_ratio(3.5, 5) - 0.0).abs() < 1e-6);
        assert!((quantize_rating(0.62, 5, true) - 3.5).abs() < 1e-6);
        assert!((quantize_rating(0.62, 5, false) - 4.0).abs() < 1e-6);

        let mut config = EngineConfig {
            viewport: Viewport::new(px(412.0), px(800.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<XamlCalibrationHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        app.wait_for("text:Cellular Data").unwrap();
        app.wait_for("text:Disabled").unwrap();
        app.wait_for("text:3.5 / 5").unwrap();

        // Toggle switch with custom header and labels
        app.press("role:switch[Cellular Data]").unwrap();
        app.wait_for("text:hdr_sw=true").unwrap();
        app.wait_for("text:Enabled").unwrap();

        // Disabled switch refuses presses and stays On
        assert!(
            app.press("role:switch[Locked Toggle]").is_err(),
            "disabled switch should reject press"
        );
        app.wait_for("text:On").unwrap();

        // Rating with allow_half_item: starting at 3.5, pressing 5th star cycles 5.0 -> 4.5 -> 0.0
        app.press("label:5 of 5 stars").unwrap();
        app.wait_for("text:half=5.0").unwrap();
        app.press("label:5 of 5 stars").unwrap();
        app.wait_for("text:half=4.5").unwrap();
        app.press("label:5 of 5 stars").unwrap();
        app.wait_for("text:half=0.0").unwrap();
    }
}
