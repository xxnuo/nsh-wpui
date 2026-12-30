---
title: "Typography & Icons"
description: "The Windows Phone 7/8 Type Ramp, Segoe WP + bundled Open Sans + CJK fallback font stacks, and the 1,263-variant WindowsIcons catalog."
section: guides
order: 4
---

Typography and sharp monochrome icons carry the visual hierarchy of Windows Phone in place of heavy chrome, gradients, or drop-shadows.

## Windows Phone 7/8 Type Ramp (`WpTypeScale`)

`src/foundation/typography.rs` encodes the canonical WP7/8 Metro Type Ramp across eight `WpTypeScale` tiers (paired with the `72pt` `ApplicationBar` height `APPBAR_H`):

| `WpTypeScale` | Size (`pt`) | Line Height (`pt`) | Weight | Tracking (`pt`) | Casing / Typical Use |
| --- | --- | --- | --- | --- | --- |
| `Panorama` | `96.0` (`TYPE_PANORAMA`) | `102.0` | `Light` (300) | `-1.5` | Flush-left Panorama hero title |
| `Header` | `54.0` (`TYPE_HEADER`) | `60.0` | `Light` (300) | `-0.8` | Page title and Pivot tab headers |
| `Subheader` | `34.0` (`TYPE_SUBHEADER`) | `40.0` | `Light` (300) | `-0.4` | Panorama section headers |
| `Title` | `24.0` (`TYPE_TITLE`) | `28.0` | `Light` (300) | `-0.2` | Dialog titles, list primary text, group headers |
| `Subtitle` | `20.0` (`TYPE_SUBTITLE`) | `24.0` | `Normal` (400) | `0.0` | Toggle labels, AppBar menu items, subheads |
| `Body` | `15.0` (`TYPE_BODY`) | `20.0` | `Normal` (400) | `0.0` | Standard body copy, inputs, buttons |
| `Kicker` | `16.0` (`TYPE_KICKER`) | `20.0` | `SemiBold` (600) | `+0.8` | Uppercase `APPLICATION TITLE` kicker |
| `Caption` | `12.0` (`TYPE_CAPTION`) | `16.0` | `Normal` (400) | `+0.1` | Subtle metadata, timestamps, counters |

### Display Components vs Style Helpers

`nsh-wpui` provides both ready-made display components (in `ui::display`, re-exported at the crate root and in TSX) and low-level `Styled` helper functions (in `foundation::typography`):

- **Root display components**: `Heading`, `Subheader`, `Title`, `Subtitle`, `Body`, `Caption`, `Code`, and `Markdown`. Their `TypeProps` accept `text`, `scale` (`WpTypeScale` override), `numeric` (`tabular-nums`), `lowercase`, and `uppercase`.
- **Style helpers (`nsh_wpui::foundation::typography::*`)**: `apply_type_ramp(el, scale)`, `panorama_title(el)`, `header(el)`, `subheader(el)`, `title(el)`, `subtitle(el)`, `body(el)`, `kicker(el)`, `caption(el)`, `line_height(pt)`, and `reset_inherited(el)`.

> At the crate root, the display component constructors (`body`, `caption`, `subheader`, `subtitle`, `title`) take precedence over the style helpers of the same name. Import `nsh_wpui::foundation::typography::{body, caption, subheader, subtitle, title}` when you want to style an arbitrary `Styled` element directly.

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
        .child(wp::title("Automatic adjustment"))
        .child(wp::subtitle("Medium"))
        .child(wp::body("Adjusts screen brightness based on ambient light."))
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
      <Title text="Automatic adjustment" />
      <Subtitle text="Medium" />
      <Body text="Adjusts screen brightness based on ambient light." />
      <Caption text="14:32" numeric={true} />
    </view>
  );
}
```

## `Segoe WP` + Bundled Open Sans + CJK Font Stack

`nsh-wpui` prioritizes `Segoe WP` first for authentic Windows Phone 7/8 rendering when installed on the host OS, and bundles four `Open Sans` weights directly inside the crate (`assets/fonts/OpenSans-{Light,Regular,SemiBold,Bold}.ttf`) as a consistent cross-platform fallback on Linux, macOS, Windows, Android, iOS, and Web WASM.

The font stacks in `src/foundation/typography.rs` (and `tokens::font_body()`, `font_display()`, `font_mono()`, and `themes/wpui.json`) are:

- **`FONT_BODY` / `FONT_DISPLAY`**: `Segoe WP, Open Sans, Segoe UI, system-ui, PingFang SC, Microsoft YaHei UI, Microsoft YaHei, sans-serif, Noto Sans CJK SC, Noto Sans, Liberation Sans`
- **`FONT_MONO`**: `JetBrains Mono, Cascadia Code, Fira Code, Noto Sans Mono, DejaVu Sans Mono, monospace`

`FONT_DISPLAY` intentionally aliases `FONT_BODY` and pairs with `FontWeight::LIGHT` (`300`) so display and body faces never mismatch weights across platforms. Attach the bundled fonts before the first frame using `nsh_wpui::with_fonts(root)` in native desktop `main.rs`; otherwise `ensure_runtime_fonts()` registers them asynchronously on the active runtime when a theme is first applied.

## Official `WindowsIcons` Catalog (1,263 Variants)

`src/foundation/icons_catalog.rs` provides **`1,263` `IconName` enum variants** covering all **`1,260` official `WindowsIcons` (`appbar.*.svg`)** glyphs (preserving all 117 original variants and kebab-case `#[prop(rename = "...")]` aliases).

Every icon:

- Uses an **optically centered square `viewBox`** derived from its SVG geometry (not raw loose 76×76 padding).
- Uses **`fill="currentColor"`**, so it dynamically inherits foreground, accent, disabled, or reverse-video press colors.
- Defaults to **`ICON_SIZE = 20.0`** points.
- Is **decorative by default** (`accessibility_elements_hidden(true)` in `icon()`). Use `labeled_icon()` (or pass `label` to `<Icon />`) when an icon stands alone with semantic meaning.

### Rust Helpers

- `icon(IconName::Settings)` — returns a decorative `20pt` `Svg` inheriting `currentColor`.
- `labeled_icon(IconName::Settings, "Settings")` — returns an accessible `Svg` with `AccessibilityRole::Image`.
- `IconName::svg_markup(self)` — builds the complete `<svg viewBox="..." fill="currentColor">` markup string.
- `IconName::from_name("arrow-left")` — resolves kebab-case names (case-insensitive, also accepts filenames like `"appbar.battery.3.svg"`).
- `IconName::search("battery")` — case-insensitive search over all 1,263 variants.

### `Icon` Component and `WpIcons` Module

Use the `Icon` component in both Rust and TSX with semantic `IconColor` tones (`inherit`, `foreground`, `subtle`, `dim`, `accent`, `onAccent`, `danger`, `warning`, `success`, `info`), and query the full catalog at runtime via `WpIcons`:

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
        .child(wp::caption(format!("{total} icons ({} camera matches)", matches.len())))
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
      <Caption text={`${total} icons (${allNames.length} listed, ${matches.length} camera matches)`} />
    </view>
  );
}
```
