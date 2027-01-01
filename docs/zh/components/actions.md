---
title: "操作控件"
description: "Windows Phone Metro 操作控件，涵盖 Button、IconButton、RepeatButton、SplitButton、DropDownButton、RoundButton、RoundToggleButton、ButtonGroup、Toggle、ToggleGroup 与 Link。"
section: components
order: 1
galleryCategory: "buttons"
---

操作控件遵循 Windows Phone 7/8 Metro UI 视觉规范：锐利 `0px` 直角、`2px` 高对比度边框、默认小写按钮文案（可通过 `preserve_case` / `preserveCase` 关闭）、反色按压反馈，以及 2.5D `press_tilt` / `control_tilt` 倾斜下陷动效。`IconButton` 默认采用 `40pt` 圆形 `2px` 描边环，与 ApplicationBar 一致。

本页覆盖 `Button`、`IconButton`、`RepeatButton`、`SplitButton`（`SplitButtonItem`）、`DropDownButton`、`RoundButton`、`RoundToggleButton`、`ButtonGroup`（`ButtonGroupSeparator`、`ButtonGroupText`）、`Toggle`、`ToggleGroup`（`ToggleGroupItem`）以及 `Link`（Rust 别名：`HyperlinkButton`）。Coding4Fun 扩展按钮另见 `src/ui/toolkit_ext.rs` 中的 `RectangularButton` 与 `OpacityToggleButton`。

## 用法

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, IconName, LinkTarget};

let fav = signal(false);
let format = signal(vec![SharedString::from("bold")]);

view()
    .flex_col()
    .gap(px(16.0))
    .child(
        view()
            .flex_row()
            .gap(px(12.0))
            .child(
                wp::button("save")
                    .primary()
                    .icon(IconName::Save)
                    .on_press(|_| { /* 处理保存 */ }),
            )
            .child(wp::button("delete").danger())
            .child(wp::icon_button(IconName::Heart, "favorite").circle()),
    )
    .child(
        wp::button_group()
            .horizontal()
            .child(wp::button_group_text("zoom"))
            .child(wp::button("-").small())
            .child(wp::button_group_separator())
            .child(wp::button("+").small()),
    )
    .child(
        wp::toggle("star")
            .pressed(move || Some(fav.get()))
            .on_change(move |v: &bool| fav.set(*v)),
    )
    .child(
        wp::toggle_group()
            .multiple(true)
            .value(move || Some(format.get()))
            .on_change(move |v: &Vec<SharedString>| format.set(v.clone()))
            .child(wp::toggle_group_item("bold", "B").preserve_case(true))
            .child(wp::toggle_group_item("italic", "I").preserve_case(true)),
    )
    .child(
        wp::link("release notes", "https://example.com")
            .open_with(LinkTarget::System),
    )
```

```tsx
import { createSignal } from "nsh";
import {
  Button,
  ButtonGroup,
  ButtonGroupSeparator,
  ButtonGroupText,
  IconButton,
  Link,
  RoundButton,
  RoundToggleButton,
  Toggle,
  ToggleGroup,
  ToggleGroupItem,
} from "nsh-wpui";

export function ActionsExample() {
  const [fav, setFav] = createSignal(false);
  const [format, setFormat] = createSignal<string[]>(["bold"]);

  return (
    <>
      <Button label="save" variant="primary" icon="save" onPress={() => {}} />
      <Button label="delete" variant="danger" />
      <IconButton icon="heart" variant="circle" label="favorite" onPress={() => {}} />
      <RoundButton icon="camera" label="snap" onPress={() => {}} />
      <RoundToggleButton icon="pin" label="pin" defaultChecked={false} onChange={() => {}} />

      <ButtonGroup orientation="horizontal">
        <ButtonGroupText text="zoom" />
        <Button label="-" size="sm" />
        <ButtonGroupSeparator />
        <Button label="+" size="sm" />
      </ButtonGroup>

      <Toggle label="star" pressed={fav()} onChange={setFav} />
      <ToggleGroup multiple value={format()} onChange={setFormat}>
        <ToggleGroupItem value="bold" label="B" preserveCase />
        <ToggleGroupItem value="italic" label="I" preserveCase />
      </ToggleGroup>

      <Link label="release notes" href="https://example.com" openWith="system" />
    </>
  );
}
```

## 共享枚举与链式简写

- `ButtonVariant`：`"default"` | `"primary"` | `"secondary"` | `"ghost"` | `"danger"` | `"link"`（通过 `wp_button_variants!` 提供 `.primary()`、`.secondary()`、`.ghost()`、`.danger()`、`.link()`）。
- `ControlSize`：`"sm"`（`Small`）| `"md"`（`Medium`，默认）| `"lg"`（`Large`）（通过 `wp_sizable!` 提供 `.small()`、`.medium()`、`.large()`）。
- `IconButtonVariant`：`"circle"`（默认）| `"default"` | `"primary"` | `"secondary"` | `"ghost"` | `"danger"` | `"square"`（`IconButtonElement` 提供 `.circle()`、`.ghost()`、`.primary()`、`.secondary()`、`.danger()`）。
- `ToggleVariant`：`"default"` | `"ghost"`。
- `LinkTarget`：`"system"`（默认）| `"app"`。

## Button

Rust 构造函数：`wp::button(label)`。高度规格：`sm`（`32pt`）、`md`（`44pt`）、`lg`（`52pt`）。

### Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `label` | `label` | `Option<SharedString>` | `None` | 按钮文本（默认小写显示，除非设置 `preserve_case`）。 |
| `variant` | `variant` | `ButtonVariant` | `Default` | 视觉变体。 |
| `size` | `size` | `ControlSize` | `Medium` | 尺寸档位（`sm`、`md`、`lg`）。 |
| `icon` | `icon` | `Option<IconName>` | `None` | 可选前置 `WindowsIcons` 图标。 |
| `preserve_case` | `preserveCase` | `bool` | `false` | 保留原始大小写。 |
| `loading` | `loading` | `bool` | `false` | 显示旋转刷新图标并阻止点击。 |
| `disabled` | `disabled` | `bool` | `false` | 禁用交互并应用 `PhoneDisabledBrush` 置灰。 |
| `selected` | `selected` | `bool` | `false` | 处于选中态（强调色填充）。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 读屏标签覆盖值。 |
| `children` | `children` | `Children` | — | 标签后的可选子元素。 |

### Events

| Rust 变体 | TSX 回调 | 载荷 | 说明 |
| --- | --- | --- | --- |
| `ButtonEvent::Press` | `onPress` | — | 指针点击/轻触或键盘 `Enter`/`Space` 激活时触发。 |
| `ButtonEvent::Click` | `onClick` | — | 与 `Press` 同步触发的兼容别名事件。 |

## IconButton

Rust 构造函数：`wp::icon_button(icon_name, label)`。尺寸规格：`sm`（`32pt`）、`md`（`40pt`）、`lg`（`48pt`）。

### Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `icon` | `icon` | `IconName` | `IconName::Add` | 单色 `WindowsIcons` 图标。 |
| `variant` | `variant` | `IconButtonVariant` | `Circle` | 圆形描边或直角方形框。 |
| `square` | `square` | `bool` | `false` | 强制使用 `0px` 方形外观。 |
| `size` | `size` | `ControlSize` | `Medium` | 尺寸档位（`sm`、`md`、`lg`）。 |
| `tooltip` | `tooltip` | `Option<SharedString>` | `None` | 悬停或聚焦提示文案。 |
| `label` | `label` | `Option<SharedString>` | `None` | 无障碍名称（回退到 `tooltip` 或图标名）。 |
| `disabled` | `disabled` | `bool` | `false` | 禁用交互并置灰。 |
| `selected` | `selected` | `bool` | `false` | 强调色填充选中态。 |
| `loading` | `loading` | `bool` | `false` | 替换为旋转等待图标并禁用按压。 |

### Events

复用 `ButtonEvent`：`Press`（`onPress`）与 `Click`（`onClick`）。

## RoundButton 与 RoundToggleButton

Coding4Fun Toolkit 独立圆形 `2px` 描边按钮（位于 `src/ui/toolkit.rs`），支持可选文字标签。

### RoundButton Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `icon` | `icon` | `Option<IconName>` | `None` | 可选图标。 |
| `label` | `label` | `Option<SharedString>` | `None` | 可选说明文本。 |
| `size` | `size` | `f32` | `44.0` | 圆环直径（pt）。 |
| `disabled` | `disabled` | `bool` | `false` | 禁用交互。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 无障碍名称覆盖值。 |

事件：`RoundButtonEvent::Press`（`onPress`）。

### RoundToggleButton Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `icon` | `icon` | `Option<IconName>` | `None` | 可选图标。 |
| `label` | `label` | `Option<SharedString>` | `None` | 可选说明文本。 |
| `checked` | `checked` | `Option<bool>` | `None` | 受控选中态。 |
| `default_checked` | `defaultChecked` | `bool` | `false` | 非受控初始选中态。 |
| `size` | `size` | `f32` | `44.0` | 圆环直径（pt）。 |
| `disabled` | `disabled` | `bool` | `false` | 禁用交互。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 无障碍名称覆盖值。 |

事件：`RoundToggleButtonEvent::Change(bool)`（`onChange(checked)`）。

## ButtonGroup

通过 `-2px` 边框重叠将子按钮、`ButtonGroupSeparator` 与 `ButtonGroupText` 拼接为直角操作条。简写方法：`.horizontal()`、`.vertical()`、`.small()`、`.medium()`、`.large()`。

### ButtonGroup Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `orientation` | `orientation` | `Axis` | `Axis::Horizontal` | 排列方向（水平或垂直）。 |
| `size` | `size` | `ControlSize` | `Medium` | 向下传播的尺寸档位。 |
| `disabled` | `disabled` | `bool` | `false` | 统一禁用组内子控件。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 分组无障碍标签。 |
| `children` | `children` | `Children` | — | 子按钮、分隔线与文本单元。 |

`ButtonGroupSeparator` 无 Props 与事件。`ButtonGroupText` 支持 `text`（`Option<SharedString>`）、`size`（`ControlSize`）和 `children`（`Children`）。

## Toggle、ToggleGroup 与 ToggleGroupItem

Rust 构造函数：`wp::toggle(label)`、`wp::toggle_group()`、`wp::toggle_group_item(value, label)`。`ToggleGroup` 支持 `.horizontal()` / `.vertical()` 及尺寸简写。

### Toggle Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `label` | `label` | `Option<SharedString>` | `None` | 显示文本。 |
| `pressed` | `pressed` | `Option<bool>` | `None` | 受控按下状态。 |
| `default_pressed` | `defaultPressed` | `bool` | `false` | 非受控初始状态。 |
| `variant` | `variant` | `ToggleVariant` | `Default` | `default`（`2px` 边框）或 `ghost`。 |
| `size` | `size` | `ControlSize` | `Medium` | 尺寸档位。 |
| `icon` | `icon` | `Option<IconName>` | `None` | 可选前置图标。 |
| `preserve_case` | `preserveCase` | `bool` | `false` | 保留原始大小写。 |
| `disabled` | `disabled` | `bool` | `false` | 禁用交互。 |
| `value` | `value` | `Option<SharedString>` | `None` | 在分组中使用的标识值。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 读屏标签。 |
| `children` | `children` | `Children` | — | 可选子元素。 |

事件：`ToggleEvent::Change(bool)`（`onChange(pressed)`）、`ToggleEvent::Press`（`onPress`）。

### ToggleGroup Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `value` | `value` | `Option<Vec<SharedString>>` | `None` | 受控选中项集合。 |
| `default_value` | `defaultValue` | `Vec<SharedString>` | `[]` | 非受控初始选中项。 |
| `multiple` | `multiple` | `bool` | `false` | 是否允许多选。 |
| `variant` | `variant` | `ToggleVariant` | `Default` | 传播到子项的外观变体。 |
| `size` | `size` | `ControlSize` | `Medium` | 传播到子项的尺寸档位。 |
| `orientation` | `orientation` | `Axis` | `Axis::Horizontal` | 排列方向。 |
| `spacing` | `spacing` | `f32` | `0.0` | 子项间距（`0.0` 时边框重叠拼接）。 |
| `disabled` | `disabled` | `bool` | `false` | 禁用全部子项。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 分组无障碍标签。 |
| `children` | `children` | `Children` | — | `ToggleGroupItem` 子元素。 |

事件：`ToggleGroupEvent::Change(Vec<SharedString>)`（`onChange(value)`）。

### ToggleGroupItem Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `value` | `value` | `SharedString` | `""` | 在 `ToggleGroupEvent::Change` 中回传的值。 |
| `label` | `label` | `Option<SharedString>` | `None` | 显示文本。 |
| `icon` | `icon` | `Option<IconName>` | `None` | 可选前置图标。 |
| `preserve_case` | `preserveCase` | `bool` | `false` | 保留原始大小写。 |
| `disabled` | `disabled` | `bool` | `false` | 禁用该选项。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 读屏标签。 |
| `children` | `children` | `Children` | — | 可选子元素。 |

## Link（`HyperlinkButton`）

Rust 构造函数：`wp::link(label, href)`。Rust 类型别名：`HyperlinkButton`。

### Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `label` | `label` | `Option<SharedString>` | `None` | 链接文字。 |
| `href` | `href` | `Option<SharedString>` | `None` | 目标 URI 或路由。 |
| `open_with` | `openWith` | `LinkTarget` | `System` | `system` 调用系统打开；`app` 交给应用回调处理。 |
| `disabled` | `disabled` | `bool` | `false` | 禁用激活。 |
| `current` | `current` | `bool` | `false` | 标记为当前页面链接。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 读屏标签。 |
| `children` | `children` | `Children` | — | 可选行内子元素。 |

### Events

| Rust 变体 | TSX 回调 | 载荷 | 说明 |
| --- | --- | --- | --- |
| `LinkEvent::Open(SharedString)` | `onOpen` | `href: string` | 打开目标链接时触发。 |
| `LinkEvent::Press` | `onPress` | — | 激活时触发。 |
| `LinkEvent::Click` | `onClick` | — | 与 `Press` 同步触发的兼容别名事件。 |

## RepeatButton、SplitButton 与 DropDownButton

来自 `src/ui/metro_controls.rs` 的 WinRT / Metro 扩展操作按钮（`wp::repeat_button()`、`wp::split_button()`、`wp::drop_down_button()`）。

### RepeatButton

长按自动连发按钮（`Windows.UI.Xaml.Controls.Primitives.RepeatButton`）：按下立即触发 `Click`，持续按住达到 `delay_ms` 后按 `interval_ms` 周期连发，带反色按压反馈与 2.5D `control_tilt`。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `label` | `label` | `Option<SharedString>` | `None` | 可选按钮显示文本。 |
| `icon` | `icon` | `Option<IconName>` | `None` | 可选前置 Windows Phone 图标。 |
| `variant` | `variant` | `ButtonVariant` | `Default` | 视觉样式变体。 |
| `delay_ms` | `delayMs` | `u32` | `400` | 按下后开始连发前的延迟（毫秒）。 |
| `interval_ms` | `intervalMs` | `u32` | `100` | 连发期间相邻两次 `Click` 的间隔（毫秒）。 |
| `disabled` | `disabled` | `bool` | `false` | 禁用按钮并立即取消连发定时器。 |
| `children` | `children` | `Children` | — | 按钮内部可选子元素。 |

事件：`RepeatButtonEvent::Click`（`onClick`）。

### SplitButton 与 DropDownButton

共享菜单项结构体 `SplitButtonItem`：`{ id, label, icon?, disabled }`（Rust 构造器：`SplitButtonItem::new(id, label).icon(...).disabled(...)`）。

- **`SplitButton`**：主操作按钮区 + `2px` 垂直分隔线 + `44pt` 下拉箭头区，展开直角 `0px` `PhoneChromeBrush` 下拉菜单。
  - Props：`label`（`SharedString`）、`icon`（`Option<IconName>`）、`variant`（`ButtonVariant`）、`items`（`Vec<SplitButtonItem>`）、`disabled`（`false`）、`open`（`Option<bool>`）。
  - 事件：`SplitButtonEvent::Click`（`onClick`）、`SplitButtonEvent::Select(SharedString)`（`onSelect(id)`）、`SplitButtonEvent::OpenChange(bool)`（`onOpenChange(open)`）。
- **`DropDownButton`**：带尾部下拉箭头的一体化操作按钮，点击展开 `0px` `PhoneChromeBrush` 下拉菜单。
  - Props：`label`（`SharedString`）、`icon`（`Option<IconName>`）、`variant`（`ButtonVariant`）、`items`（`Vec<SplitButtonItem>`）、`disabled`（`false`）、`open`（`Option<bool>`）。
  - 事件：`DropDownButtonEvent::Select(SharedString)`（`onSelect(id)`）、`DropDownButtonEvent::OpenChange(bool)`（`onOpenChange(open)`）。

```tsx
import { DropDownButton, RepeatButton, SplitButton } from "nsh-wpui";

<RepeatButton label="+1" delayMs={350} intervalMs={80} onClick={() => {}} />
<SplitButton
  label="回复"
  icon="mail"
  items={[
    { id: "reply-all", label: "全部回复", icon: "people", disabled: false },
    { id: "forward", label: "转发", icon: "share", disabled: false },
  ]}
  onClick={() => {}}
  onSelect={(id) => console.log(id)}
/>
<DropDownButton
  label="导出"
  items={[{ id: "pdf", label: "导出 PDF", disabled: false }]}
  onSelect={(id) => console.log(id)}
/>
```

## 其他工具包按钮

`src/ui/toolkit_ext.rs` 另提供两个 Coding4Fun 控件：
- `RectangularButton`：`width_px`（`70.0`）、`height_px`（`70.0`）、`icon`、`label`、`accent`（`false`）、`disabled`（`false`）；事件 `Clicked`（`onClicked`）。
- `OpacityToggleButton`：`checked`（`false`）、`unchecked_opacity`（`0.45`）、`checked_opacity`（`1.0`）、`icon`、`label`、`size_px`（`48.0`）、`disabled`（`false`）；事件 `Changed(bool)`（`onChanged(checked)`）。

## 交互说明

### 移动端触控
- 标准 `Button`（`md`）与 `Link` 强制保持 `44pt` 最小点击高度；较小的图标按钮（`IconButton`、`RoundButton`）自动补充触控热区（hit-slop）。
- 按下触发反色（`contrast_bg` / `contrast_fg`）与基于触点的 2.5D `control_tilt` / `press_tilt` 倾斜下陷，抬起或移出区域后平滑复位。

### 桌面端键盘与鼠标
- 所有操作控件均支持 `Enter` / `Space` 激活，并在键盘聚焦时显示强调色 `focus_visible` 边框。
- `ButtonGroup` 与 `ToggleGroup` 提供游走焦点：水平方向使用 `ArrowLeft` / `ArrowRight`，垂直方向使用 `ArrowUp` / `ArrowDown`，并支持 `Home` / `End` 跳转首尾。
- 悬停态渲染浅前景底色与强调色边框（`Link` 在悬停与聚焦时显示下划线）。
