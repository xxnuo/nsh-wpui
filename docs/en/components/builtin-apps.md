---
title: "Built-in Apps & OS Shell"
description: "WpOsShell and all 21 built-in Windows Phone apps wired to WpKernel (VFS, SettingsStore, LiveTileStore, ActionCenterBus, and AppLifecycle)."
section: components
order: 13
galleryCategory: "os"
---

`WpOsShell` is a complete, drop-in Windows Phone (Metro & Modern UI) operating system shell wiring `WpKernel`, `WpShell`, `StatusBar`, `StartScreen`, `AppList`, `LockScreen`, `ActionCenter`, `TaskSwitcher`, all global HUD overlays, all 9 system contract pickers, and all 21 built-in apps. Every app can also be mounted standalone in Rust or TSX.

## Usage

```rust
use nsh_core::prelude::*;
use nsh_wpui as wp;

// Full drop-in Windows Phone (Metro & Modern UI) OS shell
wp::wp_os_shell()
    .initial_locked(false)
    .initial_oobe(false)
    .show_hardware_strip(true)
    .on_app_launch(|id: &SharedString| { /* app launched */ })
    .on_exit(|_| { /* return to host app */ })

// Or mount any individual built-in app standalone:
// wp::settings_app().initial_tab("system")
// wp::calculator_app()
```

```tsx
import { SettingsApp, WeatherApp, WpOsShell } from "nsh-wpui";

export function OsShellExample() {
  return (
    <WpOsShell
      initialLocked={false}
      initialOobe={false}
      defaultShowGridHelper={false}
      showHardwareStrip
      onAppLaunch={(id) => console.log("Launched:", id)}
      onLockedChange={() => {}}
      onPowerOff={() => {}}
      onExit={() => {}}
    />
  );
}

export function StandaloneAppExample() {
  return (
    <>
      <SettingsApp initialTab="system" onClose={() => {}} />
      <WeatherApp initialTab="now" onCityChange={() => {}} />
    </>
  );
}
```

## WpOsShell

### Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `initial_locked` | `initialLocked` | `bool` | `false` | Starts on `LockScreen`. |
| `initial_oobe` | `initialOobe` | `bool` | `false` | Launches the 4-step `OobeWizard` first-boot setup. |
| `show_grid_helper` | `showGridHelper` | `Option<bool>` | `None` | Controlled `MetroGridHelper` red grid toggle. |
| `default_show_grid_helper` | `defaultShowGridHelper` | `bool` | `false` | Initial alignment grid state. |
| `show_hardware_strip` | `showHardwareStrip` | `bool` | `false` | Shows optional simulated hardware power/volume strip. |
| `gallery_slot` | `gallerySlot` | `Option<Slot>` | `None` | Optional host-provided gallery slot inside the shell. |
| `exit_label` | `exitLabel` | `Option<SharedString>` | `None` | Label for the shell exit action. |

### Events

| Rust variant | TSX handler | Payload | Description |
| --- | --- | --- | --- |
| `AppLaunch(SharedString)` | `onAppLaunch` | `id: string` | An app was launched from Start, AppList, or Cortana. |
| `PowerOff` | `onPowerOff` | — | `PowerOffCurtain` crossed its shutdown threshold. |
| `LockedChange(bool)` | `onLockedChange` | `locked: boolean` | Lock state toggled. |
| `Exit` | `onExit` | — | User triggered the shell exit affordance. |

## All 21 Built-in Windows Phone Apps

Every built-in app accepts `initial_tab` (`initialTab: string | null`, default `None`) to open a specific Pivot or Panorama section.

| App component | Source module | Events (exact Rust variants / payloads) | Highlights |
| --- | --- | --- | --- |
| `SettingsApp` | `src/apps/settings.rs` | `Close` | `system` / `applications` Pivot wired to `SettingsStore`. |
| `PeopleApp` | `src/apps/people.rs` | `Close` | A–Z `JumpList` contacts hub with Call/Text/Mail actions. |
| `OutlookMailApp` | `src/apps/outlook_calendar.rs` | `Close` | Mail reader/compose with `FileOpenPicker`, `SharePicker`, LiveTile sync. |
| `CalendarApp` | `src/apps/outlook_calendar.rs` | `Close` | Agenda/day/week/month views publishing next event to `LockScreen`. |
| `PhoneApp` | `src/apps/phone_messaging.rs` | `Close` | History, speed dial, and T9 `PhoneDialerPad`. |
| `MessagingApp` | `src/apps/phone_messaging.rs` | `Close` | `MessageGroup`/`Bubble` threads, `WordFlowKeyboard`, `PhotoChooser`. |
| `PhotosApp` | `src/apps/photos_camera.rs` | `OpenCamera`, `SetWallpaper { target, path }` | Reads `/Pictures/*` in `Vfs`, sets Start/Lock wallpaper. |
| `CameraApp` | `src/apps/photos_camera.rs` | `PhotoSaved(path)`, `OpenPhotos` | Wraps `CameraViewfinder` + `Lens`, writes captures to `Vfs`. |
| `MusicVideoApp` | `src/apps/zune_radio.rs` | `TrackChange { title, artist }`, `PlayStateChange(playing)` | Zune hub with `MediaPlayer`, syncs `VolumeOverlay` & `LockScreen`. |
| `FmRadioApp` | `src/apps/zune_radio.rs` | `FrequencyChange(mhz)`, `PowerChange(powered)` | `87.5–108.0 MHz` tuner, presets, RDS readout, speaker toggle. |
| `MapsApp` | `src/apps/utilities.rs` | `PlaceSelected(place_id)` | Embeds vector `Map`, pushpins, layer switcher, route preview. |
| `BrowserApp` | `src/apps/utilities.rs` | `Navigated(url)` | Bottom address bar, tabs, favorites, history, Reading View. |
| `StoreApp` | `src/apps/store_games.rs` | `AppInstalled(id)`, `AppUninstalled(id)`, `AppLaunched(id)` | Panorama storefront installing/uninstalling `WpKernel` apps. |
| `GamesApp` | `src/apps/store_games.rs` | `AchievementUnlocked(id)`, `PuzzleSolved(moves)` | Xbox Gamerscore card and playable Metro 15-Puzzle. |
| `OfficeApp` | `src/apps/utilities.rs` | `DocumentSaved(path)` | `.wdoc`/`.wxls`/`.one` `Vfs` editing + embedded `InkPresenter`. |
| `FilesApp` | `src/apps/utilities.rs` | `OpenFile { path, app_id }` | `Vfs` browser with `OpenWithPicker`, `SharePicker`, `FileSavePicker`. |
| `CalculatorApp` | `src/apps/utilities.rs` | `Evaluated(result)` | Standard & Scientific calculator with `tabular_nums` display. |
| `AlarmsApp` | `src/apps/alarms.rs` | `AlarmToggled { id, enabled }`, `TimerCompleted` | Alarms, timer, stopwatch laps, world clock, `RingtoneChooser`. |
| `WeatherApp` | `src/apps/utilities.rs` | `CityChange(city)` | Hourly `LineChart`, 7-day forecast, LiveTile sync. |
| `BatterySaverApp` | `src/apps/utilities.rs` | `BatterySaverChange(enabled)` | Gauge, runtime estimate, `battery_saver` setting toggle. |
| `StorageSenseApp` | `src/apps/utilities.rs` | `TempCleaned(bytes_freed)` | Live `Vfs::usage_by_category()` `BarChart` & temp cleanup. |

## Interaction Notes

### Mobile Touch
- `WpOsShell` reproduces native Windows Phone navigation: pull `StatusBar` for `ActionCenter`, long-press Back for `TaskSwitcher`, long-press Start for One-Handed reachability, and drag up `LockScreen` to unlock.
- All 21 apps share `WpKernel`'s in-memory `Vfs`, `SettingsStore`, `LiveTileStore`, and `ActionCenterBus`, so changes in one app (e.g., Settings accent or Camera captures) appear immediately across the shell.

### Desktop Keyboard & Mouse
- Enable `show_hardware_strip` when testing power/volume flows on desktop without physical side buttons.
- Desktop keyboard navigation, `Alt+Left` back history, and mouse clicking work seamlessly across Start tiles, AppList search, and standalone app views.
