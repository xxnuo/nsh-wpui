---
title: "Theming & Accents"
description: "OLED Dark and Light polarity, High Contrast Black/White, WpEra presets (WP7/WP8/WP8.1), all 20 official WP8 accents, 10 classic WP7 accents, custom hex injection, ThemeScope, reactive tokens, and themes/wpui.json."
section: guides
order: 3
---

Every `nsh-wpui` surface resolves its palette from a unified semantic model built around true OLED Dark (`#000000`) and pure Light (`#FFFFFF`) polarity, paired with a Windows Phone accent color (`PhoneAccentBrush`).

## Theme Polarity (`ThemeMode`)

`ThemeMode` defines two high-contrast bases (`src/theme.rs`):

| Token | `ThemeMode::Dark` (default) | `ThemeMode::Light` | Role |
| --- | --- | --- | --- |
| `background` | `#000000` | `#FFFFFF` | `PhoneBackgroundBrush` |
| `surface` | `#1A1A1A` | `#F2F2F2` | Secondary tiles and elevated surfaces |
| `inset` | `#282828` | `#E2E2E2` | Tracks, skeletons, recessed wells |
| `chrome` | `#1F1F1F` | `#E6E6E6` | `PhoneChromeBrush` (`ApplicationBar`, `Dialog`, `StatusBar`) |
| `foreground` | `#FFFFFF` | `#000000` | `PhoneForegroundBrush` |
| `subtle` | `#FFFFFFAD` | `#0000009E` | `PhoneSubtleBrush` secondary copy |
| `dim` | `#FFFFFF5C` | `#00000057` | Inactive Pivot headers and placeholders |
| `disabled` | `foreground` @ 40% | `foreground` @ 40% | `PhoneDisabledBrush` |
| `contrast-bg` | `#FFFFFF` | `#000000` | `PhoneContrastBackgroundBrush` |
| `contrast-fg` | `#000000` | `#FFFFFF` | `PhoneContrastForegroundBrush` |
| `border` | `#FFFFFF38` | `#00000033` | Subtle `1px` hairline divider |
| `control-border` | `#FFFFFF` | `#000000` | High-contrast `2px` control outline |
| `input-bg` | `#FFFFFF` | `#FFFFFF` | Focused text box background (`3px` Accent focus border) |
| `input-idle` | `#FFFFFFD6` | `#00000014` | Idle text box fill (WP7/8 solid light-gray block in dark) |
| `input-idle-border` | `#00000000` | `#0000009E` | Idle text box stroke |
| `input-fg` | `#000000` | `#000000` | Text box foreground (pure black in both modes) |
| `danger` | `#E51400` | `#E51400` | Official WP7/8 destructive / validation error brush |
| `warning` | `#F09609` | `#F09609` | Official WP7/8 warning semantic brush |
| `success` | `#339933` | `#339933` | Official WP7/8 success semantic brush |
| `info` | `#1BA1E2` | `#1BA1E2` | Official WP7/8 informational semantic brush |
| `scrim` | `#000000AD` | `#FFFFFFB8` | `PhoneSemitransparentBrush` modal scrim |

> **WP7/8 Dark-Mode Input & Semantic Palette Spec**: In `ThemeMode::Dark`, text boxes rest as translucent light-gray solid blocks (`#FFFFFFD6`) with `#000000` text and no outer stroke, switching to pure white (`#FFFFFF`) with `#000000` text and a `3px` (`tokens::ACCENT_BAR`) Accent border on focus. Both `Dark` and `Light` modes share the unified official WP7/8 semantic colors: `danger #E51400`, `warning #F09609`, `success #339933`, and `info #1BA1E2`.

## Official Windows Phone 8 Accents (`WpAccent`)

All 20 official WP8 accent presets are available in `WpAccent::ALL` (default: `WpAccent::Cyan`):

| Enum Variant | TSX Name | Hex | Enum Variant | TSX Name | Hex |
| --- | --- | --- | --- | --- | --- |
| `WpAccent::Lime` | `"lime"` | `#A4C400` | `WpAccent::Crimson` | `"crimson"` | `#A20025` |
| `WpAccent::Green` | `"green"` | `#60A917` | `WpAccent::Red` | `"red"` | `#E51400` |
| `WpAccent::Emerald` | `"emerald"` | `#008A00` | `WpAccent::Orange` | `"orange"` | `#FA6800` |
| `WpAccent::Teal` | `"teal"` | `#00ABA9` | `WpAccent::Amber` | `"amber"` | `#F0A30A` |
| `WpAccent::Cyan` | `"cyan"` | `#1BA1E2` | `WpAccent::Yellow` | `"yellow"` | `#E3C800` |
| `WpAccent::Cobalt` | `"cobalt"` | `#0050EF` | `WpAccent::Brown` | `"brown"` | `#825A2C` |
| `WpAccent::Indigo` | `"indigo"` | `#6A00FF` | `WpAccent::Olive` | `"olive"` | `#6D8764` |
| `WpAccent::Violet` | `"violet"` | `#AA00FF` | `WpAccent::Steel` | `"steel"` | `#647687` |
| `WpAccent::Pink` | `"pink"` | `#F472D0` | `WpAccent::Mauve` | `"mauve"` | `#76608A` |
| `WpAccent::Magenta` | `"magenta"` | `#D80073` | `WpAccent::Taupe` | `"taupe"` | `#87794E` |

Each `WpAccent` exposes `.rgb_u32()`, `.hex()`, `.name()`, and `.hsla()`.

## Classic Windows Phone 7 Accents (`Wp7Accent`)

All 10 classic WP7 accent presets are exposed via `Wp7Accent::ALL` and the `WP7_ACCENTS` constant (`&[(&str, &str, u32)]`):

| Enum Variant | Name | Hex | Enum Variant | Name | Hex |
| --- | --- | --- | --- | --- | --- |
| `Wp7Accent::Purple` | `"purple"` | `#A200FF` | `Wp7Accent::Orange` | `"orange"` | `#F09609` |
| `Wp7Accent::Lime` | `"lime"` | `#8CBF26` | `Wp7Accent::Magenta` | `"magenta"` | `#FF0097` |
| `Wp7Accent::Blue` | `"blue"` | `#1BA1E2` | `Wp7Accent::Pink` | `"pink"` | `#E671B8` |
| `Wp7Accent::Teal` | `"teal"` | `#00ABA9` | `Wp7Accent::Red` | `"red"` | `#E51400` |
| `Wp7Accent::Green` | `"green"` | `#339933` | `Wp7Accent::Brown` | `"brown"` | `#996600` |

Apply a WP7 accent using `Theme::with_wp7_accent(mode, Wp7Accent::Magenta).apply()`.

## Custom Hex Accents and Derived Shades

You can inject any `#RGB` or `#RRGGBB` accent color at runtime. `nsh-wpui` validates the string (`parse_hex_color`, returning `Err(ThemeError::InvalidHex(_))` on invalid input), then derives three companion brushes automatically:

- `derive_accent_dark(accent)`: `-25%` darkened sRGB shade for pressed/hover states.
- `derive_accent_light(accent)`: `+30%` lightened sRGB tint for highlights.
- `on_accent_for(accent)`: picks `#000000` when WCAG 2.1 `relative_luminance(accent) > 0.35` (such as `Yellow`, `Lime`, `Amber`, `Pink`, or bright custom hexes), and `#FFFFFF` otherwise.

```rust
use nsh_wpui::{Theme, ThemeMode, Wp7Accent, WpAccent};

// Preset constructors
Theme::default().apply();                          // Dark + Cyan
Theme::dark(WpAccent::Emerald).apply();
Theme::light(WpAccent::Magenta).apply();
Theme::with_wp7_accent(ThemeMode::Dark, Wp7Accent::Orange).apply();

// Custom hex injection
Theme::with_accent_hex(ThemeMode::Dark, "#22C55E")?.apply();

// Incremental global updates
nsh_wpui::set_mode(ThemeMode::Light);
nsh_wpui::set_accent(WpAccent::Cobalt);
nsh_wpui::set_custom_accent("#FF5500")?;
nsh_wpui::set_high_contrast(true);
nsh_wpui::set_era(WpEra::Wp81);

// Subscribe to global theme changes
let stop = nsh_wpui::on_theme_change(|theme| {
    log::info!(
        "theme changed: {:?} {} hc={} era={:?}",
        theme.mode(),
        theme.accent_name(),
        theme.is_high_contrast(),
        theme.era()
    );
});
```

```tsx
import { WpTheme } from "nsh-wpui";

WpTheme.applyTheme("dark", "cyan");
WpTheme.setMode("light");
WpTheme.setAccent("emerald");
WpTheme.setHighContrast(true);
WpTheme.setEra("wp81");

// Throws a JS TypeError if the hex string is invalid
await WpTheme.setCustomAccent("#22C55E");

// Read active snapshot: { mode, accentName, accentHex, onAccentHex, highContrast, era }
const info = WpTheme.current();

// Unsubscribe by calling the returned stop function
const stop = WpTheme.onChange((theme) => {
  console.log(theme.mode, theme.accentName, theme.highContrast, theme.era);
});
stop();
```

## High Contrast Mode (Black & White)

Windows Phone accessibility High Contrast mode collapses surfaces to pure `#000000` or `#FFFFFF` with `2px` high-contrast borders and WCAG AAA foreground/accent pairs:

- **`Theme::high_contrast_black()`** (`Dark` + `high_contrast = true`): `#000000` background/surface/chrome, `#FFFFFF` foreground/borders, `#FFFF00` accent (`#000000` on-accent), `#3FF23F` dim/disabled/success, `#FF4040` danger, `#1AEBFF` info.
- **`Theme::high_contrast_white()`** (`Light` + `high_contrast = true`): `#FFFFFF` background/surface/chrome, `#000000` foreground/borders, `#00009F` accent (`#FFFFFF` on-accent), `#600000` dim/disabled, `#A00000` danger, `#006000` success.
- **Global toggle**: Call `nsh_wpui::set_high_contrast(true)` / `nsh_wpui::high_contrast()` (or `Theme::with_high_contrast(bool)`) in Rust, and `WpTheme.setHighContrast(enabled)` in TSX.
- **Subtree override**: Pass `high_contrast(Some(true))` (Rust) or `highContrast={true}` (TSX) on `ThemeScope` (automatically paints the scoped surface background and foreground).

```rust
use nsh_wpui::{Theme, set_high_contrast};

Theme::high_contrast_black().apply();
Theme::high_contrast_white().apply();
set_high_contrast(false); // Restores the active mode & accent palette
```

## Windows Phone Era Presets (`WpEra`)

`WpEra` controls Start Screen tile density, tile capability flags, and Panorama hero typography proportions across the three Windows Phone generations:

| Variant | TSX Value | Start Columns | Panorama Title | Tile Capabilities |
| --- | --- | --- | --- | --- |
| `WpEra::Wp7` | `"wp7"` | `2` | `72pt` | Medium & Wide solid tiles, 10 classic WP7 accents |
| `WpEra::Wp8` | `"wp8"` | `4` | `96pt` | Small (`1×1`), Medium (`2×2`), Wide (`4×2`) solid tiles, 20 accents |
| `WpEra::Wp81` (default) | `"wp81"` | `6` | `96pt` | Small/Medium/Wide/Large (`4×4`), transparent tiles, Live Folders, Action Center |

`WpEra` exposes `.start_columns()`, `.supports_transparent_tiles()`, `.supports_small_tiles()`, `.supports_large_tiles()`, `.supports_live_folders()`, `.panorama_title_size()`, and `.default_accent()`. Switch globally via `nsh_wpui::set_era(WpEra::Wp8)` / `nsh_wpui::active_era()`, `Theme::with_era(era)`, or TSX `WpTheme.setEra("wp8")`, or scope locally with `ThemeScope`'s `era` prop.

## Subtree Overrides with `ThemeScope`

Use `ThemeScope` (or `provide_theme_scope` / `provide_theme_scope_with` / `provide_theme_scope_full` in Rust without adding an extra wrapper `view()`) to override `mode`, `accent`, `accent_hex` (`accentHex`), `high_contrast` (`highContrast`), `era`, or arbitrary `tokens` for a single subtree without mutating global tokens or leaking to siblings.

- `surface`: When omitted (`None`), `ThemeScope`'s wrapper `view()` paints its own `background` and `foreground` automatically whenever `mode` or `high_contrast` is set. Pass `surface={true}` or `surface={false}` to override that behavior.
- `tokens` (`ScopeTokens`): Accepts color strings (`"#008A00"`), lengths/numbers (`"0px"`, `12`), or `{ light, dark }` pairs.

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, ScopeTokens, ThemeMode, WpAccent, WpEra};

#[component]
pub fn DualPreview() -> impl IntoElement {
    let custom = ScopeTokens::new()
        .set("surface", "#121212")
        .set_light_dark("border", "#00000044", "#FFFFFF44");

    view()
        .gap(px(12.0))
        .child(
            wp::theme_scope()
                .mode(ThemeMode::Light)
                .accent(WpAccent::Magenta)
                .era(WpEra::Wp8)
                .tokens(custom)
                .child(wp::button("light magenta").primary()),
        )
        .child(
            wp::theme_scope()
                .mode(ThemeMode::Dark)
                .high_contrast(true)
                .child(wp::button("high contrast").primary()),
        )
}
```

```tsx
import { Button, ThemeScope } from "nsh-wpui";

export function DualPreview() {
  return (
    <view className="gap-3">
      <ThemeScope
        mode="light"
        accent="magenta"
        era="wp8"
        tokens={{ surface: "#121212", border: { light: "#00000044", dark: "#FFFFFF44" } }}
      >
        <Button label="light magenta" variant="primary" />
      </ThemeScope>
      <ThemeScope mode="dark" highContrast={true}>
        <Button label="high contrast" variant="primary" />
      </ThemeScope>
      <ThemeScope accentHex="#00CC99" surface={false}>
        <Button label="custom hex" variant="primary" />
      </ThemeScope>
    </view>
  );
}
```

Inside a Rust component that should stay scoped without adding a wrapper element, call `provide_theme_scope(tokens)`, `provide_theme_scope_with(mode, accent, accent_hex, tokens)`, or `provide_theme_scope_full(mode, accent, accent_hex, high_contrast, era, tokens)`. It returns a `WpThemeHandle`.

## Reactive Tokens and `scoped_theme()`

In Rust components, read semantic colors through `nsh_wpui::tokens::*` when building styles synchronously (`tokens::background()`, `tokens::accent()`, `tokens::control_border()`, etc.).

Inside reactive closures (such as `.bg(move || ...)` or `.border_color(move || ...)`), capture `let t = nsh_wpui::scoped_theme();` in the component body first and read from `t`. That ensures enclosing `ThemeScope` overrides update reactively instead of falling back to the global theme:

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, WpColorRole, tokens};

#[component]
pub fn ScopedCard() -> impl IntoElement {
    let t = wp::scoped_theme();

    view()
        .p(px(tokens::SPACE_4))
        .border(px(tokens::BORDER))
        .bg(move || t.surface())
        .border_color(move || tokens::in_scope(t, WpColorRole::Accent))
        .child(wp::body("Follows enclosing ThemeScope reactively"))
}
```

`tokens` also exposes Metro geometry, spacing, typography, and motion constants (`RADIUS`, `BORDER`, `ACCENT_BAR`, `HAIRLINE`, `SPACE_1`..`SPACE_6`, `TOUCH_TARGET`, `STATUSBAR_H`, `APPBAR_H`, `APPBAR_MINI_H`, `TYPE_*`, `DURATION_*`, `PRESS_SCALE`) and `tokens::classes::*` Tailwind utility strings mapped to theme roles for `nsh-base` parts.

## `themes/wpui.json`

The repository ships a complete NSH `cssVars` theme file at `themes/wpui.json` defining:

- `theme`: `"radius": "0rem"`, `"font-sans"` (`Segoe WP` prioritized ahead of bundled `Open Sans` + CJK stack), and `"font-mono"`.
- `light` and `dark`: All standard NSH/shadcn roles (`background`, `foreground`, `card`, `popover`, `primary`, `secondary`, `muted`, `accent`, `destructive`, `border`, `input`, `ring`, `chart-1`..`chart-5`, `sidebar-*`) plus Windows Phone semantic tokens (`surface`, `inset`, `chrome`, `subtle`, `dim`, `disabled`, `contrast-bg`, `contrast-fg`, `wp-accent`, `wp-accent-dark`, `wp-accent-light`, `on-accent`, `control-border`, `input-bg`, `input-idle`, `input-idle-border`, `input-fg`, `danger`, `warning`, `success`, `info`, `scrim`).

Generate a custom JSON file programmatically from any light/dark `Theme` pair with `Theme::theme_json(&light_theme, &dark_theme)`. If `themes/wpui.json` is loaded via `nsh.json` without calling `Theme::apply()`, `nsh-wpui` automatically respects those surface tokens.
