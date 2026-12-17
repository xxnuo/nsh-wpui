# nsh-wpui

Windows Phone (Metro / WP7 / WP8 / WP8.1) UI component library and whole-system shell for NSH (Rust + TSX).

- **True OLED Dark (`#000000`) & Light (`#FFFFFF`)** dual themes with **20 official WP8 Accents**, **10 WP7 Accents**, and custom hex injection (`WpTheme` / `Theme`).
- **Authentic Metro Geometry & Motion**: `0px` sharp corners, `2px` control borders, `3px` accent/error bars, `currentColor` monochrome `WindowsIcons`, Reverse-Video + Tilt press feedback, and `Turnstile` / `Continuum` / `Swivel` / `Slide` transitions.
- **Whole-System Shell**: `WpShell`, `StatusBar`, `ActionCenter`, `LockScreen`, `StartScreen`, `AppList`, `TaskSwitcher`, `NavigationFrame`, `ApplicationBar`, and `SystemNavBar`.
- **Full Control Coverage**: 53 control families across actions, display, feedback, forms, choices, pickers, navigation, data, messaging, charts, overlays, and menus. See [`CONTROLS.md`](./CONTROLS.md).

## TSX Quick Start

Add `nsh-wpui` and its theme in `nsh.json`:

```json
{
  "name": "My WP App",
  "id": "dev.example.wpapp",
  "theme": "node_modules/nsh-wpui/themes/wpui.json",
  "dependencies": {
    "nsh-wpui": { "path": "../.." }
  }
}
```

### Whole-System Shell (`WpShell`)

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
      <Pivot title="MY APP">
        <PivotItem header="start">
          <TileGrid columns={4}>
            <Tile title="Mail" size="medium" mode="flip" icon="mail" count={3} onPress={() => toast("Mail")} />
          </TileGrid>
        </PivotItem>
      </Pivot>
    </WpShell>
  );
}

mount(() => <App />);
```

### Individual Components & Subtree ThemeScope

```tsx
import { Button, Switch, ThemeScope } from "nsh-wpui";

export function SettingsSnippet() {
  return (
    <ThemeScope mode="light" accent="emerald">
      <Switch label="Wi-Fi" defaultChecked showStateLabel />
      <Button label="save" variant="primary" />
    </ThemeScope>
  );
}
```

## Rust Quick Start

Add to `Cargo.toml`:

```toml
[dependencies]
nsh-wpui = "0.1"
nsh-core = "0.9"
```

Use `wp::init()` in your root component:

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, IconName, ThemeMode, WpAccent};

#[component]
pub fn App() -> impl IntoElement {
    wp::init_with(ThemeMode::Dark, WpAccent::Cyan);

    wp::wp_shell()
        .application_bar(
            wp::application_bar()
                .child(wp::app_bar_button().icon(IconName::Save).label("save")),
        )
        .child(
            wp::pivot()
                .title("MY APP")
                .child(
                    wp::pivot_item()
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

## Example

- **NSH-WPUI Gallery** (WP8.1 OS shell + 21 built-in apps + 105-control & 1,263-icon catalog): `cd examples/gallery && nsh check && nsh test && nsh run`
