//! Pure-Rust NSH-WPUI Gallery — clean, un-nested showcase of Windows Phone 8.1
//! components, full-bleed Panorama Hub, and the complete 21-app `WpOsShell`.

mod cat_advanced;
mod cat_basic;

use std::rc::Rc;

use nsh_core::{Size as WindowSize, element::desktop::window as app_window, prelude::*};
use nsh_wpui::{
    self as wp, AppBarMode, IconName, LockBadge, NetworkType, NotificationItem, OobeWizardEvent,
    PhoneCallState, QuickActionItem, TaskCard, ThemeMode, WpAccent, active_theme, tokens,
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
};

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
    ContractPickers,
    MediaMapsCharts,
    SystemOverlaysHud,
}

impl Category {
    const ALL: [Category; 10] = [
        Category::TypographyIcons,
        Category::ButtonsActions,
        Category::InputsKeyboards,
        Category::TogglesPickers,
        Category::TilesListsData,
        Category::NavigationBars,
        Category::DialogsProgress,
        Category::ContractPickers,
        Category::MediaMapsCharts,
        Category::SystemOverlaysHud,
    ];

    fn title(self) -> &'static str {
        match self {
            Category::TypographyIcons => "typography & icons",
            Category::ButtonsActions => "buttons & actions",
            Category::InputsKeyboards => "inputs & keyboards",
            Category::TogglesPickers => "toggles & pickers",
            Category::TilesListsData => "tiles, lists & data",
            Category::NavigationBars => "navigation & bars",
            Category::DialogsProgress => "dialogs & progress",
            Category::ContractPickers => "contract pickers",
            Category::MediaMapsCharts => "media, maps & charts",
            Category::SystemOverlaysHud => "system overlays & hud",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Category::TypographyIcons => "type ramp, badges, avatars & 1,263 WindowsIcons",
            Category::ButtonsActions => "buttons, icon buttons, toggles & context menus",
            Category::InputsKeyboards => "text boxes, PIN, WordFlow keyboard, dialer & haptics",
            Category::TogglesPickers => "switches, checkboxes, sliders, ListPicker, date & time",
            Category::TilesListsData => "live tiles, SemanticZoom & reorderable ListView",
            Category::NavigationBars => "live root StatusBar, ApplicationBar, theme & Pivot",
            Category::DialogsProgress => "MessageBox, Dialog, ProgressBar, alerts & toasts",
            Category::ContractPickers => "all 9 Windows Phone 8.1 system contract pickers",
            Category::MediaMapsCharts => "MediaPlayer, Ink, Map, Camera & Charts (3-tab Pivot)",
            Category::SystemOverlaysHud => "ActionCenter, LockScreen, TaskSwitcher, Cortana & HUD",
        }
    }
}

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

    let mode = signal(RootMode::Catalog);
    let active_cat = signal(None::<Category>);

    // Live root StatusBar + ApplicationBar state (controlled directly by `navigation & bars`)
    let net_type = signal(NetworkType::Lte);
    let sig_bars = signal(4_u32);
    let airplane = signal(false);
    let roaming = signal(false);
    let vibrate = signal(false);
    let alarm = signal(true);
    let charging = signal(true);
    let battery = signal(88_u32);
    let appbar_mode = signal(AppBarMode::Mini);
    let appbar_open = signal(false);
    let accent_idx = signal(0_usize);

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
    let grid_helper = signal(false);
    let last_hud_event = signal(SharedString::from("none"));

    let notifications = signal(vec![
        NotificationItem::new("n1", "OUTLOOK MAIL", "Design review ready")
            .body("Pure-Rust WP8.1 Gallery verified.")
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
        TaskCard::new("os", "WP 8.1 Full System")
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
        network: net_type,
        signal_bars: sig_bars,
        airplane,
        roaming,
        vibrate,
        alarm,
        charging,
        battery,
        appbar_mode,
        appbar_open,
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

    let cycle_accent = move || {
        let idx = (accent_idx.get_untracked() + 1) % ACCENT_CYCLE.len();
        accent_idx.set(idx);
        let a = ACCENT_CYCLE[idx];
        wp::set_accent(a);
        wp::toast(format!("Accent: {a:?}"));
    };

    view()
        .relative()
        .size_full()
        .bg(move || tokens::background())
        .child(dynamic(move || match mode.get() {
            RootMode::Os => wp::wp_os_shell()
                .show_hardware_strip(true)
                .exit_label(Some("Exit".into()))
                .on_exit(move || mode.set(RootMode::Catalog))
                .into_element(),

            RootMode::Panorama => wp::wp_shell()
                .safe_area(true)
                .status_bar(true)
                .time(Some("10:24".into()))
                .can_go_back(true)
                .on_back(move || mode.set(RootMode::Catalog))
                .on_start(move || mode.set(RootMode::Catalog))
                .child(
                    wp::panorama()
                        .title("panorama")
                        .child(
                            wp::panorama_section().header("whats new").child(
                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_4))
                                    .child(wp::body(
                                        "Full-bleed Windows Phone 8.1 Panorama Hub with smooth parallax scrolling and zero nested shells.",
                                    ))
                                    .child(
                                        wp::tile()
                                            .title("Alex Morgan")
                                            .subtitle("Seattle · Lumia 930")
                                            .icon(IconName::People)
                                            .accent(WpAccent::Cyan),
                                    )
                                    .child(
                                        wp::button("back to gallery")
                                            .primary()
                                            .on_press(move || mode.set(RootMode::Catalog)),
                                    ),
                            ),
                        )
                        .child(
                            wp::panorama_section().header("recent").child(
                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_3))
                                    .child(
                                        wp::list_item()
                                            .title("Outlook Mail")
                                            .subtitle("WP8.1 Gallery shipped in pure Rust")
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
                            wp::panorama_section().header("pinned").child(
                                wp::tile_grid()
                                    .columns(2)
                                    .child(
                                        wp::tile()
                                            .title("WP 8.1 OS")
                                            .icon(IconName::Phone)
                                            .accent(WpAccent::Cobalt)
                                            .on_press(move || mode.set(RootMode::Os)),
                                    )
                                    .child(
                                        wp::tile()
                                            .title("Gallery")
                                            .icon(IconName::Grid)
                                            .accent(WpAccent::Emerald)
                                            .on_press(move || mode.set(RootMode::Catalog)),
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
                            .can_go_back(move || active_cat.get().is_some())
                            .action_center_open(move || Some(ac_open.get()))
                            .on_action_center_open_change(move |v: &bool| ac_open.set(*v))
                            .locked(move || Some(locked.get()))
                            .on_locked_change(move |v: &bool| locked.set(*v))
                            .task_switcher_open(move || Some(ts_open.get()))
                            .on_task_switcher_open_change(move |v: &bool| ts_open.set(*v))
                            .on_back(move || active_cat.set(None))
                            .on_start(move || active_cat.set(None))
                            .on_search(move || cortana_open.update(|v| *v = !*v))
                            .application_bar(
                                wp::application_bar()
                                    .mode(move || appbar_mode.get())
                                    .open(move || Some(appbar_open.get()))
                                    .on_open_change(move |v: &bool| appbar_open.set(*v))
                                    .child(
                                        wp::app_bar_button()
                                            .label("theme")
                                            .icon(IconName::Moon)
                                            .on_press(toggle_theme),
                                    )
                                    .child(
                                        wp::app_bar_button()
                                            .label("accent")
                                            .icon(IconName::Star)
                                            .on_press(cycle_accent),
                                    )
                                    .child(
                                        wp::app_bar_button()
                                            .label("wp 8.1 os")
                                            .icon(IconName::Phone)
                                            .on_press(move || mode.set(RootMode::Os)),
                                    )
                                    .child(
                                        wp::app_bar_menu_item()
                                            .label("open panorama hub")
                                            .on_press(move || mode.set(RootMode::Panorama)),
                                    )
                                    .child(
                                        wp::app_bar_menu_item()
                                            .label("toggle metro grid")
                                            .on_press(move || grid_helper.update(|g| *g = !*g)),
                                    ),
                            )
                            .action_center(
                                wp::action_center()
                                    .open(move || Some(ac_open.get()))
                                    .on_open_change(move |v: &bool| ac_open.set(*v))
                                    .quick_actions(qa)
                                    .notifications(move || notifications.get())
                                    .battery_percent(move || Some(battery.get()))
                                    .charging(move || charging.get())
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
                                    .detail("NSH-WPUI Gallery · Pure-Rust Windows Phone 8.1 UI")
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
                                            "panorama" => mode.set(RootMode::Panorama),
                                            "os" => mode.set(RootMode::Os),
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
                                    .size_full()
                                    .flex_col()
                                    .child(
                                        wp::status_bar()
                                            .time("10:24")
                                            .network_type(move || net_type.get())
                                            .signal(move || sig_bars.get())
                                            .airplane(move || airplane.get())
                                            .roaming(move || roaming.get())
                                            .vibrate(move || vibrate.get())
                                            .quiet_hours(move || alarm.get())
                                            .battery(move || battery.get())
                                            .charging(move || charging.get())
                                            .on_pull(move || ac_open.set(true))
                                            .on_tap(move || ac_open.set(true)),
                                    )
                                    .child(
                                        view()
                                            .flex_1()
                                            .min_h_0()
                                            .w_full()
                                            .child(dynamic(move || match active_cat.get() {
                                                None => catalog_home(mode, active_cat),
                                                Some(cat) => catalog_detail(
                                                    cat,
                                                    active_cat,
                                                    bars.clone(),
                                                    hud.clone(),
                                                ),
                                            })),
                                    ),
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
                    .child(wp::metro_grid_helper().visible(move || grid_helper.get()))
                    .child(wp::toaster())
                    .into_element()
            }
        }))
}

fn catalog_home(mode: Signal<RootMode>, active_cat: Signal<Option<Category>>) -> AnyElement {
    wp::wp_scroll()
        .size_full()
        .child(
            view()
                .w_full()
                .flex_col()
                .px(px(tokens::SPACE_4))
                .pt(px(tokens::SPACE_3))
                .pb(px(tokens::SPACE_6))
                .gap(px(tokens::SPACE_4))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            wp::caption("NSH-WPUI · PURE RUST")
                                .font_weight(FontWeight::BOLD)
                                .text_color(move || tokens::foreground()),
                        )
                        .child(
                            wp::heading("gallery")
                                .text_size(px(46.0))
                                .font_weight(FontWeight::LIGHT),
                        ),
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("WP8.1 Full System")
                                .focusable(true)
                                .cursor_pointer()
                                .w_full()
                                .p(px(tokens::SPACE_4))
                                .bg(move || tokens::accent())
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .on_press(move || mode.set(RootMode::Os))
                                .child(
                                    view()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .child(
                                            wp::subtitle("WP8.1 Full System")
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(move || tokens::on_accent()),
                                        )
                                        .child(
                                            wp::caption(
                                                "Start Screen · 21 Built-in Apps · Hardware Strip",
                                            )
                                            .text_color(move || tokens::on_accent()),
                                        ),
                                )
                                .child(
                                    wp::wp_icon(IconName::Phone)
                                        .size(26.0)
                                        .text_color(move || tokens::on_accent()),
                                ),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Panorama Hub Demo")
                                .focusable(true)
                                .cursor_pointer()
                                .w_full()
                                .bg(move || tokens::surface())
                                .border_1()
                                .border_color(move || tokens::border())
                                .flex_row()
                                .items_stretch()
                                .on_press(move || mode.set(RootMode::Panorama))
                                .child(view().w(px(4.0)).bg(move || tokens::accent()))
                                .child(
                                    view()
                                        .flex_1()
                                        .p(px(tokens::SPACE_4))
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            view()
                                                .flex_col()
                                                .gap(px(2.0))
                                                .child(
                                                    wp::subtitle("Panorama Hub Demo")
                                                        .font_weight(FontWeight::NORMAL)
                                                        .text_color(move || tokens::foreground()),
                                                )
                                                .child(wp::caption(
                                                    "Full-bleed horizontal Parallax Panorama",
                                                )),
                                        )
                                        .child(
                                            wp::wp_icon(IconName::Grid)
                                                .size(24.0)
                                                .text_color(move || tokens::accent()),
                                        ),
                                ),
                        ),
                )
                .child(
                    view()
                        .w_full()
                        .pt(px(tokens::SPACE_2))
                        .flex_col()
                        .gap(px(tokens::SPACE_1))
                        .child(
                            wp::caption("COMPONENT CATALOG")
                                .font_weight(FontWeight::BOLD)
                                .text_color(move || tokens::accent()),
                        )
                        .children(Category::ALL.into_iter().map(move |cat| {
                            view()
                                .role(AccessibilityRole::Button)
                                .label(cat.title())
                                .focusable(true)
                                .cursor_pointer()
                                .w_full()
                                .py(px(tokens::SPACE_3))
                                .flex_col()
                                .gap(px(2.0))
                                .hover(|s| s.bg(move || tokens::surface()))
                                .on_press(move || active_cat.set(Some(cat)))
                                .child(
                                    wp::title(cat.title())
                                        .text_size(px(25.0))
                                        .font_weight(FontWeight::LIGHT)
                                        .text_color(move || tokens::foreground()),
                                )
                                .child(
                                    wp::caption(cat.subtitle())
                                        .text_color(move || tokens::subtle()),
                                )
                        })),
                ),
        )
        .into_element()
}

fn catalog_detail(
    cat: Category,
    active_cat: Signal<Option<Category>>,
    bars: RootBarsState,
    hud: RootOverlayLaunchers,
) -> AnyElement {
    let header = view()
        .w_full()
        .flex_shrink_0()
        .px(px(tokens::SPACE_4))
        .pt(px(tokens::SPACE_3))
        .pb(px(tokens::SPACE_2))
        .flex_col()
        .gap(px(2.0))
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    wp::caption("NSH-WPUI GALLERY")
                        .font_weight(FontWeight::BOLD)
                        .text_color(move || tokens::foreground()),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Back to Gallery")
                        .focusable(true)
                        .cursor_pointer()
                        .px(px(tokens::SPACE_2))
                        .py(px(2.0))
                        .on_press(move || active_cat.set(None))
                        .child(
                            wp::caption("← gallery")
                                .font_weight(FontWeight::BOLD)
                                .text_color(move || tokens::accent()),
                        ),
                ),
        )
        .child(
            wp::subheader(cat.title())
                .text_size(px(34.0))
                .font_weight(FontWeight::LIGHT),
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
                Category::ContractPickers => cat_contract_pickers(),
                Category::SystemOverlaysHud => cat_system_overlays_hud(hud),
                Category::MediaMapsCharts => unreachable!(),
            };
            wp::wp_scroll()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(
                    view()
                        .w_full()
                        .px(px(tokens::SPACE_4))
                        .pt(px(tokens::SPACE_2))
                        .child(content),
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
