---
title: "Introduction"
description: "What nsh-wpui is, its Windows Phone 7/8 (Metro UI) design language, and its Rust-first + TSX dual-language architecture on NSH."
section: guides
order: 1
---

`nsh-wpui` is a Windows Phone 7/8/8.1 (Metro UI) component library and whole-system operating system shell built on [NSH](https://github.com/longbridge/nsh). It ships **142 control families** across standard UI primitives, Windows Phone Toolkit / Coding4Fun / Cimbalino controls, Win8/WP8.1 flyouts and system shells, sensor & micro-visualization gadgets, soft keyboards, system HUDs, 8 classic synthesized ringtones, 9 system contract pickers, and a drop-in 21-app `WpOsShell` backed by a runtime `AppKernel`.

## Design Language

Rather than skinning generic rounded cards, `nsh-wpui` enforces the core geometric and typographic rules of Windows Phone 7/8 (Metro UI):

- **Sharp `0px` geometry**: `tokens::RADIUS` is `0.0`, and `themes/wpui.json` sets `"radius": "0rem"`. Cards, tiles, buttons, inputs, dialogs, and progress tracks are flat rectangles with zero drop-shadows. (Only authentic circular rings such as `ApplicationBar` `IconButton`s and `Radio` buttons use circular outlines.)
- **Explicit border hierarchy**: Standard interactive outlines use `tokens::BORDER` (`2.0pt`); focus, accent, and validation error stripes use `tokens::ACCENT_BAR` (`3.0pt`); subtle dividers use `tokens::HAIRLINE` (`1.0pt`).
- **True OLED Dark and pure Light polarity**: `ThemeMode::Dark` uses `#000000` background and `#FFFFFF` foreground; `ThemeMode::Light` inverts to `#FFFFFF` background and `#000000` foreground. High-contrast accents (`PhoneAccentBrush`) drive selection, live tiles, focus rings, and active headers. Dark-mode text inputs use WP7/8 solid light-gray idle blocks (`#FFFFFFD6`) transitioning to pure white (`#FFFFFF`) on focus with `#000000` text and a `3px` Accent focus border, paired with the official WP7/8 semantic palette (`danger #E51400`, `warning #F09609`, `success #339933`, `info #1BA1E2`).
- **Typography-led hierarchy**: Oversized `Light` (`300`) display headers (`96pt` Panorama hero, `54pt` page/Pivot header, `34pt` section header) replace heavy chrome, paired with crisp `Regular` (`400`) body copy (`15pt`), uppercase `Semibold` (`600`) kickers (`16pt`), `Segoe WP` prioritized ahead of bundled `Open Sans`, and `tabular-nums` for counters, clocks, and tables.
- **Authentic motion and feedback**: Reverse-video press inversion, 2.5D press `Tilt` (`±6°` on tiles, `±3.5°` on controls), `Turnstile` / `Continuum` / `Swivel` / `Slide` / `Roll` / `Rotate` transitions, and synthesized PCM WAV UI sounds (including 8 classic synthesized Windows Phone ringtones via `WpSound` / `WpFeedback.ringtones()`) plus haptics.
- **Monochrome `currentColor` icons**: `IconName` exposes **1,263** variants covering all **1,260** official `WindowsIcons` (`appbar.*.svg`) glyphs, normalized with optically centered square `viewBox`es and `fill="currentColor"`.

## Rust-First + TSX Dual-Language

Every component, module, enum, and payload struct in `nsh-wpui` is authored once in Rust and exported through `#[native_module("nsh-wpui")]`. That gives you two first-class authoring paths over the exact same native rendering tree:

- **Rust (Default)**: Compose strongly typed builders such as `wp::wp_shell()`, `wp::pivot()`, `wp::button("save").primary()`, and `wp::toggle_switch("Wi-Fi")` with compile-time checking, `wp::with_fonts(...)` font embedding, and direct native desktop / mobile / WASM compilation.
- **TSX (`nshm`)**: Install via `nsh add github:xxnuo/nsh-wpui`, declare the dependency in `nsh.json`, and import typed JSX components and runtime modules (`WpTheme`, `WpIcons`, `WpFeedback`, `WpI18n`, `WpKernel`, `toast`) with full generated `.d.ts` declarations.

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, IconName, ThemeMode, WpAccent};

#[component]
pub fn App() -> impl IntoElement {
    wp::init_with(ThemeMode::Dark, WpAccent::Cyan);

    wp::wp_shell()
        .safe_area(true)
        .application_bar(
            wp::application_bar().child(
                wp::app_bar_button()
                    .icon(IconName::Save)
                    .label("save")
                    .on_press(|| {
                        wp::toast("Saved");
                    }),
            ),
        )
        .child(
            wp::pivot()
                .title("MY APP")
                .default_active("start")
                .child(
                    wp::pivot_item()
                        .value("start")
                        .header("start")
                        .child(
                            view()
                                .p(px(24.0))
                                .gap(px(12.0))
                                .child(wp::toggle_switch("Wi-Fi").default_checked(true))
                                .child(wp::button("save").primary()),
                        ),
                ),
        )
}
```

```tsx
import { mount, signal } from "nsh";
import {
  AppBarButton,
  ApplicationBar,
  Button,
  Pivot,
  PivotItem,
  Switch,
  WpShell,
  WpTheme,
  toast,
} from "nsh-wpui";

export function App() {
  WpTheme.applyTheme("dark", "cyan");
  const wifi = signal(true);

  return (
    <WpShell
      safeArea={true}
      applicationBar={
        <ApplicationBar>
          <AppBarButton icon="save" label="save" onPress={() => toast("Saved")} />
        </ApplicationBar>
      }
    >
      <Pivot title="MY APP" defaultActive="start">
        <PivotItem value="start" header="start">
          <view className="p-6 gap-3">
            <Switch
              label="Wi-Fi"
              checked={wifi()}
              onChange={({ checked }) => wifi.set(checked)}
            />
            <Button label="save" variant="primary" />
          </view>
        </PivotItem>
      </Pivot>
    </WpShell>
  );
}

mount(() => <App />);
```

## Composable App Chrome or Full OS Shell

You can adopt `nsh-wpui` at whichever layer your product needs:

1. **Controls only**: Use individual Metro controls (`Button`, `Input`, `Select`, `DataTable`, `Tile`, `LineChart`, and more) inside an existing NSH app, optionally scoped under `<ThemeScope>`.
2. **App chrome**: Wrap views in `WpShell` with native WP7/8 Metro navigation (`StatusBar`, `ApplicationBar` `72pt`, `SystemNavBar`, `Panorama`, `Pivot`, `StartScreen`, `AppList`, and `NavigationFrame`), or combine with the cross-platform desktop extension layer (`Sidebar`, `Tabs`, `Hub`, `CommandBar`, `Menubar`, `Breadcrumb`, `MasterDetails`) styled in flat Metro geometry.
3. **Whole-system OS shell**: Mount `wp::wp_os_shell()` (`<WpOsShell />`) to get the wired Start Screen, A–Z App List, Lock Screen, Action Center, Task Switcher, HUD overlays, 9 system contract pickers, and 21 built-in Windows Phone apps on top of `AppKernel`.

## Next Steps

- [Installation](/docs/guides/installation): Add `nsh-wpui` to a Rust or TSX project and package for desktop, mobile, and Web WASM.
- [Theming & Accents](/docs/guides/theming): Configure OLED Dark/Light modes, 20 WP8 accents, 10 WP7 accents, custom hex colors, and subtree `ThemeScope`.
- [Typography & Icons](/docs/guides/typography-and-icons): Explore the WP7/8 Type Ramp, `Segoe WP` + bundled `Open Sans` + CJK stack, and `WindowsIcons` catalog.
- [OS Shell & Kernel](/docs/guides/os-shell-and-kernel): Understand when to use `WpShell` vs `WpOsShell` and how `AppKernel` coordinates state.
