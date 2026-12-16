//! Built-in Windows Phone 8.1 Alarms, Timer, Stopwatch & World Clock app (`alarms`).

use std::time::Duration;

use nsh_core::prelude::*;

use crate::{
    foundation::{
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::IconName,
        motion::transition_colors,
        typography,
    },
    kernel::{AppKernel, LiveTileUpdate, NotificationItem, active_kernel, use_app_kernel},
    theme::scoped_theme,
    tokens,
    ui::{
        actions::{button_danger, button_ghost, button_primary, button_secondary},
        choices::switch,
        contract_pickers::ringtone_chooser,
        fields::input,
        shells::{pivot, pivot_item},
    },
};

#[derive(Clone, Debug, PartialEq)]
struct AlarmEntry {
    id: u32,
    hour: u32,
    minute: u32,
    label: SharedString,
    days: SharedString,
    ringtone: SharedString,
    enabled: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct WorldCity {
    name: &'static str,
    tz_label: &'static str,
    utc_offset_mins: i32,
}

const WORLD_CITIES: &[WorldCity] = &[
    WorldCity {
        name: "Seattle",
        tz_label: "PST (UTC-8)",
        utc_offset_mins: -8 * 60,
    },
    WorldCity {
        name: "New York",
        tz_label: "EST (UTC-5)",
        utc_offset_mins: -5 * 60,
    },
    WorldCity {
        name: "London",
        tz_label: "GMT (UTC+0)",
        utc_offset_mins: 0,
    },
    WorldCity {
        name: "Berlin",
        tz_label: "CET (UTC+1)",
        utc_offset_mins: 60,
    },
    WorldCity {
        name: "Tokyo",
        tz_label: "JST (UTC+9)",
        utc_offset_mins: 9 * 60,
    },
    WorldCity {
        name: "Sydney",
        tz_label: "AEDT (UTC+11)",
        utc_offset_mins: 11 * 60,
    },
];

fn format_alarm_time(hour: u32, minute: u32, h24: bool) -> String {
    if h24 {
        format!("{hour:02}:{minute:02}")
    } else {
        let suffix = if hour < 12 { "AM" } else { "PM" };
        let h12 = match hour % 12 {
            0 => 12,
            h => h,
        };
        format!("{h12}:{minute:02} {suffix}")
    }
}

fn format_timer_mm_ss(total_secs: u32) -> String {
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{mins:02}:{secs:02}")
}

fn format_stopwatch_ms(ms: u64) -> String {
    let total_cs = ms / 10;
    let cs = total_cs % 100;
    let secs = (total_cs / 100) % 60;
    let mins = (total_cs / 6000) % 60;
    let hrs = total_cs / 360000;
    if hrs > 0 {
        format!("{hrs}:{mins:02}:{secs:02}.{cs:02}")
    } else {
        format!("{mins:02}:{secs:02}.{cs:02}")
    }
}

fn utc_minutes_today() -> i32 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use chrono::Timelike;
        let now = chrono::Utc::now();
        return (now.hour() as i32) * 60 + (now.minute() as i32);
    }
    #[cfg(target_arch = "wasm32")]
    {
        18 * 60 + 25
    }
}

fn local_clock_formatted(h24: bool) -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use chrono::Timelike;
        let now = chrono::Local::now();
        return format_alarm_time(now.hour(), now.minute(), h24);
    }
    #[cfg(target_arch = "wasm32")]
    {
        format_alarm_time(10, 25, h24)
    }
}

fn format_city_time(offset_mins: i32, h24: bool) -> (String, &'static str) {
    let base = utc_minutes_today();
    let shifted = base + offset_mins;
    let day_rel = if shifted < 0 {
        "Yesterday"
    } else if shifted >= 1440 {
        "Tomorrow"
    } else {
        "Today"
    };
    let mins_in_day = shifted.rem_euclid(1440) as u32;
    let h = mins_in_day / 60;
    let m = mins_in_day % 60;
    (format_alarm_time(h, m, h24), day_rel)
}

fn normalize_alarms_tab(tab: Option<&str>) -> SharedString {
    match tab.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("timer") => "timer".into(),
        Some("stopwatch") => "stopwatch".into(),
        Some("world clock") | Some("world-clock") | Some("clock") => "world clock".into(),
        _ => "alarms".into(),
    }
}

fn sync_alarms_tile(kernel: &AppKernel, list: &[AlarmEntry], h24: bool) {
    let active: Vec<&AlarmEntry> = list.iter().filter(|a| a.enabled).collect();
    let count = active.len() as u32;
    let next = active
        .first()
        .map(|a| format!("{} · {}", format_alarm_time(a.hour, a.minute, h24), a.label))
        .unwrap_or_else(|| "All alarms off".to_string());
    kernel.push_tile_update(
        "alarms",
        LiveTileUpdate::new()
            .count(count)
            .subtitle(next.clone())
            .back("Alarms", next),
    );
}

/// Props for [`AlarmsApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlarmsAppProps {
    /// Optional initial Pivot tab (`"alarms"`, `"timer"`, `"stopwatch"`, `"world clock"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`AlarmsApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlarmsAppEvent {
    /// Emitted when an alarm is enabled or disabled.
    AlarmToggled {
        /// Alarm identifier.
        id: u32,
        /// New enabled state.
        enabled: bool,
    },
    /// Emitted when the countdown timer reaches zero.
    TimerCompleted,
}

/// Windows Phone 8.1 Alarms, Timer, Stopwatch & World Clock app (`id: "alarms"`).
#[component]
pub fn AlarmsApp(props: AlarmsAppProps, cx: Scope<AlarmsAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let ver = kernel.use_version();
    let t = scoped_theme();

    let active_tab = signal(normalize_alarms_tab(
        props.initial_tab.get_untracked().as_deref(),
    ));

    // Alarms state
    let alarms = signal(vec![
        AlarmEntry {
            id: 1,
            hour: 7,
            minute: 0,
            label: "Wake up".into(),
            days: "Mon - Fri".into(),
            ringtone: "Nokia Tune".into(),
            enabled: true,
        },
        AlarmEntry {
            id: 2,
            hour: 8,
            minute: 30,
            label: "Weekend coffee".into(),
            days: "Sat, Sun".into(),
            ringtone: "Lumia Chime".into(),
            enabled: false,
        },
        AlarmEntry {
            id: 3,
            hour: 14,
            minute: 0,
            label: "Team standup".into(),
            days: "Weekdays".into(),
            ringtone: "Crystal".into(),
            enabled: true,
        },
    ]);
    let next_alarm_id = signal(4_u32);
    let add_open = signal(false);
    let draft_hour = signal(7_u32);
    let draft_minute = signal(30_u32);
    let draft_label = signal(SharedString::from("Morning alarm"));
    let draft_ringtone = signal(SharedString::from("Nokia Tune"));
    let ringtone_open = signal(false);
    let editing_alarm_id = signal(None::<u32>);

    // Timer state
    let timer_duration = signal(300_u32);
    let timer_remaining = signal(300_u32);
    let timer_running = signal(false);
    let timer_gen = signal(0_u64);

    let k_timer = kernel.clone();
    effect(move || {
        let running = timer_running.get();
        let rem = timer_remaining.get();
        let tick_gen = timer_gen.with_untracked(|g| g.wrapping_add(1));
        timer_gen.set(tick_gen);

        if running && rem > 0 && try_os().is_some() {
            let k_done = k_timer.clone();
            set_timeout(Duration::from_secs(1), move || {
                if timer_gen.try_get() != Some(tick_gen) || !timer_running.get_untracked() {
                    return;
                }
                let next = timer_remaining.get_untracked().saturating_sub(1);
                timer_remaining.set(next);
                if next == 0 {
                    timer_running.set(false);
                    play_sound(WpSound::Notify);
                    trigger_haptic(WpHaptic::Success);
                    let _ = k_done.notify(
                        NotificationItem::new(
                            "alarms",
                            "Timer finished",
                            "Countdown reached 00:00",
                        )
                        .icon(IconName::Timer),
                    );
                    cx.emit(AlarmsAppEvent::TimerCompleted);
                }
            });
        }
    });

    // Stopwatch state
    let sw_elapsed_ms = signal(0_u64);
    let sw_running = signal(false);
    let sw_laps = signal(Vec::<(u32, u64, u64)>::new());
    let sw_gen = signal(0_u64);

    effect(move || {
        let running = sw_running.get();
        let _elapsed = sw_elapsed_ms.get();
        let tick_gen = sw_gen.with_untracked(|g| g.wrapping_add(1));
        sw_gen.set(tick_gen);

        if running && try_os().is_some() {
            set_timeout(Duration::from_millis(50), move || {
                if sw_gen.try_get() != Some(tick_gen) || !sw_running.get_untracked() {
                    return;
                }
                sw_elapsed_ms.update(|ms| *ms = ms.saturating_add(50));
            });
        }
    });

    // World Clock state
    let pinned_cities = signal(vec!["Seattle", "New York", "London", "Tokyo"]);

    let k_alarms = kernel.clone();
    let alarms_panel = pivot_item().header("alarms").value("alarms").child(
        scroll().flex_1().min_h(px(0.0)).scrollbar(false).child(
            view()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_3))
                .pb(px(tokens::SPACE_6))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            typography::caption(text(move || {
                                let count = alarms.get().iter().filter(|a| a.enabled).count();
                                format!("{count} active alarms")
                            }))
                            .tabular_nums()
                            .text_color(move || t.subtle()),
                        )
                        .child(
                            button_primary(move || {
                                if add_open.get() {
                                    "cancel new"
                                } else {
                                    "+ new alarm"
                                }
                            })
                            .on_press(move || add_open.update(|o| *o = !*o)),
                        ),
                )
                .child({
                    let k_alarms_add = k_alarms.clone();
                    when(
                        move || add_open.get(),
                        move || {
                            let k_save = k_alarms_add.clone();
                            let k_save_disp = k_save.clone();
                        view()
                            .w_full()
                            .p(px(tokens::SPACE_3))
                            .bg(move || t.surface())
                            .border_2()
                            .border_color(move || t.accent())
                            .flex_col()
                            .gap(px(tokens::SPACE_3))
                            .child(
                                typography::kicker(text("ADD ALARM"))
                                    .text_color(move || t.accent()),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(tokens::SPACE_2))
                                    .child(button_secondary("- hr").on_press(move || {
                                        draft_hour.update(|h| *h = (*h + 23) % 24);
                                    }))
                                    .child(button_secondary("+ hr").on_press(move || {
                                        draft_hour.update(|h| *h = (*h + 1) % 24);
                                    }))
                                    .child(
                                        typography::title(text(move || {
                                            let _ = ver.get();
                                            let h24 = k_save_disp.settings().with_data(|d| d.h24);
                                            format_alarm_time(
                                                draft_hour.get(),
                                                draft_minute.get(),
                                                h24,
                                            )
                                        }))
                                        .tabular_nums()
                                        .text_color(move || t.foreground()),
                                    )
                                    .child(button_secondary("-5m").on_press(move || {
                                        draft_minute.update(|m| *m = (*m + 55) % 60);
                                    }))
                                    .child(button_secondary("+5m").on_press(move || {
                                        draft_minute.update(|m| *m = (*m + 5) % 60);
                                    })),
                            )
                            .child(
                                input()
                                    .accessibility_label("Alarm label")
                                    .placeholder("Alarm name...")
                                    .value(move || Some(draft_label.get()))
                                    .on_change(move |v: &SharedString| draft_label.set(v.clone())),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        button_ghost(move || {
                                            format!("ringtone: {}", draft_ringtone.get())
                                        })
                                        .on_press(
                                            move || {
                                                editing_alarm_id.set(None);
                                                ringtone_open.set(true);
                                            },
                                        ),
                                    )
                                    .child(button_primary("save alarm").on_press(move || {
                                        let id = next_alarm_id.get_untracked();
                                        next_alarm_id.set(id + 1);
                                        let lbl = draft_label.get_untracked();
                                        let entry = AlarmEntry {
                                            id,
                                            hour: draft_hour.get_untracked(),
                                            minute: draft_minute.get_untracked(),
                                            label: if lbl.trim().is_empty() {
                                                "Alarm".into()
                                            } else {
                                                lbl
                                            },
                                            days: "Every day".into(),
                                            ringtone: draft_ringtone.get_untracked(),
                                            enabled: true,
                                        };
                                        alarms.update(|list| list.push(entry));
                                        let h24 = k_save.settings().with_data(|d| d.h24);
                                        alarms.with_untracked(|list| {
                                            sync_alarms_tile(&k_save, list, h24);
                                        });
                                        add_open.set(false);
                                        play_sound(WpSound::Tap);
                                    })),
                            )
                        },
                    )
                })
                .child({
                    let k_alarms_dyn = k_alarms.clone();
                    dynamic(move || {
                        let _ = ver.get();
                        let h24 = k_alarms_dyn.settings().with_data(|d| d.h24);
                        let list = alarms.get();
                        view()
                            .w_full()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .children(list.into_iter().map({
                                let k_alarms_item = k_alarms_dyn.clone();
                                move |alarm| {
                                    let id_toggle = alarm.id;
                                    let id_ring = alarm.id;
                                    let id_del = alarm.id;
                                    let k_tog = k_alarms_item.clone();
                                    let k_del = k_alarms_item.clone();
                            let time_str = format_alarm_time(alarm.hour, alarm.minute, h24);
                            transition_colors(
                                view()
                                    .w_full()
                                    .p(px(tokens::SPACE_3))
                                    .bg(move || t.surface())
                                    .border(px(tokens::BORDER))
                                    .border_color(move || {
                                        if alarm.enabled {
                                            t.accent()
                                        } else {
                                            t.border()
                                        }
                                    })
                                    .flex_col()
                                    .gap(px(tokens::SPACE_2)),
                            )
                            .child(
                                view()
                                    .w_full()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(tokens::SPACE_3))
                                    .child(
                                        view()
                                            .flex_1()
                                            .min_w(px(0.0))
                                            .flex_col()
                                            .child(
                                                typography::header(text(time_str))
                                                    .tabular_nums()
                                                    .text_color(move || {
                                                        if alarm.enabled {
                                                            t.foreground()
                                                        } else {
                                                            t.subtle()
                                                        }
                                                    }),
                                            )
                                            .child(
                                                typography::body(text(format!(
                                                    "{} · {}",
                                                    alarm.label, alarm.days
                                                )))
                                                .text_color(move || t.subtle()),
                                            ),
                                    )
                                    .child(
                                        view().w(px(76.0)).flex_shrink_0().child(
                                            switch()
                                                .accessibility_label(format!(
                                                    "Toggle {}",
                                                    alarm.label
                                                ))
                                                .show_state_label(false)
                                                .checked(move || Some(alarm.enabled))
                                                .on_change(move |next: &bool| {
                                                    alarms.update(|items| {
                                                        if let Some(a) = items
                                                            .iter_mut()
                                                            .find(|x| x.id == id_toggle)
                                                        {
                                                            a.enabled = *next;
                                                        }
                                                    });
                                                    alarms.with_untracked(|items| {
                                                        sync_alarms_tile(&k_tog, items, h24);
                                                    });
                                                    cx.emit(AlarmsAppEvent::AlarmToggled {
                                                        id: id_toggle,
                                                        enabled: *next,
                                                    });
                                                }),
                                        ),
                                    ),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        button_ghost(format!("ringtone: {}", alarm.ringtone))
                                            .on_press(move || {
                                                editing_alarm_id.set(Some(id_ring));
                                                ringtone_open.set(true);
                                            }),
                                    )
                                    .child(button_ghost("delete").on_press(move || {
                                        alarms.update(|items| items.retain(|x| x.id != id_del));
                                        alarms.with_untracked(|items| {
                                            sync_alarms_tile(&k_del, items, h24);
                                        });
                                    })),
                            )
                        }}))
                        .into_element()
                })}),
        ),
    );

    let timer_panel = pivot_item().header("timer").value("timer").child(
        scroll().flex_1().min_h(px(0.0)).scrollbar(false).child(
            view()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_4))
                .pb(px(tokens::SPACE_6))
                .child(
                    view()
                        .w_full()
                        .px(px(tokens::SPACE_4))
                        .py(px(tokens::SPACE_6))
                        .bg(move || t.surface())
                        .border_2()
                        .border_color(move || {
                            if timer_running.get() {
                                t.accent()
                            } else {
                                t.border()
                            }
                        })
                        .flex_col()
                        .items_center()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            typography::panorama_title(text(move || {
                                format_timer_mm_ss(timer_remaining.get())
                            }))
                            .tabular_nums()
                            .text_color(move || t.foreground()),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_2))
                                .child(
                                    button_primary(move || {
                                        if timer_running.get() {
                                            "pause"
                                        } else {
                                            "start"
                                        }
                                    })
                                    .on_press(move || {
                                        if timer_remaining.get_untracked() == 0 {
                                            timer_remaining.set(timer_duration.get_untracked());
                                        }
                                        timer_running.update(|r| *r = !*r);
                                        play_sound(WpSound::Tap);
                                    }),
                                )
                                .child(button_secondary("reset").on_press(move || {
                                    timer_running.set(false);
                                    timer_remaining.set(timer_duration.get_untracked());
                                    play_sound(WpSound::Tap);
                                })),
                        ),
                )
                .child(
                    view()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            typography::kicker(text("QUICK PRESETS"))
                                .text_color(move || t.subtle()),
                        )
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .gap(px(tokens::SPACE_2))
                                .children(
                                    [
                                        ("1 min", 60),
                                        ("3 min", 180),
                                        ("5 min", 300),
                                        ("10 min", 600),
                                        ("15 min", 900),
                                    ]
                                    .into_iter()
                                    .map(|(lbl, secs)| {
                                        button_secondary(lbl).on_press(move || {
                                            timer_running.set(false);
                                            timer_duration.set(secs);
                                            timer_remaining.set(secs);
                                        })
                                    }),
                                ),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .gap(px(tokens::SPACE_2))
                        .child(button_ghost("-1m").on_press(move || {
                            let next = timer_remaining.get_untracked().saturating_sub(60).max(30);
                            timer_duration.set(next);
                            timer_remaining.set(next);
                        }))
                        .child(button_ghost("+1m").on_press(move || {
                            let next = (timer_remaining.get_untracked() + 60).min(3600);
                            timer_duration.set(next);
                            timer_remaining.set(next);
                        })),
                ),
        ),
    );

    let stopwatch_panel = pivot_item().header("stopwatch").value("stopwatch").child(
        scroll().flex_1().min_h(px(0.0)).scrollbar(false).child(
            view()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_4))
                .pb(px(tokens::SPACE_6))
                .child(
                    view()
                        .w_full()
                        .px(px(tokens::SPACE_4))
                        .py(px(tokens::SPACE_6))
                        .bg(move || t.surface())
                        .border_2()
                        .border_color(move || {
                            if sw_running.get() {
                                t.accent()
                            } else {
                                t.border()
                            }
                        })
                        .flex_col()
                        .items_center()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            typography::header(text(move || {
                                format_stopwatch_ms(sw_elapsed_ms.get())
                            }))
                            .tabular_nums()
                            .text_color(move || t.foreground()),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_2))
                                .child(
                                    button_primary(
                                        move || {
                                            if sw_running.get() { "stop" } else { "start" }
                                        },
                                    )
                                    .on_press(move || {
                                        sw_running.update(|r| *r = !*r);
                                        play_sound(WpSound::Tap);
                                    }),
                                )
                                .child(button_secondary("lap").on_press(move || {
                                    let total = sw_elapsed_ms.get_untracked();
                                    sw_laps.update(|laps| {
                                        let prev = laps.first().map(|l| l.2).unwrap_or(0);
                                        let split = total.saturating_sub(prev);
                                        let num = (laps.len() as u32) + 1;
                                        laps.insert(0, (num, split, total));
                                    });
                                    play_sound(WpSound::Tap);
                                }))
                                .child(button_danger("reset").on_press(move || {
                                    sw_running.set(false);
                                    sw_elapsed_ms.set(0);
                                    sw_laps.set(Vec::new());
                                })),
                        ),
                )
                .child(dynamic(move || {
                    let laps = sw_laps.get();
                    if laps.is_empty() {
                        return typography::caption(text("press lap to record split times"))
                            .text_color(move || t.subtle())
                            .into_element();
                    }
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_1))
                        .children(laps.into_iter().map(move |(idx, split, total)| {
                            view()
                                .w_full()
                                .p(px(tokens::SPACE_3))
                                .bg(move || t.surface())
                                .border_1()
                                .border_color(move || t.border())
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    typography::body(text(format!("Lap {idx}")))
                                        .tabular_nums()
                                        .text_color(move || t.foreground()),
                                )
                                .child(
                                    typography::caption(text(format!(
                                        "+{} · {}",
                                        format_stopwatch_ms(split),
                                        format_stopwatch_ms(total)
                                    )))
                                    .tabular_nums()
                                    .text_color(move || t.accent()),
                                )
                        }))
                        .into_element()
                })),
        ),
    );

    let k_wc = kernel.clone();
    let world_clock_panel = pivot_item()
        .header("world clock")
        .value("world clock")
        .child(
            scroll().flex_1().min_h(px(0.0)).scrollbar(false).child(
                view()
                    .w_full()
                    .flex_col()
                    .gap(px(tokens::SPACE_3))
                    .pb(px(tokens::SPACE_6))
                    .child(
                        view()
                            .w_full()
                            .p(px(tokens::SPACE_3))
                            .bg(move || t.surface())
                            .border_l(px(tokens::ACCENT_BAR))
                            .border_color(move || t.accent())
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                view()
                                    .flex_col()
                                    .child(
                                        typography::kicker(text("LOCAL TIME"))
                                            .text_color(move || t.accent()),
                                    )
                                    .child(
                                        typography::subtitle(text("This Phone"))
                                            .text_color(move || t.foreground()),
                                    ),
                            )
                            .child({
                                let k_wc_local = k_wc.clone();
                                typography::title(text(move || {
                                    let _ = ver.get();
                                    let h24 = k_wc_local.settings().with_data(|d| d.h24);
                                    local_clock_formatted(h24)
                                }))
                                .tabular_nums()
                                .text_color(move || t.foreground())
                            }),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(tokens::SPACE_1))
                            .children(WORLD_CITIES.iter().map(move |city| {
                                let name = city.name;
                                button_ghost(format!("toggle {name}")).on_press(move || {
                                    pinned_cities.update(|list| {
                                        if let Some(pos) = list.iter().position(|c| *c == name) {
                                            list.remove(pos);
                                        } else {
                                            list.push(name);
                                        }
                                    });
                                })
                            })),
                    )
                    .child({
                        let k_wc_dyn = k_wc.clone();
                        dynamic(move || {
                            let _ = ver.get();
                            let h24 = k_wc_dyn.settings().with_data(|d| d.h24);
                        let active = pinned_cities.get();
                        view()
                            .w_full()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .children(
                                WORLD_CITIES
                                    .iter()
                                    .filter(|c| active.contains(&c.name))
                                    .map(move |city| {
                                        let (t_str, day_lbl) =
                                            format_city_time(city.utc_offset_mins, h24);
                                        view()
                                            .w_full()
                                            .p(px(tokens::SPACE_3))
                                            .bg(move || t.surface())
                                            .border(px(tokens::BORDER))
                                            .border_color(move || t.border())
                                            .flex_row()
                                            .items_center()
                                            .justify_between()
                                            .child(
                                                view()
                                                    .flex_col()
                                                    .child(
                                                        typography::subtitle(text(city.name))
                                                            .text_color(move || t.foreground()),
                                                    )
                                                    .child(
                                                        typography::caption(text(format!(
                                                            "{day_lbl} · {}",
                                                            city.tz_label
                                                        )))
                                                        .text_color(move || t.subtle()),
                                                    ),
                                            )
                                            .child(
                                                typography::title(text(t_str))
                                                    .tabular_nums()
                                                    .text_color(move || t.accent()),
                                            )
                                    }),
                            )
                            .into_element()
                    })}),
            ),
        );

    let k_ring = kernel.clone();

    view()
        .relative()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .child(
            pivot()
                .title("ALARMS")
                .active(move || Some(active_tab.get()))
                .on_change(move |v: &SharedString| active_tab.set(v.clone()))
                .child(alarms_panel)
                .child(timer_panel)
                .child(stopwatch_panel)
                .child(world_clock_panel),
        )
        .child(
            ringtone_chooser()
                .open(move || Some(ringtone_open.get()))
                .selected(move || Some(draft_ringtone.get()))
                .on_open_change(move |o: &bool| ringtone_open.set(*o))
                .on_pick(move |tone_id: &SharedString| {
                    ringtone_open.set(false);
                    if let Some(alarm_id) = editing_alarm_id.get_untracked() {
                        alarms.update(|list| {
                            if let Some(a) = list.iter_mut().find(|x| x.id == alarm_id) {
                                a.ringtone = tone_id.clone();
                            }
                        });
                    } else {
                        draft_ringtone.set(tone_id.clone());
                    }
                    let _ = k_ring.notify(
                        NotificationItem::new(
                            "alarms",
                            "Ringtone updated",
                            format!("Alarm sound set to {tone_id}"),
                        )
                        .icon(IconName::Bell),
                    );
                })
                .on_cancel(move || ringtone_open.set(false)),
        )
}

/// Registers [`AlarmsApp`] in `registry`.
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<AlarmsApp>();
}
