---
title: "简介"
description: "了解 nsh-wpui 的定位、Windows Phone 7/8（Metro UI）设计语言，以及基于 NSH 的 Rust 优先与 TSX 双语言架构。"
section: guides
order: 1
---

`nsh-wpui` 是基于 [NSH](https://github.com/longbridge/nsh) 构建的 Windows Phone 7/8/8.1（Metro UI）组件库与整机操作系统壳。项目提供 **142 个控件家族**，涵盖基础 UI 原语、Windows Phone Toolkit / Coding4Fun / Cimbalino 控件、Win8/WP8.1 浮层与系统壳、传感器与微图表小组件、软键盘、系统 HUD、8 首经典合成铃声、9 个系统契约选择器，以及由运行时 `AppKernel` 驱动的 21 应用整机 `WpOsShell`。

## 设计语言

`nsh-wpui` 不是给圆角卡片换皮，而是严格遵循 Windows Phone 7/8（Metro UI）的几何与排版规则：

- **锐利 `0px` 几何**：`tokens::RADIUS` 为 `0.0`，`themes/wpui.json` 将 `"radius"` 设为 `"0rem"`。卡片、磁贴、按钮、输入框、对话框与进度条均为无阴影平直角矩形。（仅 `ApplicationBar` 的圆形 `IconButton` 和 `Radio` 等原汁原味环形控件使用圆形轮廓。）
- **明确边框层级**：标准交互描边为 `tokens::BORDER`（`2.0pt`）；焦点、强调色与校验错误竖条为 `tokens::ACCENT_BAR`（`3.0pt`）；弱分隔线为 `tokens::HAIRLINE`（`1.0pt`）。
- **真 OLED 深色与纯白浅色极性**：`ThemeMode::Dark` 使用 `#000000` 背景与 `#FFFFFF` 前景；`ThemeMode::Light` 反转为 `#FFFFFF` 背景与 `#000000` 前景。高对比度强调色（`PhoneAccentBrush`）贯穿选中态、动态磁贴、焦点框与激活标题。Dark 模式输入框遵循 WP7/8 原生浅灰实心闲置块（`#FFFFFFD6`）/ 聚焦纯白底（`#FFFFFF`）+ 纯黑字（`#000000`）+ `3px` Accent 聚焦框，并统一采用官方 WP7/8 语义色板（`danger #E51400`、`warning #F09609`、`success #339933`、`info #1BA1E2`）。
- **排版主导层级**：超大 `Light`（`300`）显示标题（`96pt` Panorama 主标题、`54pt` 页面/Pivot 标题、`34pt` 分区标题）取代厚重边框，搭配 `Regular`（`400`）正文（`15pt`）、大写 `Semibold`（`600`）导语（`16pt`）、`Segoe WP` 优先于内置 `Open Sans` 的字体栈，以及用于计数器、时钟与表格的 `tabular-nums`。
- **原生动效与反馈**：反色按压反馈、2.5D 按压倾角 `Tilt`（磁贴 `±6°`，控件 `±3.5°`）、`Turnstile` / `Continuum` / `Swivel` / `Slide` / `Roll` / `Rotate` 转场，以及内置 PCM WAV 合成音效（含 `WpSound` / `WpFeedback.ringtones()` 8 首经典 Windows Phone 合成铃声）与触觉反馈。
- **单色 `currentColor` 图标**：`IconName` 暴露 **1,263** 个枚举变体，完整覆盖全部 **1,260** 个官方 `WindowsIcons`（`appbar.*.svg`）字形，并统一采用光学居中的正方形 `viewBox` 与 `fill="currentColor"`。

## Rust 优先 + TSX 双语言

`nsh-wpui` 中的所有组件、模块、枚举与载荷结构体均以 Rust 编写一次，再通过 `#[native_module("nsh-wpui")]` 导出给 TSX。两条路径共享同一棵原生渲染树：

- **Rust（默认）**：使用强类型构建器（如 `wp::wp_shell()`、`wp::pivot()`、`wp::button("save").primary()`、`wp::toggle_switch("Wi-Fi")`），具备编译期校验、`wp::with_fonts(...)` 字体内嵌，并可直接编译为桌面、移动端与 Web WASM 原生应用。
- **TSX（`nshm`）**：通过 `nsh add github:xxnuo/nsh-wpui` 安装并在 `nsh.json` 中声明依赖，即可导入强类型 JSX 组件与运行时模块（`WpTheme`、`WpIcons`、`WpFeedback`、`WpI18n`、`WpKernel`、`toast`），配有自动生成的 `.d.ts` 类型声明。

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

## 可组合应用框架或整机系统壳

你可以按需在任意层级接入 `nsh-wpui`：

1. **仅用控件**：在现有 NSH 应用中按需使用 Metro 控件（`Button`、`Input`、`Select`、`DataTable`、`Tile`、`LineChart` 等），并可配合 `<ThemeScope>` 做局部主题覆盖。
2. **应用框架**：使用 `WpShell` 组合原生 WP7/8 Metro 导航（`StatusBar`、`72pt` `ApplicationBar`、`SystemNavBar`、`Panorama`、`Pivot`、`StartScreen`、`AppList` 与 `NavigationFrame`），并可按需搭配遵循 Metro 视觉规范的跨端桌面扩展层（`Sidebar`、`Tabs`、`Hub`、`CommandBar`、`Menubar`、`Breadcrumb`、`MasterDetails`）。
3. **整机系统壳**：直接挂载 `wp::wp_os_shell()`（`<WpOsShell />`），获得基于 `AppKernel` 连通的开始屏幕、A–Z 应用列表、锁屏、操作中心、任务切换器、系统 HUD、9 个系统契约选择器与 21 个内置 Windows Phone 应用。

## 下一步

- [安装与打包](/docs/guides/installation)：在 Rust 或 TSX 项目中接入 `nsh-wpui`，并打包桌面、移动端与 Web WASM 产物。
- [主题与强调色](/docs/guides/theming)：配置 OLED 深浅模式、20 个 WP8 强调色、10 个 WP7 强调色、自定义十六进制色值与 `ThemeScope`。
- [排版与图标](/docs/guides/typography-and-icons)：查看 WP7/8 字号阶梯、`Segoe WP` + 内置 `Open Sans` + CJK 字体栈与 `WindowsIcons` 图标库。
- [系统壳与内核](/docs/guides/os-shell-and-kernel)：了解 `WpShell` 与 `WpOsShell` 的边界以及 `AppKernel` 的状态协同机制。
