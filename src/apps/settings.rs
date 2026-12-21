//! Windows Phone built-in **Settings** system hub (`SettingsApp`),
//! backed live by [`AppKernel`](crate::kernel::AppKernel) and [`SettingsStore`](crate::kernel::SettingsStore).

use nsh_core::prelude::*;

use crate::{
    SliderValue,
    foundation::{
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        motion::press_tilt,
        shorthand::ButtonVariant,
        typography,
    },
    kernel::{AppKernel, NotificationItem, SettingsData, active_kernel, use_app_kernel},
    theme::{Theme, ThemeMode, WpAccent, scoped_theme},
    tokens,
    ui::{
        actions::button,
        choices::{slider, switch},
        contract_pickers::ringtone_chooser,
        fields::input,
        pickers::{SelectItem, SelectValue, list_picker},
        shells::{pivot, pivot_item},
        soft_input::pin_pad,
    },
};

/// Props of [`SettingsApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SettingsAppProps {
    /// Optional initial Pivot tab (`"system"` / `"applications"`) or settings section id.
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`SettingsApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SettingsAppEvent {
    /// Emitted when the user requests to close Settings.
    Close,
}

#[derive(Clone, Copy)]
struct SettingsCategoryMeta {
    id: &'static str,
    title: &'static str,
}

const SYSTEM_CATEGORIES: &[SettingsCategoryMeta] = &[
    SettingsCategoryMeta {
        id: "ringtones+sounds",
        title: "ringtones+sounds",
    },
    SettingsCategoryMeta {
        id: "start+theme",
        title: "start+theme",
    },
    SettingsCategoryMeta {
        id: "email+accounts",
        title: "email+accounts",
    },
    SettingsCategoryMeta {
        id: "lock screen",
        title: "lock screen",
    },
    SettingsCategoryMeta {
        id: "wi-fi",
        title: "wi-fi",
    },
    SettingsCategoryMeta {
        id: "bluetooth",
        title: "bluetooth",
    },
    SettingsCategoryMeta {
        id: "airplane mode",
        title: "airplane mode",
    },
    SettingsCategoryMeta {
        id: "cellular+SIM",
        title: "cellular+SIM",
    },
    SettingsCategoryMeta {
        id: "notifications+actions",
        title: "notifications+actions",
    },
    SettingsCategoryMeta {
        id: "display",
        title: "brightness+display",
    },
    SettingsCategoryMeta {
        id: "battery saver",
        title: "battery saver",
    },
    SettingsCategoryMeta {
        id: "storage sense",
        title: "storage sense",
    },
    SettingsCategoryMeta {
        id: "date+time",
        title: "date+time",
    },
    SettingsCategoryMeta {
        id: "region+units",
        title: "language+region",
    },
    SettingsCategoryMeta {
        id: "keyboard",
        title: "keyboard",
    },
    SettingsCategoryMeta {
        id: "kids corner",
        title: "kid's corner",
    },
    SettingsCategoryMeta {
        id: "cortana",
        title: "cortana",
    },
    SettingsCategoryMeta {
        id: "phone update",
        title: "phone update",
    },
    SettingsCategoryMeta {
        id: "about",
        title: "about",
    },
];

#[derive(Clone, Copy)]
struct AppSettingEntry {
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
}

const APP_SETTINGS: &[AppSettingEntry] = &[
    AppSettingEntry {
        id: "phone",
        title: "phone",
        subtitle: "voicemail, speed dial, call forwarding",
    },
    AppSettingEntry {
        id: "messaging",
        title: "messaging",
        subtitle: "SMS delivery confirmation, MMS group text",
    },
    AppSettingEntry {
        id: "outlook",
        title: "email+accounts",
        subtitle: "Outlook, Exchange ActiveSync, calendar sync",
    },
    AppSettingEntry {
        id: "people",
        title: "people",
        subtitle: "contact sort order, rooms & social feeds",
    },
    AppSettingEntry {
        id: "photos",
        title: "photos+camera",
        subtitle: "auto upload, lens defaults, tap-to-capture",
    },
    AppSettingEntry {
        id: "music",
        title: "music+videos",
        subtitle: "Xbox Music cloud collection, Zune playback",
    },
    AppSettingEntry {
        id: "games",
        title: "games",
        subtitle: "connect with Xbox Live achievements",
    },
    AppSettingEntry {
        id: "ie",
        title: "internet explorer",
        subtitle: "website preference, reading view, address bar",
    },
    AppSettingEntry {
        id: "maps",
        title: "maps",
        subtitle: "offline maps, voice navigation units",
    },
    AppSettingEntry {
        id: "office",
        title: "office",
        subtitle: "OneDrive documents & OneNote sync",
    },
    AppSettingEntry {
        id: "store",
        title: "store",
        subtitle: "auto-update apps over Wi-Fi",
    },
];

fn category_summary(id: &str, data: &SettingsData, kernel: &AppKernel) -> SharedString {
    match id {
        "start+theme" => {
            let mode = match data.theme {
                ThemeMode::Dark => "dark",
                ThemeMode::Light => "light",
            };
            format!("{mode} / {}", data.accent.name()).into()
        }
        "lock screen" => {
            let pin_txt = if data.lock_pin.is_some() {
                "PIN on"
            } else {
                "PIN off"
            };
            let kc_txt = if data.kids_corner {
                "Kid's Corner on"
            } else {
                "Kid's Corner off"
            };
            format!("{pin_txt}, {kc_txt}").into()
        }
        "ringtones+sounds" => {
            let vib = if data.vibrate { "vibrate on" } else { "vibrate off" };
            format!("{} • ringer {}/30", vib, data.ringer_volume).into()
        }
        "email+accounts" => "Outlook (Lumia) • synced".into(),
        "wi-fi" => {
            if data.airplane {
                "off (airplane mode)".into()
            } else if data.wifi {
                "Lumia-5G".into()
            } else {
                "off".into()
            }
        }
        "bluetooth" => {
            if data.bluetooth {
                "on • Nokia Purity Pro".into()
            } else {
                "off".into()
            }
        }
        "airplane mode" => {
            if data.airplane {
                "on".into()
            } else {
                "off".into()
            }
        }
        "cellular+SIM" => {
            if data.airplane {
                "radios suspended".into()
            } else if data.cellular {
                "data on • 4G LTE".into()
            } else {
                "data off".into()
            }
        }
        "notifications+actions" => format!(
            "{} quick actions{}",
            data.quick_actions.len(),
            if data.quiet_hours { " • quiet hours" } else { "" }
        )
        .into(),
        "display" => {
            let pct = (data.brightness * 100.0).round() as u32;
            format!("{pct}% brightness").into()
        }
        "battery saver" => {
            if data.battery_saver {
                "on".into()
            } else {
                "off".into()
            }
        }
        "storage sense" => {
            let u = kernel.vfs().usage_by_category();
            format!("phone storage: {} used", format_bytes(u.total)).into()
        }
        "date+time" => {
            if data.h24 {
                "24-hour clock".into()
            } else {
                "12-hour clock".into()
            }
        }
        "region+units" => {
            if data.units.as_ref() == "metric" {
                "English (US) • metric".into()
            } else {
                "English (US) • imperial".into()
            }
        }
        "keyboard" => "English (US) • Word Flow".into(),
        "kids corner" => {
            if data.kids_corner {
                "on".into()
            } else {
                "off".into()
            }
        }
        "cortana" => {
            if data.location {
                "on • location enabled".into()
            } else {
                "location off".into()
            }
        }
        "phone update" => "your phone is up to date".into(),
        "about" => "Windows Phone (Metro & Modern UI) • Lumia 930".into(),
        _ => "".into(),
    }
}

fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_048_576 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else if bytes >= 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

fn current_clock_preview(h24: bool) -> SharedString {
    let ms = nsh_core::time::unix_ms();
    let utc = chrono::DateTime::from_timestamp_millis(ms as i64).unwrap_or_default();
    #[cfg(not(target_arch = "wasm32"))]
    let now = {
        use chrono::TimeZone;
        chrono::Local.from_utc_datetime(&utc.naive_utc())
    };
    #[cfg(target_arch = "wasm32")]
    let now = utc;
    if h24 {
        now.format("%H:%M  •  %A, %B %d").to_string().into()
    } else {
        now.format("%-I:%M %p  •  %A, %B %d").to_string().into()
    }
}

fn wp_list_row(
    t: crate::theme::WpThemeHandle,
    title: impl Into<SharedString>,
    subtitle_fn: impl Fn() -> SharedString + 'static,
    on_press: impl Fn() + 'static,
) -> View {
    let label_s: SharedString = title.into();
    let label_disp = label_s.clone();
    view()
        .role(AccessibilityRole::Button)
        .label(label_s)
        .focusable(true)
        .cursor_pointer()
        .w_full()
        .py(px(8.0))
        .flex_col()
        .gap(px(2.0))
        .hover(|s| s.bg(move || t.foreground().opacity(0.05)))
        .active(|s| press_tilt(s, || false))
        .on_press(move || {
            play_sound(WpSound::Tap);
            on_press();
        })
        .child(
            typography::title(text(label_disp))
                .text_size(px(24.0))
                .line_height(px(30.0))
                .text_color(move || t.foreground()),
        )
        .child(
            typography::body(text(subtitle_fn))
                .text_size(px(13.0))
                .text_color(move || t.subtle()),
        )
}

fn flat_choice(
    t: crate::theme::WpThemeHandle,
    label: &'static str,
    selected: impl Fn() -> bool + 'static,
    on_press: impl Fn() + 'static,
) -> View {
    let sel_bg = std::rc::Rc::new(selected);
    let sel_fg = sel_bg.clone();
    view()
        .role(AccessibilityRole::Button)
        .label(label)
        .focusable(true)
        .cursor_pointer()
        .min_h(px(38.0))
        .px(px(tokens::SPACE_4))
        .py(px(tokens::SPACE_2))
        .bg(move || {
            if sel_bg() {
                t.accent()
            } else {
                t.inset()
            }
        })
        .flex_row()
        .items_center()
        .justify_center()
        .active(|s| press_tilt(s, || false))
        .on_press(move || {
            play_sound(WpSound::Tap);
            trigger_haptic(WpHaptic::Selection);
            on_press();
        })
        .child(
            typography::body(text(label))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || {
                    if sel_fg() {
                        t.on_accent()
                    } else {
                        t.foreground()
                    }
                }),
        )
}

fn section_heading(t: crate::theme::WpThemeHandle, label: &'static str) -> impl IntoElement {
    typography::caption(text(label))
        .text_size(px(13.0))
        .text_color(move || t.subtle())
}

/// Complete Windows Phone **Settings** hub wired to `AppKernel.settings()`
/// and authentic hardware Back key navigation.
#[component]
pub fn SettingsApp(props: SettingsAppProps, _cx: Scope<SettingsAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let ver = kernel.use_version();
    let t = scoped_theme();

    let init = props.initial_tab.get_untracked();
    let mut init_stack: Vec<SharedString> = Vec::new();
    if let Some(tab) = init.as_ref() {
        let lower = tab.to_lowercase();
        if let Some(cat) = SYSTEM_CATEGORIES
            .iter()
            .find(|c| c.id.eq_ignore_ascii_case(&lower))
        {
            init_stack.push(SharedString::from(cat.id));
        } else if lower == "accents" {
            init_stack.push(SharedString::from("start+theme"));
            init_stack.push(SharedString::from("accents"));
        }
    }
    let initial_pivot = match init.as_deref() {
        Some("applications") | Some("apps") => SharedString::from("applications"),
        _ => SharedString::from("system"),
    };

    let page_stack = signal(init_stack);
    let pin_editor_open = signal(false);
    let ringtone_open = signal(false);

    let push_page = move |id: &str| {
        let mut stack = page_stack.get_untracked();
        stack.push(SharedString::from(id.to_owned()));
        page_stack.set(stack);
    };

    let pop_page = move || -> bool {
        let mut stack = page_stack.get_untracked();
        if stack.pop().is_some() {
            page_stack.set(stack);
            pin_editor_open.set(false);
            true
        } else {
            false
        }
    };

    kernel.use_back_handler(move || pop_page());

    let connected_wifi = signal(SharedString::from("Lumia-5G"));
    let connected_bt = signal(SharedString::from("Nokia Purity Pro"));
    let cellular_speed = signal(SharedString::from("4G LTE"));
    let word_flow_enabled = signal(true);
    let auto_correct_enabled = signal(true);
    let voice_cortana = signal(true);
    let notif_sound_idx = signal(0usize);
    let update_status = signal(SharedString::from("Last checked today at 09:41"));

    let k_sub = kernel.clone();
    let render_subpage = move |page_id: SharedString| -> AnyElement {
        let k = k_sub.clone();
        let settings = k.settings();
        let pid = page_id.to_string();

        if let Some(app_id) = pid.strip_prefix("app-info:") {
            let app_id_owned = app_id.to_string();
            let app_id_hdr = app_id_owned.clone();
            let m = k.lifecycle().manifest(&app_id_owned);
            let title_text = m
                .as_ref()
                .map(|x| x.name.clone())
                .unwrap_or_else(|| SharedString::from(app_id_owned.clone()));
            let cat_text = m
                .as_ref()
                .map(|x| format!("{:?}", x.category).to_lowercase())
                .unwrap_or_else(|| "system".to_string());
            let removable = m.as_ref().is_some_and(|x| x.removable);
            let pinned = k.tiles().is_pinned(&app_id_owned);
            let k_pin = k.clone();
            let k_uninst = k.clone();
            let k_launch = k.clone();
            let id_pin = app_id_owned.clone();
            let id_uninst = app_id_owned.clone();
            let id_open = app_id_owned;

            return view()
                .size_full()
                .flex_col()
                .bg(move || t.background())
                .text_color(move || t.foreground())
                .px(px(tokens::SPACE_6))
                .pt(px(tokens::SPACE_4))
                .pb(px(tokens::SPACE_6))
                .gap(px(tokens::SPACE_4))
                .child(
                    view()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            typography::kicker(text("SETTINGS"))
                                .text_color(move || t.foreground()),
                        )
                        .child(
                            typography::header(text(title_text.clone()))
                                .text_color(move || t.foreground()),
                        ),
                )
                .child(
                    view()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            typography::body(text(format!("package: dev.wpui.{app_id_hdr}")))
                                .text_color(move || t.subtle()),
                        )
                        .child(
                            typography::body(text(format!("category: {cat_text} • version 8.10.14219")))
                                .text_color(move || t.subtle()),
                        )
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .gap(px(tokens::SPACE_2))
                                .child(
                                    button("open app")
                                        .variant(ButtonVariant::Primary)
                                        .on_press(move || {
                                            let _ = k_launch.launch(&id_open, None);
                                        }),
                                )
                                .child(
                                    button(if pinned { "unpin from start" } else { "pin to start" })
                                        .on_press(move || {
                                            if k_pin.tiles().is_pinned(&id_pin) {
                                                k_pin.tiles().unpin(&id_pin);
                                            } else if let Some(mm) = k_pin.lifecycle().manifest(&id_pin) {
                                                k_pin.tiles().pin(
                                                    crate::StartTileItem::new(mm.id, mm.name)
                                                        .icon(mm.icon),
                                                );
                                            }
                                        }),
                                )
                                .child(when(
                                    move || removable,
                                    move || {
                                        let ku = k_uninst.clone();
                                        let id_u = id_uninst.clone();
                                        button("uninstall")
                                            .variant(ButtonVariant::Danger)
                                            .on_press(move || {
                                                let _ = ku.uninstall(&id_u);
                                                pop_page();
                                            })
                                    },
                                )),
                        ),
                )
                .into_element();
        }

        let header_title: SharedString = match pid.as_str() {
            "accents" => "accent color".into(),
            "display" => "brightness+display".into(),
            "region+units" => "language+region".into(),
            "kids corner" => "kid's corner".into(),
            _ => page_id.clone(),
        };

        let body_content: AnyElement = match pid.as_str() {
            "start+theme" => {
                let s_preview = settings.clone();
                let s_mode_r = settings.clone();
                let s_mode_w = settings.clone();
                let s_acc_row = settings.clone();
                let s_acc_swatch = settings.clone();
                let s_more_r = settings.clone();
                let s_more_w = settings.clone();
                let s_bg_r = settings.clone();
                let s_bg_w = settings.clone();
                let s_bg_clr = settings.clone();
                let s_bg_pick = settings;

                let tile_preview = view()
                    .w_full()
                    .py(px(tokens::SPACE_2))
                    .child(dynamic(move || {
                        let _ = ver.get();
                        let has_wp = s_preview.with_data(|d| d.start_background.is_some());
                        let preview_cols = if s_preview.with_data(|d| d.more_tiles) {
                            6
                        } else {
                            4
                        };
                        let tile_bg = move || {
                            if has_wp {
                                t.accent().opacity(0.65)
                            } else {
                                t.accent()
                            }
                        };
                        view()
                            .w(px(164.0))
                            .p(px(8.0))
                            .bg(move || t.chrome())
                            .grid()
                            .grid_cols(preview_cols)
                            .gap(px(4.0))
                            .child(view().h(px(28.0)).bg(tile_bg))
                            .child(view().h(px(28.0)).bg(tile_bg))
                            .child(view().h(px(28.0)).col_span(2).bg(tile_bg))
                            .child(view().h(px(28.0)).col_span(2).bg(tile_bg))
                            .child(view().h(px(28.0)).col_span(2).bg(tile_bg))
                            .into_element()
                    }));

                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(tile_preview)
                    .child(
                        list_picker(vec![
                            SelectItem::new("dark", "dark"),
                            SelectItem::new("light", "light"),
                        ])
                        .label(Some("Background".into()))
                        .value(move || {
                            let _ = ver.get();
                            match s_mode_r.with_data(|d| d.theme) {
                                ThemeMode::Dark => SelectValue::Controlled(Some("dark".into())),
                                ThemeMode::Light => SelectValue::Controlled(Some("light".into())),
                            }
                        })
                        .on_change(move |v: &Option<SharedString>| {
                            if let Some(sel) = v {
                                let next = if sel.as_ref() == "light" {
                                    ThemeMode::Light
                                } else {
                                    ThemeMode::Dark
                                };
                                s_mode_w.update(|d| d.theme = next);
                            }
                        }),
                    )
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label("Accent color")
                            .focusable(true)
                            .cursor_pointer()
                            .w_full()
                            .flex_col()
                            .gap(px(6.0))
                            .active(|s| press_tilt(s, || false))
                            .on_press(move || {
                                play_sound(WpSound::Tap);
                                push_page("accents");
                            })
                            .child(section_heading(t, "Accent color"))
                            .child(
                                view()
                                    .w_full()
                                    .min_h(px(42.0))
                                    .px(px(tokens::SPACE_3))
                                    .border_2()
                                    .border_color(move || t.control_border())
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        view()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(tokens::SPACE_3))
                                            .child(dynamic(move || {
                                                let _ = ver.get();
                                                let ac = s_acc_swatch.with_data(|d| d.accent);
                                                let raw = Theme::dark(ac).accent;
                                                view()
                                                    .size(px(20.0))
                                                    .bg(AdaptiveColor::new(raw, raw))
                                                    .into_element()
                                            }))
                                            .child(
                                                typography::subtitle(text(move || {
                                                    let _ = ver.get();
                                                    s_acc_row.with_data(|d| d.accent.name())
                                                }))
                                                .text_color(move || t.foreground()),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        switch()
                            .label("Show more tiles")
                            .description(Some(
                                "Pin extra tiles to show 3 medium columns on Start.".into(),
                            ))
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_more_r.with_data(|d| d.more_tiles))
                            })
                            .on_change(move |on: &bool| {
                                let val = *on;
                                s_more_w.update(|d| d.more_tiles = val);
                            }),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(section_heading(t, "start background"))
                            .child(
                                list_picker(vec![
                                    SelectItem::new("none", "none (solid accent tiles)"),
                                    SelectItem::new("metro-lines", "metro lines"),
                                    SelectItem::new("lumia-prism", "lumia prism"),
                                    SelectItem::new("acrylic-wave", "acrylic wave"),
                                ])
                                .value(move || {
                                    let _ = ver.get();
                                    let cur = s_bg_r.with_data(|d| {
                                        d.start_background
                                            .clone()
                                            .unwrap_or_else(|| SharedString::from("none"))
                                    });
                                    SelectValue::Controlled(Some(cur))
                                })
                                .on_change(move |v: &Option<SharedString>| {
                                    if let Some(sel) = v {
                                        let next = if sel.as_ref() == "none" {
                                            None
                                        } else {
                                            Some(sel.clone())
                                        };
                                        s_bg_w.update(|d| d.start_background = next.clone());
                                    }
                                }),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .gap(px(tokens::SPACE_2))
                                    .child(
                                        button("choose photo")
                                            .on_press(move || {
                                                s_bg_pick.update(|d| {
                                                    d.start_background =
                                                        Some(SharedString::from("lumia-prism"));
                                                });
                                            }),
                                    )
                                    .child(
                                        button("remove")
                                            .on_press(move || {
                                                s_bg_clr.update(|d| d.start_background = None);
                                            }),
                                    ),
                            ),
                    )
                    .into_element()
            }
            "accents" => {
                let s_acc = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .child(
                        view()
                            .grid()
                            .grid_cols(4)
                            .gap(px(tokens::SPACE_3))
                            .children(WpAccent::ALL.iter().copied().map(move |accent| {
                                let s_set = s_acc.clone();
                                let swatch_raw = Theme::dark(accent).accent;
                                let swatch_bg = AdaptiveColor::new(swatch_raw, swatch_raw);
                                let is_sel = std::rc::Rc::new(move || {
                                    let _ = ver.get();
                                    s_set.with_data(|d| d.accent == accent)
                                });
                                let s_click = s_acc.clone();
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label(accent.name())
                                    .focusable(true)
                                    .cursor_pointer()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .active(|s| press_tilt(s, || false))
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        trigger_haptic(WpHaptic::Selection);
                                        s_click.update(|d| d.accent = accent);
                                        pop_page();
                                    })
                                    .child(
                                        view()
                                            .h(px(64.0))
                                            .w_full()
                                            .bg(swatch_bg)
                                            .items_center()
                                            .justify_center()
                                            .child(when(
                                                move || is_sel(),
                                                move || {
                                                    icon(IconName::Check)
                                                        .size(px(20.0))
                                                        .text_color(move || t.on_accent())
                                                },
                                            )),
                                    )
                                    .child(
                                        typography::caption(text(accent.name()))
                                            .text_color(move || t.subtle())
                                            .number_of_lines(1),
                                    )
                                    .into_element()
                            })),
                    )
                    .into_element()
            }
            "lock screen" => {
                let s_wall_r = settings.clone();
                let s_wall_w = settings.clone();
                let s_kids_r = settings.clone();
                let s_kids_w = settings.clone();
                let s_pin = settings.clone();
                let s_pin_btn = settings.clone();
                let s_clr = settings.clone();
                let s_save = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(
                        list_picker(vec![
                            SelectItem::new("bing", "Bing"),
                            SelectItem::new("accent", "accent color"),
                            SelectItem::new("/Pictures/Camera Roll/Lumia Sunset.jpg", "photo"),
                        ])
                        .label(Some("Background".into()))
                        .value(move || {
                            let _ = ver.get();
                            SelectValue::Controlled(Some(
                                s_wall_r.with_data(|d| d.lock_wallpaper.clone()),
                            ))
                        })
                        .on_change(move |v: &Option<SharedString>| {
                            if let Some(sel) = v {
                                s_wall_w.update(|d| d.lock_wallpaper = sel.clone());
                            }
                        }),
                    )
                    .child(
                        switch()
                            .label("Kid's Corner")
                            .description(Some(
                                "Swipe left from the lock screen for games & apps you pick.".into(),
                            ))
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_kids_r.with_data(|d| d.kids_corner))
                            })
                            .on_change(move |on: &bool| {
                                let val = *on;
                                s_kids_w.update(|d| d.kids_corner = val);
                            }),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(section_heading(t, "password"))
                            .child(
                                typography::body(text(move || {
                                    let _ = ver.get();
                                    if s_pin.with_data(|d| d.lock_pin.is_some()) {
                                        SharedString::from("Lock screen PIN is active")
                                    } else {
                                        SharedString::from("No PIN configured")
                                    }
                                }))
                                .text_color(move || t.foreground()),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .gap(px(tokens::SPACE_2))
                                    .child(
                                        button("set PIN")
                                            .variant(ButtonVariant::Primary)
                                            .on_press(move || pin_editor_open.set(true)),
                                    )
                                    .child(when(
                                        move || {
                                            let _ = ver.get();
                                            s_pin_btn.with_data(|d| d.lock_pin.is_some())
                                        },
                                        move || {
                                            let s_clr = s_clr.clone();
                                            button("remove PIN")
                                                .variant(ButtonVariant::Danger)
                                                .on_press(move || {
                                                    s_clr.update(|d| d.lock_pin = None);
                                                    pin_editor_open.set(false);
                                                })
                                        },
                                    )),
                            )
                            .child(when(
                                move || pin_editor_open.get(),
                                move || {
                                    let s_save = s_save.clone();
                                    view()
                                        .mt(px(tokens::SPACE_2))
                                        .p(px(tokens::SPACE_3))
                                        .bg(move || t.chrome())
                                        .child(
                                            pin_pad()
                                                .title("choose a 4-8 digit PIN")
                                                .show_cancel(true)
                                                .on_submit(move |new_pin: &SharedString| {
                                                    s_save.update(|d| {
                                                        d.lock_pin = Some(new_pin.clone());
                                                    });
                                                    pin_editor_open.set(false);
                                                })
                                                .on_cancel(move || pin_editor_open.set(false)),
                                        )
                                },
                            )),
                    )
                    .into_element()
            }
            "ringtones+sounds" => {
                let s_vib_r = settings.clone();
                let s_vib_w = settings.clone();
                let s_snd_r = settings.clone();
                let s_snd_w = settings.clone();
                let s_rng_r = settings.clone();
                let s_rng_w = settings.clone();
                let s_med_r = settings.clone();
                let s_med_w = settings.clone();
                let s_ring = settings.clone();
                let s_notif = settings.clone();
                let s_notif_w = settings;
                let tones = ["Xylophone", "Chime", "Drop", "Ping"];
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(
                        switch()
                            .label("Vibrate")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_vib_r.with_data(|d| d.vibrate))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_vib_w.update(|d| d.vibrate = v);
                            }),
                    )
                    .child(
                        switch()
                            .label("Play key press sounds")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_snd_r.with_data(|d| d.sounds))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_snd_w.update(|d| d.sounds = v);
                            }),
                    )
                    .child(
                        slider()
                            .label("Ringer + notifications")
                            .min(0.0)
                            .max(30.0)
                            .step(1.0)
                            .show_value(true)
                            .value(move || {
                                let _ = ver.get();
                                Some(SliderValue::Single(
                                    s_rng_r.with_data(|d| d.ringer_volume as f64),
                                ))
                            })
                            .on_change(move |val: &SliderValue| {
                                if let SliderValue::Single(v) = *val {
                                    s_rng_w.update(|d| {
                                        d.ringer_volume = v.round().clamp(0.0, 30.0) as u32
                                    });
                                }
                            }),
                    )
                    .child(
                        slider()
                            .label("Media + apps")
                            .min(0.0)
                            .max(30.0)
                            .step(1.0)
                            .show_value(true)
                            .value(move || {
                                let _ = ver.get();
                                Some(SliderValue::Single(
                                    s_med_r.with_data(|d| d.media_volume as f64),
                                ))
                            })
                            .on_change(move |val: &SliderValue| {
                                if let SliderValue::Single(v) = *val {
                                    s_med_w.update(|d| {
                                        d.media_volume = v.round().clamp(0.0, 30.0) as u32
                                    });
                                }
                            }),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(section_heading(t, "Ringtone"))
                            .child(
                                button(move || {
                                    let _ = ver.get();
                                    SharedString::from(s_ring.with_data(|d| d.ringtone.clone()))
                                })
                                .on_press(move || ringtone_open.set(true)),
                            ),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(section_heading(t, "Notification sound"))
                            .child(
                                button(move || {
                                    let _ = ver.get();
                                    SharedString::from(
                                        s_notif.with_data(|d| d.notification_sound.clone()),
                                    )
                                })
                                .on_press(move || {
                                    let next = (notif_sound_idx.get_untracked() + 1) % tones.len();
                                    notif_sound_idx.set(next);
                                    play_sound(WpSound::Notify);
                                    s_notif_w.update(|d| {
                                        d.notification_sound = SharedString::from(tones[next]);
                                    });
                                }),
                            ),
                    )
                    .into_element()
            }
            "email+accounts" => view()
                .flex_col()
                .gap(px(tokens::SPACE_4))
                .child(wp_list_row(
                    t,
                    "Outlook",
                    || "synced • Lumia@outlook.com".into(),
                    || {},
                ))
                .child(wp_list_row(
                    t,
                    "Microsoft account",
                    || "lumia@live.com • backup & Store active".into(),
                    || {},
                ))
                .child(wp_list_row(
                    t,
                    "Work or school",
                    || "Contoso Exchange ActiveSync".into(),
                    || {},
                ))
                .into_element(),
            "wi-fi" => {
                let s_w_r = settings.clone();
                let s_w_w = settings.clone();
                let s_list = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(
                        switch()
                            .label("Wi-Fi networking")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_w_r.with_data(|d| d.wifi && !d.airplane))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_w_w.update(|d| {
                                    d.wifi = v;
                                    if v {
                                        d.airplane = false;
                                    }
                                });
                            }),
                    )
                    .child(when(
                        move || {
                            let _ = ver.get();
                            s_list.with_data(|d| d.wifi && !d.airplane)
                        },
                        move || {
                            view()
                                .flex_col()
                                .gap(px(tokens::SPACE_2))
                                .child(section_heading(t, "available networks"))
                                .children(["Lumia-5G", "MetroCafe_Guest", "Redmond_Corp"].into_iter().map(
                                    move |ssid| {
                                        let is_conn = move || connected_wifi.get().as_ref() == ssid;
                                        wp_list_row(
                                            t,
                                            ssid,
                                            move || {
                                                if is_conn() {
                                                    "connected • secured".into()
                                                } else {
                                                    "tap to connect".into()
                                                }
                                            },
                                            move || connected_wifi.set(SharedString::from(ssid)),
                                        )
                                    },
                                ))
                        },
                    ))
                    .into_element()
            }
            "bluetooth" => {
                let s_b_r = settings.clone();
                let s_b_w = settings.clone();
                let s_list = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(
                        switch()
                            .label("Status")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_b_r.with_data(|d| d.bluetooth))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_b_w.update(|d| d.bluetooth = v);
                            }),
                    )
                    .child(when(
                        move || {
                            let _ = ver.get();
                            s_list.with_data(|d| d.bluetooth)
                        },
                        move || {
                            view()
                                .flex_col()
                                .gap(px(tokens::SPACE_2))
                                .child(section_heading(t, "paired devices"))
                                .children(["Nokia Purity Pro", "Lumia Car Kit", "Surface Pro 3"].into_iter().map(
                                    move |dev| {
                                        let is_conn = move || connected_bt.get().as_ref() == dev;
                                        wp_list_row(
                                            t,
                                            dev,
                                            move || {
                                                if is_conn() {
                                                    "connected (voice + music)".into()
                                                } else {
                                                    "paired".into()
                                                }
                                            },
                                            move || connected_bt.set(SharedString::from(dev)),
                                        )
                                    },
                                ))
                        },
                    ))
                    .into_element()
            }
            "airplane mode" => {
                let s_a_r = settings.clone();
                let s_a_w = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .child(
                        switch()
                            .label("Status")
                            .description(Some(
                                "Turns off cellular, Wi-Fi, FM radio, and Bluetooth connections."
                                    .into(),
                            ))
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_a_r.with_data(|d| d.airplane))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_a_w.update(|d| d.airplane = v);
                            }),
                    )
                    .into_element()
            }
            "cellular+SIM" => {
                let s_c_r = settings.clone();
                let s_c_w = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(
                        switch()
                            .label("Data connection")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_c_r.with_data(|d| d.cellular && !d.airplane))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_c_w.update(|d| {
                                    d.cellular = v;
                                    if v {
                                        d.airplane = false;
                                    }
                                });
                            }),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(section_heading(t, "Highest connection speed"))
                            .child(view().flex_row().gap(px(tokens::SPACE_2)).children(
                                ["4G LTE", "3G", "2G"].into_iter().map(move |spd| {
                                    flat_choice(
                                        t,
                                        spd,
                                        move || cellular_speed.get().as_ref() == spd,
                                        move || cellular_speed.set(SharedString::from(spd)),
                                    )
                                }),
                            )),
                    )
                    .child(
                        typography::body(text("SIM 1: Active • Roaming disabled"))
                            .text_color(move || t.subtle()),
                    )
                    .into_element()
            }
            "notifications+actions" => {
                let s_q_r = settings.clone();
                let s_q_w = settings.clone();
                let s_d_r = settings.clone();
                let s_d_w = settings.clone();
                let s_qa = settings;
                let k_not = k.clone();
                let options = [
                    ("wifi", "Wi-Fi"),
                    ("bluetooth", "Bluetooth"),
                    ("airplane", "Airplane"),
                    ("rotation_lock", "Rotation lock"),
                    ("battery_saver", "Battery saver"),
                    ("location", "Location"),
                    ("quiet_hours", "Quiet hours"),
                    ("theme", "Theme"),
                ];
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(section_heading(t, "Quick actions (up to 4)"))
                            .child(
                                view()
                                    .flex_row()
                                    .flex_wrap()
                                    .gap(px(tokens::SPACE_2))
                                    .children(options.into_iter().map(move |(key, lbl)| {
                                        let s_r = s_qa.clone();
                                        let s_w = s_qa.clone();
                                        flat_choice(
                                            t,
                                            lbl,
                                            move || {
                                                let _ = ver.get();
                                                s_r.with_data(|d| {
                                                    d.quick_actions
                                                        .iter()
                                                        .any(|x| x.as_ref() == key)
                                                })
                                            },
                                            move || {
                                                s_w.update(|d| {
                                                    if let Some(pos) = d
                                                        .quick_actions
                                                        .iter()
                                                        .position(|x| x.as_ref() == key)
                                                    {
                                                        if d.quick_actions.len() > 1 {
                                                            d.quick_actions.remove(pos);
                                                        }
                                                    } else {
                                                        if d.quick_actions.len() >= 4 {
                                                            d.quick_actions.remove(0);
                                                        }
                                                        d.quick_actions
                                                            .push(SharedString::from(key));
                                                    }
                                                });
                                            },
                                        )
                                    })),
                            ),
                    )
                    .child(
                        switch()
                            .label("Quiet hours")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_q_r.with_data(|d| d.quiet_hours))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_q_w.update(|d| d.quiet_hours = v);
                            }),
                    )
                    .child(
                        switch()
                            .label("Driving mode")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_d_r.with_data(|d| d.driving_mode))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_d_w.update(|d| d.driving_mode = v);
                            }),
                    )
                    .child(button("send test notification").on_press(move || {
                        k_not.notify(
                            NotificationItem::new("", "settings", "Action Center test")
                                .body("Notifications & quick actions are synced")
                                .icon(IconName::Settings),
                        );
                    }))
                    .into_element()
            }
            "display" => {
                let s_br_r = settings.clone();
                let s_br_w = settings.clone();
                let s_oh_r = settings.clone();
                let s_oh_w = settings.clone();
                let s_rot_r = settings.clone();
                let s_rot_w = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(
                        slider()
                            .label("Brightness level")
                            .min(30.0)
                            .max(100.0)
                            .step(5.0)
                            .show_value(true)
                            .value(move || {
                                let _ = ver.get();
                                Some(SliderValue::Single(
                                    (s_br_r.with_data(|d| d.brightness) * 100.0).round() as f64,
                                ))
                            })
                            .on_change(move |val: &SliderValue| {
                                if let SliderValue::Single(v) = *val {
                                    s_br_w.update(|d| {
                                        d.brightness = (v as f32 / 100.0).clamp(0.3, 1.0)
                                    });
                                }
                            }),
                    )
                    .child(
                        switch()
                            .label("One-handed reachability")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_oh_r.with_data(|d| d.one_handed))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_oh_w.update(|d| d.one_handed = v);
                            }),
                    )
                    .child(
                        switch()
                            .label("Rotation lock")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_rot_r.with_data(|d| d.rotation_lock))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_rot_w.update(|d| d.rotation_lock = v);
                            }),
                    )
                    .into_element()
            }
            "battery saver" => {
                let s_bs_r = settings.clone();
                let s_bs_w = settings;
                let k_bat = k.clone();
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(
                        switch()
                            .label("Battery Saver")
                            .description(Some(
                                "Conserve battery by limiting background sync and push tiles."
                                    .into(),
                            ))
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_bs_r.with_data(|d| d.battery_saver))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_bs_w.update(|d| d.battery_saver = v);
                            }),
                    )
                    .child(
                        button("open Battery Saver")
                            .variant(ButtonVariant::Primary)
                            .on_press(move || {
                                let _ = k_bat.launch("battery", None);
                            }),
                    )
                    .into_element()
            }
            "storage sense" => {
                let k_st = k.clone();
                let k_read_1 = k.clone();
                let k_read_2 = k;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .child(section_heading(t, "phone storage"))
                    .child(
                        typography::title(text(move || {
                            let _ = ver.get();
                            let u = k_read_1.vfs().usage_by_category();
                            format!("{} used", format_bytes(u.total))
                        }))
                        .tabular_nums(),
                    )
                    .child(
                        typography::body(text(move || {
                            let _ = ver.get();
                            let u = k_read_2.vfs().usage_by_category();
                            format!(
                                "Pictures {}  •  Music {}  •  Documents {}",
                                format_bytes(u.pictures),
                                format_bytes(u.music),
                                format_bytes(u.documents)
                            )
                        }))
                        .tabular_nums()
                        .text_color(move || t.subtle()),
                    )
                    .child(
                        button("open Storage Sense")
                            .variant(ButtonVariant::Primary)
                            .on_press(move || {
                                let _ = k_st.launch("storage", None);
                            }),
                    )
                    .into_element()
            }
            "date+time" => {
                let s_24_r = settings.clone();
                let s_24_w = settings.clone();
                let s_prev = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(
                        typography::title(text(move || {
                            let _ = ver.get();
                            current_clock_preview(s_prev.with_data(|d| d.h24))
                        }))
                        .tabular_nums(),
                    )
                    .child(
                        switch()
                            .label("24-hour clock")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_24_r.with_data(|d| d.h24))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_24_w.update(|d| d.h24 = v);
                            }),
                    )
                    .into_element()
            }
            "region+units" => {
                let s_u = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(section_heading(t, "Measurement units"))
                            .child(
                                view().flex_row().gap(px(tokens::SPACE_2)).children(
                                    [
                                        ("Metric (C, km)", "metric"),
                                        ("Imperial (F, mi)", "imperial"),
                                    ]
                                    .into_iter()
                                    .map(move |(lbl, val)| {
                                        let s_r = s_u.clone();
                                        let s_w = s_u.clone();
                                        flat_choice(
                                            t,
                                            lbl,
                                            move || {
                                                let _ = ver.get();
                                                s_r.with_data(|d| d.units.as_ref() == val)
                                            },
                                            move || {
                                                s_w.update(|d| d.units = SharedString::from(val));
                                            },
                                        )
                                    }),
                                ),
                            ),
                    )
                    .child(
                        typography::body(text("Country/Region: United States • English (US)"))
                            .text_color(move || t.subtle()),
                    )
                    .into_element()
            }
            "keyboard" => {
                let s_ks_r = settings.clone();
                let s_ks_w = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(
                        switch()
                            .label("Word Flow")
                            .description(Some("Write as I swipe through letters.".into()))
                            .checked(move || Some(word_flow_enabled.get()))
                            .on_change(move |on: &bool| word_flow_enabled.set(*on)),
                    )
                    .child(
                        switch()
                            .label("Correct misspelled words")
                            .checked(move || Some(auto_correct_enabled.get()))
                            .on_change(move |on: &bool| auto_correct_enabled.set(*on)),
                    )
                    .child(
                        switch()
                            .label("Key press sounds")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_ks_r.with_data(|d| d.sounds))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_ks_w.update(|d| d.sounds = v);
                            }),
                    )
                    .into_element()
            }
            "kids corner" => {
                let s_kr = settings.clone();
                let s_kw = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .child(
                        switch()
                            .label("Kid's Corner")
                            .description(Some(
                                "Swipe left from Lock screen to let kids play only chosen apps."
                                    .into(),
                            ))
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_kr.with_data(|d| d.kids_corner))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_kw.update(|d| d.kids_corner = v);
                            }),
                    )
                    .into_element()
            }
            "cortana" => {
                let s_loc_r = settings.clone();
                let s_loc_w = settings.clone();
                let s_own_r = settings.clone();
                let s_own_w = settings;
                let k_cort = k.clone();
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(
                        switch()
                            .label("Location")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_loc_r.with_data(|d| d.location))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_loc_w.update(|d| d.location = v);
                            }),
                    )
                    .child(
                        switch()
                            .label("Hey Cortana")
                            .checked(move || Some(voice_cortana.get()))
                            .on_change(move |on: &bool| voice_cortana.set(*on)),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_1))
                            .child(section_heading(t, "What Cortana calls you"))
                            .child(
                                input()
                                    .value(move || {
                                        let _ = ver.get();
                                        Some(s_own_r.with_data(|d| d.owner_name.clone()))
                                    })
                                    .placeholder(Some("Your name".into()))
                                    .on_change(move |val: &SharedString| {
                                        s_own_w.update(|d| d.owner_name = val.clone());
                                    }),
                            ),
                    )
                    .child(
                        button("open Cortana")
                            .variant(ButtonVariant::Primary)
                            .on_press(move || {
                                let _ = k_cort.launch("cortana", None);
                            }),
                    )
                    .into_element()
            }
            "phone update" => view()
                .flex_col()
                .gap(px(tokens::SPACE_4))
                .child(
                    typography::subtitle(text("your phone is up to date"))
                        .text_color(move || t.foreground()),
                )
                .child(
                    typography::body(text(move || update_status.get()))
                        .text_color(move || t.subtle()),
                )
                .child(
                    button("check for updates")
                        .variant(ButtonVariant::Primary)
                        .on_press(move || {
                            update_status.set("Checked just now • OS 8.10.14219.341 current".into());
                        }),
                )
                .into_element(),
            "about" => {
                let s_about = settings.clone();
                let s_reset = settings;
                let k_oobe_1 = k.clone();
                let k_oobe_2 = k;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_6))
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_1))
                            .child(
                                typography::title(text("Windows Phone System Update"))
                                    .text_color(move || t.foreground()),
                            )
                            .child(
                                typography::body(text("Lumia 930 • Nokia Lumia Cyan • 2.2 GHz Quad-Core"))
                                    .text_color(move || t.subtle()),
                            )
                            .child(
                                typography::body(text(move || {
                                    let _ = ver.get();
                                    format!(
                                        "Owner: {}  •  OS build 8.10.14219.341",
                                        s_about.with_data(|d| d.owner_name.clone())
                                    )
                                }))
                                .text_color(move || t.subtle()),
                            ),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(tokens::SPACE_2))
                            .child(button("run setup wizard (OOBE)").on_press(move || {
                                k_oobe_1.set_oobe_open(true);
                            }))
                            .child(
                                button("reset your phone")
                                    .variant(ButtonVariant::Danger)
                                    .on_press(move || {
                                        s_reset.update(|d| *d = SettingsData::default());
                                        k_oobe_2.set_oobe_open(true);
                                    }),
                            ),
                    )
                    .into_element()
            }
            _ => view().into_element(),
        };

        view()
            .size_full()
            .flex_col()
            .bg(move || t.background())
            .text_color(move || t.foreground())
            .child(
                view()
                    .w_full()
                    .px(px(tokens::SPACE_6))
                    .pt(px(tokens::SPACE_4))
                    .pb(px(tokens::SPACE_2))
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        typography::kicker(text("SETTINGS"))
                            .text_color(move || t.foreground()),
                    )
                    .child(
                        typography::header(text(header_title))
                            .text_color(move || t.foreground()),
                    ),
            )
            .child(
                crate::foundation::drag_scroll::wp_scroll()
                    .flex_1()
                    .min_h(px(0.0))
                    .scrollbar(false)
                    .child(
                        view()
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .pt(px(tokens::SPACE_2))
                            .pb(px(tokens::SPACE_6))
                            .child(body_content),
                    ),
            )
            .into_element()
    };

    let k_ring_r = kernel.clone();
    let k_ring_w = kernel.clone();
    let k_apps = kernel.clone();

    view()
        .relative()
        .size_full()
        .flex_col()
        .overflow_hidden()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(dynamic(move || {
            let stack = page_stack.get();
            if let Some(pid) = stack.last().cloned() {
                return render_subpage(pid);
            }

            let k_sys = kernel.clone();
            let k_app_sub = k_apps.clone();
            let k_inst = k_apps.clone();

            pivot()
                .title(Some(SharedString::from("SETTINGS")))
                .default_active(initial_pivot.clone())
                .child(
                    pivot_item().header("system").value(Some("system".into())).child(
                        crate::foundation::drag_scroll::wp_scroll()
                            .size_full()
                            .scrollbar(false)
                            .child(
                                view()
                                    .w_full()
                                    .pt(px(tokens::SPACE_2))
                                    .pb(px(tokens::SPACE_6))
                                    .flex_col()
                                    .gap(px(tokens::SPACE_2))
                                    .children(SYSTEM_CATEGORIES.iter().map(|meta| {
                                        let k_cat = k_sys.clone();
                                        let id = meta.id;
                                        wp_list_row(
                                            t,
                                            meta.title,
                                            move || {
                                                let _ = ver.get();
                                                k_cat.settings().with_data(|d| {
                                                    category_summary(id, d, &k_cat)
                                                })
                                            },
                                            move || {
                                                push_page(id);
                                            },
                                        )
                                    })),
                            ),
                    ),
                )
                .child(
                    pivot_item()
                        .header("applications")
                        .value(Some("applications".into()))
                        .child(
                        crate::foundation::drag_scroll::wp_scroll()
                            .size_full()
                            .scrollbar(false)
                            .child(
                                view()
                                    .w_full()
                                    .pt(px(tokens::SPACE_2))
                                    .pb(px(tokens::SPACE_6))
                                    .flex_col()
                                    .gap(px(tokens::SPACE_3))
                                    .children(APP_SETTINGS.iter().map(|app| {
                                        let k_open = k_app_sub.clone();
                                        let app_id = app.id;
                                        let sub = app.subtitle;
                                        wp_list_row(
                                            t,
                                            app.title,
                                            move || SharedString::from(sub),
                                            move || {
                                                let _ = k_open.launch(app_id, None);
                                            },
                                        )
                                    }))
                                    .child(section_heading(t, "installed apps").into_element())
                                    .child(dynamic(move || {
                                        let _ = ver.get();
                                        let list = k_inst.lifecycle().installed();
                                        view()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_1))
                                            .children(list.into_iter().map(|m| {
                                                let id = m.id.clone();
                                                let cat: SharedString = format!("{:?}", m.category).to_lowercase().into();
                                                wp_list_row(
                                                    t,
                                                    m.name,
                                                    move || cat.clone(),
                                                    move || {
                                                        push_page(&format!("app-info:{id}"));
                                                    },
                                                )
                                            }))
                                            .into_element()
                                    })),
                            ),
                    ),
                )
                .into_element()
        }))
        .child(
            ringtone_chooser()
                .open(move || Some(ringtone_open.get()))
                .selected(move || {
                    let _ = ver.get();
                    k_ring_r.settings().with_data(|d| Some(d.ringtone.clone()))
                })
                .on_open_change(move |v: &bool| ringtone_open.set(*v))
                .on_pick(move |id: &SharedString| {
                    let lbl = id.clone();
                    k_ring_w.settings().update(|d| d.ringtone = lbl);
                }),
        )
}

/// Registers [`SettingsApp`] in `registry`.
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<SettingsApp>();
}
