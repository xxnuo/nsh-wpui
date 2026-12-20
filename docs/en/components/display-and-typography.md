---
title: "Display & Typography"
description: "Windows Phone type ramp, Markdown, Badges, FilterChip, Avatars, Cards, Panels, Surface, MetroSection, Separator, Kbd, Shortcut, Icon, and IconCatalog."
section: components
order: 2
galleryCategory: "typography"
---

Metro treats typography and clean flat surfaces as the primary chrome. All display containers use `0px` sharp corners and zero drop-shadows, pairing the bundled Open Sans type ramp (`46/34/24/20/15/12pt`) with `WindowsIcons` (`1,263` monochrome `currentColor` glyphs).

This page covers `Heading`, `Subheader`, `Title`, `Subtitle`, `Body`, `Caption`, `Code`, `Markdown`, `Badge`, `FilterChip`, `Avatar` (`AvatarBadge`, `AvatarGroup`, `AvatarGroupCount`), `Card` (`CardHeader`, `CardTitle`, `CardDescription`, `CardAction`, `CardContent`, `CardFooter`), `ImageCard`, `Panel`, `Surface`, `MetroSection`, `Separator`, `Kbd` (`KbdGroup`), `Shortcut`, `Icon`, and `IconCatalog`. It also summarizes `AspectRatio`, `Marquee`, `RelativeTimeText`, and `WpDateTimeText`.

## Usage

```rust
use nsh_core::prelude::*;
use nsh_wpui::{
    self as wp, AvatarBadgeStatus, BadgeVariant, IconColor, IconName, SurfaceLevel,
};

let unread_only = signal(true);

view()
    .flex_col()
    .gap(px(16.0))
    .child(wp::heading("messages"))
    .child(wp::subheader("recent"))
    .child(wp::title("thread summary"))
    .child(wp::subtitle("unread conversations"))
    .child(wp::body("Flat Metro hierarchy relies on scale and contrast."))
    .child(wp::caption("12PT · SUBTLE METADATA"))
    .child(wp::code("nsh_wpui::init()"))
    .child(wp::markdown("See **Metro** docs or [source](https://example.com)."))
    .child(
        view()
            .flex_row()
            .gap(px(8.0))
            .child(wp::badge("live").variant(BadgeVariant::Accent))
            .child(
                wp::filter_chip("unread")
                    .selected(move || Some(unread_only.get()))
                    .on_change(move |v: &bool| unread_only.set(*v)),
            ),
    )
    .child(
        wp::avatar_group()
            .child(
                wp::avatar("Alex Morgan")
                    .child(wp::avatar_badge(AvatarBadgeStatus::Online)),
            )
            .child(wp::avatar_group_count("+3")),
    )
    .child(
        wp::metro_section()
            .title("appearance")
            .description(Some(SharedString::from("Flat surfaces without shadows")))
            .child(
                wp::card()
                    .accent_bar(true)
                    .child(wp::card_header().child(wp::card_title("accent card")))
                    .child(wp::card_content().child(wp::body("3px leading accent bar."))),
            ),
    )
    .child(wp::separator().thick())
    .child(
        view()
            .flex_row()
            .gap(px(8.0))
            .child(wp::icon(IconName::Mail).size(px(20.0)))
            .child(wp::shortcut("mod-shift-p")),
    )
    .child(wp::surface().level(SurfaceLevel::Inset).child(wp::icon_catalog()))
```

```tsx
import { createSignal } from "nsh";
import {
  Avatar,
  AvatarBadge,
  AvatarGroup,
  AvatarGroupCount,
  Badge,
  Body,
  Caption,
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  Code,
  FilterChip,
  Heading,
  Icon,
  IconCatalog,
  ImageCard,
  Kbd,
  KbdGroup,
  Markdown,
  MetroSection,
  Panel,
  Separator,
  Shortcut,
  Subheader,
  Subtitle,
  Surface,
  Title,
} from "nsh-wpui";

export function DisplayExample() {
  const [unreadOnly, setUnreadOnly] = createSignal(true);

  return (
    <>
      <Heading text="messages" />
      <Subheader text="recent" />
      <Title text="thread summary" />
      <Subtitle text="unread conversations" />
      <Body text="Flat Metro hierarchy relies on scale and contrast." />
      <Caption text="12PT · SUBTLE METADATA" />
      <Code text="nsh_wpui::init()" />
      <Markdown source="See **Metro** docs or [source](https://example.com)." onLinkPress={() => {}} />

      <Badge label="live" variant="accent" />
      <FilterChip label="unread" selected={unreadOnly()} onChange={setUnreadOnly} />

      <AvatarGroup>
        <Avatar name="Alex Morgan">
          <AvatarBadge status="online" />
        </Avatar>
        <AvatarGroupCount count="+3" />
      </AvatarGroup>

      <MetroSection title="appearance" description="Flat surfaces without shadows">
        <Card accentBar>
          <CardHeader><CardTitle text="accent card" /></CardHeader>
          <CardContent><Body text="3px leading accent bar." /></CardContent>
        </Card>
      </MetroSection>

      <ImageCard imageUrl="/cover.jpg" caption="Lumia 930" subtitle="camera roll" ratio={4 / 3} />
      <Panel title="notes" variant="fill" accentBar />
      <Surface level="inset"><IconCatalog limit={24} onSelect={() => {}} /></Surface>
      <Separator orientation="horizontal" thickness={2} />
      <KbdGroup><Kbd key="Win" /><Kbd key="S" /></KbdGroup>
      <Shortcut keys="mod-shift-p" />
      <Icon name="mail" size={20} color="accent" />
    </>
  );
}
```

## Typography Ramp & Code

`Heading` (`46pt` Light), `Subheader` (`34pt` Light), `Title` (`24pt` Light), `Subtitle` (`20pt` Regular), `Body` (`15pt` Regular), `Caption` (`12pt` Subtle), and `Code` (inline monospace with `tabular_nums`) all share `TypeProps`:

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `text` | `text` | `Option<SharedString>` | `None` | Text string to display. |
| `scale` | `scale` | `Option<WpTypeScale>` | `None` | Optional override (`panorama`, `header`, `subheader`, `title`, `subtitle`, `body`, `kicker`, `caption`). |
| `numeric` | `numeric` | `bool` | `false` | Enables `tabular_nums` alignment. |
| `lowercase` | `lowercase` | `bool` | `false` | Forces lowercase transform. |
| `uppercase` | `uppercase` | `bool` | `false` | Forces uppercase transform. |
| `children` | `children` | `Children` | — | Optional child nodes. |

### Markdown

Rust constructor: `wp::markdown(source)`.

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `source` | `source` | `SharedString` | — | CommonMark / GFM document source. |
| `selectable` | `selectable` | `bool` | `true` | Allows text selection. |

Event: `MarkdownEvent::LinkPress(SharedString)` (`onLinkPress(url)`).

## Badge & FilterChip

`BadgeVariant`: `"default"` | `"accent"` | `"primary"` | `"success"` | `"warning"` | `"danger"` | `"info"`. Both `Badge` and `FilterChip` support `wp_sizable!` (`.small()`, `.medium()`, `.large()`).

### Badge Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `label` | `label` | `Option<SharedString>` | `None` | Badge text or counter. |
| `variant` | `variant` | `BadgeVariant` | `Default` | Semantic color role. |
| `outline` | `outline` | `bool` | `false` | Renders bordered outline instead of solid fill. |
| `size` | `size` | `ControlSize` | `Medium` | Size tier. |
| `numeric` | `numeric` | `bool` | `true` | Applies `tabular_nums` for counters. |
| `children` | `children` | `Children` | — | Optional custom content. |

### FilterChip Props & Events

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `label` | `label` | `SharedString` | `""` | Chip text. |
| `value_text` | `valueText` | `Option<SharedString>` | `None` | Optional secondary value readout. |
| `selected` | `selected` | `Option<bool>` | `None` | Controlled selected state. |
| `default_selected` | `defaultSelected` | `bool` | `false` | Uncontrolled initial state. |
| `dismissible` | `dismissible` | `bool` | `false` | Displays inline dismiss button. |
| `icon` | `icon` | `Option<IconName>` | `None` | Optional leading icon. |
| `size` | `size` | `ControlSize` | `Medium` | Size tier. |
| `disabled` | `disabled` | `bool` | `false` | Disables toggling and dismissal. |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Screen reader label. |

Events: `Change(bool)` (`onChange(selected)`), `Press` (`onPress`), `Dismiss` (`onDismiss`), `Clear` (`onClear`).

## Avatar Family

Square WP People Hub contact tiles by default (`circle = false`). `AvatarSize`: `"sm"` | `"default"` | `"lg"` | `"xl"`. `AvatarBadgeStatus`: `"accent"` | `"online"` | `"away"` | `"busy"` | `"offline"`.

- `Avatar`: `name`, `src` (`Option<ImageSrc>`), `fallback`, `alt`, `size` (`AvatarSize`), `circle` (`false`), `children`.
- `AvatarBadge`: `status` (`AvatarBadgeStatus`), `icon` (`Option<IconName>`), `children`.
- `AvatarGroup`: `limit` (`4`), `total` (`Option<u32>`), `accessibility_label`, `children`.
- `AvatarGroupCount`: `count`, `size` (`AvatarSize`), `circle` (`false`), `icon`, `children`.

## Card, ImageCard, Panel, Surface & MetroSection

- `Card`: `accent_bar` (`false`), `bordered` (`false`), `children`. Composable parts: `CardHeader`, `CardTitle`, `CardDescription`, `CardAction`, `CardContent`, `CardFooter`.
- `ImageCard`: `src` (`Option<ImageSrc>`), `image_url` (`Option<SharedString>`), `caption`, `subtitle`, `alt`, `ratio` (`4.0 / 3.0`), `accent_bar` (`false`), `children`.
- `Panel`: `title`, `variant` (`PanelVariant`: `"fill"` | `"outline"`), `accent_bar` (`false`), `children`. Constructor: `wp::panel(title)`.
- `Surface`: `level` (`SurfaceLevel`: `"background"` | `"surface"` | `"inset"` | `"chrome"`), `accent_bar` (`false`), `bordered` (`false`), `children`.
- `MetroSection`: `title` (`SharedString`), `description` (`Option<SharedString>`), `divider` (`true`), `action` (`Option<Slot>`), `children`.

## Separator, Kbd, KbdGroup & Shortcut

- `Separator`: `orientation` (`Axis::Horizontal`), `thickness` (`tokens::HAIRLINE`), `decorative` (`true`). Shorthands: `.thick()`, `.horizontal()`, `.vertical()`.
- `Kbd`: `key`, `icon`, `accessibility_label`, `children`. Constructor: `wp::kbd(key)`.
- `KbdGroup`: `children`.
- `Shortcut`: `keys` (`SharedString`, e.g. `"mod-shift-p"`). Constructor: `wp::shortcut(keys)`.

## Icon & IconCatalog

`IconColor`: `"inherit"` | `"foreground"` | `"subtle"` | `"dim"` | `"accent"` | `"onAccent"` | `"danger"` | `"warning"` | `"success"` | `"info"`. Note: `wp::icon(IconName)` returns a styled `Svg` directly; the TSX/component `Icon` accepts `IconProps`.

### Icon Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `name` | `name` | `IconName` | `IconName::Info` | One of the 1,263 `WindowsIcons` glyphs. |
| `size` | `size` | `f32` | `ICON_SIZE` | Glyph size in points. |
| `color` | `color` | `IconColor` | `Inherit` | Semantic color role (`currentColor` when `Inherit`). |
| `label` | `label` | `Option<SharedString>` | `None` | Accessible name for non-decorative icons. |

### IconCatalog Props & Events

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `query` | `query` | `Option<SharedString>` | `None` | Controlled search filter. |
| `default_query` | `defaultQuery` | `SharedString` | `""` | Uncontrolled initial search text. |
| `search_label` | `searchLabel` | `Option<SharedString>` | `None` | Accessible search input label. |
| `placeholder` | `placeholder` | `Option<SharedString>` | `None` | Search placeholder text. |
| `selected` | `selected` | `Option<SharedString>` | `None` | Currently highlighted icon name. |
| `limit` | `limit` | `u32` | `24` | Maximum rendered results per query. |

Events: `Select(IconName)` (`onSelect(icon)`), `QueryChange(SharedString)` (`onQueryChange(query)`).

## Companion Display Utilities

- `AspectRatio`: `ratio` (`1.0`), `children`.
- `Marquee`: `items` (`Vec<SharedString>`), `speed` (`60.0`), `reverse` (`false`), `gap` (`SPACE_6`), `pause_on_hover` (`false`), `children`.
- `RelativeTimeText`: `seconds_ago` (`0`), `accent` (`false`).
- `WpDateTimeText`: `epoch_secs` (`0`), `now_secs` (`Option<i64>`), `format` (`WpDateTimeFormat`: `"relative"` | `"hourly"` | `"daily"` | `"listView"` | `"thread"` | `"fullView"`), `accent` (`false`).

## Interaction Notes

### Mobile Touch
- `FilterChip` provides full-height touch targets with press inversion and separate hit target for its dismiss button when `dismissible` is enabled.
- `IconCatalog` scrolls smoothly through matching `WindowsIcons` tiles and emits `Select` on tap.
- `Markdown` links honor touch activation via `LinkPress`.

### Desktop Keyboard & Mouse
- `FilterChip` toggles on `Enter`/`Space` and exposes keyboard focus styling; `dismissible` chips can be cleared via their inline button.
- `IconCatalog` supports typing directly into its search field to filter all 1,263 glyphs live.
- `Marquee` pauses on hover when `pause_on_hover` is true and automatically respects `reduce_motion()`.
- `Markdown` enables text selection by default (`selectable = true`).
