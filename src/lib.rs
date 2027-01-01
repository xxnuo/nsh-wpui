//! Windows Phone 7/8 (Metro UI) component library and whole-system shell for NSH
//! (Rust + TSX).
//!
//! Call [`init`] once inside the root component body to apply the default true
//! OLED Dark (`#000000`) + WP8 Cyan (`#1BA1E2`) theme, or [`init_with`] to pick a
//! specific [`ThemeMode`] and [`WpAccent`].

pub mod apps;
pub mod foundation;
pub mod kernel;
pub mod theme;
pub mod tokens;
pub mod ui;

pub use apps::{
    AlarmsApp, AlarmsAppElement, AlarmsAppEvent, AlarmsAppProps, BatterySaverApp,
    BatterySaverAppElement, BatterySaverAppEvent, BatterySaverAppProps, BrowserApp,
    BrowserAppElement, BrowserAppEvent, BrowserAppProps, CalculatorApp, CalculatorAppElement,
    CalculatorAppEvent, CalculatorAppProps, CalendarApp, CalendarAppElement, CalendarAppEvent,
    CalendarAppProps, CameraApp, CameraAppElement, CameraAppEvent, CameraAppProps, FilesApp,
    FilesAppElement, FilesAppEvent, FilesAppProps, FmRadioApp, FmRadioAppElement, FmRadioAppEvent,
    FmRadioAppProps, GamesApp, GamesAppElement, GamesAppEvent, GamesAppProps, MapsApp,
    MapsAppElement, MapsAppEvent, MapsAppProps, MessagingApp, MessagingAppElement,
    MessagingAppEvent, MessagingAppProps, MusicVideoApp, MusicVideoAppElement,
    MusicVideoAppEvent, MusicVideoAppProps, OfficeApp, OfficeAppElement, OfficeAppEvent,
    OfficeAppProps, OutlookMailApp, OutlookMailAppElement, OutlookMailAppEvent,
    OutlookMailAppProps, PeopleApp, PeopleAppElement, PeopleAppEvent, PeopleAppProps, PhoneApp,
    PhoneAppElement, PhoneAppEvent, PhoneAppProps, PhotosApp, PhotosAppElement, PhotosAppEvent,
    PhotosAppProps, SettingsApp, SettingsAppElement, SettingsAppEvent, SettingsAppProps,
    StorageSenseApp, StorageSenseAppElement, StorageSenseAppEvent, StorageSenseAppProps, StoreApp,
    StoreAppElement, StoreAppEvent, StoreAppProps, WeatherApp, WeatherAppElement, WeatherAppEvent,
    WeatherAppProps, WpOsShell, WpOsShellElement, WpOsShellEvent, WpOsShellProps, alarms_app,
    battery_saver_app, browser_app, calculator_app, calendar_app, camera_app, files_app,
    fm_radio_app, games_app, maps_app, messaging_app, music_video_app, office_app,
    outlook_mail_app, people_app, phone_app, photos_app, settings_app, storage_sense_app,
    store_app, weather_app, wp_os_shell,
};
pub use chrono;
pub use foundation::*;
pub use kernel::*;
pub use nsh_base::SliderValue;
pub use theme::*;

pub use ui::actions::*;
pub use ui::choices::*;
pub use ui::contract_pickers::*;
pub use ui::display::*;
pub use ui::feedback::*;
pub use ui::fields::*;
pub use ui::flyouts::*;
pub use ui::media::*;
pub use ui::menus::*;
pub use ui::metro_controls::*;
pub use ui::metro_shell::*;
pub use ui::navigation::*;
pub use ui::overlays::*;
pub use ui::pickers::*;
pub use ui::shell_hud::*;
pub use ui::shells::*;
pub use ui::soft_input::*;
pub use ui::tiles_data::*;
pub use ui::toolkit::*;
pub use ui::toolkit_ext::*;
pub use ui::wp_controls::*;
pub use ui::wp_experience::*;
pub use ui::wp_gadgets::*;
#[cfg(feature = "chart")]
pub use ui::charts::*;

// Resolve intentional name overlaps at crate root:
// - Display component constructors (`subheader`, `title`, `subtitle`, `body`, `caption`)
//   take precedence over `foundation::typography` style helpers (still available at
//   `nsh_wpui::foundation::typography::*`).
pub use ui::display::{body, caption, subheader, subtitle, title};
// - Both `ui::menus` and `ui::navigation` define `MenuItemVariant`; expose
//   `MenuItemVariant` from `ui::menus` and alias `ui::navigation`'s variant.
pub use ui::menus::MenuItemVariant;
pub use ui::navigation::MenuItemVariant as MenubarItemVariant;

use nsh_core::prelude::*;

/// Applies the default Windows Phone theme (OLED Dark `#000000` + WP8 Cyan `#1BA1E2`)
/// globally to the running NSH surface. Call once in the root component body.
pub fn init() {
    Theme::default().apply();
}

/// Applies a Windows Phone theme with `mode` and official WP8 `accent` globally.
pub fn init_with(mode: ThemeMode, accent: WpAccent) {
    Theme::new(mode, accent).apply();
}

/// Native module entrypoint exporting all `nsh-wpui` components, `WpTheme`, and
/// `ThemeScope` to TSX (`import { ... } from "nsh-wpui"`).
#[native_module("nsh-wpui")]
fn native(registry: &mut Registry) {
    registry.assets(nsh_core::prelude::assets!());
    ui::register(registry);
    apps::register(registry);
}
