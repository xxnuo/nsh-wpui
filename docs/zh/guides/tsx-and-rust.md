---
title: "TSX 与 Rust 双语言开发指南"
description: "Rust 与 TSX 双语言编写规范：受控与非受控属性、响应式闭包与 signal、构建器简写、Slot 插槽、事件载荷、运行时模块与自动生成的 .d.ts 类型。"
section: guides
order: 8
---

`nsh-wpui` 延续 `nsh-shadcn` 的双语言架构：每个组件仅在 Rust 中用 `#[component]`、`#[derive(Props)]`、`#[derive(Event)]`、`#[derive(PropEnum)]` 与 `#[derive(JsObject)]` 编写一次，再通过 `#[native_module("nsh-wpui")]` 导出为 TSX 组件并生成 TypeScript 声明文件。

## 命名与映射规则

| 概念 | Rust | TSX |
| --- | --- | --- |
| 组件 | `wp::button("save")` / `ToggleSwitch` / `WpShell` | `<Button label="save" />` / `<Switch />` / `<WpShell />` |
| 属性名 | `snake_case`（如 `default_checked`、`application_bar`） | `camelCase`（如 `defaultChecked`、`applicationBar`） |
| `PropEnum` 变体 | `WpAccent::Cyan`、`ControlSize::Small`（`#[prop(rename = "sm")]`） | `"cyan"`、`"sm"` |
| 事件处理 | `.on_change(move \|v: &bool\| ...)` / `.on_press(...)` | `onChange={({ checked }) => ...}` / `onPress={() => ...}` |
| 模块调用 | `wp::set_mode(ThemeMode::Light)` | `WpTheme.setMode("light")` |
| Toast 调用 | `wp::toast("Saved")` | `toast("Saved")` 或 `toast({ title: "Saved", kind: "success" })` |

## 受控与非受控属性

交互控件成对提供初始值与受控值属性，方便按需管理局部状态或状态提升：

- **非受控**：传入 `default_*`（`default_checked`、`default_active`、`default_open`、`default_route`、`default_view`、`default_flipped`、`default_locked`），由组件内部维护状态。
- **受控**：传入 `Option<T>` 值属性（`checked`、`active`、`open`、`route`、`view`、`flipped`、`locked`），并在对应的 `on_*_change` / `on_navigate` 回调中写回新值。

```rust
use nsh_core::prelude::*;
use nsh_wpui as wp;

#[component]
pub fn SwitchPair() -> impl IntoElement {
    let wifi = signal(true);

    view()
        .gap(px(12.0))
        // 非受控：组件内部维护状态
        .child(wp::toggle_switch("Bluetooth").default_checked(true))
        // 受控：绑定到外部 signal
        .child(
            wp::toggle_switch("Wi-Fi")
                .checked(move || Some(wifi.get()))
                .on_change(move |v: &bool| wifi.set(*v)),
        )
}
```

```tsx
import { signal } from "nsh";
import { Switch } from "nsh-wpui";

export function SwitchPair() {
  const wifi = signal(true);

  return (
    <view className="gap-3">
      {/* 非受控 */}
      <Switch label="Bluetooth" defaultChecked={true} />
      {/* 受控 */}
      <Switch
        label="Wi-Fi"
        checked={wifi()}
        onChange={({ checked }) => wifi.set(checked)}
      />
    </view>
  );
}
```

## Rust 响应式闭包与 TSX `signal()`

在 Rust 中，`Prop<T>` 同时接受静态值与响应式闭包（`move || sig.get()`）；在 TSX 中，NSH 信号作为函数调用（`wifi()`）传入 JSX 属性，依赖追踪自动完成：

- **Rust**：`Prop<Option<bool>>` 传入 `move || Some(open.get())`；颜色闭包前先捕获 `let t = wp::scoped_theme();`（如 `.bg(move || t.surface())`）。
- **TSX**：传入 `open={open()}`，并通过 `open.set(next)` 更新。

> 若组件可能置于 `<ThemeScope>` 内，切勿在 Rust 响应式闭包中直接读取 `tokens::*`。请先在组件函数体同步捕获 `let t = wp::scoped_theme();`。

## Rust 构建器简写

`src/foundation/shorthand.rs` 定义了共享枚举（`ControlSize`、`ButtonVariant`）与流式简写宏，减少样板代码：

- **变体简写（`wp_button_variants!`）**：`ButtonElement` 提供 `.primary()`、`.secondary()`、`.ghost()`、`.danger()`、`.link()`（另有 `wp::button_ghost`、`wp::button_danger`、`wp::button_link`）。
- **尺寸简写（`wp_sizable!`）**：在 `ButtonElement`、`IconButtonElement`、`ButtonGroupElement`、`ButtonGroupTextElement`、`ToggleElement`、`ToggleGroupElement`、`RatingElement`、`BadgeElement`、`FilterChipElement`、`InputElement`、`TextareaElement`、`PasswordBoxElement`、`InputGroupElement`、`NumberInputElement`、`ComboboxElement`、`TabsElement`、`SelectElement`、`NativeSelectElement`、`DatePickerElement`、`TimePickerElement` 上提供 `.small()`（`"sm"`）、`.medium()`（`"md"`）、`.large()`（`"lg"`）。
- **`IconButtonElement` 变体简写**：`.circle()`、`.ghost()`、`.primary()`、`.secondary()`、`.danger()`。
- **方向简写**：`ButtonGroupElement`（及 `wp_axis_shorthands!`）提供 `.horizontal()`、`.vertical()`。
- **快捷构造函数**：`wp::button(label)`、`wp::icon_button(icon, label)`、`wp::toggle_switch(label)`、`wp::heading(text)`、`wp::subheader(text)`、`wp::title(text)`、`wp::subtitle(text)`、`wp::body(text)`、`wp::caption(text)`、`wp::code(text)`、`wp::markdown(src)`、`wp::wp_icon(name)`、`wp::badge(label)`、`wp::filter_chip(label)`、`wp::kbd(key)`、`wp::shortcut(keys)`、`wp::avatar(name)`、`wp::panel(title)`、`wp::empty_state(title)`。

## `Slot` 插槽属性

具名子区域在 Rust 中为 `Prop<Option<Slot>>`，在 TSX 中直接传入 JSX 元素：

| 组件 | Rust 构建器 | TSX 属性 |
| --- | --- | --- |
| `WpShell` | `.application_bar(...)`、`.action_center(...)`、`.lock_screen(...)`、`.task_switcher(...)` | `applicationBar`、`actionCenter`、`lockScreen`、`taskSwitcher` |
| `Panorama` | `.backdrop(...)` | `backdrop` |
| `StartScreen` | `.app_list(...)` | `appList` |
| `WpOsShell` | `.gallery_slot(...)` | `gallerySlot` |

## 事件载荷（`#[args(...)]`）

`#[derive(Event)]` 枚举的每个变体都会映射为一个 TSX 回调属性。带 `#[args(name)]` 注解的载荷在 TSX 中以可解构对象传入，在 Rust 中以引用传入：

```rust
// Rust: 变体 ActionCenterOpenChange(bool) 标注 #[args(open)]
wp::wp_shell()
    .action_center_open(move || Some(ac_open.get()))
    .on_action_center_open_change(move |v: &bool| ac_open.set(*v))
    .on_back(move || handle_back())
```

```tsx
// TSX: 解构 #[args(...)] 指定的字段名
<WpShell
  actionCenterOpen={acOpen()}
  onActionCenterOpenChange={({ open }) => acOpen.set(open)}
  onBack={() => handleBack()}
/>
```

无载荷变体（如 `Press`、`Click`、`Back`、`Forward`、`Start`、`Search`、`Unlock`）在 Rust 与 TSX 中均不接受参数。

## 运行时模块与扁平导出

`#[native_module("nsh-wpui")]` 在组件之外注册了五个运行时模块：

- **`WpTheme`**：`applyTheme`、`setMode`、`setAccent`、`setCustomAccent`（返回 `Promise<void>`）、`current`、`onChange`。
- **`WpIcons`**：`count`、`all`、`search`。
- **`WpFeedback`**：`playSound`、`playDtmf`、`haptic`、`setEnabled`、`ringtones`（8 首经典 Windows Phone 合成铃声）。
- **`WpI18n`**：`current`、`set`、`followSystem`、`available`、`isRtl`、`text`。
- **`WpKernel`**：`apps`、`installedApps`、`install`、`uninstall`、`launch`、`goHome`、`goBack`、`running`、`backstack`、`getSetting`、`setSetting`、`pushTileUpdate`、`notify`、`notifications`、`dismissNotification`、`clearNotifications`、`vfsList`、`vfsRead`、`vfsWrite`、`vfsMkdir`、`vfsRemove`、`vfsUsage`、`onChange`。
- **扁平 Toast 导出（`#[module(flat)]`）**：`toast(toast)`、`dismissToast(id)`、`dismissAllToasts()`、`TOAST_TIMEOUT`。

## 自动生成的 `.d.ts` 类型声明

TypeScript 类型定义直接由 Rust 注册表生成（需启用 `nsh-core` 的 `declarations` 特性，已在 `[dev-dependencies]` 中配置）：

```rust
let dts: String = nsh_core::element::declarations(&nsh_wpui::registry(), &[]);
```

`tests/exports.rs` 在测试中持续校验以下不变量：

- 每个导出组件、`*Props` 结构体与字段、`*Event` 枚举与变体、`PropEnum`、`JsObject` 都必须具备 Rust `///` 文档注释（它们会直接生成为 `.d.ts` 中的 JSDoc）。
- `CONTROLS.md` 中的每一行控件（#1–#142）均出现在生成的 `.d.ts` 中。
- 全部 20 个 `WpAccent` 变体、`ThemeMode`、`WpTheme`、`WpIcons`、`WpFeedback`、`WpKernel` 与 `toast` 导出签名与预期完全一致。
