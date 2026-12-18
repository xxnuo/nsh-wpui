//! Standalone pure-Rust Windows Phone 8.1 OS experience demo app (`NSH WPhone`).

use nsh_core::{Size as WindowSize, element::desktop::window as app_window, prelude::*};
use nsh_wpui::{self as wp, tokens};

/// Root component of the standalone `NSH WPhone` demo.
///
/// Opens at Windows Phone 8.1 proportions `(420x820)` on desktop and renders
/// directly into the platform surface on Android, iOS, and Web.
#[component]
pub fn WPhone() -> impl IntoElement {
    app_window()
        .id("main")
        .title("NSH WPhone")
        .default_size(WindowSize::new(px(420.0), px(820.0)))
        .content(wphone_body)
}

fn wphone_body() -> impl IntoElement {
    wp::init();

    view()
        .relative()
        .size_full()
        .bg(move || tokens::background())
        .child(
            wp::wp_os_shell()
                .show_hardware_strip(true)
                .on_power_off(move || {
                    wp::toast("Slide to power off confirmed");
                }),
        )
        .child(wp::toaster())
}

#[native_module("wphone/native")]
fn native(registry: &mut Registry) {
    registry.register::<WPhone>();
}
