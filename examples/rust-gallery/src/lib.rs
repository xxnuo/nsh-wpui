//! The `nsh-wpui` Rust Gallery: showcases `wp::init()`, `WpShell`, `Panorama`,
//! `Pivot`, `ApplicationBar`, `Tile`/`TileGrid`, `JumpList`, `ListPicker`,
//! `DatePicker`/`TimePicker`, `ToggleSwitch`, `MessageBox`, `ActionCenter`,
//! `LockScreen`, `TaskSwitcher`, `Charts`, and runtime Theme + Accent switching.

mod pages;

use nsh_core::prelude::*;
use nsh_wpui::{
    self as wp, IconName, LockBadge, NotificationItem, QuickActionItem, TaskCard, ThemeMode,
    WpAccent, active_theme, tokens,
};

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

    let active_pivot = signal(SharedString::from("start"));
    let ac_open = signal(false);
    let locked = signal(false);
    let ts_open = signal(false);
    let accent_idx = signal(0_usize);
    let media_playing = signal(true);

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

    wp::wp_shell()
        .can_go_back(move || active_pivot.get() != "start")
        .action_center_open(move || Some(ac_open.get()))
        .on_action_center_open_change(move |open: &bool| ac_open.set(*open))
        .locked(move || Some(locked.get()))
        .on_locked_change(move |next: &bool| locked.set(*next))
        .task_switcher_open(move || Some(ts_open.get()))
        .on_task_switcher_open_change(move |open: &bool| ts_open.set(*open))
        .on_back(move || active_pivot.set("start".into()))
        .on_start(move || active_pivot.set("start".into()))
        .on_search(move || active_pivot.set("inputs".into()))
        .action_center(
            wp::action_center()
                .open(move || Some(ac_open.get()))
                .on_open_change(move |open: &bool| ac_open.set(*open))
                .quick_actions(quick_actions)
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
                .flex_1()
                .bg(move || tokens::background())
                .child(wp::toaster_outlet())
                .child(
                    scroll().flex_1().child(
                        wp::pivot()
                            .title("NSH-WPUI · RUST GALLERY")
                            .active(move || Some(active_pivot.get()))
                            .on_change(move |next: &SharedString| active_pivot.set(next.clone()))
                            .child(
                                wp::pivot_item()
                                    .header("start")
                                    .value("start")
                                    .child(pages::start_and_tiles_page()),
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
                                    )),
                            ),
                    ),
                ),
        )
}

#[native_module("wpui-gallery/native")]
fn native(registry: &mut Registry) {
    registry.register::<Gallery>();
}
