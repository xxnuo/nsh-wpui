---
title: "OS Shell & Kernel"
description: "Choose between composable Windows Phone app chrome (WpShell, StatusBar, ApplicationBar, SystemNavBar, Panorama, Pivot) and the full WpOsShell powered by AppKernel / WpKernel."
section: guides
order: 7
---

`nsh-wpui` cleanly separates **composable app chrome** (for standalone apps with Metro navigation) from the **whole-system OS shell** (for complete Windows Phone environments with Start Screen, notifications, VFS, settings, and 21 built-in apps).

## Composable App Chrome (`WpShell`)

Use `WpShell` (Rust alias: `phone_shell()`) when building your own application with Windows Phone navigation and hardware/software bars:

- **`StatusBar`**: Top `32pt` `SystemTray` with cellular network type (`NetworkType`), signal bars (`0..=5`), Wi-Fi, airplane, roaming, Bluetooth, battery saver, vibrate/silent, quiet hours, driving mode, location, media playing, battery level/charging, `tabular_nums` clock, indeterminate progress indicator, and tap/pull-down hooks (`StatusBarEvent::{Tap, Pull}`).
- **`ApplicationBar`** (and `CommandBar`): Bottom `PhoneChromeBrush` bar (fixed `72pt` `APPBAR_H` / `Mini` `29pt`) holding up to 4 circular `40pt` `2px`-bordered `AppBarButton`s whose `10pt` lowercase labels smoothly cross-fade with drawer progress, plus a `•••` ellipsis trigger expanding an `AppBarMenuItem` drawer.
- **`SystemNavBar`**: Bottom navigation strip (`48pt` or `compact` `40pt`) with Back, perspective-tilted 4-pane Windows Start logo, and Search keys. Long-pressing Back emits `TaskSwitcher`; long-pressing Start emits `OneHanded` (`240pt` One-Handed Reachability drop).
- **`Panorama` & `PanoramaSection`**: Magazine hub with an oversized `72pt` Light hero title, 3-layer differential parallax (`backdrop` `0.18x`, `title` `0.42x`, `sections` `1.0x`), and cyclic wrap-around snapping.
- **`Pivot` & `PivotItem`** (and `lockable_pivot()`): Horizontal `46pt` Light tab strip with active-tab left-shift infinite wrap-around, directional slide-in transitions, and `is_locked` swipe locking.
- **`NavigationFrame` & `use_wp_nav()`**: Backstack router (`push`, `push_with`, `pop`, `go_forward`, `replace`, `go_home`, `current`, `can_go_back`, `can_go_forward`, `depth`, `stack`, `forward_stack`) with `WpTransition` choreography and automatic gesture/shortcut integration.

`WpShell` also accepts optional `Slot` props for `action_center`, `lock_screen`, and `task_switcher` overlays (controlled via `action_center_open`, `locked`, `task_switcher_open`), plus `use_wp_shell()` to access `WpShellController` inside descendants.

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, IconName, WpTransition};

#[component]
pub fn ChromeApp() -> impl IntoElement {
    wp::init();

    wp::wp_shell()
        .safe_area(true)
        .application_bar(
            wp::application_bar()
                .child(wp::app_bar_button().icon(IconName::Add).label("add"))
                .child(wp::app_bar_menu_item().label("settings")),
        )
        .child(
            wp::navigation_frame()
                .default_route("hub")
                .transition(WpTransition::Turnstile)
                .child(
                    wp::panorama()
                        .title("my hub")
                        .child(
                            wp::panorama_section()
                                .header("featured")
                                .child(wp::body("Swipe left or right")),
                        ),
                ),
        )
}
```

```tsx
import {
  AppBarButton,
  AppBarMenuItem,
  ApplicationBar,
  Body,
  NavigationFrame,
  Panorama,
  PanoramaSection,
  WpShell,
  WpTheme,
} from "nsh-wpui";

export function ChromeApp() {
  WpTheme.applyTheme("dark", "cyan");

  return (
    <WpShell
      safeArea={true}
      applicationBar={
        <ApplicationBar>
          <AppBarButton icon="add" label="add" />
          <AppBarMenuItem label="settings" />
        </ApplicationBar>
      }
    >
      <NavigationFrame defaultRoute="hub" transition="turnstile">
        <Panorama title="my hub">
          <PanoramaSection header="featured">
            <Body text="Swipe left or right" />
          </PanoramaSection>
        </Panorama>
      </NavigationFrame>
    </WpShell>
  );
}
```

## Full OS Shell (`WpOsShell`)

When you want the entire Windows Phone experience out of the box, mount `WpOsShell`:

```rust
use nsh_core::prelude::*;
use nsh_wpui as wp;

#[component]
pub fn PhoneOs() -> impl IntoElement {
    wp::init();
    wp::wp_os_shell()
        .show_hardware_strip(true)
        .initial_locked(false)
        .initial_oobe(false)
}
```

```tsx
import { WpOsShell, WpTheme } from "nsh-wpui";

export function PhoneOs() {
  WpTheme.applyTheme("dark", "cyan");
  return <WpOsShell showHardwareStrip={true} initialLocked={false} initialOobe={false} />;
}
```

`WpOsShell` wires together:

- **`StartScreen`**: Windows Phone Start grid (`more_tiles`: 6 small / 3 medium columns when `true`, 4 small / 2 medium when `false`), `StartTileSize` (`Small`, `Medium`, `Wide`, `Large`), `WpWallpaperPreset` (`MetroLines`, `LumiaPrism`, `AcrylicWave`) or custom photo with `0.35x` parallax, `transparent_tiles`, `battery_saver` Live Tile flip throttling (`2×` interval), staggered `launch_wave` tile tap pulse, and edit-mode shrink (`0.88` scale / `0.75` opacity)/resize/reorder.
- **`AppList`**: A–Z grouped app directory with `"new"` section, search filter (`searchable`, `collapsible_search`), and pin/check or long-press context menu.
- **`ActionCenter`**: Pull-down drawer with quick-action toggles (`wifi`, `bluetooth`, `airplane` with automatic radio state memory/restore when uncontrolled, `rotation_lock`, `brightness`, `battery_saver`, `quiet_hours`, `location`, `camera`, `theme`) and grouped swipe-dismissible notifications.
- **`LockScreen`**: `72pt` Light clock, date, calendar next-event slot (reads `/Documents/CalendarNext.json` or the `calendar` tile), `LockWallpaperMode` (`BingDaily`, `Accent`, `Photo`), optional `media_artwork` wallpaper while `media_playing` is active, single-tap `-48pt` hint bounce, icon+count badges, media controls, drag-up unlock, `PinPad`, and Kid's Corner.
- **`TaskSwitcher`**: Horizontal multitasking card switcher with tap-to-switch, live vertical swipe-down dismissal (tracking `translateY` and opacity fade with spring-back), and `×` close.
- **Global HUD overlays**: `VolumeOverlay`, `PowerOffCurtain`, `CortanaOverlay` (4-state concentric rings & `3pt` top Accent status band), `IncomingCallBanner`, `PhoneCallScreen`, `AlarmRingCurtain`, `ResetGearOverlay`, `OobeWizard`, and optional `MetroGridHelper`.
- **9 system contract pickers**: `FileOpenPicker`, `FileSavePicker`, `FolderPicker`, `SharePicker`, `OpenWithPicker`, `PhotoChooser`, `ContactPicker`, `PhoneNumberChooser`, and `RingtoneChooser`.
- **21 built-in Windows Phone apps**: `SettingsApp`, `PeopleApp`, `PhoneApp`, `MessagingApp`, `OutlookMailApp`, `CalendarApp`, `MusicVideoApp`, `FmRadioApp`, `PhotosApp`, `CameraApp`, `AlarmsApp`, `StoreApp`, `GamesApp`, `FilesApp`, `StorageSenseApp`, `BatterySaverApp`, `CalculatorApp`, `WeatherApp`, `MapsApp`, `BrowserApp`, and `OfficeApp`.
- **Optional `gallery_slot` and `exit_label`**: Mount a custom controls catalog as an app on the Start Screen and expose an exit button emitting `WpOsShellEvent::Exit`.

## OS Runtime Kernel (`AppKernel` & `WpKernel`)

`src/kernel/mod.rs` provides `AppKernel`, a cheaply cloneable `Rc<RefCell<KernelState>>` handle that works both inside reactive NSH components and in plain `cargo test` unit tests without a running engine:

- **Context wiring**: `provide_app_kernel(kernel)`, `use_app_kernel()`, `active_kernel()`, `set_active_kernel(kernel)`.
- **Reactivity bridge**: Inside components, call `kernel.use_version()` (returns a `ReadSignal<u64>` with automatic `cleanup`) or `kernel.subscribe_in_scope(...)`. From synchronous TSX module calls, mutations defer UI sync and flush via `flush_runtime_effects()`.
- **Isolated tests**: Call `AppKernel::in_memory()` instead of `AppKernel::new()` to avoid touching `nsh_core::data_dir()`.

### Kernel Sub-Stores

| Sub-Store | Responsibility | Key Methods |
| --- | --- | --- |
| **`Vfs`** (`kernel.vfs()`) | In-memory hierarchical virtual filesystem pre-seeded with `/Documents`, `/Downloads`, `/Music`, `/Videos`, `/Ringtones`, `/Pictures/{Camera Roll,Saved Pictures,Screenshots}` | `list`, `stat`, `exists`, `mkdir`, `write_text`, `read_text`, `remove`, `rename`, `move_path`, `copy_path`, `walk`, `find_by_mime`, `unique_path`, `usage_by_category` |
| **`SettingsStore`** (`kernel.settings()`) | Persistent/in-memory `SettingsData` (theme, accent, `more_tiles`, wallpapers, `lock_pin`, `h24`, `units`, radios, `brightness`, `ringer_volume`, `media_volume`, `vibrate`, `sounds`, `one_handed`, `quick_actions`, `first_run`) | `data`, `with_data`, `update`, `get_string`, `set_string`, `sync_theme`, `flush_theme_sync`, `register_feedback_hook` |
| **`AppManifest`** (`builtin_manifests()`) | Static catalog of **22** built-in manifests (the 21 apps above plus `"cortana"`) and dynamic registration via `register_manifest` | `matches_query`, `handles_target`, builder methods (`category`, `preinstalled`, `removable`, `accent`, `default_tile`, `handles`, `share_target`, `fullscreen`, `rating`, `keywords`) |
| **`LiveTileStore`** (`kernel.tiles()`) | Pinned Start Screen tile records and live updates | `tiles`, `records`, `record`, `is_pinned`, `pin`, `pin_record`, `unpin`, `resize`, `reorder`, `push_update` |
| **`ActionCenterBus`** (`kernel.notifications()`) | Action Center notification feed and runtime toast queue | `notifications`, `push`, `push_with_args`, `dismiss`, `clear_all`, `clear_app`, `unread_count`, `mark_read`, `args_for` |
| **`AppLifecycle`** (`kernel.lifecycle()`) | Installed app state, running/suspended instances, and Windows Phone opener backstack | `manifests`, `installed`, `is_installed`, `new_apps`, `running`, `backstack`, `foreground`, `foreground_id`, `install`, `uninstall`, `launch`, `suspend`, `resume`, `switch_to`, `close`, `go_home`, `go_back` |

### TSX `WpKernel` Module

Every kernel capability is exposed synchronously to TSX via `WpKernel`:

- **Apps & Lifecycle**: `apps()`, `installedApps()`, `install(id)`, `uninstall(id)`, `launch(id, args?)`, `goHome()`, `goBack()`, `running()`, `backstack()`.
- **Settings**: `getSetting(key)`, `setSetting(key, val)` (accepts `snake_case` and `camelCase` keys).
- **Tiles & Notifications**: `pushTileUpdate(id, update)`, `notify(item)`, `notifications()`, `dismissNotification(id)`, `clearNotifications()`.
- **VFS**: `vfsList(dir)`, `vfsRead(path)`, `vfsWrite(path, mime, text)`, `vfsMkdir(dir)`, `vfsRemove(path)`, `vfsUsage()`.
- **Subscriptions**: `onChange((version) => ...)` returning an unsubscribe stop function.

```tsx
import { WpKernel } from "nsh-wpui";

const docs = WpKernel.vfsList("/Documents");
WpKernel.vfsWrite("/Documents/Note.txt", "text/plain", "Hello Windows Phone");

WpKernel.pushTileUpdate("outlook", {
  count: 7,
  subtitle: "Inbox updated",
  backTitle: "Team",
  backContent: "Standup in 10 minutes",
});

WpKernel.setSetting("accent", "emerald");
const stop = WpKernel.onChange((version) => {
  console.log("kernel version", version, docs.length);
});
stop();
```
