---
title: "Choices & Pickers"
description: "Switch (ToggleSwitch), Checkbox, RadioGroup, Slider, RangeSlider, SuperSlider, RulerPicker, ColorSlider, ColorPicker, ColorSpectrumPicker, Rating, Select (ListPicker), DatePicker, TimePicker, DatePickerFlyout, TimePickerFlyout, CalendarDatePicker, TimeZonePicker, TimeSpanPicker, RecurringDaysPicker, Calendar, and LoopingSelector."
section: components
order: 5
galleryCategory: "toggles"
---

Choice and picker controls match Windows Phone Toolkit `Generic.xaml` metrics: `Switch` (`ToggleSwitch`) uses an `86x38` outer track with a sliding thumb and `"On"`/`"Off"` state label, `Select` (`ListPicker`) automatically promotes from inline dropdown (`<= 5` items) to a full-screen picker overlay (`> 5` items), and `DatePicker` / `TimePicker` / `TimeSpanPicker` open looping drum wheels with AppBar confirm/cancel rings.

This page covers `Switch` (`ToggleSwitch`), `Checkbox`, `RadioGroup` (`Radio` / `RadioGroupItem`), `Slider`, `RangeSlider`, `SuperSlider`, `RulerPicker`, `ColorSlider`, `ColorPicker`, `ColorSpectrumPicker` (plus `ColorHexagonPicker`), `Rating`, `Select` (`ListPicker`, plus `NativeSelect`), `DatePicker`, `TimePicker` (`TimeField`), `DatePickerFlyout`, `TimePickerFlyout`, `CalendarDatePicker`, `TimeZonePicker` (`TimeZoneOption`), `TimeSpanPicker`, `RecurringDaysPicker`, `Calendar`, and `LoopingSelector`.

## Usage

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

## Toggles & Selection

### Switch (`ToggleSwitch`)

Rust alias: `ToggleSwitch` (`wp::toggle_switch()`). Calibrated `86x38` outer track with spring-animated `20x38` thumb and `0.4` disabled opacity.

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `header` | `header` | `Option<SharedString>` | `None` | Subtle `PhoneTextSubtleStyle` header above the row. |
| `label` | `label` | `SharedString` | `""` | Primary label text. |
| `description` | `description` | `Option<SharedString>` | `None` | Optional helper text. |
| `checked` / `default_checked` | `checked` / `defaultChecked` | `Option<bool>` / `bool` | `None` / `false` | Controlled or initial state. |
| `on_label` / `off_label` | `onLabel` / `offLabel` | `SharedString` | `"On"` / `"Off"` | State text beside the track. |
| `show_state_label` | `showStateLabel` | `bool` | `true` | Toggles `"On"`/`"Off"` label visibility. |
| `disabled` / `accessibility_label` | same / camelCase | `bool` / `Option<SharedString>` | `false` / `None` | Disabled and accessible label. |

Event: `CheckedEvent::Change(bool)` (`onChange(checked)`).

### Checkbox

`30x30` sharp square with `2px` border and `44pt` row target.
- Props: `label`, `checked`, `default_checked`, `indeterminate` (`false`), `disabled` (`false`), `invalid` (`false`), `accessibility_label`, `children`.
- Event: `CheckedEvent::Change(bool)` (`onChange(checked)`).

### RadioGroup & Radio (`RadioGroupItem`)

`RadioGroup` shorthands: `.horizontal()`, `.vertical()`.
- `RadioGroup` props: `value`, `default_value`, `orientation` (`Axis::Vertical`), `disabled`, `invalid`, `accessibility_label`, `children`. Event: `RadioGroupEvent::Change(SharedString)` (`onChange(value)`).
- `Radio` (alias `RadioGroupItem`) props: `value`, `label`, `disabled`, `children`.

## Sliders & Rating

### Slider

- Props: `value` (`Option<SliderValue>`), `default_value` (`SliderValue`), `min` (`0.0`), `max` (`100.0`), `step` (`1.0`), `scale` (`SliderScale`), `disabled`, `show_value`, `label`, `accessibility_label`.
- Events: `Change(SliderValue)` (`onChange`), `ChangeEnd(SliderValue)` (`onChangeEnd`).

### RangeSlider

Dual-thumb Metro range slider (`src/ui/metro_controls.rs`, `wp::range_slider()`) enforcing `start <= end`, with accent range fill, `tabular_nums` readout, drag scrubbing, and nudge/keyboard stepping.
- Props: `min` (`0.0`), `max` (`100.0`), `step` (`1.0`), `start` / `end` (`Option<f64>`), `default_start` (`20.0`), `default_end` (`80.0`), `label` (`Option<SharedString>`), `show_values` (`true`), `disabled` (`false`).
- Event: `RangeSliderEvent::Change { start, end }` (`onChange`).

### SuperSlider

Coding4Fun full-height bar slider (`src/ui/toolkit_ext.rs`).
- Props: `title`, `value` (`0.0`), `min` (`0.0`), `max` (`100.0`), `step_frequency` (`0.0`), `bar_height` (`24.0`), `show_value` (`true`), `unit`, `disabled`.
- Event: `Changed(f32)` (`onChanged(value)`).

### RulerPicker

Windows Phone 8.1 horizontal sliding vernier / FM Radio tuner scale (`src/ui/wp_gadgets.rs`, `wp::ruler_picker()`) with global-coordinate drag scrubbing, mouse wheel stepping, keyboard arrow navigation, and +/- step buttons.
- Props: `value` (`Option<f32>`), `default_value` (`98.5`), `min` (`87.5`), `max` (`108.0`), `step` (`0.1`), `major_step` (`1.0`), `unit` (`SharedString`, e.g. `"MHz"`), `label` (`SharedString`), `precision` (`1`), `disabled` (`false`).
- Event: `RulerPickerEvent::Change(f32)` (`onChange({ value })`).

### Rating

WPToolkit Marketplace rating with fractional clip display and touch scrubbing. Supports `wp_sizable!`.
- Props: `value` (`Option<f64>`), `default_value` (`0.0`), `max` (`5`), `allow_half_item` (`false`), `readonly` (`false`), `disabled` (`false`), `size` (`ControlSize`), `show_value` (`false`), `accessibility_label`.
- Event: `Change(f64)` (`onChange(value)`).

## Color Pickers

- `ColorPicker`: 20 official `WpAccent` tiles + optional hex input. Props: `value`, `default_value`, `accent` (`Option<WpAccent>`), `apply_theme` (`false`), `show_hex_input` (`true`), `disabled`, `accessibility_label`. Event: `Change(SharedString)`.
- `ColorSlider`: continuous HSV hue bar. Props: `hue` (`0.0`), `orientation` (`Axis::Horizontal`), `is_color_visible` (`true`), `thickness` (`28.0`), `disabled`. Events: `Changed(SharedString)` (`hex`), `HueChanged(f32)` (`hue`).
- `ColorSpectrumPicker`: 2D HSV saturation × brightness field paired with a vertical `ColorSlider`. Props: `hue` (`0.0`), `saturation` (`1.0`), `brightness` (`1.0`), `height_px` (`180.0`), `disabled`. Event: `Changed(SharedString)` (`hex`).
- `ColorHexagonPicker`: Coding4Fun honeycomb swatch picker (`color_brightness_steps = 2`, `color_darkness_steps = 4`, `grey_scale_steps = 12`, `color_size = 18.0`, `value`, `default_value`). Event: `Change(SharedString)` (`hex`).

## Select (`ListPicker`) & NativeSelect

Rust alias: `ListPicker`. `SelectMode`: `"auto"` (default) | `"inline"` | `"fullScreen"`. Supports `wp_sizable!`.

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `items` | `items` | `Vec<SelectItem>` | `[]` | Selectable options. |
| `value` / `default_value` | `value` / `defaultValue` | `SelectValue` / `Option<SharedString>` | default / `None` | Controlled or initial value. |
| `open` / `default_open` | `open` / `defaultOpen` | `Option<bool>` / `bool` | `None` / `false` | Expansion state. |
| `mode` | `mode` | `SelectMode` | `Auto` | Inline vs full-screen mode. |
| `expansion_threshold` | `expansionThreshold` | `Option<usize>` | `None` (`5`) | Threshold for switching from inline to full-screen. |
| `header` / `full_mode_header` | `header` / `fullModeHeader` | `Option<SharedString>` | `None` | Inline label and uppercase full-screen title. |
| `label` / `placeholder` | same | `Option<SharedString>` | `None` | Trigger label and placeholder. |
| `searchable` | `searchable` | `bool` | `false` | Enables search filtering in full-screen mode. |
| `size` / `disabled` / `invalid` / `accessibility_label` | camelCase | standard | defaults | Framing and state. |

Events: `Change(Option<SharedString>)` (`onChange`), `OpenChange(bool)` (`onOpenChange`).

`NativeSelect` accepts `options` (`Vec<SelectItem>`), `value`, `default_value`, `size`, `disabled`, `invalid`, `accessibility_label` and emits `Change(SharedString)`.

## Date, Time, Recurrence & Looping Pickers

- `DatePicker`: `value` (`DatePickerValue`), `default_value` (`DateTime`), `min`/`max` (`Option<Date>`), `open`/`default_open`, `header`, `label`, `placeholder`, `date_format`, `size`, `disabled`, `invalid`, `accessibility_label`. Events: `Change(PickedDate)`, `OpenChange(bool)`.
- `TimePicker` (alias `TimeField`): `value`/`default_value` (`TimeOfDay`), `precision` (`TimePrecision`), `hour_cycle` (`Option<HourCycle>`), `min`/`max`, `open`/`default_open`, `header`, `label`, `size`, `disabled`, `invalid`, `accessibility_label`. Events: `Change(TimeOfDay)`, `OpenChange(bool)`.
- `DatePickerFlyout` (`src/ui/flyouts.rs`): standalone WP8.1/WinRT 3-column looping drum flyout with AppBar confirm/cancel rings — `open` (`false`), `title` (`Option<SharedString>`, default `"CHOOSE DATE"`), `year` (`2025`), `month` (`1`), `day` (`1`), `min_year` (`1900`), `max_year` (`2100`). Events: `Confirm(SharedString)` (`"YYYY-MM-DD"`), `Cancel`, `OpenChange(bool)`.
- `TimePickerFlyout` (`src/ui/flyouts.rs`): standalone WP8.1/WinRT looping time drum flyout — `open` (`false`), `title` (`Option<SharedString>`, default `"CHOOSE TIME"`), `hour` (`9`), `minute` (`0`), `use_24_hour` (`false`), `minute_increment` (`1`). Events: `Confirm(SharedString)` (24-hour `"HH:MM"`), `Cancel`, `OpenChange(bool)`.
- `CalendarDatePicker` (`src/ui/metro_controls.rs`): compact WP8.1/WinRT date field opening an anchored `Calendar` popover — `value` / `default_value` (`Option<SharedString>`, `"YYYY-MM-DD"`), `label`, `placeholder` (`"select a date"`), `disabled` (`false`). Events: `Change(SharedString)`, `OpenChange(bool)`.
- `TimeZonePicker` (`src/ui/metro_controls.rs`): classic WP8 `date+time` searchable full-screen time zone picker backed by built-in UTC/IANA presets (`TimeZoneOption { id, offset_label, name, offset_minutes }`) — `value` (`Option<SharedString>`), `default_value` (`"Asia/Shanghai"`), `options` (`Vec<TimeZoneOption>`), `label`, `searchable` (`true`), `disabled` (`false`). Event: `Change(SharedString)` (`id`).
- `TimeSpanPicker`: `label`, `value`/`default_value` (`TimeSpanValue { hours, minutes, seconds }`), `disabled`. Event: `Change(TimeSpanValue)`.
- `RecurringDaysPicker`: `label`, `selected_days`/`default_selected_days` (`Vec<SharedString>`), `disabled`. Summarizes as `"only once"`, `"weekdays"`, `"weekends"`, `"every day"`, or `"Mon, Wed, Fri"`. Event: `Change(Vec<SharedString>)`.
- `Calendar`: `value` (`CalendarValue`), `default_value` (`Date`), `range` (`false`), `min`/`max`, `disabled`, `first_day_of_week`, `number_of_months` (`1`), `year_range`. Event: `Change(Date)`.
- `LoopingSelector`: `items` (`Vec<SelectItem>`), `value`/`default_value`, `item_size` (`96.0`), `item_margin` (`6.0`), `expanded`/`default_expanded`. Events: `Change(SharedString)`, `ExpandedChange(bool)`.

## Interaction Notes

### Mobile Touch
- `Switch`, `Checkbox`, and `Radio` enforce `44pt` touch rows; `Slider`, `SuperSlider`, `RulerPicker`, `ColorSlider`, `ColorSpectrumPicker`, and `Rating` support continuous drag scrubbing (calling `claim_pointer` so parent scrollers do not hijack gestures).
- `LoopingSelector`, `DatePicker`, `TimePicker`, and `TimeSpanPicker` spin vertically via touch drag and confirm/cancel with round bottom AppBar buttons.

### Desktop Keyboard & Mouse
- `RadioGroup` supports roving arrow-key navigation; `Switch` and `Checkbox` toggle on `Enter`/`Space`.
- `Select` opens inline for short lists (`<= 5` items) or full-screen overlay for longer lists, closing on `Escape` or outside click.
- `ColorPicker` accepts direct hex entry when `show_hex_input` is enabled.
