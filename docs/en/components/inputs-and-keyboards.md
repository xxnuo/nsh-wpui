---
title: "Inputs & Keyboards"
description: "Input, SearchBox, PhoneTextBox, PasswordBox, Textarea, NumberInput, OtpInput (InputOtp), Combobox (AutoCompleteBox), Field, InputGroup, SpeechTextBox, ChatBubbleTextBox, WordFlowKeyboard, PhoneDialerPad, and PinPad."
section: components
order: 4
galleryCategory: "inputs"
---

Metro text fields contrast sharply with the screen background (`input_idle` transitioning to `input_bg` on focus), use `2px` borders and `3px` error bars when invalid, and pair directly with authentic Windows Phone soft-input panels: `WordFlowKeyboard`, `PhoneDialerPad`, and `PinPad`.

This page covers `Input`, `SearchBox`, `PhoneTextBox`, `PasswordBox`, `Textarea`, `NumberInput`, `OtpInput` (Rust alias: `InputOtp`), `Combobox` (Rust aliases: `AutoSuggestBox`, `AutoCompleteBox`), `Field` (`FieldGroup`, `FieldSet`, `FieldLegend`, `FieldLabel`, `FieldTitle`, `FieldDescription`, `FieldError`, `FieldSeparator`, `FieldContent`), `InputGroup` (`InputGroupAddon`, `InputGroupButton`, `InputGroupText`, `InputGroupInput`, `InputGroupTextarea`, `InputGroupPasswordToggle`), `SpeechTextBox`, `ChatBubbleTextBox`, `WordFlowKeyboard`, `PhoneDialerPad`, and `PinPad`.

## Usage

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

## Core Text & Numeric Inputs

### Input

Single-line `TextBox`. Supports `wp_sizable!` and `InputApi` methods.

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `value` | `value` | `Option<SharedString>` | `None` | Controlled text value. |
| `default_value` | `defaultValue` | `SharedString` | `""` | Uncontrolled initial value. |
| `placeholder` | `placeholder` | `Option<SharedString>` | `None` | Placeholder hint. |
| `size` | `size` | `ControlSize` | `Medium` | Size tier (`sm`, `md`, `lg`). |
| `variant` | `variant` | `InputVariant` | `Default` | Input framing variant. |
| `disabled` / `readonly` / `invalid` | same | `bool` | `false` | State flags (`invalid` draws a `3px` error bar). |
| `masked` | `masked` | `bool` | `false` | Masks entered characters. |
| `cleanable` | `cleanable` | `bool` | `false` | Shows trailing clear button when non-empty. |
| `max_length` | `maxLength` | `Option<u32>` | `None` | Character limit. |
| `keyboard_type` / `return_key_type` / `submit_behavior` / `auto_fill` / `auto_capitalize` / `auto_correct` / `keyboard_appearance` / `auto_focus` / `select_text_on_focus` | camelCase | NSH input types | defaults | Soft-keyboard and focus behavior. |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Screen reader label. |

Events: `Change(SharedString)` (`onChange`), `Submit(SharedString)` (`onSubmit`), `Focus` (`onFocus`), `Blur` (`onBlur`), `RevealedChange(bool)` (`onRevealedChange`).

### PhoneTextBox

WPToolkit `PhoneTextBox` calibrated to `WP8/Themes/Generic.xaml`, featuring a watermark `hint`, right-hand `36x36` action icon target (`26x26` glyph), and right-aligned `"{len}/{max}"` length indicator.

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `value` / `default_value` | `value` / `defaultValue` | `Option<SharedString>` / `SharedString` | `None` / `""` | Text value. |
| `hint` / `label` | `hint` / `label` | `Option<SharedString>` | `None` | Watermark hint and header label. |
| `action_icon` / `action_label` | `actionIcon` / `actionLabel` | `Option<IconName>` / `Option<SharedString>` | `None` | Trailing action glyph and accessible label. |
| `length_indicator_visible` | `lengthIndicatorVisible` | `bool` | `false` | Shows `"{len}/{max}"` counter. |
| `length_indicator_threshold` | `lengthIndicatorThreshold` | `usize` | `0` | Minimum length before indicator appears. |
| `displayed_max_length` | `displayedMaxLength` | `usize` | `0` | Counter denominator. |
| `max_length` | `maxLength` | `Option<u32>` | `None` | Hard input length cap. |
| `disabled` | `disabled` | `bool` | `false` | Disables editing and action tap. |

Events: `Change(SharedString)` (`onChange`), `Submit(SharedString)` (`onSubmit`), `ActionIconTap(SharedString)` (`onActionIconTap`).

### PasswordBox

Masked password entry with hold-to-reveal or toggle eye button (`reveal_mode: PasswordRevealMode`, `revealed: Option<bool>`, `default_revealed: bool`). Shares `Input` core flags and emits `Change`, `Submit`, `Focus`, `Blur`, `RevealedChange`.

### Textarea

Multi-line box defaulting to `rows: 4` and `submit_behavior: SubmitBehavior::Newline`. Events: `Change(SharedString)`, `Submit(SharedString)`, `Focus`, `Blur`.

### NumberInput

Numeric stepper (`value`, `default_value`, `min`, `max`, `step = 1.0`, `size`, `disabled`, `readonly`, `invalid`, `placeholder`, `prefix`, `suffix`, `accessibility_label`). Events: `Change(Option<f64>)`, `Submit(Option<f64>)`, `Focus`, `Blur`, `RevealedChange(bool)`.

### OtpInput (`InputOtp`)

Segmented `0px` PIN/OTP boxes (`length = 6`, `validation_type: OtpInputValidationType`, `value`, `default_value`, `groups = 1`, `masked = false`, `disabled`, `invalid`, `accessibility_label`). Alias: `InputOtp`. Events: `Change(SharedString)`, `Complete(SharedString)`, `Focus`, `Blur`.

## Combobox (`AutoCompleteBox` / `AutoSuggestBox`)

Rust aliases: `AutoSuggestBox`, `AutoCompleteBox`. `ComboboxFilterMode`: `"contains"` (default) | `"startsWith"` | `"containsCaseSensitive"` | `"startsWithCaseSensitive"` | `"none"`.

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `items` | `items` | `Vec<SelectItem>` | `[]` | Candidate suggestions (`{ value, label, group?, disabled }`). |
| `value` / `default_value` | `value` / `defaultValue` | `Option<Vec<SharedString>>` / `Vec<SharedString>` | `None` / `[]` | Selected values. |
| `multiple` | `multiple` | `bool` | `false` | Allows multi-selection. |
| `query` / `default_query` | `query` / `defaultQuery` | `Option<SharedString>` | `None` | Search text. |
| `open` / `default_open` | `open` / `defaultOpen` | `Option<bool>` / `bool` | `None` / `false` | Suggestion popup state. |
| `minimum_prefix_length` | `minimumPrefixLength` | `usize` | `0` | Minimum query length before filtering opens. |
| `filter_mode` | `filterMode` | `ComboboxFilterMode` | `Contains` | Substring/prefix matching rule. |
| `max_suggestions` | `maxSuggestions` | `u32` | `5` | Maximum visible dropdown items. |
| `empty_text` | `emptyText` | `Option<SharedString>` | `None` | Message when no items match. |
| `placeholder` / `size` / `disabled` / `invalid` / `accessibility_label` | camelCase | standard | defaults | Framing and state. |

Events: `Change(Vec<SharedString>)` (`onChange`), `QueryChange(SharedString)` (`onQueryChange`), `OpenChange(bool)` (`onOpenChange`).

## SearchBox

Windows 8 / Metro search input (`src/ui/metro_controls.rs`, `wp::search_box()`) featuring live filtered suggestions, recent search history displayed when empty and focused, inline clear button, and Enter / search-icon query submission.

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `value` / `default_value` | `value` / `defaultValue` | `Option<SharedString>` / `SharedString` | `None` / `""` | Controlled or initial search query. |
| `placeholder` | `placeholder` | `SharedString` | `"search"` | Placeholder text when the query is empty. |
| `suggestions` | `suggestions` | `Vec<SharedString>` | `[]` | Candidate search suggestions filtered live as the user types. |
| `history` | `history` | `Vec<SharedString>` | `[]` | Recent search queries shown when focused with an empty query. |
| `max_suggestions` | `maxSuggestions` | `u32` | `5` | Maximum number of suggestion or history rows displayed. |
| `disabled` | `disabled` | `bool` | `false` | Disables text entry, clear action, and query submission. |

Events: `SearchBoxEvent::Change(SharedString)` (`onChange`), `SearchBoxEvent::QuerySubmitted(SharedString)` (`onQuerySubmitted`), `SearchBoxEvent::SuggestionChosen(SharedString)` (`onSuggestionChosen`), `SearchBoxEvent::Clear` (`onClear`).

## Field & InputGroup

- `Field`: `label`, `description`, `error`, `required` (`false`), `orientation` (`FieldOrientation`), `invalid` (`false`), `disabled` (`false`), `children`. Composable parts: `FieldGroup`, `FieldSet`, `FieldLegend`, `FieldLabel`, `FieldTitle`, `FieldDescription`, `FieldError`, `FieldSeparator`, `FieldContent`.
- `InputGroup`: `size` (`ControlSize`), `children`. Composable parts: `InputGroupAddon`, `InputGroupButton`, `InputGroupText`, `InputGroupInput`, `InputGroupTextarea`, `InputGroupPasswordToggle`.
- `Form` family (`src/ui/fields.rs`) also exports `Form`, `FormField`, `FormItem`, `FormLabel`, `FormControl`, `FormDescription`, `FormMessage`, and `Label`.

## Toolkit Text Inputs

- `SpeechTextBox`: watermark `hint`, mic recognition trigger, `Change`, `Submit`, `SpeechRecognized(SharedString)`, `ListeningChange(bool)`.
- `ChatBubbleTextBox`: integrated `18x12` speech-bubble tail (`bubble_direction: ChatBubbleDirection`, `return_key_type = Send`). Events: `Change(SharedString)`, `Submit(SharedString)`.

## Soft Input Panels

### WordFlowKeyboard

Windows Phone QWERTY + `123&` symbol layers, Shift/Caps, top prediction strip, and `canvas` swipe-trail word resolution with sound/haptic feedback.

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `open` | `open` | `bool` | `true` | Shows or hides the keyboard panel. |
| `value` / `default_value` | `value` / `defaultValue` | `Option<SharedString>` / `SharedString` | `None` / `""` | Current text buffer. |
| `show_suggestions` | `showSuggestions` | `bool` | `true` | Displays the Word Flow prediction strip. |
| `suggestions` | `suggestions` | `Option<Vec<SharedString>>` | `None` | Custom prediction words. |
| `enter_label` | `enterLabel` | `SharedString` | `"enter"` | Return key label. |

Events: `Key(SharedString)` (`onKey`), `Change(SharedString)` (`onChange`), `Backspace` (`onBackspace`), `Submit(SharedString)` (`onSubmit`).

### PhoneDialerPad

Telephone keypad (`1` `oo` .. `9` `WXYZ`, long-press `0` -> `+`, `*`, `#`) with ITU-T DTMF feedback and `tabular_nums` display.
- Props: `value`, `default_value`, `show_call_button` (`true`), `show_display` (`true`).
- Events: `Digit(SharedString)` (`onDigit`), `Change(SharedString)` (`onChange`), `Call(SharedString)` (`onCall`), `Backspace` (`onBackspace`).

### PinPad

Lock-screen numeric PIN keypad with masked square indicators.
- Props: `min_length` (`4`), `max_length` (`8`), `title` (`"enter PIN"`), `error` (`Option<SharedString>`), `show_cancel` (`true`).
- Events: `Digit(SharedString)` (`onDigit`), `Submit(SharedString)` (`onSubmit`), `Cancel` (`onCancel`).

## Interaction Notes

### Mobile Touch
- `PasswordBox` supports revealing characters via its eye button; `PhoneTextBox` provides a `36x36` action hit target.
- `WordFlowKeyboard` tracks continuous drag gestures for swipe-trail word input and pops key previews above the finger.
- `PhoneDialerPad` triggers long-press `0` -> `+` and plays DTMF audio/haptic cues via `WpFeedback`.

### Desktop Keyboard & Mouse
- Physical keyboard typing drives `Input`, `Textarea`, `NumberInput`, `OtpInput`, and `Combobox` directly; `Combobox` highlights matching query substrings and caps visible suggestions at `max_suggestions` (`5`).
- `Input` / `PhoneTextBox` / `PasswordBox` submit on `Enter` (`submit_behavior = BlurAndSubmit`); `Textarea` inserts newlines by default.
- `NumberInput` accepts step increments via `-`/`+` buttons or arrow keys.
