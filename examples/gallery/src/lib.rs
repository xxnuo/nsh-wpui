//! Pure-Rust NSH-WPUI Gallery — clean, un-nested showcase of Windows Phone 8.1
//! components, full-bleed Panorama Hub, and the complete 21-app `WpOsShell`.

mod cat_advanced;
mod cat_basic;
mod cat_toolkit;

use std::rc::Rc;

use nsh_core::{
    Size as WindowSize,
    canvas::CanvasGradient,
    element::{Painter, canvas, desktop::window as app_window},
    geometry::{Percentage, point},
    prelude::*,
};
use nsh_wpui::{
    self as wp, AppBarMode, IconName, LockBadge, NotificationItem, OobeWizardEvent, PhoneCallState,
    QuickActionItem, TaskCard, ThemeMode, WpAccent, active_theme, tokens,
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
    cat_toolkit::cat_wp_toolkit_winrt,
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
    WpToolkitWinRt,
}

impl Category {
    const ALL: [Category; 11] = [
        Category::TypographyIcons,
        Category::ButtonsActions,
        Category::InputsKeyboards,
        Category::TogglesPickers,
        Category::TilesListsData,
        Category::NavigationBars,
        Category::DialogsProgress,
        Category::WpToolkitWinRt,
        Category::MediaMapsCharts,
        Category::ContractPickers,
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
            Category::WpToolkitWinRt => "wp toolkit & winrt",
            Category::MediaMapsCharts => "media, maps & charts",
            Category::ContractPickers => "contract pickers",
            Category::SystemOverlaysHud => "shell & overlays",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Category::TypographyIcons => "type ramp, badges, avatars & 1,263 WindowsIcons",
            Category::ButtonsActions => "buttons, icon buttons, toggles & context menus",
            Category::InputsKeyboards => "text boxes, PIN, WordFlow keyboard, dialer & haptics",
            Category::TogglesPickers => "switches, checkboxes, sliders, ListPicker, date & time",
            Category::TilesListsData => "live tiles, SemanticZoom & reorderable ListView",
            Category::NavigationBars => "ApplicationBar, Pivot, Panorama, Theme & bar previews",
            Category::DialogsProgress => "MessageBox, Dialog, ProgressBar, alerts & toasts",
            Category::WpToolkitWinRt => "WPToolkit, WinRT XAML, Coding4Fun & Cimbalino controls",
            Category::MediaMapsCharts => "MediaPlayer, Ink, Map, Camera & Charts (3-tab Pivot)",
            Category::ContractPickers => "all 9 Windows Phone 8.1 system contract pickers",
            Category::SystemOverlaysHud => "on-demand ActionCenter, LockScreen, HUDs & WpOsShell preview",
        }
    }

    fn keywords(self) -> &'static str {
        match self {
            Category::TypographyIcons => {
                "title subtitle body caption badge chip avatar icon kbd metro"
            }
            Category::ButtonsActions => "button hyperlink toggle context menu dropdown action",
            Category::InputsKeyboards => "textbox input password pin keyboard dialer haptics",
            Category::TogglesPickers => {
                "switch checkbox radio slider rating listpicker datepicker timepicker color"
            }
            Category::TilesListsData => "tile hub semantic zoom listview banner reorder",
            Category::NavigationBars => {
                "appbar applicationbar pivot panorama theme accent statusbar navbar"
            }
            Category::DialogsProgress => {
                "messagebox dialog progressbar performance ring alert toast errorbar"
            }
            Category::WpToolkitWinRt => {
                "hubtile expanderview phonetextbox longlistmultiselector custommessagebox gesture propertygrid pushpin superslider imagetile chatbubble lockscreenpreview datetime"
            }
            Category::MediaMapsCharts => "mediaplayer ink map camera lens bar area pie chart",
            Category::ContractPickers => {
                "ringtone file photo contact phone share chooser contract"
            }
            Category::SystemOverlaysHud => {
                "actioncenter lockscreen taskswitcher volume cortana call oobe grid shell"
            }
        }
    }

    fn matches_query(self, query: &str) -> bool {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        self.title().to_ascii_lowercase().contains(&q)
            || self.subtitle().to_ascii_lowercase().contains(&q)
            || self.keywords().to_ascii_lowercase().contains(&q)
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

    let mode = signal(RootMode::Catalog);
    let active_cat = signal(None::<Category>);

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
        appbar_mode,
        appbar_open,
        open_panorama: Rc::new(move || mode.set(RootMode::Panorama)),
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
        open_os_shell: Rc::new(move || {
            mode.set(RootMode::Os);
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

    on_key("mod+t", move |_| toggle_theme());
    on_key("mod+g", move |_| {
        grid_helper.update(|g| *g = !*g);
    });
    on_key("escape", move |_| {
        if active_cat.get_untracked().is_some() {
            active_cat.set(None);
        } else if mode.get_untracked() != RootMode::Catalog {
            mode.set(RootMode::Catalog);
        }
    });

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
                .on_exit(move || {
                    active_cat.set(None);
                    mode.set(RootMode::Catalog);
                })
                .into_element(),

            RootMode::Panorama => wp::wp_shell()
                .safe_area(true)
                .status_bar(false)
                .system_nav_bar(false)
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
                                        wp::button("back to gallery").primary().on_press(move || {
                                            active_cat.set(None);
                                            mode.set(RootMode::Catalog);
                                        }),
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
                                            .title("Toggle Theme")
                                            .icon(IconName::Moon)
                                            .accent(WpAccent::Cobalt)
                                            .on_press(toggle_theme),
                                    )
                                    .child(
                                        wp::tile()
                                            .title("Back to Gallery")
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
                            .system_nav_bar(false)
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
                                            .label("panorama")
                                            .icon(IconName::Grid)
                                            .on_press(move || mode.set(RootMode::Panorama)),
                                    )
                                    .child(
                                        wp::app_bar_menu_item()
                                            .label("toggle metro grid")
                                            .on_press(move || grid_helper.update(|g| *g = !*g)),
                                    )
                                    .child(
                                        wp::app_bar_menu_item()
                                            .label("about gallery")
                                            .on_press(move || about_open.set(true)),
                                    )
                                    .child(
                                        wp::app_bar_menu_item()
                                            .label("preview os shell")
                                            .on_press(move || mode.set(RootMode::Os)),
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
                                    .flex_1()
                                    .min_h_0()
                                    .w_full()
                                    .child(dynamic(move || match active_cat.get() {
                                        None => catalog_home(
                                            filter_query,
                                            active_cat,
                                            toggle_theme,
                                            accent_idx,
                                        ),
                                        Some(cat) => catalog_detail(
                                            cat,
                                            active_cat,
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
                    .child(wp::metro_grid_helper().visible(move || grid_helper.get()))
                    .child(
                        wp::about_prompt()
                            .open(move || Some(about_open.get()))
                            .app_title("NSH-WPUI Gallery")
                            .version(Some("1.0 · Pure Rust".into()))
                            .description(Some(
                                "Windows Phone 8.1 Metro, WPToolkit, Coding4Fun & Cimbalino component showcase."
                                    .into(),
                            ))
                            .on_close(move || about_open.set(false)),
                    )
                    .child(wp::toaster())
                    .into_element()
            }
        }))
}

fn catalog_home(
    filter_query: Signal<SharedString>,
    active_cat: Signal<Option<Category>>,
    toggle_theme: impl Fn() + Clone + 'static,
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
                    wp::toast(format!("Accent: {}", ACCENT_NAMES[idx]));
                })
        }),
    );

    wp::wp_scroll()
        .size_full()
        .child(
            view()
                .w_full()
                .flex_col()
                .px(px(tokens::SPACE_4))
                .pb(px(tokens::SPACE_6))
                .gap(px(tokens::SPACE_3))
                .child(
                    wp::page_header()
                        .app_title("NSH-WPUI · COMPONENT SHOWCASE")
                        .title("gallery")
                        .padded(false),
                )
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(tokens::SPACE_2))
                        .child(wp::button("dark / light").small().on_press(toggle_theme))
                        .child(swatch_row),
                )
                .child(
                    wp::phone_text_box()
                        .value(move || Some(filter_query.get()))
                        .hint(Some("filter controls & categories...".into()))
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
                            wp::caption("COMPONENT CATALOG")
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
                                    .child(wp::caption("No matching categories"))
                                    .child(
                                        wp::button("clear filter")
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
                                            .title(cat.title())
                                            .subtitle(cat.subtitle())
                                            .on_press(move || active_cat.set(Some(cat)))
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
    active_cat: Signal<Option<Category>>,
    bars: RootBarsState,
    hud: RootOverlayLaunchers,
) -> AnyElement {
    let header = view()
        .w_full()
        .flex_shrink_0()
        .px(px(tokens::SPACE_4))
        .child(
            wp::page_header()
                .app_title("NSH-WPUI GALLERY")
                .title(cat.title())
                .compact(true)
                .padded(false)
                .back_label(Some("gallery".into()))
                .back_accessibility_label(Some("Back to Gallery".into()))
                .on_back(move || active_cat.set(None)),
        );

    let scroll_edge_fade = canvas(move || {
        let is_dark = active_theme().mode() == ThemeMode::Dark;
        let bg = if is_dark {
            tokens::background().dark
        } else {
            tokens::background().light
        };
        let grad = CanvasGradient::linear(point(px(0.0), px(0.0)), point(px(0.0), px(12.0)))
            .add_color_stop(Percentage(0.0), bg)
            .add_color_stop(Percentage(1.0), bg.opacity(0.0));
        Painter::new()
            .fill_style(grad)
            .fill_rect(px(0.0), px(0.0), px(960.0), px(12.0))
    })
    .absolute()
    .top_0()
    .left_0()
    .right_0()
    .h(px(12.0))
    .pointer_events(PointerEvents::None);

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
                Category::WpToolkitWinRt => cat_wp_toolkit_winrt(),
                Category::MediaMapsCharts => unreachable!(),
            };
            view()
                .relative()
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
                .child(scroll_edge_fade)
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
