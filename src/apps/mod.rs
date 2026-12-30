//! Built-in Windows Phone system hubs, applications, and the whole-system
//! [`WpOsShell`] orchestrator.
//!
//! Exports all 21 built-in Windows Phone application components (`SettingsApp`,
//! `PeopleApp`, `PhoneApp`, `MessagingApp`, `OutlookMailApp`, `CalendarApp`,
//! `MusicVideoApp`, `FmRadioApp`, `PhotosApp`, `CameraApp`, `AlarmsApp`,
//! `StoreApp`, `GamesApp`, `FilesApp`, `StorageSenseApp`, `BatterySaverApp`,
//! `CalculatorApp`, `WeatherApp`, `MapsApp`, `BrowserApp`, `OfficeApp`) plus
//! the drop-in [`WpOsShell`] (`<WpOsShell />`) wiring [`AppKernel`], [`WpShell`],
//! [`StatusBar`], [`StartScreen`], [`LockScreen`], [`ActionCenter`],
//! [`TaskSwitcher`], all global HUD overlays, and all 9 system contract pickers.

use std::{rc::Rc, time::Duration};

use nsh_core::prelude::*;

pub mod alarms;
pub mod outlook_calendar;
pub mod people;
pub mod phone_messaging;
pub mod photos_camera;
pub mod settings;
pub mod store_games;
pub mod utilities;
pub mod zune_radio;

pub use alarms::{AlarmsApp, AlarmsAppElement, AlarmsAppEvent, AlarmsAppProps, alarms_app};
pub use outlook_calendar::{
    CalendarApp, CalendarAppElement, CalendarAppEvent, CalendarAppProps, OutlookMailApp,
    OutlookMailAppElement, OutlookMailAppEvent, OutlookMailAppProps, calendar_app,
    outlook_mail_app,
};
pub use people::{PeopleApp, PeopleAppElement, PeopleAppEvent, PeopleAppProps, people_app};
pub use phone_messaging::{
    MessagingApp, MessagingAppElement, MessagingAppEvent, MessagingAppProps, PhoneApp,
    PhoneAppElement, PhoneAppEvent, PhoneAppProps, messaging_app, phone_app,
};
pub use photos_camera::{
    CameraApp, CameraAppElement, CameraAppEvent, CameraAppProps, PhotosApp, PhotosAppElement,
    PhotosAppEvent, PhotosAppProps, camera_app, photos_app,
};
pub use settings::{
    SettingsApp, SettingsAppElement, SettingsAppEvent, SettingsAppProps, settings_app,
};
pub use store_games::{
    GamesApp, GamesAppElement, GamesAppEvent, GamesAppProps, StoreApp, StoreAppElement,
    StoreAppEvent, StoreAppProps, games_app, store_app,
};
pub use utilities::{
    BatterySaverApp, BatterySaverAppElement, BatterySaverAppEvent, BatterySaverAppProps,
    BrowserApp, BrowserAppElement, BrowserAppEvent, BrowserAppProps, CalculatorApp,
    CalculatorAppElement, CalculatorAppEvent, CalculatorAppProps, FilesApp, FilesAppElement,
    FilesAppEvent, FilesAppProps, MapsApp, MapsAppElement, MapsAppEvent, MapsAppProps, OfficeApp,
    OfficeAppElement, OfficeAppEvent, OfficeAppProps, StorageSenseApp, StorageSenseAppElement,
    StorageSenseAppEvent, StorageSenseAppProps, WeatherApp, WeatherAppElement, WeatherAppEvent,
    WeatherAppProps, battery_saver_app, browser_app, calculator_app, files_app, maps_app,
    office_app, storage_sense_app, weather_app,
};
pub use zune_radio::{
    FmRadioApp, FmRadioAppElement, FmRadioAppEvent, FmRadioAppProps, MusicVideoApp,
    MusicVideoAppElement, MusicVideoAppEvent, MusicVideoAppProps, fm_radio_app, music_video_app,
};

use crate::{
    foundation::{
        icons::{IconName, WpIcons},
        motion::{play_motion, turnstile_back_in, turnstile_forward_in, wp_perspective_stage},
        shorthand::ButtonVariant,
        typography::{caption, header, kicker, subtitle},
    },
    kernel::{
        ActiveCallInfo, ActivePickerRequest, AppKernel, LiveTileRecord, NotificationItem,
        SettingsData, VfsKind, provide_app_kernel,
    },
    theme::{ThemeMode, WpAccent, scoped_theme},
    tokens,
    ui::{
        actions::button,
        contract_pickers::{
            PickerFileEntry, PickerPhotoItem, SharePayload, contact_picker, file_open_picker,
            file_save_picker, folder_picker, open_with_picker, phone_number_chooser, photo_chooser,
            ringtone_chooser, share_picker,
        },
        overlays::{
            LockBadge, LockWallpaperMode, QuickActionItem, TaskCard, action_center, lock_screen,
            task_switcher, toaster,
        },
        shell_hud::{
            CortanaCard, PhoneCallState, cortana_overlay, incoming_call_banner, oobe_wizard,
            phone_call_screen, power_off_curtain, volume_overlay,
        },
        shells::{
            AppListItem, NetworkType, StartScreenView, StartTileItem, StartTileSize,
            WpWallpaperPreset, app_list, start_screen, status_bar, system_nav_bar, wp_shell,
        },
        wp_controls::metro_grid_helper,
    },
};

/// Props of [`WpOsShell`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WpOsShellProps {
    /// Starts the OS shell on the Lock Screen when `true` (default `false`).
    #[prop(default)]
    pub initial_locked: Prop<bool>,
    /// Opens the `"hi there"` OOBE first-boot wizard on initial mount (default `false`).
    #[prop(default)]
    pub initial_oobe: Prop<bool>,
    /// Controlled visibility of the `25x25+12` [`MetroGridHelper`] alignment overlay.
    pub show_grid_helper: Prop<Option<bool>>,
    /// Initial [`MetroGridHelper`] visibility when uncontrolled (default `false`).
    #[prop(default)]
    pub default_show_grid_helper: Prop<bool>,
    /// Shows an optional sleek WP hardware edge strip for testing Volume +/-, Lock,
    /// Power curtain, Simulated Call, and Metro Grid toggle (default `false`).
    #[prop(default)]
    pub show_hardware_strip: Prop<bool>,
    /// Optional custom Controls Catalog / Gallery app view mounted as the built-in `"gallery"`
    /// (`"WPUI Controls"`) application on the Start Screen, A-Z App List, and Hardware Strip.
    pub gallery_slot: Prop<Option<Slot>>,
    /// Optional exit button label shown in the hardware strip (e.g., `"Gallery"`) that emits
    /// [`WpOsShellEvent::Exit`] so a host app can return to its top-level selector without nesting.
    pub exit_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`WpOsShell`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WpOsShellEvent {
    /// Emitted when an application is launched from Start Screen, App List, Cortana, or Action Center.
    #[args(id)]
    AppLaunch(SharedString),
    /// Emitted when the user slides the [`PowerOffCurtain`] past the shutdown threshold.
    PowerOff,
    /// Emitted when the Lock Screen locked state changes.
    #[args(locked)]
    LockedChange(bool),
    /// Emitted when the optional `exit_label` button in the hardware strip is pressed.
    Exit,
}

fn format_clock(h24: bool) -> (SharedString, SharedString) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let now = chrono::Local::now();
        let time_str = if h24 {
            now.format("%H:%M").to_string()
        } else {
            now.format("%-I:%M %p").to_string()
        };
        let date_str = now.format("%A, %B %-d").to_string().to_lowercase();
        (time_str.into(), date_str.into())
    }
    #[cfg(target_arch = "wasm32")]
    {
        let time_str = if h24 { "10:25" } else { "10:25 AM" };
        (time_str.into(), "tuesday, december 16".into())
    }
}

fn start_wallpaper_from_setting(
    raw: Option<&str>,
) -> (Option<SharedString>, Option<WpWallpaperPreset>) {
    match raw {
        None => (None, None),
        Some("metro-lines") | Some("MetroLines") => (None, Some(WpWallpaperPreset::MetroLines)),
        Some("lumia-prism") | Some("LumiaPrism") => (None, Some(WpWallpaperPreset::LumiaPrism)),
        Some("acrylic-wave") | Some("AcrylicWave") | Some("metro-wave") | Some("MetroWave") => {
            (None, Some(WpWallpaperPreset::AcrylicWave))
        }
        Some(path) if !path.trim().is_empty() => (Some(SharedString::from(path.to_owned())), None),
        Some(_) => (None, None),
    }
}

fn lock_wallpaper_from_setting(
    raw: &str,
) -> (
    LockWallpaperMode,
    Option<SharedString>,
    bool,
    Option<SharedString>,
) {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("accent") {
        (LockWallpaperMode::Accent, None, true, None)
    } else if trimmed.eq_ignore_ascii_case("bing") || trimmed.is_empty() {
        (
            LockWallpaperMode::BingDaily,
            None,
            false,
            Some("Bing Daily · Olympic Peninsula".into()),
        )
    } else {
        (
            LockWallpaperMode::Photo,
            Some(SharedString::from(trimmed.to_owned())),
            false,
            Some("Saved photo".into()),
        )
    }
}

fn build_quick_actions(s: &SettingsData) -> Vec<QuickActionItem> {
    let ids: Vec<SharedString> = if s.quick_actions.is_empty() {
        vec![
            "wifi".into(),
            "bluetooth".into(),
            "airplane".into(),
            "rotation_lock".into(),
            "brightness".into(),
        ]
    } else {
        s.quick_actions.clone()
    };

    ids.into_iter()
        .map(|id| match id.as_ref() {
            "wifi" => QuickActionItem::new("wifi", "wi-fi", IconName::Wifi).active(s.wifi),
            "bluetooth" => QuickActionItem::new("bluetooth", "bluetooth", IconName::Bluetooth)
                .active(s.bluetooth),
            "airplane" => {
                QuickActionItem::new("airplane", "airplane", IconName::Airplane).active(s.airplane)
            }
            "rotation_lock" => {
                QuickActionItem::new("rotation_lock", "rotation lock", IconName::Refresh)
                    .active(s.rotation_lock)
            }
            "battery_saver" => {
                QuickActionItem::new("battery_saver", "battery saver", IconName::Battery)
                    .active(s.battery_saver)
            }
            "quiet_hours" => {
                QuickActionItem::new("quiet_hours", "quiet hours", IconName::Moon)
                    .active(s.quiet_hours)
            }
            "location" => {
                QuickActionItem::new("location", "location", IconName::Location).active(s.location)
            }
            "brightness" => QuickActionItem::new("brightness", "brightness", IconName::Sun)
                .active(s.brightness >= 0.7)
                .detail(format!("{}%", (s.brightness * 100.0).round() as u32)),
            "camera" => QuickActionItem::new("camera", "camera", IconName::Camera),
            "theme" => QuickActionItem::new("theme", "theme", IconName::Moon)
                .active(s.theme == ThemeMode::Dark),
            other => QuickActionItem::new(id.clone(), other.to_owned(), IconName::Settings),
        })
        .collect()
}

fn read_next_calendar_slot(kernel: &AppKernel) -> (Option<SharedString>, Option<SharedString>, Option<SharedString>) {
    if let Ok(raw) = kernel.vfs().read_text("/Documents/CalendarNext.json")
        && let Ok(json) = serde_json::from_str::<serde_json::Value>(raw.as_ref())
        && let Some(obj) = json.as_object()
    {
        let title = obj
            .get("calendar_title")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| SharedString::from(s.to_owned()));
        let time = obj
            .get("calendar_time")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| SharedString::from(s.to_owned()));
        let loc = obj
            .get("calendar_location")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| SharedString::from(s.to_owned()));
        if title.is_some() {
            return (title, time, loc);
        }
    }
    if let Some(rec) = kernel.tiles().record("calendar") {
        return (rec.subtitle, rec.back_title, rec.back_content);
    }
    (None, None, None)
}

fn lock_badges_from_kernel(kernel: &AppKernel) -> Vec<LockBadge> {
    let mut out = Vec::new();
    let slots = [
        ("phone", IconName::Phone, "Missed calls"),
        ("messaging", IconName::Message, "Unread messages"),
        ("outlook", IconName::Mail, "Unread emails"),
        ("calendar", IconName::Calendar, "Upcoming events"),
    ];
    for (id, ic, lbl) in slots {
        let count = kernel
            .tiles()
            .record(id)
            .and_then(|r| r.count)
            .unwrap_or(0);
        if count > 0 {
            out.push(LockBadge::new(ic, count).label(lbl));
        }
    }
    out
}

fn media_info_from_tile(rec: Option<LiveTileRecord>) -> (Option<SharedString>, Option<SharedString>, bool) {
    let Some(tile) = rec else {
        return (None, None, false);
    };
    let playing = tile.back_title.as_deref() == Some("Playing");
    let Some(sub) = tile.subtitle else {
        return (None, None, playing);
    };
    if let Some((title, artist)) = sub.split_once(" - ") {
        (
            Some(SharedString::from(title.trim().to_owned())),
            Some(SharedString::from(artist.trim().to_owned())),
            playing,
        )
    } else {
        (Some(sub), None, playing)
    }
}

fn collect_vfs_picker_entries(kernel: &AppKernel) -> Vec<PickerFileEntry> {
    let mut out = Vec::new();
    let vfs = kernel.vfs();
    let dirs = [
        "/",
        "/Documents",
        "/Downloads",
        "/Music",
        "/Videos",
        "/Ringtones",
        "/Pictures",
        "/Pictures/Camera Roll",
        "/Pictures/Saved Pictures",
        "/Pictures/Screenshots",
    ];
    for dir in dirs {
        for entry in vfs.list(dir) {
            out.push(PickerFileEntry {
                path: entry.path,
                name: entry.name,
                is_dir: entry.kind == VfsKind::Dir,
                mime: Some(entry.mime),
                size_label: Some(if entry.kind == VfsKind::Dir {
                    "Folder".into()
                } else if entry.size >= 1024 {
                    format!("{} KB", (entry.size / 1024).max(1)).into()
                } else {
                    format!("{} B", entry.size).into()
                }),
                modified: Some("Today".into()),
            });
        }
    }
    out
}

fn collect_vfs_photos(kernel: &AppKernel) -> Vec<PickerPhotoItem> {
    kernel
        .vfs()
        .find_by_mime("image/")
        .into_iter()
        .map(|entry| {
            let album = entry
                .path
                .rsplit('/')
                .nth(1)
                .filter(|s| !s.is_empty())
                .map(|s| SharedString::from(s.to_owned()));
            PickerPhotoItem {
                id: entry.path.clone(),
                title: entry.name,
                album,
                date: Some("Today".into()),
                src: None,
                accent: Some(WpAccent::Cyan),
            }
        })
        .collect()
}

fn render_active_app(
    id: &str,
    args: Option<SharedString>,
    on_close: Rc<dyn Fn()>,
    on_launch_app: Rc<dyn Fn(&str)>,
) -> AnyElement {
    match id {
        "settings" => settings_app()
            .initial_tab(args)
            .on_close(move || on_close())
            .into_element(),
        "people" => people_app()
            .initial_tab(args)
            .on_close(move || on_close())
            .into_element(),
        "phone" => phone_app()
            .initial_tab(args)
            .on_close(move || on_close())
            .into_element(),
        "messaging" => messaging_app()
            .initial_tab(args)
            .on_close(move || on_close())
            .into_element(),
        "outlook" => outlook_mail_app()
            .initial_tab(args)
            .on_close(move || on_close())
            .into_element(),
        "calendar" => calendar_app()
            .initial_tab(args)
            .on_close(move || on_close())
            .into_element(),
        "music" => music_video_app().initial_tab(args).into_element(),
        "radio" => fm_radio_app().initial_tab(args).into_element(),
        "photos" => photos_app()
            .initial_tab(args)
            .on_open_camera(move || on_launch_app("camera"))
            .into_element(),
        "camera" => camera_app()
            .initial_tab(args)
            .on_open_photos(move || on_launch_app("photos"))
            .into_element(),
        "alarms" => alarms_app().initial_tab(args).into_element(),
        "store" => store_app().initial_tab(args).into_element(),
        "games" => games_app().initial_tab(args).into_element(),
        "files" => files_app().initial_tab(args).into_element(),
        "storage" => storage_sense_app().initial_tab(args).into_element(),
        "battery" => battery_saver_app().initial_tab(args).into_element(),
        "calculator" => calculator_app().initial_tab(args).into_element(),
        "weather" => weather_app().initial_tab(args).into_element(),
        "maps" => maps_app().initial_tab(args).into_element(),
        "ie" => browser_app().initial_tab(args).into_element(),
        "office" => office_app().initial_tab(args).into_element(),
        other => view()
            .size_full()
            .p(px(tokens::SPACE_6))
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(kicker(text("APPLICATION")))
            .child(header(text(other.to_owned())))
            .child(subtitle(text("Application is not installed.")))
            .into_element(),
    }
}

/// Complete, drop-in Windows Phone 7/8 (Metro UI) operating system shell wiring [`AppKernel`],
/// [`WpShell`], [`StatusBar`], [`StartScreen`], [`AppList`], [`LockScreen`],
/// [`ActionCenter`], [`TaskSwitcher`], all global HUD overlays (`VolumeOverlay`,
/// `OobeWizard`, `PowerOffCurtain`, `CortanaOverlay`, `IncomingCallBanner`,
/// `PhoneCallScreen`, `MetroGridHelper`), all 9 contract pickers, and all 21
/// built-in Windows Phone apps.
#[component]
pub fn WpOsShell(props: WpOsShellProps, cx: Scope<WpOsShellEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let existing_kernel = if nsh_core::prelude::try_global::<crate::theme::ActiveWpTheme>().is_some()
    {
        use_context::<AppKernel>()
    } else {
        None
    };
    let had_existing = existing_kernel.is_some();
    let kernel = provide_app_kernel(existing_kernel.unwrap_or_else(AppKernel::new));
    kernel.settings().sync_theme();

    if !had_existing {
        kernel.set_oobe_open(props.initial_oobe.get_untracked());
    } else if props.initial_oobe.get_untracked() {
        kernel.set_oobe_open(true);
    }

    if props.gallery_slot.get_untracked().is_some() {
        kernel.register_manifest(
            crate::kernel::AppManifest::new("gallery", "WPUI Controls", IconName::Grid)
                .category(crate::kernel::AppCategory::System)
                .accent(WpAccent::Cyan)
                .default_tile(StartTileSize::Wide, 0)
                .description("Interactive NSH-WPUI #1-105 control & 1,263-icon catalog."),
        );
        if !kernel.tiles().is_pinned("gallery") {
            kernel.tiles().pin(
                StartTileItem::new("gallery", "WPUI Controls")
                    .subtitle("105 Controls · 1,263 Icons")
                    .back("NSH-WPUI", "7 Pivot hubs · 105 controls · 1,263 WindowsIcons")
                    .icon(IconName::Grid)
                    .accent(WpAccent::Cyan)
                    .size(StartTileSize::Wide),
            );
            kernel.tiles().reorder("gallery", 0);
        }
    }

    let ver = kernel.use_version();

    let locked_sig = signal(props.initial_locked.get_untracked());
    let kids_sandbox_app = signal(None::<SharedString>);
    let action_center_sig = signal(false);
    let task_switcher_sig = signal(false);
    let start_view_sig = signal(StartScreenView::Start);
    let start_editing_sig = signal(false);
    let own_grid = signal(props.default_show_grid_helper.get_untracked());
    let show_grid = computed(move || {
        props
            .show_grid_helper
            .get()
            .unwrap_or_else(|| own_grid.get())
    });
    let powered_off = signal(false);
    let cortana_cards_sig = signal(Vec::<CortanaCard>::new());

    let dev_open = signal(false);

    // Turnstile animation whenever foreground app changes (forward on launch, back on pop)
    let app_motion = motion();
    let start_motion = motion();
    let fg_app = {
        let k = kernel.clone();
        computed(move || {
            let _ = ver.get();
            k.lifecycle().foreground().map(|fg| (fg.id, fg.args))
        })
    };
    let fg_app_id = computed(move || fg_app.get().map(|(id, _)| id));
    let fg_nav = {
        let k = kernel.clone();
        computed(move || {
            let _ = ver.get();
            let lc = k.lifecycle();
            (
                lc.foreground().map(|fg| (fg.id, fg.args)),
                lc.backstack().len(),
            )
        })
    };
    let prev_fg_nav = stored(None::<(Option<(SharedString, Option<SharedString>)>, usize)>);
    effect(move || {
        let curr = fg_nav.get();
        let prev = prev_fg_nav.get();
        prev_fg_nav.replace(Some(curr.clone()));
        let Some((prev_fg, prev_depth)) = prev else {
            if curr.0.is_some() {
                play_motion(&app_motion, turnstile_forward_in());
            }
            return;
        };
        let (curr_fg, curr_depth) = curr;
        if curr_fg != prev_fg {
            if curr_fg.is_some() {
                if curr_depth < prev_depth {
                    play_motion(&app_motion, turnstile_back_in());
                } else {
                    play_motion(&app_motion, turnstile_forward_in());
                }
            } else if prev_fg.is_some() {
                play_motion(&start_motion, turnstile_back_in());
            }
        }
    });

    // Optional call duration 1-second tick when inside a reactive OS runtime
    {
        let k = kernel.clone();
        let active_call_status = {
            let k_s = k.clone();
            computed(move || {
                let _ = ver.get();
                k_s.active_call().map(|c| (c.status, c.duration_seconds))
            })
        };
        let tick_gen = signal(0_u64);
        effect(move || {
            let active = active_call_status.get();
            let tick_id = tick_gen.with_untracked(|g| g.wrapping_add(1));
            tick_gen.set(tick_id);
            if let Some((status, _)) = active
                && status.as_ref() == "connected"
                && try_os().is_some()
            {
                let k_tick = k.clone();
                set_timeout(Duration::from_secs(1), move || {
                    if tick_gen.try_get() == Some(tick_id)
                        && let Some(mut cur) = k_tick.active_call()
                        && cur.status.as_ref() == "connected"
                    {
                        cur.duration_seconds = cur.duration_seconds.saturating_add(1);
                        k_tick.set_active_call(Some(cur));
                    }
                });
            }
        });
    }

    // Helper closures for launching apps and emitting WpOsShellEvent::AppLaunch
    let launch_app = {
        let k = kernel.clone();
        Rc::new(move |id: SharedString, args: Option<SharedString>| {
            if k.launch(&id, args).is_ok() {
                cx.emit(WpOsShellEvent::AppLaunch(id));
            }
        })
    };

    // Action Center element
    let ac_el = {
        let k = kernel.clone();
        let launch_ac = launch_app.clone();
        let k_qa = k.clone();
        let k_dismiss = k.clone();
        let k_clear = k.clone();
        let k_press = k.clone();
        let k_all_settings = k.clone();
        let k_time = k.clone();
        let k_date = k.clone();
        let k_notifs = k.clone();
        let launch_notif = launch_ac.clone();
        let launch_settings = launch_ac.clone();

        action_center()
            .open(move || Some(action_center_sig.get()))
            .on_open_change(move |open: &bool| action_center_sig.set(*open))
            .quick_actions(move || {
                let _ = ver.get();
                Some(build_quick_actions(&k.settings().data()))
            })
            .notifications(move || {
                let _ = ver.get();
                k_notifs.notifications().notifications()
            })
            .time_text(move || {
                let _ = ver.get();
                let h24 = k_time.settings().with_data(|s| s.h24);
                Some(format_clock(h24).0)
            })
            .date_text(move || {
                let _ = ver.get();
                let h24 = k_date.settings().with_data(|s| s.h24);
                Some(format_clock(h24).1)
            })
            .on_quick_action(move |id: &SharedString| {
                let id_str = id.as_ref();
                if id_str == "camera" {
                    action_center_sig.set(false);
                    launch_ac("camera".into(), None);
                    return;
                }
                k_qa.settings().update(|s| match id_str {
                    "wifi" => s.wifi = !s.wifi,
                    "bluetooth" => s.bluetooth = !s.bluetooth,
                    "airplane" => s.airplane = !s.airplane,
                    "rotation_lock" => s.rotation_lock = !s.rotation_lock,
                    "battery_saver" => s.battery_saver = !s.battery_saver,
                    "quiet_hours" => s.quiet_hours = !s.quiet_hours,
                    "location" => s.location = !s.location,
                    "brightness" => {
                        s.brightness = if s.brightness < 0.55 {
                            0.65
                        } else if s.brightness < 0.9 {
                            1.0
                        } else {
                            0.35
                        };
                    }
                    "theme" => {
                        s.theme = match s.theme {
                            ThemeMode::Dark => ThemeMode::Light,
                            ThemeMode::Light => ThemeMode::Dark,
                        };
                    }
                    _ => {}
                });
            })
            .on_notification_dismiss(move |id: &SharedString| {
                k_dismiss.notifications().dismiss(id);
            })
            .on_clear_all(move || {
                k_clear.notifications().clear_all();
            })
            .on_notification_press(move |id: &SharedString| {
                let args = k_press.notifications().args_for(id);
                if let Some(notif) = k_press
                    .notifications()
                    .notifications()
                    .into_iter()
                    .find(|n| n.id == *id)
                {
                    let target_id = k_press
                        .manifests()
                        .into_iter()
                        .find(|m| {
                            m.id.eq_ignore_ascii_case(&notif.app)
                                || m.name.eq_ignore_ascii_case(&notif.app)
                        })
                        .map(|m| m.id);
                    k_press.notifications().dismiss(id);
                    if let Some(app_id) = target_id {
                        launch_notif(app_id, args);
                    }
                }
                action_center_sig.set(false);
            })
            .on_all_settings(move || {
                action_center_sig.set(false);
                let _ = k_all_settings.launch("settings", None);
                launch_settings("settings".into(), None);
            })
    };

    // Lock Screen element
    let lock_el = {
        let k = kernel.clone();
        let k_time = k.clone();
        let k_date = k.clone();
        let k_cal_t = k.clone();
        let k_cal_tm = k.clone();
        let k_cal_l = k.clone();
        let k_badges = k.clone();
        let k_wp_mode = k.clone();
        let k_wp_src = k.clone();
        let k_wp_acc = k.clone();
        let k_wp_cap = k.clone();
        let k_pin_req = k.clone();
        let k_pin_exp = k.clone();
        let k_kids_en = k.clone();
        let k_kids_apps = k.clone();
        let k_med_t = k.clone();
        let k_med_a = k.clone();
        let k_med_p = k.clone();
        let k_med_act = k.clone();

        lock_screen()
            .locked(move || Some(locked_sig.get()))
            .time(move || {
                let _ = ver.get();
                let h24 = k_time.settings().with_data(|s| s.h24);
                Some(format_clock(h24).0)
            })
            .date(move || {
                let _ = ver.get();
                let h24 = k_date.settings().with_data(|s| s.h24);
                Some(format_clock(h24).1)
            })
            .calendar_title(move || {
                let _ = ver.get();
                read_next_calendar_slot(&k_cal_t).0
            })
            .calendar_time(move || {
                let _ = ver.get();
                read_next_calendar_slot(&k_cal_tm).1
            })
            .calendar_location(move || {
                let _ = ver.get();
                read_next_calendar_slot(&k_cal_l).2
            })
            .badges(move || {
                let _ = ver.get();
                lock_badges_from_kernel(&k_badges)
            })
            .wallpaper_mode(move || {
                let _ = ver.get();
                k_wp_mode
                    .settings()
                    .with_data(|s| lock_wallpaper_from_setting(&s.lock_wallpaper).0)
            })
            .wallpaper_src(move || {
                let _ = ver.get();
                k_wp_src
                    .settings()
                    .with_data(|s| lock_wallpaper_from_setting(&s.lock_wallpaper).1)
            })
            .wallpaper_accent(move || {
                let _ = ver.get();
                k_wp_acc
                    .settings()
                    .with_data(|s| lock_wallpaper_from_setting(&s.lock_wallpaper).2)
            })
            .wallpaper_caption(move || {
                let _ = ver.get();
                k_wp_cap
                    .settings()
                    .with_data(|s| lock_wallpaper_from_setting(&s.lock_wallpaper).3)
            })
            .media_title(move || {
                let _ = ver.get();
                media_info_from_tile(k_med_t.tiles().record("music")).0
            })
            .media_artist(move || {
                let _ = ver.get();
                media_info_from_tile(k_med_a.tiles().record("music")).1
            })
            .media_playing(move || {
                let _ = ver.get();
                media_info_from_tile(k_med_p.tiles().record("music")).2
            })
            .pin_required(move || {
                let _ = ver.get();
                k_pin_req
                    .settings()
                    .with_data(|s| s.lock_pin.as_deref().is_some_and(|p| !p.is_empty()))
            })
            .expected_pin(move || {
                let _ = ver.get();
                k_pin_exp.settings().with_data(|s| s.lock_pin.clone())
            })
            .kids_corner_enabled(move || {
                let _ = ver.get();
                k_kids_en.settings().with_data(|s| s.kids_corner)
            })
            .kids_apps(move || {
                let _ = ver.get();
                k_kids_apps
                    .lifecycle()
                    .installed()
                    .into_iter()
                    .filter(|m| matches!(m.id.as_ref(), "games" | "camera" | "photos" | "music"))
                    .map(|m| {
                        let mut item = StartTileItem::new(m.id, m.name)
                            .icon(m.icon)
                            .size(StartTileSize::Medium);
                        if let Some(a) = m.accent {
                            item = item.accent(a);
                        }
                        item
                    })
                    .collect::<Vec<_>>()
            })
            .on_locked_change(move |locked: &bool| {
                if !*locked {
                    kids_sandbox_app.set(None);
                }
                locked_sig.set(*locked);
                cx.emit(WpOsShellEvent::LockedChange(*locked));
            })
            .on_unlock(move || {
                kids_sandbox_app.set(None);
                locked_sig.set(false);
                cx.emit(WpOsShellEvent::LockedChange(false));
            })
            .on_kids_corner_launch(move |id: &SharedString| {
                // Keep lock screen active so PIN protection cannot be bypassed;
                // run the selected app inside the isolated Kid's Corner sandbox.
                kids_sandbox_app.set(Some(id.clone()));
            })
            .on_media_toggle(move || {
                if let Some(tile) = k_med_act.tiles().record("music") {
                    let playing = tile.back_title.as_deref() == Some("Playing");
                    let next_lbl = if playing { "Paused" } else { "Playing" };
                    k_med_act.push_tile_update(
                        "music",
                        crate::kernel::LiveTileUpdate::new().back(
                            next_lbl,
                            tile.back_content.unwrap_or_else(|| "Now Playing".into()),
                        ),
                    );
                }
            })
    };

    // Task Switcher element
    let task_el = {
        let k = kernel.clone();
        let k_tasks = k.clone();
        let k_sel = k.clone();
        let k_close = k;
        task_switcher()
            .open(move || Some(task_switcher_sig.get()))
            .on_open_change(move |open: &bool| task_switcher_sig.set(*open))
            .tasks(move || {
                let _ = ver.get();
                k_tasks
                    .lifecycle()
                    .running()
                    .into_iter()
                    .rev()
                    .map(|r| {
                        let mut card = TaskCard::new(r.id, r.name)
                            .icon(r.icon)
                            .active(r.active)
                            .subtitle(if r.active { "active" } else { "suspended" });
                        if let Some(a) = r.accent {
                            card = card.accent(a);
                        }
                        card
                    })
                    .collect::<Vec<_>>()
            })
            .on_select(move |id: &SharedString| {
                let _ = k_sel.lifecycle().switch_to(id);
                task_switcher_sig.set(false);
            })
            .on_close_task(move |id: &SharedString| {
                k_close.lifecycle().close(id);
            })
    };

    // StartScreen + AppList
    let start_view = {
        let k = kernel.clone();
        let launch_tile = launch_app.clone();
        let launch_a = launch_app.clone();
        let launch_r = launch_app.clone();

        let k_apps = k.clone();
        let k_pin_app = k.clone();
        let k_uninst = k.clone();

        let custom_applist = app_list()
            .collapsible_search(true)
            .show_pin_button(false)
            .apps(move || {
                let _ = ver.get();
                let lc = k_apps.lifecycle();
                let tiles = k_apps.tiles();
                let new_ids = lc.new_apps();
                lc.installed()
                    .into_iter()
                    .map(|m| {
                        let pinned = tiles.is_pinned(&m.id);
                        let is_new = new_ids.iter().any(|n| n == &m.id);
                        let mut item = AppListItem::new(m.id, m.name)
                            .icon(m.icon)
                            .pinned(pinned)
                            .is_new(is_new)
                            .removable(m.removable);
                        if let Some(a) = m.accent {
                            item = item.accent(a);
                        }
                        item
                    })
                    .collect::<Vec<_>>()
            })
            .on_launch(move |id: &SharedString| {
                launch_a(id.clone(), None);
            })
            .on_pin_to_start(move |id: &SharedString| {
                let tiles = k_pin_app.tiles();
                if tiles.is_pinned(id) {
                    tiles.unpin(id);
                } else if let Some(m) = k_pin_app.lifecycle().manifest(id) {
                    let mut item = StartTileItem::new(m.id, m.name)
                        .icon(m.icon)
                        .size(m.default_tile_size.unwrap_or(StartTileSize::Medium));
                    if let Some(a) = m.accent {
                        item = item.accent(a);
                    }
                    tiles.pin(item);
                    start_view_sig.set(StartScreenView::Start);
                }
            })
            .on_uninstall(move |id: &SharedString| {
                let _ = k_uninst.uninstall(id);
            })
            .on_rate(move |id: &SharedString| {
                launch_r("store".into(), Some(id.clone()));
            });

        let k_more = k.clone();
        let k_trans = k.clone();
        let k_wp = k.clone();
        let k_preset = k.clone();
        let k_tiles = k.clone();
        let k_unpin = k.clone();
        let k_resize = k.clone();
        let k_reorder = k.clone();
        let k_pin = k.clone();

        start_screen()
            .view(move || Some(start_view_sig.get()))
            .on_view_change(move |v: &StartScreenView| start_view_sig.set(*v))
            .editing(move || Some(start_editing_sig.get()))
            .on_editing_change(move |ed: &bool| start_editing_sig.set(*ed))
            .more_tiles(move || {
                let _ = ver.get();
                k_more.settings().with_data(|s| s.more_tiles)
            })
            .transparent_tiles(move || {
                let _ = ver.get();
                k_trans.settings().with_data(|s| s.start_background.is_some())
            })
            .wallpaper(move || {
                let _ = ver.get();
                k_wp.settings()
                    .with_data(|s| start_wallpaper_from_setting(s.start_background.as_deref()).0)
            })
            .wallpaper_preset(move || {
                let _ = ver.get();
                k_preset
                    .settings()
                    .with_data(|s| start_wallpaper_from_setting(s.start_background.as_deref()).1)
            })
            .tiles(move || {
                let _ = ver.get();
                k_tiles.start_tiles()
            })
            .app_list(custom_applist)
            .on_launch(move |id: &SharedString| {
                launch_tile(id.clone(), None);
            })
            .on_unpin(move |id: &SharedString| {
                k_unpin.tiles().unpin(id);
            })
            .on_resize(move |ev: &crate::ui::shells::StartScreenEvent| {
                if let crate::ui::shells::StartScreenEvent::Resize(id, sz) = ev {
                    k_resize.tiles().resize(id, *sz);
                }
            })
            .on_reorder(move |ev: &crate::ui::shells::StartScreenEvent| {
                if let crate::ui::shells::StartScreenEvent::Reorder { id, to_index } = ev {
                    k_reorder.tiles().reorder(id, *to_index as usize);
                }
            })
            .on_pin(move |id: &SharedString| {
                let tiles = k_pin.tiles();
                if tiles.is_pinned(id) {
                    tiles.unpin(id);
                } else if let Some(m) = k_pin.lifecycle().manifest(id) {
                    let mut item = StartTileItem::new(m.id, m.name)
                        .icon(m.icon)
                        .size(m.default_tile_size.unwrap_or(StartTileSize::Medium));
                    if let Some(a) = m.accent {
                        item = item.accent(a);
                    }
                    tiles.pin(item);
                }
            })
    };

    // Main viewport inside WpShell: full-glyph StatusBar + StartScreen / foreground App
    let main_viewport = {
        let k_sb = kernel.clone();
        let k_sb_media = kernel.clone();
        let sb_settings = computed(move || {
            let _ = ver.get();
            k_sb.settings().data()
        });
        view()
            .size_full()
            .flex_col()
            .min_h(px(0.0))
            .child(
                status_bar()
                    .time(move || Some(format_clock(sb_settings.with(|s| s.h24)).0))
                    .network_type(move || {
                        sb_settings.with(|s| {
                            if s.airplane || !s.cellular {
                                NetworkType::None
                            } else {
                                NetworkType::Lte
                            }
                        })
                    })
                    .signal(move || {
                        sb_settings.with(|s| {
                            if s.airplane || !s.cellular {
                                0_u32
                            } else {
                                4_u32
                            }
                        })
                    })
                    .wifi(move || sb_settings.with(|s| s.wifi))
                    .airplane(move || sb_settings.with(|s| s.airplane))
                    .bluetooth(move || sb_settings.with(|s| s.bluetooth))
                    .battery_saver(move || sb_settings.with(|s| s.battery_saver))
                    .vibrate(move || sb_settings.with(|s| s.vibrate))
                    .silent(move || sb_settings.with(|s| s.ringer_volume == 0))
                    .quiet_hours(move || sb_settings.with(|s| s.quiet_hours))
                    .driving_mode(move || sb_settings.with(|s| s.driving_mode))
                    .location_active(move || sb_settings.with(|s| s.location))
                    .media_playing(move || {
                        let _ = ver.get();
                        media_info_from_tile(k_sb_media.tiles().record("music")).2
                    })
                    .on_tap(move || action_center_sig.update(|v| *v = !*v))
                    .on_pull(move || action_center_sig.set(true)),
            )
            .child(
                wp_perspective_stage(
                    view()
                        .relative()
                        .flex_1()
                        .min_h(px(0.0))
                        .overflow_hidden(),
                )
                    .child(
                        view()
                            .size_full()
                            .origin_left()
                            .bind_motion(&start_motion)
                            .accessibility_elements_hidden(move || {
                                fg_app_id.get().is_some() || locked_sig.get()
                            })
                            .style_when(
                                move || fg_app_id.get().is_some() || locked_sig.get(),
                                |s| s.hidden(),
                            )
                            .child(start_view),
                    )
                    .child(each(
                        move || fg_app.get().into_iter().collect::<Vec<_>>(),
                        |(id, args)| format!("{id}:{args:?}"),
                        {
                            let k_fg_close = kernel.clone();
                            let launch_fg = launch_app.clone();
                            let gallery_prop = props.gallery_slot;
                            move |slot_sig, _| {
                                let (id, args): (SharedString, Option<SharedString>) =
                                    slot_sig.get_untracked();
                                let k_c = k_fg_close.clone();
                                let l_c = launch_fg.clone();
                                view()
                                    .absolute()
                                    .inset_0()
                                    .origin_left()
                                    .bg(move || t.background())
                                    .bind_motion(&app_motion)
                                    .child(
                                        if id.as_ref() == "gallery"
                                            && let Some(gallery) = gallery_prop.get()
                                        {
                                            view()
                                                .size_full()
                                                .flex_col()
                                                .min_h(px(0.0))
                                                .slot(Some(gallery), |s| s)
                                                .into_element()
                                        } else {
                                            render_active_app(
                                                id.as_ref(),
                                                args,
                                                Rc::new(move || {
                                                    let _ = k_c.go_back();
                                                }),
                                                Rc::new(move |target| {
                                                    l_c(
                                                        SharedString::from(target.to_owned()),
                                                        None,
                                                    );
                                                }),
                                            )
                                        },
                                    )
                            }
                        },
                    )),
            )
    };

    // Active Contract Picker Dispatcher
    let active_picker_memo = {
        let k = kernel.clone();
        computed(move || {
            let _ = ver.get();
            k.active_picker()
        })
    };
    let picker_dispatcher = {
        let k = kernel.clone();
        let launch_p = launch_app.clone();
        dynamic(move || {
            let req: ActivePickerRequest = active_picker_memo.get()?;
            let kind = req.kind.to_ascii_lowercase();
            let k_close = k.clone();
            let k_act = k.clone();
            let launch_p = launch_p.clone();

            let close = Rc::new(move || {
                k_close.set_active_picker(None);
            });

            let el: AnyElement = match kind.as_str() {
                "file-open" | "file_open" => {
                    let c1 = close.clone();
                    let c2 = close.clone();
                    let k_pick = k_act.clone();
                    let entries = collect_vfs_picker_entries(&k_act);
                    file_open_picker()
                        .open(Some(true))
                        .accept(req.target)
                        .multiple(req.multiple)
                        .entries(entries)
                        .on_pick(move |files: &Vec<PickerFileEntry>| {
                            if let Some(first) = files.first() {
                                k_pick.notify(NotificationItem::new(
                                    "",
                                    "Files",
                                    format!("Selected {}", first.name),
                                ));
                            }
                            c1();
                        })
                        .on_cancel(move || c2())
                        .on_open_change(move |open: &bool| {
                            if !*open {
                                close();
                            }
                        })
                        .into_element()
                }
                "file-save" | "file_save" => {
                    let c1 = close.clone();
                    let c2 = close.clone();
                    let k_save = k_act.clone();
                    let entries = collect_vfs_picker_entries(&k_act);
                    file_save_picker()
                        .open(Some(true))
                        .default_name(req.target)
                        .entries(entries)
                        .on_save(move |path: &SharedString| {
                            let _ = k_save.vfs().write_text(
                                path,
                                Some("text/plain"),
                                "Saved from Windows Phone",
                            );
                            c1();
                        })
                        .on_cancel(move || c2())
                        .on_open_change(move |open: &bool| {
                            if !*open {
                                close();
                            }
                        })
                        .into_element()
                }
                "folder" => {
                    let c1 = close.clone();
                    let c2 = close.clone();
                    let k_dir = k_act.clone();
                    let entries = collect_vfs_picker_entries(&k_act);
                    folder_picker()
                        .open(Some(true))
                        .start_dir(req.target)
                        .entries(entries)
                        .on_create_folder(move |path: &SharedString| {
                            let _ = k_dir.vfs().mkdir(path);
                        })
                        .on_pick(move |_: &SharedString| c1())
                        .on_cancel(move || c2())
                        .on_open_change(move |open: &bool| {
                            if !*open {
                                close();
                            }
                        })
                        .into_element()
                }
                "share" => {
                    let c1 = close.clone();
                    let c2 = close.clone();
                    let c3 = close.clone();
                    let c4 = close.clone();
                    let k_share_copy = k_act.clone();
                    let k_share_save = k_act.clone();
                    let share_text = req.target.clone();
                    share_picker()
                        .open(Some(true))
                        .payload(SharePayload {
                            title: req.title.unwrap_or_else(|| "Share".into()),
                            text: req.target,
                            url: None,
                            mime: None,
                        })
                        .on_share_app(move |app_id: &SharedString| {
                            c1();
                            launch_p(app_id.clone(), share_text.clone());
                        })
                        .on_copy_text(move || {
                            k_share_copy.notify(NotificationItem::new(
                                "",
                                "Share",
                                "Copied to clipboard",
                            ));
                            c2();
                        })
                        .on_save_to_device(move || {
                            k_share_save.notify(NotificationItem::new(
                                "",
                                "Share",
                                "Saved to Documents",
                            ));
                            c3();
                        })
                        .on_cancel(move || c4())
                        .on_open_change(move |open: &bool| {
                            if !*open {
                                close();
                            }
                        })
                        .into_element()
                }
                "open-with" | "open_with" => {
                    let c1 = close.clone();
                    let c2 = close.clone();
                    let c3 = close.clone();
                    let target_path = req.target.clone();
                    let l_app = launch_p.clone();
                    let l_store = launch_p;
                    open_with_picker()
                        .open(Some(true))
                        .file_path(req.target.unwrap_or_default())
                        .on_select_app(move |app_id: &SharedString| {
                            c1();
                            l_app(app_id.clone(), target_path.clone());
                        })
                        .on_search_store(move || {
                            c2();
                            l_store("store".into(), None);
                        })
                        .on_cancel(move || c3())
                        .on_open_change(move |open: &bool| {
                            if !*open {
                                close();
                            }
                        })
                        .into_element()
                }
                "photo" => {
                    let c1 = close.clone();
                    let c2 = close.clone();
                    let c3 = close.clone();
                    let k_ph = k_act.clone();
                    let photos = collect_vfs_photos(&k_act);
                    photo_chooser()
                        .open(Some(true))
                        .multiple(req.multiple)
                        .photos(photos)
                        .on_pick(move |picked: &Vec<PickerPhotoItem>| {
                            if let Some(first) = picked.first() {
                                k_ph.notify(NotificationItem::new(
                                    "",
                                    "Photos",
                                    format!("Attached {}", first.title),
                                ));
                            }
                            c1();
                        })
                        .on_open_camera(move || {
                            c2();
                            launch_p("camera".into(), None);
                        })
                        .on_cancel(move || c3())
                        .on_open_change(move |open: &bool| {
                            if !*open {
                                close();
                            }
                        })
                        .into_element()
                }
                "contact" => {
                    let c1 = close.clone();
                    let c2 = close.clone();
                    contact_picker()
                        .open(Some(true))
                        .multiple(req.multiple)
                        .on_pick(move |_: &Vec<crate::ui::contract_pickers::PickerContactItem>| c1())
                        .on_cancel(move || c2())
                        .on_open_change(move |open: &bool| {
                            if !*open {
                                close();
                            }
                        })
                        .into_element()
                }
                "phone-number" | "phone_number" => {
                    let c1 = close.clone();
                    let c2 = close.clone();
                    let k_call = k_act.clone();
                    phone_number_chooser()
                        .open(Some(true))
                        .on_pick(move |choice: &crate::ui::contract_pickers::PickerPhoneChoice| {
                            c1();
                            k_call.set_active_call(Some(ActiveCallInfo {
                                caller_name: choice.name.clone(),
                                caller_number: choice.phone.clone(),
                                status: "connected".into(),
                                duration_seconds: 0,
                                muted: false,
                                speaker: false,
                                on_hold: false,
                                bluetooth: false,
                            }));
                        })
                        .on_cancel(move || c2())
                        .on_open_change(move |open: &bool| {
                            if !*open {
                                close();
                            }
                        })
                        .into_element()
                }
                "ringtone" => {
                    let c1 = close.clone();
                    let c2 = close.clone();
                    let k_rt = k_act.clone();
                    let sel = req
                        .target
                        .or_else(|| Some(k_act.settings().with_data(|s| s.ringtone.clone())));
                    ringtone_chooser()
                        .open(Some(true))
                        .selected(sel)
                        .on_pick(move |id: &SharedString| {
                            k_rt.settings().update(|s| s.ringtone = id.clone());
                            c1();
                        })
                        .on_cancel(move || c2())
                        .on_open_change(move |open: &bool| {
                            if !*open {
                                close();
                            }
                        })
                        .into_element()
                }
                _ => return None,
            };

            Some(
                view()
                    .absolute()
                    .inset_0()
                    .z_index(66)
                    .child(el)
                    .into_element(),
            )
        })
    };

    // Global HUD & Overlays
    let k_vol = kernel.clone();
    let k_oobe = kernel.clone();
    let k_pwr = kernel.clone();
    let k_cort = kernel.clone();
    let k_inc = kernel.clone();
    let k_call = kernel.clone();
    let k_shell = kernel.clone();
    let launch_cortana = launch_app.clone();
    let launch_msg = launch_app.clone();

    let hud_layer = view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::BoxNone)
        // 0. Sandboxed Kid's Corner App Overlay (keeps LockScreen / PIN active)
        .child(when(
            move || locked_sig.get() && kids_sandbox_app.with(Option::is_some),
            move || {
                let exit_kids = Rc::new(move || {
                    kids_sandbox_app.set(None);
                });
                let exit_btn = exit_kids.clone();
                let exit_back = exit_kids.clone();
                let exit_start = exit_kids.clone();
                view()
                    .absolute()
                    .inset_0()
                    .z_index(45)
                    .bg(move || t.background())
                    .pt(move || px(safe_area().top.0))
                    .pb(move || px(safe_area().bottom.0))
                    .flex_col()
                    .child(
                        view()
                            .w_full()
                            .px(px(tokens::SPACE_4))
                            .py(px(tokens::SPACE_2))
                            .bg(move || t.accent())
                            .text_color(move || t.on_accent())
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(kicker(text(move || {
                                format!(
                                    "KID'S CORNER · {}",
                                    kids_sandbox_app.get().unwrap_or_default()
                                )
                            })))
                            .child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label("Exit Kid's Corner")
                                    .cursor_pointer()
                                    .px(px(tokens::SPACE_2))
                                    .py(px(tokens::SPACE_1))
                                    .border_1()
                                    .border_color(move || t.on_accent())
                                    .on_press(move || exit_btn())
                                    .child(caption(text("back to lock"))),
                            ),
                    )
                    .child(
                        view()
                            .relative()
                            .flex_1()
                            .min_h(px(0.0))
                            .overflow_hidden()
                            .child(each(
                                move || kids_sandbox_app.get().into_iter().collect::<Vec<_>>(),
                                |id| id.to_string(),
                                move |slot_sig, _| {
                                    let id = slot_sig.get_untracked();
                                    let exit_app = exit_kids.clone();
                                    render_active_app(
                                        id.as_ref(),
                                        None,
                                        exit_app,
                                        Rc::new(|_| {}),
                                    )
                                },
                            )),
                    )
                    .child(
                        system_nav_bar()
                            .can_go_back(true)
                            .on_back(move || exit_back())
                            .on_start(move || exit_start())
                            .on_search(move || {}),
                    )
            },
        ))
        // 1. VolumeOverlay (UVC)
        .child({
            let k_r = k_vol.clone();
            let k_m = k_vol.clone();
            let k_v = k_vol.clone();
            let k_s = k_vol.clone();
            let k_mt = k_vol.clone();
            let k_ma = k_vol.clone();
            let k_mp = k_vol.clone();
            let k_open = k_vol.clone();
            let k_rc = k_vol.clone();
            let k_mc = k_vol.clone();
            let k_vc = k_vol.clone();
            let k_tog = k_vol.clone();
            volume_overlay()
                .open(move || {
                    let _ = ver.get();
                    Some(k_vol.volume_open())
                })
                .ringer_volume(move || {
                    let _ = ver.get();
                    Some(k_r.settings().with_data(|s| s.ringer_volume))
                })
                .media_volume(move || {
                    let _ = ver.get();
                    Some(k_m.settings().with_data(|s| s.media_volume))
                })
                .vibrate(move || {
                    let _ = ver.get();
                    Some(k_v.settings().with_data(|s| s.vibrate))
                })
                .silent(move || {
                    let _ = ver.get();
                    k_s.settings().with_data(|s| s.ringer_volume == 0)
                })
                .media_title(move || {
                    let _ = ver.get();
                    media_info_from_tile(k_mt.tiles().record("music")).0
                })
                .media_artist(move || {
                    let _ = ver.get();
                    media_info_from_tile(k_ma.tiles().record("music")).1
                })
                .media_playing(move || {
                    let _ = ver.get();
                    media_info_from_tile(k_mp.tiles().record("music")).2
                })
                .on_open_change(move |open: &bool| k_open.set_volume_open(*open))
                .on_ringer_change(move |v: &u32| {
                    let vol = *v;
                    k_rc.settings().update(|s| s.ringer_volume = vol);
                })
                .on_media_change(move |v: &u32| {
                    let vol = *v;
                    k_mc.settings().update(|s| s.media_volume = vol);
                })
                .on_vibrate_change(move |vib: &bool| {
                    let val = *vib;
                    k_vc.settings().update(|s| s.vibrate = val);
                })
                .on_media_toggle(move || {
                    if let Some(tile) = k_tog.tiles().record("music") {
                        let playing = tile.back_title.as_deref() == Some("Playing");
                        let next_lbl = if playing { "Paused" } else { "Playing" };
                        k_tog.push_tile_update(
                            "music",
                            crate::kernel::LiveTileUpdate::new().back(
                                next_lbl,
                                tile.back_content.unwrap_or_else(|| "Now Playing".into()),
                            ),
                        );
                    }
                })
        })
        // 2. CortanaOverlay
        .child({
            let k_owner = k_cort.clone();
            let k_open = k_cort.clone();
            let k_sub = k_cort.clone();
            let k_card = k_cort.clone();
            let k_nb = k_cort.clone();
            let launch_c2 = launch_cortana;
            cortana_overlay()
                .open(move || {
                    let _ = ver.get();
                    Some(k_cort.cortana_open())
                })
                .owner_name(move || {
                    let _ = ver.get();
                    Some(k_owner.settings().with_data(|s| s.owner_name.clone()))
                })
                .cards(move || cortana_cards_sig.get())
                .on_open_change(move |open: &bool| k_open.set_cortana_open(*open))
                .on_submit(move |q: &SharedString| {
                    // CortanaOverlay already evaluates `resolve_cortana_intent` using
                    // `use_app_kernel()` and renders its answer card. Only handle shell
                    // overlay dismissal and `AppLaunch` emission on launch intents.
                    let lower = q.trim().to_ascii_lowercase();
                    if (lower.starts_with("open ") || lower.starts_with("launch "))
                        && let Some(fg_id) = k_sub.lifecycle().foreground_id()
                    {
                        k_sub.set_cortana_open(false);
                        cx.emit(WpOsShellEvent::AppLaunch(fg_id));
                    }
                })
                .on_card_action(move |card_id: &SharedString| {
                    let target_app = cortana_cards_sig
                        .with_untracked(|list| list.iter().find(|c| c.id == *card_id).cloned())
                        .and_then(|c| c.action_app)
                        .or_else(|| match card_id.as_ref() {
                            "intent-time" => Some("alarms".into()),
                            "intent-weather" | "weather" => Some("weather".into()),
                            "intent-calc" => Some("calculator".into()),
                            "intent-wifi" | "intent-bt" => Some("settings".into()),
                            "upcoming" => Some("calendar".into()),
                            _ => None,
                        });
                    if card_id.as_ref() == "intent-launch" {
                        k_card.set_cortana_open(false);
                        if let Some(fg_id) = k_card.lifecycle().foreground_id() {
                            cx.emit(WpOsShellEvent::AppLaunch(fg_id));
                        }
                    } else if let Some(app_id) = target_app {
                        k_card.set_cortana_open(false);
                        launch_c2(app_id, None);
                    }
                })
                .on_open_notebook(move || {
                    k_nb.set_cortana_open(false);
                    let _ = k_nb.launch("settings", Some("cortana".into()));
                })
        })
        // 3. IncomingCallBanner
        .child({
            let k_name = k_inc.clone();
            let k_num = k_inc.clone();
            let k_lbl = k_inc.clone();
            let k_ans = k_inc.clone();
            let k_ign = k_inc.clone();
            let k_txt = k_inc.clone();
            incoming_call_banner()
                .open(move || {
                    let _ = ver.get();
                    Some(k_inc.incoming_call().is_some())
                })
                .caller_name(move || {
                    let _ = ver.get();
                    k_name
                        .incoming_call()
                        .map(|c| c.caller_name)
                        .unwrap_or_default()
                })
                .caller_number(move || {
                    let _ = ver.get();
                    k_num
                        .incoming_call()
                        .map(|c| c.caller_number)
                        .unwrap_or_default()
                })
                .caller_label(move || {
                    let _ = ver.get();
                    k_lbl.incoming_call().and_then(|c| c.caller_label)
                })
                .on_answer(move || {
                    if let Some(inc) = k_ans.incoming_call() {
                        k_ans.set_incoming_call(None);
                        k_ans.set_active_call(Some(ActiveCallInfo {
                            caller_name: inc.caller_name,
                            caller_number: inc.caller_number,
                            status: "connected".into(),
                            duration_seconds: 0,
                            muted: false,
                            speaker: false,
                            on_hold: false,
                            bluetooth: false,
                        }));
                    }
                })
                .on_ignore(move || {
                    k_ign.set_incoming_call(None);
                })
                .on_text_reply(move || {
                    let who = k_txt.incoming_call().map(|c| c.caller_name);
                    k_txt.set_incoming_call(None);
                    launch_msg("messaging".into(), who);
                })
        })
        // 4. PhoneCallScreen
        .child({
            let k_n = k_call.clone();
            let k_num = k_call.clone();
            let k_st = k_call.clone();
            let k_dur = k_call.clone();
            let k_mu = k_call.clone();
            let k_sp = k_call.clone();
            let k_ho = k_call.clone();
            let k_bt = k_call.clone();
            let k_end = k_call.clone();
            let k_mu_t = k_call.clone();
            let k_sp_t = k_call.clone();
            let k_ho_t = k_call.clone();
            let k_bt_t = k_call.clone();
            phone_call_screen()
                .open(move || {
                    let _ = ver.get();
                    Some(k_call.active_call().is_some())
                })
                .caller_name(move || {
                    let _ = ver.get();
                    k_n.active_call()
                        .map(|c| c.caller_name)
                        .unwrap_or_default()
                })
                .caller_number(move || {
                    let _ = ver.get();
                    k_num
                        .active_call()
                        .map(|c| c.caller_number)
                        .unwrap_or_default()
                })
                .call_state(move || {
                    let _ = ver.get();
                    match k_st.active_call().map(|c| c.status).as_deref() {
                        Some("dialing") => PhoneCallState::Dialing,
                        Some("ringing") => PhoneCallState::Ringing,
                        Some("on-hold") => PhoneCallState::OnHold,
                        Some("ended") => PhoneCallState::Ended,
                        _ => PhoneCallState::Connected,
                    }
                })
                .duration_seconds(move || {
                    let _ = ver.get();
                    k_dur.active_call().map(|c| c.duration_seconds).unwrap_or(0)
                })
                .muted(move || {
                    let _ = ver.get();
                    k_mu.active_call().is_some_and(|c| c.muted)
                })
                .speaker(move || {
                    let _ = ver.get();
                    k_sp.active_call().is_some_and(|c| c.speaker)
                })
                .on_hold(move || {
                    let _ = ver.get();
                    k_ho.active_call().is_some_and(|c| c.on_hold)
                })
                .bluetooth(move || {
                    let _ = ver.get();
                    k_bt.active_call().is_some_and(|c| c.bluetooth)
                })
                .on_end_call(move || {
                    k_end.set_active_call(None);
                })
                .on_mute_toggle(move |v: &bool| {
                    if let Some(mut c) = k_mu_t.active_call() {
                        c.muted = *v;
                        k_mu_t.set_active_call(Some(c));
                    }
                })
                .on_speaker_toggle(move |v: &bool| {
                    if let Some(mut c) = k_sp_t.active_call() {
                        c.speaker = *v;
                        k_sp_t.set_active_call(Some(c));
                    }
                })
                .on_hold_toggle(move |v: &bool| {
                    if let Some(mut c) = k_ho_t.active_call() {
                        c.on_hold = *v;
                        c.status = if *v { "on-hold".into() } else { "connected".into() };
                        k_ho_t.set_active_call(Some(c));
                    }
                })
                .on_bluetooth_toggle(move |v: &bool| {
                    if let Some(mut c) = k_bt_t.active_call() {
                        c.bluetooth = *v;
                        k_bt_t.set_active_call(Some(c));
                    }
                })
        })
        // 5. PowerOffCurtain
        .child({
            let k_open = k_pwr.clone();
            let k_po = k_pwr.clone();
            let k_can = k_pwr.clone();
            power_off_curtain()
                .open(move || {
                    let _ = ver.get();
                    Some(k_pwr.power_curtain_open())
                })
                .on_open_change(move |open: &bool| k_open.set_power_curtain_open(*open))
                .on_power_off(move || {
                    k_po.set_power_curtain_open(false);
                    powered_off.set(true);
                    cx.emit(WpOsShellEvent::PowerOff);
                })
                .on_cancel(move || {
                    k_can.set_power_curtain_open(false);
                })
        })
        // 6. Powered-Off Goodbye / Restart Curtain
        .child(when(
            move || powered_off.get(),
            move || {
                view()
                    .absolute()
                    .inset_0()
                    .z_index(80)
                    .bg(move || t.background())
                    .text_color(move || t.foreground())
                    .p(px(tokens::SPACE_6))
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(tokens::SPACE_4))
                    .child(header(text("Goodbye")).text_color(move || t.accent()))
                    .child(
                        caption(text("Windows Phone powered off"))
                            .text_color(move || t.subtle()),
                    )
                    .child(
                        button("power on")
                            .variant(ButtonVariant::Primary)
                            .on_press(move || {
                                powered_off.set(false);
                            }),
                    )
            },
        ))
        // 7. OobeWizard
        .child({
            let k_open = k_oobe.clone();
            let k_fin = k_oobe.clone();
            let k_can = k_oobe.clone();
            oobe_wizard()
                .open(move || {
                    let _ = ver.get();
                    Some(k_oobe.oobe_open())
                })
                .initial_name(
                    k_open
                        .settings()
                        .with_data(|s| s.owner_name.clone()),
                )
                .initial_accent(k_open.settings().with_data(|s| s.accent))
                .initial_mode(k_open.settings().with_data(|s| s.theme))
                .on_complete(move |ev: &crate::ui::shell_hud::OobeWizardEvent| {
                    if let crate::ui::shell_hud::OobeWizardEvent::Complete {
                        owner_name,
                        mode,
                        accent,
                        location,
                        cortana: _,
                        sounds,
                    } = ev
                    {
                        k_fin.settings().update(|s| {
                            s.owner_name = owner_name.clone();
                            s.theme = *mode;
                            s.accent = *accent;
                            s.location = *location;
                            s.sounds = *sounds;
                            s.first_run = false;
                        });
                        k_fin.set_oobe_open(false);
                    }
                })
                .on_cancel(move || {
                    k_can.settings().update(|s| s.first_run = false);
                    k_can.set_oobe_open(false);
                })
        })
        // 8. Global ActivePickerRequest Dispatcher
        .child(picker_dispatcher)
        // 9. Global toast banner outlet
        .child(toaster())
        // 10. MetroGridHelper Alignment Debug Overlay
        .child(metro_grid_helper().visible(move || show_grid.get()));

    // Optional non-overlapping WP Hardware Edge Strip (docked below WpShell)
    let hardware_strip = {
        let k_hw = kernel.clone();
        let launch_cat = launch_app.clone();
        let has_gallery = computed(move || props.gallery_slot.get().is_some());
        when(
            move || props.show_hardware_strip.get(),
            move || {
                let k_vup = k_hw.clone();
                let k_vdn = k_hw.clone();
                let k_pwr_btn = k_hw.clone();
                let k_call_btn = k_hw.clone();
                let k_dev = k_hw.clone();
                let k_cat = k_hw.clone();
                let launch_cat = launch_cat.clone();
                let strip_btn = move |lbl: &'static str, a11y: &'static str| {
                    view()
                        .role(AccessibilityRole::Button)
                        .label(a11y)
                        .focusable(true)
                        .cursor_pointer()
                        .flex_1()
                        .min_h(px(28.0))
                        .hit_slop(crate::foundation::interaction::touch_hit_slop(44.0, 28.0))
                        .px(px(2.0))
                        .py(px(2.0))
                        .bg(move || t.surface())
                        .border_1()
                        .border_color(move || t.border())
                        .items_center()
                        .justify_center()
                        .hover(move |s| s.border_color(move || t.accent()))
                        .child(
                            caption(text(lbl))
                                .text_size(px(11.0))
                                .number_of_lines(1)
                                .text_color(move || t.foreground()),
                        )
                };

                view()
                    .w_full()
                    .flex_shrink_0()
                    .flex_col()
                    .child(
                        view()
                            .w_full()
                            .bg(move || t.chrome())
                            .border_t_1()
                            .border_color(move || t.border())
                            .px(px(tokens::SPACE_2))
                            .py(px(4.0))
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_1))
                            .child(strip_btn("Vol+", "Volume Up").on_press(move || {
                                k_vup.settings().update(|s| {
                                    s.ringer_volume = (s.ringer_volume + 2).min(30);
                                });
                                k_vup.set_volume_open(true);
                            }))
                            .child(strip_btn("Vol-", "Volume Down").on_press(move || {
                                k_vdn.settings().update(|s| {
                                    s.ringer_volume = s.ringer_volume.saturating_sub(2);
                                });
                                k_vdn.set_volume_open(true);
                            }))
                            .child(strip_btn("Lock", "Lock Screen").on_press(move || {
                                let next = !locked_sig.get_untracked();
                                if !next {
                                    kids_sandbox_app.set(None);
                                }
                                locked_sig.set(next);
                                cx.emit(WpOsShellEvent::LockedChange(next));
                            }))
                            .child(strip_btn("Power", "Power Off Curtain").on_press(move || {
                                k_pwr_btn.set_power_curtain_open(true);
                            }))
                            .child(strip_btn("Call", "Simulate Incoming Call").on_press(
                                move || {
                                    k_call_btn.set_incoming_call(Some(
                                        crate::kernel::IncomingCallInfo {
                                            caller_name: "Alex Morgan".into(),
                                            caller_number: "(206) 555-0194".into(),
                                            caller_label: Some("mobile".into()),
                                        },
                                    ));
                                },
                            ))
                            .child(strip_btn("Grid", "Toggle Metro Grid Helper").on_press(
                                move || {
                                    if props.show_grid_helper.get_untracked().is_none() {
                                        own_grid.update(|g| *g = !*g);
                                    }
                                },
                            ))
                            .child(when(
                                move || has_gallery.get(),
                                move || {
                                    let launch_cat = launch_cat.clone();
                                    let k_cat = k_cat.clone();
                                    strip_btn("Catalog", "Open Controls Catalog").on_press(
                                        move || {
                                            if k_cat.lifecycle().foreground_id().as_deref()
                                                == Some("gallery")
                                            {
                                                k_cat.go_home();
                                            } else {
                                                launch_cat("gallery".into(), None);
                                            }
                                        },
                                    )
                                },
                            ))
                            .child(
                                strip_btn("Dev", "Toggle Debug Panel")
                                    .style_when(
                                        move || dev_open.get(),
                                        |s| s.border_color(move || t.accent()),
                                    )
                                    .on_press(move || {
                                        dev_open.update(|open| *open = !*open);
                                    }),
                            )
                            .child(when(
                                move || props.exit_label.with(Option::is_some),
                                move || {
                                    let lbl_text = props
                                        .exit_label
                                        .get_untracked()
                                        .unwrap_or_else(|| SharedString::from("Gallery"));
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label("Exit to Gallery")
                                        .focusable(true)
                                        .cursor_pointer()
                                        .flex_1()
                                        .min_h(px(28.0))
                                        .hit_slop(crate::foundation::interaction::touch_hit_slop(
                                            44.0, 28.0,
                                        ))
                                        .px(px(2.0))
                                        .py(px(2.0))
                                        .bg(move || t.accent())
                                        .border_1()
                                        .border_color(move || t.accent())
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            caption(text(lbl_text))
                                                .text_size(px(11.0))
                                                .number_of_lines(1)
                                                .text_color(move || t.on_accent()),
                                        )
                                        .on_press(move || cx.emit(WpOsShellEvent::Exit))
                                },
                            )),
                    )
                    .child(when(
                        move || dev_open.get(),
                        move || {
                            let k_status = k_dev.clone();
                            let k_oobe_btn = k_dev.clone();
                            let k_cols_r = k_dev.clone();
                            let k_cols_w = k_dev.clone();
                            let k_mode_r = k_dev.clone();
                            let k_mode_w = k_dev.clone();
                            let k_oh_r = k_dev.clone();
                            let k_oh_w = k_dev.clone();

                            let dbg_btn = |a11y: &'static str| {
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label(a11y)
                                    .focusable(true)
                                    .cursor_pointer()
                                    .min_h(px(26.0))
                                    .hit_slop(crate::foundation::interaction::touch_hit_slop(
                                        44.0, 26.0,
                                    ))
                                    .px(px(tokens::SPACE_2))
                                    .py(px(2.0))
                                    .bg(move || t.surface())
                                    .border_1()
                                    .border_color(move || t.border())
                                    .items_center()
                                    .justify_center()
                                    .hover(move |s| s.border_color(move || t.accent()))
                            };

                            view()
                                .w_full()
                                .bg(move || t.chrome())
                                .border_t_1()
                                .border_b_1()
                                .border_color(move || t.border())
                                .px(px(tokens::SPACE_2))
                                .py(px(4.0))
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap(px(tokens::SPACE_1))
                                .child(
                                    caption(text(move || {
                                        let _ = ver.get();
                                        let lc = k_status.lifecycle();
                                        let fg_id = lc.foreground_id();
                                        format!(
                                            "{} apps · {} open · {} icons · fg:{}",
                                            lc.installed().len(),
                                            lc.running().len(),
                                            WpIcons::count(),
                                            fg_id.as_deref().unwrap_or("start"),
                                        )
                                    }))
                                    .tabular_nums()
                                    .text_color(move || t.subtle()),
                                )
                                .child(
                                    dbg_btn("Launch OOBE")
                                        .on_press(move || {
                                            k_oobe_btn.set_oobe_open(true);
                                        })
                                        .child(
                                            caption(text("OOBE"))
                                                .text_color(move || t.foreground()),
                                        ),
                                )
                                .child(
                                    dbg_btn("Toggle Tile Columns")
                                        .on_press(move || {
                                            k_cols_w
                                                .settings()
                                                .update(|s| s.more_tiles = !s.more_tiles);
                                        })
                                        .child(
                                            caption(text(move || {
                                                let _ = ver.get();
                                                if k_cols_r.settings().with_data(|s| s.more_tiles) {
                                                    "Columns: 6 (toggle 4)"
                                                } else {
                                                    "Columns: 4 (toggle 6)"
                                                }
                                            }))
                                            .text_color(move || t.foreground()),
                                        ),
                                )
                                .child(
                                    dbg_btn("Toggle Theme Mode")
                                        .on_press(move || {
                                            k_mode_w.settings().update(|s| {
                                                s.theme = match s.theme {
                                                    ThemeMode::Dark => ThemeMode::Light,
                                                    ThemeMode::Light => ThemeMode::Dark,
                                                };
                                            });
                                        })
                                        .child(
                                            caption(text(move || {
                                                let _ = ver.get();
                                                match k_mode_r.settings().with_data(|s| s.theme) {
                                                    ThemeMode::Dark => "Mode: Dark (toggle)",
                                                    ThemeMode::Light => "Mode: Light (toggle)",
                                                }
                                            }))
                                            .text_color(move || t.foreground()),
                                        ),
                                )
                                .child(
                                    dbg_btn("Toggle One Handed Mode")
                                        .on_press(move || {
                                            k_oh_w
                                                .settings()
                                                .update(|s| s.one_handed = !s.one_handed);
                                        })
                                        .child(
                                            caption(text(move || {
                                                let _ = ver.get();
                                                if k_oh_r.settings().with_data(|s| s.one_handed) {
                                                    "Reachability: On"
                                                } else {
                                                    "Reachability: Off"
                                                }
                                            }))
                                            .text_color(move || t.foreground()),
                                        ),
                                )
                        },
                    ))
            },
        )
    };

    // Compose Hardware Strip + WpShell + HUD inside non-overlapping vertical layout
    let k_oh_r = k_shell.clone();
    let k_oh_w = k_shell.clone();
    let k_back = k_shell.clone();
    let k_home = k_shell.clone();
    let k_search = k_shell.clone();
    let k_can_back = k_shell.clone();

    let k_esc = k_shell;
    on_key("escape", move |_| {
        if action_center_sig.get_untracked() {
            action_center_sig.set(false);
        } else if task_switcher_sig.get_untracked() {
            task_switcher_sig.set(false);
        } else if k_esc.active_picker().is_some()
            || k_esc.cortana_open()
            || k_esc.volume_open()
            || k_esc.power_curtain_open()
            || k_esc.lifecycle().foreground_id().is_some()
        {
            let _ = k_esc.go_back();
        } else if start_editing_sig.get_untracked() {
            start_editing_sig.set(false);
        } else if start_view_sig.get_untracked() == StartScreenView::AppList {
            start_view_sig.set(StartScreenView::Start);
        }
    });

    view()
        .relative()
        .size_full()
        .flex_col()
        .overflow_hidden()
        .pl(move || crate::foundation::interaction::safe_left(0.0))
        .pr(move || crate::foundation::interaction::safe_right(0.0))
        .bg(move || t.chrome())
        .child(
            view()
                .w_full()
                .flex_shrink_0()
                .h(move || px(safe_area().top.0))
                .bg(move || t.background()),
        )
        .child(
            view()
                .relative()
                .w_full()
                .flex_1()
                .min_h(px(0.0))
                .overflow_hidden()
                .bg(move || t.background())
                .child(
                    wp_shell()
                        .status_bar(false)
                        .system_nav_bar(move || {
                            !(locked_sig.get() && kids_sandbox_app.with(Option::is_some))
                        })
                        .safe_area(false)
                        .can_go_back(move || {
                            let _ = ver.get();
                            k_can_back.lifecycle().foreground_id().is_some()
                                || start_editing_sig.get()
                                || start_view_sig.get() == StartScreenView::AppList
                                || k_can_back.active_picker().is_some()
                                || k_can_back.cortana_open()
                                || k_can_back.volume_open()
                                || k_can_back.power_curtain_open()
                        })
                        .one_handed(move || {
                            let _ = ver.get();
                            Some(k_oh_r.settings().with_data(|s| s.one_handed))
                        })
                        .on_one_handed_change(move |oh: &bool| {
                            let val = *oh;
                            k_oh_w.settings().update(|s| s.one_handed = val);
                        })
                        .action_center(ac_el)
                        .action_center_open(move || Some(action_center_sig.get()))
                        .on_action_center_open_change(move |open: &bool| {
                            action_center_sig.set(*open)
                        })
                        .lock_screen(lock_el)
                        .locked(move || Some(locked_sig.get()))
                        .on_locked_change(move |locked: &bool| {
                            if !*locked {
                                kids_sandbox_app.set(None);
                            }
                            locked_sig.set(*locked);
                            cx.emit(WpOsShellEvent::LockedChange(*locked));
                        })
                        .task_switcher(task_el)
                        .task_switcher_open(move || Some(task_switcher_sig.get()))
                        .on_task_switcher_open_change(move |open: &bool| {
                            task_switcher_sig.set(*open)
                        })
                        .on_back(move || {
                            if k_back.active_picker().is_some()
                                || k_back.cortana_open()
                                || k_back.volume_open()
                                || k_back.power_curtain_open()
                                || k_back.lifecycle().foreground_id().is_some()
                            {
                                let _ = k_back.go_back();
                            } else if start_editing_sig.get_untracked() {
                                start_editing_sig.set(false);
                            } else if start_view_sig.get_untracked() == StartScreenView::AppList {
                                start_view_sig.set(StartScreenView::Start);
                            }
                        })
                        .on_start(move || {
                            start_editing_sig.set(false);
                            k_home.go_home();
                            start_view_sig.set(StartScreenView::Start);
                        })
                        .on_search(move || {
                            let next = !k_search.cortana_open();
                            k_search.set_cortana_open(next);
                        })
                        .child(main_viewport),
                ),
        )
        .child(hardware_strip)
        .child(
            view()
                .w_full()
                .flex_shrink_0()
                .h(move || crate::foundation::interaction::ime_bottom_inset(0.0))
                .bg(move || t.chrome()),
        )
        .child(hud_layer)
}

/// Registers [`WpOsShell`] and all 21 built-in Windows Phone apps into `registry`.
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<WpOsShell>();
    settings::register(registry);
    people::register(registry);
    phone_messaging::register(registry);
    outlook_calendar::register(registry);
    zune_radio::register(registry);
    photos_camera::register(registry);
    alarms::register(registry);
    store_games::register(registry);
    utilities::register(registry);
}

#[cfg(test)]
mod tests {
    use nsh_core::{Size as Viewport, platform::Os};
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    use super::*;

    #[component]
    fn OsShellBareHarness() -> impl IntoElement {
        crate::init();
        let kernel = provide_app_kernel(AppKernel::in_memory());
        kernel.set_oobe_open(false);
        wp_os_shell().show_hardware_strip(true)
    }

    #[test]
    fn wp_os_shell_renders_start_launches_apps_and_opens_hud() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(420.0), px(760.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<OsShellBareHarness>())
        };
        config.environment.os = Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        // Start screen + StatusBar + SystemNavBar + hardware strip rendered
        app.wait_for("label:All apps").unwrap();
        app.wait_for("label:Volume Up").unwrap();

        // Tap Volume Up on hardware strip -> VolumeOverlay appears
        app.press("label:Volume Up").unwrap();
        app.wait_for("text:RINGER + NOTIFICATIONS").unwrap();
        app.press("label:Dismiss volume overlay").unwrap();

        // Launch Phone via Start tile -> renders PhoneApp
        app.press("text:Phone").unwrap();
        app.wait_for("text:history").unwrap();

        // Press SystemNavBar Back -> pops PhoneApp back to Start Screen
        app.press("label:Back (hold for Task Switcher)").unwrap();
        app.wait_for("label:All apps").unwrap();

        // Press SystemNavBar Search -> opens CortanaOverlay
        app.press("label:Search").unwrap();
        app.wait_for("text:cortana").unwrap();
        app.press("label:Close Cortana").unwrap();

        // Tap StatusBar -> opens ActionCenter -> tap all settings -> SettingsApp
        app.press("label:System status bar").unwrap();
        app.wait_for("text:all settings").unwrap();
        app.press("text:all settings").unwrap();
        app.wait_for("text:start+theme").unwrap();
        app.press("label:Start").unwrap();
        app.wait_for("label:All apps").unwrap();

        // Tap Lock on hardware strip -> opens LockScreen
        app.press("label:Lock Screen").unwrap();
        app.wait_for("label:Unlock").unwrap();
        app.press("label:Unlock").unwrap();
        app.wait_for("label:All apps").unwrap();

        // Settings subpage -> hardware Back pops subpage -> hardware Back returns to Start
        app.press("label:System status bar").unwrap();
        app.wait_for("text:all settings").unwrap();
        app.press("text:all settings").unwrap();
        app.wait_for("text:start+theme").unwrap();
        app.press("text:start+theme").unwrap();
        app.wait_for("role:switch[Show more tiles]").unwrap();
        app.press("label:Back (hold for Task Switcher)").unwrap();
        app.wait_for("text:ringtones+sounds").unwrap();
        app.press("label:Back (hold for Task Switcher)").unwrap();
        app.wait_for("label:All apps").unwrap();

        // Toggle inline Dev debug panel in hardware_strip
        app.press("label:Toggle Debug Panel").unwrap();
        app.wait_for("label:Toggle Tile Columns").unwrap();
        app.wait_for("text:Columns: 6 (toggle 4)").unwrap();
        app.press("label:Toggle Tile Columns").unwrap();
        app.wait_for("text:Columns: 4 (toggle 6)").unwrap();
        app.press("label:Toggle Theme Mode").unwrap();
        app.wait_for("text:Mode: Light (toggle)").unwrap();
        app.press("label:Toggle One Handed Mode").unwrap();
        app.wait_for("text:Reachability: On").unwrap();
        app.press("label:Launch OOBE").unwrap();
        app.wait_for("text:hi there").unwrap();
        app.press("label:Skip setup").unwrap();
        app.press("label:Toggle Debug Panel").unwrap();
    }

    #[component]
    fn KidsCornerPinHarness() -> impl IntoElement {
        crate::init();
        let kernel = provide_app_kernel(AppKernel::in_memory());
        kernel.set_oobe_open(false);
        kernel.settings().update(|s| {
            s.lock_pin = Some("1234".into());
            s.kids_corner = true;
        });
        wp_os_shell().initial_locked(true)
    }

    #[test]
    fn kids_corner_sandbox_does_not_bypass_lock_pin() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(420.0), px(760.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<KidsCornerPinHarness>())
        };
        config.environment.os = Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        // Open Kid's Corner and launch Photos
        app.wait_for("text:kid's corner").unwrap();
        app.press("text:kid's corner").unwrap();
        app.wait_for("text:Photos").unwrap();
        app.press("text:Photos").unwrap();
        app.wait_for("text:KID'S CORNER · PHOTOS").unwrap();

        // Pressing Start inside Kid's Corner returns to LockScreen, NEVER Start Screen!
        app.press("label:Start").unwrap();
        app.wait_for("label:Unlock").unwrap();
        assert!(app.wait_for_gone("text:START", std::time::Duration::from_millis(50)).is_ok());
    }
}
