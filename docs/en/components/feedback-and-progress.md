---
title: "Feedback & Progress"
description: "Progress, PerformanceProgressBar, ProgressRing (Spinner), BatteryGauge, SegmentedBar, RangeIndicatorBar, Skeleton, Shimmer, Alert, ErrorBar, Empty, and ProgressOverlay."
section: components
order: 3
galleryCategory: "dialogs"
---

Windows Phone feedback primitives favor motion clarity over rounded spinners: the classic 5-dot `PerformanceProgressBar` glides smoothly across a `4px` band, `ProgressRing` (`Spinner` alias) orbits 5 Metro squares, inline `Alert` blocks mark severity with a `3px` left stripe, and `ErrorBar` provides a dismissible top banner.

This page covers `Progress`, `PerformanceProgressBar`, `ProgressRing` (Rust alias: `Spinner`), `BatteryGauge`, `SegmentedBar` (`SegmentedBarItem`, `SegmentedBarTone`), `RangeIndicatorBar`, `Skeleton`, `Shimmer`, `Alert` (`AlertTitle`, `AlertDescription`, `AlertAction`), `ErrorBar`, `Empty` (Rust alias: `EmptyState`; parts: `EmptyHeader`, `EmptyMedia`, `EmptyTitle`, `EmptyDescription`, `EmptyContent`), and `ProgressOverlay`.

## Usage

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, ErrorBarTone, IconName, ProgressState, SkeletonVariant};

let banner_open = signal(true);

view()
    .flex_col()
    .gap(px(16.0))
    .child(wp::progress(68.0).state(ProgressState::Normal))
    .child(wp::performance_progress_bar().active(true))
    .child(wp::progress_ring().size(36.0))
    .child(wp::skeleton().variant(SkeletonVariant::Inset).h(px(20.0)).w_full())
    .child(wp::shimmer().text("syncing mailbox..."))
    .child(
        wp::alert()
            .warning()
            .child(wp::alert_title("metered connection"))
            .child(wp::alert_description("Background downloads are paused.")),
    )
    .child(
        wp::error_bar("Could not reach mail server.")
            .open(move || Some(banner_open.get()))
            .tone(ErrorBarTone::Error)
            .action_label("retry")
            .on_close(move |_| banner_open.set(false)),
    )
    .child(
        wp::empty()
            .icon(IconName::Mail)
            .title("no messages yet")
            .description("New emails will appear here."),
    )
```

```tsx
import { createSignal } from "nsh";
import {
  Alert,
  AlertAction,
  AlertDescription,
  AlertTitle,
  Button,
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  ErrorBar,
  PerformanceProgressBar,
  Progress,
  ProgressOverlay,
  ProgressRing,
  Shimmer,
  Skeleton,
} from "nsh-wpui";

export function FeedbackExample() {
  const [open, setOpen] = createSignal(true);

  return (
    <>
      <Progress value={68} state="normal" height={6} />
      <PerformanceProgressBar active />
      <ProgressRing active size={36} state="normal" />
      <Skeleton variant="inset" animate />
      <Shimmer text="syncing mailbox..." animate />

      <Alert variant="warning">
        <AlertTitle title="metered connection" />
        <AlertDescription description="Background downloads are paused." />
        <AlertAction>
          <Button label="settings" size="sm" />
        </AlertAction>
      </Alert>

      <ErrorBar
        message="Could not reach mail server."
        open={open()}
        tone="error"
        actionLabel="retry"
        closeLabel="close"
        onOpenChange={setOpen}
        onClose={() => setOpen(false)}
        onAction={() => {}}
      />

      <Empty>
        <EmptyHeader>
          <EmptyMedia icon="mail" />
          <EmptyTitle title="no messages yet" />
          <EmptyDescription description="New emails will appear here." />
        </EmptyHeader>
        <EmptyContent>
          <Button label="sync" variant="primary" />
        </EmptyContent>
      </Empty>

      <ProgressOverlay visible={false} label="saving..." />
    </>
  );
}
```

## Shared Enums

- `ProgressState`: `"normal"` (default) | `"paused"` | `"error"`.
- `SkeletonVariant`: `"inset"` (default) | `"surface"`.
- `AlertVariant`: `"default"` | `"info"` | `"success"` | `"warning"` | `"danger"`.
- `ErrorBarTone`: `"error"` (default) | `"warning"` | `"info"` | `"success"`.

## Progress

Rust constructor: `wp::progress(value)`. Determinate bar with sharp `0px` track.

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `value` | `value` | `f32` | `0.0` | Percentage (`0..=100`). |
| `state` | `state` | `ProgressState` | `Normal` | Visual state (`normal`, `paused`, `error`). |
| `height` | `height` | `f32` | `6.0` | Track thickness in points. |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Screen reader label. |
| `children` | `children` | `Children` | — | Optional inline overlay content. |

## PerformanceProgressBar

Authentic WP 5-dot indeterminate bar (`4px` height, five `4x4` accent squares with `200ms` stagger across `4.4s` keyframes). Collapses cleanly to `0px` when `loading` / `active` is `false`, and honors `loops_paused()` and `reduce_motion()`.

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `active` | `active` | `bool` | `true` | Runs the sliding dot animation. |
| `loading` | `loading` | `Option<bool>` | `None` | Optional override matching WPToolkit `IsIndeterminate`/`loading`. |
| `state` | `state` | `ProgressState` | `Normal` | Tone (`normal`, `paused`, `error`). |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Screen reader label. |

## ProgressRing (`Spinner`)

Metro 5-dot orbital wait indicator. Rust type alias: `Spinner`.

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `active` | `active` | `bool` | `true` | Animates the orbital dots. |
| `size` | `size` | `f32` | `36.0` | Bounding square size in points. |
| `state` | `state` | `ProgressState` | `Normal` | Color state. |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Screen reader label. |

## BatteryGauge, SegmentedBar & RangeIndicatorBar (`src/ui/wp_gadgets.rs`)

- `BatteryGauge`: horizontal WP8.1 Battery Saver gauge with positive terminal cap, low-charge danger state, motion-gated charging shimmer, and Battery Saver leaf indicator.
  - Props: `level` (`50.0`, clamped `0..=100`), `charging` (`false`), `battery_saver` (`false`), `low_threshold` (`20.0`), `show_percentage` (`true`), `estimated_time` (`SharedString`), `width` (`140.0`), `height` (`56.0`).
- `SegmentedBar`: Storage Sense style multi-category stacked proportional horizontal bar paired with a compact Metro swatch legend.
  - `SegmentedBarTone`: `"accent"` (default) | `"success"` | `"warning"` | `"destructive"` | `"info"` | `"muted"`.
  - `SegmentedBarItem`: `{ label, value, detail?, tone? }`.
  - Props: `items` (`Vec<SegmentedBarItem>`), `total` (`Option<f32>`), `height` (`14.0`), `show_legend` (`true`), `title`, `summary`.
- `RangeIndicatorBar`: Weather-style domain-relative min/max sub-range track with low/high labels and optional square current-value marker.
  - Props: `min` (`0.0`), `max` (`100.0`), `domain_min` (`0.0`), `domain_max` (`100.0`), `current` (`Option<f32>`), `min_label`, `max_label`, `track_height` (`6.0`).

## Skeleton & Shimmer

Both honor `loops_paused()` and `reduce_motion()`.
- `Skeleton`: `variant` (`SkeletonVariant::Inset`), `circle` (`false`), `animate` (`true`), `children`.
- `Shimmer`: `text` (`Option<SharedString>` for sweeping text shimmer), `variant` (`SkeletonVariant::Inset`), `animate` (`true`), `children`.

## Alert Family

Flat `0px` `surface` block with a `3px` leading semantic stripe. Rust shorthands on `AlertElement`: `.info()`, `.success()`, `.warning()`, `.danger()`.

- `Alert`: `variant` (`AlertVariant::Default`), `icon` (`Option<IconName>`), `show_icon` (`true`), `role` (`Option<AccessibilityRole>`), `children`.
- `AlertTitle`: `title` (`Option<SharedString>`), `children`.
- `AlertDescription`: `description` (`Option<SharedString>`), `children`.
- `AlertAction`: `children`.

## ErrorBar

Top-docked Windows 8 / WP notification banner with an explicit close button. Constructor: `wp::error_bar(message)`.

### Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `message` | `message` | `SharedString` | `""` | Primary notification text. |
| `open` | `open` | `Option<bool>` | `None` | Controlled visibility. |
| `default_open` | `defaultOpen` | `bool` | `true` | Uncontrolled initial visibility. |
| `tone` | `tone` | `ErrorBarTone` | `Error` | Severity tone. |
| `action_label` | `actionLabel` | `Option<SharedString>` | `None` | Optional action button label. |
| `close_label` | `closeLabel` | `SharedString` | `"close"` | Dismiss button text. |
| `children` | `children` | `Children` | — | Optional extra content. |

### Events

| Rust variant | TSX handler | Payload | Description |
| --- | --- | --- | --- |
| `ErrorBarEvent::OpenChange(bool)` | `onOpenChange` | `open: boolean` | Fired when visibility toggles. |
| `ErrorBarEvent::Close` | `onClose` | — | Fired when the close button is activated. |
| `ErrorBarEvent::Action` | `onAction` | — | Fired when the action button is activated. |

## Empty (`EmptyState`) & ProgressOverlay

- `Empty` (Rust alias: `EmptyState`): `title`, `description`, `icon`, `preserve_case` (`false`), `children`. Composable parts: `EmptyHeader`, `EmptyMedia` (`variant`, `icon`, `children`), `EmptyTitle` (`title`, `preserve_case`, `children`), `EmptyDescription` (`description`, `children`), `EmptyContent` (`children`).
- `ProgressOverlay` (`src/ui/toolkit_ext.rs`): Coding4Fun dimmed busy overlay — `visible` (`false`), `label` (`Option<SharedString>`), `children`.

## Interaction Notes

### Mobile Touch
- `ErrorBar` provides full-height touch buttons for both its optional action and explicit close control.
- `ProgressOverlay` blocks background touch interaction while `visible` is true.

### Desktop Keyboard & Mouse
- `ErrorBar` close and action buttons are keyboard focusable and activate via `Enter` / `Space`.
- Indeterminate animations (`PerformanceProgressBar`, `ProgressRing`, `Skeleton`, `Shimmer`) honor OS `reduce_motion()` preferences and pause cleanly when `loops_paused()` is active.
