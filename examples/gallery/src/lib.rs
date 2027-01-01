//! Pure-Rust NSH-WPUI Gallery — clean, un-nested showcase of Windows Phone
//! components, full-bleed Panorama Hub, and the complete 21-app `WpOsShell`.

mod cat_advanced;
mod cat_basic;
mod cat_i18n;
mod cat_toolkit;

use std::{collections::HashMap, rc::Rc};

use nsh_core::{
    Size as WindowSize,
    desktop::MenuRole,
    element::{
        LayoutDirection,
        desktop::{MenuItem as DesktopMenuItem, set_application_menu, window as app_window},
    },
    i18n::{Translations, add_translations, available_locales},
    prelude::*,
};
use nsh_wpui::{
    self as wp, AppBarMode, ButtonVariant, CharmKind, GlanceNightColor, GlanceNotification,
    IconName, LockBadge, NotificationItem, OobeWizardEvent, PhoneCallState, QuickActionItem,
    ResetGearState, TaskCard, ThemeMode, WpAccent, WpEra, WpSound, active_theme, tokens,
};

use crate::{
    cat_advanced::{
        RootBarsState, RootOverlayLaunchers, cat_contract_pickers, cat_dialogs_progress,
        cat_media_maps_charts, cat_navigation_bars, cat_system_overlays_hud,
    },
    cat_basic::{
        cat_buttons_actions, cat_inputs_keyboards, cat_tiles_lists_data, cat_toggles_pickers,
        cat_typography_icons,
    },
    cat_i18n::cat_i18n_localization,
    cat_toolkit::cat_wp_toolkit_winrt,
};

/// Returns the built-in English / Simplified Chinese / Traditional Chinese
/// [`Translations`] bundle loaded from `examples/gallery/locales/`.
pub fn gallery_translations() -> Translations {
    let en = include_str!("../locales/en.json");
    let zh_cn = include_str!("../locales/zh-CN.json");
    let zh_tw = include_str!("../locales/zh-TW.json");
    let json = format!(r#"{{"en":{en},"zh":{zh_cn},"zh-CN":{zh_cn},"zh-TW":{zh_tw}}}"#);
    Translations::from_json(&json).expect("valid gallery locale JSON bundles")
}

fn parse_flat_locale_json(raw: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim().trim_end_matches(',');
        if let Some((k_raw, v_raw)) = trimmed.split_once(':')
            && let (Some(k), Some(v)) = (unquote_json_str(k_raw.trim()), unquote_json_str(v_raw.trim()))
        {
            map.insert(k, v);
        }
    }
    map
}

fn unquote_json_str(s: &str) -> Option<String> {
    let inner = s.strip_prefix('"')?.strip_suffix('"')?;
    Some(
        inner
            .replace("\\\"", "\"")
            .replace("\\\\", "\\")
            .replace("\\n", "\n"),
    )
}

fn gallery_translations_map() -> HashMap<String, HashMap<String, String>> {
    let en = parse_flat_locale_json(include_str!("../locales/en.json"));
    let zh_cn = parse_flat_locale_json(include_str!("../locales/zh-CN.json"));
    let zh_tw = parse_flat_locale_json(include_str!("../locales/zh-TW.json"));
    HashMap::from([
        ("en".to_owned(), en),
        ("zh".to_owned(), zh_cn.clone()),
        ("zh-CN".to_owned(), zh_cn),
        ("zh-TW".to_owned(), zh_tw),
    ])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RootMode {
    Catalog,
    Panorama,
    Os,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Category {
    TypographyIcons,
    ButtonsActions,
    InputsKeyboards,
    TogglesPickers,
    TilesListsData,
    NavigationBars,
    DialogsProgress,
    I18nLocalization,
    ContractPickers,
    MediaMapsCharts,
    SystemOverlaysHud,
    WpToolkitWinRt,
}

impl Category {
    const ALL: [Category; 12] = [
        Category::TypographyIcons,
        Category::ButtonsActions,
        Category::InputsKeyboards,
        Category::TogglesPickers,
        Category::TilesListsData,
        Category::NavigationBars,
        Category::DialogsProgress,
        Category::I18nLocalization,
        Category::WpToolkitWinRt,
        Category::MediaMapsCharts,
        Category::ContractPickers,
        Category::SystemOverlaysHud,
    ];

    fn key_prefix(self) -> &'static str {
        match self {
            Category::TypographyIcons => "cat.typography",
            Category::ButtonsActions => "cat.buttons",
            Category::InputsKeyboards => "cat.inputs",
            Category::TogglesPickers => "cat.toggles",
            Category::TilesListsData => "cat.tiles",
            Category::NavigationBars => "cat.navigation",
            Category::DialogsProgress => "cat.dialogs",
            Category::I18nLocalization => "cat.i18n",
            Category::WpToolkitWinRt => "cat.toolkit",
            Category::MediaMapsCharts => "cat.media",
            Category::ContractPickers => "cat.contracts",
            Category::SystemOverlaysHud => "cat.overlays",
        }
    }

    fn title(self) -> SharedString {
        SharedString::from(t!(format!("{}.title", self.key_prefix()).as_str()))
    }

    fn subtitle(self) -> SharedString {
        SharedString::from(t!(format!("{}.subtitle", self.key_prefix()).as_str()))
    }

    fn matches_query(self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        let prefix = self.key_prefix();
        let tk = format!("{prefix}.title");
        let sk = format!("{prefix}.subtitle");
        let kk = format!("{prefix}.keywords");
        [
            t!(tk.as_str()),
            t!(sk.as_str()),
            t!(kk.as_str()),
            t!(tk.as_str(), locale = "en"),
            t!(sk.as_str(), locale = "en"),
            t!(kk.as_str(), locale = "en"),
            t!(tk.as_str(), locale = "zh-CN"),
            t!(sk.as_str(), locale = "zh-CN"),
            t!(kk.as_str(), locale = "zh-CN"),
        ]
        .iter()
        .any(|s| s.to_lowercase().contains(&q))
    }
}

const ACCENT_NAMES: [&str; 6] = ["Cyan", "Emerald", "Cobalt", "Magenta", "Amber", "Crimson"];

const ACCENT_CYCLE: [WpAccent; 6] = [
    WpAccent::Cyan,
    WpAccent::Emerald,
    WpAccent::Cobalt,
    WpAccent::Magenta,
    WpAccent::Amber,
    WpAccent::Crimson,
];

/// Root component of the pure-Rust NSH-WPUI Gallery.
///
/// Uses `desktop::window()` so desktop runners (`cargo run`, `nsh run`,
/// `nsh test --target linux`) open a visible user window at phone proportions
/// `(420x820)`, while Android / iOS / Web render directly into the single
/// app surface.
#[component]
pub fn Gallery() -> impl IntoElement {
    app_window()
        .id("main")
        .title("NSH-WPUI Gallery")
        .default_size(WindowSize::new(px(420.0), px(820.0)))
        .content(gallery_body)
}

fn gallery_body() -> impl IntoElement {
    wp::init();
    if available_locales().is_empty() {
        add_translations(gallery_translations_map());
    }

    let mode = signal(RootMode::Catalog);
    let active_cat = signal(None::<Category>);
    let back_history = signal(Vec::<(RootMode, Option<Category>)>::new());
    let forward_history = signal(Vec::<(RootMode, Option<Category>)>::new());

    let navigate_to = move |next_mode: RootMode, next_cat: Option<Category>| {
        let cur = (mode.get_untracked(), active_cat.get_untracked());
        let next = (next_mode, next_cat);
        if cur == next {
            return;
        }
        back_history.update(|h| h.push(cur));
        forward_history.set(Vec::new());
        mode.set(next_mode);
        active_cat.set(next_cat);
    };

    let navigate_back_route = move || -> bool {
        let prev = back_history.with_untracked(|h| h.last().copied());
        if let Some((pm, pc)) = prev {
            let cur = (mode.get_untracked(), active_cat.get_untracked());
            back_history.update(|h| {
                let _ = h.pop();
            });
            forward_history.update(|f| f.push(cur));
            mode.set(pm);
            active_cat.set(pc);
            true
        } else if active_cat.get_untracked().is_some() {
            let cur = (mode.get_untracked(), active_cat.get_untracked());
            forward_history.update(|f| f.push(cur));
            active_cat.set(None);
            true
        } else if mode.get_untracked() != RootMode::Catalog {
            let cur = (mode.get_untracked(), active_cat.get_untracked());
            forward_history.update(|f| f.push(cur));
            mode.set(RootMode::Catalog);
            true
        } else {
            false
        }
    };

    let navigate_forward_route = move || -> bool {
        let next = forward_history.with_untracked(|f| f.last().copied());
        if let Some((nm, nc)) = next {
            let cur = (mode.get_untracked(), active_cat.get_untracked());
            forward_history.update(|f| {
                let _ = f.pop();
            });
            back_history.update(|h| h.push(cur));
            mode.set(nm);
            active_cat.set(nc);
            true
        } else {
            false
        }
    };

    let appbar_mode = signal(AppBarMode::Mini);
    let appbar_open = signal(false);
    let accent_idx = signal(0_usize);
    let about_open = signal(false);
    let filter_query = signal(SharedString::default());

    // Root shell curtains & global HUD overlays (zero nesting)
    let ac_open = signal(false);
    let locked = signal(false);
    let ts_open = signal(false);
    let vol_open = signal(false);
    let ringer_vol = signal(18_u32);
    let media_vol = signal(20_u32);
    let vol_vibrate = signal(true);
    let power_open = signal(false);
    let cortana_open = signal(false);
    let incoming_open = signal(false);
    let call_open = signal(false);
    let call_muted = signal(false);
    let call_speaker = signal(false);
    let call_hold = signal(false);
    let call_bt = signal(false);
    let oobe_open = signal(false);
    let charms_open = signal(false);
    let charms_active = signal(None::<CharmKind>);
    let glance_open = signal(false);
    let glance_color = signal(GlanceNightColor::Default);
    let splash_open = signal(false);
    let alarm_open = signal(false);
    let alarm_last_action = signal(SharedString::from("none"));
    let reset_gear_open = signal(false);
    let reset_gear_state = signal(ResetGearState::Spinning);
    let reset_gear_progress = signal(Some(68.0_f32));
    let grid_helper = signal(false);
    let last_hud_event = signal(SharedString::from("none"));

    let notifications = signal(vec![
        NotificationItem::new("n1", "OUTLOOK MAIL", "Design review ready")
            .body("Pure-Rust Windows Phone Gallery verified.")
            .time("10:18")
            .icon(IconName::Mail),
        NotificationItem::new("n2", "MESSAGING", "Mina Sato")
            .body("Zero nested shells — crisp and clear.")
            .time("10:15")
            .icon(IconName::Message),
    ]);

    let tasks = signal(vec![
        TaskCard::new("catalog", "WPUI Gallery")
            .subtitle("Component Catalog")
            .icon(IconName::Grid)
            .active(true)
            .accent(WpAccent::Cyan),
        TaskCard::new("panorama", "Panorama Hub")
            .subtitle("Full-screen Parallax")
            .icon(IconName::Home)
            .accent(WpAccent::Emerald),
        TaskCard::new("os", "WP Full System")
            .subtitle("21 Built-in Apps")
            .icon(IconName::Phone)
            .accent(WpAccent::Cobalt),
    ]);

    let quick_actions = vec![
        QuickActionItem::new("wifi", "wi-fi", IconName::Wifi)
            .active(true)
            .detail("Contoso-5G"),
        QuickActionItem::new("bt", "bluetooth", IconName::Bluetooth).detail("Off"),
        QuickActionItem::new("airplane", "airplane", IconName::Airplane).detail("Off"),
        QuickActionItem::new("theme", "theme", IconName::Moon).active(true),
    ];

    let bars_state = RootBarsState {
        appbar_mode,
        appbar_open,
        open_panorama: Rc::new(move || navigate_to(RootMode::Panorama, None)),
    };

    let overlay_launchers = RootOverlayLaunchers {
        open_action_center: Rc::new(move || {
            ac_open.set(true);
            last_hud_event.set("Opened ActionCenter".into());
        }),
        open_lock_screen: Rc::new(move || {
            locked.set(true);
            last_hud_event.set("Locked screen".into());
        }),
        open_task_switcher: Rc::new(move || {
            ts_open.set(true);
            last_hud_event.set("Opened TaskSwitcher".into());
        }),
        open_volume: Rc::new(move || {
            vol_open.set(true);
            last_hud_event.set("Opened VolumeOverlay".into());
        }),
        open_power: Rc::new(move || {
            power_open.set(true);
            last_hud_event.set("Opened PowerOffCurtain".into());
        }),
        open_cortana: Rc::new(move || {
            cortana_open.set(true);
            last_hud_event.set("Opened CortanaOverlay".into());
        }),
        open_incoming_call: Rc::new(move || {
            incoming_open.set(true);
            last_hud_event.set("Simulated incoming call".into());
        }),
        open_phone_call: Rc::new(move || {
            call_open.set(true);
            last_hud_event.set("Opened PhoneCallScreen".into());
        }),
        open_oobe: Rc::new(move || {
            oobe_open.set(true);
            last_hud_event.set("Opened OobeWizard".into());
        }),
        open_charms: Rc::new(move || {
            charms_open.set(true);
            last_hud_event.set("Opened CharmsBar".into());
        }),
        open_glance: Rc::new(move || {
            glance_open.set(true);
            last_hud_event.set("Opened GlanceScreen".into());
        }),
        open_splash: Rc::new(move || {
            splash_open.set(true);
            last_hud_event.set("Opened SplashScreen".into());
        }),
        open_alarm_curtain: Rc::new(move || {
            alarm_open.set(true);
            last_hud_event.set("Opened AlarmRingCurtain".into());
        }),
        open_reset_gear: Rc::new(move || {
            reset_gear_open.set(true);
            last_hud_event.set("Opened ResetGearOverlay".into());
        }),
        reset_gear_state,
        reset_gear_progress,
        alarm_last_action: alarm_last_action.read_only(),
        glance_color,
        open_os_shell: Rc::new(move || {
            navigate_to(RootMode::Os, None);
        }),
        toggle_grid: Rc::new(move || {
            grid_helper.update(|g| *g = !*g);
            last_hud_event.set(
                if grid_helper.get_untracked() {
                    "MetroGridHelper: ON"
                } else {
                    "MetroGridHelper: OFF"
                }
                .into(),
            );
        }),
        grid_active: grid_helper.read_only(),
        last_event: last_hud_event.read_only(),
    };

    let toggle_theme = move || {
        let next = match active_theme().mode() {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
            _ => ThemeMode::Dark,
        };
        wp::set_mode(next);
    };

    let toggle_language = move || {
        let next = if wp::is_chinese() { "en-US" } else { "zh-CN" };
        let _ = wp::set_app_locale(Some(next));
        let label = if next == "zh-CN" {
            "简体中文"
        } else {
            "English"
        };
        wp::toast(t!("toast.lang", locale = next, lang = label));
    };

    let dismiss_open_hud = move || -> bool {
        if reset_gear_open.get_untracked() {
            reset_gear_open.set(false);
            last_hud_event.set("ResetGearOverlay dismissed".into());
            true
        } else if alarm_open.get_untracked() {
            alarm_open.set(false);
            alarm_last_action.set("Dismissed".into());
            last_hud_event.set("AlarmRingCurtain dismissed".into());
            true
        } else if splash_open.get_untracked() {
            splash_open.set(false);
            true
        } else if glance_open.get_untracked() {
            glance_open.set(false);
            true
        } else if charms_open.get_untracked() {
            charms_open.set(false);
            true
        } else if power_open.get_untracked() {
            power_open.set(false);
            true
        } else if vol_open.get_untracked() {
            vol_open.set(false);
            true
        } else if cortana_open.get_untracked() {
            cortana_open.set(false);
            true
        } else if incoming_open.get_untracked() {
            incoming_open.set(false);
            true
        } else if call_open.get_untracked() {
            call_open.set(false);
            true
        } else if oobe_open.get_untracked() {
            oobe_open.set(false);
            true
        } else if about_open.get_untracked() {
            about_open.set(false);
            true
        } else if ac_open.get_untracked() {
            ac_open.set(false);
            true
        } else if ts_open.get_untracked() {
            ts_open.set(false);
            true
        } else if appbar_open.get_untracked() {
            appbar_open.set(false);
            true
        } else {
            false
        }
    };

    let can_any_back = move || {
        reset_gear_open.get_untracked()
            || alarm_open.get_untracked()
            || splash_open.get_untracked()
            || glance_open.get_untracked()
            || charms_open.get_untracked()
            || power_open.get_untracked()
            || vol_open.get_untracked()
            || cortana_open.get_untracked()
            || incoming_open.get_untracked()
            || call_open.get_untracked()
            || oobe_open.get_untracked()
            || about_open.get_untracked()
            || ac_open.get_untracked()
            || ts_open.get_untracked()
            || appbar_open.get_untracked()
            || !back_history.with_untracked(Vec::is_empty)
            || active_cat.get_untracked().is_some()
            || mode.get_untracked() != RootMode::Catalog
    };

    let handle_back = move || {
        if !dismiss_open_hud() {
            let _ = navigate_back_route();
        }
    };

    on_key("mod+t", move |_| toggle_theme());
    on_key("mod+l", move |_| toggle_language());
    on_key("mod+g", move |_| {
        grid_helper.update(|g| *g = !*g);
    });
    on_key("escape", move |_| {
        handle_back();
    });

    let cycle_accent = move || {
        let idx = (accent_idx.get_untracked() + 1) % ACCENT_CYCLE.len();
        accent_idx.set(idx);
        let a = ACCENT_CYCLE[idx];
        wp::set_accent(a);
        let name = format!("{a:?}");
        wp::toast(t!("toast.accent", name = name));
    };

    // Native desktop application menu (macOS menu bar / Linux & Windows window menu).
    set_application_menu(vec![
        DesktopMenuItem::submenu(
            "Navigate",
            [
                DesktopMenuItem::new("Back")
                    .shortcut("alt+left")
                    .on_select(move || {
                        handle_back();
                    }),
                DesktopMenuItem::new("Forward")
                    .shortcut("alt+right")
                    .on_select(move || {
                        let _ = navigate_forward_route();
                    }),
                DesktopMenuItem::separator(),
                DesktopMenuItem::new("Catalog Home").on_select(move || {
                    navigate_to(RootMode::Catalog, None);
                }),
                DesktopMenuItem::new("Panorama Hub").on_select(move || {
                    navigate_to(RootMode::Panorama, None);
                }),
                DesktopMenuItem::new("Windows Phone OS Shell").on_select(move || {
                    navigate_to(RootMode::Os, None);
                }),
                DesktopMenuItem::separator(),
                DesktopMenuItem::role(MenuRole::Quit),
            ],
        ),
        DesktopMenuItem::submenu(
            "View",
            [
                DesktopMenuItem::new("Toggle Dark / Light Theme")
                    .shortcut("mod+t")
                    .on_select(move || toggle_theme()),
                DesktopMenuItem::new("Cycle Accent Color").on_select(move || cycle_accent()),
                DesktopMenuItem::new("Switch Language (EN / 中文)")
                    .shortcut("mod+l")
                    .on_select(move || toggle_language()),
                DesktopMenuItem::new("Toggle 25px Metro Grid")
                    .shortcut("mod+g")
                    .on_select(move || {
                        grid_helper.update(|g| *g = !*g);
                    }),
            ],
        ),
        DesktopMenuItem::submenu(
            "Help",
            [DesktopMenuItem::new("About NSH-WPUI Gallery").on_select(move || {
                about_open.set(true);
            })],
        ),
    ]);

    view()
        .relative()
        .size_full()
        .direction(move || {
            if wp::is_rtl() {
                LayoutDirection::Rtl
            } else {
                LayoutDirection::Ltr
            }
        })
        .bg(move || tokens::background())
        .child(dynamic(move || match mode.get() {
            RootMode::Os => wp::wp_os_shell()
                .show_hardware_strip(true)
                .exit_label(move || Some(SharedString::from(t!("home.exit_os"))))
                .on_exit(move || {
                    navigate_to(RootMode::Catalog, None);
                })
                .into_element(),

            RootMode::Panorama => wp::wp_shell()
                .safe_area(true)
                .status_bar(false)
                .system_nav_bar(false)
                .can_go_back(true)
                .can_go_forward(move || !forward_history.with(Vec::is_empty))
                .on_back(move || handle_back())
                .on_forward(move || {
                    let _ = navigate_forward_route();
                })
                .on_start(move || navigate_to(RootMode::Catalog, None))
                .child(
                    wp::panorama()
                        .title(move || SharedString::from(t!("panorama.title")))
                        .child(
                            wp::panorama_section()
                                .header(move || SharedString::from(t!("panorama.whats_new")))
                                .child(
                                    view()
                                        .w_full()
                                        .flex_col()
                                        .gap(px(tokens::SPACE_4))
                                        .child(wp::body(move || t!("panorama.whats_new_body")))
                                        .child(
                                            wp::tile()
                                                .title("Alex Morgan")
                                                .subtitle("Seattle · Lumia 930")
                                                .icon(IconName::People)
                                                .accent(WpAccent::Cyan),
                                        )
                                        .child(
                                            wp::button(move || t!("panorama.back_btn"))
                                                .primary()
                                                .on_press(move || {
                                                    navigate_to(RootMode::Catalog, None);
                                                }),
                                        ),
                                ),
                        )
                        .child(
                            wp::panorama_section()
                                .header(move || SharedString::from(t!("panorama.recent")))
                                .child(
                                    view()
                                        .w_full()
                                        .flex_col()
                                        .gap(px(tokens::SPACE_3))
                                        .child(
                                            wp::list_item()
                                                .title("Outlook Mail")
                                                .subtitle("Windows Phone Gallery shipped in pure Rust")
                                                .meta("10:18")
                                                .icon(IconName::Mail),
                                        )
                                        .child(
                                            wp::list_item()
                                                .title("Mina Sato")
                                                .subtitle("Let's verify screenshots on Linux")
                                                .meta("09:42")
                                                .icon(IconName::Message),
                                        )
                                        .child(
                                            wp::list_item()
                                                .title("OneDrive")
                                                .subtitle("Metro_Tokens_Spec.pdf synced")
                                                .meta("Yesterday")
                                                .icon(IconName::Cloud),
                                        ),
                                ),
                        )
                        .child(
                            wp::panorama_section()
                                .header(move || SharedString::from(t!("panorama.pinned")))
                                .child(
                                    wp::tile_grid()
                                        .columns(2)
                                        .child(
                                            wp::tile()
                                                .title(move || {
                                                    SharedString::from(t!("panorama.toggle_theme"))
                                                })
                                                .icon(IconName::Moon)
                                                .accent(WpAccent::Cobalt)
                                                .on_press(toggle_theme),
                                        )
                                        .child(
                                            wp::tile()
                                                .title(move || {
                                                    SharedString::from(t!("panorama.back_tile"))
                                                })
                                                .icon(IconName::Grid)
                                                .accent(WpAccent::Emerald)
                                                .on_press(move || navigate_to(RootMode::Catalog, None)),
                                        ),
                                ),
                        ),
                )
                .into_element(),

            RootMode::Catalog => {
                let qa = quick_actions.clone();
                let bars = bars_state.clone();
                let hud = overlay_launchers.clone();

                view()
                    .relative()
                    .size_full()
                    .child(
                        wp::wp_shell()
                            .safe_area(true)
                            .status_bar(false)
                            .system_nav_bar(false)
                            .can_go_back(move || {
                                can_any_back()
                                    || active_cat.get().is_some()
                                    || !back_history.with(Vec::is_empty)
                            })
                            .can_go_forward(move || !forward_history.with(Vec::is_empty))
                            .action_center_open(move || Some(ac_open.get()))
                            .on_action_center_open_change(move |v: &bool| ac_open.set(*v))
                            .locked(move || Some(locked.get()))
                            .on_locked_change(move |v: &bool| locked.set(*v))
                            .task_switcher_open(move || Some(ts_open.get()))
                            .on_task_switcher_open_change(move |v: &bool| ts_open.set(*v))
                            .on_back(move || handle_back())
                            .on_forward(move || {
                                let _ = navigate_forward_route();
                            })
                            .on_start(move || navigate_to(RootMode::Catalog, None))
                            .on_search(move || cortana_open.update(|v| *v = !*v))
                            .application_bar(
                                wp::application_bar()
                                    .mode(move || appbar_mode.get())
                                    .open(move || Some(appbar_open.get()))
                                    .on_open_change(move |v: &bool| appbar_open.set(*v))
                                    .child(
                                        wp::app_bar_button()
                                            .label(move || SharedString::from(t!("appbar.theme")))
                                            .icon(IconName::Moon)
                                            .on_press(toggle_theme),
                                    )
                                    .child(
                                        wp::app_bar_button()
                                            .label(move || SharedString::from(t!("appbar.accent")))
                                            .icon(IconName::Star)
                                            .on_press(cycle_accent),
                                    )
                                    .child(
                                        wp::app_bar_button()
                                            .label(move || {
                                                SharedString::from(t!("appbar.panorama"))
                                            })
                                            .icon(IconName::Grid)
                                            .on_press(move || navigate_to(RootMode::Panorama, None)),
                                    )
                                    .child(
                                        wp::app_bar_menu_item()
                                            .label(move || SharedString::from(t!("appbar.lang")))
                                            .on_press(toggle_language),
                                    )
                                    .child(
                                        wp::app_bar_menu_item()
                                            .label(move || SharedString::from(t!("appbar.grid")))
                                            .on_press(move || grid_helper.update(|g| *g = !*g)),
                                    )
                                    .child(
                                        wp::app_bar_menu_item()
                                            .label(move || SharedString::from(t!("appbar.about")))
                                            .on_press(move || about_open.set(true)),
                                    )
                                    .child(
                                        wp::app_bar_menu_item()
                                            .label(move || SharedString::from(t!("appbar.os")))
                                            .on_press(move || navigate_to(RootMode::Os, None)),
                                    ),
                            )
                            .action_center(
                                wp::action_center()
                                    .open(move || Some(ac_open.get()))
                                    .on_open_change(move |v: &bool| ac_open.set(*v))
                                    .quick_actions(qa)
                                    .notifications(move || notifications.get())
                                    .battery_percent(88_u32)
                                    .charging(true)
                                    .on_quick_action(move |id: &SharedString| {
                                        if id.as_ref() == "theme" {
                                            toggle_theme();
                                        }
                                        last_hud_event
                                            .set(format!("ActionCenter toggle: {id}").into());
                                    })
                                    .on_notification_dismiss(move |id: &SharedString| {
                                        let target = id.clone();
                                        notifications
                                            .update(|list| list.retain(|n| n.id != target));
                                    })
                                    .on_clear_all(move || notifications.set(Vec::new())),
                            )
                            .lock_screen(
                                wp::lock_screen()
                                    .locked(move || Some(locked.get()))
                                    .on_locked_change(move |v: &bool| locked.set(*v))
                                    .time("10:24")
                                    .date("friday, april 17")
                                    .detail("NSH-WPUI Gallery · Pure-Rust Windows Phone UI")
                                    .badges(vec![
                                        LockBadge::new(IconName::Mail, 2),
                                        LockBadge::new(IconName::Message, 1),
                                    ]),
                            )
                            .task_switcher(
                                wp::task_switcher()
                                    .open(move || Some(ts_open.get()))
                                    .on_open_change(move |v: &bool| ts_open.set(*v))
                                    .tasks(move || tasks.get())
                                    .on_select(move |id: &SharedString| {
                                        ts_open.set(false);
                                        match id.as_ref() {
                                            "panorama" => navigate_to(RootMode::Panorama, None),
                                            "os" => navigate_to(RootMode::Os, None),
                                            _ => {}
                                        }
                                    })
                                    .on_close_task(move |id: &SharedString| {
                                        let target = id.clone();
                                        tasks.update(|list| list.retain(|t| t.id != target));
                                    }),
                            )
                            .child(
                                view()
                                    .flex_1()
                                    .min_h_0()
                                    .w_full()
                                    .child(dynamic(move || match active_cat.get() {
                                        None => catalog_home(
                                            filter_query,
                                            move |cat| navigate_to(RootMode::Catalog, Some(cat)),
                                            toggle_theme,
                                            toggle_language,
                                            accent_idx,
                                        ),
                                        Some(cat) => catalog_detail(
                                            cat,
                                            move || handle_back(),
                                            bars.clone(),
                                            hud.clone(),
                                        ),
                                    })),
                            ),
                    )
                    .child(
                        wp::volume_overlay()
                            .open(move || Some(vol_open.get()))
                            .on_open_change(move |v: &bool| vol_open.set(*v))
                            .ringer_volume(move || Some(ringer_vol.get()))
                            .media_volume(move || Some(media_vol.get()))
                            .vibrate(move || Some(vol_vibrate.get()))
                            .on_ringer_change(move |v: &u32| ringer_vol.set(*v))
                            .on_media_change(move |v: &u32| media_vol.set(*v))
                            .on_vibrate_change(move |v: &bool| vol_vibrate.set(*v))
                            .auto_hide_ms(0),
                    )
                    .child(
                        wp::power_off_curtain()
                            .open(move || Some(power_open.get()))
                            .on_open_change(move |v: &bool| power_open.set(*v))
                            .on_power_off(move || {
                                power_open.set(false);
                                last_hud_event.set("PowerOff confirmed".into());
                                wp::toast("Slide to power off confirmed");
                            }),
                    )
                    .child(
                        wp::cortana_overlay()
                            .open(move || Some(cortana_open.get()))
                            .on_open_change(move |v: &bool| cortana_open.set(*v))
                            .owner_name(Some("Lumia owner".into()))
                            .on_submit(move |q: &SharedString| {
                                last_hud_event.set(format!("Cortana: {q}").into());
                            }),
                    )
                    .child(
                        wp::incoming_call_banner()
                            .open(move || Some(incoming_open.get()))
                            .on_open_change(move |v: &bool| incoming_open.set(*v))
                            .caller_name("Alex Morgan")
                            .caller_number("(206) 555-0194")
                            .caller_label(Some("mobile".into()))
                            .on_answer(move || {
                                incoming_open.set(false);
                                call_open.set(true);
                                last_hud_event.set("Answered incoming call".into());
                            })
                            .on_ignore(move || {
                                incoming_open.set(false);
                                last_hud_event.set("Ignored incoming call".into());
                            }),
                    )
                    .child(
                        wp::phone_call_screen()
                            .open(move || Some(call_open.get()))
                            .caller_name("Alex Morgan")
                            .caller_number("(206) 555-0194")
                            .call_state(PhoneCallState::Connected)
                            .duration_seconds(42)
                            .muted(move || call_muted.get())
                            .speaker(move || call_speaker.get())
                            .on_hold(move || call_hold.get())
                            .bluetooth(move || call_bt.get())
                            .on_mute_toggle(move |v: &bool| call_muted.set(*v))
                            .on_speaker_toggle(move |v: &bool| call_speaker.set(*v))
                            .on_hold_toggle(move |v: &bool| call_hold.set(*v))
                            .on_bluetooth_toggle(move |v: &bool| call_bt.set(*v))
                            .on_end_call(move || {
                                call_open.set(false);
                                last_hud_event.set("Ended phone call".into());
                            }),
                    )
                    .child(
                        wp::oobe_wizard()
                            .open(move || Some(oobe_open.get()))
                            .initial_name("Lumia owner")
                            .on_complete(move |ev: &OobeWizardEvent| {
                                if let OobeWizardEvent::Complete { owner_name, .. } = ev {
                                    last_hud_event.set(format!("OOBE: {owner_name}").into());
                                }
                                oobe_open.set(false);
                            })
                            .on_cancel(move || {
                                oobe_open.set(false);
                                last_hud_event.set("OOBE skipped".into());
                            }),
                    )
                    .child(
                        wp::charms_bar()
                            .open(move || charms_open.get())
                            .active_charm(move || charms_active.get())
                            .time_text("10:42")
                            .date_text("Friday, April 17")
                            .network_label(Some("Wi-Fi".into()))
                            .battery_percent(Some(88))
                            .light_dismiss(true)
                            .on_charm_click(move |kind: &CharmKind| {
                                charms_active.set(Some(*kind));
                                last_hud_event.set(format!("CharmsBar: {}", kind.label()).into());
                                if *kind == CharmKind::Start {
                                    charms_open.set(false);
                                }
                            })
                            .on_open_change(move |v: &bool| charms_open.set(*v))
                            .on_close(move || {
                                charms_open.set(false);
                                last_hud_event.set("Closed CharmsBar".into());
                            }),
                    )
                    .child(
                        wp::glance_screen()
                            .open(move || glance_open.get())
                            .time_text("10:42")
                            .date_text(Some("Friday, April 17".into()))
                            .status_text(Some("next: design review 11:00".into()))
                            .charging(true)
                            .night_color(move || glance_color.get())
                            .notifications(vec![
                                GlanceNotification::new(IconName::Mail, 3)
                                    .label("3 unread emails"),
                                GlanceNotification::new(IconName::Message, 1)
                                    .label("1 unread message"),
                            ])
                            .on_wake(move || {
                                glance_open.set(false);
                                last_hud_event.set("GlanceScreen woke".into());
                            })
                            .on_open_change(move |v: &bool| glance_open.set(*v)),
                    )
                    .child(
                        wp::splash_screen()
                            .open(move || splash_open.get())
                            .title(Some("NSH-WPUI Gallery".into()))
                            .subtitle(Some("tap anywhere to dismiss".into()))
                            .use_windows_logo(true)
                            .loading(true)
                            .dismissible(true)
                            .on_dismiss(move || {
                                splash_open.set(false);
                                last_hud_event.set("SplashScreen dismissed".into());
                            })
                            .on_open_change(move |v: &bool| splash_open.set(*v)),
                    )
                    .child(
                        wp::alarm_ring_curtain()
                            .open(move || Some(alarm_open.get()))
                            .time("07:00")
                            .label(move || SharedString::from(t!("overlay.alarm_label")))
                            .ringtone(Some(WpSound::AlarmClassic))
                            .snooze_options(vec![5, 10, 15, 30])
                            .default_snooze_minutes(10)
                            .on_open_change(move |v: &bool| alarm_open.set(*v))
                            .on_dismiss(move || {
                                alarm_last_action.set("Dismissed".into());
                                last_hud_event.set("AlarmRingCurtain dismissed".into());
                            })
                            .on_snooze(move |mins: &u32| {
                                alarm_last_action.set(format!("Snoozed {mins}m").into());
                                last_hud_event
                                    .set(format!("AlarmRingCurtain snoozed {mins}m").into());
                            }),
                    )
                    .child(
                        wp::reset_gear_overlay()
                            .open(move || Some(reset_gear_open.get()))
                            .state(move || reset_gear_state.get())
                            .progress(move || reset_gear_progress.get())
                            .title(move || SharedString::from(t!("overlay.reset_title")))
                            .subtitle(move || SharedString::from(t!("overlay.reset_subtitle")))
                            .dismissible(true)
                            .on_open_change(move |v: &bool| {
                                reset_gear_open.set(*v);
                                if !*v {
                                    last_hud_event.set("ResetGearOverlay dismissed".into());
                                }
                            }),
                    )
                    .child(wp::metro_grid_helper().visible(move || grid_helper.get()))
                    .child(
                        wp::about_prompt()
                            .open(move || Some(about_open.get()))
                            .app_title("NSH-WPUI Gallery")
                            .version(move || Some(SharedString::from(t!("about.version"))))
                            .description(move || Some(SharedString::from(t!("about.description"))))
                            .on_close(move || about_open.set(false)),
                    )
                    .child(wp::toaster())
                    .into_element()
            }
        }))
}

fn catalog_home(
    filter_query: Signal<SharedString>,
    on_select_cat: impl Fn(Category) + Copy + 'static,
    toggle_theme: impl Fn() + Clone + 'static,
    toggle_language: impl Fn() + Clone + 'static,
    accent_idx: Signal<usize>,
) -> AnyElement {
    let swatch_row = view().flex_row().items_center().gap(px(tokens::SPACE_1)).children(
        ACCENT_CYCLE.into_iter().enumerate().map(move |(idx, accent)| {
            let swatch_hsla = wp::parse_hex_color(accent.hex()).unwrap_or_else(|_| tokens::accent().dark);
            let swatch_color = AdaptiveColor::from(swatch_hsla);
            let label = format!("Accent {}", ACCENT_NAMES[idx]);
            view()
                .w(px(24.0))
                .h(px(24.0))
                .hit_slop(wp::touch_hit_slop(24.0, 24.0))
                .bg(swatch_color)
                .border_2()
                .border_color(move || {
                    if accent_idx.get() == idx {
                        tokens::foreground()
                    } else {
                        swatch_color
                    }
                })
                .role(AccessibilityRole::Button)
                .label(label.clone())
                .cursor_pointer()
                .on_press(move || {
                    accent_idx.set(idx);
                    wp::set_accent(accent);
                    wp::toast(t!("toast.accent", name = ACCENT_NAMES[idx]));
                })
        }),
    );

    let era_choices = [
        (WpEra::Wp7, "WP7"),
        (WpEra::Wp8, "WP8"),
        (WpEra::Wp81, "WP8.1"),
    ];

    wp::wp_scroll()
        .size_full()
        .child(
            view()
                .w_full()
                .flex_col()
                .px(px(tokens::SPACE_4))
                .pb(px(tokens::SPACE_6))
                .gap(px(tokens::SPACE_2))
                .child(
                    wp::page_header()
                        .app_title(move || SharedString::from(t!("app.kicker")))
                        .title(move || SharedString::from(t!("app.title")))
                        .padded(false),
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
                                .child(
                                    wp::button(move || t!("home.theme_toggle"))
                                        .small()
                                        .on_press(toggle_theme),
                                )
                                .child(
                                    wp::button(move || t!("home.lang_btn"))
                                        .small()
                                        .test_id("lang-toggle")
                                        .on_press(toggle_language),
                                ),
                        )
                        .child(swatch_row),
                )
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            wp::button(move || {
                                if wp::high_contrast() {
                                    t!("home.hc_on")
                                } else {
                                    t!("home.hc_off")
                                }
                            })
                            .small()
                            .variant(move || {
                                if wp::high_contrast() {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Default
                                }
                            })
                            .test_id("high-contrast-toggle")
                            .on_press(move || {
                                let next = !wp::high_contrast();
                                wp::set_high_contrast(next);
                                wp::toast(if next {
                                    t!("toast.hc_on")
                                } else {
                                    t!("toast.hc_off")
                                });
                            }),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_1))
                                .children(era_choices.into_iter().map(move |(era, label)| {
                                    wp::button(label)
                                        .small()
                                        .variant(move || {
                                            if wp::active_era() == era {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Default
                                            }
                                        })
                                        .on_press(move || {
                                            wp::set_era(era);
                                            wp::toast(t!("toast.era", era = label));
                                        })
                                })),
                        ),
                )
                .child(
                    wp::phone_text_box()
                        .value(move || Some(filter_query.get()))
                        .hint(move || Some(SharedString::from(t!("home.filter_hint"))))
                        .action_icon(Some(IconName::Search))
                        .on_change(move |v: &SharedString| filter_query.set(v.clone()))
                        .on_action_icon_tap(move |_: &SharedString| {
                            filter_query.set(SharedString::default())
                        }),
                )
                .child(
                    view()
                        .w_full()
                        .pt(px(tokens::SPACE_1))
                        .flex_col()
                        .gap(px(tokens::SPACE_1))
                        .child(
                            wp::caption(move || t!("app.catalog_heading"))
                                .font_weight(FontWeight::BOLD)
                                .text_color(move || tokens::accent()),
                        )
                        .child(dynamic(move || {
                            let q = filter_query.get();
                            let matched: Vec<Category> = Category::ALL
                                .into_iter()
                                .filter(|c| c.matches_query(&q))
                                .collect();
                            if matched.is_empty() {
                                view()
                                    .w_full()
                                    .py(px(tokens::SPACE_4))
                                    .flex_col()
                                    .items_start()
                                    .gap(px(tokens::SPACE_2))
                                    .child(wp::caption(move || t!("app.no_match")))
                                    .child(
                                        wp::button(move || t!("app.clear_filter"))
                                            .small()
                                            .on_press(move || filter_query.set(SharedString::default())),
                                    )
                                    .into_element()
                            } else {
                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_1))
                                    .children(matched.into_iter().map(move |cat| {
                                        wp::list_item()
                                            .title(move || cat.title())
                                            .subtitle(move || cat.subtitle())
                                            .on_press(move || on_select_cat(cat))
                                    }))
                                    .into_element()
                            }
                        })),
                ),
        )
        .into_element()
}

fn catalog_detail(
    cat: Category,
    on_back: impl Fn() + Copy + 'static,
    bars: RootBarsState,
    hud: RootOverlayLaunchers,
) -> AnyElement {
    let header = view()
        .w_full()
        .flex_shrink_0()
        .px(px(tokens::SPACE_4))
        .child(
            wp::page_header()
                .app_title(move || SharedString::from(t!("app.detail_kicker")))
                .title(move || cat.title())
                .compact(true)
                .padded(false)
                .back_label(move || Some(SharedString::from(t!("app.back_gallery"))))
                .back_accessibility_label(move || Some(SharedString::from(t!("app.back_a11y"))))
                .on_back(move || on_back()),
        );

    let body: AnyElement = match cat {
        Category::MediaMapsCharts => view()
            .flex_1()
            .min_h_0()
            .w_full()
            .px(px(tokens::SPACE_4))
            .child(cat_media_maps_charts())
            .into_element(),
        other => {
            let content = match other {
                Category::TypographyIcons => cat_typography_icons(),
                Category::ButtonsActions => cat_buttons_actions(),
                Category::InputsKeyboards => cat_inputs_keyboards(),
                Category::TogglesPickers => cat_toggles_pickers(),
                Category::TilesListsData => cat_tiles_lists_data(),
                Category::NavigationBars => cat_navigation_bars(bars),
                Category::DialogsProgress => cat_dialogs_progress(),
                Category::I18nLocalization => cat_i18n_localization(),
                Category::ContractPickers => cat_contract_pickers(),
                Category::SystemOverlaysHud => cat_system_overlays_hud(hud),
                Category::WpToolkitWinRt => cat_wp_toolkit_winrt(),
                Category::MediaMapsCharts => unreachable!(),
            };
            view()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(
                    wp::wp_scroll()
                        .size_full()
                        .child(
                            view()
                                .w_full()
                                .px(px(tokens::SPACE_4))
                                .pt(px(tokens::SPACE_2))
                                .child(content),
                        ),
                )
                .into_element()
        }
    };

    view()
        .size_full()
        .flex_col()
        .child(header)
        .child(body)
        .into_element()
}

#[native_module("wpui-gallery/native")]
fn native(registry: &mut Registry) {
    registry.register::<Gallery>();
}
