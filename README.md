# nsh-wpui

[![nsh-wpui — Windows Phone (Metro & Modern UI) for NSH](./website/public/banner.png)](https://xxnuo.github.io/nsh-wpui/)

Windows Phone (Metro & Modern UI) component library and whole-system operating system shell for NSH (**Rust first**, plus TSX bindings).

- **Live Gallery (WASM)**: [https://xxnuo.github.io/nsh-wpui/gallery](https://xxnuo.github.io/nsh-wpui/gallery)
- **Documentation & Theme Studio**: [https://xxnuo.github.io/nsh-wpui/](https://xxnuo.github.io/nsh-wpui/)
- **LLM Reference (`llms.txt`)**: [https://xxnuo.github.io/nsh-wpui/llms.txt](https://xxnuo.github.io/nsh-wpui/llms.txt)

- **True OLED Dark (`#000000`) & Light (`#FFFFFF`)** dual themes with **20 official WP8 Accents**, **10 WP7 Accents**, and custom hex injection (`Theme` / `WpTheme`).
- **Authentic Metro & Modern UI Geometry & Motion**: `0px` sharp corners, `2px` control borders, `3px` accent/error bars, `currentColor` monochrome `WindowsIcons` (1,263 glyphs), Reverse-Video + Tilt press feedback, and `Turnstile` / `Continuum` / `Swivel` / `Slide` transitions.
- **Whole-System OS Shell**: `WpOsShell` (Start Screen, A-Z App List, Action Center, Lock Screen, Task Switcher, Volume/Power/Cortana/Call/OOBE HUDs, 9 system contract pickers, and 21 built-in Windows Phone apps) alongside composable primitives (`WpShell`, `StatusBar`, `ApplicationBar`, `SystemNavBar`, `Panorama`, `Pivot`).
- **Full Control Coverage**: 53 control families across actions, display, feedback, forms, choices, pickers, navigation, data, media, maps, camera, ink, charts, overlays, and menus. See [`CONTROLS.md`](./CONTROLS.md).

## Rust Quick Start (Default)

Add to `Cargo.toml`:

```toml
[dependencies]
nsh-wpui = { git = "https://github.com/xxnuo/nsh-wpui" }
nsh-core = "0.10.1"
```

Use `wp::init()` (or `wp::init_with`) in your root component:

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, IconName, ThemeMode, WpAccent};

#[component]
pub fn App() -> impl IntoElement {
    wp::init_with(ThemeMode::Dark, WpAccent::Cyan);

    wp::wp_shell()
        .safe_area(true)
        .application_bar(
            wp::application_bar()
                .child(wp::app_bar_button("save", IconName::Save)),
        )
        .child(
            wp::pivot()
                .default_active("controls")
                .child(
                    wp::pivot_item()
                        .value("controls")
                        .header("controls")
                        .child(
                            view()
                                .p(px(24.0))
                                .gap(px(12.0))
                                .child(wp::toggle_switch("Wi-Fi").default_checked(true))
                                .child(wp::button("save").primary().on_press(|| {
                                    wp::toast("Saved");
                                })),
                        ),
                ),
        )
}
```

Or mount the complete 21-app Windows Phone (Metro & Modern UI) OS shell directly:

```rust
wp::wp_os_shell().show_hardware_strip(true)
```

## TSX Quick Start

Install via NSH CLI:

```sh
nsh add github:xxnuo/nsh-wpui
```

And configure your app's `nsh.json`:

```json
{
  "name": "My WP App",
  "id": "dev.example.wpapp",
  "dependencies": {
    "nsh-wpui": { "github": "xxnuo/nsh-wpui", "version": "^0.1" }
  }
}
```

```tsx
import { mount, signal } from "nsh";
import {
  ActionCenter,
  AppBarButton,
  ApplicationBar,
  LockScreen,
  Pivot,
  PivotItem,
  Tile,
  TileGrid,
  WpShell,
  WpTheme,
  toast,
} from "nsh-wpui";

export function App() {
  WpTheme.applyTheme("dark", "cyan");
  const acOpen = signal(false);
  const locked = signal(false);

  return (
    <WpShell
      actionCenterOpen={acOpen()}
      onActionCenterOpenChange={({ open }) => acOpen.set(open)}
      locked={locked()}
      onLockedChange={({ locked: next }) => locked.set(next)}
      actionCenter={<ActionCenter open={acOpen()} onOpenChange={({ open }) => acOpen.set(open)} />}
      lockScreen={<LockScreen locked={locked()} onLockedChange={({ locked: next }) => locked.set(next)} />}
      applicationBar={
        <ApplicationBar>
          <AppBarButton icon="moon" label="theme" onPress={() => WpTheme.setMode("light")} />
          <AppBarButton icon="lock" label="lock" onPress={() => locked.set(true)} />
        </ApplicationBar>
      }
    >
      <Pivot title="MY APP" defaultActive="start">
        <PivotItem value="start" header="start">
          <TileGrid columns={2}>
            <Tile title="Mail" size="medium" icon="mail" count={3} onPress={() => toast("Mail")} />
          </TileGrid>
        </PivotItem>
      </Pivot>
    </WpShell>
  );
}

mount(() => <App />);
```

## Windows Phone Selection Control Guidelines

Windows Phone (WP7/WP8) and UWP did not ship a native iOS-style joined segmented picker. Choose controls by intent:

| Scenario | Recommended Control | Notes |
| --- | --- | --- |
| Binary on/off setting | `Switch` (`ToggleSwitch`) / `Checkbox` | Immediate toggle or form opt-in |
| Compact single-choice setting | `ListPicker` (`Select`) | Expands inline for `<= 5` items, full-screen for `> 5` |
| 2–7 visible mutually exclusive choices | `RadioGroup` + `Radio` | Keeps all options scannable without opening a picker |
| Peer view switching | `Pivot` / `Panorama` / `Tabs` | Content navigation, not option values |
| Toolbar toggle commands | `Toggle` / `ToggleGroup` | Commands like formatting or alignment (not settings forms) |

## Examples

- **NSH-WPUI Gallery (`examples/gallery` — Default Pure Rust)**: Un-nested showcase separating the 10-category Component Catalog, full-bleed Panorama Hub, and full-screen Windows Phone OS Shell (`WpOsShell` + 21 built-in apps).
  - Run natively on desktop (Linux/macOS/Windows): `cd examples/gallery && cargo run`
  - Run / verify via NSH CLI: `cd examples/gallery && cargo test && nsh check && nsh run`
