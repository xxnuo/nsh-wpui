---
title: "选择与选择器"
description: "Switch（ToggleSwitch）、Checkbox、RadioGroup、Slider、RangeSlider、SuperSlider、RulerPicker、ColorSlider、ColorPicker、ColorSpectrumPicker、Rating、Select（ListPicker）、DatePicker、TimePicker、DatePickerFlyout、TimePickerFlyout、CalendarDatePicker、TimeZonePicker、TimeSpanPicker、RecurringDaysPicker、Calendar 与 LoopingSelector。"
section: components
order: 5
galleryCategory: "toggles"
---

选择与选择器控件严格对齐 Windows Phone Toolkit `Generic.xaml` 指标：`Switch`（`ToggleSwitch`）使用 `86x38` 外框轨道配合滑动滑块与 `"On"`/`"Off"` 状态标签，`Select`（`ListPicker`）在选项 `<= 5` 项时内联展开、超过 `5` 项时自动切换为全屏选择页，`DatePicker` / `TimePicker` / `TimeSpanPicker` 均打开带底部 AppBar 确认/取消圆钮的循环滚轮。

本页覆盖 `Switch`（`ToggleSwitch`）、`Checkbox`、`RadioGroup`（`Radio` / `RadioGroupItem`）、`Slider`、`RangeSlider`、`SuperSlider`、`RulerPicker`、`ColorSlider`、`ColorPicker`、`ColorSpectrumPicker`（含 `ColorHexagonPicker`）、`Rating`、`Select`（`ListPicker`，含 `NativeSelect`）、`DatePicker`、`TimePicker`（`TimeField`）、`DatePickerFlyout`、`TimePickerFlyout`、`CalendarDatePicker`、`TimeZonePicker`（`TimeZoneOption`）、`TimeSpanPicker`、`RecurringDaysPicker`、`Calendar` 和 `LoopingSelector`。

## 用法

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, SelectItem, SelectMode, SliderValue};

let wifi = signal(true);
let stars = signal(3.5_f64);
let accent_hex = signal(SharedString::from("#1BA1E2"));
let theme_pick = signal(Some(SharedString::from("dark")));
let repeat_days = signal(vec![SharedString::from("Monday"), SharedString::from("Wednesday")]);

view()
    .flex_col()
    .gap(px(16.0))
    .child(
        wp::toggle_switch()
            .header("wi-fi")
            .checked(move || Some(wifi.get()))
            .on_change(move |v: &bool| wifi.set(*v)),
    )
    .child(wp::checkbox("sync contacts").default_checked(true))
    .child(
        wp::radio_group()
            .default_value("standard")
            .child(wp::radio("standard", "standard"))
            .child(wp::radio("compact", "compact")),
    )
    .child(wp::slider().min(0.0).max(100.0).default_value(SliderValue::Single(60.0)))
    .child(
        wp::rating()
            .allow_half_item(true)
            .value(move || Some(stars.get()))
            .on_change(move |v: &f64| stars.set(*v)),
    )
    .child(
        wp::select()
            .header("background")
            .mode(SelectMode::Auto)
            .items(vec![
                SelectItem::new("dark", "dark"),
                SelectItem::new("light", "light"),
            ])
            .value(move || wp::SelectValue::Single(theme_pick.get()))
            .on_change(move |v: &Option<SharedString>| theme_pick.set(v.clone())),
    )
    .child(
        wp::color_picker()
            .value(move || Some(accent_hex.get()))
            .on_change(move |hex: &SharedString| accent_hex.set(hex.clone())),
    )
    .child(wp::date_picker().header("birthday"))
    .child(wp::time_picker().header("alarm"))
    .child(
        wp::recurring_days_picker()
            .label("repeats")
            .selected_days(move || Some(repeat_days.get()))
            .on_change(move |d: &Vec<SharedString>| repeat_days.set(d.clone())),
    )
```

```tsx
import { createSignal } from "nsh";
import {
  Calendar,
  Checkbox,
  ColorHexagonPicker,
  ColorPicker,
  ColorSlider,
  ColorSpectrumPicker,
  DatePicker,
  LoopingSelector,
  NativeSelect,
  Radio,
  RadioGroup,
  Rating,
  RecurringDaysPicker,
  Select,
  Slider,
  SuperSlider,
  Switch,
  TimePicker,
  TimeSpanPicker,
} from "nsh-wpui";

export function ChoicesExample() {
  const [wifi, setWifi] = createSignal(true);
  const [rating, setRating] = createSignal(3.5);
  const [choice, setChoice] = createSignal<string | null>("dark");

  return (
    <>
      <Switch header="wi-fi" checked={wifi()} onChange={setWifi} onLabel="On" offLabel="Off" />
      <Checkbox label="sync contacts" defaultChecked />
      <RadioGroup defaultValue="standard" orientation="vertical">
        <Radio value="standard" label="standard" />
        <Radio value="compact" label="compact" />
      </RadioGroup>

      <Slider min={0} max={100} step={1} showValue />
      <SuperSlider title="brightness" min={0} max={100} stepFrequency={5} unit="%" />
      <ColorSlider orientation="horizontal" isColorVisible onHueChanged={() => {}} />
      <ColorPicker showHexInput onChange={() => {}} />
      <ColorSpectrumPicker heightPx={180} onChanged={() => {}} />
      <ColorHexagonPicker onChange={() => {}} />

      <Rating value={rating()} max={5} allowHalfItem showValue onChange={setRating} />

      <Select
        header="background"
        mode="auto"
        value={choice()}
        items={[
          { value: "dark", label: "dark", disabled: false },
          { value: "light", label: "light", disabled: false },
        ]}
        onChange={setChoice}
      />
      <NativeSelect options={[{ value: "a", label: "Option A", disabled: false }]} />

      <DatePicker header="birthday" />
      <TimePicker header="alarm" />
      <TimeSpanPicker label="timer" />
      <RecurringDaysPicker label="repeats" defaultSelectedDays={["Monday", "Friday"]} />
      <Calendar />
      <LoopingSelector
        items={[
          { value: "01", label: "01", disabled: false },
          { value: "02", label: "02", disabled: false },
        ]}
      />
    </>
  );
}
```

## 开关与单多选

### Switch（`ToggleSwitch`）

Rust 别名：`ToggleSwitch`（`wp::toggle_switch()`）。外轨 `86x38`，弹性滑动 `20x38` 滑块，禁用透明度 `0.4`。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `header` | `header` | `Option<SharedString>` | `None` | 上方 `PhoneTextSubtleStyle` 小标题。 |
| `label` | `label` | `SharedString` | `""` | 主标签文字。 |
| `description` | `description` | `Option<SharedString>` | `None` | 可选说明文案。 |
| `checked` / `default_checked` | `checked` / `defaultChecked` | `Option<bool>` / `bool` | `None` / `false` | 受控或初始开关状态。 |
| `on_label` / `off_label` | `onLabel` / `offLabel` | `SharedString` | `"On"` / `"Off"` | 轨道旁状态文本。 |
| `show_state_label` | `showStateLabel` | `bool` | `true` | 是否显示 `"On"`/`"Off"` 状态字样。 |
| `disabled` / `accessibility_label` | 同名 / camelCase | `bool` / `Option<SharedString>` | `false` / `None` | 禁用与无障碍标签。 |

事件：`CheckedEvent::Change(bool)`（`onChange(checked)`）。

### Checkbox

`30x30` 锐角复选框（`2px` 边框），行高满足 `44pt` 触控热区。
- Props：`label`、`checked`、`default_checked`、`indeterminate`（`false`）、`disabled`（`false`）、`invalid`（`false`）、`accessibility_label`、`children`。
- 事件：`CheckedEvent::Change(bool)`（`onChange(checked)`）。

### RadioGroup 与 Radio（`RadioGroupItem`）

`RadioGroup` 简写方法：`.horizontal()`、`.vertical()`。
- `RadioGroup` props：`value`、`default_value`、`orientation`（`Axis::Vertical`）、`disabled`、`invalid`、`accessibility_label`、`children`。事件：`RadioGroupEvent::Change(SharedString)`（`onChange(value)`）。
- `Radio`（别名 `RadioGroupItem`）props：`value`、`label`、`disabled`、`children`。

## 滑块与评分

### Slider

- Props：`value`（`Option<SliderValue>`）、`default_value`（`SliderValue`）、`min`（`0.0`）、`max`（`100.0`）、`step`（`1.0`）、`scale`（`SliderScale`）、`disabled`、`show_value`、`label`、`accessibility_label`。
- 事件：`Change(SliderValue)`（`onChange`）、`ChangeEnd(SliderValue)`（`onChangeEnd`）。

### RangeSlider

双滑块 Metro 区间滑块（`src/ui/metro_controls.rs`，`wp::range_slider()`），自动保持 `start <= end`，带强调色区间填充、`tabular_nums` 读数、拖拽滑动与微调/键盘步进。
- Props：`min`（`0.0`）、`max`（`100.0`）、`step`（`1.0`）、`start` / `end`（`Option<f64>`）、`default_start`（`20.0`）、`default_end`（`80.0`）、`label`（`Option<SharedString>`）、`show_values`（`true`）、`disabled`（`false`）。
- 事件：`RangeSliderEvent::Change { start, end }`（`onChange`）。

### SuperSlider

Coding4Fun 增强条形滑块（`src/ui/toolkit_ext.rs`）。
- Props：`title`、`value`（`0.0`）、`min`（`0.0`）、`max`（`100.0`）、`step_frequency`（`0.0`）、`bar_height`（`24.0`）、`show_value`（`true`）、`unit`、`disabled`。
- 事件：`Changed(f32)`（`onChanged(value)`）。

### RulerPicker

Windows Phone 8.1 水平游标/FM 调频刻度尺选择器（`src/ui/wp_gadgets.rs`，`wp::ruler_picker()`），支持全局坐标连续拖拽、鼠标滚轮步进、方向键微调与步进按钮。
- Props：`value`（`Option<f32>`）、`default_value`（`98.5`）、`min`（`87.5`）、`max`（`108.0`）、`step`（`0.1`）、`major_step`（`1.0`）、`unit`（`SharedString`，如 `"MHz"`）、`label`（`SharedString`）、`precision`（`1`）、`disabled`（`false`）。
- 事件：`RulerPickerEvent::Change(f32)`（`onChange({ value })`）。

### Rating

WPToolkit 商店五星评分，支持小数裁剪显示、`allow_half_item` 半星步进和触控滑动打分。支持 `wp_sizable!`。
- Props：`value`（`Option<f64>`）、`default_value`（`0.0`）、`max`（`5`）、`allow_half_item`（`false`）、`readonly`（`false`）、`disabled`（`false`）、`size`（`ControlSize`）、`show_value`（`false`）、`accessibility_label`。
- 事件：`Change(f64)`（`onChange(value)`）。

## 颜色选择器

- `ColorPicker`：20 枚官方 `WpAccent` 色块网格及可选 Hex 输入框。Props：`value`、`default_value`、`accent`（`Option<WpAccent>`）、`apply_theme`（`false`）、`show_hex_input`（`true`）、`disabled`、`accessibility_label`。事件：`Change(SharedString)`。
- `ColorSlider`：连续 HSV 色相条。Props：`hue`（`0.0`）、`orientation`（`Axis::Horizontal`）、`is_color_visible`（`true`）、`thickness`（`28.0`）、`disabled`。事件：`Changed(SharedString)`（`hex`）、`HueChanged(f32)`（`hue`）。
- `ColorSpectrumPicker`：2D HSV 饱和度 × 明度色板与垂直 `ColorSlider` 组合。Props：`hue`（`0.0`）、`saturation`（`1.0`）、`brightness`（`1.0`）、`height_px`（`180.0`）、`disabled`。事件：`Changed(SharedString)`（`hex`）。
- `ColorHexagonPicker`：Coding4Fun 蜂窝六边形色板（`color_brightness_steps = 2`、`color_darkness_steps = 4`、`grey_scale_steps = 12`、`color_size = 18.0`、`value`、`default_value`）。事件：`Change(SharedString)`（`hex`）。

## Select（`ListPicker`）与 NativeSelect

Rust 别名：`ListPicker`。`SelectMode`：`"auto"`（默认）| `"inline"` | `"fullScreen"`。支持 `wp_sizable!`。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `items` | `items` | `Vec<SelectItem>` | `[]` | 可选项列表。 |
| `value` / `default_value` | `value` / `defaultValue` | `SelectValue` / `Option<SharedString>` | 默认 / `None` | 受控或初始值。 |
| `open` / `default_open` | `open` / `defaultOpen` | `Option<bool>` / `bool` | `None` / `false` | 展开状态。 |
| `mode` | `mode` | `SelectMode` | `Auto` | 内联或全屏模式。 |
| `expansion_threshold` | `expansionThreshold` | `Option<usize>` | `None`（`5`） | 自动切换全屏模式的阈值。 |
| `header` / `full_mode_header` | `header` / `fullModeHeader` | `Option<SharedString>` | `None` | 内联标签与全屏大写标题。 |
| `label` / `placeholder` | 同名 | `Option<SharedString>` | `None` | 触发器标签与占位文本。 |
| `searchable` | `searchable` | `bool` | `false` | 全屏模式启用搜索过滤。 |
| `size` / `disabled` / `invalid` / `accessibility_label` | camelCase | 标准 | 默认 | 外观与状态属性。 |

事件：`Change(Option<SharedString>)`（`onChange`）、`OpenChange(bool)`（`onOpenChange`）。

`NativeSelect` 支持 `options`（`Vec<SelectItem>`）、`value`、`default_value`、`size`、`disabled`、`invalid`、`accessibility_label`，触发 `Change(SharedString)`。

## 日期、时间、周期与滚轮选择器

- `DatePicker`：`value`（`DatePickerValue`）、`default_value`（`DateTime`）、`min`/`max`（`Option<Date>`）、`open`/`default_open`、`header`、`label`、`placeholder`、`date_format`、`size`、`disabled`、`invalid`、`accessibility_label`。事件：`Change(PickedDate)`、`OpenChange(bool)`。
- `TimePicker`（别名 `TimeField`）：`value`/`default_value`（`TimeOfDay`）、`precision`（`TimePrecision`）、`hour_cycle`（`Option<HourCycle>`）、`min`/`max`、`open`/`default_open`、`header`、`label`、`size`、`disabled`、`invalid`、`accessibility_label`。事件：`Change(TimeOfDay)`、`OpenChange(bool)`。
- `DatePickerFlyout`（`src/ui/flyouts.rs`）：独立 WP8.1/WinRT 三列循环滚轮日期浮层，配底部圆形 AppBar 确认/取消按钮 —— `open`（`false`）、`title`（`Option<SharedString>`，默认 `"CHOOSE DATE"`）、`year`（`2025`）、`month`（`1`）、`day`（`1`）、`min_year`（`1900`）、`max_year`（`2100`）。事件：`Confirm(SharedString)`（`"YYYY-MM-DD"`）、`Cancel`、`OpenChange(bool)`。
- `TimePickerFlyout`（`src/ui/flyouts.rs`）：独立 WP8.1/WinRT 循环滚轮时间浮层 —— `open`（`false`）、`title`（`Option<SharedString>`，默认 `"CHOOSE TIME"`）、`hour`（`9`）、`minute`（`0`）、`use_24_hour`（`false`）、`minute_increment`（`1`）。事件：`Confirm(SharedString)`（24 小时制 `"HH:MM"`）、`Cancel`、`OpenChange(bool)`。
- `CalendarDatePicker`（`src/ui/metro_controls.rs`）：紧凑 WP8.1/WinRT 日期输入栏，点击弹出锚定 `Calendar` 浮层 —— `value` / `default_value`（`Option<SharedString>`，`"YYYY-MM-DD"`）、`label`、`placeholder`（`"select a date"`）、`disabled`（`false`）。事件：`Change(SharedString)`、`OpenChange(bool)`。
- `TimeZonePicker`（`src/ui/metro_controls.rs`）：经典 WP8 `date+time` 可搜索全屏时区选择器，内置 UTC/IANA 时区预设（`TimeZoneOption { id, offset_label, name, offset_minutes }`）—— `value`（`Option<SharedString>`）、`default_value`（`"Asia/Shanghai"`）、`options`（`Vec<TimeZoneOption>`）、`label`、`searchable`（`true`）、`disabled`（`false`）。事件：`Change(SharedString)`（`id`）。
- `TimeSpanPicker`：`label`、`value`/`default_value`（`TimeSpanValue { hours, minutes, seconds }`）、`disabled`。事件：`Change(TimeSpanValue)`。
- `RecurringDaysPicker`：`label`、`selected_days`/`default_selected_days`（`Vec<SharedString>`）、`disabled`。自动汇总为 `"only once"`、`"weekdays"`、`"weekends"`、`"every day"` 或 `"Mon, Wed, Fri"`。事件：`Change(Vec<SharedString>)`。
- `Calendar`：`value`（`CalendarValue`）、`default_value`（`Date`）、`range`（`false`）、`min`/`max`、`disabled`、`first_day_of_week`、`number_of_months`（`1`）、`year_range`。事件：`Change(Date)`。
- `LoopingSelector`：`items`（`Vec<SelectItem>`）、`value`/`default_value`、`item_size`（`96.0`）、`item_margin`（`6.0`）、`expanded`/`default_expanded`。事件：`Change(SharedString)`、`ExpandedChange(bool)`。

## 交互说明

### 移动端触控
- `Switch`、`Checkbox` 和 `Radio` 保证 `44pt` 触控行高；`Slider`、`SuperSlider`、`RulerPicker`、`ColorSlider`、`ColorSpectrumPicker` 和 `Rating` 支持连续拖拽滑动（通过 `claim_pointer` 防止外层滚动容器抢占手势）。
- `LoopingSelector`、`DatePicker`、`TimePicker` 与 `TimeSpanPicker` 支持垂直拖拽滚动，并通过底部圆形 AppBar 按钮确认或取消。

### 桌面端键盘与鼠标
- `RadioGroup` 支持方向键游走焦点；`Switch` 与 `Checkbox` 响应 `Enter` / `Space` 切换。
- `Select` 在短列表（`<= 5` 项）内联展开，长列表打开全屏选择器，按 `Escape` 或点击外部关闭。
- `ColorPicker` 在 `show_hex_input` 开启时支持直接输入 Hex 色值。
