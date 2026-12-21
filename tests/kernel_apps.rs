//! Acceptance tests for `AppKernel` (M2), `<WpOsShell />` (M6c), and all 21
//! built-in Windows Phone system applications (M6a/M6b).

use std::{cell::Cell, rc::Rc, time::Duration};

use nsh_core::{Size as Viewport, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
use nsh_wpui::{
    self as wp, AppCategory, AppKernel, LiveTileUpdate, NotificationItem, StartTileItem,
    StartTileSize, ThemeMode, VfsKind, WpAccent, feedback_prefs, provide_app_kernel,
    set_active_kernel, set_feedback_prefs, tokens,
};

fn start<C: Component<Props = ()>>(w: f32, h: f32) -> Headless {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(w), px(h)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = Os::Linux;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

// ============================================================================
// 1. AppKernel Unit Tests (Manifests, Settings, Vfs, Tiles, Bus, Lifecycle)
// ============================================================================

#[test]
fn kernel_manifests_and_settings_store_work_without_runtime() {
    let prev_prefs = feedback_prefs();
    let manifests = wp::builtin_manifests();
    assert_eq!(manifests.len(), 22);
    for id in [
        "settings", "people", "phone", "messaging", "outlook", "calendar", "music", "radio",
        "photos", "camera", "alarms", "store", "games", "files", "storage", "battery",
        "calculator", "weather", "maps", "ie", "office", "cortana",
    ] {
        assert!(
            manifests.iter().any(|m| m.id.as_ref() == id),
            "missing builtin manifest `{id}`"
        );
    }
    let settings_m = manifests.iter().find(|m| m.id.as_ref() == "settings").unwrap();
    assert_eq!(settings_m.category, AppCategory::System);
    assert!(!settings_m.removable);

    let kernel = AppKernel::in_memory();
    let hits = Rc::new(Cell::new(0_u32));
    let hits_cb = hits.clone();
    let sub = kernel.subscribe(move || hits_cb.set(hits_cb.get() + 1));

    let settings = kernel.settings();
    assert_eq!(settings.get_string("theme").as_deref(), Some("dark"));
    settings.set_string("theme", "light").unwrap();
    settings.set_string("accent", "emerald").unwrap();
    settings.set_string("sounds", "false").unwrap();
    settings.set_string("vibrate", "false").unwrap();
    settings.set_string("ringerVolume", "45").unwrap();

    let data = settings.data();
    assert_eq!(data.theme, ThemeMode::Light);
    assert_eq!(data.accent, WpAccent::Emerald);
    assert!(!data.sounds);
    assert!(!data.vibrate);
    assert_eq!(data.ringer_volume, 30);
    assert_eq!(feedback_prefs(), (false, false));
    assert!(hits.get() >= 5);

    kernel.unsubscribe(sub);
    set_feedback_prefs(prev_prefs.0, prev_prefs.1);
}

#[test]
fn kernel_vfs_preseeded_crud_and_usage_by_category() {
    let kernel = AppKernel::in_memory();
    let vfs = kernel.vfs();

    for dir in [
        "/Documents",
        "/Downloads",
        "/Music",
        "/Videos",
        "/Ringtones",
        "/Pictures",
        "/Pictures/Camera Roll",
        "/Pictures/Saved Pictures",
        "/Pictures/Screenshots",
    ] {
        assert!(vfs.exists(dir), "missing pre-seeded VFS directory `{dir}`");
        let stat = vfs.stat(dir).unwrap();
        assert_eq!(stat.kind, VfsKind::Dir);
    }

    vfs.mkdir("/Documents/Specs").unwrap();
    vfs.write_text("/Documents/Specs/M8.txt", Some("text/plain"), "wp metro m8")
        .unwrap();
    assert_eq!(
        vfs.read_text("/Documents/Specs/M8.txt").unwrap().as_ref(),
        "wp metro m8"
    );

    vfs.rename("/Documents/Specs/M8.txt", "Checklist.txt").unwrap();
    assert!(!vfs.exists("/Documents/Specs/M8.txt"));
    assert!(vfs.exists("/Documents/Specs/Checklist.txt"));

    vfs.copy_path("/Documents/Specs/Checklist.txt", "/Downloads/Checklist.txt")
        .unwrap();
    assert!(vfs.exists("/Downloads/Checklist.txt"));

    vfs.move_path("/Downloads/Checklist.txt", "/Documents/Specs/Moved.txt")
        .unwrap();
    assert!(!vfs.exists("/Downloads/Checklist.txt"));
    assert!(vfs.exists("/Documents/Specs/Moved.txt"));

    let usage = vfs.usage_by_category();
    assert!(usage.total > 0);
    assert!(usage.documents > 0);

    vfs.remove("/Documents/Specs").unwrap();
    assert!(!vfs.exists("/Documents/Specs/Moved.txt"));
}

#[test]
fn kernel_tiles_action_center_bus_and_lifecycle_backstack() {
    let kernel = AppKernel::in_memory();
    set_active_kernel(kernel.clone());

    // LiveTileStore pin / unpin / resize / reorder / push_update
    let tiles = kernel.tiles();
    let custom = StartTileItem::new("custom-app", "Custom").size(StartTileSize::Medium);
    tiles.pin(custom);
    assert!(tiles.is_pinned("custom-app"));
    assert!(tiles.resize("custom-app", StartTileSize::Large));
    assert_eq!(
        tiles.record("custom-app").unwrap().size,
        StartTileSize::Large
    );
    assert!(tiles.reorder("custom-app", 0));
    assert_eq!(tiles.tiles()[0].id.as_ref(), "custom-app");
    assert!(kernel.push_tile_update(
        "custom-app",
        LiveTileUpdate::new()
            .count(7)
            .subtitle("Updated")
            .back("Headline", "Detail"),
    ));
    let rec = tiles.record("custom-app").unwrap();
    assert_eq!(rec.count, Some(7));
    assert_eq!(rec.subtitle.as_deref(), Some("Updated"));
    assert!(tiles.unpin("custom-app"));
    assert!(!tiles.is_pinned("custom-app"));

    // ActionCenterBus push / unread_count / dismiss / clear_all
    let bus = kernel.notifications();
    bus.clear_all();
    let n1 = kernel.notify(NotificationItem::new("", "Messaging", "Hi from Alex").body("Ping"));
    let _n2 = kernel.notify(NotificationItem::new("", "Messaging", "Second text").body("Pong"));
    let _n3 = kernel.notify(NotificationItem::new("", "Outlook Mail", "Standup").body("2pm"));
    assert_eq!(bus.unread_count(Some("Messaging")), 2);
    assert!(bus.dismiss(&n1));
    assert_eq!(bus.unread_count(Some("Messaging")), 1);
    bus.clear_all();
    assert_eq!(bus.notifications().len(), 0);

    // AppLifecycle system-app uninstall guard + launch + backstack + go_home + go_back
    assert!(kernel.uninstall("settings").is_err());
    assert!(kernel.uninstall("calculator").unwrap());
    assert!(!kernel.lifecycle().is_installed("calculator"));
    assert!(kernel.install("calculator").unwrap());
    assert!(kernel.lifecycle().is_installed("calculator"));

    kernel.launch("phone", None).unwrap();
    kernel.launch("people", None).unwrap();
    assert_eq!(
        kernel.lifecycle().foreground_id().as_deref(),
        Some("people")
    );
    assert_eq!(kernel.lifecycle().backstack().len(), 2);

    assert!(kernel.go_back());
    assert_eq!(kernel.lifecycle().foreground_id().as_deref(), Some("phone"));

    kernel.go_home();
    assert_eq!(kernel.lifecycle().foreground_id(), None);
    assert!(
        kernel
            .lifecycle()
            .running()
            .iter()
            .any(|r| r.id.as_ref() == "phone")
    );
}

// ============================================================================
// 2. Headless <WpOsShell /> Integration Flow
// ============================================================================

#[component]
fn OsShellAcceptanceHarness() -> impl IntoElement {
    wp::init();
    let kernel = provide_app_kernel(AppKernel::in_memory());
    kernel.set_oobe_open(false);
    kernel.settings().update(|s| s.first_run = false);

    wp::wp_os_shell().show_hardware_strip(true)
}

#[test]
fn wp_os_shell_full_system_flow() {
    let mut app = start::<OsShellAcceptanceHarness>(440.0, 780.0);

    // Start Screen + Hardware strip
    app.wait_for("label:All apps").unwrap();

    // Volume overlay via hardware strip
    app.press("label:Volume Up").unwrap();
    app.wait_for("text:RINGER + NOTIFICATIONS").unwrap();
    app.press("label:Dismiss volume overlay").unwrap();

    // Action Center via StatusBar -> toggle Wi-Fi quick action -> open Settings
    app.press("label:System status bar").unwrap();
    app.wait_for("text:all settings").unwrap();
    app.press("text:all settings").unwrap();
    app.wait_for("text:start+theme").unwrap();

    // Back to Start via SystemNavBar Start key
    app.press("label:Start").unwrap();
    app.wait_for("label:All apps").unwrap();

    // Cortana via Search key -> evaluate math chip -> close
    app.press("label:Search").unwrap();
    app.wait_for("text:cortana").unwrap();
    app.press("text:42 * 3").unwrap();
    app.wait_for("text:= 126").unwrap();
    app.press("label:Close Cortana").unwrap();

    // IncomingCallBanner via hardware strip -> Answer -> PhoneCallScreen -> End Call
    app.press("label:Simulate Incoming Call").unwrap();
    app.wait_for("text:Alex Morgan").unwrap();
    app.press("role:button[answer]").unwrap();
    app.wait_for("role:button[end call]").unwrap();
    app.press("role:button[end call]").unwrap();
    app.wait_for_gone("role:button[end call]", Duration::from_millis(500))
        .unwrap();

    // Lock Screen -> Unlock
    app.press("label:Lock Screen").unwrap();
    app.wait_for("label:Unlock").unwrap();
    app.press("label:Unlock").unwrap();
    app.wait_for("label:All apps").unwrap();
}

// ============================================================================
// 3. Headless Acceptance Coverage for All 21 Built-in System Apps
// ============================================================================

#[component]
fn All21AppsHarness() -> impl IntoElement {
    wp::init();
    let kernel = provide_app_kernel(AppKernel::in_memory());
    kernel.set_oobe_open(false);
    let current = signal(SharedString::from("settings"));

    let app_ids = [
        "settings",
        "people",
        "phone",
        "messaging",
        "outlook",
        "calendar",
        "music",
        "radio",
        "photos",
        "camera",
        "alarms",
        "store",
        "games",
        "files",
        "storage",
        "battery",
        "calculator",
        "weather",
        "maps",
        "ie",
        "office",
    ];

    view()
        .size_full()
        .flex_col()
        .bg(move || tokens::background())
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap(px(2.0))
                .p(px(4.0))
                .bg(move || tokens::chrome())
                .children(app_ids.into_iter().map(move |id| {
                    wp::button(format!("app-{id}")).on_press(move || current.set(id.into()))
                })),
        )
        .child(
            view()
                .flex_1()
                .min_h(px(0.0))
                .child(dynamic(move || match current.get().as_ref() {
                    "settings" => wp::settings_app().into_element(),
                    "people" => wp::people_app().into_element(),
                    "phone" => wp::phone_app().into_element(),
                    "messaging" => wp::messaging_app().into_element(),
                    "outlook" => wp::outlook_mail_app().into_element(),
                    "calendar" => wp::calendar_app().into_element(),
                    "music" => wp::music_video_app().into_element(),
                    "radio" => wp::fm_radio_app().into_element(),
                    "photos" => wp::photos_app().into_element(),
                    "camera" => wp::camera_app().into_element(),
                    "alarms" => wp::alarms_app().into_element(),
                    "store" => wp::store_app().into_element(),
                    "games" => wp::games_app().into_element(),
                    "files" => wp::files_app().into_element(),
                    "storage" => wp::storage_sense_app().into_element(),
                    "battery" => wp::battery_saver_app().into_element(),
                    "calculator" => wp::calculator_app().into_element(),
                    "weather" => wp::weather_app().into_element(),
                    "maps" => wp::maps_app().into_element(),
                    "ie" => wp::browser_app().into_element(),
                    "office" => wp::office_app().into_element(),
                    _ => view().into_element(),
                })),
        )
}

#[test]
fn all_21_builtin_system_apps_render_and_exercise_interactively() {
    let mut app = start::<All21AppsHarness>(560.0, 820.0);

    // 1. SettingsApp
    app.wait_for("text:SETTINGS").unwrap();
    app.press("text:start+theme").unwrap();
    app.wait_for("text:Accent color").unwrap();

    // 2. PeopleApp
    app.press("role:button[app-people]").unwrap();
    app.wait_for("text:people").unwrap();

    // 3. PhoneApp
    app.press("role:button[app-phone]").unwrap();
    app.wait_for("text:PHONE").unwrap();
    app.press("text:keypad").unwrap();
    app.wait_for("label:2 ABC").unwrap();

    // 4. MessagingApp
    app.press("role:button[app-messaging]").unwrap();
    app.wait_for("text:MESSAGING").unwrap();

    // 5. OutlookMailApp
    app.press("role:button[app-outlook]").unwrap();
    app.wait_for("text:OUTLOOK MAIL").unwrap();

    // 6. CalendarApp
    app.press("role:button[app-calendar]").unwrap();
    app.wait_for("text:CALENDAR").unwrap();

    // 7. MusicVideoApp
    app.press("role:button[app-music]").unwrap();
    app.wait_for("text:music+video").unwrap();

    // 8. FmRadioApp
    app.press("role:button[app-radio]").unwrap();
    app.wait_for("text:FM RADIO").unwrap();
    app.wait_for("text:MHz").unwrap();

    // 9. PhotosApp
    app.press("role:button[app-photos]").unwrap();
    app.wait_for("text:photos").unwrap();

    // 10. CameraApp
    app.press("role:button[app-camera]").unwrap();
    app.wait_for("text:LUMIA CAMERA").unwrap();
    app.press("label:Capture photo").unwrap();

    // 11. AlarmsApp
    app.press("role:button[app-alarms]").unwrap();
    app.wait_for("text:ALARMS").unwrap();
    app.press("text:stopwatch").unwrap();

    // 12. StoreApp
    app.press("role:button[app-store]").unwrap();
    app.wait_for("text:store").unwrap();

    // 13. GamesApp
    app.press("role:button[app-games]").unwrap();
    app.wait_for("text:XBOX LIVE").unwrap();

    // 14. FilesApp
    app.press("role:button[app-files]").unwrap();
    app.wait_for("text:FILES").unwrap();
    app.wait_for("text:phone storage").unwrap();

    // 15. StorageSenseApp
    app.press("role:button[app-storage]").unwrap();
    app.wait_for("text:STORAGE SENSE").unwrap();
    app.wait_for("text:CATEGORY BREAKDOWN (KB)").unwrap();

    // 16. BatterySaverApp
    app.press("role:button[app-battery]").unwrap();
    app.wait_for("text:BATTERY SAVER").unwrap();
    app.wait_for("text:USAGE BY APP").unwrap();

    // 17. CalculatorApp
    app.press("role:button[app-calculator]").unwrap();
    app.wait_for("text:CALCULATOR").unwrap();
    app.press("role:button[7]").unwrap();
    app.press("role:button[×]").unwrap();
    app.press("role:button[6]").unwrap();
    app.press("role:button[=]").unwrap();
    app.wait_for("text:42").unwrap();

    // 18. WeatherApp
    app.press("role:button[app-weather]").unwrap();
    app.wait_for("text:MSN WEATHER").unwrap();
    app.wait_for("text:7-DAY FORECAST").unwrap();

    // 19. MapsApp
    app.press("role:button[app-maps]").unwrap();
    app.wait_for("text:MAPS").unwrap();

    // 20. BrowserApp
    app.press("role:button[app-ie]").unwrap();
    app.wait_for("label:Address bar").unwrap();

    // 21. OfficeApp
    app.press("role:button[app-office]").unwrap();
    app.wait_for("text:onenote").unwrap();
    app.press("text:onenote").unwrap();
    app.wait_for("label:Ink canvas").unwrap();
}
