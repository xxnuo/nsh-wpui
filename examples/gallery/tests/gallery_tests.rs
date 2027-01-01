//! Headless smoke, navigation, and mouse-drag interaction tests for the
//! default pure-Rust `NSH-WPUI Gallery` (`examples/gallery`).

use std::time::Duration;

use nsh_core::{Size as Viewport, geometry::point, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::{DragOptions, Headless};
use nsh_wpui_gallery::Gallery;

fn start_gallery() -> Headless {
    let config = EngineConfig {
        viewport: Viewport::new(px(420.0), px(820.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(
            nsh_core::element::Root::of::<Gallery>()
                .translations(nsh_wpui_gallery::gallery_translations()),
        )
    };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

#[test]
fn gallery_home_mouse_drag_scroll_and_categories() {
    let mut app = start_gallery();

    // 1. Clean Windows Phone Component Showcase Home (no fake status bar, no OS simulator hero banner)
    app.wait_for("text:gallery").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();
    app.wait_for("text:typography & icons").unwrap();
    app.wait_for("text:toggles & pickers").unwrap();
    assert!(
        !app.shows("text:10:24"),
        "Showcase app must not render a permanent fake OS status bar"
    );
    assert!(
        !app.shows("text:WP Full System"),
        "Home screen must focus on component catalog instead of OS simulator banner"
    );
    assert!(
        !app.shows("role:button[shell & overlays]"),
        "lower categories should initially be below the 420x820 fold"
    );

    // 2. Mouse drag upward scrolls Home Directory down without clicking the dragged row
    app.drag(
        "role:button[toggles & pickers]",
        point(px(0.0), px(-450.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    assert!(
        !app.shows("text:toggle switches"),
        "mouse drag scrolling should not trigger press on the dragged category row"
    );
    assert!(
        !app.shows("text:COMPONENT CATALOG"),
        "top header should scroll off the top of the viewport after dragging upward"
    );
    app.wait_for("text:contract pickers").unwrap();

    // 3. Open `dialogs & progress` (now in view after scroll) and confirm MessageBox
    app.press("role:button[dialogs & progress]").unwrap();
    app.wait_for("text:MessageBox & Dialog").unwrap();
    app.press("role:button[open MessageBox]").unwrap();
    app.wait_for("text:delete draft?").unwrap();
    app.press("role:button[delete]").unwrap();
    app.wait_for("text:Dialog result: Confirmed delete")
        .unwrap();
    app.press("role:button[Dismiss notification]").unwrap();
    app.wait_for_gone("text:Draft deleted", Duration::from_millis(600))
        .unwrap();
    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 4. Open `toggles & pickers`, test horizontal mouse-drag on ToggleSwitch
    app.press("role:button[toggles & pickers]").unwrap();
    app.wait_for("text:toggle switches").unwrap();
    app.wait_for("text:Wi-Fi: On · Bluetooth: Off").unwrap();

    // Drag Wi-Fi switch left (off) with mouse
    app.drag(
        "role:switch[Wi-Fi networking]",
        point(px(-48.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:Wi-Fi: Off · Bluetooth: Off").unwrap();

    // Return cleanly via Back to Gallery
    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 5. Mouse-drag down to `contract pickers` and verify RingtoneChooser opens
    app.drag(
        "role:button[toggles & pickers]",
        point(px(0.0), px(-450.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[contract pickers]").unwrap();
    app.wait_for("text:9 WP contract pickers").unwrap();
    app.press("role:button[RingtoneChooser]").unwrap();
    app.wait_for("text:choose ringtone").unwrap();
}

#[test]
fn gallery_panorama_mode_mouse_drag_and_exit() {
    let mut app = start_gallery();
    app.wait_for("text:navigation & bars").unwrap();

    // Launch Panorama Hub demo from `navigation & bars` (zero fake chrome)
    app.press("role:button[navigation & bars]").unwrap();
    app.wait_for("text:ApplicationBar (live bottom bar)").unwrap();
    app.press("role:button[launch Panorama demo]").unwrap();
    app.wait_for("text:panorama").unwrap();
    app.wait_for("text:what's new").unwrap();
    assert!(
        !app.shows("text:10:24"),
        "Panorama showcase must not glue a fake status bar onto the screen"
    );

    // Mouse-drag left to swipe to next section ("recent")
    app.drag(
        "text:what's new",
        point(px(-220.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.wait_for("text:Outlook Mail").unwrap();

    // Swipe right back to "whats new" and return to Gallery
    app.drag(
        "text:recent",
        point(px(220.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[back to gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();
}

#[test]
fn gallery_os_mode_fullscreen_and_clean_exit() {
    let mut app = start_gallery();
    app.wait_for("text:toggles & pickers").unwrap();

    // Scroll Home down to `shell & overlays` and launch the optional WpOsShell preview on demand
    app.drag(
        "role:button[toggles & pickers]",
        point(px(0.0), px(-560.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[shell & overlays]").unwrap();
    app.wait_for("text:shell curtains").unwrap();
    app.drag(
        "text:shell curtains",
        point(px(0.0), px(-420.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[preview WpOsShell]").unwrap();
    app.wait_for("role:button[Exit to Gallery]").unwrap();
    app.wait_for("text:Phone").unwrap();

    // Mouse-drag Start Screen left to swipe into the A-Z AppList
    app.drag(
        "text:Weather",
        point(px(-240.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(120)).unwrap();

    // Launch Alarms from AppList inside OS
    app.press("text:Alarms >> nth=0").unwrap();
    app.wait_for("text:ALARMS").unwrap();

    // Exit cleanly back to Gallery Home Directory via hardware strip button
    app.press("role:button[Exit to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();
}

#[test]
fn gallery_wp_toolkit_and_winrt_controls() {
    let mut app = start_gallery();
    app.wait_for("text:gallery").unwrap();

    // Drag Home Directory down to reveal category 11 (`wp toolkit & winrt`)
    app.drag(
        "role:button[toggles & pickers]",
        point(px(0.0), px(-560.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[wp toolkit & winrt]").unwrap();
    app.wait_for("text:phonetextbox (wptoolkit)").unwrap();

    // Drag page down to ExpanderView & LongListMultiSelector
    app.drag(
        "text:phonetextbox (wptoolkit)",
        point(px(0.0), px(-500.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();

    // Expand Outlook-style ExpanderView
    app.press("role:button[Windows Phone SDK Thread]").unwrap();
    app.wait_for("text:Alex: All WPToolkit controls ported to Rust + TSX.")
        .unwrap();

    // Tap left edge of a row in LongListMultiSelector to enter multi-select mode
    app.drag(
        "role:button[Windows Phone SDK Thread]",
        point(px(0.0), px(-360.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.wait_for("text:Selection mode: OFF · Selected: 0").unwrap();
    app.press("role:button[Select Alex Morgan]").unwrap();
    app.wait_for("text:Selection mode: ON · Selected: 1").unwrap();

    // Drag further down to Coding4Fun RoundToggleButton & AboutPrompt
    app.drag(
        "text:longlistmultiselector (wptoolkit)",
        point(px(0.0), px(-650.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[pin]").unwrap();
    app.wait_for("text:Pin: On · Mute: Off · Shuffle: On · Repeat: Off")
        .unwrap();

    app.drag(
        "text:commandbar, appbartogglebutton & roundbuttons",
        point(px(0.0), px(-520.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[AboutPrompt]").unwrap();
    app.wait_for("text:version 1.0 · Metro UI + WPToolkit").unwrap();
    app.press("role:button[ok]").unwrap();

    // Drag down to LoopingSelector, ColorHexagonPicker & MetroFlow
    app.drag(
        "text:flyouts, timespanpicker & coding4fun prompts",
        point(px(0.0), px(-620.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.wait_for("text:Mon, Wed, Fri").unwrap();

    app.drag(
        "text:loopingselector & recurringdayspicker (wptoolkit)",
        point(px(0.0), px(-640.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.wait_for("text:MetroFlow active index: 0").unwrap();
    app.press("role:button[Zune HD]").unwrap();
    app.wait_for("text:MetroFlow active index: 1").unwrap();
}

#[test]
fn gallery_new_wptoolkit_maps_cimbalino_and_coding4fun_controls() {
    let mut app = start_gallery();
    app.wait_for("text:gallery").unwrap();

    // Open category 11 (`wp toolkit & winrt`)
    app.drag(
        "role:button[toggles & pickers]",
        point(px(0.0), px(-560.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[wp toolkit & winrt]").unwrap();
    app.wait_for("text:phonetextbox (wptoolkit)").unwrap();

    // Calibrated HubTile sizes (Large preset) + ExpanderView NonExpandableHeader
    app.wait_for("text:Weather · Seattle").unwrap();

    // Switch LongListMultiSelector to Grid mode
    app.press("role:button[Switch to Grid mode]").unwrap();
    app.wait_for("text:Switch to List mode").unwrap();

    // Open and confirm CustomMessageBox
    app.press("role:button[CustomMessageBox]").unwrap();
    app.wait_for("text:download offline map?").unwrap();
    app.press("role:button[download]").unwrap();
    app.wait_for("text:CustomBox: LeftButton (checked: yes)")
        .unwrap();

    // Verify HeaderedContentControl, HeaderedItemsControl & GestureListener
    app.wait_for("text:HeaderedContentControl").unwrap();
    app.wait_for("text:HeaderedItemsControl").unwrap();
    app.wait_for("text:Cimbalino.Phone.Toolkit.Controls").unwrap();

    // Verify Cimbalino PropertyGrid & Maps Pushpin
    app.press("role:button[Space Needle]").unwrap();
    app.wait_for("text:Tapped: Space Needle").unwrap();

    // Verify Coding4Fun ChatBubble, ImageTile, OpacityToggleButton & RectangularButton
    app.wait_for("text:Matches ChatBubble.xaml pixel for pixel.")
        .unwrap();
    app.press("role:button[People Hub]").unwrap();
    app.press("role:button[favorite]").unwrap();
    app.press("role:button[pin tile]").unwrap();
    app.wait_for("text:ImageTile taps: 1 · Fav: Off · Rect clicks: 1")
        .unwrap();

    // Verify Coding4Fun MessagePrompt, ToastPrompt, LockScreenPreview & WpDateTimeText
    app.press("role:button[message prompt]").unwrap();
    app.wait_for("text:message prompt >> nth=1").unwrap();
    app.press("role:button[Complete]").unwrap();
    app.wait_for("text:Message: Completed · Password: none · Toast: idle")
        .unwrap();

    app.press("role:button[toast prompt]").unwrap();
    app.wait_for("text:ToastPrompt banner ready — tap to dismiss.")
        .unwrap();
    app.press("role:button[Dismiss toast]").unwrap();
    app.wait_for("text:Message: Completed · Password: none · Toast: Dismissed")
        .unwrap();

    app.wait_for("text:WP Toolkit Ship").unwrap();
    app.wait_for("text:WpDateTimeText formats:").unwrap();
}

#[test]
fn gallery_native_i18n_switch_en_zh_and_demo() {
    let mut app = start_gallery();

    app.wait_for("text:gallery").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();
    app.wait_for("text:i18n & localization").unwrap();

    // Switch Home to Simplified Chinese via native NSH set_locale
    app.press("id:lang-toggle").unwrap();
    app.wait_for("text:组件画廊").unwrap();
    app.wait_for("text:组件目录").unwrap();
    app.wait_for("text:国际化与本地化").unwrap();
    app.wait_for("text:排版与图标").unwrap();

    // Open the dedicated native i18n showcase in Chinese
    app.press("role:button[国际化与本地化]").unwrap();
    app.wait_for("text:原生 NSH 语言切换与环境信息").unwrap();
    app.wait_for("text:t!() 参数插值与运行时动态语言包").unwrap();
    app.wait_for("text:刚刚").unwrap();
    app.wait_for("text:周一、周三、周五").unwrap();
    app.wait_for("text:查看更多").unwrap();

    // Hot-load Japanese pack at runtime via add_translations()
    app.press("role:button[热加载日语语言包 (ja)]").unwrap();
    app.wait_for("text:日语实时插值预览：こんにちは、Alex Morganさん！NSH-WPUIへようこそ。")
        .unwrap();

    // Switch back to English in-place and confirm native Windows Phone controls revert reactively
    app.press("role:button[English (en-US)]").unwrap();
    app.wait_for("text:i18n & localization").unwrap();
    app.wait_for("text:just now").unwrap();
    app.wait_for("text:Mon, Wed, Fri").unwrap();
    app.wait_for("text:SEE MORE").unwrap();
}

#[test]
fn gallery_high_contrast_and_wp_era_controls() {
    let mut app = start_gallery();
    app.wait_for("text:HC: off").unwrap();
    app.wait_for("role:button[WP7]").unwrap();
    app.wait_for("role:button[WP8]").unwrap();
    app.wait_for("role:button[WP8.1]").unwrap();

    // Toggle High Contrast ON and back OFF
    app.press("id:high-contrast-toggle").unwrap();
    app.wait_for("text:HC: on").unwrap();
    app.wait_for("text:High Contrast: ON").unwrap();
    app.press("role:button[Dismiss notification]").unwrap();
    app.wait_for_gone("text:High Contrast: ON", Duration::from_millis(600))
        .unwrap();

    app.press("id:high-contrast-toggle").unwrap();
    app.wait_for("text:HC: off").unwrap();
    app.wait_for("text:High Contrast: OFF").unwrap();
    app.press("role:button[Dismiss notification]").unwrap();
    app.wait_for_gone("text:High Contrast: OFF", Duration::from_millis(600))
        .unwrap();

    // Switch WP Era presets across WP7 -> WP8 -> WP8.1
    app.press("role:button[WP7]").unwrap();
    app.wait_for("text:WP Era: WP7").unwrap();
    app.press("role:button[Dismiss notification]").unwrap();
    app.wait_for_gone("text:WP Era: WP7", Duration::from_millis(600))
        .unwrap();

    app.press("role:button[WP8]").unwrap();
    app.wait_for("text:WP Era: WP8").unwrap();
    app.press("role:button[Dismiss notification]").unwrap();
    app.wait_for_gone("text:WP Era: WP8", Duration::from_millis(600))
        .unwrap();

    app.press("role:button[WP8.1]").unwrap();
    app.wait_for("text:WP Era: WP8.1").unwrap();
}

#[test]
fn gallery_new_metro_controls_across_categories() {
    let mut app = start_gallery();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 1. buttons & actions: RepeatButton, SplitButton, DropDownButton
    app.press("role:button[buttons & actions]").unwrap();
    app.wait_for("text:RepeatButton, SplitButton & DropDownButton")
        .unwrap();
    app.wait_for("text:Repeat counter: 0").unwrap();
    app.drag_and_hold(
        "role:button[+1 (hold)]",
        point(px(0.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:Repeat counter: 1").unwrap();
    app.drop_held().unwrap();
    app.press("role:button[Save]").unwrap();
    app.wait_for("text:Split: Primary Save clicked · Sort: Name (A–Z)")
        .unwrap();
    app.press("role:button[Dismiss notification]").unwrap();
    app.wait_for_gone("text:Saved document", Duration::from_millis(600))
        .unwrap();
    app.press("role:button[Sort by]").unwrap();
    app.wait_for("text:Date modified").unwrap();
    app.press("label:Date modified").unwrap();
    app.wait_for("text:Split: Primary Save clicked · Sort: Date modified")
        .unwrap();
    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 2. inputs & keyboards: SearchBox
    app.press("role:button[inputs & keyboards]").unwrap();
    app.wait_for("text:SearchBox").unwrap();
    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 3. toggles & pickers: RangeSlider, TimeZonePicker, CalendarDatePicker
    app.press("role:button[toggles & pickers]").unwrap();
    app.wait_for("text:RangeSlider, TimeZonePicker & CalendarDatePicker")
        .unwrap();
    app.wait_for("text:Selected range: $100 – $350").unwrap();
    app.wait_for("text:Active zone: Asia/Shanghai").unwrap();
    app.wait_for("text:Picked date: 2026-04-17").unwrap();
    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 4. tiles, lists & data: Large/transparent/cycle Tile, VariableSizedWrapGrid, LiveFolder
    app.press("role:button[tiles, lists & data]").unwrap();
    app.wait_for("text:WP8.1 Large, transparent & cycling tiles")
        .unwrap();
    app.wait_for("text:Weather · Large Cycle").unwrap();
    app.wait_for("text:VariableSizedWrapGrid").unwrap();
    app.wait_for("text:4×1 Banner Row").unwrap();
    app.wait_for("text:LiveFolder (WP8.1)").unwrap();
    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 5. navigation & bars: PipsPager, ParallaxView, SnapView
    app.press("role:button[navigation & bars]").unwrap();
    app.wait_for("text:PipsPager").unwrap();
    app.wait_for("text:Slide 1 / 7").unwrap();
    app.press("role:button[Next page]").unwrap();
    app.wait_for("text:Slide 2 / 7").unwrap();
    app.wait_for("text:ParallaxView").unwrap();
    app.press("role:button[scroll +60]").unwrap();
    app.wait_for("text:Offset: 60pt").unwrap();
    app.wait_for("text:SnapView (Win8 split container)").unwrap();
    app.press("role:button[Split50]").unwrap();
    app.wait_for("text:Mode: Split50").unwrap();
    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 6. media, maps & charts: SuperImage & ImageCropper
    app.drag(
        "role:button[toggles & pickers]",
        point(px(0.0), px(-450.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[media, maps & charts]").unwrap();
    app.wait_for("text:SuperImage & ImageCropper").unwrap();
    app.wait_for("text:Lumia PureView").unwrap();
    app.press("role:button[Crop]").unwrap();
    app.wait_for("text:Crop confirmed").unwrap();
}

#[test]
fn gallery_new_overlays_and_winrt_flyouts_open_close_cleanly() {
    let mut app = start_gallery();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 1. Open dialogs & progress -> test ContentDialog, MenuFlyout, TeachingTip open & close
    app.press("role:button[dialogs & progress]").unwrap();
    app.wait_for("text:ContentDialog, Flyouts & TeachingTip")
        .unwrap();

    // ContentDialog open -> confirm -> closes cleanly and underlying page remains interactive
    app.press("role:button[ContentDialog]").unwrap();
    app.wait(Duration::from_millis(380)).unwrap();
    app.wait_for("text:Install Lumia update?").unwrap();
    app.press("role:button[Install]").unwrap();
    app.wait(Duration::from_millis(320)).unwrap();
    app.wait_for("text:WinRT result: ContentDialog: Primary")
        .unwrap();
    app.wait_for_gone("text:Install Lumia update?", Duration::from_millis(400))
        .unwrap();

    // MenuFlyout open -> click item -> auto-closes cleanly
    app.press("role:button[MenuFlyout]").unwrap();
    app.wait(Duration::from_millis(240)).unwrap();
    app.wait_for("text:Rename tile").unwrap();
    app.press("label:Rename tile").unwrap();
    app.wait(Duration::from_millis(240)).unwrap();
    app.wait_for("text:WinRT result: MenuFlyout: Rename")
        .unwrap();
    app.wait_for_gone("text:Rename tile", Duration::from_millis(400))
        .unwrap();

    // TeachingTip open -> close -> page remains clickable
    app.press("role:button[TeachingTip]").unwrap();
    app.wait(Duration::from_millis(240)).unwrap();
    app.wait_for("text:Pin Live Tiles").unwrap();
    app.press("role:button[Got it]").unwrap();
    app.wait(Duration::from_millis(240)).unwrap();
    app.wait_for("text:WinRT result: TeachingTip dismissed")
        .unwrap();
    app.wait_for_gone("text:Pin Live Tiles", Duration::from_millis(400))
        .unwrap();

    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 2. Navigate to shell & overlays -> test CharmsBar, GlanceScreen, SplashScreen
    app.drag(
        "role:button[toggles & pickers]",
        point(px(0.0), px(-560.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[shell & overlays]").unwrap();
    app.wait_for("text:CharmsBar, GlanceScreen & SplashScreen")
        .unwrap();

    // CharmsBar open -> click Start charm -> closes without blocking page
    app.press("role:button[CharmsBar]").unwrap();
    app.wait(Duration::from_millis(240)).unwrap();
    app.wait_for("role:button[Start]").unwrap();
    app.press("role:button[Start]").unwrap();
    app.wait(Duration::from_millis(240)).unwrap();
    app.wait_for("text:Last overlay event: CharmsBar: Start")
        .unwrap();
    app.wait_for_gone("role:button[Start]", Duration::from_millis(400))
        .unwrap();

    // GlanceScreen: switch night color to Red -> open -> tap to wake -> closes cleanly
    app.press("role:button[Red]").unwrap();
    app.press("role:button[GlanceScreen]").unwrap();
    app.wait(Duration::from_millis(240)).unwrap();
    app.wait_for("role:button[Glance screen — tap to wake]")
        .unwrap();
    app.press("role:button[Glance screen — tap to wake]")
        .unwrap();
    app.wait(Duration::from_millis(240)).unwrap();
    app.wait_for("text:Last overlay event: GlanceScreen woke")
        .unwrap();
    app.wait_for_gone(
        "role:button[Glance screen — tap to wake]",
        Duration::from_millis(400),
    )
    .unwrap();

    // SplashScreen: open -> tap to dismiss -> closes cleanly
    app.press("role:button[SplashScreen]").unwrap();
    app.wait(Duration::from_millis(240)).unwrap();
    app.wait_for("label:Splash screen — tap to continue")
        .unwrap();
    app.press("label:Splash screen — tap to continue").unwrap();
    app.wait(Duration::from_millis(320)).unwrap();
    app.wait_for("text:Last overlay event: SplashScreen dismissed")
        .unwrap();
    app.wait_for_gone(
        "label:Splash screen — tap to continue",
        Duration::from_millis(400),
    )
    .unwrap();

    // Confirm underlying page is completely unblocked after all overlays closed
    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();
}

#[test]
fn gallery_new_gadgets_ringtones_and_experience_controls() {
    let mut app = start_gallery();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 1. inputs & keyboards: 8 classic synthesized ringtones
    app.press("role:button[inputs & keyboards]").unwrap();
    app.wait_for("text:classic synthesized ringtones (8)")
        .unwrap();
    app.wait_for("role:button[Nokia Tune]").unwrap();
    app.wait_for("role:button[Alarm Classic]").unwrap();
    app.press("role:button[Nokia Tune]").unwrap();
    app.wait_for("text:Last ringtone: Nokia Tune").unwrap();
    app.press("role:button[Lumia Calling]").unwrap();
    app.wait_for("text:Last ringtone: Lumia Calling").unwrap();
    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 2. toggles & pickers: CompassDial & RulerPicker
    app.press("role:button[toggles & pickers]").unwrap();
    app.wait_for("text:CompassDial & RulerPicker").unwrap();
    app.wait_for("text:Heading: 45°").unwrap();
    app.wait_for("text:Tuned frequency: 98.5 MHz").unwrap();
    app.press("role:button[Increase]").unwrap();
    app.wait_for("text:Tuned frequency: 98.6 MHz").unwrap();
    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 3. dialogs & progress: BatteryGauge presets
    app.press("role:button[dialogs & progress]").unwrap();
    app.wait_for("text:BatteryGauge (WP8.1 Battery Saver)")
        .unwrap();
    app.wait_for("text:82%").unwrap();
    app.press("role:button[Low (14%)]").unwrap();
    app.wait_for("text:14%").unwrap();
    app.wait_for("text:low battery").unwrap();
    app.press("role:button[Charging (64%)]").unwrap();
    app.wait_for("text:64%").unwrap();
    app.wait_for("text:charging").unwrap();
    app.press("role:button[Battery Saver (28%)]").unwrap();
    app.wait_for("text:28%").unwrap();
    app.wait_for("text:battery saver").unwrap();
    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 4. media, maps & charts: VoiceRecorderHud, AudioWaveform, BarcodeScannerViewfinder,
    //    SegmentedBar, Sparkline, RangeIndicatorBar
    app.drag(
        "role:button[toggles & pickers]",
        point(px(0.0), px(-450.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[media, maps & charts]").unwrap();

    // Tab 1: media & ink -> VoiceRecorderHud & standalone AudioWaveform
    app.wait_for("text:VoiceRecorderHud & AudioWaveform")
        .unwrap();
    app.wait_for("text:Recorder state: Idle").unwrap();
    app.press("role:button[Record] >> nth=0").unwrap();
    app.wait_for("text:Recorder state: Recording").unwrap();
    app.wait_for("text:REC").unwrap();
    app.press("role:button[Playback]").unwrap();
    app.wait_for("text:Recorder state: Playback").unwrap();
    app.press("role:button[Stop]").unwrap();
    app.wait_for("text:Recorder state: Idle").unwrap();
    app.wait_for("text:Progress: 62%").unwrap();
    app.press("role:button[+20%]").unwrap();
    app.wait_for("text:Progress: 82%").unwrap();

    // Tab 2: map & camera -> BarcodeScannerViewfinder
    app.press("text:map & camera").unwrap();
    app.wait(Duration::from_millis(120)).unwrap();
    app.wait_for("text:BarcodeScannerViewfinder (Bing Vision)")
        .unwrap();
    app.wait_for("text:Scanner: Scanning · Torch: OFF").unwrap();
    app.press("role:button[Toggle flashlight]").unwrap();
    app.wait_for("text:Scanner: Scanning · Torch: ON").unwrap();
    app.press("role:button[Simulate Detect]").unwrap();
    app.wait(Duration::from_millis(260)).unwrap();
    app.wait_for("text:https://windowsphone.example/lumia930")
        .unwrap();
    app.press("role:button[rescan]").unwrap();
    app.wait(Duration::from_millis(260)).unwrap();
    app.wait_for("text:Scanner: Rescan · Torch: ON").unwrap();

    // Tab 3: charts -> SegmentedBar, Sparkline, RangeIndicatorBar
    app.press("text:charts").unwrap();
    app.wait(Duration::from_millis(120)).unwrap();
    app.wait_for("text:SegmentedBar (Storage Sense)").unwrap();
    app.wait_for("text:19.4 GB / 32.0 GB").unwrap();
    app.wait_for("text:Sparkline (inline trends)").unwrap();
    app.wait_for("text:MSFT · +2.4%").unwrap();
    app.wait_for("text:NOK · -1.8%").unwrap();
    app.wait_for("text:USD/EUR · 0.0%").unwrap();
    app.wait_for("text:RangeIndicatorBar (Weather highs/lows)")
        .unwrap();
    app.wait_for("text:14°").unwrap();
    app.wait_for("text:27°").unwrap();

    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // 5. wp toolkit & winrt: TypingIndicator next to ChatBubble
    app.drag(
        "role:button[toggles & pickers]",
        point(px(0.0), px(-560.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[wp toolkit & winrt]").unwrap();
    app.wait_for("text:Alex is typing...").unwrap();
    app.press("role:button[Typing: ON]").unwrap();
    app.wait_for("role:button[Typing: OFF]").unwrap();
}

#[test]
fn gallery_alarm_curtain_and_reset_gear_overlays_open_close_cleanly() {
    let mut app = start_gallery();
    app.wait_for("text:COMPONENT CATALOG").unwrap();

    // Navigate to `shell & overlays`
    app.drag(
        "role:button[toggles & pickers]",
        point(px(0.0), px(-560.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[shell & overlays]").unwrap();
    app.wait_for("text:AlarmRingCurtain & ResetGearOverlay")
        .unwrap();

    // 1. Open AlarmRingCurtain -> cycle snooze 10 -> 15 -> Snooze -> closes cleanly
    app.press("role:button[AlarmRingCurtain]").unwrap();
    app.wait(Duration::from_millis(380)).unwrap();
    app.wait_for("text:07:00").unwrap();
    app.wait_for("text:Morning standup").unwrap();
    app.wait_for("text:snooze for 10 minutes").unwrap();
    app.press("role:button[Next snooze duration]").unwrap();
    app.wait_for("text:snooze for 15 minutes").unwrap();
    app.press("role:button[snooze]").unwrap();
    app.wait(Duration::from_millis(320)).unwrap();
    app.wait_for("text:Last alarm action: Snoozed 15m").unwrap();
    app.wait_for_gone("text:Morning standup", Duration::from_millis(400))
        .unwrap();

    // Reopen AlarmRingCurtain -> Dismiss -> closes cleanly
    app.press("role:button[AlarmRingCurtain]").unwrap();
    app.wait(Duration::from_millis(380)).unwrap();
    app.wait_for("text:Morning standup").unwrap();
    app.press("role:button[dismiss]").unwrap();
    app.wait(Duration::from_millis(320)).unwrap();
    app.wait_for("text:Last alarm action: Dismissed").unwrap();
    app.wait_for_gone("text:Morning standup", Duration::from_millis(400))
        .unwrap();

    // 2. Open ResetGearOverlay (default Spinning + 68%) -> tap to dismiss
    app.press("role:button[ResetGearOverlay]").unwrap();
    app.wait(Duration::from_millis(280)).unwrap();
    app.wait_for("text:Installing update").unwrap();
    app.wait_for("role:progressbar[68%]").unwrap();
    app.press("label:System update in progress").unwrap();
    app.wait(Duration::from_millis(320)).unwrap();
    app.wait_for_gone("text:Installing update", Duration::from_millis(400))
        .unwrap();

    // Switch to Completed -> reopen -> verify 100% -> dismiss
    app.press("role:button[Completed]").unwrap();
    app.press("role:button[ResetGearOverlay]").unwrap();
    app.wait(Duration::from_millis(280)).unwrap();
    app.wait_for("label:System update completed").unwrap();
    app.wait_for("role:progressbar[100%]").unwrap();
    app.press("label:System update completed").unwrap();
    app.wait(Duration::from_millis(320)).unwrap();
    app.wait_for_gone("text:Installing update", Duration::from_millis(400))
        .unwrap();

    // Switch to Error -> reopen -> verify 42% -> dismiss
    app.press("role:button[Error]").unwrap();
    app.press("role:button[ResetGearOverlay]").unwrap();
    app.wait(Duration::from_millis(280)).unwrap();
    app.wait_for("label:System update failed").unwrap();
    app.wait_for("role:progressbar[42%]").unwrap();
    app.press("label:System update failed").unwrap();
    app.wait(Duration::from_millis(320)).unwrap();
    app.wait_for_gone("text:Installing update", Duration::from_millis(400))
        .unwrap();

    // Underlying page remains fully interactive
    app.press("role:button[Back to Gallery]").unwrap();
    app.wait_for("text:COMPONENT CATALOG").unwrap();
}
