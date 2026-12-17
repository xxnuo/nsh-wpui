//! Extended Windows Phone controls ported directly from the original Visual Studio
//! library source repositories (`thirdparty/WindowsPhoneToolkit` & `thirdparty/Coding4FunToolkit`):
//!
//! - **WPToolkit (`Microsoft.Phone.Controls.Toolkit`)**: [`LoopingSelector`],
//!   [`RecurringDaysPicker`] (+ [`summarize_days_of_week`]), [`SpeechTextBox`],
//!   and [`RelativeTimeText`] (+ [`format_wp_relative_time`]).
//! - **Coding4Fun Toolkit (`Coding4Fun.Toolkit.Controls`)**: [`ColorHexagonPicker`],
//!   [`ChatBubbleTextBox`], [`AppBarPrompt`], [`ProgressOverlay`], [`MetroFlow`],
//!   [`TileNotification`], and [`MemoryCounter`].

use nsh_core::{
    PointerEvents, TouchEvent, TouchPhase, TransformKind,
    element::{Painter, canvas, overlay},
    prelude::*,
};

use crate::{
    foundation::{
        drag_scroll::{claim_pointer, release_pointer, wp_scroll},
        feedback::{WpSound, play_sound},
        icons::{IconName, icon},
        motion::{
            WpPresence, press_tilt, transition_colors, trigger_wp_layout_spring,
            wp_perspective_stage,
        },
        typography,
    },
    theme::{Theme, ThemeMode, WpAccent, WpThemeHandle, scoped_theme, swatch_from_hsv},
    tokens,
    ui::{
        feedback::performance_progress_bar,
        fields::{SelectItem, field, input},
        shells::{app_bar_button, application_bar},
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
    let drag_state = signal(None::<(u32, f32)>);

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
        cx.emit(LoopingSelectorEvent::Change(next_val));
    };

    view()
        .flex_col()
        .items_center()
        .gap(move || px(props.item_margin.get().max(2.0)))
        .on_touch(move |ev: &TouchEvent| {
            if !is_expanded.get_untracked() {
                return;
            }
            let Some(pt) = ev.points.first() else {
                return;
            };
            let y = f32::from(pt.page.y);
            let step_px = (props.item_size.get_untracked().max(56.0) * 0.55).max(32.0);
            match ev.phase {
                TouchPhase::Start => {
                    claim_pointer(pt.id);
                    drag_state.set(Some((pt.id, y)));
                }
                TouchPhase::Move => {
                    if let Some((pid, last_y)) = drag_state.get_untracked()
                        && pid == pt.id
                    {
                        let dy = y - last_y;
                        if dy.abs() >= step_px {
                            let items_len = props.items.with_untracked(Vec::len);
                            if items_len > 1 {
                                let cur = active_index.get_untracked() as isize;
                                let delta = if dy < 0.0 { 1 } else { -1 };
                                let next = (cur + delta).rem_euclid(items_len as isize) as usize;
                                select_index(next);
                                drag_state.set(Some((pid, y)));
                            }
                        }
                    }
                }
                TouchPhase::End | TouchPhase::Cancel => {
                    if let Some((pid, _)) = drag_state.get_untracked()
                        && pid == pt.id
                    {
                        release_pointer(pid);
                        drag_state.set(None);
                    }
                }
            }
        })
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
        return SharedString::from("only once");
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
        return SharedString::from("only once");
    }
    if count == 7 {
        return SharedString::from("every day");
    }
    let weekdays_only = flags[1] && flags[2] && flags[3] && flags[4] && flags[5] && !flags[0] && !flags[6];
    if weekdays_only {
        return SharedString::from("weekdays");
    }
    let weekends_only = flags[0] && flags[6] && count == 2;
    if weekends_only {
        return SharedString::from("weekends");
    }
    let parts: Vec<&str> = WEEK_DAYS
        .iter()
        .enumerate()
        .filter(|(i, _)| flags[*i])
        .map(|(_, (_, short))| *short)
        .collect();
    parts.join(", ").into()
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
                    .unwrap_or_else(|| SharedString::from("repeats"))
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
                            .unwrap_or_else(|| SharedString::from("repeats"))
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
        .child(overlay().child(when(
            move || presence.mounted.get(),
            move || {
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
                                    .children(WEEK_DAYS.iter().map(|(full, _)| {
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
                                                .label(day_name.clone())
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
                                        .child(typography::title(text(day_name)).text_color(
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
                                        .label("done")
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
                                        .label("cancel")
                                        .icon(IconName::Close)
                                        .on_press(move || open.set(false)),
                                ),
                        ),
                )
            },
        )))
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
                    .disabled(is_disabled)
                    .on_change(move |v: &SharedString| {
                        if props.value.get_untracked().is_none() {
                            own_val.set(v.clone());
                        }
                        cx.emit(SpeechTextBoxEvent::Change(v.clone()));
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
        return SharedString::from("just now");
    }
    let mins = s / 60;
    if mins == 1 {
        return SharedString::from("about a minute ago");
    }
    if mins < 60 {
        return format!("{mins} minutes ago").into();
    }
    let hrs = mins / 60;
    if hrs == 1 {
        return SharedString::from("about an hour ago");
    }
    if hrs < 24 {
        return format!("{hrs} hours ago").into();
    }
    let days = hrs / 24;
    if days == 1 {
        return SharedString::from("yesterday");
    }
    if days < 30 {
        return format!("{days} days ago").into();
    }
    let months = days / 30;
    if months == 1 {
        return SharedString::from("about a month ago");
    }
    if months < 12 {
        return format!("{months} months ago").into();
    }
    SharedString::from("over a year ago")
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
}

/// Coding4Fun Toolkit `ChatBubbleTextBox`
/// (`Coding4Fun.Toolkit.Controls.ChatBubbleTextBox`): Windows Phone messaging
/// input box with integrated triangular speech-bubble tail.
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

    let render_tail = move |upper: bool| {
        let align_right = matches!(
            dir.get(),
            ChatBubbleDirection::LowerRight | ChatBubbleDirection::UpperRight
        );
        view()
            .w_full()
            .px(px(tokens::SPACE_4))
            .flex_row()
            .style_when(move || align_right, |s| s.justify_end())
            .style_when(move || !align_right, |s| s.justify_start())
            .child(
                canvas(move || {
                    let w = 14.0_f32;
                    let h = 10.0_f32;
                    let fill_c = resolve_canvas_color(
                        t,
                        if is_disabled() {
                            t.disabled()
                        } else {
                            t.control_border()
                        },
                    );
                    let mut p = Painter::new().fill_color(fill_c).begin_path();
                    if upper {
                        if align_right {
                            p = p
                                .move_to(px(w), px(0.0))
                                .line_to(px(w), px(h))
                                .line_to(px(0.0), px(h));
                        } else {
                            p = p
                                .move_to(px(0.0), px(0.0))
                                .line_to(px(w), px(h))
                                .line_to(px(0.0), px(h));
                        }
                    } else if align_right {
                        p = p
                            .move_to(px(0.0), px(0.0))
                            .line_to(px(w), px(0.0))
                            .line_to(px(w), px(h));
                    } else {
                        p = p
                            .move_to(px(0.0), px(0.0))
                            .line_to(px(w), px(0.0))
                            .line_to(px(0.0), px(h));
                    }
                    p.close_path().fill().finish()
                })
                .w(px(14.0))
                .h(px(10.0)),
            )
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
            move || render_tail(true),
        ))
        .child(
            input()
                .placeholder(move || props.hint.get())
                .value(move || Some(cur_val.get()))
                .disabled(is_disabled)
                .on_change(move |v: &SharedString| {
                    if props.value.get_untracked().is_none() {
                        own_val.set(v.clone());
                    }
                    cx.emit(ChatBubbleTextBoxEvent::Change(v.clone()));
                }),
        )
        .child(when(
            move || {
                matches!(
                    dir.get(),
                    ChatBubbleDirection::LowerLeft | ChatBubbleDirection::LowerRight
                )
            },
            move || render_tail(false),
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

    overlay().child(when(
        move || presence.mounted.get(),
        move || {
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
                        .py(px(tokens::SPACE_2))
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
                )
        },
    ))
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

    view()
        .w_full()
        .h(move || px(props.height.get().max(80.0)))
        .flex_row()
        .items_stretch()
        .gap(px(tokens::SPACE_2))
        .child(dynamic(move || {
            let items = props.items.get();
            let cur = active_idx.get() as usize;
            let mut row = view()
                .size_full()
                .flex_row()
                .items_stretch()
                .gap(px(tokens::SPACE_2));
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
                                .bg(move || t.chrome().opacity(0.85))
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
                    typography::subheader(text(format!("{c}")))
                        .tabular_nums()
                        .text_color(fg_col)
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
                .bg(move || t.chrome())
                .border_1()
                .border_color(move || t.accent())
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_2))
                .child(
                    typography::kicker(text("MEM")).text_color(move || t.accent()),
                )
                .child(
                    typography::caption(text(move || {
                        format!(
                            "{:.1} MB / peak {:.1} MB",
                            props.current_mb.get().max(0.0),
                            props.peak_mb.get().max(0.0)
                        )
                    }))
                    .tabular_nums()
                    .text_color(move || t.foreground()),
                )
        },
    ))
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
        .register::<ColorHexagonPicker>()
        .register::<ChatBubbleTextBox>()
        .register::<AppBarPrompt>()
        .register::<ProgressOverlay>()
        .register::<MetroFlow>()
        .register::<TileNotification>()
        .register::<MemoryCounter>();
}
