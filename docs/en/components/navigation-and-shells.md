---
title: "Navigation & Shells"
description: "WpShell, StatusBar, ApplicationBar, SystemNavBar, Panorama, Pivot, StartScreen, AppList, NavigationFrame (use_wp_nav), MasterDetails, SnapView, PipsPager, ParallaxView, Tabs, Sidebar, Breadcrumb, Pagination, Stepper, TitleBar, Menubar, and NavigationMenu."
section: components
order: 8
galleryCategory: "navigation"
---

`nsh-wpui` separates navigation into two explicit tiers while keeping all visuals unified under flat WP7/8 Metro styling:

- **WP7/8 Native Metro Navigation**: `WpShell`, `StatusBar`, `ApplicationBar` (`72pt`), `SystemNavBar`, `Panorama` (`96pt` hero), `Pivot` (`54pt` headers), `StartScreen`, and `AppList`. Prefer these controls for authentic Windows Phone mobile flows.
- **Cross-Platform Desktop Extensions**: `Sidebar`, `Tabs`, `Hub`, `CommandBar`, `Menubar`, `Breadcrumb`, `MasterDetails`, `SnapView`, `PipsPager`, `ParallaxView`, `Pagination`, `Stepper`, `TitleBar`, and `NavigationMenu`. Retained as public cross-platform APIs for desktop/tablet shells with Metro typography and flat contrast states.

This page covers all 21 navigation and shell controls plus `use_wp_nav()`. For the full drop-in OS shell hosting all 21 built-in apps, see [Built-in Apps](./builtin-apps.md).

## Usage

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, IconName, NetworkType, WpTransition, use_wp_nav};

wp::wp_shell()
    .time("09:41")
    .application_bar(
        wp::application_bar()
            .child(wp::app_bar_button().icon(IconName::Add).label("add"))
            .child(wp::app_bar_menu_item().label("settings")),
    )
    .child(
        wp::navigation_frame()
            .default_route("home")
            .transition(WpTransition::Turnstile)
            .child(
                wp::pivot()
                    .title("inbox")
                    .default_active("all")
                    .child(wp::pivot_item().header("all").value("all"))
                    .child(wp::pivot_item().header("unread").value("unread")),
            ),
    )
    .on_back(move |_| {
        if let Some(nav) = use_wp_nav() {
            nav.pop();
        }
    })
```

```tsx
import {
  AppBarButton,
  AppBarMenuItem,
  ApplicationBar,
  AppList,
  Breadcrumb,
  MasterDetails,
  Menubar,
  NavigationFrame,
  NavigationMenu,
  Pagination,
  Panorama,
  PanoramaSection,
  Pivot,
  PivotItem,
  Sidebar,
  StartScreen,
  StatusBar,
  Stepper,
  SystemNavBar,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
  TitleBar,
  WpShell,
} from "nsh-wpui";

export function NavigationExample() {
  return (
    <WpShell
      time="09:41"
      statusBar
      systemNavBar
      applicationBar={
        <ApplicationBar>
          <AppBarButton icon="add" label="add" onPress={() => {}} />
          <AppBarMenuItem label="settings" onPress={() => {}} />
        </ApplicationBar>
      }
    >
      <NavigationFrame defaultRoute="home" transition="turnstile">
        <Pivot title="inbox" defaultActive="all">
          <PivotItem header="all" value="all">
            <Tabs defaultValue="list" variant="underline">
              <TabsList>
                <TabsTrigger value="list" label="list" />
                <TabsTrigger value="grid" label="grid" />
              </TabsList>
              <TabsContent value="list" />
              <TabsContent value="grid" />
            </Tabs>
          </PivotItem>
          <PivotItem header="unread" value="unread" />
        </Pivot>
      </NavigationFrame>
    </WpShell>
  );
}
```

## WP7/8 Native Metro Chrome & Navigation

### WpShell (Rust alias: `PhoneShell`)

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `status_bar` / `system_nav_bar` | `statusBar` / `systemNavBar` | `bool` | `true` | Shows top `StatusBar` / bottom `SystemNavBar`. |
| `time` / `progress_text` | `time` / `progressText` | `Option<SharedString>` | `None` | Tray clock and progress text. |
| `indeterminate_progress` | `indeterminateProgress` | `bool` | `false` | Tray progress bar toggle. |
| `can_go_back` / `can_go_forward` | `canGoBack` / `canGoForward` | `bool` | `true` / `false` | Navigation key enablement. |
| `one_handed` / `safe_area` | `oneHanded` / `safeArea` | `Option<bool>` / `bool` | `None` / `true` | Reachability drop (`240pt`) and OS safe-area insets. |
| `application_bar` / `action_center` / `lock_screen` / `task_switcher` | camelCase | `Option<Slot>` | `None` | Pluggable chrome and HUD slots. |
| `action_center_open` / `locked` / `task_switcher_open` | camelCase | `Option<bool>` | `None` | Controlled overlay states. |

Events: `ActionCenterOpenChange(bool)`, `LockedChange(bool)`, `TaskSwitcherOpenChange(bool)`, `OneHandedChange(bool)`, `Back`, `Forward`, `Start`, `Search`.

### StatusBar

`32pt` WP `SystemTray`. `NetworkType`: `"none"` | `"edge"` | `"3g"` | `"hspa"` | `"h+"` | `"lte"` (default).
- Props: `time`, `network_type`, `signal` (`4`), `wifi` (`true`), `airplane`, `roaming`, `bluetooth`, `battery_saver`, `vibrate`, `silent`, `quiet_hours`, `driving_mode`, `location_active`, `media_playing`, `battery` (`88`), `charging`, `indeterminate_progress`, `progress_text`, `show_battery_percent`, `visible` (`true`), `children`.
- Events: `Tap`, `Pull`.

### ApplicationBar & SystemNavBar

- `ApplicationBar`: `mode` (`AppBarMode`, standard fixed `72pt` `APPBAR_H` / mini `29pt` `APPBAR_MINI_H`), `open`/`default_open`, `children`. Keeps fixed `APPBAR_H` height while expanding the menu drawer and cross-fades `10pt` lowercase button labels smoothly via drawer progress without layout shift. Event: `OpenChange(bool)`. Children: `AppBarButton` (`icon`, `label`, `disabled`, `accessibility_label`; event `Press`), `AppBarMenuItem` (`label`, `disabled`; event `Press`). Also see `AppBarToggleButton`, `AppBarSeparator`, and `CommandBar` (desktop/WinRT extension).
- `SystemNavBar`: `compact` (`false`), `can_go_back` (`true`). Events: `Back`, `TaskSwitcher` (long-press Back), `Start`, `OneHanded` (long-press Start), `Search`.

## WP7/8 Native Hubs & Launchers

- `Panorama`: 3-layer parallax (`0.18x` backdrop, `0.42x` `96pt` `TYPE_PANORAMA` title, `1.0x` sections) with cyclic snapping. Props: `title`, `active`/`default_active`, `preserve_case`, `backdrop` (`Option<Slot>`), `children`. Event: `Change(u32)` (`index`). Child `PanoramaSection`: `header`, `preserve_case`, `width` (`312.0`), `children`.
- `Pivot` (alias `LockablePivot`): `title`, `active`/`default_active`, `preserve_case`, `is_locked` (`false`), `children`. Event: `Change(SharedString)` (`active`). Child `PivotItem`: `header`, `value`, `disabled`, `children`.
- `StartScreen`: 4/6-column Live Tile grid with horizontal swipe into `AppList`. Props: `view`/`default_view` (`StartScreenView`), `editing`, `more_tiles` (`true`), `wallpaper`, `wallpaper_preset` (`Option<WpWallpaperPreset>`), `transparent_tiles`, `battery_saver` (`false`, doubles Live Tile flip intervals to simulate WP8.1 Battery Saver throttling), `launch_wave` (`true`, triggers a staggered horizontal tile launch-wave pulse on tap while emitting `Launch` immediately), `show_header`, `tiles`, `apps`, `app_list` (`Option<Slot>`), `children`. Non-selected tiles shrink to `0.88` scale and `0.75` opacity in edit mode. Events: `ViewChange(StartScreenView)`, `Launch(SharedString)`, `Unpin(SharedString)`, `Resize(SharedString, StartTileSize)`, `Reorder { id, to_index }`, `FolderToggle(SharedString)`, `Pin(SharedString)`, `EditingChange(bool)`.
- `AppList`: A–Z grouped launcher with `"new"` group and JumpList overlay. Props: `apps`, `query`, `searchable` (`true`), `collapsible_search`, `show_pin_button` (`true`), `children`. Events: `Launch`, `PinToStart`, `Rate`, `Uninstall`, `QueryChange`, `Jump`.

## Routing & Cross-Platform Desktop Extensions

### NavigationFrame & `use_wp_nav()`

`use_wp_nav() -> Option<WpNavController>` reads the nearest `NavigationFrame` context, exposing `stack()` / `forward_stack()` and navigation actions (`push`, `pop`, `go_forward`, `replace`, `go_home`).

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `route` / `default_route` | `route` / `defaultRoute` | `Option<SharedString>` / `SharedString` | `None` / `"home"` | Active route identifier. |
| `transition` | `transition` | `WpTransition` | default | `turnstile`, `continuum`, `swivel`, `slide`, or `none`. |
| `enable_gestures` | `enableGestures` | `bool` | `true` | Edge-swipe back/forward & mouse side buttons. |
| `enable_shortcuts` | `enableShortcuts` | `bool` | `true` | Android back press & desktop `Alt+Left`/`Alt+Right`. |
| `children` | `children` | `Children` | — | Viewport content. |

Events: `Navigate(SharedString)` (`route`), `StackChange(Vec<SharedString>)` (`stack`), `Back`, `Forward`.

### Cross-Platform Desktop Extensions (`MasterDetails`, `Tabs`, `Sidebar`, `Menubar`, `Breadcrumb`, `Hub`, `CommandBar`)

> These controls form the cross-platform desktop/tablet extension layer rather than native WP7/8 phone chrome. They keep full public API compatibility while rendering with flat Metro geometry and typography.

- `MasterDetails`: responsive split pane (`breakpoint = 720.0`, `master_width = 300.0`, `master`, `detail`, `detail_title`, `empty_detail`). Events: `DetailOpenChange(bool)`, `Back`.
- `SnapView` (`src/ui/metro_shell.rs`): Windows 8 Metro side-docked / 50-50 split shell with classic `22pt` vertical divider, 3-dot grab handle, drag-to-snap, and quick-switch buttons. `SnapMode`: `"full"` | `"snappedLeft"` (default) | `"snappedRight"` | `"split50"`.
  - Props: `mode` (`Option<SnapMode>`), `default_mode` (`SnapMode::SnappedLeft`), `snapped_width` (`320.0`), `show_divider_controls` (`true`), `primary_title`, `snapped_title`, `snapped` (`Option<Slot>`), `children`.
  - Event: `SnapViewEvent::ModeChange(SnapMode)` (`onModeChange(mode)`).
- `PipsPager` (`src/ui/metro_controls.rs`): Metro minimal page indicator pips with sliding window and optional prev/next arrows. `PipsPagerOrientation`: `"horizontal"` (default) | `"vertical"`.
  - Props: `number_of_pages` (`5`), `selected_page_index` (`Option<u32>`), `default_selected_page_index` (`0`), `max_visible_pips` (`7`), `orientation` (`PipsPagerOrientation`), `show_buttons` (`true`).
  - Event: `PipsPagerEvent::SelectedIndexChanged(u32)` (`onSelectedIndexChanged(index)`).
- `ParallaxView` (`src/ui/metro_controls.rs`): general Metro parallax container translating its `backdrop` slot by `-scroll * ratio` (clamped by `max_shift`) behind foreground content.
  - Props: `ratio` (`0.25`), `scroll_x` (`0.0`), `scroll_y` (`0.0`), `max_shift` (`120.0`), `backdrop` (`Option<Slot>`), `children`.
- `Tabs`: `value`/`default_value`, `variant` (`TabsVariant`; shorthands `.underline()`, `.segmented()`), `size` (`wp_sizable!`), `accessibility_label`, `children`. Event: `Change(SharedString)`. Parts: `TabsList`, `TabsTrigger`, `TabsContent`, `Tab`.
- `Sidebar`: Metro collapsible `SplitView` navigation pane (`value`/`default_value`, `open`/`default_open`, `width = 224.0`, `compact_width = 48.0`, `header`, `footer`, `accessibility_label`, `children`). Events: `Change(SharedString)`, `OpenChange(bool)`. Parts: `SidebarSection`, `SidebarItem`, `SidebarHeader`, `SidebarFooter`, `SidebarTrigger`.
- `Breadcrumb`: landmark wrapper with `BreadcrumbList`, `BreadcrumbItem`, `BreadcrumbLink`, `BreadcrumbPage`, `BreadcrumbSeparator`, `BreadcrumbEllipsis`.
- `Pagination`: `page`/`default_page`, `total_pages` (`1`), `visible_pages` (`7`), `disabled`, `accessibility_label`, `children`. Event: `Change(u32)`. Parts: `PaginationContent`, `PaginationItem`, `PaginationLink`, `PaginationPrevious`, `PaginationNext`, `PaginationEllipsis`.
- `Stepper`: `step`/`default_step`, `orientation` (`Axis::Horizontal`), `selectable`, `children`. Event: `Change(u32)`. Child: `StepperItem`.
- `TitleBar`: `title`, `icon`, `children` (desktop dragging + safe window-button insets).
- `Menubar`: horizontal bar with `MenubarMenu`, `MenubarTrigger`, `MenubarContent`, `MenubarItem`, `MenubarCheckboxItem`, `MenubarSeparator`.
- `NavigationMenu`: landmark bar with `NavigationMenuList`, `NavigationMenuItem`, `NavigationMenuTrigger`, `NavigationMenuContent`, `NavigationMenuLink`.

## Interaction Notes

### Mobile Touch
- `Panorama`, `Pivot`, and `StartScreen` respond to horizontal touch swipes with velocity snapping; `StatusBar` emits `Tap` and `Pull` to open `ActionCenter`.
- `SystemNavBar` maps long-press Back to `TaskSwitcher` and long-press Start to `OneHanded` reachability mode.
- `NavigationFrame` handles Android system `on_back_press` / predictive `on_back_progress` and edge-swipe gestures.

### Desktop Keyboard & Mouse
- `NavigationFrame` listens for `Alt+Left` / `Alt+Right` and mouse Back/Forward side buttons.
- `Tabs`, `Menubar`, and `NavigationMenu` provide keyboard focus traversal; `Sidebar` collapses cleanly to its `48pt` compact icon rail.
