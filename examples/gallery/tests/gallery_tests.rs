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
    app.wait_for("text:whats new").unwrap();
    assert!(
        !app.shows("text:10:24"),
        "Panorama showcase must not glue a fake status bar onto the screen"
    );

    // Mouse-drag left to swipe to next section ("recent")
    app.drag(
        "text:whats new",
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
    app.wait_for("text:PhoneTextBox (WPToolkit)").unwrap();

    // Drag page down to ExpanderView & LongListMultiSelector
    app.drag(
        "text:PhoneTextBox (WPToolkit)",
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
        "text:LongListMultiSelector (WPToolkit)",
        point(px(0.0), px(-650.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[pin]").unwrap();
    app.wait_for("text:Pin: On · Mute: Off · Shuffle: On · Repeat: Off")
        .unwrap();

    app.drag(
        "text:CommandBar, AppBarToggleButton & RoundButtons",
        point(px(0.0), px(-520.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[AboutPrompt]").unwrap();
    app.wait_for("text:version 1.0 · Metro & Modern UI + WPToolkit").unwrap();
    app.press("role:button[ok]").unwrap();

    // Drag down to LoopingSelector, ColorHexagonPicker & MetroFlow
    app.drag(
        "text:Flyouts, TimeSpanPicker & Coding4Fun Prompts",
        point(px(0.0), px(-620.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(80)).unwrap();
    app.wait_for("text:Mon, Wed, Fri").unwrap();

    app.drag(
        "text:LoopingSelector & RecurringDaysPicker (WPToolkit)",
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
    app.wait_for("text:PhoneTextBox (WPToolkit)").unwrap();

    // Calibrated HubTile sizes (Large preset) + ExpanderView NonExpandableHeader
    app.wait_for("text:Weather · Seattle").unwrap();

    // Switch LongListMultiSelector to Grid mode
    app.press("role:button[Switch to Grid mode]").unwrap();
    app.wait_for("text:switch to list mode").unwrap();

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
