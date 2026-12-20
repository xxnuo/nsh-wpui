---
title: "Installation"
description: "Set up nsh-wpui in Rust or TSX NSH projects, register bundled Metro fonts, and package for desktop, Android, iOS, and Web WASM."
section: guides
order: 2
---

`nsh-wpui` targets **NSH `0.10.1`** and Rust edition **2024**. Choose the Rust setup (default) for native binaries and full compile-time typing, or the TSX setup to consume `nsh-wpui` as an `nshm` package.

## Rust App Setup

### 1. Add Dependencies

Reference `nsh-wpui` from Git (recommended), a local workspace path, or crates.io once published:

```toml
[dependencies]
# Git dependency
nsh-wpui = { git = "https://github.com/xxnuo/nsh-wpui" }
# Or local path (for monorepos / development)
# nsh-wpui = { path = "../nsh-wpui" }
# Or crates.io version (when published)
# nsh-wpui = "0.1"
nsh-core = "0.10.1"
```

The `chart` feature (`LineChart`, `AreaChart`, `BarChart`, `PieChart`, `ChartContainer`, backed by `nsh-base/plot`) is enabled by default. Disable it if you do not need charts:

```toml
[dependencies]
nsh-wpui = { git = "https://github.com/xxnuo/nsh-wpui", default-features = false }
```

### 2. Initialize the Theme in Your Root Component

Call `wp::init()` once inside your root component body for the default true OLED Dark (`#000000`) + WP8 Cyan (`#1BA1E2`) theme, or `wp::init_with(mode, accent)` to choose a specific polarity and official WP8 accent preset:

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, ThemeMode, WpAccent};

#[component]
pub fn App() -> impl IntoElement {
    wp::init_with(ThemeMode::Dark, WpAccent::Cyan);

    wp::wp_shell()
        .safe_area(true)
        .child(
            view()
                .p(px(24.0))
                .child(wp::heading("hello metro")),
        )
}
```

You can also pass `themes/wpui.json` via `"theme"` in `nsh.json` so NSH preloads the CSS variable tokens before the first frame.

### 3. Attach Bundled Fonts with `with_fonts`

`nsh-wpui` embeds four weights of **Open Sans** (`Light` 300, `Regular` 400, `SemiBold` 600, `Bold` 700). When constructing a standalone NSH `Root` (for example in `src/main.rs`), wrap it with `nsh_wpui::with_fonts(...)` so all weights are registered before the first frame:

```rust
use nsh_core::prelude::*;

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

fn main() -> impl std::process::Termination {
    platform::run_app(
        platform::AppSource::Rust(
            nsh_wpui::with_fonts(platform::Root::of::<my_app::App>()),
        ),
        platform::AppOptions {
            title: "My WP App".to_owned(),
            app_id: "dev.example.wpapp".to_owned(),
            size: (420, 820),
            ..Default::default()
        },
    )
}
```

> If a host binary calls `wp::init()` or `Theme::apply()` without calling `with_fonts`, `nsh-wpui` runs an internal fallback (`ensure_runtime_fonts`) that registers the same four Open Sans fonts asynchronously on the active runtime. Using `with_fonts` avoids a first-frame font swap.

## TSX App Setup

### 1. Install the Package

Install `nsh-wpui` with the NSH CLI:

```sh
nsh add github:xxnuo/nsh-wpui
```

### 2. Configure `nsh.json`

Declare `nsh-wpui` in your application's `nsh.json` (and optionally point `"theme"` at `themes/wpui.json`):

```json
{
  "name": "My WP App",
  "id": "dev.example.wpapp",
  "dependencies": {
    "nsh-wpui": { "github": "xxnuo/nsh-wpui", "version": "^0.1" }
  }
}
```

For a Rust-backed NSH app (like `examples/gallery/nsh.json`), configure `"rust"`, `"root"`, `"theme"`, and `"locales"`:

```json
{
  "name": "NSH-WPUI Gallery",
  "id": "dev.wpui.nsh.gallery",
  "version": "1.0.0",
  "build": 1,
  "theme": "../../themes/wpui.json",
  "locales": ["en", "zh-CN"],
  "window": {
    "title": "NSH-WPUI Gallery",
    "defaultSize": { "width": 420, "height": 820 }
  },
  "rust": ".",
  "root": "Gallery"
}
```

### 3. Apply the Theme and Mount

Call `WpTheme.applyTheme` inside your root component before returning UI:

```tsx
import { mount } from "nsh";
import { Heading, WpShell, WpTheme } from "nsh-wpui";

export function App() {
  WpTheme.applyTheme("dark", "cyan");

  return (
    <WpShell safeArea={true}>
      <view className="p-6">
        <Heading text="hello metro" />
      </view>
    </WpShell>
  );
}

mount(() => <App />);
```

## Running the Built-In Gallery

The repository includes a pure-Rust showcase at `examples/gallery` containing the component catalog, full-bleed Panorama Hub, and full-screen 21-app `WpOsShell`:

```sh
# Native desktop (Linux / macOS / Windows)
cd examples/gallery && cargo run

# Typecheck, tests, and NSH runner
cd examples/gallery && cargo test && nsh check && nsh run
```

## Cross-Platform Packaging

Use `nsh package` to build distributable bundles for desktop, mobile, and Web WASM targets:

```sh
# Web (WebAssembly)
nsh component add web
nsh package --target web

# Android
nsh package --target android

# Desktop targets
nsh package --target linux
nsh package --target macos
nsh package --target windows
```

For iOS, run and archive via `nsh run` on macOS with Xcode installed, following NSH's platform tooling. When packaging for `wasm32-unknown-unknown` on Linux, make sure `llvm-ar` is available (for example `AR_wasm32_unknown_unknown=llvm-ar`).

## Desktop Dependency Note

On desktop Linux, macOS, and Windows binaries, keep `env_logger` or OS-only crates gated outside `wasm32` targets so WebAssembly builds stay clean:

```toml
[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
env_logger = "0.11"
```

And use `chrono` without relying on `clock` on `wasm32` (in `nsh-wpui`, `chrono`'s `clock` feature is already enabled only under `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]`).
