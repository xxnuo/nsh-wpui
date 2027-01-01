---
title: "Actions"
description: "Windows Phone Metro action controls including Button, IconButton, RepeatButton, SplitButton, DropDownButton, RoundButton, RoundToggleButton, ButtonGroup, Toggle, ToggleGroup, and Link."
section: components
order: 1
galleryCategory: "buttons"
---

Action controls follow the Windows Phone 7/8 Metro UI grammar: sharp `0px` corners, `2px` high-contrast borders, lowercase default button text (opt out via `preserve_case` / `preserveCase`), reverse-video press inversion, and 2.5D `press_tilt` / `control_tilt` feedback. Circular `IconButton` rings (`40pt` default) mirror ApplicationBar chrome.

This page covers `Button`, `IconButton`, `RepeatButton`, `SplitButton` (`SplitButtonItem`), `DropDownButton`, `RoundButton`, `RoundToggleButton`, `ButtonGroup` (`ButtonGroupSeparator`, `ButtonGroupText`), `Toggle`, `ToggleGroup` (`ToggleGroupItem`), and `Link` (Rust alias: `HyperlinkButton`). For Coding4Fun extras, see also `RectangularButton` and `OpacityToggleButton` in `src/ui/toolkit_ext.rs`.

## Usage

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
                    .on_press(|_| { /* handle save */ }),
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

## Shared Enums & Shorthands

- `ButtonVariant`: `"default"` | `"primary"` | `"secondary"` | `"ghost"` | `"danger"` | `"link"` (Rust shorthands via `wp_button_variants!`: `.primary()`, `.secondary()`, `.ghost()`, `.danger()`, `.link()`).
- `ControlSize`: `"sm"` (`Small`) | `"md"` (`Medium`, default) | `"lg"` (`Large`) (Rust shorthands via `wp_sizable!`: `.small()`, `.medium()`, `.large()`).
- `IconButtonVariant`: `"circle"` (default) | `"default"` | `"primary"` | `"secondary"` | `"ghost"` | `"danger"` | `"square"` (Rust shorthands on `IconButtonElement`: `.circle()`, `.ghost()`, `.primary()`, `.secondary()`, `.danger()`).
- `ToggleVariant`: `"default"` | `"ghost"`.
- `LinkTarget`: `"system"` (default) | `"app"`.

## Button

Rust constructor: `wp::button(label)`. Height tiers: `sm` (`32pt`), `md` (`44pt`), `lg` (`52pt`).

### Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `label` | `label` | `Option<SharedString>` | `None` | Visible label (lowercased unless `preserve_case` is true). |
| `variant` | `variant` | `ButtonVariant` | `Default` | Visual style variant. |
| `size` | `size` | `ControlSize` | `Medium` | Size tier (`sm`, `md`, `lg`). |
| `icon` | `icon` | `Option<IconName>` | `None` | Optional leading `WindowsIcons` glyph. |
| `preserve_case` | `preserveCase` | `bool` | `false` | Keeps original letter casing. |
| `loading` | `loading` | `bool` | `false` | Shows spinning refresh glyph and suppresses presses. |
| `disabled` | `disabled` | `bool` | `false` | Disables interaction and dims with `PhoneDisabledBrush`. |
| `selected` | `selected` | `bool` | `false` | Renders active accent fill. |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Screen reader label override. |
| `children` | `children` | `Children` | — | Optional child elements after the label. |

### Events

| Rust variant | TSX handler | Payload | Description |
| --- | --- | --- | --- |
| `ButtonEvent::Press` | `onPress` | — | Activated via pointer press/tap or `Enter`/`Space`. |
| `ButtonEvent::Click` | `onClick` | — | Alias emitted alongside `Press`. |

## IconButton

Rust constructor: `wp::icon_button(icon_name, label)`. Side tiers: `sm` (`32pt`), `md` (`40pt`), `lg` (`48pt`).

### Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `icon` | `icon` | `IconName` | `IconName::Add` | Monochrome `WindowsIcons` glyph. |
| `variant` | `variant` | `IconButtonVariant` | `Circle` | Circular ring or sharp square framing. |
| `square` | `square` | `bool` | `false` | Forces `0px` sharp square frame. |
| `size` | `size` | `ControlSize` | `Medium` | Size tier (`sm`, `md`, `lg`). |
| `tooltip` | `tooltip` | `Option<SharedString>` | `None` | Tooltip hint on hover/focus. |
| `label` | `label` | `Option<SharedString>` | `None` | Accessible name (falls back to `tooltip` or icon name). |
| `disabled` | `disabled` | `bool` | `false` | Disables interaction and dims the button. |
| `selected` | `selected` | `bool` | `false` | Highlights with accent fill. |
| `loading` | `loading` | `bool` | `false` | Replaces glyph with spinner and blocks presses. |

### Events

Shares `ButtonEvent`: `Press` (`onPress`) and `Click` (`onClick`).

## RoundButton & RoundToggleButton

Coding4Fun Toolkit standalone circular `2px`-bordered buttons (`src/ui/toolkit.rs`) with optional caption labels.

### RoundButton Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `icon` | `icon` | `Option<IconName>` | `None` | Optional icon glyph. |
| `label` | `label` | `Option<SharedString>` | `None` | Optional caption label below/beside the ring. |
| `size` | `size` | `f32` | `44.0` | Diameter in points. |
| `disabled` | `disabled` | `bool` | `false` | Disables interaction. |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Accessible name override. |

Event: `RoundButtonEvent::Press` (`onPress`).

### RoundToggleButton Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `icon` | `icon` | `Option<IconName>` | `None` | Optional icon glyph. |
| `label` | `label` | `Option<SharedString>` | `None` | Optional caption label. |
| `checked` | `checked` | `Option<bool>` | `None` | Controlled checked state. |
| `default_checked` | `defaultChecked` | `bool` | `false` | Uncontrolled initial state. |
| `size` | `size` | `f32` | `44.0` | Diameter in points. |
| `disabled` | `disabled` | `bool` | `false` | Disables interaction. |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Accessible name override. |

Event: `RoundToggleButtonEvent::Change(bool)` (`onChange(checked)`).

## ButtonGroup

Joins child buttons, `ButtonGroupSeparator`, and `ButtonGroupText` with `-2px` overlapping borders. Shorthands: `.horizontal()`, `.vertical()`, `.small()`, `.medium()`, `.large()`.

### ButtonGroup Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `orientation` | `orientation` | `Axis` | `Axis::Horizontal` | Stack direction (`horizontal` or `vertical`). |
| `size` | `size` | `ControlSize` | `Medium` | Propagated size tier for child controls. |
| `disabled` | `disabled` | `bool` | `false` | Disables every child inside the group. |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Group accessible label. |
| `children` | `children` | `Children` | — | Buttons, separators, and `ButtonGroupText` cells. |

`ButtonGroupSeparator` accepts no props or events. `ButtonGroupText` accepts `text` (`Option<SharedString>`), `size` (`ControlSize`), and `children` (`Children`).

## Toggle, ToggleGroup & ToggleGroupItem

Rust constructors: `wp::toggle(label)`, `wp::toggle_group()`, `wp::toggle_group_item(value, label)`. `ToggleGroup` supports `.horizontal()` / `.vertical()` and size shorthands.

### Toggle Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `label` | `label` | `Option<SharedString>` | `None` | Visible label. |
| `pressed` | `pressed` | `Option<bool>` | `None` | Controlled pressed state. |
| `default_pressed` | `defaultPressed` | `bool` | `false` | Uncontrolled initial state. |
| `variant` | `variant` | `ToggleVariant` | `Default` | `default` (`2px` border) or `ghost`. |
| `size` | `size` | `ControlSize` | `Medium` | Size tier. |
| `icon` | `icon` | `Option<IconName>` | `None` | Optional leading icon. |
| `preserve_case` | `preserveCase` | `bool` | `false` | Preserves original text casing. |
| `disabled` | `disabled` | `bool` | `false` | Disables interaction. |
| `value` | `value` | `Option<SharedString>` | `None` | Value key when nested inside a group. |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Screen reader label. |
| `children` | `children` | `Children` | — | Optional child elements. |

Events: `ToggleEvent::Change(bool)` (`onChange(pressed)`), `ToggleEvent::Press` (`onPress`).

### ToggleGroup Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `value` | `value` | `Option<Vec<SharedString>>` | `None` | Controlled selected values. |
| `default_value` | `defaultValue` | `Vec<SharedString>` | `[]` | Uncontrolled initial selection. |
| `multiple` | `multiple` | `bool` | `false` | Enables multi-selection. |
| `variant` | `variant` | `ToggleVariant` | `Default` | Propagated framing variant. |
| `size` | `size` | `ControlSize` | `Medium` | Propagated size tier. |
| `orientation` | `orientation` | `Axis` | `Axis::Horizontal` | Horizontal or vertical strip layout. |
| `spacing` | `spacing` | `f32` | `0.0` | Gap between items (`0.0` overlaps borders). |
| `disabled` | `disabled` | `bool` | `false` | Disables all items. |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Group accessible label. |
| `children` | `children` | `Children` | — | `ToggleGroupItem` children. |

Event: `ToggleGroupEvent::Change(Vec<SharedString>)` (`onChange(value)`).

### ToggleGroupItem Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `value` | `value` | `SharedString` | `""` | Unique value emitted in `ToggleGroupEvent::Change`. |
| `label` | `label` | `Option<SharedString>` | `None` | Visible label. |
| `icon` | `icon` | `Option<IconName>` | `None` | Optional leading icon. |
| `preserve_case` | `preserveCase` | `bool` | `false` | Preserves original casing. |
| `disabled` | `disabled` | `bool` | `false` | Disables this item. |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Screen reader label. |
| `children` | `children` | `Children` | — | Optional child elements. |

## Link (`HyperlinkButton`)

Rust constructor: `wp::link(label, href)`. Rust type alias: `HyperlinkButton`.

### Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `label` | `label` | `Option<SharedString>` | `None` | Visible link text. |
| `href` | `href` | `Option<SharedString>` | `None` | Target URI or route string. |
| `open_with` | `openWith` | `LinkTarget` | `System` | `system` opens externally; `app` delegates to handlers. |
| `disabled` | `disabled` | `bool` | `false` | Disables activation. |
| `current` | `current` | `bool` | `false` | Marks the active navigation destination. |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Screen reader label. |
| `children` | `children` | `Children` | — | Optional inline child content. |

### Events

| Rust variant | TSX handler | Payload | Description |
| --- | --- | --- | --- |
| `LinkEvent::Open(SharedString)` | `onOpen` | `href: string` | Emitted with destination URL/route. |
| `LinkEvent::Press` | `onPress` | — | Emitted on activation. |
| `LinkEvent::Click` | `onClick` | — | Alias emitted alongside `Press`. |

## RepeatButton, SplitButton & DropDownButton

WinRT / Metro extended action controls from `src/ui/metro_controls.rs` (`wp::repeat_button()`, `wp::split_button()`, `wp::drop_down_button()`).

### RepeatButton

Press-and-hold button (`Windows.UI.Xaml.Controls.Primitives.RepeatButton`) that emits `Click` immediately on press-down and repeats periodically while held, with reverse-video feedback and 2.5D `control_tilt`.

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `label` | `label` | `Option<SharedString>` | `None` | Optional visible button label. |
| `icon` | `icon` | `Option<IconName>` | `None` | Optional leading Windows Phone icon. |
| `variant` | `variant` | `ButtonVariant` | `Default` | Visual style variant. |
| `delay_ms` | `delayMs` | `u32` | `400` | Initial hold delay in milliseconds before repeating begins. |
| `interval_ms` | `intervalMs` | `u32` | `100` | Interval in milliseconds between repeated `Click` events. |
| `disabled` | `disabled` | `bool` | `false` | Disables presses and cancels active repeat timers. |
| `children` | `children` | `Children` | — | Optional child elements inside the button. |

Event: `RepeatButtonEvent::Click` (`onClick`).

### SplitButton & DropDownButton

Shared menu item type `SplitButtonItem`: `{ id, label, icon?, disabled }` (Rust builder: `SplitButtonItem::new(id, label).icon(...).disabled(...)`).

- **`SplitButton`**: Split primary action segment + `2px` vertical divider + `44pt` chevron toggle opening a `0px` `PhoneChromeBrush` dropdown menu.
  - Props: `label` (`SharedString`), `icon` (`Option<IconName>`), `variant` (`ButtonVariant`), `items` (`Vec<SplitButtonItem>`), `disabled` (`false`), `open` (`Option<bool>`).
  - Events: `SplitButtonEvent::Click` (`onClick`), `SplitButtonEvent::Select(SharedString)` (`onSelect(id)`), `SplitButtonEvent::OpenChange(bool)` (`onOpenChange(open)`).
- **`DropDownButton`**: Unified action button with trailing chevron opening a `0px` `PhoneChromeBrush` dropdown menu.
  - Props: `label` (`SharedString`), `icon` (`Option<IconName>`), `variant` (`ButtonVariant`), `items` (`Vec<SplitButtonItem>`), `disabled` (`false`), `open` (`Option<bool>`).
  - Events: `DropDownButtonEvent::Select(SharedString)` (`onSelect(id)`), `DropDownButtonEvent::OpenChange(bool)` (`onOpenChange(open)`).

```tsx
import { DropDownButton, RepeatButton, SplitButton } from "nsh-wpui";

<RepeatButton label="+1" delayMs={350} intervalMs={80} onClick={() => {}} />
<SplitButton
  label="Reply"
  icon="mail"
  items={[
    { id: "reply-all", label: "Reply all", icon: "people", disabled: false },
    { id: "forward", label: "Forward", icon: "share", disabled: false },
  ]}
  onClick={() => {}}
  onSelect={(id) => console.log(id)}
/>
<DropDownButton
  label="Export"
  items={[{ id: "pdf", label: "Export PDF", disabled: false }]}
  onSelect={(id) => console.log(id)}
/>
```

## Additional Toolkit Buttons

`src/ui/toolkit_ext.rs` also exports two Coding4Fun controls:
- `RectangularButton`: `width_px` (`70.0`), `height_px` (`70.0`), `icon`, `label`, `accent` (`false`), `disabled` (`false`); event `Clicked` (`onClicked`).
- `OpacityToggleButton`: `checked` (`false`), `unchecked_opacity` (`0.45`), `checked_opacity` (`1.0`), `icon`, `label`, `size_px` (`48.0`), `disabled` (`false`); event `Changed(bool)` (`onChanged(checked)`).

## Interaction Notes

### Mobile Touch
- Standard `Button` (`md`) and `Link` enforce a `44pt` minimum touch target height; smaller icons (`IconButton`, `RoundButton`) apply touch hit-slop automatically.
- Touch down triggers reverse-video color inversion (`contrast_bg` / `contrast_fg`) and pointer-relative 2.5D `control_tilt` / `press_tilt`, resetting cleanly on release or pointer exit.

### Desktop Keyboard & Mouse
- All action controls activate on `Enter` and `Space` and show an accent `focus_visible` outline.
- `ButtonGroup` and `ToggleGroup` implement roving focus with `ArrowLeft`/`ArrowRight` (horizontal), `ArrowUp`/`ArrowDown` (vertical), `Home`, and `End`.
- Hover applies subtle foreground wash and accent border highlights (`Link` underlines on hover and focus).
