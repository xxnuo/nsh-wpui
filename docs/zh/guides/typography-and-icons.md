---
title: "排版与图标"
description: "Windows Phone 7/8 字号阶梯、Segoe WP + 内置 Open Sans + CJK 回退字体栈，以及包含 1,263 个变体的 WindowsIcons 图标库。"
section: guides
order: 4
---

在 Windows Phone 中，超大细体排版与锐利单色图标直接承担视觉层级，取代繁琐的装饰边框、渐变与投影。

## Windows Phone 7/8 字号阶梯（`WpTypeScale`）

`src/foundation/typography.rs` 完整定义了 WP7/8 Metro 的 8 级字号阶梯（配合 `72pt` 高度的 `ApplicationBar` 常量 `APPBAR_H`）：

| `WpTypeScale` | 字号（`pt`） | 行高（`pt`） | 字重 | 字距（`pt`） | 典型用途 |
| --- | --- | --- | --- | --- | --- |
| `Panorama` | `96.0`（`TYPE_PANORAMA`） | `102.0` | `Light` (300) | `-1.5` | 左对齐 Panorama 主标题 |
| `Header` | `54.0`（`TYPE_HEADER`） | `60.0` | `Light` (300) | `-0.8` | 页面标题与 Pivot 标签头 |
| `Subheader` | `34.0`（`TYPE_SUBHEADER`） | `40.0` | `Light` (300) | `-0.4` | Panorama 分区标题 |
| `Title` | `24.0`（`TYPE_TITLE`） | `28.0` | `Light` (300) | `-0.2` | 对话框标题、列表主文案、分组头 |
| `Subtitle` | `20.0`（`TYPE_SUBTITLE`） | `24.0` | `Normal` (400) | `0.0` | 开关标题、AppBar 菜单项、副标题 |
| `Body` | `15.0`（`TYPE_BODY`） | `20.0` | `Normal` (400) | `0.0` | 标准正文、输入框、按钮文字 |
| `Kicker` | `16.0`（`TYPE_KICKER`） | `20.0` | `SemiBold` (600) | `+0.8` | 大写 `APPLICATION TITLE` 顶部导语 |
| `Caption` | `12.0`（`TYPE_CAPTION`） | `16.0` | `Normal` (400) | `+0.1` | 辅助元数据、时间戳、计数器 |

### 显示组件与样式辅助函数

`nsh-wpui` 同时提供开箱即用的显示组件（`ui::display`，在 crate 根和 TSX 导出）与底层 `Styled` 样式辅助函数（`foundation::typography`）：

- **根导出显示组件**：`Heading`、`Subheader`、`Title`、`Subtitle`、`Body`、`Caption`、`Code` 与 `Markdown`。`TypeProps` 支持 `text`、`scale`（覆盖 `WpTypeScale`）、`numeric`（开启 `tabular-nums`）、`lowercase` 与 `uppercase`。
- **样式辅助函数（`nsh_wpui::foundation::typography::*`）**：`apply_type_ramp(el, scale)`、`panorama_title(el)`、`header(el)`、`subheader(el)`、`title(el)`、`subtitle(el)`、`body(el)`、`kicker(el)`、`caption(el)`、`line_height(pt)` 与 `reset_inherited(el)`。

> 在 crate 根命名空间中，显示组件构造函数（`body`、`caption`、`subheader`、`subtitle`、`title`）优先于同名样式函数。若需给任意 `Styled` 元素套用样式，请显式导入 `nsh_wpui::foundation::typography::{body, caption, subheader, subtitle, title}`。

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, WpTypeScale, foundation::typography};

#[component]
pub fn TypeSample() -> impl IntoElement {
    view()
        .p(px(24.0))
        .gap(px(8.0))
        .child(typography::kicker(text("settings")))
        .child(wp::heading("display"))
        .child(wp::subheader("brightness"))
        .child(wp::title("自动亮度调节"))
        .child(wp::subtitle("中"))
        .child(wp::body("根据环境光自动调整屏幕亮度。"))
        .child(wp::caption("14:32").numeric(true))
        .child(
            typography::apply_type_ramp(text("hub"), WpTypeScale::Panorama),
        )
}
```

```tsx
import { Body, Caption, Heading, Subheader, Subtitle, Title } from "nsh-wpui";

export function TypeSample() {
  return (
    <view className="p-6 gap-2">
      <Caption text="settings" uppercase={true} />
      <Heading text="display" />
      <Subheader text="brightness" />
      <Title text="自动亮度调节" />
      <Subtitle text="中" />
      <Body text="根据环境光自动调整屏幕亮度。" />
      <Caption text="14:32" numeric={true} />
    </view>
  );
}
```

## `Segoe WP` + 内置 Open Sans + CJK 字体栈

`nsh-wpui` 优先使用 `Segoe WP` 以呈现原汁原味的 Windows Phone 7/8 字体效果，同时在 crate 内直接内嵌四个字重的 `Open Sans`（`assets/fonts/OpenSans-{Light,Regular,SemiBold,Bold}.ttf`），作为 Linux、macOS、Windows、Android、iOS 与 Web WASM 上一致的跨平台回退字体。

`src/foundation/typography.rs`（以及 `tokens::font_body()`、`font_display()`、`font_mono()` 和 `themes/wpui.json`）定义的字体栈为：

- **`FONT_BODY` / `FONT_DISPLAY`**：`Segoe WP, Open Sans, Segoe UI, system-ui, PingFang SC, Microsoft YaHei UI, Microsoft YaHei, sans-serif, Noto Sans CJK SC, Noto Sans, Liberation Sans`
- **`FONT_MONO`**：`JetBrains Mono, Cascadia Code, Fira Code, Noto Sans Mono, DejaVu Sans Mono, monospace`

`FONT_DISPLAY` 与 `FONT_BODY` 指向同一字体族并搭配 `FontWeight::LIGHT`（`300`），避免跨平台字重错配。在桌面原生 `main.rs` 中调用 `nsh_wpui::with_fonts(root)` 可在首帧前完成注册；未显式调用时，`ensure_runtime_fonts()` 会在首次应用主题时通过运行时异步注册。

## 官方 `WindowsIcons` 图标库（1,263 个变体）

`src/foundation/icons_catalog.rs` 提供了 **`1,263` 个 `IconName` 枚举变体**，完整涵盖全部 **`1,260` 个官方 `WindowsIcons`（`appbar.*.svg`）** 资源（保留全部 117 个原始变体与短横线 `#[prop(rename = "...")]` 别名）。

每个图标都具备以下特性：

- **光学居中正方形 `viewBox`**：按真实图形包围盒裁剪归一化，消除原始 76×76 画布的松散留白。
- **`fill="currentColor"`**：动态继承前景色、强调色、禁用态与反色按压颜色。
- **默认尺寸 `ICON_SIZE = 20.0` pt**。
- **默认装饰性语义**：`icon()` 会设置 `accessibility_elements_hidden(true)`；独立表达语义时请使用 `labeled_icon()` 或给 `<Icon />` 传入 `label`。

### Rust 辅助函数

- `icon(IconName::Settings)`：返回继承 `currentColor` 的 `20pt` 装饰性 `Svg`。
- `labeled_icon(IconName::Settings, "Settings")`：返回带 `AccessibilityRole::Image` 与无障碍标签的 `Svg`。
- `IconName::svg_markup(self)`：输出完整的 `<svg viewBox="..." fill="currentColor">` 字符串。
- `IconName::from_name("arrow-left")`：按短横线名称大小写不敏感解析（也兼容 `"appbar.battery.3.svg"` 文件名）。
- `IconName::search("battery")`：对全部 1,263 个变体执行大小写不敏感搜索。

### `Icon` 组件与 `WpIcons` 模块

在 Rust 与 TSX 中均可使用 `Icon` 组件并搭配 `IconColor` 语义色调（`inherit`、`foreground`、`subtle`、`dim`、`accent`、`onAccent`、`danger`、`warning`、`success`、`info`），也可通过 `WpIcons` 在运行时查询完整目录：

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, IconColor, IconName, WpIcons, icon, labeled_icon};

#[component]
pub fn IconRow() -> impl IntoElement {
    let total = WpIcons::count(); // 1263
    let matches = WpIcons::search("camera".into());

    view()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .child(icon(IconName::Home))
        .child(labeled_icon(IconName::Camera, "Camera"))
        .child(wp::wp_icon(IconName::Star).size(24.0).color(IconColor::Accent))
        .child(wp::caption(format!("{total} 个图标（匹配 camera: {}）", matches.len())))
}
```

```tsx
import { Caption, Icon, WpIcons } from "nsh-wpui";

export function IconRow() {
  const total = WpIcons.count(); // 1263
  const allNames = WpIcons.all();
  const matches = WpIcons.search("camera");

  return (
    <view className="flex-row items-center gap-3">
      <Icon name="home" />
      <Icon name="camera" label="Camera" />
      <Icon name="star" size={24} color="accent" />
      <Caption text={`${total} 个图标（列表 ${allNames.length}，匹配 camera: ${matches.length}）`} />
    </view>
  );
}
```
