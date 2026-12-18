//! Headless integration tests for the standalone `NSH WPhone` demo app.

use std::time::Duration;

use nsh_core::{Size as Viewport, geometry::point, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::{DragOptions, Headless};
use nsh_wphone::WPhone;

fn start_wphone() -> Headless {
    let config = EngineConfig {
        viewport: Viewport::new(px(420.0), px(820.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_core::element::Root::of::<WPhone>())
    };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

#[test]
fn wphone_starts_standalone_and_launches_apps() {
    let mut app = start_wphone();

    // Boots straight into Start Screen with no Gallery exit button
    app.wait_for("text:Phone").unwrap();
    app.wait_for("text:Weather").unwrap();
    assert!(
        !app.shows("role:button[Exit to Gallery]"),
        "Standalone WPhone demo should not show an Exit to Gallery button"
    );

    // Swipe Start Screen left into the A-Z AppList and open Alarms
    app.drag(
        "text:Weather",
        point(px(-240.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(120)).unwrap();
    app.press("text:Alarms >> nth=0").unwrap();
    app.wait_for("text:ALARMS").unwrap();

    // Return to Start Screen via Windows Phone Back or Start button
    app.press("role:button[Start]").unwrap();
    app.wait_for("text:Phone").unwrap();
}

#[test]
fn wphone_hardware_strip_lock_and_settings() {
    let mut app = start_wphone();
    app.wait_for("text:Phone").unwrap();

    // Open Settings directly from Start Screen / AppList
    app.drag(
        "text:Weather",
        point(px(-240.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(120)).unwrap();
    app.press("text:Settings >> nth=0").unwrap();
    app.wait_for("text:SETTINGS").unwrap();

    // Lock device via the hardware edge strip
    app.press("role:button[Lock Screen]").unwrap();
    app.wait(Duration::from_millis(120)).unwrap();
    app.wait_for("label:Unlock").unwrap();
}
