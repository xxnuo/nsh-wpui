---
title: "TSX & Rust Authoring Guide"
description: "Dual-language conventions across Rust and TSX: controlled vs uncontrolled props, reactive closures vs signals, builder shorthands, Slot props, event payloads, modules, and generated .d.ts types."
section: guides
order: 8
---

`nsh-wpui` follows the same dual-language architecture popularized by `nsh-shadcn`: every component is authored once in Rust with `#[component]`, `#[derive(Props)]`, `#[derive(Event)]`, `#[derive(PropEnum)]`, and `#[derive(JsObject)]`, then exported via `#[native_module("nsh-wpui")]` to TSX with generated TypeScript declarations.

## Naming & Mapping Conventions

| Concept | Rust | TSX |
| --- | --- | --- |
| Component | `wp::button("save")` / `ToggleSwitch` / `WpShell` | `<Button label="save" />` / `<Switch />` / `<WpShell />` |
| Prop name | `snake_case` (e.g. `default_checked`, `application_bar`) | `camelCase` (e.g. `defaultChecked`, `applicationBar`) |
| `PropEnum` variant | `WpAccent::Cyan`, `ControlSize::Small` (`#[prop(rename = "sm")]`) | `"cyan"`, `"sm"` |
| Event handler | `.on_change(move \|v: &bool\| ...)` / `.on_press(...)` | `onChange={({ checked }) => ...}` / `onPress={() => ...}` |
| Module call | `wp::set_mode(ThemeMode::Light)` | `WpTheme.setMode("light")` |
| Toast call | `wp::toast("Saved")` | `toast("Saved")` or `toast({ title: "Saved", kind: "success" })` |

## Controlled vs Uncontrolled Props

Interactive components accept paired props so you can choose local state or lifted state:

- **Uncontrolled**: Pass `default_*` (`default_checked`, `default_active`, `default_open`, `default_route`, `default_view`, `default_flipped`, `default_locked`) and let the component manage its own signal.
- **Controlled**: Pass the `Option<T>` value prop (`checked`, `active`, `open`, `route`, `view`, `flipped`, `locked`) and write back inside the matching `on_*_change` / `on_navigate` handler.

```rust
use nsh_core::prelude::*;
use nsh_wpui as wp;

#[component]
pub fn SwitchPair() -> impl IntoElement {
    let wifi = signal(true);

    view()
        .gap(px(12.0))
        // Uncontrolled: manages its own state starting at true
        .child(wp::toggle_switch("Bluetooth").default_checked(true))
        // Controlled: bound to external signal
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
      {/* Uncontrolled */}
      <Switch label="Bluetooth" defaultChecked={true} />
      {/* Controlled */}
      <Switch
        label="Wi-Fi"
        checked={wifi()}
        onChange={({ checked }) => wifi.set(checked)}
      />
    </view>
  );
}
```

## Reactive Closures (Rust) vs Signals (TSX)

In Rust, `Prop<T>` accepts either a static value or a reactive closure (`move || sig.get()`). In TSX, NSH signals are called as functions (`wifi()`) inside JSX props, and NSH tracks reads inside reactive bindings automatically:

- **Rust**: Pass `move || Some(open.get())` for `Prop<Option<bool>>`, `move || sig.get()` for `Prop<bool>` / `Prop<SharedString>`, and capture `let t = wp::scoped_theme();` before entering color closures (`.bg(move || t.surface())`).
- **TSX**: Pass `open={open()}` and update with `open.set(next)`.

> Never read `tokens::*` directly inside a Rust reactive closure if the component may live inside a `<ThemeScope>`. Capture `let t = wp::scoped_theme();` synchronously in the component body first.

## Rust Builder Shorthands

`src/foundation/shorthand.rs` defines shared enums (`ControlSize`, `ButtonVariant`) and fluent macros so Rust code stays terse:

- **Variant shorthands (`wp_button_variants!`)** on `ButtonElement`: `.primary()`, `.secondary()`, `.ghost()`, `.danger()`, `.link()`. (Also `wp::button_ghost`, `wp::button_danger`, `wp::button_link`.)
- **Size shorthands (`wp_sizable!`)** on `ButtonElement`, `IconButtonElement`, `ButtonGroupElement`, `ButtonGroupTextElement`, `ToggleElement`, `ToggleGroupElement`, `RatingElement`, `BadgeElement`, `FilterChipElement`, `InputElement`, `TextareaElement`, `PasswordBoxElement`, `InputGroupElement`, `NumberInputElement`, `ComboboxElement`, `TabsElement`, `SelectElement`, `NativeSelectElement`, `DatePickerElement`, `TimePickerElement`: `.small()` (`"sm"`), `.medium()` (`"md"`), `.large()` (`"lg"`).
- **IconButton variants** on `IconButtonElement`: `.circle()`, `.ghost()`, `.primary()`, `.secondary()`, `.danger()`.
- **Orientation shorthands** on `ButtonGroupElement` (and `wp_axis_shorthands!`): `.horizontal()`, `.vertical()`.
- **Ergonomic constructors**: `wp::button(label)`, `wp::icon_button(icon, label)`, `wp::toggle_switch(label)`, `wp::heading(text)`, `wp::subheader(text)`, `wp::title(text)`, `wp::subtitle(text)`, `wp::body(text)`, `wp::caption(text)`, `wp::code(text)`, `wp::markdown(src)`, `wp::wp_icon(name)`, `wp::badge(label)`, `wp::filter_chip(label)`, `wp::kbd(key)`, `wp::shortcut(keys)`, `wp::avatar(name)`, `wp::panel(title)`, `wp::empty_state(title)`.

## `Slot` Props

Named sub-regions use `Prop<Option<Slot>>` in Rust and accept JSX elements directly in TSX:

| Component | Rust Builder | TSX Prop |
| --- | --- | --- |
| `WpShell` | `.application_bar(...)`, `.action_center(...)`, `.lock_screen(...)`, `.task_switcher(...)` | `applicationBar`, `actionCenter`, `lockScreen`, `taskSwitcher` |
| `Panorama` | `.backdrop(...)` | `backdrop` |
| `StartScreen` | `.app_list(...)` | `appList` |
| `WpOsShell` | `.gallery_slot(...)` | `gallerySlot` |

## Event Payloads (`#[args(...)]`)

Every `#[derive(Event)]` enum variant maps directly to a TSX callback prop. Named payloads annotated with `#[args(name)]` are passed as destructurable objects in TSX and as references in Rust:

```rust
// Rust: variant ActionCenterOpenChange(bool) with #[args(open)]
wp::wp_shell()
    .action_center_open(move || Some(ac_open.get()))
    .on_action_center_open_change(move |v: &bool| ac_open.set(*v))
    .on_back(move || handle_back())
```

```tsx
// TSX: destructure the #[args(...)] field name
<WpShell
  actionCenterOpen={acOpen()}
  onActionCenterOpenChange={({ open }) => acOpen.set(open)}
  onBack={() => handleBack()}
/>
```

Unit variants such as `Press`, `Click`, `Back`, `Forward`, `Start`, `Search`, and `Unlock` take zero arguments in both Rust and TSX.

## Runtime Modules & Flat Exports

`#[native_module("nsh-wpui")]` registers five runtime modules alongside all components:

- **`WpTheme`**: `applyTheme`, `setMode`, `setAccent`, `setCustomAccent` (returns `Promise<void>`), `current`, `onChange`.
- **`WpIcons`**: `count`, `all`, `search`.
- **`WpFeedback`**: `playSound`, `playDtmf`, `haptic`, `setEnabled`, `ringtones` (8 classic synthesized Windows Phone ringtones).
- **`WpI18n`**: `current`, `set`, `followSystem`, `available`, `isRtl`, `text`.
- **`WpKernel`**: `apps`, `installedApps`, `install`, `uninstall`, `launch`, `goHome`, `goBack`, `running`, `backstack`, `getSetting`, `setSetting`, `pushTileUpdate`, `notify`, `notifications`, `dismissNotification`, `clearNotifications`, `vfsList`, `vfsRead`, `vfsWrite`, `vfsMkdir`, `vfsRemove`, `vfsUsage`, `onChange`.
- **Flat toast exports (`#[module(flat)]`)**: `toast(toast)`, `dismissToast(id)`, `dismissAllToasts()`, and `TOAST_TIMEOUT`.

## Generated `.d.ts` Declarations

TypeScript definitions are generated straight from the Rust registry using NSH's declaration emitter (requiring the `declarations` feature on `nsh-core`, already enabled in `[dev-dependencies]`):

```rust
let dts: String = nsh_core::element::declarations(&nsh_wpui::registry(), &[]);
```

`tests/exports.rs` verifies in CI that:

- Every exported component, `*Props` struct and field, `*Event` enum and variant, `PropEnum`, and `JsObject` has Rust `///` doc comments (which become JSDoc comments in `.d.ts`).
- Every control row (#1–#142) in `CONTROLS.md` is present in the generated `.d.ts`.
- All 20 `WpAccent` variants, `ThemeMode`, `WpTheme`, `WpIcons`, `WpFeedback`, `WpKernel`, and `toast` exports match their declared TypeScript signatures.
