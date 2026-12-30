//! Extended Windows Phone controls ported directly from the original Visual Studio
//! library source repositories (`thirdparty/WindowsPhoneToolkit` & `thirdparty/Coding4FunToolkit`):
//!
//! - **WPToolkit (`Microsoft.Phone.Controls.Toolkit`)**: [`LoopingSelector`],
//!   [`RecurringDaysPicker`] (+ [`summarize_days_of_week`]), [`SpeechTextBox`],
//!   [`RelativeTimeText`] (+ [`format_wp_relative_time`]), and [`WpDateTimeText`]
//!   (+ [`format_wp_hourly_time`], [`format_wp_daily_time`],
//!   [`format_wp_listview_time`], [`format_wp_thread_time`], [`format_wp_full_time`]).
//! - **Coding4Fun Toolkit (`Coding4Fun.Toolkit.Controls`)**: [`ColorHexagonPicker`],
//!   [`ColorSlider`], [`ColorSpectrumPicker`], [`ChatBubble`], [`ChatBubbleTextBox`],
//!   [`SuperSlider`], [`ImageTile`], [`OpacityToggleButton`], [`RectangularButton`],
//!   [`AppBarPrompt`], [`MessagePrompt`], [`PasswordInputPrompt`], [`ToastPrompt`],
//!   [`ProgressOverlay`], [`MetroFlow`], [`TileNotification`], [`MemoryCounter`],
//!   and [`LockScreenPreview`].

use chrono::{DateTime, Datelike, Timelike, Utc};
use nsh_core::{
    KeyEvent, PointerEvents, TouchEvent, TouchPhase, TransformKind,
    canvas::CanvasGradient as Gradient,
    element::{ImageSrc, Painter, canvas, overlay},
    geometry::{Axis, Bounds, Percentage, point},
    prelude::*,
};

use crate::{
    foundation::{
        drag_scroll::{claim_pointer, release_pointer, wp_scroll},
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        interaction::{
            attach_drum_gestures, attach_wheel_step, ime_bottom_inset, safe_left, safe_right,
            touch_hit_slop,
        },
        motion::{
            WpPresence, press_tilt, transition_colors, trigger_wp_layout_spring,
            wp_perspective_stage,
        },
        typography,
    },
    theme::{
        Theme, ThemeMode, WpAccent, WpThemeHandle, on_accent_for, scoped_theme, swatch_from_hsv,
    },
    tokens,
    ui::{
        feedback::performance_progress_bar,
        fields::{AutoComplete, SelectItem, field, input, password_box},
        shells::{app_bar_button, application_bar},
        toolkit::round_button,
    },
};

fn resolve_accent_bg(t: WpThemeHandle, accent: Option<WpAccent>) -> AdaptiveColor {
    match accent {
        Some(a) => {
            let h = Theme::dark(a).accent;
            AdaptiveColor::new(h, h)
        }
        None => t.accent(),
    }
}

fn resolve_accent_fg(t: WpThemeHandle, accent: Option<WpAccent>) -> AdaptiveColor {
    match accent {
        Some(a) => {
            let h = Theme::dark(a).on_accent;
            AdaptiveColor::new(h, h)
        }
        None => t.on_accent(),
    }
}

type CanvasColor = nsh_core::color::Hsla;

fn resolve_canvas_color(t: WpThemeHandle, ac: AdaptiveColor) -> CanvasColor {
    if t.mode() == ThemeMode::Dark {
        ac.dark
    } else {
        ac.light
    }
}

// ============================================================================
// LoopingSelector (WPToolkit Primitives/LoopingSelector.cs + Generic.xaml)
// ============================================================================

/// Props of [`LoopingSelector`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LoopingSelectorProps {
    /// Cyclic items spun through the vertical looping drum.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// Controlled selected item value.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected item value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Square tile side length in points (default `96.0`).
    #[prop(default = 96.0)]
    pub item_size: Prop<f32>,
    /// Vertical gap in points between stacked drum tiles (default `6.0`, matching `Generic.xaml`).
    #[prop(default = 6.0)]
    pub item_margin: Prop<f32>,
    /// Controlled expanded drum state.
    pub expanded: Prop<Option<bool>>,
    /// Initial expanded state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_expanded: Prop<bool>,
}

/// Events emitted by [`LoopingSelector`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoopingSelectorEvent {
    /// Selected item value changed.
    #[args(value)]
    Change(SharedString),
    /// Drum expanded or collapsed.
    #[args(expanded)]
    ExpandedChange(bool),
}

/// Windows Phone Toolkit `LoopingSelector`
/// (`Microsoft.Phone.Controls.Primitives.LoopingSelector`): infinite vertical
/// square-tile drum wheel supporting tap-to-expand, tap-to-pick, and vertical
/// mouse/touch drag spinning.
#[component]
pub fn LoopingSelector(
    props: LoopingSelectorProps,
    cx: Scope<LoopingSelectorEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_val = signal(props.default_value.get_untracked());
    let own_expanded = signal(props.default_expanded.get_untracked());

    let is_expanded = computed(move || {
        props
            .expanded
            .get()
            .unwrap_or_else(|| own_expanded.get())
    });

    let active_index = computed(move || {
        let items = props.items.get();
        if items.is_empty() {
            return 0usize;
        }
        let cur = props.value.get().or_else(|| own_val.get());
        cur.and_then(|v| items.iter().position(|it| it.value == v))
            .unwrap_or(0)
    });

    let set_expanded = move |next: bool| {
        if is_expanded.get_untracked() == next {
            return;
        }
        trigger_wp_layout_spring();
        if props.expanded.get_untracked().is_none() {
            own_expanded.set(next);
        }
        cx.emit(LoopingSelectorEvent::ExpandedChange(next));
    };

    let select_index = move |idx: usize| {
        let items = props.items.get_untracked();
        if items.is_empty() {
            return;
        }
        let wrapped = idx % items.len();
        let next_val = items[wrapped].value.clone();
        if props.value.get_untracked().is_none() {
            own_val.set(Some(next_val.clone()));
        }
        play_sound(WpSound::Tap);
        trigger_haptic(WpHaptic::Selection);
        cx.emit(LoopingSelectorEvent::Change(next_val));
    };

    attach_drum_gestures(
        view()
            .focusable(true)
            .flex_col()
            .items_center()
            .gap(move || px(props.item_margin.get().max(2.0)))
            .on_key_down(move |ev: &KeyEvent| match ev.key.as_str() {
                "Enter" | " " => set_expanded(!is_expanded.get_untracked()),
                "Escape" => set_expanded(false),
                _ => {}
            }),
        36.0,
        move |delta| {
            let items_len = props.items.with_untracked(Vec::len);
            if items_len <= 1 {
                return;
            }
            if !is_expanded.get_untracked() {
                set_expanded(true);
            }
            let cur = active_index.get_untracked() as isize;
            let next = (cur + delta as isize).rem_euclid(items_len as isize) as usize;
            select_index(next);
        },
    )
        .child(dynamic(move || {
            let items = props.items.get();
            let side = props.item_size.get().max(56.0);
            if items.is_empty() {
                return view()
                    .size(px(side))
                    .border_2()
                    .border_color(move || t.border())
                    .items_center()
                    .justify_center()
                    .child(typography::caption(text("—")).text_color(move || t.subtle()))
                    .into_element();
            }
            let n = items.len() as isize;
            let cur = active_index.get() as isize;
            let offsets: &[isize] = if is_expanded.get() {
                &[-2, -1, 0, 1, 2]
            } else {
                &[0]
            };

            let mut col = view()
                .flex_col()
                .items_center()
                .gap(px(props.item_margin.get().max(2.0)));
            for &off in offsets {
                let idx = (cur + off).rem_euclid(n) as usize;
                let item = &items[idx];
                let lbl = item.label.clone();
                let is_center = off == 0;
                let alpha = match off.abs() {
                    0 => 1.0_f32,
                    1 => 0.85_f32,
                    _ => 0.55_f32,
                };
                col = col.child(
                    transition_colors(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(lbl.clone())
                            .focusable(true)
                            .cursor_pointer()
                            .size(px(side))
                            .opacity(alpha)
                            .border_2()
                            .border_color(move || {
                                if is_center {
                                    t.accent()
                                } else {
                                    t.control_border()
                                }
                            })
                            .bg(move || {
                                if is_center {
                                    t.accent()
                                } else {
                                    t.surface()
                                }
                            })
                            .p(px(tokens::SPACE_2))
                            .items_center()
                            .justify_center()
                            .active(|s| press_tilt(s, || false))
                            .on_press(move || {
                                if is_center {
                                    set_expanded(!is_expanded.get_untracked());
                                } else {
                                    select_index(idx);
                                }
                            }),
                    )
                    .child(
                        typography::title(text(lbl))
                            .tabular_nums()
                            .number_of_lines(1)
                            .text_color(move || {
                                if is_center {
                                    t.on_accent()
                                } else {
                                    t.foreground()
                                }
                            }),
                    ),
                );
            }
            col.into_element()
        }))
}

// ============================================================================
// RecurringDaysPicker (WPToolkit DateTimePickers/RecurringDaysPicker.cs)
// ============================================================================

const WEEK_DAYS: [(&str, &str); 7] = [
    ("Sunday", "Sun"),
    ("Monday", "Mon"),
    ("Tuesday", "Tue"),
    ("Wednesday", "Wed"),
    ("Thursday", "Thu"),
    ("Friday", "Fri"),
    ("Saturday", "Sat"),
];

/// Summarizes selected days of the week using Microsoft `RecurringDaysPicker.cs`'s
/// exact `SummarizeDaysOfWeek` rules (`"only once"`, `"every day"`, `"weekdays"`,
/// `"weekends"`, or 3-letter names joined by `", "`).
pub fn summarize_days_of_week(days: &[SharedString]) -> SharedString {
    if days.is_empty() {
        return crate::wp_text("only_once");
    }
    let mut flags = [false; 7];
    for d in days {
        let lower = d.to_lowercase();
        for (i, (full, short)) in WEEK_DAYS.iter().enumerate() {
            if lower == full.to_lowercase() || lower == short.to_lowercase() {
                flags[i] = true;
            }
        }
    }
    let count = flags.iter().filter(|&&b| b).count();
    if count == 0 {
        return crate::wp_text("only_once");
    }
    if count == 7 {
        return crate::wp_text("every_day");
    }
    let weekdays_only = flags[1] && flags[2] && flags[3] && flags[4] && flags[5] && !flags[0] && !flags[6];
    if weekdays_only {
        return crate::wp_text("weekdays");
    }
    let weekends_only = flags[0] && flags[6] && count == 2;
    if weekends_only {
        return crate::wp_text("weekends");
    }
    let wds = [
        chrono::Weekday::Sun,
        chrono::Weekday::Mon,
        chrono::Weekday::Tue,
        chrono::Weekday::Wed,
        chrono::Weekday::Thu,
        chrono::Weekday::Fri,
        chrono::Weekday::Sat,
    ];
    let parts: Vec<&str> = wds
        .iter()
        .enumerate()
        .filter(|(i, _)| flags[*i])
        .map(|(_, wd)| crate::format_weekday_short(*wd))
        .collect();
    let sep = if crate::is_chinese() { "、" } else { ", " };
    parts.join(sep).into()
}

/// Props of [`RecurringDaysPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RecurringDaysPickerProps {
    /// Optional field label above the summary picker box (defaults to `"repeats"`).
    pub label: Prop<Option<SharedString>>,
    /// Controlled list of selected day names (e.g. `["Monday", "Wednesday", "Friday"]`).
    pub selected_days: Prop<Option<Vec<SharedString>>>,
    /// Initial selected day names when uncontrolled.
    #[prop(default)]
    pub default_selected_days: Prop<Vec<SharedString>>,
    /// Disables opening the picker when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`RecurringDaysPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RecurringDaysPickerEvent {
    /// Selected days of the week changed.
    #[args(days)]
    Change(Vec<SharedString>),
}

/// Windows Phone Toolkit `RecurringDaysPicker`
/// (`Microsoft.Phone.Controls.RecurringDaysPicker`): Alarms-style day-of-week
/// recurrence picker summarizing selections as `"only once"`, `"weekdays"`,
/// `"weekends"`, `"every day"`, or `"Mon, Wed, Fri"`.
#[component]
pub fn RecurringDaysPicker(
    props: RecurringDaysPickerProps,
    cx: Scope<RecurringDaysPickerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_days = signal(props.default_selected_days.get_untracked());
    let draft = signal(Vec::<SharedString>::new());
    let open = signal(false);

    let cur_days = computed(move || {
        props
            .selected_days
            .get()
            .unwrap_or_else(|| own_days.get())
    });
    let is_disabled = move || props.disabled.get();

    let presence = WpPresence::new(move || open.get(), 260.0, 160.0);
    let rotate_y = presence.progress.interpolate(&[0.0, 1.0], &[-24.0, 0.0]);

    view()
        .w_full()
        .flex_col()
        .gap(px(4.0))
        .child(
            typography::caption(text(move || {
                props
                    .label
                    .get()
                    .unwrap_or_else(|| crate::wp_text("repeats"))
            }))
            .text_color(move || t.subtle()),
        )
        .child(
            transition_colors(
                view()
                    .role(AccessibilityRole::Button)
                    .label(move || {
                        props
                            .label
                            .get()
                            .unwrap_or_else(|| crate::wp_text("repeats"))
                    })
                    .focusable(move || !is_disabled())
                    .disabled(is_disabled)
                    .cursor_pointer()
                    .w_full()
                    .min_h(px(tokens::TOUCH_TARGET))
                    .px(px(tokens::SPACE_3))
                    .border_2()
                    .border_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else {
                            t.control_border()
                        }
                    })
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .hover(|s| s.border_color(move || t.accent()))
                    .active(move |s| press_tilt(s, is_disabled))
                    .on_press(move || {
                        if !is_disabled() {
                            draft.set(cur_days.get_untracked());
                            open.set(true);
                        }
                    }),
            )
            .child(
                typography::subtitle(text(move || summarize_days_of_week(&cur_days.get())))
                    .text_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else {
                            t.foreground()
                        }
                    }),
            )
            .child(
                icon(IconName::Calendar)
                    .size(px(18.0))
                    .text_color(move || t.subtle()),
            ),
        )
        .child(when(
            move || presence.mounted.get(),
            move || {
                overlay()
                    .absolute()
                    .inset_0()
                    .pointer_events(move || presence.pointer_events())
                    .on_cancel(move || {
                        if !presence.closing.get_untracked() {
                            open.set(false);
                        }
                    })
                    .child(
                        wp_perspective_stage(
                            view()
                                .w_full()
                                .h_full()
                                .pointer_events(move || presence.pointer_events()),
                        )
                        .child(
                            view()
                                .size_full()
                                .origin_left()
                                .bg(move || t.background())
                                .pt(move || px(safe_area().top.0))
                                .pb(move || px(safe_area().bottom.0))
                                .pl(move || safe_left(0.0))
                                .pr(move || safe_right(0.0))
                                .flex_col()
                                .bind_opacity(&presence.progress)
                                .bind_transform(TransformKind::RotateY, &rotate_y)
                        .child(
                            view()
                                .w_full()
                                .px(px(tokens::SPACE_6))
                                .pt(px(tokens::SPACE_6))
                                .pb(px(tokens::SPACE_3))
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    typography::kicker(text("RECURRING DAYS"))
                                        .text_color(move || t.foreground()),
                                )
                                .child(
                                    typography::subheader(text(move || {
                                        summarize_days_of_week(&draft.get())
                                    }))
                                    .text_color(move || t.accent()),
                                ),
                        )
                        .child(
                            wp_scroll().flex_1().min_h(px(0.0)).w_full().child(
                                view()
                                    .w_full()
                                    .px(px(tokens::SPACE_6))
                                    .pb(px(tokens::SPACE_6))
                                    .flex_col()
                                    .gap(px(tokens::SPACE_1))
                                    .children(WEEK_DAYS.iter().enumerate().map(|(day_idx, (full, _))| {
                                        let day_name = SharedString::from(*full);
                                        let day_cmp = day_name.clone();
                                        let day_click = day_name.clone();
                                        let is_sel = computed(move || {
                                            draft.with(|list| {
                                                list.iter()
                                                    .any(|d| d.eq_ignore_ascii_case(&day_cmp))
                                            })
                                        });
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(move || SharedString::from(crate::format_weekday_full(day_idx)))
                                                .focusable(true)
                                                .cursor_pointer()
                                                .w_full()
                                                .min_h(px(tokens::TOUCH_TARGET))
                                                .py(px(tokens::SPACE_2))
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .hover(|s| {
                                                    s.bg(move || t.foreground().opacity(0.07))
                                                })
                                                .on_press(move || {
                                                    play_sound(WpSound::Tap);
                                                    draft.update(|list| {
                                                        if let Some(pos) = list.iter().position(
                                                            |d| {
                                                                d.eq_ignore_ascii_case(&day_click)
                                                            },
                                                        ) {
                                                            list.remove(pos);
                                                        } else {
                                                            list.push(day_click.clone());
                                                        }
                                                    });
                                                }),
                                        )
                                        .child(
                                            view()
                                                .size(px(26.0))
                                                .border_2()
                                                .border_color(move || {
                                                    if is_sel.get() {
                                                        t.accent()
                                                    } else {
                                                        t.control_border()
                                                    }
                                                })
                                                .bg(move || {
                                                    if is_sel.get() {
                                                        t.accent()
                                                    } else {
                                                        AdaptiveColor::TRANSPARENT
                                                    }
                                                })
                                                .items_center()
                                                .justify_center()
                                                .child(when(
                                                    move || is_sel.get(),
                                                    move || {
                                                        icon(IconName::Check)
                                                            .size(px(14.0))
                                                            .text_color(move || t.on_accent())
                                                    },
                                                )),
                                        )
                                        .child(typography::title(text(move || crate::format_weekday_full(day_idx))).text_color(
                                            move || {
                                                if is_sel.get() {
                                                    t.accent()
                                                } else {
                                                    t.foreground()
                                                }
                                            },
                                        ))
                                    })),
                            ),
                        )
                        .child(
                            application_bar()
                                .child(
                                    app_bar_button()
                                        .label(move || crate::wp_text("done"))
                                        .icon(IconName::Check)
                                        .on_press(move || {
                                            let next = draft.get_untracked();
                                            if props.selected_days.get_untracked().is_none() {
                                                own_days.set(next.clone());
                                            }
                                            cx.emit(RecurringDaysPickerEvent::Change(next));
                                            open.set(false);
                                        }),
                                )
                                .child(
                                    app_bar_button()
                                        .label(move || crate::wp_text("cancel"))
                                        .icon(IconName::Close)
                                        .on_press(move || open.set(false)),
                                ),
                        ),
                        ),
                    )
            },
        ))
}

// ============================================================================
// SpeechTextBox (WPToolkit WP8/SpeechTextBox/SpeechTextBox.cs)
// ============================================================================

/// Props of [`SpeechTextBox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpeechTextBoxProps {
    /// Controlled text value.
    pub value: Prop<Option<SharedString>>,
    /// Initial text value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Hint / watermark text shown when empty.
    pub hint: Prop<Option<SharedString>>,
    /// Optional top field label.
    pub label: Prop<Option<SharedString>>,
    /// Controlled active speech listening state.
    pub listening: Prop<Option<bool>>,
    /// Candidate phrases recognized when tapping the microphone in offline/simulated mode.
    #[prop(default)]
    pub sample_phrases: Prop<Vec<SharedString>>,
    /// Software keyboard layout hint.
    #[prop(default)]
    pub keyboard_type: Prop<KeyboardType>,
    /// Return key label hint.
    #[prop(default)]
    pub return_key_type: Prop<ReturnKeyType>,
    /// Behavior when Return is pressed.
    #[prop(default = SubmitBehavior::BlurAndSubmit)]
    pub submit_behavior: Prop<SubmitBehavior>,
    /// Platform autofill hint (`autoComplete`).
    #[prop(default)]
    pub auto_fill: Prop<AutoComplete>,
    /// Automatic capitalization mode for mobile keyboards.
    #[prop(default)]
    pub auto_capitalize: Prop<AutoCapitalize>,
    /// Enables or disables mobile keyboard autocorrection (default `true`).
    #[prop(default = true)]
    pub auto_correct: Prop<bool>,
    /// Software keyboard visual appearance.
    #[prop(default)]
    pub keyboard_appearance: Prop<KeyboardAppearance>,
    /// Focuses the field when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Disables editing and speech input when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`SpeechTextBox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpeechTextBoxEvent {
    /// Text value changed.
    #[args(value)]
    Change(SharedString),
    /// Return key submitted the text value.
    #[args(value)]
    Submit(SharedString),
    /// Speech phrase was recognized and committed into the text box.
    #[args(phrase)]
    SpeechRecognized(SharedString),
    /// Active listening state toggled.
    #[args(listening)]
    ListeningChange(bool),
}

/// Windows Phone 8 Toolkit `SpeechTextBox`
/// (`Microsoft.Phone.Controls.SpeechTextBox`): speech-enabled `PhoneTextBox`
/// with embedded microphone button and inline listening bar.
#[component]
pub fn SpeechTextBox(
    props: SpeechTextBoxProps,
    cx: Scope<SpeechTextBoxEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_val = signal(props.default_value.get_untracked());
    let own_listening = signal(false);

    let cur_val = computed(move || props.value.get().unwrap_or_else(|| own_val.get()));
    let is_listening = computed(move || {
        props
            .listening
            .get()
            .unwrap_or_else(|| own_listening.get())
    });
    let is_disabled = move || props.disabled.get();

    let set_listening = move |next: bool| {
        if props.listening.get_untracked().is_none() {
            own_listening.set(next);
        }
        cx.emit(SpeechTextBoxEvent::ListeningChange(next));
    };

    let commit_phrase = move |phrase: SharedString| {
        if props.value.get_untracked().is_none() {
            own_val.set(phrase.clone());
        }
        cx.emit(SpeechTextBoxEvent::SpeechRecognized(phrase.clone()));
        cx.emit(SpeechTextBoxEvent::Change(phrase));
        set_listening(false);
    };

    let row_el = view()
        .w_full()
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .child(
            view().flex_1().min_w(px(0.0)).child(
                input()
                    .placeholder(move || {
                        props
                            .hint
                            .get()
                            .or_else(|| Some(SharedString::from("tap mic to dictate")))
                    })
                    .value(move || Some(cur_val.get()))
                    .keyboard_type(props.keyboard_type)
                    .return_key_type(props.return_key_type)
                    .submit_behavior(props.submit_behavior)
                    .auto_fill(props.auto_fill)
                    .auto_capitalize(props.auto_capitalize)
                    .auto_correct(props.auto_correct)
                    .keyboard_appearance(props.keyboard_appearance)
                    .auto_focus(props.auto_focus)
                    .disabled(is_disabled)
                    .on_change(move |v: &SharedString| {
                        if props.value.get_untracked().is_none() {
                            own_val.set(v.clone());
                        }
                        cx.emit(SpeechTextBoxEvent::Change(v.clone()));
                    })
                    .on_submit(move |v: &SharedString| {
                        cx.emit(SpeechTextBoxEvent::Submit(v.clone()));
                    }),
            ),
        )
        .child(
            transition_colors(
                view()
                    .role(AccessibilityRole::Button)
                    .label("Voice dictation")
                    .focusable(move || !is_disabled())
                    .disabled(is_disabled)
                    .cursor_pointer()
                    .size(px(tokens::TOUCH_TARGET))
                    .border_2()
                    .border_color(move || {
                        if is_listening.get() {
                            t.accent()
                        } else {
                            t.control_border()
                        }
                    })
                    .bg(move || {
                        if is_listening.get() {
                            t.accent()
                        } else {
                            t.surface()
                        }
                    })
                    .items_center()
                    .justify_center()
                    .active(move |s| press_tilt(s, is_disabled))
                    .on_press(move || {
                        if !is_disabled() {
                            play_sound(WpSound::Tap);
                            set_listening(!is_listening.get_untracked());
                        }
                    }),
            )
            .child(
                icon(IconName::Mic)
                    .size(px(20.0))
                    .text_color(move || {
                        if is_listening.get() {
                            t.on_accent()
                        } else if is_disabled() {
                            t.disabled()
                        } else {
                            t.foreground()
                        }
                    }),
            ),
        );

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_2))
        .child(dynamic(move || match props.label.get() {
            Some(lbl) => field().label(lbl).child(row_el.clone()).into_element(),
            None => row_el.clone().into_element(),
        }))
        .child(when(
            move || is_listening.get(),
            move || {
                let mut phrases = props.sample_phrases.get();
                if phrases.is_empty() {
                    phrases = vec![
                        "Call Alex Morgan".into(),
                        "Set alarm for 7:00 AM".into(),
                        "Weather in Seattle".into(),
                    ];
                }
                view()
                    .w_full()
                    .p(px(tokens::SPACE_3))
                    .bg(move || t.chrome())
                    .border_l(px(3.0))
                    .border_color(move || t.accent())
                    .flex_col()
                    .gap(px(tokens::SPACE_2))
                    .child(
                        typography::caption(text("LISTENING... TAP RECOGNIZED PHRASE"))
                            .font_weight(FontWeight::BOLD)
                            .text_color(move || t.accent()),
                    )
                    .child(
                        view()
                            .w_full()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(tokens::SPACE_2))
                            .children(phrases.into_iter().map(move |ph| {
                                let ph_press = ph.clone();
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label(ph.clone())
                                    .focusable(true)
                                    .cursor_pointer()
                                    .px(px(tokens::SPACE_2))
                                    .py(px(4.0))
                                    .border_1()
                                    .border_color(move || t.control_border())
                                    .on_press(move || commit_phrase(ph_press.clone()))
                                    .child(
                                        typography::caption(text(ph))
                                            .text_color(move || t.foreground()),
                                    )
                            })),
                    )
            },
        ))
}

// ============================================================================
// RelativeTimeText (WPToolkit DateTimeConverters/RelativeTimeConverter.cs)
// ============================================================================

/// Formats elapsed seconds into Windows Phone Toolkit `RelativeTimeConverter`
/// lowercase conversational timestamps (e.g. `"about a minute ago"`,
/// `"23 minutes ago"`, `"yesterday"`).
pub fn format_wp_relative_time(seconds_ago: i64) -> SharedString {
    let s = seconds_ago.max(0);
    if s < 60 {
        return crate::wp_text("just_now");
    }
    let mins = s / 60;
    if mins == 1 {
        return crate::wp_text("about_minute_ago");
    }
    if mins < 60 {
        return crate::wp_text_args("minutes_ago", &[("n", &mins)]);
    }
    let hrs = mins / 60;
    if hrs == 1 {
        return crate::wp_text("about_hour_ago");
    }
    if hrs < 24 {
        return crate::wp_text_args("hours_ago", &[("n", &hrs)]);
    }
    let days = hrs / 24;
    if days == 1 {
        return crate::wp_text("yesterday");
    }
    if days < 30 {
        return crate::wp_text_args("days_ago", &[("n", &days)]);
    }
    let months = days / 30;
    if months == 1 {
        return crate::wp_text("about_month_ago");
    }
    if months < 12 {
        return crate::wp_text_args("months_ago", &[("n", &months)]);
    }
    crate::wp_text("over_year_ago")
}

/// Props of [`RelativeTimeText`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RelativeTimeTextProps {
    /// Elapsed age in seconds since the event occurred.
    #[prop(default)]
    pub seconds_ago: Prop<i64>,
    /// Renders the relative timestamp in `PhoneAccentBrush` instead of `subtle` (default `false`).
    #[prop(default)]
    pub accent: Prop<bool>,
}

/// Windows Phone Toolkit `RelativeTimeConverter` display component formatting
/// `seconds_ago` into authentic lowercase WP timestamps.
#[component]
pub fn RelativeTimeText(
    props: RelativeTimeTextProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    typography::caption(text(move || format_wp_relative_time(props.seconds_ago.get()))).text_color(
        move || {
            if props.accent.get() {
                t.accent()
            } else {
                t.subtle()
            }
        },
    )
}

// ============================================================================
// ColorHexagonPicker (Coding4Fun Colors/ColorHexagonPicker.cs + .xaml)
// ============================================================================

/// Props of [`ColorHexagonPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorHexagonPickerProps {
    /// Inner bright/pastel rings radiating outward from center white (default `2`).
    #[prop(default = 2)]
    pub color_brightness_steps: Prop<u32>,
    /// Outer saturated-to-dark rings radiating toward the hexagon edge (default `4`).
    #[prop(default = 4)]
    pub color_darkness_steps: Prop<u32>,
    /// Number of monochrome swatches in the bottom `GreyScaleBody` strip (default `12`).
    #[prop(default = 12)]
    pub grey_scale_steps: Prop<u32>,
    /// Square swatch side length in points (default `18.0`).
    #[prop(default = 18.0)]
    pub color_size: Prop<f32>,
    /// Controlled selected `#RRGGBB` hex string.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected `#RRGGBB` hex string when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
}

/// Events emitted by [`ColorHexagonPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorHexagonPickerEvent {
    /// User picked a `#RRGGBB` color cell from the hexagon or grayscale strip.
    #[args(hex)]
    Change(SharedString),
}

/// Coding4Fun Toolkit `ColorHexagonPicker`
/// (`Coding4Fun.Toolkit.Controls.ColorHexagonPicker`): centered hexagonal
/// honeycomb stack of color swatches (`2 + 4 = 6` steps = `127` color cells)
/// paired with a bottom grayscale swatch strip.
#[component]
pub fn ColorHexagonPicker(
    props: ColorHexagonPickerProps,
    cx: Scope<ColorHexagonPickerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_hex = signal(
        props
            .default_value
            .get_untracked()
            .unwrap_or_else(|| SharedString::from(WpAccent::Cyan.hex())),
    );
    let cur_hex = computed(move || props.value.get().unwrap_or_else(|| own_hex.get()));

    view()
        .w_full()
        .flex_col()
        .items_center()
        .gap(px(tokens::SPACE_3))
        .child(dynamic(move || {
            let bright = props.color_brightness_steps.get().clamp(1, 4) as i32;
            let dark = props.color_darkness_steps.get().clamp(1, 5) as i32;
            let steps = (bright + dark).clamp(2, 7);
            let cell = props.color_size.get().clamp(12.0, 28.0);
            let grey_steps = props.grey_scale_steps.get().min(16);

            let mut hex_body = view().flex_col().items_center().gap(px(2.0));
            for r in -steps..=steps {
                let q_min = (-steps).max(-r - steps);
                let q_max = steps.min(-r + steps);
                let mut row_el = view().flex_row().items_center().gap(px(2.0));
                for q in q_min..=q_max {
                    let dist = ((q.abs() + (q + r).abs() + r.abs()) / 2) as f32;
                    let (fill, hex_str) = if dist < 0.5 {
                        swatch_from_hsv(0.0, 0.0, 1.0)
                    } else {
                        let fx = q as f32 + 0.5 * r as f32;
                        let fy = 0.866_025_4 * r as f32;
                        let hue = fy.atan2(fx).to_degrees().rem_euclid(360.0);
                        let (sat, val) = if dist <= bright as f32 {
                            ((dist / bright as f32).clamp(0.18, 1.0), 1.0)
                        } else {
                            let d_frac = ((dist - bright as f32) / dark as f32).clamp(0.0, 1.0);
                            (1.0, (1.0 - d_frac * 0.72).clamp(0.22, 1.0))
                        };
                        swatch_from_hsv(hue, sat, val)
                    };
                    let hex_press = hex_str.clone();
                    let hex_cmp = hex_str.clone();
                    let is_sel = computed(move || cur_hex.get().eq_ignore_ascii_case(&hex_cmp));
                    row_el = row_el.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(format!("Color {hex_str}"))
                            .focusable(true)
                            .cursor_pointer()
                            .size(px(cell))
                            .bg(fill)
                            .border_2()
                            .border_color(move || {
                                if is_sel.get() {
                                    t.foreground()
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                            .on_press(move || {
                                if props.value.get_untracked().is_none() {
                                    own_hex.set(hex_press.clone());
                                }
                                cx.emit(ColorHexagonPickerEvent::Change(hex_press.clone()));
                            }),
                    );
                }
                hex_body = hex_body.child(row_el);
            }

            let mut wrap = view().flex_col().items_center().gap(px(tokens::SPACE_2)).child(hex_body);
            if grey_steps > 0 {
                let mut grey_row = view().flex_row().items_center().gap(px(2.0));
                for i in 0..grey_steps {
                    let frac = if grey_steps <= 1 {
                        0.0
                    } else {
                        1.0 - (i as f32 / (grey_steps - 1) as f32)
                    };
                    let (fill, hex_str) = swatch_from_hsv(0.0, 0.0, frac);
                    let hex_press = hex_str.clone();
                    let hex_cmp = hex_str.clone();
                    let is_sel = computed(move || cur_hex.get().eq_ignore_ascii_case(&hex_cmp));
                    grey_row = grey_row.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(format!("Color {hex_str}"))
                            .focusable(true)
                            .cursor_pointer()
                            .size(px(cell))
                            .bg(fill)
                            .border_2()
                            .border_color(move || {
                                if is_sel.get() {
                                    t.accent()
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                            .on_press(move || {
                                if props.value.get_untracked().is_none() {
                                    own_hex.set(hex_press.clone());
                                }
                                cx.emit(ColorHexagonPickerEvent::Change(hex_press.clone()));
                            }),
                    );
                }
                wrap = wrap.child(grey_row);
            }
            wrap
        }))
}

// ============================================================================
// ChatBubbleTextBox (Coding4Fun ChatBubble/ChatBubbleTextBox (Windows Phone).xaml)
// ============================================================================

/// Corner placement of the Windows Phone speech-bubble tail on [`ChatBubbleTextBox`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ChatBubbleDirection {
    /// Speech tail anchored at the lower-right corner (default).
    #[default]
    LowerRight,
    /// Speech tail anchored at the lower-left corner.
    LowerLeft,
    /// Speech tail anchored at the upper-right corner.
    UpperRight,
    /// Speech tail anchored at the upper-left corner.
    UpperLeft,
}

/// Props of [`ChatBubbleTextBox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChatBubbleTextBoxProps {
    /// Controlled text value.
    pub value: Prop<Option<SharedString>>,
    /// Initial text value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Watermark hint text shown when empty.
    pub hint: Prop<Option<SharedString>>,
    /// Corner placement of the speech-bubble triangle tail.
    #[prop(default)]
    pub bubble_direction: Prop<ChatBubbleDirection>,
    /// Software keyboard layout hint.
    #[prop(default)]
    pub keyboard_type: Prop<KeyboardType>,
    /// Return key label hint (defaults to `send`).
    #[prop(default = ReturnKeyType::Send)]
    pub return_key_type: Prop<ReturnKeyType>,
    /// Behavior when Return is pressed.
    #[prop(default = SubmitBehavior::BlurAndSubmit)]
    pub submit_behavior: Prop<SubmitBehavior>,
    /// Automatic capitalization mode for mobile keyboards.
    #[prop(default)]
    pub auto_capitalize: Prop<AutoCapitalize>,
    /// Enables or disables mobile keyboard autocorrection (default `true`).
    #[prop(default = true)]
    pub auto_correct: Prop<bool>,
    /// Software keyboard visual appearance.
    #[prop(default)]
    pub keyboard_appearance: Prop<KeyboardAppearance>,
    /// Focuses the field when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Disables editing when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`ChatBubbleTextBox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChatBubbleTextBoxEvent {
    /// Text value changed.
    #[args(value)]
    Change(SharedString),
    /// Return/Send key submitted the message.
    #[args(value)]
    Submit(SharedString),
}

fn render_chat_bubble_tail(
    t: WpThemeHandle,
    dir: Prop<ChatBubbleDirection>,
    upper: bool,
    fill_color_fn: impl Fn() -> AdaptiveColor + Copy + 'static,
) -> impl IntoElement {
    let align_right = move || {
        matches!(
            dir.get(),
            ChatBubbleDirection::LowerRight | ChatBubbleDirection::UpperRight
        )
    };
    view()
        .w_full()
        .px(px(12.0))
        .flex_row()
        .style_when(align_right, |s| s.justify_end())
        .style_when(move || !align_right(), |s| s.justify_start())
        .child(
            canvas(move || {
                // Exact Coding4Fun ChatBubble / ChatBubbleTextBox XAML geometry:
                // Width="18" Height="12" Margin="12,0" right-triangle path.
                let w = 18.0_f32;
                let h = 12.0_f32;
                let right = align_right();
                let fill_c = resolve_canvas_color(t, fill_color_fn());
                let mut p = Painter::new().fill_color(fill_c).begin_path();
                if upper {
                    if right {
                        // UpperRightPath: M0,1 L1,1 L1,0
                        p = p
                            .move_to(px(0.0), px(h))
                            .line_to(px(w), px(h))
                            .line_to(px(w), px(0.0));
                    } else {
                        // UpperLeftPath: M0,0 L1,1 L0,1
                        p = p
                            .move_to(px(0.0), px(0.0))
                            .line_to(px(w), px(h))
                            .line_to(px(0.0), px(h));
                    }
                } else if right {
                    // LowerRightPath: M0,0 L1,1 L1,0
                    p = p
                        .move_to(px(0.0), px(0.0))
                        .line_to(px(w), px(h))
                        .line_to(px(w), px(0.0));
                } else {
                    // LowerLeftPath: M0,0 L0,1 L1,0
                    p = p
                        .move_to(px(0.0), px(0.0))
                        .line_to(px(0.0), px(h))
                        .line_to(px(w), px(0.0));
                }
                p.close_path().fill().finish()
            })
            .w(px(18.0))
            .h(px(12.0)),
        )
}

/// Coding4Fun Toolkit `ChatBubbleTextBox`
/// (`Coding4Fun.Toolkit.Controls.ChatBubbleTextBox`): Windows Phone messaging
/// input box with integrated `18x12` triangular speech-bubble tail.
#[component]
pub fn ChatBubbleTextBox(
    props: ChatBubbleTextBoxProps,
    cx: Scope<ChatBubbleTextBoxEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_val = signal(props.default_value.get_untracked());
    let cur_val = computed(move || props.value.get().unwrap_or_else(|| own_val.get()));
    let dir = props.bubble_direction;
    let is_disabled = move || props.disabled.get();
    let tail_color = move || {
        if is_disabled() {
            t.disabled()
        } else {
            t.control_border()
        }
    };

    view()
        .w_full()
        .flex_col()
        .child(when(
            move || {
                matches!(
                    dir.get(),
                    ChatBubbleDirection::UpperLeft | ChatBubbleDirection::UpperRight
                )
            },
            move || render_chat_bubble_tail(t, dir, true, tail_color),
        ))
        .child(
            input()
                .placeholder(move || props.hint.get())
                .value(move || Some(cur_val.get()))
                .keyboard_type(props.keyboard_type)
                .return_key_type(props.return_key_type)
                .submit_behavior(props.submit_behavior)
                .auto_capitalize(props.auto_capitalize)
                .auto_correct(props.auto_correct)
                .keyboard_appearance(props.keyboard_appearance)
                .auto_focus(props.auto_focus)
                .disabled(is_disabled)
                .on_change(move |v: &SharedString| {
                    if props.value.get_untracked().is_none() {
                        own_val.set(v.clone());
                    }
                    cx.emit(ChatBubbleTextBoxEvent::Change(v.clone()));
                })
                .on_submit(move |v: &SharedString| {
                    cx.emit(ChatBubbleTextBoxEvent::Submit(v.clone()));
                }),
        )
        .child(when(
            move || {
                matches!(
                    dir.get(),
                    ChatBubbleDirection::LowerLeft | ChatBubbleDirection::LowerRight
                )
            },
            move || render_chat_bubble_tail(t, dir, false, tail_color),
        ))
}

// ============================================================================
// ChatBubble (Coding4Fun ChatBubble/ChatBubble.xaml)
// ============================================================================

/// Props of [`ChatBubble`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChatBubbleProps {
    /// Corner placement of the `18x12` speech-bubble triangle tail (default `LowerRight`).
    #[prop(default)]
    pub bubble_direction: Prop<ChatBubbleDirection>,
    /// Fills the bubble with `PhoneAccentBrush` when `true` (default `true`, matching
    /// `ChatBubble.xaml`), or `PhoneChromeBrush` when `false`.
    #[prop(default = true)]
    pub use_accent: Prop<bool>,
    /// Optional header / sender title rendered above the bubble body.
    pub title: Prop<Option<SharedString>>,
    /// Optional primary message text rendered inside the speech bubble.
    pub text: Prop<Option<SharedString>>,
    /// Renders the bubble in `PhoneDisabledBrush` when `true` (default `false`).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional custom child content rendered inside the speech bubble.
    pub children: Prop<Children>,
}

/// Coding4Fun Toolkit `ChatBubble` (`Coding4Fun.Toolkit.Controls.ChatBubble`):
/// standalone Metro speech-bubble container supporting all four
/// [`ChatBubbleDirection`] tail placements, accent vs chrome fills, title/body
/// copy, and arbitrary custom children.
#[component]
pub fn ChatBubble(props: ChatBubbleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let dir = props.bubble_direction;
    let fill_col = move || {
        if props.disabled.get() {
            t.disabled()
        } else if props.use_accent.get() {
            t.accent()
        } else {
            t.chrome()
        }
    };
    let fg_col = move || {
        if props.disabled.get() {
            t.background()
        } else if props.use_accent.get() {
            t.on_accent()
        } else {
            t.foreground()
        }
    };

    view()
        .w_full()
        .flex_col()
        .child(when(
            move || {
                matches!(
                    dir.get(),
                    ChatBubbleDirection::UpperLeft | ChatBubbleDirection::UpperRight
                )
            },
            move || render_chat_bubble_tail(t, dir, true, fill_col),
        ))
        .child(
            view()
                .w_full()
                .bg(fill_col)
                .border_2()
                .border_color(fill_col)
                .px(px(tokens::SPACE_3))
                .py(px(tokens::SPACE_2))
                .flex_col()
                .gap(px(4.0))
                .child(dynamic(move || {
                    props.title.get().map(|ttl| {
                        typography::caption(text(ttl))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg_col)
                            .into_element()
                    })
                }))
                .child(dynamic(move || {
                    props.text.get().map(|body_txt| {
                        typography::body(text(body_txt))
                            .text_color(fg_col)
                            .into_element()
                    })
                }))
                .child(props.children),
        )
        .child(when(
            move || {
                matches!(
                    dir.get(),
                    ChatBubbleDirection::LowerLeft | ChatBubbleDirection::LowerRight
                )
            },
            move || render_chat_bubble_tail(t, dir, false, fill_col),
        ))
}

// ============================================================================
// AppBarPrompt (Coding4Fun Prompts/AppBarPrompt (Windows Phone).xaml)
// ============================================================================

/// Action row inside [`AppBarPrompt`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct AppBarPromptAction {
    /// Action identifier emitted in [`AppBarPromptEvent::Select`].
    pub id: SharedString,
    /// Lowercase Metro menu action label.
    pub label: SharedString,
}

impl AppBarPromptAction {
    /// Creates a new [`AppBarPromptAction`] with `id` and `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// Props of [`AppBarPrompt`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AppBarPromptProps {
    /// Controlled open state of the bottom command prompt.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Action items rendered in the bottom `PhoneChromeBrush` command tray.
    #[prop(default)]
    pub actions: Prop<Vec<AppBarPromptAction>>,
}

/// Events emitted by [`AppBarPrompt`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AppBarPromptEvent {
    /// User chose an action from the prompt.
    #[args(id)]
    Select(SharedString),
    /// User dismissed the prompt by tapping the scrim.
    Cancel,
    /// Open state changed.
    #[args(open)]
    OpenChange(bool),
}

/// Coding4Fun Toolkit `AppBarPrompt`
/// (`Coding4Fun.Toolkit.Controls.AppBarPrompt`): bottom-docked `PhoneChromeBrush`
/// command tray sliding up over a tap-to-dismiss scrim.
#[component]
pub fn AppBarPrompt(props: AppBarPromptProps, cx: Scope<AppBarPromptEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));

    let set_open = move |next: bool| {
        if is_open.get_untracked() == next {
            return;
        }
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(AppBarPromptEvent::OpenChange(next));
    };

    let presence = WpPresence::with_default(move || is_open.get());
    let slide_y = presence.progress.interpolate(&[0.0, 1.0], &[28.0, 0.0]);

    when(
        move || presence.mounted.get(),
        move || {
            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        cx.emit(AppBarPromptEvent::Cancel);
                        set_open(false);
                    }
                })
                .child(
                    view()
                        .size_full()
                        .bg(move || t.scrim())
                        .flex_col()
                        .justify_end()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .child(
                            view()
                                .flex_1()
                                .w_full()
                                .on_press(move || {
                                    cx.emit(AppBarPromptEvent::Cancel);
                                    set_open(false);
                                }),
                        )
                        .child(
                            view()
                                .w_full()
                                .bg(move || t.chrome())
                                .border_t_1()
                                .border_color(move || t.border())
                                .pt(px(tokens::SPACE_2))
                                .pb(move || px(tokens::SPACE_2 + safe_area().bottom.0))
                                .pl(move || safe_left(0.0))
                                .pr(move || safe_right(0.0))
                                .flex_col()
                                .bind_translate_y(&slide_y)
                                .child(dynamic(move || {
                                    let items = props.actions.get();
                                    let mut col = view().w_full().flex_col();
                                    for act in items {
                                        let aid = act.id.clone();
                                        let lbl = act.label.clone();
                                        col = col.child(
                                            transition_colors(
                                                view()
                                                    .role(AccessibilityRole::Menuitem)
                                                    .label(lbl.clone())
                                                    .focusable(true)
                                                    .cursor_pointer()
                                                    .w_full()
                                                    .min_h(px(tokens::TOUCH_TARGET))
                                                    .px(px(tokens::SPACE_6))
                                                    .py(px(tokens::SPACE_3))
                                                    .flex_row()
                                                    .items_center()
                                                    .hover(|s| {
                                                        s.bg(move || t.foreground().opacity(0.08))
                                                    })
                                                    .active(|s| press_tilt(s, || false))
                                                    .on_press(move || {
                                                        play_sound(WpSound::Tap);
                                                        cx.emit(AppBarPromptEvent::Select(aid.clone()));
                                                        set_open(false);
                                                    }),
                                            )
                                            .child(
                                                typography::subtitle(text(lbl.to_lowercase()))
                                                    .text_color(move || t.foreground()),
                                            ),
                                        );
                                    }
                                    col
                                })),
                        ),
                )
        },
    )
}

// ============================================================================
// ProgressOverlay (Coding4Fun Other/ProgressOverlay.xaml)
// ============================================================================

/// Props of [`ProgressOverlay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressOverlayProps {
    /// Shows or hides the semi-transparent progress curtain (default `false`).
    #[prop(default)]
    pub visible: Prop<bool>,
    /// Optional status label displayed beneath the indeterminate progress bar.
    pub label: Prop<Option<SharedString>>,
    /// Optional custom content rendered inside the centered overlay panel.
    pub children: Prop<Children>,
}

/// Coding4Fun Toolkit `ProgressOverlay`
/// (`Coding4Fun.Toolkit.Controls.ProgressOverlay`): semi-transparent dimmed
/// modal busy overlay with fade transition and WP indeterminate progress bar.
#[component]
pub fn ProgressOverlay(
    props: ProgressOverlayProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let presence = WpPresence::new(move || props.visible.get(), 220.0, 180.0);

    view()
        .absolute()
        .inset_0()
        .z_index(40)
        .pointer_events(move || {
            if props.visible.get() {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            }
        })
        .child(when(
            move || presence.mounted.get(),
            move || {
                view()
                    .size_full()
                    .bg(move || t.scrim())
                    .px(px(tokens::SPACE_6))
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(tokens::SPACE_3))
                    .bind_opacity(&presence.progress)
                    .child(performance_progress_bar().active(true))
                    .child(dynamic(move || {
                        props.label.get().map(|lbl| {
                            typography::subtitle(text(lbl))
                                .text_color(move || t.foreground())
                                .into_element()
                        })
                    }))
                    .child(props.children)
            },
        ))
}

// ============================================================================
// MetroFlow (Coding4Fun MetroFlow/MetroFlow (Windows Phone).xaml)
// ============================================================================

/// Banner item inside [`MetroFlow`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MetroFlowItemData {
    /// Primary title rendered inside the bottom `PhoneChromeBrush` underlay when expanded.
    pub title: SharedString,
    /// Optional centered Windows Phone icon shown in the expanded hero band.
    pub icon: Option<IconName>,
    /// Optional WP8 accent override for this flow card.
    pub accent: Option<WpAccent>,
    /// Optional short subtitle shown beside or above the title.
    pub subtitle: Option<SharedString>,
}

impl MetroFlowItemData {
    /// Creates a new [`MetroFlowItemData`] with `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            accent: None,
            subtitle: None,
        }
    }

    /// Sets the hero icon glyph.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the WP8 accent fill color.
    pub fn accent(mut self, accent: WpAccent) -> Self {
        self.accent = Some(accent);
        self
    }

    /// Sets the subtitle line.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }
}

/// Props of [`MetroFlow`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MetroFlowProps {
    /// Ordered flow items (`selected_index` expands while others minimize to `48pt` columns).
    #[prop(default)]
    pub items: Prop<Vec<MetroFlowItemData>>,
    /// Controlled active item index (`0`-based).
    pub selected_index: Prop<Option<u32>>,
    /// Initial active item index when uncontrolled (default `0`).
    #[prop(default)]
    pub default_selected_index: Prop<u32>,
    /// Strip height in points (default `120.0`, matching `MetroFlow (Windows Phone).xaml`).
    #[prop(default = 120.0)]
    pub height: Prop<f32>,
}

/// Events emitted by [`MetroFlow`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MetroFlowEvent {
    /// Active expanded flow index changed.
    #[args(index)]
    SelectionChange(u32),
}

/// Coding4Fun Toolkit `MetroFlow` (`Coding4Fun.Toolkit.Controls.MetroFlow`):
/// `120pt`-tall horizontal expanding Metro card flow where the active card fills
/// remaining width and inactive cards collapse to `48pt` numbered columns.
#[component]
pub fn MetroFlow(props: MetroFlowProps, cx: Scope<MetroFlowEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_idx = signal(props.default_selected_index.get_untracked());
    let active_idx = computed(move || {
        props
            .selected_index
            .get()
            .unwrap_or_else(|| own_idx.get())
    });

    let select_idx = move |idx: usize| {
        let len = props.items.with_untracked(Vec::len);
        if len == 0 {
            return;
        }
        let clamped = idx.min(len - 1);
        if active_idx.get_untracked() as usize != clamped {
            trigger_wp_layout_spring();
            play_sound(WpSound::Tap);
            trigger_haptic(WpHaptic::Selection);
            if props.selected_index.get_untracked().is_none() {
                own_idx.set(clamped as u32);
            }
            cx.emit(MetroFlowEvent::SelectionChange(clamped as u32));
        }
    };
    let swipe_start = stored(None::<(f32, f32)>);

    attach_wheel_step(
        view()
            .w_full()
            .h(move || px(props.height.get().max(80.0)))
            .focusable(true)
            .flex_row()
            .items_stretch()
            .gap(px(6.0))
            .on_key_down(move |ev: &KeyEvent| {
                let len = props.items.with_untracked(Vec::len);
                if len == 0 {
                    return;
                }
                let cur = (active_idx.get_untracked() as usize).min(len - 1);
                match ev.key.as_str() {
                    "ArrowRight" => select_idx((cur + 1).min(len - 1)),
                    "ArrowLeft" => select_idx(cur.saturating_sub(1)),
                    "Home" => select_idx(0),
                    "End" => select_idx(len - 1),
                    _ => {}
                }
            })
            .on_touch(move |ev: &TouchEvent| {
                let Some(pt) = ev.points.first() else {
                    return;
                };
                let (x, y) = (f32::from(pt.page.x), f32::from(pt.page.y));
                match ev.phase {
                    TouchPhase::Start => {
                        swipe_start.replace(Some((x, y)));
                    }
                    TouchPhase::End => {
                        if let Some((sx, sy)) = swipe_start.replace(None) {
                            let dx = x - sx;
                            let dy = y - sy;
                            let len = props.items.with_untracked(Vec::len);
                            if len > 1 && dx.abs() > 36.0 && dx.abs() > dy.abs() * 1.2 {
                                let cur = (active_idx.get_untracked() as usize).min(len - 1);
                                if dx < 0.0 {
                                    select_idx((cur + 1).min(len - 1));
                                } else {
                                    select_idx(cur.saturating_sub(1));
                                }
                            }
                        }
                    }
                    TouchPhase::Cancel => {
                        swipe_start.replace(None);
                    }
                    TouchPhase::Move => {}
                }
            }),
        true,
        move |dir| {
            let len = props.items.with_untracked(Vec::len);
            if len <= 1 {
                return;
            }
            let cur = (active_idx.get_untracked() as usize).min(len - 1);
            if dir > 0 {
                select_idx((cur + 1).min(len - 1));
            } else {
                select_idx(cur.saturating_sub(1));
            }
        },
    )
        .child(dynamic(move || {
            let items = props.items.get();
            let cur = active_idx.get() as usize;
            let mut row = view()
                .size_full()
                .flex_row()
                .items_stretch()
                .gap(px(6.0));
            for (idx, item) in items.into_iter().enumerate() {
                let is_active = idx == cur;
                let bg_col = move || resolve_accent_bg(t, item.accent);
                let fg_col = move || resolve_accent_fg(t, item.accent);
                let title_str = item.title.clone();
                let col_el = transition_colors(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(title_str.clone())
                        .focusable(true)
                        .cursor_pointer()
                        .relative()
                        .h_full()
                        .overflow_hidden()
                        .bg(bg_col)
                        .style_when(move || is_active, |s| s.flex_1().min_w(px(120.0)))
                        .style_when(move || !is_active, |s| s.w(px(48.0)).flex_shrink_0())
                        .active(|s| press_tilt(s, || false))
                        .on_press(move || {
                            if active_idx.get_untracked() as usize != idx {
                                trigger_wp_layout_spring();
                                play_sound(WpSound::Tap);
                                if props.selected_index.get_untracked().is_none() {
                                    own_idx.set(idx as u32);
                                }
                                cx.emit(MetroFlowEvent::SelectionChange(idx as u32));
                            }
                        }),
                );

                let filled = if is_active {
                    col_el
                        .flex_col()
                        .justify_between()
                        .child(
                            view()
                                .flex_1()
                                .items_center()
                                .justify_center()
                                .child(item.icon.map(|ic| {
                                    icon(ic).size(px(34.0)).text_color(fg_col)
                                })),
                        )
                        .child(
                            view()
                                .w_full()
                                .px(px(tokens::SPACE_3))
                                .py(px(6.0))
                                .bg(move || t.chrome().opacity(0.8))
                                .flex_col()
                                .child(
                                    typography::subtitle(text(title_str))
                                        .number_of_lines(1)
                                        .text_color(move || t.foreground()),
                                )
                                .child(item.subtitle.map(|sub| {
                                    typography::caption(text(sub))
                                        .number_of_lines(1)
                                        .text_color(move || t.subtle())
                                })),
                        )
                } else {
                    col_el.flex_col().justify_end().child(
                        view()
                            .w_full()
                            .py(px(6.0))
                            .bg(move || t.chrome().opacity(0.8))
                            .items_center()
                            .justify_center()
                            .child(
                                typography::subtitle(text(format!("{}", idx + 1)))
                                    .tabular_nums()
                                    .text_color(move || t.foreground()),
                            ),
                    )
                };
                row = row.child(filled);
            }
            row
        }))
}

// ============================================================================
// TileNotification & MemoryCounter (Coding4Fun.Toolkit.Controls)
// ============================================================================

/// Props of [`TileNotification`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TileNotificationProps {
    /// Primary title displayed at the bottom-left of the notification tile.
    pub title: Prop<SharedString>,
    /// Optional numeric notification counter rendered in the top-right badge.
    pub count: Prop<Option<u32>>,
    /// Optional short message shown inside the tile.
    pub message: Prop<Option<SharedString>>,
    /// Optional centered Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Optional WP8 accent override.
    pub accent: Prop<Option<WpAccent>>,
    /// Tile side length in points (default `120.0`).
    #[prop(default = 120.0)]
    pub size: Prop<f32>,
}

/// Events emitted by [`TileNotification`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TileNotificationEvent {
    /// Notification tile was pressed.
    Press,
}

/// Coding4Fun Toolkit `TileNotification`
/// (`Coding4Fun.Toolkit.Controls.TileNotification`): square in-app notification
/// tile displaying a high-contrast numeric counter badge and title.
#[component]
pub fn TileNotification(
    props: TileNotificationProps,
    cx: Scope<TileNotificationEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let bg_col = move || resolve_accent_bg(t, props.accent.get());
    let fg_col = move || resolve_accent_fg(t, props.accent.get());
    let side = move || px(props.size.get().max(80.0));

    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(move || props.title.get())
            .focusable(true)
            .cursor_pointer()
            .relative()
            .w(side)
            .h(side)
            .p(px(tokens::SPACE_3))
            .bg(bg_col)
            .flex_col()
            .justify_between()
            .active(|s| press_tilt(s, || false))
            .on_press(move || {
                play_sound(WpSound::Tap);
                cx.emit(TileNotificationEvent::Press);
            }),
    )
    .child(
        view()
            .w_full()
            .flex_row()
            .items_start()
            .justify_between()
            .child(dynamic(move || {
                props.icon.get().map(|ic| {
                    icon(ic).size(px(28.0)).text_color(fg_col).into_element()
                })
            }))
            .child(dynamic(move || {
                props.count.get().filter(|&c| c > 0).map(|c| {
                    view()
                        .min_w(px(36.0))
                        .min_h(px(36.0))
                        .px(px(8.0))
                        .rounded(px(tokens::RADIUS))
                        .bg(move || t.chrome())
                        .items_center()
                        .justify_center()
                        .child(
                            typography::body(text(format!("{c}")))
                                .font_weight(FontWeight::SEMIBOLD)
                                .tabular_nums()
                                .text_color(move || t.foreground()),
                        )
                        .into_element()
                })
            })),
    )
    .child(
        view()
            .w_full()
            .flex_col()
            .gap(px(2.0))
            .child(dynamic(move || {
                props.message.get().map(|m| {
                    typography::caption(text(m))
                        .number_of_lines(1)
                        .text_color(fg_col)
                        .into_element()
                })
            }))
            .child(
                typography::body(text(move || props.title.get()))
                    .font_weight(FontWeight::SEMIBOLD)
                    .number_of_lines(1)
                    .text_color(fg_col),
            ),
    )
}

/// Props of [`MemoryCounter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MemoryCounterProps {
    /// Shows or hides the diagnostic memory readout badge (default `true`).
    #[prop(default = true)]
    pub visible: Prop<bool>,
    /// Current working-set memory usage in megabytes (default `42.4`).
    #[prop(default = 42.4)]
    pub current_mb: Prop<f32>,
    /// Peak memory usage in megabytes (default `58.1`).
    #[prop(default = 58.1)]
    pub peak_mb: Prop<f32>,
}

/// Coding4Fun Toolkit `MemoryCounter`
/// (`Coding4Fun.Toolkit.Controls.MemoryCounter`): compact translucent Windows
/// Phone developer diagnostic HUD showing current / peak memory usage (`MB`).
#[component]
pub fn MemoryCounter(props: MemoryCounterProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view().child(when(
        move || props.visible.get(),
        move || {
            view()
                .px(px(tokens::SPACE_2))
                .py(px(4.0))
                .bg(move || t.scrim())
                .border_1()
                .border_color(move || t.accent())
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_3))
                .child(
                    typography::kicker(text("MEM"))
                        .font_family(typography::FONT_MONO)
                        .text_color(move || t.accent()),
                )
                .child(
                    typography::caption(text(move || {
                        format!("{:.1} MB", props.current_mb.get().max(0.0))
                    }))
                    .font_family(typography::FONT_MONO)
                    .tabular_nums()
                    .text_color(move || t.foreground()),
                )
                .child(
                    typography::caption(text(move || {
                        format!("peak {:.1} MB", props.peak_mb.get().max(0.0))
                    }))
                    .font_family(typography::FONT_MONO)
                    .tabular_nums()
                    .text_color(move || t.subtle()),
                )
        },
    ))
}

// ============================================================================
// SuperSlider (Coding4Fun Other/SuperSlider.xaml + SuperSlider.cs)
// ============================================================================

/// Snaps `val` to the nearest `step` increment anchored at `min` (when `step > 0.0`)
/// and clamps the resulting value to `[min, max]`, matching Coding4Fun
/// `SuperSlider.StepFrequency`.
pub fn snap_super_slider_value(val: f32, min: f32, max: f32, step: f32) -> f32 {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    let clamped = if val.is_finite() {
        val.clamp(lo, hi)
    } else {
        lo
    };
    if step.is_finite() && step > 0.0 {
        let steps = ((clamped - lo) / step).round();
        let snapped = (lo + steps * step).clamp(lo, hi);
        if snapped == 0.0 { 0.0 } else { snapped }
    } else if clamped == 0.0 {
        0.0
    } else {
        clamped
    }
}

fn format_super_slider_value(val: f32, step: f32, unit: Option<&str>) -> SharedString {
    let body = if step > 0.0 && (step - step.round()).abs() < 1e-4 {
        format!("{}", val.round() as i64)
    } else if (val - val.round()).abs() < 1e-3 {
        format!("{}", val.round() as i64)
    } else {
        format!("{val:.1}")
    };
    match unit {
        Some(u) if !u.is_empty() => format!("{body}{u}").into(),
        _ => body.into(),
    }
}

/// Props of [`SuperSlider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SuperSliderProps {
    /// Optional title displayed above the enhanced Metro slider bar.
    pub title: Prop<Option<SharedString>>,
    /// Current slider value (clamped & snapped to `[min, max]`, default `0.0`).
    #[prop(default)]
    pub value: Prop<f32>,
    /// Minimum slider value (default `0.0`).
    #[prop(default)]
    pub min: Prop<f32>,
    /// Maximum slider value (default `100.0`).
    #[prop(default = 100.0)]
    pub max: Prop<f32>,
    /// Discrete snapping step increment (`<= 0.0` enables continuous scrubbing, default `0.0`).
    #[prop(default)]
    pub step_frequency: Prop<f32>,
    /// Fill bar height in points (default `24.0`, matching `SuperSlider.cs` `BarHeightProperty`).
    #[prop(default = 24.0)]
    pub bar_height: Prop<f32>,
    /// Displays the formatted current value readout beside the title (default `true`).
    #[prop(default = true)]
    pub show_value: Prop<bool>,
    /// Optional unit suffix appended to the displayed value (e.g. `"%"`, `"dB"`).
    pub unit: Prop<Option<SharedString>>,
    /// Disables click and drag scrubbing when `true` (default `false`).
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`SuperSlider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SuperSliderEvent {
    /// Slider value changed via click or drag scrubbing.
    #[args(value)]
    Changed(f32),
}

/// Coding4Fun Toolkit `SuperSlider` (`Coding4Fun.Toolkit.Controls.SuperSlider`):
/// enhanced full-height Metro bar slider with optional title, numeric value + unit
/// readout, `step_frequency` snapping, and mouse/touch drag scrubbing.
#[component]
pub fn SuperSlider(props: SuperSliderProps, cx: Scope<SuperSliderEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_val = signal(snap_super_slider_value(
        props.value.get_untracked(),
        props.min.get_untracked(),
        props.max.get_untracked(),
        props.step_frequency.get_untracked(),
    ));
    let bar_width = signal(240.0_f32);
    let dragging = signal(false);

    effect(move || {
        let next = snap_super_slider_value(
            props.value.get(),
            props.min.get(),
            props.max.get(),
            props.step_frequency.get(),
        );
        if (own_val.get_untracked() - next).abs() > 1e-5 {
            own_val.set(next);
        }
    });

    let is_disabled = move || props.disabled.get();

    let scrub_x = move |x: f32| {
        if is_disabled() {
            return;
        }
        let w = bar_width.get_untracked().max(1.0);
        let frac = (x / w).clamp(0.0, 1.0);
        let lo = props.min.get_untracked();
        let hi = props.max.get_untracked();
        let step = props.step_frequency.get_untracked();
        let raw = lo + (hi - lo) * frac;
        let next = snap_super_slider_value(raw, lo, hi, step);
        if (own_val.get_untracked() - next).abs() > 1e-5 {
            own_val.set(next);
            cx.emit(SuperSliderEvent::Changed(next));
        }
    };

    let progress_frac = computed(move || {
        let lo = props.min.get();
        let hi = props.max.get();
        let span = hi - lo;
        if span.abs() < 1e-6 {
            0.0_f32
        } else {
            ((own_val.get() - lo) / span).clamp(0.0, 1.0)
        }
    });

    let has_header = move || props.title.get().is_some() || props.show_value.get();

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
                .gap(px(tokens::SPACE_2))
                .child(dynamic(move || {
                    props.title.get().map(|ttl| {
                        typography::body(text(ttl))
                            .text_color(move || {
                                if is_disabled() {
                                    t.disabled()
                                } else {
                                    t.subtle()
                                }
                            })
                            .into_element()
                    })
                }))
                .child(when(
                    move || props.show_value.get(),
                    move || {
                        typography::body(text(move || {
                            let u = props.unit.get();
                            format_super_slider_value(
                                own_val.get(),
                                props.step_frequency.get(),
                                u.as_deref(),
                            )
                        }))
                        .tabular_nums()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || {
                            if is_disabled() {
                                t.disabled()
                            } else {
                                t.foreground()
                            }
                        })
                    },
                ))
        }))
        .child({
            let step_by = move |delta_steps: f32| {
            if is_disabled() {
                return;
            }
            let lo = props.min.get_untracked();
            let hi = props.max.get_untracked();
            let raw_step = props.step_frequency.get_untracked();
            let step = if raw_step > 0.0 {
                raw_step
            } else {
                ((hi - lo) / 20.0).max(0.01)
            };
            let next = snap_super_slider_value(
                own_val.get_untracked() + delta_steps * step,
                lo,
                hi,
                raw_step,
            );
            if (own_val.get_untracked() - next).abs() > 1e-5 {
                trigger_haptic(WpHaptic::Selection);
                own_val.set(next);
                cx.emit(SuperSliderEvent::Changed(next));
            }
        };
        attach_wheel_step(
            view()
                .role(AccessibilityRole::Adjustable)
                .label(move || {
                    props
                        .title
                        .get()
                        .unwrap_or_else(|| SharedString::from("SuperSlider"))
                })
                .focusable(move || !is_disabled())
                .disabled(is_disabled)
                .cursor_pointer()
                .w_full()
                .min_h(px(tokens::TOUCH_TARGET))
                .justify_center()
                .on_key_down(move |ev: &KeyEvent| {
                    if is_disabled() {
                        return;
                    }
                    match ev.key.as_str() {
                        "ArrowLeft" | "ArrowDown" => step_by(-1.0),
                        "ArrowRight" | "ArrowUp" => step_by(1.0),
                        "PageDown" => step_by(-10.0),
                        "PageUp" => step_by(10.0),
                        "Home" => {
                            let lo = props.min.get_untracked();
                            own_val.set(lo);
                            cx.emit(SuperSliderEvent::Changed(lo));
                        }
                        "End" => {
                            let hi = props.max.get_untracked();
                            own_val.set(hi);
                            cx.emit(SuperSliderEvent::Changed(hi));
                        }
                        _ => {}
                    }
                })
                .on_layout(move |b: &Bounds<Points>| {
                    bar_width.set(b.size.width.0.max(1.0));
                })
                .on_press_down(move |ev: &PressEvent| {
                    if !is_disabled() {
                        dragging.set(true);
                        scrub_x(ev.position.x.0);
                    }
                })
                .on_mouse_move(move |ev: &MouseEvent| {
                    if dragging.get_untracked() {
                        scrub_x(ev.position.x.0);
                    }
                })
                .on_press_up(move |_: &PressEvent| dragging.set(false))
                .on_mouse_leave(move |_: &MouseEvent| dragging.set(false))
                .on_touch(move |ev: &TouchEvent| {
                    if is_disabled() {
                        return;
                    }
                    let Some(pt) = ev.points.first() else {
                        return;
                    };
                    match ev.phase {
                        TouchPhase::Start => {
                            claim_pointer(pt.id);
                            dragging.set(true);
                            scrub_x(pt.location.x.0);
                        }
                        TouchPhase::Move => {
                            if dragging.get_untracked() {
                                scrub_x(pt.location.x.0);
                            }
                        }
                        TouchPhase::End | TouchPhase::Cancel => {
                            release_pointer(pt.id);
                            dragging.set(false);
                        }
                    }
                }),
            false,
            move |dir| step_by(if dir < 0 { 1.0 } else { -1.0 }),
        )
        .child(
                    view()
                        .relative()
                        .w_full()
                        .h(move || px(props.bar_height.get().clamp(8.0, 48.0)))
                        .bg(move || t.chrome())
                        .overflow_hidden()
                        .child(
                            view()
                                .h_full()
                                .w(move || relative(progress_frac.get()))
                                .bg(move || {
                                    if is_disabled() {
                                        t.disabled()
                                    } else {
                                        t.accent()
                                    }
                                }),
                        ),
                )
        })
}

// ============================================================================
// ColorSlider & ColorSpectrumPicker (Coding4Fun Colors/ColorSlider.xaml + ColorPicker.xaml)
// ============================================================================

/// Props of [`ColorSlider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorSliderProps {
    /// Current hue angle in degrees (`0.0..360.0`, default `0.0`).
    #[prop(default)]
    pub hue: Prop<f32>,
    /// Axis along which the HSV hue spectrum bar runs (`horizontal` or `vertical`).
    #[prop(default = Axis::Horizontal)]
    pub orientation: Prop<Axis>,
    /// Displays the selected-color preview box beside/below the slider (default `true`).
    #[prop(default = true)]
    pub is_color_visible: Prop<bool>,
    /// Bar thickness in points (height when horizontal, width when vertical; default `28.0`).
    #[prop(default = 28.0)]
    pub thickness: Prop<f32>,
    /// Disables interactive hue scrubbing when `true` (default `false`).
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`ColorSlider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorSliderEvent {
    /// Selected pure-hue color changed, emitting an uppercase hex string.
    #[args(hex)]
    Changed(SharedString),
    /// Selected hue angle in degrees (`0.0..360.0`) changed.
    #[args(hue)]
    HueChanged(f32),
}

/// Coding4Fun Toolkit `ColorSlider` (`Coding4Fun.Toolkit.Controls.ColorSlider`):
/// continuous HSV hue spectrum bar supporting horizontal or vertical orientation,
/// double-stroked Coding4Fun thumb marker, optional live color preview swatch,
/// and mouse/touch click-and-drag scrubbing.
#[component]
pub fn ColorSlider(props: ColorSliderProps, cx: Scope<ColorSliderEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_hue = signal(props.hue.get_untracked().rem_euclid(360.0));
    let bar_size = signal((220.0_f32, 28.0_f32));
    let dragging = signal(false);

    effect(move || {
        let next = props.hue.get().rem_euclid(360.0);
        if (own_hue.get_untracked() - next).abs() > 1e-4 {
            own_hue.set(next);
        }
    });

    let is_disabled = move || props.disabled.get();
    let is_vert = move || props.orientation.get() == Axis::Vertical;

    let scrub_pos = move |x: f32, y: f32| {
        if is_disabled() {
            return;
        }
        let (bw, bh) = bar_size.get_untracked();
        let frac = if props.orientation.get_untracked() == Axis::Vertical {
            (y / bh.max(1.0)).clamp(0.0, 1.0)
        } else {
            (x / bw.max(1.0)).clamp(0.0, 1.0)
        };
        let next_hue = (frac * 359.5).clamp(0.0, 359.5);
        if (own_hue.get_untracked() - next_hue).abs() > 0.05 {
            own_hue.set(next_hue);
            let (_, hex) = swatch_from_hsv(next_hue, 1.0, 1.0);
            cx.emit(ColorSliderEvent::HueChanged(next_hue));
            cx.emit(ColorSliderEvent::Changed(hex));
        }
    };

    let thick = move || props.thickness.get().clamp(16.0, 48.0);

    let step_hue = move |delta: f32| {
        if is_disabled() {
            return;
        }
        let next_hue = (own_hue.get_untracked() + delta).clamp(0.0, 359.5);
        if (own_hue.get_untracked() - next_hue).abs() > 0.05 {
            trigger_haptic(WpHaptic::Selection);
            own_hue.set(next_hue);
            let (_, hex) = swatch_from_hsv(next_hue, 1.0, 1.0);
            cx.emit(ColorSliderEvent::HueChanged(next_hue));
            cx.emit(ColorSliderEvent::Changed(hex));
        }
    };

    let spectrum_track = attach_wheel_step(
        view()
            .role(AccessibilityRole::Adjustable)
            .label("Hue spectrum")
            .focusable(move || !is_disabled())
            .disabled(is_disabled)
            .cursor_pointer()
            .hit_slop(move || {
                if is_vert() {
                    touch_hit_slop(thick(), 120.0)
                } else {
                    touch_hit_slop(80.0, thick())
                }
            })
            .relative()
            .overflow_hidden()
            .style_when(
                move || !is_vert(),
                move |s| s.flex_1().min_w(px(80.0)).h(px(thick())),
            )
            .style_when(
                is_vert,
                move |s| s.w(px(thick())).flex_1().min_h(px(120.0)),
            )
            .on_key_down(move |ev: &KeyEvent| match ev.key.as_str() {
                "ArrowLeft" | "ArrowUp" => step_hue(-6.0),
                "ArrowRight" | "ArrowDown" => step_hue(6.0),
                "PageUp" => step_hue(-30.0),
                "PageDown" => step_hue(30.0),
                "Home" => step_hue(-360.0),
                "End" => step_hue(360.0),
                _ => {}
            })
            .on_layout(move |b: &Bounds<Points>| {
                bar_size.set((b.size.width.0.max(1.0), b.size.height.0.max(1.0)));
            })
            .on_press_down(move |ev: &PressEvent| {
                if !is_disabled() {
                    dragging.set(true);
                    scrub_pos(ev.position.x.0, ev.position.y.0);
                }
            })
            .on_mouse_move(move |ev: &MouseEvent| {
                if dragging.get_untracked() {
                    scrub_pos(ev.position.x.0, ev.position.y.0);
                }
            })
            .on_press_up(move |_: &PressEvent| dragging.set(false))
            .on_mouse_leave(move |_: &MouseEvent| dragging.set(false))
            .on_touch(move |ev: &TouchEvent| {
                if is_disabled() {
                    return;
                }
                let Some(pt) = ev.points.first() else {
                    return;
                };
                match ev.phase {
                    TouchPhase::Start => {
                        claim_pointer(pt.id);
                        dragging.set(true);
                        scrub_pos(pt.location.x.0, pt.location.y.0);
                    }
                    TouchPhase::Move => {
                        if dragging.get_untracked() {
                            scrub_pos(pt.location.x.0, pt.location.y.0);
                        }
                    }
                    TouchPhase::End | TouchPhase::Cancel => {
                        release_pointer(pt.id);
                        dragging.set(false);
                    }
                }
            }),
        false,
        move |dir| step_hue(if dir > 0 { 6.0 } else { -6.0 }),
    )
    .child(
            canvas(move || {
                let (w, h) = bar_size.get();
                let vert = is_vert();
                let disabled = is_disabled();
                let (start_pt, end_pt) = if vert {
                    (point(px(0.0), px(0.0)), point(px(0.0), px(h)))
                } else {
                    (point(px(0.0), px(0.0)), point(px(w), px(0.0)))
                };
                let mut grad = Gradient::linear(start_pt, end_pt);
                if disabled {
                    let lo = resolve_canvas_color(t, swatch_from_hsv(0.0, 0.0, 0.25).0);
                    let hi = resolve_canvas_color(t, swatch_from_hsv(0.0, 0.0, 0.78).0);
                    grad = grad
                        .add_color_stop(Percentage(0.0), lo)
                        .add_color_stop(Percentage(1.0), hi);
                } else {
                    for stop_idx in 0..=6 {
                        let frac = stop_idx as f32 / 6.0;
                        let hue = (frac * 360.0).min(360.0);
                        let col = resolve_canvas_color(t, swatch_from_hsv(hue, 1.0, 1.0).0);
                        grad = grad.add_color_stop(Percentage(frac), col);
                    }
                }
                let mut p = Painter::new()
                    .fill_style(grad)
                    .fill_rect(px(0.0), px(0.0), px(w), px(h));

                // Coding4Fun ColorSliderThumb: dark outer frame + bright inner frame
                let dark_c = resolve_canvas_color(t, swatch_from_hsv(0.0, 0.0, 0.0).0);
                let light_c = resolve_canvas_color(t, swatch_from_hsv(0.0, 0.0, 1.0).0);
                let cur_c = resolve_canvas_color(
                    t,
                    swatch_from_hsv(own_hue.get(), if disabled { 0.0 } else { 1.0 }, 1.0).0,
                );
                let pos_frac = (own_hue.get() / 360.0).clamp(0.0, 1.0);
                let marker = 8.0_f32;
                if vert {
                    let cy = (pos_frac * (h - marker)).clamp(0.0, (h - marker).max(0.0));
                    p = p
                        .fill_color(dark_c)
                        .fill_rect(px(0.0), px(cy), px(w), px(marker))
                        .fill_color(light_c)
                        .fill_rect(px(2.0), px(cy + 1.5), px((w - 4.0).max(2.0)), px(marker - 3.0))
                        .fill_color(cur_c)
                        .fill_rect(px(4.0), px(cy + 3.0), px((w - 8.0).max(1.0)), px(marker - 6.0));
                } else {
                    let cx_pos = (pos_frac * (w - marker)).clamp(0.0, (w - marker).max(0.0));
                    p = p
                        .fill_color(dark_c)
                        .fill_rect(px(cx_pos), px(0.0), px(marker), px(h))
                        .fill_color(light_c)
                        .fill_rect(px(cx_pos + 1.5), px(2.0), px(marker - 3.0), px((h - 4.0).max(2.0)))
                        .fill_color(cur_c)
                        .fill_rect(px(cx_pos + 3.0), px(4.0), px(marker - 6.0), px((h - 8.0).max(1.0)));
                }
                p
            })
            .size_full(),
        );

    view()
        .items_stretch()
        .gap(px(tokens::SPACE_2))
        .style_when(move || !is_vert(), |s| s.w_full().flex_row().items_center())
        .style_when(is_vert, |s| s.h_full().flex_col().items_center())
        .child(spectrum_track)
        .child(when(
            move || props.is_color_visible.get(),
            move || {
                view()
                    .size(move || px(thick()))
                    .flex_shrink_0()
                    .border_1()
                    .border_color(move || t.control_border())
                    .bg(move || {
                        if is_disabled() {
                            t.disabled()
                        } else {
                            swatch_from_hsv(own_hue.get(), 1.0, 1.0).0
                        }
                    })
            },
        ))
}

/// Props of [`ColorSpectrumPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorSpectrumPickerProps {
    /// Hue angle in degrees (`0.0..360.0`, default `0.0`).
    #[prop(default)]
    pub hue: Prop<f32>,
    /// Saturation coordinate (`0.0..=1.0`, horizontal X axis, default `1.0`).
    #[prop(default = 1.0)]
    pub saturation: Prop<f32>,
    /// Brightness / value coordinate (`0.0..=1.0`, inverted vertical Y axis, default `1.0`).
    #[prop(default = 1.0)]
    pub brightness: Prop<f32>,
    /// Height in points of the 2D saturation × brightness canvas and paired hue bar (default `180.0`).
    #[prop(default = 180.0)]
    pub height_px: Prop<f32>,
    /// Disables interactive color selection when `true` (default `false`).
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`ColorSpectrumPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorSpectrumPickerEvent {
    /// Selected color changed, emitting an uppercase hex string.
    #[args(hex)]
    Changed(SharedString),
}

/// Coding4Fun Toolkit `ColorPicker` (`Coding4Fun.Toolkit.Controls.ColorPicker`,
/// exported as [`ColorSpectrumPicker`] alongside the 20-tile WP accent [`ColorPicker`](crate::ColorPicker)):
/// 2D saturation × brightness HSV gradient selector paired with a vertical
/// [`ColorSlider`] hue bar and a live selected-swatch hex readout header.
#[component]
pub fn ColorSpectrumPicker(
    props: ColorSpectrumPickerProps,
    cx: Scope<ColorSpectrumPickerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_h = signal(props.hue.get_untracked().rem_euclid(360.0));
    let own_s = signal(props.saturation.get_untracked().clamp(0.0, 1.0));
    let own_v = signal(props.brightness.get_untracked().clamp(0.0, 1.0));
    let plane_size = signal((200.0_f32, 180.0_f32));
    let dragging = signal(false);

    effect(move || {
        let nh = props.hue.get().rem_euclid(360.0);
        if (own_h.get_untracked() - nh).abs() > 1e-4 {
            own_h.set(nh);
        }
    });
    effect(move || {
        let ns = props.saturation.get().clamp(0.0, 1.0);
        if (own_s.get_untracked() - ns).abs() > 1e-4 {
            own_s.set(ns);
        }
    });
    effect(move || {
        let nv = props.brightness.get().clamp(0.0, 1.0);
        if (own_v.get_untracked() - nv).abs() > 1e-4 {
            own_v.set(nv);
        }
    });

    let is_disabled = move || props.disabled.get();

    let emit_current = move || {
        let (_, hex) = swatch_from_hsv(
            own_h.get_untracked(),
            own_s.get_untracked(),
            own_v.get_untracked(),
        );
        cx.emit(ColorSpectrumPickerEvent::Changed(hex));
    };

    let pick_sv = move |x: f32, y: f32| {
        if is_disabled() {
            return;
        }
        let (pw, ph) = plane_size.get_untracked();
        let next_s = (x / pw.max(1.0)).clamp(0.0, 1.0);
        let next_v = (1.0 - (y / ph.max(1.0))).clamp(0.0, 1.0);
        if (own_s.get_untracked() - next_s).abs() > 1e-3
            || (own_v.get_untracked() - next_v).abs() > 1e-3
        {
            own_s.set(next_s);
            own_v.set(next_v);
            emit_current();
        }
    };

    let selected_info = computed(move || swatch_from_hsv(own_h.get(), own_s.get(), own_v.get()));

    let canvas_h = move || props.height_px.get().clamp(120.0, 360.0);

    view()
        .w_full()
        .flex_col()
        .gap(px(12.0))
        .child(
            // Top SelectedColor bar (ColorPicker.xaml Height="24", Margin="0,0,0,12")
            view()
                .w_full()
                .h(px(28.0))
                .px(px(tokens::SPACE_2))
                .border_1()
                .border_color(move || t.border())
                .bg(move || {
                    if is_disabled() {
                        t.disabled()
                    } else {
                        selected_info.get().0
                    }
                })
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    typography::caption(text(move || selected_info.get().1))
                        .font_family(typography::FONT_MONO)
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular_nums()
                        .text_color(move || {
                            if is_disabled() {
                                t.background()
                            } else {
                                let c = resolve_canvas_color(t, selected_info.get().0);
                                let fg = on_accent_for(c);
                                AdaptiveColor::new(fg, fg)
                            }
                        }),
                )
                .child(
                    typography::caption(text(move || {
                        format!(
                            "H:{:.0} S:{:.0}% V:{:.0}%",
                            own_h.get(),
                            own_s.get() * 100.0,
                            own_v.get() * 100.0
                        )
                    }))
                    .font_family(typography::FONT_MONO)
                    .tabular_nums()
                    .text_color(move || {
                        if is_disabled() {
                            t.background()
                        } else {
                            let c = resolve_canvas_color(t, selected_info.get().0);
                            let fg = on_accent_for(c);
                            AdaptiveColor::new(fg, fg)
                        }
                    }),
                ),
        )
        .child(
            view()
                .w_full()
                .h(move || px(canvas_h()))
                .flex_row()
                .items_stretch()
                .gap(px(12.0))
                .child(
                    // Left vertical ColorSlider (ColorPicker.xaml Width="24" IsColorVisible="false")
                    view().w(px(28.0)).h_full().flex_shrink_0().child(
                        color_slider()
                            .orientation(Axis::Vertical)
                            .is_color_visible(false)
                            .thickness(28.0)
                            .hue(move || own_h.get())
                            .disabled(is_disabled)
                            .on_hue_changed(move |h: &f32| {
                                own_h.set(*h);
                                emit_current();
                            }),
                    ),
                )
                .child(
                    // Right 2D Saturation x Brightness gradient plane
                    view()
                        .role(AccessibilityRole::Adjustable)
                        .label("Color saturation and brightness")
                        .focusable(move || !is_disabled())
                        .disabled(is_disabled)
                        .on_key_down(move |ev: &KeyEvent| {
                            if is_disabled() {
                                return;
                            }
                            let mut s = own_s.get_untracked();
                            let mut v = own_v.get_untracked();
                            match ev.key.as_str() {
                                "ArrowLeft" => s = (s - 0.05).clamp(0.0, 1.0),
                                "ArrowRight" => s = (s + 0.05).clamp(0.0, 1.0),
                                "ArrowUp" => v = (v + 0.05).clamp(0.0, 1.0),
                                "ArrowDown" => v = (v - 0.05).clamp(0.0, 1.0),
                                _ => return,
                            }
                            own_s.set(s);
                            own_v.set(v);
                            emit_current();
                        })
                        .cursor_pointer()
                        .relative()
                        .flex_1()
                        .h_full()
                        .overflow_hidden()
                        .border_1()
                        .border_color(move || t.border())
                        .on_layout(move |b: &Bounds<Points>| {
                            plane_size.set((b.size.width.0.max(1.0), b.size.height.0.max(1.0)));
                        })
                        .on_press_down(move |ev: &PressEvent| {
                            if !is_disabled() {
                                dragging.set(true);
                                pick_sv(ev.position.x.0, ev.position.y.0);
                            }
                        })
                        .on_mouse_move(move |ev: &MouseEvent| {
                            if dragging.get_untracked() {
                                pick_sv(ev.position.x.0, ev.position.y.0);
                            }
                        })
                        .on_press_up(move |_: &PressEvent| dragging.set(false))
                        .on_mouse_leave(move |_: &MouseEvent| dragging.set(false))
                        .on_touch(move |ev: &TouchEvent| {
                            if is_disabled() {
                                return;
                            }
                            let Some(pt) = ev.points.first() else {
                                return;
                            };
                            match ev.phase {
                                TouchPhase::Start => {
                                    claim_pointer(pt.id);
                                    dragging.set(true);
                                    pick_sv(pt.location.x.0, pt.location.y.0);
                                }
                                TouchPhase::Move => {
                                    if dragging.get_untracked() {
                                        pick_sv(pt.location.x.0, pt.location.y.0);
                                    }
                                }
                                TouchPhase::End | TouchPhase::Cancel => {
                                    release_pointer(pt.id);
                                    dragging.set(false);
                                }
                            }
                        })
                        .child(
                            canvas(move || {
                                let (w, h) = plane_size.get();
                                let hue = own_h.get();
                                let disabled = is_disabled();
                                let white_c =
                                    resolve_canvas_color(t, swatch_from_hsv(0.0, 0.0, 1.0).0);
                                let black_c =
                                    resolve_canvas_color(t, swatch_from_hsv(0.0, 0.0, 0.0).0);
                                let right_c = if disabled {
                                    resolve_canvas_color(t, swatch_from_hsv(0.0, 0.0, 0.55).0)
                                } else {
                                    resolve_canvas_color(t, swatch_from_hsv(hue, 1.0, 1.0).0)
                                };
                                let sat_grad =
                                    Gradient::linear(point(px(0.0), px(0.0)), point(px(w), px(0.0)))
                                        .add_color_stop(Percentage(0.0), white_c)
                                        .add_color_stop(Percentage(1.0), right_c);
                                let val_grad =
                                    Gradient::linear(point(px(0.0), px(0.0)), point(px(0.0), px(h)))
                                        .add_color_stop(Percentage(0.0), black_c.opacity(0.0))
                                        .add_color_stop(Percentage(1.0), black_c);
                                Painter::new()
                                    .fill_style(sat_grad)
                                    .fill_rect(px(0.0), px(0.0), px(w), px(h))
                                    .fill_style(val_grad)
                                    .fill_rect(px(0.0), px(0.0), px(w), px(h))
                            })
                            .size_full(),
                        )
                        .child(
                            // Coding4Fun SampleSelector concentric ring + live swatch reticle
                            view()
                                .absolute()
                                .pointer_events(PointerEvents::None)
                                .size(px(20.0))
                                .rounded_full()
                                .border_2()
                                .border_color(move || swatch_from_hsv(0.0, 0.0, 0.0).0)
                                .items_center()
                                .justify_center()
                                .left(move || {
                                    let (w, _) = plane_size.get();
                                    px((own_s.get() * w - 10.0).clamp(0.0, (w - 20.0).max(0.0)))
                                })
                                .top(move || {
                                    let (_, h) = plane_size.get();
                                    px(((1.0 - own_v.get()) * h - 10.0)
                                        .clamp(0.0, (h - 20.0).max(0.0)))
                                })
                                .child(
                                    view()
                                        .size(px(14.0))
                                        .rounded_full()
                                        .border_2()
                                        .border_color(move || swatch_from_hsv(0.0, 0.0, 1.0).0)
                                        .bg(move || selected_info.get().0),
                                ),
                        ),
                ),
        )
}

// ============================================================================
// ImageTile (Coding4Fun Buttons/ImageTile.xaml + ImageTile.cs)
// ============================================================================

/// Mosaic tile transition mode matching Coding4Fun `ImageTileAnimationTypes`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ImageTileAnimation {
    /// Cross-fade cell updates (default).
    #[default]
    Fade,
    /// Horizontal expansion wipe across mosaic slots.
    HorizontalExpand,
    /// Vertical expansion wipe across mosaic slots.
    VerticalExpand,
    /// Immediate swap with no layout transition.
    None,
}

/// Single photo or accent swatch cell displayed inside [`ImageTile`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ImageTileItem {
    /// Optional short text label or monogram shown inside the mosaic slot.
    pub title: Option<SharedString>,
    /// Optional Windows Phone icon shown inside the mosaic slot.
    pub icon: Option<IconName>,
    /// Optional WP8 accent color override for this mosaic slot.
    pub accent: Option<WpAccent>,
    /// Optional image source URI rendered with `Cover` aspect fill.
    pub src: Option<SharedString>,
}

impl ImageTileItem {
    /// Creates an empty [`ImageTileItem`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the slot label or monogram.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the slot icon glyph.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the WP8 accent fill color for this slot.
    pub fn accent(mut self, accent: WpAccent) -> Self {
        self.accent = Some(accent);
        self
    }

    /// Sets the photo image URI for this slot.
    pub fn src(mut self, src: impl Into<SharedString>) -> Self {
        self.src = Some(src.into());
        self
    }
}

/// Props of [`ImageTile`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageTileProps {
    /// Ordered photo/swatch items cycled across the `rows x columns` mosaic grid.
    #[prop(default)]
    pub items: Prop<Vec<ImageTileItem>>,
    /// Number of mosaic rows (default `3`, matching Coding4Fun `ImageTile`).
    #[prop(default = 3)]
    pub rows: Prop<u32>,
    /// Number of mosaic columns (default `3`, matching Coding4Fun `ImageTile`).
    #[prop(default = 3)]
    pub columns: Prop<u32>,
    /// Cell transition animation mode (default `Fade`).
    #[prop(default)]
    pub animation: Prop<ImageTileAnimation>,
    /// Optional bottom-left Live Tile title label.
    pub title: Prop<Option<SharedString>>,
    /// Square Live Tile side length in points (default `173.0`, matching `DefaultTileSize`).
    #[prop(default = 173.0)]
    pub size_px: Prop<f32>,
    /// Freezes mosaic cycling when `true` while still allowing click events (default `false`).
    #[prop(default)]
    pub is_frozen: Prop<bool>,
}

/// Events emitted by [`ImageTile`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageTileEvent {
    /// User tapped the mosaic Live Tile.
    Clicked,
}

/// Coding4Fun Toolkit `ImageTile` (`Coding4Fun.Toolkit.Controls.ImageTile`):
/// `173pt` People-Hub-style multi-slot photo and accent swatch mosaic Live Tile
/// that cycles cells on click unless `is_frozen` is set.
#[component]
pub fn ImageTile(props: ImageTileProps, cx: Scope<ImageTileEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let cycle = signal(0usize);
    let side = move || px(props.size_px.get().max(72.0));

    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(move || {
                props
                    .title
                    .get()
                    .unwrap_or_else(|| SharedString::from("Image tile"))
            })
            .focusable(true)
            .cursor_pointer()
            .relative()
            .w(side)
            .h(side)
            .overflow_hidden()
            .bg(move || t.accent())
            .active(|s| press_tilt(s, || false))
            .on_press(move || {
                play_sound(WpSound::Tap);
                if !props.is_frozen.get_untracked() {
                    if !matches!(props.animation.get_untracked(), ImageTileAnimation::None) {
                        trigger_wp_layout_spring();
                    }
                    cycle.update(|c| *c = c.wrapping_add(1));
                }
                cx.emit(ImageTileEvent::Clicked);
            }),
    )
    .child(dynamic(move || {
        let rows = props.rows.get().clamp(1, 5);
        let cols = props.columns.get().clamp(1, 5);
        let total = (rows * cols) as usize;
        let items = props.items.get();
        let offset = cycle.get();
        let tile_side = props.size_px.get().max(72.0);
        let gap = 2.0_f32;
        let cell_h = ((tile_side - gap * (rows.saturating_sub(1) as f32)) / rows as f32).max(16.0);
        let anim = props.animation.get();

        let mut grid_el = view()
            .size_full()
            .grid()
            .grid_cols(cols as u16)
            .gap(px(gap));

        for slot_i in 0..total {
            let item = if items.is_empty() {
                None
            } else {
                Some(&items[(slot_i + offset) % items.len()])
            };
            let fallback_accent = WpAccent::ALL[(slot_i + offset * 3) % WpAccent::ALL.len()];
            let slot_accent = item.and_then(|it| it.accent).unwrap_or(fallback_accent);
            let slot_bg = move || resolve_accent_bg(t, Some(slot_accent));
            let slot_fg = move || resolve_accent_fg(t, Some(slot_accent));
            let slot_alpha = match anim {
                ImageTileAnimation::Fade if (slot_i + offset) % 5 == 0 => 0.88_f32,
                ImageTileAnimation::HorizontalExpand if (slot_i / cols as usize + offset) % 3 == 0 => 0.92_f32,
                ImageTileAnimation::VerticalExpand if (slot_i % cols as usize + offset) % 3 == 0 => 0.92_f32,
                _ => 1.0_f32,
            };

            let cell_view = view()
                .w_full()
                .h(px(cell_h))
                .overflow_hidden()
                .bg(slot_bg)
                .opacity(slot_alpha)
                .items_center()
                .justify_center();

            let filled = if let Some(src) = item.and_then(|it| it.src.clone()) {
                cell_view.child(
                    image(ImageSrc::from(src))
                        .size_full()
                        .object_fit(ResizeMode::Cover),
                )
            } else if let Some(ic) = item.and_then(|it| it.icon) {
                cell_view.child(
                    icon(ic)
                        .size(px((cell_h * 0.45).clamp(14.0, 28.0)))
                        .text_color(slot_fg),
                )
            } else if let Some(lbl) = item.and_then(|it| it.title.clone()) {
                cell_view.child(
                    typography::caption(text(lbl))
                        .font_weight(FontWeight::SEMIBOLD)
                        .number_of_lines(1)
                        .text_color(slot_fg),
                )
            } else {
                cell_view
            };
            grid_el = grid_el.child(filled);
        }
        grid_el
    }))
    .child(dynamic(move || {
        props.title.get().map(|ttl| {
            view()
                .absolute()
                .left(px(0.0))
                .right(px(0.0))
                .bottom(px(0.0))
                .px(px(10.0))
                .py(px(6.0))
                .bg(move || t.scrim().opacity(0.55))
                .child(
                    typography::body(text(ttl))
                        .font_weight(FontWeight::SEMIBOLD)
                        .number_of_lines(1)
                        .text_color(move || t.on_accent()),
                )
                .into_element()
        })
    }))
}

// ============================================================================
// OpacityToggleButton & RectangularButton (Coding4Fun Buttons/*.xaml)
// ============================================================================

/// Resolves the effective opacity for [`OpacityToggleButton`], applying Coding4Fun
/// defaults (`0.45` unchecked, `1.0` checked) whenever a non-positive value is supplied.
pub fn resolve_opacity_toggle_alpha(
    checked: bool,
    unchecked_opacity: f32,
    checked_opacity: f32,
) -> f32 {
    if checked {
        if checked_opacity <= 0.0 || !checked_opacity.is_finite() {
            1.0
        } else {
            checked_opacity.clamp(0.05, 1.0)
        }
    } else if unchecked_opacity <= 0.0 || !unchecked_opacity.is_finite() {
        0.45
    } else {
        unchecked_opacity.clamp(0.05, 1.0)
    }
}

/// Props of [`OpacityToggleButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OpacityToggleButtonProps {
    /// Current toggle checked state (default `false`).
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Opacity when unchecked (`<= 0.0` defaults to `0.45`).
    #[prop(default = 0.45)]
    pub unchecked_opacity: Prop<f32>,
    /// Opacity when checked (`<= 0.0` defaults to `1.0`).
    #[prop(default = 1.0)]
    pub checked_opacity: Prop<f32>,
    /// Optional Windows Phone icon rendered inside the toggle button.
    pub icon: Prop<Option<IconName>>,
    /// Optional short lowercase caption rendered beneath the icon.
    pub label: Prop<Option<SharedString>>,
    /// Square icon container side length in points (default `48.0`).
    #[prop(default = 48.0)]
    pub size_px: Prop<f32>,
    /// Disables toggling when `true` (default `false`).
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`OpacityToggleButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OpacityToggleButtonEvent {
    /// Toggle checked state changed.
    #[args(checked)]
    Changed(bool),
}

/// Coding4Fun Toolkit `OpacityToggleButton`
/// (`Coding4Fun.Toolkit.Controls.OpacityToggleButton`): borderless Metro icon +
/// label toggle button whose opacity transitions between `unchecked_opacity`
/// (`0.45`) and `checked_opacity` (`1.0`).
#[component]
pub fn OpacityToggleButton(
    props: OpacityToggleButtonProps,
    cx: Scope<OpacityToggleButtonEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_checked = signal(props.checked.get_untracked());
    effect(move || {
        own_checked.set(props.checked.get());
    });
    let is_disabled = move || props.disabled.get();

    let alpha = computed(move || {
        resolve_opacity_toggle_alpha(
            own_checked.get(),
            props.unchecked_opacity.get(),
            props.checked_opacity.get(),
        )
    });

    let side = move || props.size_px.get().max(32.0);

    view()
        .role(AccessibilityRole::Button)
        .label(move || {
            props
                .label
                .get()
                .unwrap_or_else(|| SharedString::from("Toggle"))
        })
        .focusable(move || !is_disabled())
        .disabled(is_disabled)
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap(px(4.0))
        .active(move |s| press_tilt(s, is_disabled))
        .on_press(move || {
            if !is_disabled() {
                play_sound(WpSound::Tap);
                let next = !own_checked.get_untracked();
                own_checked.set(next);
                cx.emit(OpacityToggleButtonEvent::Changed(next));
            }
        })
        .child(
            view()
                .size(move || px(side()))
                .opacity(move || alpha.get())
                .items_center()
                .justify_center()
                .child(dynamic(move || {
                    let ic = props.icon.get().unwrap_or(IconName::Check);
                    icon(ic)
                        .size(move || px(side() * 0.54))
                        .text_color(move || {
                            if is_disabled() {
                                t.disabled()
                            } else {
                                t.foreground()
                            }
                        })
                })),
        )
        .child(dynamic(move || {
            props.label.get().map(|lbl| {
                typography::caption(text(lbl.to_lowercase()))
                    .font_weight(FontWeight::SEMIBOLD)
                    .opacity(move || alpha.get())
                    .text_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else {
                            t.foreground()
                        }
                    })
                    .into_element()
            })
        }))
}

/// Props of [`RectangularButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RectangularButtonProps {
    /// Rectangular button box width in points (default `70.0`, matching Coding4Fun `DefaultAppButtonSize`).
    #[prop(default = 70.0)]
    pub width_px: Prop<f32>,
    /// Rectangular button box height in points (default `70.0`, matching Coding4Fun `DefaultAppButtonSize`).
    #[prop(default = 70.0)]
    pub height_px: Prop<f32>,
    /// Optional Windows Phone icon centered inside the button box (defaults to `Check` if no label).
    pub icon: Prop<Option<IconName>>,
    /// Optional short lowercase label rendered beneath the rectangular button box.
    pub label: Prop<Option<SharedString>>,
    /// Renders the button with filled `PhoneAccentBrush` background when `true` (default `false`).
    #[prop(default)]
    pub accent: Prop<bool>,
    /// Disables presses and dims border/content when `true` (default `false`).
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`RectangularButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RectangularButtonEvent {
    /// Rectangular Metro button was clicked.
    Clicked,
}

/// Coding4Fun Toolkit `RectangularButton`
/// (`Coding4Fun.Toolkit.Controls.RectangularButton`): `2px`-bordered rectangular
/// Metro action button with accent pressed/active state and lowercase caption.
#[component]
pub fn RectangularButton(
    props: RectangularButtonProps,
    cx: Scope<RectangularButtonEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let pressed = signal(false);
    let is_disabled = move || props.disabled.get();
    let is_filled = move || !is_disabled() && (pressed.get() || props.accent.get());

    view()
        .role(AccessibilityRole::Button)
        .label(move || {
            props
                .label
                .get()
                .unwrap_or_else(|| SharedString::from("Button"))
        })
        .focusable(move || !is_disabled())
        .disabled(is_disabled)
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap(px(4.0))
        .on_press_down(move |_: &PressEvent| {
            if !is_disabled() {
                pressed.set(true);
            }
        })
        .on_press_up(move |_: &PressEvent| pressed.set(false))
        .on_mouse_leave(move |_: &MouseEvent| pressed.set(false))
        .active(move |s| press_tilt(s, is_disabled))
        .on_press(move || {
            if !is_disabled() {
                play_sound(WpSound::Tap);
                cx.emit(RectangularButtonEvent::Clicked);
            }
        })
        .child(
            transition_colors(
                view()
                    .w(move || px(props.width_px.get().max(36.0)))
                    .h(move || px(props.height_px.get().max(36.0)))
                    .border_2()
                    .border_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else if is_filled() {
                            t.accent()
                        } else {
                            t.control_border()
                        }
                    })
                    .bg(move || {
                        if is_filled() {
                            t.accent()
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .items_center()
                    .justify_center(),
            )
            .child(dynamic(move || {
                let ic = props.icon.get().unwrap_or(IconName::Check);
                let glyph_sz = props
                    .width_px
                    .get()
                    .min(props.height_px.get())
                    .clamp(36.0, 96.0)
                    * 0.42;
                icon(ic).size(px(glyph_sz)).text_color(move || {
                    if is_disabled() {
                        t.disabled()
                    } else if is_filled() {
                        t.on_accent()
                    } else {
                        t.foreground()
                    }
                })
            })),
        )
        .child(dynamic(move || {
            props.label.get().map(|lbl| {
                typography::caption(text(lbl.to_lowercase()))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else {
                            t.foreground()
                        }
                    })
                    .into_element()
            })
        }))
}

// ============================================================================
// MessagePrompt, PasswordInputPrompt & ToastPrompt (Coding4Fun Prompts/*.xaml)
// ============================================================================

/// Props of [`MessagePrompt`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessagePromptProps {
    /// Modal prompt heading rendered in large SemiLight Metro typography.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Optional body message text displayed inside the prompt card.
    pub body: Prop<Option<SharedString>>,
    /// Optional custom child content rendered inside the prompt body area.
    pub children: Prop<Children>,
    /// Shows the circular cancel button alongside the check button when `true` (default `false`).
    #[prop(default)]
    pub is_cancel_visible: Prop<bool>,
    /// Controls whether the modal prompt overlay is visible (default `false`).
    #[prop(default)]
    pub open: Prop<bool>,
}

/// Events emitted by [`MessagePrompt`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessagePromptEvent {
    /// User accepted the prompt by pressing the round check button.
    Completed,
    /// User cancelled the prompt via the round cancel button or backdrop tap.
    Cancelled,
    /// Open state changed.
    #[args(open)]
    OpenChanged(bool),
}

/// Coding4Fun Toolkit `MessagePrompt`
/// (`Coding4Fun.Toolkit.Controls.MessagePrompt`): top-docked `PhoneChromeBrush`
/// modal card framed by a `1px` foreground border with circular check/cancel buttons.
#[component]
pub fn MessagePrompt(props: MessagePromptProps, cx: Scope<MessagePromptEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.open.get_untracked());
    effect(move || {
        own_open.set(props.open.get());
    });

    let close_with = move |completed: bool| {
        if own_open.get_untracked() {
            own_open.set(false);
        }
        if completed {
            cx.emit(MessagePromptEvent::Completed);
        } else {
            cx.emit(MessagePromptEvent::Cancelled);
        }
        cx.emit(MessagePromptEvent::OpenChanged(false));
    };

    let presence = WpPresence::with_default(move || own_open.get());
    let slide_y = presence.progress.interpolate(&[0.0, 1.0], &[-20.0, 0.0]);

    when(
        move || presence.mounted.get(),
        move || {
            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        close_with(false);
                    }
                })
                .child(
                    view()
                        .size_full()
                        .bg(move || t.scrim())
                        .flex_col()
                        .justify_start()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .child(
                            view()
                                .w_full()
                                .pl(move || safe_left(10.0))
                                .pr(move || safe_right(10.0))
                                .pt(move || px(10.0 + safe_area().top.0))
                                .pb(px(10.0))
                                .bind_translate_y(&slide_y)
                                .child(
                                    view()
                                        .w_full()
                                        .bg(move || t.chrome())
                                        .border_1()
                                        .border_color(move || t.foreground())
                                        .p(px(tokens::SPACE_4))
                                        .flex_col()
                                        .gap(px(tokens::SPACE_3))
                                        .child(
                                            typography::subheader(text(move || props.title.get()))
                                                .text_color(move || t.foreground()),
                                        )
                                        .child(dynamic(move || {
                                            props.body.get().map(|b| {
                                                typography::body(text(b))
                                                    .text_color(move || t.foreground())
                                                    .into_element()
                                            })
                                        }))
                                        .child(props.children)
                                        .child(
                                            view()
                                                .w_full()
                                                .pt(px(tokens::SPACE_2))
                                                .flex_row()
                                                .items_center()
                                                .justify_center()
                                                .gap(px(tokens::SPACE_6))
                                                .child(
                                                    round_button()
                                                        .icon(IconName::Check)
                                                        .accessibility_label("Complete")
                                                        .on_press(move || close_with(true)),
                                                )
                                                .child(when(
                                                    move || props.is_cancel_visible.get(),
                                                    move || {
                                                        round_button()
                                                            .icon(IconName::Close)
                                                            .accessibility_label("Cancel")
                                                            .on_press(move || close_with(false))
                                                    },
                                                )),
                                        ),
                                ),
                        )
                        .child(
                            view()
                                .flex_1()
                                .w_full()
                                .on_press(move || close_with(false)),
                        ),
                )
        },
    )
}

/// Props of [`PasswordInputPrompt`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PasswordInputPromptProps {
    /// Prompt heading rendered in large SemiLight Metro typography.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Optional descriptive prompt message displayed above the password field.
    pub message: Prop<Option<SharedString>>,
    /// Current / initial password value (default `""`).
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Optional placeholder hint inside the masked password input.
    pub placeholder: Prop<Option<SharedString>>,
    /// Shows the circular cancel button alongside the check button when `true` (default `true`).
    #[prop(default = true)]
    pub is_cancel_visible: Prop<bool>,
    /// Controls whether the password prompt modal is visible (default `false`).
    #[prop(default)]
    pub open: Prop<bool>,
}

/// Events emitted by [`PasswordInputPrompt`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PasswordInputPromptEvent {
    /// User submitted the entered password via the check button or Enter key.
    #[args(value)]
    Submitted(SharedString),
    /// User cancelled the password prompt.
    Cancelled,
    /// Password text changed as the user typed.
    #[args(value)]
    Changed(SharedString),
    /// Open state changed.
    #[args(open)]
    OpenChanged(bool),
}

/// Coding4Fun Toolkit `PasswordInputPrompt`
/// (`Coding4Fun.Toolkit.Controls.PasswordInputPrompt`): top-docked `PhoneChromeBrush`
/// modal prompt containing a masked Windows Phone password field and circular
/// check/cancel action buttons.
#[component]
pub fn PasswordInputPrompt(
    props: PasswordInputPromptProps,
    cx: Scope<PasswordInputPromptEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.open.get_untracked());
    let draft = signal(props.value.get_untracked());

    effect(move || {
        let next_open = props.open.get();
        own_open.set(next_open);
        if next_open {
            draft.set(props.value.get_untracked());
        }
    });
    effect(move || {
        draft.set(props.value.get());
    });

    let submit = move || {
        let val = draft.get_untracked();
        if own_open.get_untracked() {
            own_open.set(false);
        }
        cx.emit(PasswordInputPromptEvent::Submitted(val));
        cx.emit(PasswordInputPromptEvent::OpenChanged(false));
    };

    let cancel = move || {
        if own_open.get_untracked() {
            own_open.set(false);
        }
        cx.emit(PasswordInputPromptEvent::Cancelled);
        cx.emit(PasswordInputPromptEvent::OpenChanged(false));
    };

    let presence = WpPresence::with_default(move || own_open.get());
    let slide_y = presence.progress.interpolate(&[0.0, 1.0], &[-20.0, 0.0]);

    when(
        move || presence.mounted.get(),
        move || {
            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        cancel();
                    }
                })
                .child(
                    view()
                        .size_full()
                        .bg(move || t.scrim())
                        .pb(move || ime_bottom_inset(0.0))
                        .flex_col()
                        .justify_start()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .child(
                            view()
                                .w_full()
                                .pl(move || safe_left(10.0))
                                .pr(move || safe_right(10.0))
                                .pt(move || px(10.0 + safe_area().top.0))
                                .pb(px(10.0))
                                .bind_translate_y(&slide_y)
                                .child(
                                    view()
                                        .w_full()
                                        .bg(move || t.chrome())
                                        .border_1()
                                        .border_color(move || t.foreground())
                                        .p(px(tokens::SPACE_4))
                                        .flex_col()
                                        .gap(px(tokens::SPACE_3))
                                        .child(
                                            typography::subheader(text(move || props.title.get()))
                                                .text_color(move || t.foreground()),
                                        )
                                        .child(dynamic(move || {
                                            props.message.get().map(|m| {
                                                typography::body(text(m))
                                                    .text_color(move || t.subtle())
                                                    .into_element()
                                            })
                                        }))
                                        .child(
                                            password_box()
                                                .auto_focus(true)
                                                .return_key_type(ReturnKeyType::Done)
                                                .placeholder(move || {
                                                    props.placeholder.get().or_else(|| {
                                                        Some(SharedString::from("enter password"))
                                                    })
                                                })
                                                .value(move || Some(draft.get()))
                                                .on_change(move |v: &SharedString| {
                                                    draft.set(v.clone());
                                                    cx.emit(PasswordInputPromptEvent::Changed(v.clone()));
                                                })
                                                .on_submit(move |v: &SharedString| {
                                                    draft.set(v.clone());
                                                    submit();
                                                }),
                                        )
                                        .child(
                                            view()
                                                .w_full()
                                                .pt(px(tokens::SPACE_2))
                                                .flex_row()
                                                .items_center()
                                                .justify_center()
                                                .gap(px(tokens::SPACE_6))
                                                .child(
                                                    round_button()
                                                        .icon(IconName::Check)
                                                        .accessibility_label("Submit password")
                                                        .on_press(submit),
                                                )
                                                .child(when(
                                                    move || props.is_cancel_visible.get(),
                                                    move || {
                                                        round_button()
                                                            .icon(IconName::Close)
                                                            .accessibility_label("Cancel")
                                                            .on_press(cancel)
                                                    },
                                                )),
                                        ),
                                ),
                        )
                        .child(view().flex_1().w_full().on_press(cancel)),
                )
        },
    )
}

/// Layout orientation of title and message inside [`ToastPrompt`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ToastTextOrientation {
    /// Renders bold title inline beside the message on a single horizontal strip (default).
    #[default]
    Horizontal,
    /// Stacks the bold title line above the message copy vertically.
    Vertical,
}

/// Props of [`ToastPrompt`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToastPromptProps {
    /// Optional bold heading displayed at the start of the accent toast banner.
    pub title: Prop<Option<SharedString>>,
    /// Optional notification message text displayed inside the toast banner.
    pub message: Prop<Option<SharedString>>,
    /// Optional Windows Phone icon shown at the leading edge of the banner.
    pub icon: Prop<Option<IconName>>,
    /// Orientation arranging title and message (`horizontal` or `vertical`, default `horizontal`).
    #[prop(default)]
    pub text_orientation: Prop<ToastTextOrientation>,
    /// Allows multi-line wrapping of the message when `true` (default `false`, single-line truncation).
    #[prop(default)]
    pub is_wrap_enabled: Prop<bool>,
    /// Controls whether the top toast banner is visible (default `false`).
    #[prop(default)]
    pub open: Prop<bool>,
}

/// Events emitted by [`ToastPrompt`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToastPromptEvent {
    /// User tapped the toast notification banner.
    Tapped,
    /// Toast notification was dismissed.
    Dismissed,
    /// Open state changed.
    #[args(open)]
    OpenChanged(bool),
}

/// Coding4Fun Toolkit `ToastPrompt` (`Coding4Fun.Toolkit.Controls.ToastPrompt`):
/// controllable top-docked `PhoneAccentBrush` Metro toast notification banner
/// with horizontal/vertical text layout, optional wrapping, and tap-to-dismiss.
#[component]
pub fn ToastPrompt(props: ToastPromptProps, cx: Scope<ToastPromptEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.open.get_untracked());
    effect(move || {
        own_open.set(props.open.get());
    });

    let dismiss = move |tapped: bool| {
        if own_open.get_untracked() {
            own_open.set(false);
        }
        if tapped {
            cx.emit(ToastPromptEvent::Tapped);
        }
        cx.emit(ToastPromptEvent::Dismissed);
        cx.emit(ToastPromptEvent::OpenChanged(false));
    };

    let presence = WpPresence::new(move || own_open.get(), 200.0, 160.0);
    let slide_y = presence.progress.interpolate(&[0.0, 1.0], &[-48.0, 0.0]);
    let is_vert = move || props.text_orientation.get() == ToastTextOrientation::Vertical;

    when(
        move || presence.mounted.get(),
        move || {
            let swipe_start = stored(None::<(f32, f32)>);
            let swiped = stored(false);
            overlay()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .pointer_events(PointerEvents::BoxNone)
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        dismiss(false);
                    }
                })
                .child(
                    view()
                        .role(AccessibilityRole::Alert)
                        .focusable(true)
                        .label(move || {
                            props
                                .title
                                .get()
                                .or_else(|| props.message.get())
                                .unwrap_or_else(|| SharedString::from("Notification"))
                        })
                        .cursor_pointer()
                        .w_full()
                        .bg(move || t.accent())
                        .pl(move || safe_left(tokens::SPACE_6))
                        .pr(move || safe_right(tokens::SPACE_6))
                        .pt(move || px(tokens::SPACE_4 + safe_area().top.0))
                        .pb(px(tokens::SPACE_3))
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .bind_translate_y(&slide_y)
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(tokens::SPACE_3))
                        .on_key_down(move |ev: &KeyEvent| {
                            if ev.key == "Escape" && !presence.closing.get_untracked() {
                                dismiss(false);
                            }
                        })
                        .on_touch(move |ev: &TouchEvent| {
                            let Some(pt) = ev.points.first() else {
                                return;
                            };
                            let (x, y) = (f32::from(pt.page.x), f32::from(pt.page.y));
                            match ev.phase {
                                TouchPhase::Start => {
                                    swiped.replace(false);
                                    swipe_start.replace(Some((x, y)));
                                }
                                TouchPhase::End => {
                                    if let Some((sx, sy)) = swipe_start.replace(None) {
                                        let dx = x - sx;
                                        let dy = y - sy;
                                        if (dy < -28.0 || dx > 64.0)
                                            && !presence.closing.get_untracked()
                                        {
                                            swiped.replace(true);
                                            dismiss(false);
                                        }
                                    }
                                }
                                TouchPhase::Cancel => {
                                    swipe_start.replace(None);
                                }
                                TouchPhase::Move => {}
                            }
                        })
                        .on_press(move || {
                            if swiped.replace(false) {
                                return;
                            }
                            play_sound(WpSound::Tap);
                            dismiss(true);
                        })
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.0))
                                .gap(px(tokens::SPACE_2))
                                .style_when(move || !is_vert(), |s| s.flex_row().items_center())
                                .style_when(is_vert, |s| s.flex_col().items_start())
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(tokens::SPACE_2))
                                        .flex_shrink_0()
                                        .child(dynamic(move || {
                                            props.icon.get().map(|ic| {
                                                icon(ic)
                                                    .size(px(18.0))
                                                    .text_color(move || t.on_accent())
                                                    .into_element()
                                            })
                                        }))
                                        .child(dynamic(move || {
                                            props.title.get().map(|ttl| {
                                                typography::body(text(ttl))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(move || t.on_accent())
                                                    .into_element()
                                            })
                                        })),
                                )
                                .child(dynamic(move || {
                                    let wrap = props.is_wrap_enabled.get();
                                    props.message.get().map(|msg| {
                                        let el = typography::body(text(msg))
                                            .flex_1()
                                            .min_w(px(0.0))
                                            .text_color(move || t.on_accent());
                                        if wrap {
                                            el.whitespace_normal().into_element()
                                        } else {
                                            el.number_of_lines(1).into_element()
                                        }
                                    })
                                })),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Dismiss toast")
                                .focusable(true)
                                .cursor_pointer()
                                .p(px(4.0))
                                .hit_slop(touch_hit_slop(22.0, 22.0))
                                .flex_shrink_0()
                                .on_press(move || dismiss(false))
                                .child(
                                    icon(IconName::Close)
                                        .size(px(14.0))
                                        .text_color(move || t.on_accent()),
                                ),
                        ),
                )
        },
    )
}

// ============================================================================
// LockScreenPreview (Coding4Fun Other/LockScreenPreview (Windows Phone 8).xaml)
// ============================================================================

/// Props of [`LockScreenPreview`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LockScreenPreviewProps {
    /// Large Windows Phone 8 lock-screen clock text (default `"10:15"`).
    #[prop(default = "10:15".into())]
    pub time_text: Prop<SharedString>,
    /// Date / weekday string rendered directly beneath the clock (default `"Monday, October 29"`).
    #[prop(default = "Monday, October 29".into())]
    pub date_text: Prop<SharedString>,
    /// Optional detailed-status headline (`TextLine1`, e.g. upcoming calendar event).
    pub notification_title: Prop<Option<SharedString>>,
    /// Optional detailed-status second line (`TextLine2`, e.g. location or sender).
    pub notification_line1: Prop<Option<SharedString>>,
    /// Optional detailed-status third line (`TextLine3`, e.g. event time or preview).
    pub notification_line2: Prop<Option<SharedString>>,
    /// Missed phone call quick-status counter (`0` hides the icon, default `0`).
    #[prop(default)]
    pub phone_count: Prop<u32>,
    /// Unread SMS / messaging quick-status counter (`0` hides the icon, default `0`).
    #[prop(default)]
    pub message_count: Prop<u32>,
    /// Unread mail quick-status counter (`0` hides the icon, default `0`).
    #[prop(default)]
    pub mail_count: Prop<u32>,
    /// Shows the slide-up unlock chevron indicator when `true` (default `true`).
    #[prop(default = true)]
    pub show_chevron: Prop<bool>,
    /// Frame width in points (maintains the authentic `480:800` = `3:5` WP8 aspect ratio; default `240.0`).
    #[prop(default = 240.0)]
    pub width_px: Prop<f32>,
    /// Optional WP8 accent color override for the lock-screen wallpaper backdrop.
    pub accent: Prop<Option<WpAccent>>,
}

/// Coding4Fun Toolkit `LockScreenPreview`
/// (`Coding4Fun.Toolkit.Controls.LockScreenPreview`, WP8 edition): miniature
/// `3:5` Windows Phone 8 Lock Screen preview frame displaying Light-weight time
/// and date typography, detailed notification lines, and quick-status badge counters.
#[component]
pub fn LockScreenPreview(
    props: LockScreenPreviewProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let frame_w = move || props.width_px.get().clamp(160.0, 480.0);
    let frame_h = move || (frame_w() * (800.0 / 480.0)).round();
    let fg_col = move || resolve_accent_fg(t, props.accent.get());

    let quick_badge = move |ic: IconName, count: u32| {
        view()
            .flex_row()
            .items_center()
            .gap(px(5.0))
            .child(icon(ic).size(px(16.0)).text_color(fg_col))
            .child(
                typography::body(text(format!("{count}")))
                    .font_weight(FontWeight::SEMIBOLD)
                    .tabular_nums()
                    .text_color(fg_col),
            )
    };

    view()
        .relative()
        .w(move || px(frame_w()))
        .h(move || px(frame_h()))
        .overflow_hidden()
        .border_1()
        .border_color(move || t.border())
        .bg(move || resolve_accent_bg(t, props.accent.get()))
        .child(
            // Atmospheric WP8 Lock Screen layered GPU gradient wallpaper + bottom legibility scrim
            canvas(move || {
                let w = frame_w();
                let h = frame_h();
                let base_bg = resolve_canvas_color(t, resolve_accent_bg(t, props.accent.get()));
                let dark_shade = crate::theme::derive_accent_dark(base_bg);
                let light_shade = crate::theme::derive_accent_light(base_bg);
                let scrim_c = resolve_canvas_color(t, t.scrim());

                let hero_grad =
                    Gradient::linear(point(px(0.0), px(0.0)), point(px(w), px(h)))
                        .add_color_stop(Percentage(0.0), light_shade)
                        .add_color_stop(Percentage(0.48), base_bg)
                        .add_color_stop(Percentage(1.0), dark_shade);
                let glow_grad = Gradient::radial(
                    point(px(w * 0.25), px(h * 0.22)),
                    px(0.0),
                    point(px(w * 0.25), px(h * 0.22)),
                    px(w.max(h) * 0.72),
                )
                .add_color_stop(Percentage(0.0), light_shade.opacity(0.32))
                .add_color_stop(Percentage(1.0), light_shade.opacity(0.0));
                let legibility_grad =
                    Gradient::linear(point(px(0.0), px(h * 0.42)), point(px(0.0), px(h)))
                        .add_color_stop(Percentage(0.0), scrim_c.opacity(0.0))
                        .add_color_stop(Percentage(1.0), scrim_c.opacity(0.45));

                Painter::new()
                    .fill_style(hero_grad)
                    .fill_rect(px(0.0), px(0.0), px(w), px(h))
                    .fill_style(glow_grad)
                    .fill_rect(px(0.0), px(0.0), px(w), px(h))
                    .fill_style(legibility_grad)
                    .fill_rect(px(0.0), px(0.0), px(w), px(h))
            })
            .absolute()
            .inset_0()
            .pointer_events(PointerEvents::None),
        )
        .child(
            view()
                .relative()
                .size_full()
                .px(px(16.0))
                .py(px(14.0))
                .flex_col()
                .justify_between()
                .child(
                    view()
                        .w_full()
                        .items_center()
                        .child(when(
                            move || props.show_chevron.get(),
                            move || {
                                icon(IconName::ChevronUp)
                                    .size(px(16.0))
                                    .opacity(0.8)
                                    .text_color(fg_col)
                            },
                        )),
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            // Large WP8 Light clock + date block
                            view()
                                .w_full()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    text(move || props.time_text.get())
                                        .font_family(typography::FONT_DISPLAY)
                                        .font_weight(FontWeight::LIGHT)
                                        .text_size(px(48.0))
                                        .line_height(px(50.0))
                                        .letter_spacing(px(-1.5))
                                        .tabular_nums()
                                        .text_color(fg_col),
                                )
                                .child(
                                    text(move || props.date_text.get())
                                        .font_family(typography::FONT_DISPLAY)
                                        .font_weight(FontWeight::LIGHT)
                                        .text_size(px(19.0))
                                        .line_height(px(23.0))
                                        .text_color(fg_col),
                                ),
                        )
                        .child(
                            // Detailed status lines (TextLine1 / TextLine2 / TextLine3)
                            view()
                                .w_full()
                                .flex_col()
                                .gap(px(1.0))
                                .child(dynamic(move || {
                                    props
                                        .notification_title
                                        .get()
                                        .filter(|s| !s.is_empty())
                                        .map(|line| {
                                            typography::body(text(line))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .number_of_lines(1)
                                                .text_color(fg_col)
                                                .into_element()
                                        })
                                }))
                                .child(dynamic(move || {
                                    props
                                        .notification_line1
                                        .get()
                                        .filter(|s| !s.is_empty())
                                        .map(|line| {
                                            typography::caption(text(line))
                                                .number_of_lines(1)
                                                .text_color(fg_col)
                                                .into_element()
                                        })
                                }))
                                .child(dynamic(move || {
                                    props
                                        .notification_line2
                                        .get()
                                        .filter(|s| !s.is_empty())
                                        .map(|line| {
                                            typography::caption(text(line))
                                                .opacity(0.85)
                                                .number_of_lines(1)
                                                .text_color(fg_col)
                                                .into_element()
                                        })
                                })),
                        )
                        .child(
                            // Quick status icons & counts bar (Phone, Messaging, Mail)
                            dynamic(move || {
                                let phone = props.phone_count.get();
                                let msg = props.message_count.get();
                                let mail = props.mail_count.get();
                                if phone == 0 && msg == 0 && mail == 0 {
                                    return None;
                                }
                                let mut row = view()
                                    .w_full()
                                    .pt(px(4.0))
                                    .flex_row()
                                    .items_center()
                                    .gap(px(14.0));
                                if phone > 0 {
                                    row = row.child(quick_badge(IconName::Phone, phone));
                                }
                                if msg > 0 {
                                    row = row.child(quick_badge(IconName::Message, msg));
                                }
                                if mail > 0 {
                                    row = row.child(quick_badge(IconName::Mail, mail));
                                }
                                Some(row.into_element())
                            }),
                        ),
                ),
        )
}

// ============================================================================
// WPToolkit DateTimeConverters Suite
// (HourlyDateTimeConverter, DailyDateTimeConverter, ListViewDateTimeConverter,
//  ThreadDateTimeConverter, FullViewDateTimeConverter + WpDateTimeText)
// ============================================================================

fn utc_dt(epoch_secs: i64) -> DateTime<Utc> {
    DateTime::<Utc>::from_timestamp(epoch_secs, 0).unwrap_or_default()
}

fn wp_rel_day_of_week(dt: DateTime<Utc>) -> i32 {
    dt.weekday().num_days_from_sunday() as i32
}

fn wp_is_older_year(now: DateTime<Utc>, given: DateTime<Utc>) -> bool {
    now.year() > given.year()
}

fn wp_is_at_least_one_week_old(now: DateTime<Utc>, given: DateTime<Utc>) -> bool {
    (now - given).num_minutes() >= 7 * 24 * 60
}

fn wp_is_older_week(now: DateTime<Utc>, given: DateTime<Utc>) -> bool {
    wp_is_at_least_one_week_old(now, given) || wp_rel_day_of_week(given) > wp_rel_day_of_week(now)
}

fn wp_is_past_day_of_week(now: DateTime<Utc>, given: DateTime<Utc>) -> bool {
    wp_rel_day_of_week(now) > wp_rel_day_of_week(given)
}

fn wp_is_past_day_of_week_with_window(now: DateTime<Utc>, given: DateTime<Utc>) -> bool {
    wp_is_past_day_of_week(now, given) && (now - given).num_minutes() > 3 * 60
}

fn wp_abbrev_day(dt: DateTime<Utc>) -> &'static str {
    crate::format_weekday_short(dt.weekday())
}

fn wp_super_short_time(dt: DateTime<Utc>) -> String {
    let (is_pm, hour12) = dt.hour12();
    if crate::is_chinese() {
        format!(
            "{} {}:{:02}",
            crate::format_meridiem(is_pm, true),
            hour12,
            dt.minute()
        )
    } else {
        format!(
            "{}:{:02}{}",
            hour12,
            dt.minute(),
            crate::format_meridiem(is_pm, true)
        )
    }
}

fn wp_short_time(dt: DateTime<Utc>) -> String {
    let (is_pm, hour12) = dt.hour12();
    if crate::is_chinese() {
        format!(
            "{} {}:{:02}",
            crate::format_meridiem(is_pm, false),
            hour12,
            dt.minute()
        )
    } else {
        format!(
            "{}:{:02} {}",
            hour12,
            dt.minute(),
            crate::format_meridiem(is_pm, false)
        )
    }
}

fn wp_month_and_day(dt: DateTime<Utc>) -> String {
    if crate::is_chinese() {
        format!("{}月{}日", dt.month(), dt.day())
    } else {
        format!("{:02}/{:02}", dt.month(), dt.day())
    }
}

fn wp_short_date(dt: DateTime<Utc>) -> String {
    if crate::is_chinese() {
        format!("{}/{}/{}", dt.year(), dt.month(), dt.day())
    } else {
        format!("{}/{}/{}", dt.month(), dt.day(), dt.year())
    }
}

/// Formats `epoch_secs` relative to `now_secs` using Microsoft Windows Phone Toolkit
/// `HourlyDateTimeConverter` rules (used in Messaging feeds):
/// - Older year: `"5/24/2012, 10:20p"`
/// - Older week: `"05/24, 10:20p"`
/// - Past day in current week (>3h ago): `"Mon, 10:20p"`
/// - Today (or within 3h window across midnight): `"10:20p"`
pub fn format_wp_hourly_time(epoch_secs: i64, now_secs: i64) -> SharedString {
    let given = utc_dt(epoch_secs);
    let now = utc_dt(now_secs);
    if given > now {
        return format!("{}, {}", wp_short_date(given), wp_super_short_time(given)).into();
    }
    if wp_is_older_year(now, given) {
        format!("{}, {}", wp_short_date(given), wp_super_short_time(given)).into()
    } else if wp_is_older_week(now, given) {
        format!("{}, {}", wp_month_and_day(given), wp_super_short_time(given)).into()
    } else if wp_is_past_day_of_week_with_window(now, given) {
        format!("{}, {}", wp_abbrev_day(given), wp_super_short_time(given)).into()
    } else {
        wp_super_short_time(given).into()
    }
}

/// Formats `epoch_secs` relative to `now_secs` using Microsoft Windows Phone Toolkit
/// `DailyDateTimeConverter` rules (used in Phone call history):
/// - At least 7 days old: `"5/24/2012"`
/// - Within the past 7 days: `"Mon 10:20p"`
pub fn format_wp_daily_time(epoch_secs: i64, now_secs: i64) -> SharedString {
    let given = utc_dt(epoch_secs);
    let now = utc_dt(now_secs);
    if given > now || wp_is_at_least_one_week_old(now, given) {
        wp_short_date(given).into()
    } else {
        format!("{} {}", wp_abbrev_day(given), wp_super_short_time(given)).into()
    }
}

/// Formats `epoch_secs` relative to `now_secs` using Microsoft Windows Phone Toolkit
/// `ListViewDateTimeConverter` rules (used in Outlook Mail inbox lists; omits year):
/// - Older week: `"05/24"`
/// - Past day in current week: `"Mon"`
/// - Today: `"10:20p"`
pub fn format_wp_listview_time(epoch_secs: i64, now_secs: i64) -> SharedString {
    let given = utc_dt(epoch_secs);
    let now = utc_dt(now_secs);
    if given > now || wp_is_older_week(now, given) {
        wp_month_and_day(given).into()
    } else if wp_is_past_day_of_week(now, given) {
        SharedString::from(wp_abbrev_day(given))
    } else {
        wp_super_short_time(given).into()
    }
}

/// Formats `epoch_secs` relative to `now_secs` using Microsoft Windows Phone Toolkit
/// `ThreadDateTimeConverter` rules (used in Messaging conversation threads; omits year):
/// - Older week: `"05/24"`
/// - Past day in current week (>3h ago): `"Mon"`
/// - Today (or within 3h window across midnight): `"10:20p"`
pub fn format_wp_thread_time(epoch_secs: i64, now_secs: i64) -> SharedString {
    let given = utc_dt(epoch_secs);
    let now = utc_dt(now_secs);
    if given > now || wp_is_older_week(now, given) {
        wp_month_and_day(given).into()
    } else if wp_is_past_day_of_week_with_window(now, given) {
        SharedString::from(wp_abbrev_day(given))
    } else {
        wp_super_short_time(given).into()
    }
}

/// Formats `epoch_secs` using Microsoft Windows Phone Toolkit
/// `FullViewDateTimeConverter` rules (used in Email detail headers; omits year):
/// `"Thu 05/24, 10:20 PM"`.
pub fn format_wp_full_time(epoch_secs: i64, _now_secs: i64) -> SharedString {
    let given = utc_dt(epoch_secs);
    format!(
        "{} {}, {}",
        wp_abbrev_day(given),
        wp_month_and_day(given),
        wp_short_time(given)
    )
    .into()
}

/// Formatting mode selecting one of the six Windows Phone Toolkit `DateTimeConverters`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum WpDateTimeFormat {
    /// Conversational relative age (`RelativeTimeConverter`, e.g. `"23 minutes ago"`).
    #[default]
    Relative,
    /// Messaging hourly feed format (`HourlyDateTimeConverter`, e.g. `"Mon, 10:20p"`).
    Hourly,
    /// Call-history daily feed format (`DailyDateTimeConverter`, e.g. `"Mon 10:20p"`).
    Daily,
    /// Mail list-view compact format (`ListViewDateTimeConverter`, e.g. `"05/24"`, `"Mon"`, `"10:20p"`).
    ListView,
    /// Messaging thread format with 3-hour midnight grace window (`ThreadDateTimeConverter`).
    Thread,
    /// Full detail header format (`FullViewDateTimeConverter`, e.g. `"Thu 05/24, 10:20 PM"`).
    FullView,
}

/// Formats `epoch_secs` relative to `now_secs` using the requested [`WpDateTimeFormat`].
pub fn format_wp_date_time(
    format: WpDateTimeFormat,
    epoch_secs: i64,
    now_secs: i64,
) -> SharedString {
    match format {
        WpDateTimeFormat::Relative => format_wp_relative_time(now_secs - epoch_secs),
        WpDateTimeFormat::Hourly => format_wp_hourly_time(epoch_secs, now_secs),
        WpDateTimeFormat::Daily => format_wp_daily_time(epoch_secs, now_secs),
        WpDateTimeFormat::ListView => format_wp_listview_time(epoch_secs, now_secs),
        WpDateTimeFormat::Thread => format_wp_thread_time(epoch_secs, now_secs),
        WpDateTimeFormat::FullView => format_wp_full_time(epoch_secs, now_secs),
    }
}

/// Props of [`WpDateTimeText`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WpDateTimeTextProps {
    /// Target event timestamp in Unix epoch seconds (UTC).
    #[prop(default)]
    pub epoch_secs: Prop<i64>,
    /// Optional reference "now" timestamp in Unix epoch seconds (defaults to current UTC clock).
    pub now_secs: Prop<Option<i64>>,
    /// Windows Phone Toolkit `DateTimeConverter` formatting style (default `Relative`).
    #[prop(default)]
    pub format: Prop<WpDateTimeFormat>,
    /// Renders the timestamp in `PhoneAccentBrush` instead of `subtle` when `true` (default `false`).
    #[prop(default)]
    pub accent: Prop<bool>,
}

/// Reactive Windows Phone Toolkit `DateTimeConverters` display component formatting
/// Unix timestamps using [`WpDateTimeFormat`] (`Relative`, `Hourly`, `Daily`,
/// `ListView`, `Thread`, or `FullView`).
#[component]
pub fn WpDateTimeText(props: WpDateTimeTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    typography::caption(text(move || {
        let now = props
            .now_secs
            .get()
            .unwrap_or_else(|| (nsh_core::time::unix_ms() / 1000.0) as i64);
        format_wp_date_time(props.format.get(), props.epoch_secs.get(), now)
    }))
    .tabular_nums()
    .text_color(move || {
        if props.accent.get() {
            t.accent()
        } else {
            t.subtle()
        }
    })
}

// ============================================================================
// TSX Registration
// ============================================================================

/// Registers all extended WPToolkit & Coding4Fun controls for TSX.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<LoopingSelector>()
        .register::<RecurringDaysPicker>()
        .register::<SpeechTextBox>()
        .register::<RelativeTimeText>()
        .register::<WpDateTimeText>()
        .register::<ColorHexagonPicker>()
        .register::<ColorSlider>()
        .register::<ColorSpectrumPicker>()
        .register::<ChatBubble>()
        .register::<ChatBubbleTextBox>()
        .register::<SuperSlider>()
        .register::<ImageTile>()
        .register::<OpacityToggleButton>()
        .register::<RectangularButton>()
        .register::<AppBarPrompt>()
        .register::<MessagePrompt>()
        .register::<PasswordInputPrompt>()
        .register::<ToastPrompt>()
        .register::<ProgressOverlay>()
        .register::<MetroFlow>()
        .register::<TileNotification>()
        .register::<MemoryCounter>()
        .register::<LockScreenPreview>();
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn ts(year: i32, month: u32, day: u32, hour: u32, min: u32) -> i64 {
        Utc.with_ymd_and_hms(year, month, day, hour, min, 0)
            .unwrap()
            .timestamp()
    }

    #[test]
    fn super_slider_snapping_and_clamping() {
        assert_eq!(snap_super_slider_value(3.7, 0.0, 10.0, 1.0), 4.0);
        assert_eq!(snap_super_slider_value(3.2, 0.0, 10.0, 1.0), 3.0);
        assert_eq!(snap_super_slider_value(0.76, 0.0, 1.0, 0.25), 0.75);
        assert_eq!(snap_super_slider_value(12.0, 0.0, 10.0, 2.0), 10.0);
        assert_eq!(snap_super_slider_value(-5.0, 0.0, 10.0, 2.0), 0.0);
        assert_eq!(snap_super_slider_value(4.3, 0.0, 10.0, 0.0), 4.3);
        assert_eq!(snap_super_slider_value(15.0, 10.0, 20.0, 2.5), 15.0);
        assert_eq!(snap_super_slider_value(f32::NAN, 5.0, 25.0, 5.0), 5.0);
        assert_eq!(
            format_super_slider_value(75.0, 5.0, Some("%")),
            SharedString::from("75%")
        );
        assert_eq!(
            format_super_slider_value(12.5, 0.5, Some("dB")),
            SharedString::from("12.5dB")
        );
    }

    #[test]
    fn opacity_toggle_alpha_defaults_and_clamps() {
        assert!((resolve_opacity_toggle_alpha(false, 0.0, 0.0) - 0.45).abs() < 1e-5);
        assert!((resolve_opacity_toggle_alpha(false, -0.2, 1.0) - 0.45).abs() < 1e-5);
        assert!((resolve_opacity_toggle_alpha(true, 0.45, 0.0) - 1.0).abs() < 1e-5);
        assert!((resolve_opacity_toggle_alpha(true, 0.45, -1.0) - 1.0).abs() < 1e-5);
        assert!((resolve_opacity_toggle_alpha(false, 0.3, 0.9) - 0.3).abs() < 1e-5);
        assert!((resolve_opacity_toggle_alpha(true, 0.3, 0.9) - 0.9).abs() < 1e-5);
        assert!((resolve_opacity_toggle_alpha(true, 0.3, 2.5) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn hsv_color_swatches_for_slider_and_spectrum() {
        let (_, red_hex) = swatch_from_hsv(0.0, 1.0, 1.0);
        assert!(red_hex.starts_with('#') && red_hex.len() == 7);
        assert_eq!(red_hex, swatch_from_hsv(360.0, 1.0, 1.0).1);
        let (_, white_hex) = swatch_from_hsv(120.0, 0.0, 1.0);
        let (_, black_hex) = swatch_from_hsv(120.0, 1.0, 0.0);
        assert_ne!(white_hex, black_hex);
        assert_ne!(red_hex, white_hex);
    }

    #[test]
    fn wp_datetime_converters_match_wptoolkit_rules() {
        // Reference "now": Thu May 24, 2012 at 14:30 UTC
        let now = ts(2012, 5, 24, 14, 30);

        // Today (same day): 10:05 AM
        let today_am = ts(2012, 5, 24, 10, 5);
        assert_eq!(format_wp_hourly_time(today_am, now), "10:05a");
        assert_eq!(format_wp_daily_time(today_am, now), "Thu 10:05a");
        assert_eq!(format_wp_listview_time(today_am, now), "10:05a");
        assert_eq!(format_wp_thread_time(today_am, now), "10:05a");
        assert_eq!(format_wp_full_time(today_am, now), "Thu 05/24, 10:05 AM");

        // Past day in same week (> 3 hours ago): Mon May 21, 2012 at 22:20 UTC
        let same_week = ts(2012, 5, 21, 22, 20);
        assert_eq!(format_wp_hourly_time(same_week, now), "Mon, 10:20p");
        assert_eq!(format_wp_daily_time(same_week, now), "Mon 10:20p");
        assert_eq!(format_wp_listview_time(same_week, now), "Mon");
        assert_eq!(format_wp_thread_time(same_week, now), "Mon");
        assert_eq!(format_wp_full_time(same_week, now), "Mon 05/21, 10:20 PM");

        // Past day across midnight within 3-hour window:
        // now = Thu May 24 01:00, given = Wed May 23 23:30 (90 min ago <= 180 min)
        let early_now = ts(2012, 5, 24, 1, 0);
        let late_prev = ts(2012, 5, 23, 23, 30);
        assert_eq!(format_wp_hourly_time(late_prev, early_now), "11:30p");
        assert_eq!(format_wp_thread_time(late_prev, early_now), "11:30p");
        // ListView has NO 3-hour grace window, so it shows "Wed"
        assert_eq!(format_wp_listview_time(late_prev, early_now), "Wed");

        // Older week in same year: Sat May 12, 2012 at 08:15 UTC (>= 7 days old)
        let older_week = ts(2012, 5, 12, 8, 15);
        assert_eq!(format_wp_hourly_time(older_week, now), "05/12, 8:15a");
        assert_eq!(format_wp_daily_time(older_week, now), "5/12/2012");
        assert_eq!(format_wp_listview_time(older_week, now), "05/12");
        assert_eq!(format_wp_thread_time(older_week, now), "05/12");
        assert_eq!(format_wp_full_time(older_week, now), "Sat 05/12, 8:15 AM");

        // Older year: Dec 25, 2011 at 00:05 UTC
        let older_year = ts(2011, 12, 25, 0, 5);
        assert_eq!(format_wp_hourly_time(older_year, now), "12/25/2011, 12:05a");
        assert_eq!(format_wp_daily_time(older_year, now), "12/25/2011");
        assert_eq!(format_wp_listview_time(older_year, now), "12/25");
        assert_eq!(format_wp_thread_time(older_year, now), "12/25");
        assert_eq!(format_wp_full_time(older_year, now), "Sun 12/25, 12:05 AM");

        // Unified dispatcher covers all 6 WpDateTimeFormat variants
        assert_eq!(
            format_wp_date_time(WpDateTimeFormat::Relative, now - 120, now),
            "2 minutes ago"
        );
        assert_eq!(
            format_wp_date_time(WpDateTimeFormat::Hourly, same_week, now),
            "Mon, 10:20p"
        );
        assert_eq!(
            format_wp_date_time(WpDateTimeFormat::Daily, same_week, now),
            "Mon 10:20p"
        );
        assert_eq!(
            format_wp_date_time(WpDateTimeFormat::ListView, same_week, now),
            "Mon"
        );
        assert_eq!(
            format_wp_date_time(WpDateTimeFormat::Thread, late_prev, early_now),
            "11:30p"
        );
        assert_eq!(
            format_wp_date_time(WpDateTimeFormat::FullView, today_am, now),
            "Thu 05/24, 10:05 AM"
        );
    }

    #[test]
    fn new_coding4fun_controls_render_and_interact_headlessly() {
        use std::time::Duration;

        use nsh_core::Size as Viewport;
        use nsh_engine::EngineConfig;
        use nsh_testing::Headless;

        #[component]
        fn ToolkitExtHarness() -> impl IntoElement {
            crate::init();
            let toggle_state = signal(false);
            let rect_clicks = signal(0u32);
            let tile_clicks = signal(0u32);
            let msg_open = signal(true);
            let msg_result = signal(SharedString::from("pending"));
            let pwd_open = signal(false);
            let pwd_submitted = signal(SharedString::from("none"));
            let toast_open = signal(true);
            let toast_dismissed = signal(false);
            let slider_val = signal(40.0_f32);
            let now = Utc
                .with_ymd_and_hms(2012, 5, 24, 14, 30, 0)
                .unwrap()
                .timestamp();
            let msg_ts = Utc
                .with_ymd_and_hms(2012, 5, 21, 22, 20, 0)
                .unwrap()
                .timestamp();

            view()
                .w_full()
                .p(px(12.0))
                .flex_col()
                .gap(px(8.0))
                .child(
                    chat_bubble()
                        .bubble_direction(ChatBubbleDirection::UpperLeft)
                        .use_accent(true)
                        .title("Alex")
                        .text("On my way!"),
                )
                .child(
                    super_slider()
                        .title("Brightness")
                        .value(move || slider_val.get())
                        .min(0.0)
                        .max(100.0)
                        .step_frequency(5.0)
                        .bar_height(24.0)
                        .show_value(true)
                        .unit("%")
                        .on_changed(move |v: &f32| slider_val.set(*v)),
                )
                .child(
                    color_slider()
                        .hue(180.0)
                        .orientation(Axis::Horizontal)
                        .is_color_visible(true),
                )
                .child(
                    color_spectrum_picker()
                        .hue(200.0)
                        .saturation(0.85)
                        .brightness(0.9)
                        .height_px(120.0),
                )
                .child(
                    image_tile()
                        .rows(3)
                        .columns(3)
                        .animation(ImageTileAnimation::HorizontalExpand)
                        .title("PeopleMosaic")
                        .size_px(173.0)
                        .items(vec![
                            ImageTileItem::new().title("AM").accent(WpAccent::Cyan),
                            ImageTileItem::new()
                                .icon(IconName::Camera)
                                .accent(WpAccent::Magenta),
                        ])
                        .on_clicked(move || tile_clicks.update(|c| *c += 1)),
                )
                .child(
                    opacity_toggle_button()
                        .checked(move || toggle_state.get())
                        .unchecked_opacity(0.45)
                        .checked_opacity(1.0)
                        .icon(IconName::Star)
                        .label("pin")
                        .on_changed(move |v: &bool| toggle_state.set(*v)),
                )
                .child(
                    rectangular_button()
                        .width_px(70.0)
                        .height_px(70.0)
                        .icon(IconName::Check)
                        .label("accept")
                        .accent(true)
                        .on_clicked(move || rect_clicks.update(|c| *c += 1)),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("OpenPwdPrompt")
                        .on_press(move || pwd_open.set(true))
                        .child(text("OpenPwdPrompt")),
                )
                .child(
                    lock_screen_preview()
                        .time_text("10:15")
                        .date_text("Monday, October 29")
                        .notification_title("Design Review")
                        .notification_line1("Studio 4")
                        .notification_line2("10:30 AM")
                        .phone_count(2)
                        .message_count(4)
                        .mail_count(7)
                        .show_chevron(true),
                )
                .child(
                    wp_date_time_text()
                        .epoch_secs(msg_ts)
                        .now_secs(now)
                        .format(WpDateTimeFormat::Hourly),
                )
                .child(text(move || {
                    format!(
                        "STATE:toggle={},rect={},tile={},msg={},toast_dismissed={},pwd={}",
                        toggle_state.get(),
                        rect_clicks.get(),
                        tile_clicks.get(),
                        msg_result.get(),
                        toast_dismissed.get(),
                        pwd_submitted.get(),
                    )
                }))
                .child(
                    message_prompt()
                        .title("update ready")
                        .body("Restart to finish installing.")
                        .is_cancel_visible(true)
                        .open(move || msg_open.get())
                        .on_completed(move || msg_result.set(SharedString::from("completed")))
                        .on_cancelled(move || msg_result.set(SharedString::from("cancelled")))
                        .on_open_changed(move |o: &bool| msg_open.set(*o)),
                )
                .child(
                    password_input_prompt()
                        .title("sign in")
                        .message("Enter password")
                        .value("wp8secret")
                        .placeholder("password")
                        .is_cancel_visible(true)
                        .open(move || pwd_open.get())
                        .on_submitted(move |v: &SharedString| pwd_submitted.set(v.clone()))
                        .on_open_changed(move |o: &bool| pwd_open.set(*o)),
                )
                .child(
                    toast_prompt()
                        .title("Messaging")
                        .message("Dinner at 7?")
                        .icon(IconName::Message)
                        .text_orientation(ToastTextOrientation::Horizontal)
                        .is_wrap_enabled(true)
                        .open(move || toast_open.get())
                        .on_dismissed(move || toast_dismissed.set(true))
                        .on_open_changed(move |o: &bool| toast_open.set(*o)),
                )
        }

        let mut config = EngineConfig {
            viewport: Viewport::new(px(420.0), px(1500.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<ToolkitExtHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();

        assert!(app.shows("On my way!"), "ChatBubble body missing");
        assert!(app.shows("Brightness"), "SuperSlider title missing");
        assert!(app.shows("40%"), "SuperSlider formatted value missing");
        assert!(app.shows("PeopleMosaic"), "ImageTile title missing");
        assert!(app.shows("10:15"), "LockScreenPreview time missing");
        assert!(
            app.shows("Design Review"),
            "LockScreenPreview notification missing"
        );
        assert!(
            app.shows("Mon, 10:20p"),
            "WpDateTimeText hourly format missing"
        );
        assert!(app.shows("update ready"), "MessagePrompt title missing");
        assert!(app.shows("Dinner at 7?"), "ToastPrompt message missing");

        // Complete MessagePrompt first, then dismiss ToastPrompt
        app.press("role:button[Complete]").unwrap();
        app.run_for(Duration::from_millis(350)).unwrap();
        app.press("role:button[Dismiss toast]").unwrap();
        app.run_for(Duration::from_millis(250)).unwrap();

        // Click OpacityToggleButton, RectangularButton, and ImageTile
        app.press("role:button[pin]").unwrap();
        app.press("role:button[accept]").unwrap();
        app.press("role:button[PeopleMosaic]").unwrap();
        app.run_for(Duration::from_millis(100)).unwrap();

        // Open and submit PasswordInputPrompt
        app.press("role:button[OpenPwdPrompt]").unwrap();
        app.run_for(Duration::from_millis(250)).unwrap();
        assert!(app.shows("sign in"), "PasswordInputPrompt title missing");
        app.press("role:button[Submit password]").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();

        assert!(
            app.shows(
                "STATE:toggle=true,rect=1,tile=1,msg=completed,toast_dismissed=true,pwd=wp8secret"
            ),
            "expected all interactive states to update"
        );
    }

    #[component]
    fn ExtOverlayBoundsHarness() -> impl IntoElement {
        crate::init();
        let active = signal(0_u8);
        let underlying_taps = signal(0_u32);
        let toast_taps = signal(0_u32);

        view()
            .size_full()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .child(text(move || {
                format!("under={} toast={}", underlying_taps.get(), toast_taps.get())
            }))
            .child(
                view()
                    .mt(px(120.0))
                    .role(AccessibilityRole::Button)
                    .label("UnderlyingAction")
                    .on_press(move || underlying_taps.update(|n| *n += 1))
                    .child(text("UnderlyingAction")),
            )
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(6.0))
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label("OpenAppBar")
                            .on_press(move || active.set(1))
                            .child(text("OpenAppBar")),
                    )
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label("OpenMsg")
                            .on_press(move || active.set(2))
                            .child(text("OpenMsg")),
                    )
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label("OpenPwd")
                            .on_press(move || active.set(3))
                            .child(text("OpenPwd")),
                    )
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label("OpenToast")
                            .on_press(move || active.set(4))
                            .child(text("OpenToast")),
                    ),
            )
            .child(
                view()
                    .w(px(240.0))
                    .h(px(160.0))
                    .overflow_hidden()
                    .child(recurring_days_picker().label("RepeatDays"))
                    .child(
                        app_bar_prompt()
                            .open(move || Some(active.get() == 1))
                            .on_open_change(move |o: &bool| if !*o { active.set(0); })
                            .actions(vec![AppBarPromptAction::new("pin", "pin to start")]),
                    )
                    .child(
                        message_prompt()
                            .open(move || active.get() == 2)
                            .on_open_changed(move |o: &bool| if !*o { active.set(0); })
                            .title("MsgOverlayTitle"),
                    )
                    .child(
                        password_input_prompt()
                            .open(move || active.get() == 3)
                            .on_open_changed(move |o: &bool| if !*o { active.set(0); })
                            .title("PwdOverlayTitle"),
                    )
                    .child(
                        toast_prompt()
                            .open(move || active.get() == 4)
                            .on_open_changed(move |o: &bool| if !*o { active.set(0); })
                            .on_tapped(move || toast_taps.update(|n| *n += 1))
                            .title("ToastOverlayTitle")
                            .message("Banner active"),
                    ),
            )
    }

    fn first_overlay_bounds(app: &nsh_testing::Headless, marker: &str) -> Bounds<Points> {
        let leaf = app.screen().layout(marker).unwrap().unwrap();
        assert!(!leaf.clipped, "{marker} should not be clipped");
        let nodes = app.screen().layout_nodes();
        let by_id: std::collections::HashMap<_, _> = nodes.iter().map(|n| (n.id, n)).collect();
        let mut cur = nodes
            .iter()
            .find(|n| {
                (n.bounds.origin.x.0 - leaf.bounds.origin.x.0).abs() < 0.5
                    && (n.bounds.origin.y.0 - leaf.bounds.origin.y.0).abs() < 0.5
                    && (n.bounds.size.width.0 - leaf.bounds.size.width.0).abs() < 0.5
                    && (n.bounds.size.height.0 - leaf.bounds.size.height.0).abs() < 0.5
            })
            .expect("expected leaf layout node");
        let mut top = cur;
        while let Some(&p) = by_id.get(&cur.parent) {
            assert!(
                !p.clips || (p.bounds.size.width.0 - 240.0).abs() > 1.0,
                "overlay ancestor unexpectedly trapped in 240x160 container: {:?}",
                p.bounds
            );
            top = cur;
            cur = p;
        }
        top.bounds
    }

    #[test]
    fn toolkit_ext_overlays_position_and_size_across_full_viewport() {
        use std::time::Duration;

        use nsh_core::Size as Viewport;
        use nsh_engine::EngineConfig;
        use nsh_testing::Headless;

        let mut config = EngineConfig {
            viewport: Viewport::new(px(420.0), px(820.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<ExtOverlayBoundsHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();

        // 1. RecurringDaysPicker fills 420x820 with AppBar at bottom
        app.press("role:button[RepeatDays]").unwrap();
        app.wait_for("text:RECURRING DAYS").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        let b = first_overlay_bounds(&app, "text:RECURRING DAYS");
        assert_eq!((b.origin.x.0, b.origin.y.0), (0.0, 0.0));
        assert!((b.size.width.0 - 420.0).abs() < 0.5 && (b.size.height.0 - 820.0).abs() < 0.5);
        let cancel = app.screen().layout("role:button[cancel]").unwrap().unwrap();
        assert!(!cancel.clipped && cancel.bounds.origin.y.0 > 700.0);
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();

        // 2. AppBarPrompt covers 420x820 and docks menu item at bottom (not top-left!)
        app.press("role:button[OpenAppBar]").unwrap();
        app.wait_for("role:menuitem[pin to start]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        let b = first_overlay_bounds(&app, "role:menuitem[pin to start]");
        assert!((b.size.width.0 - 420.0).abs() < 0.5 && (b.size.height.0 - 820.0).abs() < 0.5);
        let item = app
            .screen()
            .layout("role:menuitem[pin to start]")
            .unwrap()
            .unwrap();
        assert!(item.bounds.origin.y.0 > 600.0, "AppBarPrompt item should dock at bottom: {:?}", item.bounds);
        assert!((item.bounds.size.width.0 - 420.0).abs() < 0.5);
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();

        // 3. MessagePrompt & PasswordInputPrompt fill 420x820 scrim
        for (btn, marker) in [
            ("OpenMsg", "text:msgoverlaytitle"),
            ("OpenPwd", "text:pwdoverlaytitle"),
        ] {
            app.press(&format!("role:button[{btn}]")).unwrap();
            app.wait_for(marker).unwrap();
            app.run_for(Duration::from_millis(220)).unwrap();
            let b = first_overlay_bounds(&app, marker);
            assert!((b.size.width.0 - 420.0).abs() < 0.5 && (b.size.height.0 - 820.0).abs() < 0.5);
            app.press_key("Escape").unwrap();
            app.run_for(Duration::from_millis(220)).unwrap();
        }

        // 4. ToastPrompt spans full 420 width at (0,0) and allows clicks underneath
        app.press("role:button[OpenToast]").unwrap();
        app.wait_for("role:alert[ToastOverlayTitle]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        let alert = app
            .screen()
            .layout("role:alert[ToastOverlayTitle]")
            .unwrap()
            .unwrap();
        assert!(
            alert.bounds.origin.x.0.abs() < 0.5
                && alert.bounds.origin.y.0.abs() < 0.5
                && (alert.bounds.size.width.0 - 420.0).abs() < 0.5
                && alert.bounds.size.height.0 < 120.0
        );
        app.press("role:button[UnderlyingAction]").unwrap();
        app.wait_for("text:under=1 toast=0").unwrap();
        app.press("role:alert[ToastOverlayTitle]").unwrap();
        app.wait_for("text:under=1 toast=1").unwrap();
    }
}
