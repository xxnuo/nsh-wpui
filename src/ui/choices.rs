//! Windows Phone (Metro) choice controls: [`Checkbox`], [`Switch`]
//! ([`ToggleSwitch`]), [`RadioGroup`], [`Radio`] ([`RadioGroupItem`]),
//! [`Slider`], [`Rating`], and [`ColorPicker`].

use std::rc::Rc;

use nsh_base::{
    checkbox as base_checkbox, radio as base_radio, radio_group as base_radio_group,
    slider as base_slider, switch as base_switch,
};
use nsh_core::{
    element::layout_rtl,
    geometry::Axis,
    keymap::When,
    prelude::*,
};

use crate::{
    foundation::{
        icons::{IconName, icon},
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
/// `contrast_bg` fill and [`IconName::Check`] mark when checked, and a `44pt`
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
            state.set(*next);
            cx.emit(CheckedEvent::Change(*next));
        })
        .flex_row()
        .self_start()
        .items_center()
        .gap(px(tokens::SPACE_3))
        .min_h(px(tokens::TOUCH_TARGET))
        .cursor(Cursor::Pointer)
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
                        } else if indeterminate.get() {
                            t.accent()
                        } else if checked() {
                            t.contrast_bg()
                        } else {
                            t.control_border()
                        }
                    })
                    .bg(move || {
                        if disabled.get() {
                            AdaptiveColor::TRANSPARENT
                        } else if indeterminate.get() {
                            t.accent()
                        } else if checked() {
                            t.contrast_bg()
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
                            t.contrast_fg()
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

const SWITCH_TRACK_W: f32 = 76.0;
const SWITCH_TRACK_H: f32 = 30.0;
const SWITCH_THUMB_W: f32 = 14.0;
const SWITCH_THUMB_H: f32 = 30.0;
const SWITCH_TRAVEL: f32 = SWITCH_TRACK_W - SWITCH_THUMB_W;

/// Props for [`Switch`] (`ToggleSwitch`).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    /// Optional header / setting title displayed above or beside the switch.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Controlled checked state (`true` = On, `false` = Off).
    pub checked: Prop<Option<bool>>,
    /// Initial checked state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// Disables toggling and dims the control.
    #[prop(default)]
    pub disabled: Prop<bool>,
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

/// Authentic Windows Phone `TapSlideToggle` (`ToggleSwitch`): `76x30` `2px`
/// border track, accent fill when checked, sliding `14x30` rectangular thumb,
/// and `"On"` / `"Off"` state label.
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

    if let Some(f) = field_cx {
        f.register_activate(move || {
            if !untracked(|| disabled.get()) {
                let next = !state.get_untracked();
                state.set(next);
                cx.emit(CheckedEvent::Change(next));
            }
        });
    }

    let toggle = base_switch()
        .checked(checked)
        .disabled(move || disabled.get())
        .accessibility_label(move || {
            fallback_label().or_else(|| Some(props.label.get()).filter(|s| !s.is_empty()))
        })
        .accessibility_described_by(move || field_cx.and_then(|f| f.described_by.get()))
        .on_change(move |next: &bool| {
            state.set(*next);
            cx.emit(CheckedEvent::Change(*next));
        })
        .flex_row_reverse()
        .items_center()
        .justify_between()
        .w_full()
        .max_w(px(320.0))
        .min_h(px(tokens::TOUCH_TARGET))
        .gap(px(tokens::SPACE_3))
        .cursor(Cursor::Pointer)
        .track_style(move |s| {
            motion::transition_colors(
                s.relative()
                    .w(px(SWITCH_TRACK_W))
                    .h(px(SWITCH_TRACK_H))
                    .flex_shrink_0()
                    .justify_center()
                    .rounded(px(tokens::RADIUS))
                    .border(px(tokens::BORDER))
                    .border_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else {
                            t.control_border()
                        }
                    })
                    .p(px(2.0))
                    .bg(move || {
                        if disabled.get() {
                            AdaptiveColor::TRANSPARENT
                        } else if checked() {
                            t.accent()
                        } else {
                            t.background()
                        }
                    }),
            )
        })
        .thumb_style(move |s| {
            motion::transition_all(
                s.absolute()
                    .top(px(-tokens::BORDER))
                    .left(px(-tokens::BORDER))
                    .w(px(SWITCH_THUMB_W))
                    .h(px(SWITCH_THUMB_H))
                    .rounded(px(tokens::RADIUS))
                    .border(px(tokens::BORDER))
                    .border_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else {
                            t.background()
                        }
                    })
                    .bg(move || {
                        if disabled.get() {
                            t.disabled()
                        } else {
                            t.contrast_bg()
                        }
                    })
                    .translate_x(move || px(if checked() { SWITCH_TRAVEL } else { 0.0 })),
            )
        })
        .child(when(props.show_state_label, move || {
            text(move || {
                if checked() {
                    props.on_label.get()
                } else {
                    props.off_label.get()
                }
            })
            .font_family(tokens::font_body())
            .text_size(px(tokens::TYPE_SUBTITLE))
            .line_height(px(24.0))
            .text_color(move || {
                if disabled.get() {
                    t.disabled()
                } else {
                    t.foreground()
                }
            })
        }));

    view()
        .w_full()
        .max_w(px(320.0))
        .flex_col()
        .gap(px(tokens::SPACE_1))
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
                            t.subtle()
                        }
                    })
            },
        ))
        .child(toggle)
}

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
        .self_start()
        .items_center()
        .gap(px(tokens::SPACE_3))
        .min_h(px(tokens::TOUCH_TARGET))
        .cursor(Cursor::Pointer)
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

    let slider_el = base_slider()
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_3))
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
            cx.emit(SliderEvent::ChangeEnd(*next));
        })
        .track_style(|s| {
            s.flex_1()
                .h(px(tokens::TOUCH_TARGET))
                .justify_center()
                .px(px(SLIDER_THUMB_W / 2.0))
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
        })
        .child(when(props.show_value, move || {
            text(move || slider_value_text(value.get()))
                .min_w(px(48.0))
                .text_right()
                .tabular_nums()
                .text_size(px(tokens::TYPE_BODY))
                .text_color(move || {
                    if disabled.get() {
                        t.disabled()
                    } else {
                        t.foreground()
                    }
                })
        }));

    view()
        .w_full()
        .max_w(px(320.0))
        .flex_col()
        .gap(px(tokens::SPACE_1))
        .child(when(
            move || !props.label.get().is_empty(),
            move || {
                text(move || props.label.get())
                    .font_family(tokens::font_body())
                    .text_size(px(tokens::TYPE_BODY))
                    .text_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else {
                            t.subtle()
                        }
                    })
            },
        ))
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
    /// Read-only display mode (disables interactive clicks and hover preview).
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Disables interaction and dims the stars.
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

/// Windows Phone Store / Marketplace 5-star rating control (interactive or
/// read-only, controlled or uncontrolled).
#[component]
pub fn Rating(props: RatingProps, cx: Scope<RatingEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let state = Controllable::new(props.value, props.default_value.get_untracked());
    let hovered_star = signal(None::<u32>);
    let focused = signal(false);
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
                    let cur = state.get_untracked().round();
                    set_rating((cur + delta).clamp(0.0, max_stars() as f64));
                },
            );
        }
    });

    let label = spoken_label(props.accessibility_label);

    view()
        .role(AccessibilityRole::Adjustable)
        .focusable(interactive)
        .disabled(move || disabled.get())
        .optional_label(move || label().or_else(|| Some(SharedString::from("Rating"))))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .flex_row()
        .items_center()
        .min_h(px(tokens::TOUCH_TARGET))
        .gap(px(tokens::SPACE_1))
        .on_mouse_leave(move |_: &MouseEvent| hovered_star.set(None))
        .child(dynamic(move || {
            let count = max_stars();
            let sz = star_size(props.size.get());
            view()
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_1))
                .children((1..=count).map(move |idx| {
                    let is_hovered = move || hovered_star.get().is_some_and(|h| idx <= h);
                    let is_filled = move || {
                        if let Some(h) = hovered_star.get() {
                            idx <= h
                        } else {
                            (idx as f64) <= state.get() + 0.25
                        }
                    };
                    motion::transition_colors(
                        view()
                            .role(AccessibilityRole::Button)
                            .focusable(false)
                            .label(format!("{idx} of {count} stars"))
                            .min_w(px(sz + 8.0))
                            .min_h(px(tokens::TOUCH_TARGET))
                            .items_center()
                            .justify_center()
                            .cursor(if interactive() {
                                Cursor::Pointer
                            } else {
                                Cursor::Default
                            })
                            .on_mouse_enter(move |_: &MouseEvent| {
                                if interactive() {
                                    hovered_star.set(Some(idx));
                                }
                            })
                            .on_press(move || {
                                if interactive() {
                                    let next = if (state.get_untracked() - idx as f64).abs() < 0.01 {
                                        0.0
                                    } else {
                                        idx as f64
                                    };
                                    set_rating(next);
                                }
                            }),
                    )
                    .child(
                        icon(IconName::Star)
                            .size(px(sz))
                            .text_color(move || {
                                if disabled.get() {
                                    t.disabled()
                                } else if is_hovered() {
                                    t.accent_light()
                                } else if is_filled() {
                                    t.accent()
                                } else {
                                    t.dim()
                                }
                            }),
                    )
                }))
                .into_element()
        }))
        .child(when(props.show_value, move || {
            text(move || format!("{:.1} / {}", state.get(), max_stars()))
                .tabular_nums()
                .ps(px(tokens::SPACE_2))
                .text_size(px(tokens::TYPE_BODY))
                .text_color(move || {
                    if disabled.get() {
                        t.disabled()
                    } else {
                        t.subtle()
                    }
                })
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
                            .disabled(move || disabled.get())
                            .label(preset.name())
                            .w(px(40.0))
                            .h(px(40.0))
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
                            .cursor(Cursor::Pointer)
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
