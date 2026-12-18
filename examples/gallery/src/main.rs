//! Runs the pure-Rust NSH-WPUI Gallery directly on the desktop native backend (`cargo run`).

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn main() -> impl std::process::Termination {
    env_logger::init();
    platform::run_app(
        platform::AppSource::Rust(
            nsh_wpui::with_fonts(platform::Root::of::<nsh_wpui_gallery::Gallery>())
                .translations(nsh_wpui_gallery::gallery_translations()),
        ),
        platform::AppOptions {
            title: "NSH-WPUI Gallery".to_owned(),
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            app_id: "dev.wpui.nsh.gallery".to_owned(),
            size: (420, 820),
            ..Default::default()
        },
    )
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
compile_error!(
    "Run this binary on macOS, Windows or Linux; use `nsh run` for iOS, Android and Web."
);
