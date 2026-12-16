//! Headless smoke & interaction tests for the standalone `examples/rust-gallery` app.

use std::time::Duration;

use nsh_core::{Size as Viewport, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
use nsh_wpui_gallery::Gallery;

fn start_gallery() -> Headless {
    let config = EngineConfig {
        viewport: Viewport::new(px(1000.0), px(820.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<Gallery>())
    };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

#[test]
fn rust_gallery_renders_start_and_navigates_pivot_and_overlays() {
    let mut app = start_gallery();

    // 1. Start & Tiles Pivot page renders
    app.wait_for("text:Live Tiles & TileGrid").unwrap();
    app.wait_for("text:People").unwrap();
    app.press("role:button[flip live tile]").unwrap();
    app.wait_for("text:show front face").unwrap();
    app.wait_for("text:3 contacts online").unwrap();

    // 2. Navigate to Inputs & Theme Pivot page
    app.press("text:inputs").unwrap();
    app.wait_for("text:Runtime Theme::dark / Theme::light & WpAccent")
        .unwrap();

    // Toggle theme Light -> Dark and switch Accent to Emerald
    app.press("role:button[light white]").unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
    app.press("role:button[emerald]").unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
    app.press("role:button[dark oled]").unwrap();

    // ToggleSwitch interaction
    app.press("role:switch[Wi-Fi networking]").unwrap();
    app.wait_for("text:Off").unwrap();

    // ListPicker interaction (>5 items opens full-screen picker)
    app.press("role:combobox[WP8 Accent ListPicker]").unwrap();
    app.wait_for("text:WP8 ACCENT LISTPICKER").unwrap();
    app.press("text:Magenta").unwrap();
    app.wait_for_gone("text:WP8 ACCENT LISTPICKER", Duration::from_millis(500))
        .unwrap();

    // 3. Navigate to Data & Overlays Pivot page
    app.press("text:data").unwrap();
    app.wait_for("text:System Overlays & MessageBox").unwrap();

    // Open and confirm MessageBox
    app.press("role:button[open messagebox]").unwrap();
    app.wait_for("text:Delete backup?").unwrap();
    app.press("role:button[delete]").unwrap();
    app.wait_for("text:MessageBox result: deleted").unwrap();

    // Open ActionCenter via AppBar button and close
    app.press("role:button[actions]").unwrap();
    app.wait_for("text:Design review ready").unwrap();
    app.press("label:Close Action Center").unwrap();
    app.wait_for_gone("text:Design review ready", Duration::from_millis(500))
        .unwrap();

    // Open TaskSwitcher via AppBar drawer and switch back to Start
    app.press("label:More options").unwrap();
    app.wait_for("text:open task switcher").unwrap();
    app.press("text:open task switcher").unwrap();
    app.wait_for("text:RUNNING APPS").unwrap();
    app.press("role:button[Start & Tiles]").unwrap();
    app.wait_for("text:Live Tiles & TileGrid").unwrap();

    // Lock and unlock LockScreen via AppBar button
    app.press("role:button[lock]").unwrap();
    app.wait_for("text:Design Sync · 11:00 Studio B").unwrap();
    app.press("role:button[Unlock]").unwrap();
    app.wait_for_gone("text:Design Sync · 11:00 Studio B", Duration::from_millis(500))
        .unwrap();
}

#[test]
fn rust_gallery_r1_controls_and_icons_search() {
    let mut app = start_gallery();

    // Toggle MetroGridHelper overlay on from Start, then off via AppBar menu
    app.press("role:button[metro grid: off]").unwrap();
    app.wait_for("text:metro grid: on").unwrap();
    app.press("label:More options").unwrap();
    app.wait_for("text:toggle metro grid helper").unwrap();
    app.press("text:toggle metro grid helper").unwrap();
    app.wait_for("text:metro grid: off").unwrap();

    // Actions page: live WindowsIcons search browser
    app.press("text:actions >> nth=0").unwrap();
    app.wait_for("text:WindowsIcons Catalog & IconName::search")
        .unwrap();
    app.wait_for("text:11 matching / 1263 total icons · selected: camera")
        .unwrap();
    app.press("label:Icon camera-auto").unwrap();
    app.wait_for("text:11 matching / 1263 total icons · selected: camera-auto")
        .unwrap();

    // Shells page: StatusBar glyphs & SlideInAnimationGroup
    app.press("text:shells").unwrap();
    app.wait_for("text:Full StatusBar Glyph Set (SystemTray)")
        .unwrap();
    app.wait_for("text:SlideInAnimationGroup (Staggered Entrance)")
        .unwrap();
    app.press("role:button[replay slide-in]").unwrap();

    // Media page: R1 controls
    app.press("text:media").unwrap();
    app.wait_for("text:MediaPlayer (Zune Transport)").unwrap();
    app.wait_for("text:InkPresenter (Handwriting Canvas)").unwrap();
    app.wait_for("text:Map (wp_map)").unwrap();
    app.press("role:button[transit]").unwrap();
    app.wait_for("text:Layer: Transit").unwrap();
    app.wait_for("text:CameraViewfinder & Lens (Lumia Pro Arc Dials)")
        .unwrap();
    app.press("label:Capture photo").unwrap();
    app.wait_for("text:Captured ISO 200 · 1/125 · EV +0.0")
        .unwrap();
    app.wait_for("text:SemanticZoom (Two-State Continuum Zoom)")
        .unwrap();
    app.wait_for("text:ListView with ReorderMode & Drag-to-Reorder")
        .unwrap();

    // Toggle SemanticZoom (nth=1 because Map above also has Zoom in/out)
    app.press("label:Zoom out >> nth=1").unwrap();
    app.wait_for("label:Zoom in >> nth=1").unwrap();
    app.press("label:Zoom in >> nth=1").unwrap();

    // Reorder ListView item via accessible Move down button
    app.press("label:Move Pinned Contacts down").unwrap();
    app.wait_for("text:Order (0->1): Outlook Inbox, Pinned Contacts, Zune Playlist, Camera Roll")
        .unwrap();
}

#[test]
fn rust_gallery_r2_r3_overlays_keyboards_and_pickers() {
    let mut app = start_gallery();

    // Inputs page: soft keyboards & feedback
    app.press("text:inputs").unwrap();
    app.wait_for("text:Soft Keyboards & WpFeedback (WordFlow, Dialer, PinPad)")
        .unwrap();
    app.wait_for("text:WordFlowKeyboard").unwrap();
    app.wait_for("text:PhoneDialerPad (T9 + DTMF)").unwrap();
    app.wait_for("text:PinPad").unwrap();

    // Overlays page: R2 HUD overlays + all 9 contract pickers
    app.press("text:overlays").unwrap();
    app.wait_for("text:Global HUD Overlays (R2)").unwrap();
    app.wait_for("text:System Contract Pickers (R3 · All 9 Pickers)")
        .unwrap();

    // VolumeOverlay
    app.press("role:button[VolumeOverlay]").unwrap();
    app.wait_for("text:RINGER + NOTIFICATIONS").unwrap();
    app.press("label:Dismiss volume overlay").unwrap();

    // OobeWizard
    app.press("role:button[OobeWizard]").unwrap();
    app.wait_for("text:hi there").unwrap();
    app.press("label:Skip setup").unwrap();
    app.wait_for("text:Last HUD result: OOBE skipped").unwrap();

    // PowerOffCurtain
    app.press("role:button[PowerOffCurtain]").unwrap();
    app.wait_for("text:slide down to power off").unwrap();
    app.press("role:button[cancel]").unwrap();
    app.wait_for("text:Last HUD result: PowerOff cancelled")
        .unwrap();

    // CortanaOverlay
    app.press("role:button[CortanaOverlay]").unwrap();
    app.wait_for("text:CORTANA").unwrap();
    app.press("label:Close Cortana").unwrap();

    // IncomingCallBanner -> Answer -> PhoneCallScreen -> End Call
    app.press("role:button[IncomingCallBanner]").unwrap();
    app.wait_for("text:INCOMING CALL").unwrap();
    app.press("role:button[answer]").unwrap();
    app.wait_for("text:end call").unwrap();
    app.press("role:button[end call]").unwrap();
    app.wait_for("text:Last HUD result: Call ended").unwrap();

    // Contract Pickers (exercise all 9)
    let picker_open_titles = [
        ("FileOpenPicker", "CHOOSE A FILE"),
        ("FileSavePicker", "SAVE AS"),
        ("FolderPicker", "CHOOSE A FOLDER"),
        ("SharePicker", "SHARE"),
        ("OpenWithPicker", "OPEN WITH"),
        ("PhotoChooser", "PICTURES"),
        ("ContactPicker", "PEOPLE"),
        ("PhoneNumberChooser", "choose number"),
        ("RingtoneChooser", "RINGTONES + SOUNDS"),
    ];
    for (btn, marker) in picker_open_titles {
        app.press(&format!("role:button[{btn}]")).unwrap();
        app.wait_for(&format!("text:{marker}")).unwrap();
        app.press("role:button[cancel]").unwrap();
        app.wait_for_gone(&format!("text:{marker}"), Duration::from_millis(500))
            .unwrap();
    }
}

#[test]
fn rust_gallery_launches_and_exits_wp_os_shell() {
    let mut app = start_gallery();

    app.press("role:button[launch wp 8.1 os]").unwrap();
    app.wait_for("text:START").unwrap();
    app.wait_for("label:Volume Up").unwrap();

    // Exercise hardware strip inside mounted WpOsShell
    app.press("label:Volume Up").unwrap();
    app.wait_for("text:RINGER + NOTIFICATIONS").unwrap();
    app.press("label:Dismiss volume overlay").unwrap();

    // Exit back to Rust Gallery
    app.press("label:Exit WP 8.1 OS").unwrap();
    app.wait_for("text:Live Tiles & TileGrid").unwrap();
}
