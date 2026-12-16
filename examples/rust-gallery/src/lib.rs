//! The `nsh-wpui` Rust Gallery: showcases `wp::init()`, `WpShell`, `Panorama`,
//! `Pivot`, `ApplicationBar`, `Tile`/`TileGrid`, `JumpList`, `ListPicker`,
//! `DatePicker`/`TimePicker`, `ToggleSwitch`, `MessageBox`, `ActionCenter`,
//! `LockScreen`, `TaskSwitcher`, `Charts`, R1–R3 controls/overlays/pickers,
//! runtime Theme + Accent switching, and full `WpOsShell` launch mode.

mod pages;
mod pages_r1_r4;

use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_wpui::{
    self as wp, IconName, LockBadge, NotificationItem, OobeWizardEvent, PhoneCallState,
    QuickActionItem, TaskCard, ThemeMode, WpAccent, active_theme, tokens,
};

use crate::pages_r1_r4::HudLaunchers;

const ACCENTS: [WpAccent; 6] = [
    WpAccent::Cyan,
    WpAccent::Emerald,
    WpAccent::Cobalt,
    WpAccent::Magenta,
    WpAccent::Amber,
    WpAccent::Crimson,
];

/// Root component of the Rust Windows Phone UI Gallery.
#[component]
pub fn Gallery() -> impl IntoElement {
    wp::init();

    let os_mode = signal(false);
    let grid_helper = signal(false);

    let active_pivot = signal(SharedString::from("start"));
    let ac_open = signal(false);
    let locked = signal(false);
    let ts_open = signal(false);
    let accent_idx = signal(0_usize);
    let media_playing = signal(true);

    // R2 Global HUD overlay states
    let vol_open = signal(false);
    let ringer_vol = signal(18_u32);
    let media_vol = signal(20_u32);
    let vol_vibrate = signal(true);
    let oobe_open = signal(false);
    let power_open = signal(false);
    let cortana_open = signal(false);
    let incoming_open = signal(false);
    let call_open = signal(false);
    let call_muted = signal(false);
    let call_speaker = signal(false);
    let call_hold = signal(false);
    let call_bt = signal(false);
    let last_hud_result = signal(SharedString::from("none"));

    let notifications = signal(vec![
        NotificationItem::new("n1", "OUTLOOK MAIL", "Design review ready")
            .body("Metro tokens & WindowsIcons verified.")
            .time("10:18")
            .icon(IconName::Mail),
        NotificationItem::new("n2", "MESSAGING", "Mina Sato")
            .body("Rust Gallery is running on NSH.")
            .time("10:15")
            .icon(IconName::Message),
    ]);

    let tasks = signal(vec![
        TaskCard::new("start", "Start & Tiles")
            .subtitle("Panorama & Live Tiles")
            .icon(IconName::Home)
            .active(true)
            .accent(WpAccent::Cyan),
        TaskCard::new("inputs", "Inputs & Theme")
            .subtitle("ListPicker & Accents")
            .icon(IconName::Settings)
            .accent(WpAccent::Emerald),
        TaskCard::new("media", "R1 Controls")
            .subtitle("Media, Ink, Map, Camera")
            .icon(IconName::Camera)
            .accent(WpAccent::Cobalt),
        TaskCard::new("data", "Data & Overlays")
            .subtitle("JumpList, Charts, MessageBox")
            .icon(IconName::Grid)
            .accent(WpAccent::Magenta),
    ]);

    let quick_actions = vec![
        QuickActionItem::new("wifi", "wi-fi", IconName::Wifi)
            .active(true)
            .detail("Contoso-5G"),
        QuickActionItem::new("bt", "bluetooth", IconName::Share).detail("Off"),
        QuickActionItem::new("plane", "airplane", IconName::Alert).detail("Off"),
        QuickActionItem::new("theme", "theme", IconName::Moon).active(true),
    ];

    let toggle_mode = move || {
        let next = match active_theme().mode() {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
            _ => ThemeMode::Dark,
        };
        wp::set_mode(next);
    };

    let cycle_accent = move || {
        let idx = (accent_idx.get_untracked() + 1) % ACCENTS.len();
        accent_idx.set(idx);
        let accent = ACCENTS[idx];
        wp::set_accent(accent);
        wp::toast(format!("Accent: {accent:?}"));
    };

    let hud_launchers = HudLaunchers {
        open_volume: Rc::new(move || vol_open.set(true)),
        open_oobe: Rc::new(move || oobe_open.set(true)),
        open_power: Rc::new(move || power_open.set(true)),
        open_cortana: Rc::new(move || cortana_open.set(true)),
        open_incoming_call: Rc::new(move || incoming_open.set(true)),
        open_phone_call: Rc::new(move || call_open.set(true)),
        last_hud_result: last_hud_result.read_only(),
    };

    view()
        .relative()
        .size_full()
        .bg(move || tokens::background())
        .child(dynamic(move || {
            if os_mode.get() {
                view()
                    .relative()
                    .size_full()
                    .bg(move || tokens::background())
                    .child(wp::wp_os_shell().show_hardware_strip(true))
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label("Exit WP 8.1 OS")
                            .focusable(true)
                            .cursor_pointer()
                            .absolute()
                            .top(move || px(safe_area().top.0 + 38.0))
                            .right(px(tokens::SPACE_2))
                            .z_index(95)
                            .min_h(px(36.0))
                            .px(px(tokens::SPACE_3))
                            .bg(move || tokens::chrome())
                            .border_2()
                            .border_color(move || tokens::accent())
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_1))
                            .on_press(move || os_mode.set(false))
                            .child(
                                wp::icon(IconName::Close)
                                    .size(px(14.0))
                                    .text_color(move || tokens::accent()),
                            )
                            .child(
                                wp::caption("exit os")
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(move || tokens::foreground()),
                            ),
                    )
                    .into_element()
            } else {
                let hud = hud_launchers.clone();
                let qa = quick_actions.clone();
                wp::wp_shell()
                    .safe_area(true)
                    .can_go_back(move || active_pivot.get() != "start")
                    .action_center_open(move || Some(ac_open.get()))
                    .on_action_center_open_change(move |open: &bool| ac_open.set(*open))
                    .locked(move || Some(locked.get()))
                    .on_locked_change(move |next: &bool| locked.set(*next))
                    .task_switcher_open(move || Some(ts_open.get()))
                    .on_task_switcher_open_change(move |open: &bool| ts_open.set(*open))
                    .on_back(move || active_pivot.set("start".into()))
                    .on_start(move || active_pivot.set("start".into()))
                    .on_search(move || cortana_open.update(|v| *v = !*v))
                    .action_center(
                        wp::action_center()
                            .open(move || Some(ac_open.get()))
                            .on_open_change(move |open: &bool| ac_open.set(*open))
                            .quick_actions(qa)
                            .notifications(move || notifications.get())
                            .battery_percent(Some(88))
                            .charging(true)
                            .on_notification_dismiss(move |id: &SharedString| {
                                let target = id.clone();
                                notifications.update(|list| list.retain(|n| n.id != target));
                            })
                            .on_clear_all(move || notifications.set(Vec::new())),
                    )
                    .lock_screen(
                        wp::lock_screen()
                            .locked(move || Some(locked.get()))
                            .on_locked_change(move |next: &bool| locked.set(*next))
                            .detail("Design Sync · 11:00 Studio B")
                            .badges(vec![
                                LockBadge::new(IconName::Mail, 3),
                                LockBadge::new(IconName::Message, 2),
                            ])
                            .media_title("Lumia Horizon")
                            .media_artist("Zune Pass")
                            .media_playing(move || media_playing.get())
                            .on_media_toggle(move || media_playing.update(|v| *v = !*v)),
                    )
                    .task_switcher(
                        wp::task_switcher()
                            .open(move || Some(ts_open.get()))
                            .on_open_change(move |open: &bool| ts_open.set(*open))
                            .tasks(move || tasks.get())
                            .on_select(move |id: &SharedString| {
                                let chosen = id.clone();
                                active_pivot.set(chosen.clone());
                                tasks.update(|list| {
                                    for t in list.iter_mut() {
                                        t.active = t.id == chosen;
                                    }
                                });
                            })
                            .on_close_task(move |id: &SharedString| {
                                let target = id.clone();
                                tasks.update(|list| list.retain(|t| t.id != target));
                            }),
                    )
                    .application_bar(
                        wp::application_bar()
                            .child(
                                wp::app_bar_button()
                                    .icon(IconName::Moon)
                                    .label("theme")
                                    .on_press(toggle_mode),
                            )
                            .child(
                                wp::app_bar_button()
                                    .icon(IconName::Star)
                                    .label("accent")
                                    .on_press(cycle_accent),
                            )
                            .child(
                                wp::app_bar_button()
                                    .icon(IconName::Bell)
                                    .label("actions")
                                    .on_press(move || ac_open.update(|v| *v = !*v)),
                            )
                            .child(
                                wp::app_bar_button()
                                    .icon(IconName::Lock)
                                    .label("lock")
                                    .on_press(move || locked.set(true)),
                            )
                            .child(
                                wp::app_bar_menu_item()
                                    .label("launch wp 8.1 os")
                                    .on_press(move || os_mode.set(true)),
                            )
                            .child(
                                wp::app_bar_menu_item()
                                    .label("toggle metro grid helper")
                                    .on_press(move || grid_helper.update(|v| *v = !*v)),
                            )
                            .child(
                                wp::app_bar_menu_item()
                                    .label("open task switcher")
                                    .on_press(move || ts_open.set(true)),
                            )
                            .child(
                                wp::app_bar_menu_item()
                                    .label("cycle wp8 accent")
                                    .on_press(cycle_accent),
                            ),
                    )
                    .child(
                        view()
                            .relative()
                            .flex_1()
                            .min_h(px(0.0))
                            .bg(move || tokens::background())
                            .child(wp::toaster_outlet())
                            .child(
                                scroll().flex_1().child(
                                    wp::pivot()
                                        .title("NSH-WPUI · RUST GALLERY")
                                        .active(move || Some(active_pivot.get()))
                                        .on_change(move |next: &SharedString| {
                                            active_pivot.set(next.clone());
                                        })
                                        .child(
                                            wp::pivot_item()
                                                .header("start")
                                                .value("start")
                                                .child(pages::start_and_tiles_page(
                                                    move || os_mode.set(true),
                                                    move || grid_helper.update(|v| *v = !*v),
                                                    move || grid_helper.get(),
                                                )),
                                        )
                                        .child(
                                            wp::pivot_item()
                                                .header("actions")
                                                .value("actions")
                                                .child(pages::actions_and_display_page()),
                                        )
                                        .child(
                                            wp::pivot_item()
                                                .header("inputs")
                                                .value("inputs")
                                                .child(pages::inputs_and_theme_page()),
                                        )
                                        .child(
                                            wp::pivot_item()
                                                .header("shells")
                                                .value("shells")
                                                .child(pages::navigation_and_shells_page()),
                                        )
                                        .child(
                                            wp::pivot_item()
                                                .header("media")
                                                .value("media")
                                                .child(pages_r1_r4::media_and_controls_page()),
                                        )
                                        .child(
                                            wp::pivot_item()
                                                .header("data")
                                                .value("data")
                                                .child(pages::data_and_messaging_page(
                                                    move || ac_open.set(true),
                                                    move || ts_open.set(true),
                                                    move || locked.set(true),
                                                )),
                                        )
                                        .child(
                                            wp::pivot_item()
                                                .header("overlays")
                                                .value("overlays")
                                                .child(pages::overlays_and_menus_page(
                                                    move || ac_open.set(true),
                                                    move || ts_open.set(true),
                                                    move || locked.set(true),
                                                    hud,
                                                )),
                                        ),
                                ),
                            )
                            // R2 Global HUD Overlays docked over the gallery viewport
                            .child(
                                wp::volume_overlay()
                                    .open(move || Some(vol_open.get()))
                                    .on_open_change(move |o: &bool| vol_open.set(*o))
                                    .ringer_volume(move || Some(ringer_vol.get()))
                                    .on_ringer_change(move |v: &u32| ringer_vol.set(*v))
                                    .media_volume(move || Some(media_vol.get()))
                                    .on_media_change(move |v: &u32| media_vol.set(*v))
                                    .vibrate(move || Some(vol_vibrate.get()))
                                    .on_vibrate_change(move |v: &bool| vol_vibrate.set(*v))
                                    .media_title(Some("Lumia Horizon".into()))
                                    .media_artist(Some("Zune Pass".into()))
                                    .media_playing(move || media_playing.get())
                                    .on_media_toggle(move || media_playing.update(|v| *v = !*v))
                                    .auto_hide_ms(0),
                            )
                            .child(
                                wp::oobe_wizard()
                                    .open(move || Some(oobe_open.get()))
                                    .initial_name("Lumia owner")
                                    .on_complete(move |ev: &OobeWizardEvent| {
                                        if let OobeWizardEvent::Complete { owner_name, .. } = ev {
                                            last_hud_result
                                                .set(format!("OOBE: {owner_name}").into());
                                        }
                                        oobe_open.set(false);
                                    })
                                    .on_cancel(move || {
                                        last_hud_result.set("OOBE skipped".into());
                                        oobe_open.set(false);
                                    }),
                            )
                            .child(
                                wp::power_off_curtain()
                                    .open(move || Some(power_open.get()))
                                    .on_open_change(move |o: &bool| power_open.set(*o))
                                    .on_power_off(move || {
                                        last_hud_result.set("PowerOff triggered".into());
                                        power_open.set(false);
                                    })
                                    .on_cancel(move || {
                                        last_hud_result.set("PowerOff cancelled".into());
                                        power_open.set(false);
                                    }),
                            )
                            .child(
                                wp::cortana_overlay()
                                    .open(move || Some(cortana_open.get()))
                                    .on_open_change(move |o: &bool| cortana_open.set(*o))
                                    .owner_name(Some("Lumia owner".into()))
                                    .on_submit(move |q: &SharedString| {
                                        last_hud_result.set(format!("Cortana: {q}").into());
                                    }),
                            )
                            .child(
                                wp::incoming_call_banner()
                                    .open(move || Some(incoming_open.get()))
                                    .on_open_change(move |o: &bool| incoming_open.set(*o))
                                    .caller_name("Mina Sato")
                                    .caller_number("+1 (206) 555-0194")
                                    .caller_label(Some("mobile".into()))
                                    .on_answer(move || {
                                        incoming_open.set(false);
                                        call_open.set(true);
                                        last_hud_result.set("Answered call".into());
                                    })
                                    .on_ignore(move || {
                                        incoming_open.set(false);
                                        last_hud_result.set("Ignored call".into());
                                    })
                                    .on_text_reply(move || {
                                        incoming_open.set(false);
                                        last_hud_result.set("Text reply sent".into());
                                    }),
                            )
                            .child(
                                wp::phone_call_screen()
                                    .open(move || Some(call_open.get()))
                                    .caller_name("Mina Sato")
                                    .caller_number("+1 (206) 555-0194")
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
                                        last_hud_result.set("Call ended".into());
                                    }),
                            )
                            .child(wp::metro_grid_helper().visible(move || grid_helper.get())),
                    )
                    .into_element()
            }
        }))
}

#[native_module("wpui-gallery/native")]
fn native(registry: &mut Registry) {
    registry.register::<Gallery>();
}
