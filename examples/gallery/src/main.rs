//! Runs the pure-Rust NSH-WPUI Gallery directly on the desktop native backend (`cargo run`).

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

/// Workaround for upstream longbridge/nsh#6708: user-installed GTK4 themes
/// (`~/.config/gtk-4.0/gtk.css`, loaded at `STYLE_PROVIDER_PRIORITY_USER`)
/// override `nsh-platform-linux`'s `POPUP_CSS` (`APPLICATION + 2`) and leak
/// rounded padded frames around `popover.nsh-popup` overlays.
#[cfg(target_os = "linux")]
fn install_linux_popup_css_reset() {
    gtk4::glib::idle_add_local_once(|| {
        if let Some(display) = gtk4::gdk::Display::default() {
            let provider = gtk4::CssProvider::new();
            provider.load_from_string(
                "popover.nsh-popup, popover.nsh-popup > contents {
                    background: none;
                    background-color: transparent;
                    background-image: none;
                    border: none;
                    border-radius: 0;
                    box-shadow: none;
                    margin: 0;
                    padding: 0;
                    min-width: 0;
                    min-height: 0;
                }
                popover.nsh-popup > arrow { min-width: 0; min-height: 0; }",
            );
            gtk4::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk4::STYLE_PROVIDER_PRIORITY_USER + 1,
            );
        }
    });
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn main() -> impl std::process::Termination {
    env_logger::init();
    #[cfg(target_os = "linux")]
    install_linux_popup_css_reset();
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
