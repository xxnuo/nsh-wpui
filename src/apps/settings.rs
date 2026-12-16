//! Windows Phone 8.1 built-in **Settings** system hub (`SettingsApp`),
//! backed live by [`AppKernel`](crate::kernel::AppKernel) and [`SettingsStore`](crate::kernel::SettingsStore).

use nsh_core::prelude::*;

use crate::{
    SliderValue,
    foundation::{
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        motion::{press_tilt, transition_colors},
        shorthand::ButtonVariant,
        typography,
    },
    kernel::{AppKernel, NotificationItem, SettingsData, active_kernel, use_app_kernel},
    theme::{Theme, ThemeMode, WpAccent, WpThemeHandle, scoped_theme},
    tokens,
    ui::{
        actions::button,
        choices::{slider, switch},
        contract_pickers::ringtone_chooser,
        fields::input,
        shells::{app_bar_button, application_bar, pivot, pivot_item},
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
    icon: IconName,
}

const SYSTEM_CATEGORIES: &[SettingsCategoryMeta] = &[
    SettingsCategoryMeta {
        id: "start+theme",
        title: "start+theme",
        icon: IconName::Grid,
    },
    SettingsCategoryMeta {
        id: "lock screen",
        title: "lock screen",
        icon: IconName::Lock,
    },
    SettingsCategoryMeta {
        id: "ringtones+sounds",
        title: "ringtones+sounds",
        icon: IconName::Volume,
    },
    SettingsCategoryMeta {
        id: "wi-fi",
        title: "wi-fi",
        icon: IconName::Wifi,
    },
    SettingsCategoryMeta {
        id: "bluetooth",
        title: "bluetooth",
        icon: IconName::Bluetooth,
    },
    SettingsCategoryMeta {
        id: "airplane mode",
        title: "airplane mode",
        icon: IconName::Airplane,
    },
    SettingsCategoryMeta {
        id: "cellular+SIM",
        title: "cellular+SIM",
        icon: IconName::Simcard,
    },
    SettingsCategoryMeta {
        id: "notifications+actions",
        title: "notifications+actions",
        icon: IconName::Bell,
    },
    SettingsCategoryMeta {
        id: "display",
        title: "display",
        icon: IconName::Sun,
    },
    SettingsCategoryMeta {
        id: "battery saver",
        title: "battery saver",
        icon: IconName::Battery,
    },
    SettingsCategoryMeta {
        id: "storage sense",
        title: "storage sense",
        icon: IconName::Database,
    },
    SettingsCategoryMeta {
        id: "date+time",
        title: "date+time",
        icon: IconName::Clock,
    },
    SettingsCategoryMeta {
        id: "region+units",
        title: "region+units",
        icon: IconName::Globe,
    },
    SettingsCategoryMeta {
        id: "keyboard",
        title: "keyboard",
        icon: IconName::InputKeyboard,
    },
    SettingsCategoryMeta {
        id: "cortana",
        title: "cortana",
        icon: IconName::Mic,
    },
    SettingsCategoryMeta {
        id: "about",
        title: "about",
        icon: IconName::Info,
    },
];

#[derive(Clone, Copy)]
struct AppSettingEntry {
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
    icon: IconName,
}

const APP_SETTINGS: &[AppSettingEntry] = &[
    AppSettingEntry {
        id: "phone",
        title: "phone",
        subtitle: "voicemail, speed dial, call forwarding",
        icon: IconName::Phone,
    },
    AppSettingEntry {
        id: "messaging",
        title: "messaging",
        subtitle: "SMS delivery confirmation, MMS group text",
        icon: IconName::Message,
    },
    AppSettingEntry {
        id: "outlook",
        title: "email+accounts",
        subtitle: "Outlook, Exchange ActiveSync, calendar sync",
        icon: IconName::Mail,
    },
    AppSettingEntry {
        id: "people",
        title: "people",
        subtitle: "contact sort order, rooms & social feeds",
        icon: IconName::People,
    },
    AppSettingEntry {
        id: "photos",
        title: "photos+camera",
        subtitle: "auto upload, lens defaults, tap-to-capture",
        icon: IconName::Camera,
    },
    AppSettingEntry {
        id: "music",
        title: "music+videos",
        subtitle: "Xbox Music cloud collection, Zune playback",
        icon: IconName::Music,
    },
    AppSettingEntry {
        id: "ie",
        title: "internet explorer",
        subtitle: "website preference, reading view, address bar",
        icon: IconName::Globe,
    },
    AppSettingEntry {
        id: "maps",
        title: "maps",
        subtitle: "offline maps, voice navigation units",
        icon: IconName::Map,
    },
];

fn category_summary(id: &str, data: &SettingsData, kernel: &AppKernel) -> SharedString {
    match id {
        "start+theme" => {
            let mode = match data.theme {
                ThemeMode::Dark => "dark",
                ThemeMode::Light => "light",
            };
            let cols = if data.more_tiles { "6-col" } else { "4-col" };
            format!("{mode} • {} • {cols}", data.accent.name()).into()
        }
        "lock screen" => {
            let pin_txt = if data.lock_pin.is_some() {
                "PIN on"
            } else {
                "PIN off"
            };
            let kids = if data.kids_corner {
                " • Kid's Corner"
            } else {
                ""
            };
            format!("{} • {pin_txt}{kids}", data.lock_wallpaper).into()
        }
        "ringtones+sounds" => {
            let vib = if data.vibrate {
                "vibrate on"
            } else {
                "vibrate off"
            };
            format!("{} • {vib}", data.ringtone).into()
        }
        "wi-fi" => {
            if data.airplane {
                "off (airplane mode)".into()
            } else if data.wifi {
                "connected: Lumia-5G".into()
            } else {
                "off".into()
            }
        }
        "bluetooth" => {
            if data.bluetooth {
                "on • discoverable".into()
            } else {
                "off".into()
            }
        }
        "airplane mode" => {
            if data.airplane {
                "on • radios off".into()
            } else {
                "off".into()
            }
        }
        "cellular+SIM" => {
            if data.airplane {
                "radios suspended".into()
            } else if data.cellular {
                "4G LTE • data on".into()
            } else {
                "data off".into()
            }
        }
        "notifications+actions" => format!(
            "{} quick actions • {} alerts",
            data.quick_actions.len(),
            kernel.notifications().notifications().len()
        )
        .into(),
        "display" => {
            let pct = (data.brightness * 100.0).round() as u32;
            let oh = if data.one_handed {
                " • one-handed"
            } else {
                ""
            };
            format!("{pct}% brightness{oh}").into()
        }
        "battery saver" => {
            if data.battery_saver {
                "on • conserving power".into()
            } else {
                "off • normal".into()
            }
        }
        "storage sense" => {
            let usage = kernel.vfs().usage_by_category();
            format!("{} used across VFS", format_bytes(usage.total)).into()
        }
        "date+time" => {
            if data.h24 {
                "24-hour clock".into()
            } else {
                "12-hour clock".into()
            }
        }
        "region+units" => format!("United States • {}", data.units).into(),
        "keyboard" => {
            if data.sounds {
                "Word Flow • key sounds on".into()
            } else {
                "Word Flow • key sounds off".into()
            }
        }
        "cortana" => {
            let loc = if data.location {
                "location on"
            } else {
                "location off"
            };
            format!("{} • {loc}", data.owner_name).into()
        }
        "about" => format!("{} • WP 8.10.14219", data.device_name).into(),
        _ => SharedString::default(),
    }
}

fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_048_576 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else if bytes >= 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

fn current_clock_preview(h24: bool) -> SharedString {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let now = chrono::Local::now();
        let fmt = if h24 {
            "%H:%M  %a, %b %d"
        } else {
            "%I:%M %p  %a, %b %d"
        };
        return now.format(fmt).to_string().into();
    }
    #[cfg(target_arch = "wasm32")]
    {
        if h24 {
            "14:20  Wed, Dec 16".into()
        } else {
            "02:20 PM  Wed, Dec 16".into()
        }
    }
}

fn section_row(
    t: WpThemeHandle,
    title_str: SharedString,
    subtitle_fn: impl Fn() -> SharedString + 'static,
    ic: IconName,
    on_press: impl Fn() + 'static,
) -> View {
    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(title_str.clone())
            .focusable(true)
            .cursor_pointer()
            .w_full()
            .min_h(px(58.0))
            .py(px(tokens::SPACE_2))
            .px(px(tokens::SPACE_2))
            .border_b_1()
            .border_color(move || t.border())
            .flex_row()
            .items_center()
            .gap(px(tokens::SPACE_3))
            .hover(move |s| s.bg(move || t.surface()))
            .active(move |s| press_tilt(s, || false))
            .on_press(move || {
                play_sound(WpSound::Tap);
                trigger_haptic(WpHaptic::Light);
                on_press();
            }),
    )
    .child(
        view()
            .size(px(36.0))
            .bg(move || t.surface())
            .border_1()
            .border_color(move || t.border())
            .flex_row()
            .items_center()
            .justify_center()
            .child(icon(ic).size(px(18.0)).text_color(move || t.accent())),
    )
    .child(
        view()
            .flex_1()
            .min_w(px(0.0))
            .flex_col()
            .gap(px(2.0))
            .child(
                typography::title(text(title_str))
                    .text_color(move || t.foreground())
                    .number_of_lines(1),
            )
            .child(
                typography::caption(text(subtitle_fn))
                    .text_color(move || t.accent())
                    .number_of_lines(1),
            ),
    )
    .child(
        icon(IconName::ChevronRight)
            .size(px(16.0))
            .text_color(move || t.subtle()),
    )
}

fn choice_chip(
    t: WpThemeHandle,
    label: &'static str,
    selected: impl Fn() -> bool + 'static,
    on_press: impl Fn() + 'static,
) -> View {
    let selected = std::rc::Rc::new(selected);
    let sel_bd = selected.clone();
    let sel_bg = selected.clone();
    let sel_fg = selected;
    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(label)
            .focusable(true)
            .cursor_pointer()
            .min_h(px(40.0))
            .px(px(tokens::SPACE_3))
            .py(px(tokens::SPACE_2))
            .border_2()
            .border_color(move || {
                if sel_bd() {
                    t.accent()
                } else {
                    t.control_border()
                }
            })
            .bg(move || if sel_bg() { t.accent() } else { t.surface() })
            .flex_row()
            .items_center()
            .justify_center()
            .active(|s| press_tilt(s, || false))
            .on_press(move || {
                play_sound(WpSound::Tap);
                trigger_haptic(WpHaptic::Selection);
                on_press();
            }),
    )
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

/// Complete Windows Phone 8.1 **Settings** hub wired to `AppKernel.settings()`.
#[component]
pub fn SettingsApp(props: SettingsAppProps, cx: Scope<SettingsAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let ver = kernel.use_version();
    let t = scoped_theme();

    let init = props.initial_tab.get_untracked();
    let initial_page = init.as_ref().and_then(|tab| {
        let lower = tab.to_lowercase();
        SYSTEM_CATEGORIES
            .iter()
            .find(|c| c.id.eq_ignore_ascii_case(&lower))
            .map(|c| SharedString::from(c.id))
    });
    let initial_pivot = match init.as_deref() {
        Some("applications") | Some("apps") => SharedString::from("applications"),
        _ => SharedString::from("system"),
    };

    let active_page = signal(initial_page);
    let pin_editor_open = signal(false);
    let ringtone_open = signal(false);

    // Local transient state for network/Bluetooth/keyboard demo switches
    let connected_wifi = signal(SharedString::from("Lumia-5G"));
    let connected_bt = signal(SharedString::from("Nokia Purity Pro"));
    let cellular_speed = signal(SharedString::from("4G LTE"));
    let word_flow_enabled = signal(true);
    let auto_correct_enabled = signal(true);
    let voice_cortana = signal(true);
    let notif_sound_idx = signal(0usize);

    let k_sub = kernel.clone();
    let render_subpage = move |page_id: SharedString| -> AnyElement {
        let k = k_sub.clone();
        let settings = k.settings();
        let pid = page_id.to_string();

        let body_content: AnyElement = match pid.as_str() {
            "start+theme" => {
                let s_mode_r = settings.clone();
                let s_mode_w = settings.clone();
                let s_acc = settings.clone();
                let s_more_r = settings.clone();
                let s_more_w = settings.clone();
                let s_bg = settings.clone();
                let s_trans_r = settings.clone();
                let s_trans_w = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .child(
                        switch()
                            .label("Background (Off = OLED Dark, On = Light)")
                            .on_label("Light")
                            .off_label("Dark")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_mode_r.with_data(|d| d.theme == ThemeMode::Light))
                            })
                            .on_change(move |on: &bool| {
                                let next = if *on {
                                    ThemeMode::Light
                                } else {
                                    ThemeMode::Dark
                                };
                                s_mode_w.update(|d| d.theme = next);
                            }),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                typography::kicker(text("ACCENT COLOUR"))
                                    .text_color(move || t.subtle()),
                            )
                            .child(
                                view()
                                    .grid()
                                    .grid_cols(5)
                                    .gap(px(tokens::SPACE_2))
                                    .children(WpAccent::ALL.iter().copied().map(move |accent| {
                                        let s_set = s_acc.clone();
                                        let swatch_raw = Theme::dark(accent).accent;
                                        let swatch_bg = AdaptiveColor::new(swatch_raw, swatch_raw);
                                        let is_sel = std::rc::Rc::new(move || {
                                            let _ = ver.get();
                                            s_set.with_data(|d| d.accent == accent)
                                        });
                                        let is_sel_bd = is_sel.clone();
                                        let s_click = s_acc.clone();
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label(format!("Accent {}", accent.name()))
                                            .focusable(true)
                                            .cursor_pointer()
                                            .h(px(44.0))
                                            .bg(swatch_bg)
                                            .border_2()
                                            .border_color(move || {
                                                if is_sel_bd() {
                                                    t.contrast_bg()
                                                } else {
                                                    swatch_bg
                                                }
                                            })
                                            .flex_row()
                                            .items_center()
                                            .justify_center()
                                            .active(|s| press_tilt(s, || false))
                                            .on_press(move || {
                                                play_sound(WpSound::Tap);
                                                trigger_haptic(WpHaptic::Selection);
                                                s_click.update(|d| d.accent = accent);
                                            })
                                            .child(when(
                                                move || is_sel(),
                                                move || {
                                                    icon(IconName::Check)
                                                        .size(px(16.0))
                                                        .text_color(move || t.on_accent())
                                                },
                                            ))
                                            .into_element()
                                    })),
                            ),
                    )
                    .child(
                        switch()
                            .label("Show more tiles (6-column Start grid)")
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
                            .child(
                                typography::kicker(text("START BACKGROUND & TRANSPARENT TILES"))
                                    .text_color(move || t.subtle()),
                            )
                            .child(
                                switch()
                                    .label("Transparent parallax tiles")
                                    .checked(move || {
                                        let _ = ver.get();
                                        Some(s_trans_r.with_data(|d| d.start_background.is_some()))
                                    })
                                    .on_change(move |on: &bool| {
                                        let next = if *on {
                                            Some(SharedString::from("metro-lines"))
                                        } else {
                                            None
                                        };
                                        s_trans_w.update(|d| d.start_background = next.clone());
                                    }),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .flex_wrap()
                                    .gap(px(tokens::SPACE_2))
                                    .children(
                                        [
                                            ("none", None),
                                            ("metro lines", Some("metro-lines")),
                                            ("lumia prism", Some("lumia-prism")),
                                            ("acrylic wave", Some("acrylic-wave")),
                                        ]
                                        .into_iter()
                                        .map(
                                            move |(lbl, preset)| {
                                                let s_read = s_bg.clone();
                                                let s_write = s_bg.clone();
                                                choice_chip(
                                                    t,
                                                    lbl,
                                                    move || {
                                                        let _ = ver.get();
                                                        s_read.with_data(|d| {
                                                            d.start_background.as_deref() == preset
                                                        })
                                                    },
                                                    move || {
                                                        s_write.update(|d| {
                                                            d.start_background =
                                                                preset.map(SharedString::from);
                                                        });
                                                    },
                                                )
                                            },
                                        ),
                                    ),
                            ),
                    )
                    .into_element()
            }
            "lock screen" => {
                let s_wall = settings.clone();
                let s_kids_r = settings.clone();
                let s_kids_w = settings.clone();
                let s_pin = settings.clone();
                let s_pin_btn = settings.clone();
                let s_clr = settings.clone();
                let s_save = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                typography::kicker(text("WALLPAPER BACKGROUND"))
                                    .text_color(move || t.subtle()),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .flex_wrap()
                                    .gap(px(tokens::SPACE_2))
                                    .children(
                                        [
                                            ("Bing Daily", "bing"),
                                            ("Accent", "accent"),
                                            ("My Photo", "/Pictures/Camera Roll/Lumia Sunset.jpg"),
                                        ]
                                        .into_iter()
                                        .map(
                                            move |(lbl, mode_val)| {
                                                let s_r = s_wall.clone();
                                                let s_w = s_wall.clone();
                                                choice_chip(
                                                    t,
                                                    lbl,
                                                    move || {
                                                        let _ = ver.get();
                                                        s_r.with_data(|d| {
                                                            d.lock_wallpaper.as_ref() == mode_val
                                                        })
                                                    },
                                                    move || {
                                                        s_w.update(|d| {
                                                            d.lock_wallpaper =
                                                                SharedString::from(mode_val);
                                                        });
                                                    },
                                                )
                                            },
                                        ),
                                    ),
                            ),
                    )
                    .child(
                        switch()
                            .label("Kid's Corner (swipe left on Lock Screen)")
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
                            .child(
                                typography::kicker(text("PASSWORD / PIN"))
                                    .text_color(move || t.subtle()),
                            )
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
                                        .bg(move || t.surface())
                                        .border_2()
                                        .border_color(move || t.accent())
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
                    .gap(px(tokens::SPACE_4))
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
                            .label("Play system & key sounds")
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
                            .label("Ringer + notifications (0-30)")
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
                            .label("Media + apps (0-30)")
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
                            .child(
                                typography::kicker(text("RINGTONE")).text_color(move || t.subtle()),
                            )
                            .child(
                                button(move || {
                                    let _ = ver.get();
                                    SharedString::from(s_ring.with_data(|d| {
                                        format!("ringtone: {}", d.ringtone)
                                    }))
                                })
                                .on_press(move || ringtone_open.set(true)),
                            ),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                typography::kicker(text("NOTIFICATION ALERT"))
                                    .text_color(move || t.subtle()),
                            )
                            .child(
                                button(move || {
                                    let _ = ver.get();
                                    SharedString::from(s_notif.with_data(|d| {
                                        format!("alert tone: {}", d.notification_sound)
                                    }))
                                })
                                    .on_press(move || {
                                        let next =
                                            (notif_sound_idx.get_untracked() + 1) % tones.len();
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
            "wi-fi" => {
                let s_w_r = settings.clone();
                let s_w_w = settings.clone();
                let s_list = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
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
                                .child(
                                    typography::kicker(text("AVAILABLE NETWORKS"))
                                        .text_color(move || t.subtle()),
                                )
                                .children(
                                    ["Lumia-5G", "MetroCafe_Guest", "Redmond_Corp"]
                                        .into_iter()
                                        .map(move |ssid| {
                                            let is_conn =
                                                move || connected_wifi.get().as_ref() == ssid;
                                            transition_colors(
                                                view()
                                                    .role(AccessibilityRole::Button)
                                                    .label(ssid)
                                                    .cursor_pointer()
                                                    .p(px(tokens::SPACE_3))
                                                    .bg(move || t.surface())
                                                    .border_2()
                                                    .border_color(move || {
                                                        if is_conn() {
                                                            t.accent()
                                                        } else {
                                                            t.border()
                                                        }
                                                    })
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .on_press(move || {
                                                        play_sound(WpSound::Tap);
                                                        connected_wifi
                                                            .set(SharedString::from(ssid));
                                                    }),
                                            )
                                            .child(
                                                view()
                                                    .flex_col()
                                                    .child(typography::subtitle(text(ssid)))
                                                    .child(
                                                        typography::caption(text(move || {
                                                            if is_conn() {
                                                                "connected • secured"
                                                            } else {
                                                                "tap to connect"
                                                            }
                                                        }))
                                                        .text_color(move || t.accent()),
                                                    ),
                                            )
                                            .child(icon(IconName::Wifi).size(px(18.0)))
                                        }),
                                )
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
                    .gap(px(tokens::SPACE_4))
                    .child(
                        switch()
                            .label("Bluetooth status")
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
                                .child(
                                    typography::kicker(text("PAIRED DEVICES"))
                                        .text_color(move || t.subtle()),
                                )
                                .children(
                                    ["Nokia Purity Pro", "Lumia Car Kit", "Surface Pro 3"]
                                        .into_iter()
                                        .map(move |dev| {
                                            let is_conn =
                                                move || connected_bt.get().as_ref() == dev;
                                            transition_colors(
                                                view()
                                                    .role(AccessibilityRole::Button)
                                                    .label(dev)
                                                    .cursor_pointer()
                                                    .p(px(tokens::SPACE_3))
                                                    .bg(move || t.surface())
                                                    .border_2()
                                                    .border_color(move || {
                                                        if is_conn() {
                                                            t.accent()
                                                        } else {
                                                            t.border()
                                                        }
                                                    })
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .on_press(move || {
                                                        play_sound(WpSound::Tap);
                                                        connected_bt.set(SharedString::from(dev));
                                                    }),
                                            )
                                            .child(
                                                view()
                                                    .flex_col()
                                                    .child(typography::subtitle(text(dev)))
                                                    .child(
                                                        typography::caption(text(move || {
                                                            if is_conn() {
                                                                "connected (voice + music)"
                                                            } else {
                                                                "paired"
                                                            }
                                                        }))
                                                        .text_color(move || t.subtle()),
                                                    ),
                                            )
                                            .child(icon(IconName::Bluetooth).size(px(18.0)))
                                        }),
                                )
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
                            .label("Airplane mode")
                            .checked(move || {
                                let _ = ver.get();
                                Some(s_a_r.with_data(|d| d.airplane))
                            })
                            .on_change(move |on: &bool| {
                                let v = *on;
                                s_a_w.update(|d| d.airplane = v);
                            }),
                    )
                    .child(
                        typography::body(text(
                            "Turns off cellular, Wi-Fi, FM radio, and Bluetooth connections simultaneously.",
                        ))
                        .text_color(move || t.subtle()),
                    )
                    .into_element()
            }
            "cellular+SIM" => {
                let s_c_r = settings.clone();
                let s_c_w = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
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
                            .child(
                                typography::kicker(text("HIGHEST CONNECTION SPEED"))
                                    .text_color(move || t.subtle()),
                            )
                            .child(view().flex_row().gap(px(tokens::SPACE_2)).children(
                                ["4G LTE", "3G", "2G (EDGE)"].into_iter().map(move |spd| {
                                    choice_chip(
                                        t,
                                        spd,
                                        move || cellular_speed.get().as_ref() == spd,
                                        move || cellular_speed.set(SharedString::from(spd)),
                                    )
                                }),
                            )),
                    )
                    .child(
                        typography::caption(text("SIM 1: Active • Roaming disabled"))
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
                    .gap(px(tokens::SPACE_4))
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                typography::kicker(text("QUICK ACTIONS IN ACTION CENTER"))
                                    .text_color(move || t.subtle()),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .flex_wrap()
                                    .gap(px(tokens::SPACE_2))
                                    .children(options.into_iter().map(move |(key, lbl)| {
                                        let s_r = s_qa.clone();
                                        let s_w = s_qa.clone();
                                        choice_chip(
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
                    .gap(px(tokens::SPACE_4))
                    .child(
                        slider()
                            .label("Screen brightness (%)")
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
                            .label("One-Handed Reachability mode")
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
                            .label("Screen rotation lock")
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
                    .gap(px(tokens::SPACE_4))
                    .child(
                        switch()
                            .label("Battery Saver")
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
                        typography::body(text(
                            "Conserves battery by limiting background sync and Push Live Tile updates.",
                        ))
                        .text_color(move || t.subtle()),
                    )
                    .child(
                        button("open Battery Saver")
                            .variant(ButtonVariant::Primary)
                            .icon(Some(IconName::Battery))
                            .on_press(move || {
                                let _ = k_bat.launch("battery", None);
                            }),
                    )
                    .into_element()
            }
            "storage sense" => {
                let k_st = k.clone();
                let k_read = k.clone();
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .child(
                        view()
                            .p(px(tokens::SPACE_3))
                            .bg(move || t.surface())
                            .border_1()
                            .border_color(move || t.border())
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                typography::kicker(text("DEVICE STORAGE (VFS)"))
                                    .text_color(move || t.accent()),
                            )
                            .child(
                                typography::body(text(move || {
                                    let _ = ver.get();
                                    let u = k_read.vfs().usage_by_category();
                                    format!(
                                        "Total: {}  •  Pictures: {}  •  Music: {}  •  Docs: {}",
                                        format_bytes(u.total),
                                        format_bytes(u.pictures),
                                        format_bytes(u.music),
                                        format_bytes(u.documents)
                                    )
                                }))
                                .tabular_nums(),
                            ),
                    )
                    .child(
                        button("open Storage Sense")
                            .variant(ButtonVariant::Primary)
                            .icon(Some(IconName::Database))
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
                    .gap(px(tokens::SPACE_4))
                    .child(
                        view()
                            .p(px(tokens::SPACE_3))
                            .bg(move || t.surface())
                            .border_1()
                            .border_color(move || t.border())
                            .child(
                                typography::title(text(move || {
                                    let _ = ver.get();
                                    current_clock_preview(s_prev.with_data(|d| d.h24))
                                }))
                                .tabular_nums(),
                            ),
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
                let s_u = settings.clone();
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                typography::kicker(text("MEASUREMENT UNITS"))
                                    .text_color(move || t.subtle()),
                            )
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
                                        choice_chip(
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
                        typography::body(text(
                            "Country/Region: United States  •  Language: English",
                        ))
                        .text_color(move || t.subtle()),
                    )
                    .into_element()
            }
            "keyboard" => {
                let s_ks_r = settings.clone();
                let s_ks_w = settings;
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .child(
                        switch()
                            .label("Write as I swipe through letters (Word Flow)")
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
                            .label("Play key press sounds")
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
            "cortana" => {
                let s_loc_r = settings.clone();
                let s_loc_w = settings.clone();
                let s_own_r = settings.clone();
                let s_own_w = settings;
                let k_cort = k.clone();
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .child(
                        switch()
                            .label("Location services for Cortana")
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
                            .label("Hey Cortana voice activation")
                            .checked(move || Some(voice_cortana.get()))
                            .on_change(move |on: &bool| voice_cortana.set(*on)),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_1))
                            .child(
                                typography::kicker(text("WHAT CORTANA CALLS YOU"))
                                    .text_color(move || t.subtle()),
                            )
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
                            .icon(Some(IconName::Mic))
                            .on_press(move || {
                                let _ = k_cort.launch("cortana", None);
                            }),
                    )
                    .into_element()
            }
            "about" => {
                let s_dev_r = settings.clone();
                let s_dev_w = settings.clone();
                let s_oobe = settings;
                let k_oobe = k.clone();
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_1))
                            .child(
                                typography::kicker(text("PHONE NAME"))
                                    .text_color(move || t.subtle()),
                            )
                            .child(
                                input()
                                    .value(move || {
                                        let _ = ver.get();
                                        Some(s_dev_r.with_data(|d| d.device_name.clone()))
                                    })
                                    .placeholder(Some("My Lumia".into()))
                                    .on_change(move |val: &SharedString| {
                                        s_dev_w.update(|d| d.device_name = val.clone());
                                    }),
                            ),
                    )
                    .child(
                        view()
                            .p(px(tokens::SPACE_3))
                            .bg(move || t.surface())
                            .border_1()
                            .border_color(move || t.border())
                            .flex_col()
                            .gap(px(tokens::SPACE_1))
                            .child(typography::subtitle(text("Nokia Lumia 930")))
                            .child(
                                typography::caption(text(
                                    "Software: Windows Phone 8.1 Update 1\nOS version: 8.10.14219.341\nRAM: 2.0 GB  •  Storage: 32 GB",
                                ))
                                .text_color(move || t.subtle()),
                            ),
                    )
                    .child(
                        button("run first-boot OOBE wizard")
                            .on_press(move || {
                                s_oobe.update(|d| d.first_run = true);
                                k_oobe.set_oobe_open(true);
                            }),
                    )
                    .into_element()
            }
            _ => view().into_element(),
        };

        view()
            .w_full()
            .h_full()
            .flex_col()
            .bg(move || t.background())
            .text_color(move || t.foreground())
            .child(
                view()
                    .w_full()
                    .px(px(tokens::SPACE_6))
                    .pt(px(tokens::SPACE_6))
                    .pb(px(tokens::SPACE_2))
                    .flex_col()
                    .gap(px(tokens::SPACE_1))
                    .child(typography::kicker(text("SETTINGS")).text_color(move || t.accent()))
                    .child(
                        typography::header(text(page_id.to_lowercase()))
                            .text_color(move || t.foreground())
                            .number_of_lines(1),
                    ),
            )
            .child(
                scroll()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .px(px(tokens::SPACE_6))
                    .child(view().py(px(tokens::SPACE_3)).child(body_content)),
            )
            .child(
                application_bar().child(
                    app_bar_button()
                        .icon(Some(IconName::ArrowLeft))
                        .label("back")
                        .on_press(move || active_page.set(None)),
                ),
            )
            .into_element()
    };

    let k_sys = kernel.clone();
    let k_apps = kernel.clone();
    let s_ring_picker = kernel.settings();
    let s_ring_sel = kernel.settings();

    view()
        .relative()
        .w_full()
        .h_full()
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(dynamic(move || {
            if let Some(pid) = active_page.get() {
                render_subpage(pid)
            } else {
                let k_sys = k_sys.clone();
                let k_apps = k_apps.clone();
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .child(
                        pivot()
                            .title(Some(SharedString::from("SETTINGS")))
                            .default_active(Some(initial_pivot.clone()))
                            .child(
                                pivot_item()
                                    .header("system")
                                    .value(Some("system".into()))
                                    .child(
                                        scroll()
                                            .flex_1()
                                            .min_h(px(0.0))
                                            .w_full()
                                            .px(px(tokens::SPACE_4))
                                            .child(
                                                view().flex_col().pb(px(tokens::SPACE_6)).children(
                                                    SYSTEM_CATEGORIES.iter().map(|cat| {
                                                        let k_row = k_sys.clone();
                                                        let cid = cat.id;
                                                        section_row(
                                                            t,
                                                            SharedString::from(cat.title),
                                                            move || {
                                                                let _ = ver.get();
                                                                k_row.settings().with_data(|d| {
                                                                    category_summary(cid, d, &k_row)
                                                                })
                                                            },
                                                            cat.icon,
                                                            move || {
                                                                active_page.set(Some(
                                                                    SharedString::from(cid),
                                                                ));
                                                            },
                                                        )
                                                    }),
                                                ),
                                            ),
                                    ),
                            )
                            .child(
                                pivot_item()
                                    .header("applications")
                                    .value(Some("applications".into()))
                                    .child(
                                        scroll()
                                            .flex_1()
                                            .min_h(px(0.0))
                                            .w_full()
                                            .px(px(tokens::SPACE_4))
                                            .child(
                                                view().flex_col().pb(px(tokens::SPACE_6)).children(
                                                    APP_SETTINGS.iter().map(|entry| {
                                                        let k_launch = k_apps.clone();
                                                        let app_id = entry.id;
                                                        section_row(
                                                            t,
                                                            SharedString::from(entry.title),
                                                            move || {
                                                                SharedString::from(entry.subtitle)
                                                            },
                                                            entry.icon,
                                                            move || {
                                                                let _ =
                                                                    k_launch.launch(app_id, None);
                                                            },
                                                        )
                                                    }),
                                                ),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        application_bar().child(
                            app_bar_button()
                                .icon(Some(IconName::Close))
                                .label("close")
                                .on_press(move || cx.emit(SettingsAppEvent::Close)),
                        ),
                    )
                    .into_element()
            }
        }))
        .child(
            ringtone_chooser()
                .open(move || Some(ringtone_open.get()))
                .selected(move || {
                    let _ = ver.get();
                    Some(s_ring_sel.with_data(|d| d.ringtone.clone()))
                })
                .on_open_change(move |o: &bool| ringtone_open.set(*o))
                .on_pick(move |picked: &SharedString| {
                    s_ring_picker.update(|d| d.ringtone = picked.clone());
                    ringtone_open.set(false);
                })
                .on_cancel(move || ringtone_open.set(false)),
        )
}

/// Registers [`SettingsApp`] in the `nsh-wpui` component registry.
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<SettingsApp>();
}
