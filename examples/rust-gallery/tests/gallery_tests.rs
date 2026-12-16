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
