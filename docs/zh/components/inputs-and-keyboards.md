---
title: "输入与键盘"
description: "Input、SearchBox、PhoneTextBox、PasswordBox、Textarea、NumberInput、OtpInput（InputOtp）、Combobox（AutoCompleteBox）、Field、InputGroup、SpeechTextBox、ChatBubbleTextBox、WordFlowKeyboard、PhoneDialerPad 与 PinPad。"
section: components
order: 4
galleryCategory: "inputs"
---

Metro 输入框在聚焦时切换至高对比背景（`input_idle` -> `input_bg`），配有 `2px` 边框与校验失败时的 `3px` 错误色条，并可与原汁原味的 Windows Phone 软键盘面板（`WordFlowKeyboard`、`PhoneDialerPad`、`PinPad`）配合使用。

本页覆盖 `Input`、`SearchBox`、`PhoneTextBox`、`PasswordBox`、`Textarea`、`NumberInput`、`OtpInput`（Rust 别名：`InputOtp`）、`Combobox`（Rust 别名：`AutoSuggestBox`、`AutoCompleteBox`）、`Field` 系列、`InputGroup` 系列、`SpeechTextBox`、`ChatBubbleTextBox`、`WordFlowKeyboard`、`PhoneDialerPad` 和 `PinPad`。

## 用法

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, ComboboxFilterMode, IconName, SelectItem};

let name = signal(SharedString::from(""));
let secret = signal(SharedString::from(""));
let pin = signal(SharedString::from(""));

view()
    .flex_col()
    .gap(px(16.0))
    .child(
        wp::field()
            .label("display name")
            .required(true)
            .child(
                wp::input()
                    .placeholder("type your name")
                    .value(move || Some(name.get()))
                    .on_change(move |v: &SharedString| name.set(v.clone())),
            ),
    )
    .child(
        wp::phone_text_box()
            .label("status")
            .hint("what's happening?")
            .action_icon(IconName::Send)
            .length_indicator_visible(true)
            .displayed_max_length(140),
    )
    .child(
        wp::password_box()
            .placeholder("password")
            .value(move || Some(secret.get()))
            .on_change(move |v: &SharedString| secret.set(v.clone())),
    )
    .child(wp::otp_input().length(6).masked(false))
    .child(
        wp::combobox()
            .placeholder("search city")
            .minimum_prefix_length(1)
            .filter_mode(ComboboxFilterMode::Contains)
            .items(vec![
                SelectItem::new("sea", "Seattle"),
                SelectItem::new("red", "Redmond"),
            ]),
    )
    .child(
        wp::pin_pad()
            .title("enter PIN")
            .min_length(4)
            .max_length(6)
            .on_submit(move |p: &SharedString| pin.set(p.clone())),
    )
```

```tsx
import { createSignal } from "nsh";
import {
  ChatBubbleTextBox,
  Combobox,
  Field,
  Input,
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
  NumberInput,
  OtpInput,
  PasswordBox,
  PhoneDialerPad,
  PhoneTextBox,
  PinPad,
  SpeechTextBox,
  Textarea,
  WordFlowKeyboard,
} from "nsh-wpui";

export function InputsExample() {
  const [name, setName] = createSignal("");
  const [count, setCount] = createSignal<number | undefined>(2);

  return (
    <>
      <Field label="display name" required>
        <Input placeholder="type your name" value={name()} onChange={setName} cleanable />
      </Field>

      <PhoneTextBox
        label="status"
        hint="what's happening?"
        actionIcon="send"
        lengthIndicatorVisible
        displayedMaxLength={140}
        onActionIconTap={() => {}}
      />

      <PasswordBox placeholder="password" onChange={() => {}} />
      <Textarea placeholder="notes" rows={4} />
      <NumberInput value={count()} min={0} max={10} step={1} onChange={setCount} />
      <OtpInput length={6} groups={2} onComplete={() => {}} />

      <Combobox
        placeholder="search city"
        minimumPrefixLength={1}
        filterMode="contains"
        maxSuggestions={5}
        items={[
          { value: "sea", label: "Seattle", disabled: false },
          { value: "red", label: "Redmond", disabled: false },
        ]}
      />

      <InputGroup>
        <InputGroupAddon>https://</InputGroupAddon>
        <InputGroupInput placeholder="example.com" />
      </InputGroup>

      <SpeechTextBox hint="say something" onSpeechRecognized={() => {}} />
      <ChatBubbleTextBox hint="text message" onSubmit={() => {}} />
      <WordFlowKeyboard open showSuggestions onSubmit={() => {}} />
      <PhoneDialerPad showCallButton onCall={() => {}} />
      <PinPad minLength={4} maxLength={8} title="enter PIN" onSubmit={() => {}} />
    </>
  );
}
```

## 核心文本与数值输入

### Input

单行 `TextBox`，支持 `wp_sizable!` 与 `InputApi` 方法。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `value` | `value` | `Option<SharedString>` | `None` | 受控文本值。 |
| `default_value` | `defaultValue` | `SharedString` | `""` | 非受控初始值。 |
| `placeholder` | `placeholder` | `Option<SharedString>` | `None` | 占位提示文字。 |
| `size` | `size` | `ControlSize` | `Medium` | 尺寸档位（`sm`、`md`、`lg`）。 |
| `variant` | `variant` | `InputVariant` | `Default` | 外观变体。 |
| `disabled` / `readonly` / `invalid` | 同名 | `bool` | `false` | 状态开关（`invalid` 绘制 `3px` 错误条）。 |
| `masked` | `masked` | `bool` | `false` | 掩码隐藏输入字符。 |
| `cleanable` | `cleanable` | `bool` | `false` | 非空时显示一键清除按钮。 |
| `max_length` | `maxLength` | `Option<u32>` | `None` | 最大输入长度。 |
| `keyboard_type` / `return_key_type` / `submit_behavior` / `auto_fill` / `auto_capitalize` / `auto_correct` / `keyboard_appearance` / `auto_focus` / `select_text_on_focus` | camelCase | NSH 输入枚举 | 默认 | 软键盘类型与焦点行为。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 读屏标签。 |

事件：`Change(SharedString)`（`onChange`）、`Submit(SharedString)`（`onSubmit`）、`Focus`（`onFocus`）、`Blur`（`onBlur`）、`RevealedChange(bool)`（`onRevealedChange`）。

### PhoneTextBox

校准自 `WP8/Themes/Generic.xaml` 的 WPToolkit `PhoneTextBox`，带水印 `hint`、右侧 `36x36` 操作图标热区（`26x26` 图标）以及右对齐 `"{len}/{max}"` 字数计数器。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `value` / `default_value` | `value` / `defaultValue` | `Option<SharedString>` / `SharedString` | `None` / `""` | 文本值。 |
| `hint` / `label` | `hint` / `label` | `Option<SharedString>` | `None` | 水印提示与标题。 |
| `action_icon` / `action_label` | `actionIcon` / `actionLabel` | `Option<IconName>` / `Option<SharedString>` | `None` | 右侧动作图标与无障碍名称。 |
| `length_indicator_visible` | `lengthIndicatorVisible` | `bool` | `false` | 是否显示 `"{len}/{max}"` 计数。 |
| `length_indicator_threshold` | `lengthIndicatorThreshold` | `usize` | `0` | 显示计数的最小长度阈值。 |
| `displayed_max_length` | `displayedMaxLength` | `usize` | `0` | 计数分母。 |
| `max_length` | `maxLength` | `Option<u32>` | `None` | 硬性输入长度上限。 |
| `disabled` | `disabled` | `bool` | `false` | 禁用输入与右侧按钮。 |

事件：`Change(SharedString)`（`onChange`）、`Submit(SharedString)`（`onSubmit`）、`ActionIconTap(SharedString)`（`onActionIconTap`）。

### PasswordBox

支持按住或切换显示明文的密码框（`reveal_mode: PasswordRevealMode`、`revealed: Option<bool>`、`default_revealed: bool`）。复用 `Input` 通用属性，事件为 `Change`、`Submit`、`Focus`、`Blur`、`RevealedChange`。

### Textarea

多行文本框，默认 `rows: 4` 且 `submit_behavior: SubmitBehavior::Newline`。事件：`Change(SharedString)`、`Submit(SharedString)`、`Focus`、`Blur`。

### NumberInput

数值步进框（`value`、`default_value`、`min`、`max`、`step = 1.0`、`size`、`disabled`、`readonly`、`invalid`、`placeholder`、`prefix`、`suffix`、`accessibility_label`）。事件：`Change(Option<f64>)`、`Submit(Option<f64>)`、`Focus`、`Blur`、`RevealedChange(bool)`。

### OtpInput（`InputOtp`）

分段 `0px` PIN / 验证码输入框（`length = 6`、`validation_type: OtpInputValidationType`、`value`、`default_value`、`groups = 1`、`masked = false`、`disabled`、`invalid`、`accessibility_label`）。Rust 别名：`InputOtp`。事件：`Change(SharedString)`、`Complete(SharedString)`、`Focus`、`Blur`。

## Combobox（`AutoCompleteBox` / `AutoSuggestBox`）

Rust 别名：`AutoSuggestBox`、`AutoCompleteBox`。`ComboboxFilterMode`：`"contains"`（默认）| `"startsWith"` | `"containsCaseSensitive"` | `"startsWithCaseSensitive"` | `"none"`。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `items` | `items` | `Vec<SelectItem>` | `[]` | 候选项数组（`{ value, label, group?, disabled }`）。 |
| `value` / `default_value` | `value` / `defaultValue` | `Option<Vec<SharedString>>` / `Vec<SharedString>` | `None` / `[]` | 已选值集合。 |
| `multiple` | `multiple` | `bool` | `false` | 是否支持多选。 |
| `query` / `default_query` | `query` / `defaultQuery` | `Option<SharedString>` | `None` | 查询关键字。 |
| `open` / `default_open` | `open` / `defaultOpen` | `Option<bool>` / `bool` | `None` / `false` | 下拉列表展开状态。 |
| `minimum_prefix_length` | `minimumPrefixLength` | `usize` | `0` | 触发过滤前所需最小字符数。 |
| `filter_mode` | `filterMode` | `ComboboxFilterMode` | `Contains` | 子串/前缀匹配策略。 |
| `max_suggestions` | `maxSuggestions` | `u32` | `5` | 最多展示的建议条数。 |
| `empty_text` | `emptyText` | `Option<SharedString>` | `None` | 无匹配结果文案。 |
| `placeholder` / `size` / `disabled` / `invalid` / `accessibility_label` | camelCase | 标准 | 默认 | 外观与状态属性。 |

事件：`Change(Vec<SharedString>)`（`onChange`）、`QueryChange(SharedString)`（`onQueryChange`）、`OpenChange(bool)`（`onOpenChange`）。

## SearchBox

Windows 8 / Metro 搜索输入框（`src/ui/metro_controls.rs`，`wp::search_box()`），支持实时过滤搜索建议、聚焦且输入为空时展示历史记录、内联清除按钮，以及回车或点击搜索图标提交查询。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `value` / `default_value` | `value` / `defaultValue` | `Option<SharedString>` / `SharedString` | `None` / `""` | 受控或初始搜索词。 |
| `placeholder` | `placeholder` | `SharedString` | `"search"` | 输入为空时的占位文案。 |
| `suggestions` | `suggestions` | `Vec<SharedString>` | `[]` | 随用户输入实时过滤的候选建议列表。 |
| `history` | `history` | `Vec<SharedString>` | `[]` | 输入为空且聚焦时显示的最近搜索记录。 |
| `max_suggestions` | `maxSuggestions` | `u32` | `5` | 最多展示的建议或历史记录条数。 |
| `disabled` | `disabled` | `bool` | `false` | 禁用输入、清除按钮与搜索提交。 |

事件：`SearchBoxEvent::Change(SharedString)`（`onChange`）、`SearchBoxEvent::QuerySubmitted(SharedString)`（`onQuerySubmitted`）、`SearchBoxEvent::SuggestionChosen(SharedString)`（`onSuggestionChosen`）、`SearchBoxEvent::Clear`（`onClear`）。

## Field 与 InputGroup

- `Field`：`label`、`description`、`error`、`required`（`false`）、`orientation`（`FieldOrientation`）、`invalid`（`false`）、`disabled`（`false`）、`children`。组合子组件：`FieldGroup`、`FieldSet`、`FieldLegend`、`FieldLabel`、`FieldTitle`、`FieldDescription`、`FieldError`、`FieldSeparator`、`FieldContent`。
- `InputGroup`：`size`（`ControlSize`）、`children`。组合子组件：`InputGroupAddon`、`InputGroupButton`、`InputGroupText`、`InputGroupInput`、`InputGroupTextarea`、`InputGroupPasswordToggle`。
- `Form` 系列（`src/ui/fields.rs`）另导出 `Form`、`FormField`、`FormItem`、`FormLabel`、`FormControl`、`FormDescription`、`FormMessage` 和 `Label`。

## 工具包文本输入

- `SpeechTextBox`：水印 `hint` 与语音识别触发，事件为 `Change`、`Submit`、`SpeechRecognized(SharedString)`、`ListeningChange(bool)`。
- `ChatBubbleTextBox`：带 `18x12` 对话气泡尾尖（`bubble_direction: ChatBubbleDirection`，默认 `return_key_type = Send`），事件为 `Change(SharedString)`、`Submit(SharedString)`。

## 软键盘面板

### WordFlowKeyboard

Windows Phone QWERTY + `123&` 符号层、大小写切换、顶部联想词条，以及基于 `canvas` 滑行轨迹的滑动输入解析与声触反馈。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `open` | `open` | `bool` | `true` | 控制键盘显示或隐藏。 |
| `value` / `default_value` | `value` / `defaultValue` | `Option<SharedString>` / `SharedString` | `None` / `""` | 当前输入缓冲区文本。 |
| `show_suggestions` | `showSuggestions` | `bool` | `true` | 显示 Word Flow 联想词条。 |
| `suggestions` | `suggestions` | `Option<Vec<SharedString>>` | `None` | 自定义候选词列表。 |
| `enter_label` | `enterLabel` | `SharedString` | `"enter"` | 回车键文案。 |

事件：`Key(SharedString)`（`onKey`）、`Change(SharedString)`（`onChange`）、`Backspace`（`onBackspace`）、`Submit(SharedString)`（`onSubmit`）。

### PhoneDialerPad

电话拨号盘（`1` `oo` .. `9` `WXYZ`，长按 `0` 输入 `+`，含 `*` 与 `#`），内置 ITU-T DTMF 双音多频音频与 `tabular_nums` 显示栏。
- Props：`value`、`default_value`、`show_call_button`（`true`）、`show_display`（`true`）。
- 事件：`Digit(SharedString)`（`onDigit`）、`Change(SharedString)`（`onChange`）、`Call(SharedString)`（`onCall`）、`Backspace`（`onBackspace`）。

### PinPad

锁屏风格数字 PIN 键盘，带掩码方块指示器。
- Props：`min_length`（`4`）、`max_length`（`8`）、`title`（`"enter PIN"`）、`error`（`Option<SharedString>`）、`show_cancel`（`true`）。
- 事件：`Digit(SharedString)`（`onDigit`）、`Submit(SharedString)`（`onSubmit`）、`Cancel`（`onCancel`）。

## 交互说明

### 移动端触控
- `PasswordBox` 提供显式切换按钮查看明文；`PhoneTextBox` 的右侧图标热区为 `36x36`。
- `WordFlowKeyboard` 跟踪连续拖拽轨迹完成滑行选词，并在按键上方弹出预览气泡。
- `PhoneDialerPad` 支持长按 `0` 输入 `+`，并通过 `WpFeedback` 触发 DTMF 音频与震动反馈。

### 桌面端键盘与鼠标
- 物理键盘可直接输入 `Input`、`Textarea`、`NumberInput`、`OtpInput` 和 `Combobox`；`Combobox` 高亮匹配子串，并按 `max_suggestions`（默认 `5`）限制下拉高度。
- `Input` / `PhoneTextBox` / `PasswordBox` 按 `Enter` 提交；`Textarea` 默认换行。
- `NumberInput` 支持 `-` / `+` 按钮或方向键步进增减。
