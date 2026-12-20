---
title: "安装与打包"
description: "在 Rust 或 TSX NSH 项目中接入 nsh-wpui，注册内置 Metro 字体，并打包桌面、Android、iOS 与 Web WASM 目标。"
section: guides
order: 2
---

`nsh-wpui` 面向 **NSH `0.10.1`** 与 Rust **2024 edition**。默认推荐 Rust 方式以获得原生二进制与完整编译期类型检查；也可以使用 TSX 方式作为 `nshm` 包引入。

## Rust 应用配置

### 1. 添加依赖

可通过 Git（推荐）、本地路径或发布后的 crates.io 引入 `nsh-wpui`：

```toml
[dependencies]
# Git 依赖
nsh-wpui = { git = "https://github.com/xxnuo/nsh-wpui" }
# 或本地路径（monorepo / 开发调试）
# nsh-wpui = { path = "../nsh-wpui" }
# 或 crates.io 版本（发布后）
# nsh-wpui = "0.1"
nsh-core = "0.10.1"
```

`chart` 特性（`LineChart`、`AreaChart`、`BarChart`、`PieChart`、`ChartContainer`，底层依赖 `nsh-base/plot`）默认开启。不需要图表时可关闭：

```toml
[dependencies]
nsh-wpui = { git = "https://github.com/xxnuo/nsh-wpui", default-features = false }
```

### 2. 在根组件初始化主题

在根组件函数体内调用一次 `wp::init()` 以应用默认真 OLED 深色（`#000000`）+ WP8 蓝青（`#1BA1E2`）主题，或调用 `wp::init_with(mode, accent)` 指定极性与官方 WP8 强调色：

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

也可以在 `nsh.json` 的 `"theme"` 字段中指向 `themes/wpui.json`，让 NSH 在首帧前预加载 CSS 变量令牌。

### 3. 通过 `with_fonts` 挂载内置字体

`nsh-wpui` 内嵌了四个字重的 **Open Sans**（`Light` 300、`Regular` 400、`SemiBold` 600、`Bold` 700）。在独立桌面程序（如 `src/main.rs`）构造 NSH `Root` 时，使用 `nsh_wpui::with_fonts(...)` 包裹以确保首帧前完成字体注册：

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

> 若宿主二进制仅调用 `wp::init()` 或 `Theme::apply()` 而未调用 `with_fonts`，库内部会触发兜底机制（`ensure_runtime_fonts`），在当前运行时异步注册这四个 Open Sans 字重；显式调用 `with_fonts` 可避免首帧字体闪烁。

## TSX 应用配置

### 1. 安装依赖包

通过 NSH CLI 安装 `nsh-wpui`：

```sh
nsh add github:xxnuo/nsh-wpui
```

### 2. 配置 `nsh.json`

在应用根目录的 `nsh.json` 中声明依赖（也可按需指定 `"theme"`）：

```json
{
  "name": "My WP App",
  "id": "dev.example.wpapp",
  "dependencies": {
    "nsh-wpui": { "github": "xxnuo/nsh-wpui", "version": "^0.1" }
  }
}
```

对于 Rust 驱动的 NSH 应用（如 `examples/gallery/nsh.json`），可配置 `"rust"`、`"root"`、`"theme"` 与 `"locales"`：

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

### 3. 应用主题并挂载

在根组件返回 JSX 前调用 `WpTheme.applyTheme`：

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

## 运行内置 Gallery 示例

仓库内置了纯 Rust 示例 `examples/gallery`，包含组件目录、全出血 Panorama Hub 以及完整的 21 应用 `WpOsShell`：

```sh
# 桌面原生运行（Linux / macOS / Windows）
cd examples/gallery && cargo run

# 检查、测试并通过 NSH CLI 运行
cd examples/gallery && cargo test && nsh check && nsh run
```

## 跨平台打包

使用 `nsh package` 构建桌面、移动端与 Web WASM 分发产物：

```sh
# Web (WebAssembly)
nsh component add web
nsh package --target web

# Android
nsh package --target android

# 桌面平台
nsh package --target linux
nsh package --target macos
nsh package --target windows
```

iOS 平台可在安装 Xcode 的 macOS 环境下通过 `nsh run` 运行与归档。在 Linux 上打包 `wasm32-unknown-unknown` 时，请确保环境中有 `llvm-ar`（例如设置 `AR_wasm32_unknown_unknown=llvm-ar`）。

## 桌面与 WASM 依赖注意事项

在桌面二进制中，请将 `env_logger` 等仅非 WASM 依赖放在 `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]` 下，以保证 WebAssembly 构建干净：

```toml
[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
env_logger = "0.11"
```

在 `wasm32` 上不要依赖 `chrono` 的 `clock` 特性（`nsh-wpui` 自身已将该特性限定在非 `wasm32` 目标）。
