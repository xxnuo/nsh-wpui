---
title: "Toolkit & Gestures"
description: "WrapPanel, HeaderedContentControl, HeaderedItemsControl, TurnstileFeather, GestureListener, TransferControl, and WpFeedback (WpSound, WpHaptic, DTMF)."
section: components
order: 12
galleryCategory: "toolkit"
---

This page documents Windows Phone Toolkit layout primitives, transition coordinators, declarative gesture detection, background transfer progress rows, and the runtime `WpFeedback` sound/haptic module (including synthesized PCM WAV Metro sounds and ITU-T DTMF dialer tones).

This page covers `WrapPanel`, `HeaderedContentControl`, `HeaderedItemsControl`, `TurnstileFeather` (`TurnstileFeatherItem`), `GestureListener`, `TransferControl`, and `WpFeedback` (`WpSound`, `WpHaptic`, `play_sound` / `playSound`, `play_dtmf` / `playDtmf`, `trigger_haptic` / `haptic`, `set_feedback_prefs` / `setEnabled`, `builtin_ringtones` / `ringtones`). Companion toolkit helpers `MetroGridHelper`, `SlideInAnimationGroup`, and `WindowsLogo` are also summarized.

## Usage

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, GestureDragDelta, TransferState, WpHaptic, WpSound};

view()
    .flex_col()
    .gap(px(16.0))
    .child(
        wp::wrap_panel()
            .gap(12.0)
            .child(wp::badge("alpha"))
            .child(wp::badge("beta"))
            .child(wp::badge("gamma")),
    )
    .child(
        wp::headered_content_control()
            .header("storage")
            .child(wp::body("14.2 GB free")),
    )
    .child(
        wp::headered_items_control()
            .header("recent downloads")
            .items(vec!["update-1.bin".into(), "map-pack.dat".into()]),
    )
    .child(
        wp::turnstile_feather()
            .stagger_ms(40)
            .child(wp::turnstile_feather_item().child(wp::body("First")))
            .child(wp::turnstile_feather_item().child(wp::body("Second"))),
    )
    .child(
        wp::gesture_listener()
            .on_tap(|_| {
                wp::play_sound(WpSound::Tap);
                wp::trigger_haptic(WpHaptic::Light);
            })
            .on_drag_delta(|_d: &GestureDragDelta| { /* track dx/dy */ })
            .child(wp::surface().p(px(16.0)).child(wp::body("Tap, hold, drag, or flick"))),
    )
    .child(
        wp::transfer_control()
            .header("downloading")
            .title("Lumia Denim Update")
            .state(TransferState::Downloading)
            .progress(62.0)
            .status_text("62% · 124 MB"),
    )
```

```tsx
import {
  Badge,
  GestureListener,
  HeaderedContentControl,
  HeaderedItemsControl,
  TransferControl,
  TurnstileFeather,
  TurnstileFeatherItem,
  WpFeedback,
  WrapPanel,
} from "nsh-wpui";

export function ToolkitExample() {
  return (
    <>
      <WrapPanel gap={12}>
        <Badge label="alpha" />
        <Badge label="beta" />
        <Badge label="gamma" />
      </WrapPanel>

      <HeaderedContentControl header="storage">
        <span>14.2 GB free</span>
      </HeaderedContentControl>

      <HeaderedItemsControl header="recent downloads" items={["update-1.bin", "map-pack.dat"]} />

      <TurnstileFeather staggerMs={40}>
        <TurnstileFeatherItem index={0}><span>First</span></TurnstileFeatherItem>
        <TurnstileFeatherItem index={1}><span>Second</span></TurnstileFeatherItem>
      </TurnstileFeather>

      <GestureListener
        doubleTapMs={320}
        holdMs={600}
        dragThreshold={8}
        flickVelocity={450}
        onTap={() => {
          WpFeedback.playSound("tap");
          WpFeedback.haptic("light");
        }}
        onFlick={() => WpFeedback.playDtmf("5")}
      >
        <div>Tap, hold, drag, or flick</div>
      </GestureListener>

      <TransferControl
        header="downloading"
        title="Lumia Denim Update"
        progress={62}
        statusText="62% · 124 MB"
        onPause={() => {}}
        onCancel={() => {}}
      />
    </>
  );
}
```

## Layout & Headered Containers

### WrapPanel

- Props: `orientation` (`WrapOrientation`), `gap` (`12.0`), `item_width` (`Option<f32>`), `item_height` (`Option<f32>`), `children`.

### HeaderedContentControl & HeaderedItemsControl

- `HeaderedContentControl`: `header` (`Option<SharedString>`), `header_slot` (`Option<Slot>`), `children`.
- `HeaderedItemsControl`: `header` (`Option<SharedString>`), `header_slot` (`Option<Slot>`), `items` (`Vec<SharedString>`), `gap` (`8.0`), `children`.

## TurnstileFeather & TurnstileFeatherItem

Establishes a 3D left-hinge perspective stage calibrated to `TurnstileFeatherEffect.cs`.
- `TurnstileFeather`: `stagger_ms` (`40`), `backward` (`false`), `trigger` (`0`), `children`.
- `TurnstileFeatherItem`: `index` (`Option<u32>`), `children`.

## GestureListener

Declarative gesture area wrapping arbitrary `children`.

### Props

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `double_tap_ms` | `doubleTapMs` | `u32` | `320` | Maximum interval between taps for `DoubleTap`. |
| `hold_ms` | `holdMs` | `u32` | `600` | Press-and-hold duration threshold for `Hold`. |
| `drag_threshold` | `dragThreshold` | `f32` | `8.0` | Movement threshold in points before `DragStarted`. |
| `flick_velocity` | `flickVelocity` | `f32` | `450.0` | Release velocity threshold (`pt/s`) for `Flick`. |
| `disabled` | `disabled` | `bool` | `false` | Disables gesture emission. |
| `children` | `children` | `Children` | — | Wrapped child subtree. |

### Events

| Rust variant | TSX handler | Payload |
| --- | --- | --- |
| `Tap` | `onTap` | — |
| `DoubleTap` | `onDoubleTap` | — |
| `Hold` | `onHold` | — |
| `DragStarted` | `onDragStarted` | — |
| `DragDelta(GestureDragDelta)` | `onDragDelta` | `{ dx, dy, totalDx, totalDy, direction }` |
| `DragCompleted` | `onDragCompleted` | — |
| `Flick(GestureFlick)` | `onFlick` | `{ vx, vy, angle, direction }` |
| `PinchStarted` / `PinchDelta(f32)` / `PinchCompleted` | `onPinchStarted` / `onPinchDelta` / `onPinchCompleted` | `scale: number` on delta |
| `RotationStarted` / `RotationCompleted(f32)` | `onRotationStarted` / `onRotationCompleted` | `degrees: number` on completed |

`GestureDirection`: `"left"` | `"right"` | `"up"` | `"down"`.

## TransferControl

Store & Podcast style background transfer row calibrated to `WP8/Themes/Generic.xaml`.
- Props: `title`, `header`, `state` (`TransferState`), `progress` (`0.0`), `bytes_transferred`, `status_text`, `auto_hide` (`false`), `icon` (`Option<IconName>`).
- Events: `Pause`, `Resume`, `Cancel`, `Retry`.

## WpFeedback Module (`WpSound`, `WpHaptic`, DTMF)

Synthesizes compact in-memory 16-bit PCM WAV buffers (`22,050 Hz`) lazily via `OnceLock`. Safe no-op outside an active NSH runtime.

- **TSX API (`WpFeedback`)**:
  - `WpFeedback.playSound(sound: WpSound): void`
  - `WpFeedback.playDtmf(digit: string): void` (`"0"`–`"9"`, `"*"`, `"#"`)
  - `WpFeedback.haptic(kind: WpHaptic): void`
  - `WpFeedback.setEnabled(sounds: boolean, vibrate: boolean): void`
  - `WpFeedback.ringtones(): WpSound[]` (returns the 8 built-in classic ringtone `WpSound` values directly accepted by `WpFeedback.playSound`: `"nokiaTune"`, `"lumiaCalling"`, `"xylophone"`, `"windowsDing"`, `"chimes"`, `"digital"`, `"beacon"`, `"alarmClassic"`)
- **Rust API**: `wp::play_sound(WpSound)`, `wp::play_dtmf(char)`, `wp::trigger_haptic(WpHaptic)`, `wp::set_feedback_prefs(sounds, vibrate)`, `wp::feedback_prefs() -> (bool, bool)`, `wp::builtin_ringtones() -> &'static [WpSound]`.
- **`WpSound` variants (28 total)**:
  - System UI & DTMF: `Tap`, `Key`, `Lock`, `Unlock`, `Shutter` (80ms deterministic white-noise burst), `Notify`, `Error`, `Dtmf0`–`Dtmf9`, `DtmfStar`, `DtmfHash`, `Ringtone`.
  - 8 Classic Synthesized Ringtones: `NokiaTune` (180 BPM triangle), `LumiaCalling` (140 BPM sine), `Xylophone` (200 BPM sine), `WindowsDing` (120 BPM sine), `Chimes` (160 BPM sine), `Digital` (240 BPM square), `Beacon` (100 BPM sine), `AlarmClassic` (300 BPM square).
- **`WpHaptic` variants**: `Light`, `Medium`, `Heavy`, `Selection`, `Success`, `Warning`, `Error`.

## Companion Toolkit Helpers

- `MetroGridHelper`: official `25x25pt + 12pt` gutter red alignment grid overlay (`visible = true`, `opacity = 0.18`, `tile_size = 25.0`, `gutter = 12.0`, `show_margins = true`).
- `SlideInAnimationGroup`: staggered delay coordinator (`active = true`, `trigger = 0`, `delay_ms = 35.0`, `distance = 32.0`, `direction: SlideDirection`, `children`).
- `WindowsLogo`: perspective-tilted 4-pane SVG logo (`size = 20.0`, `fill="currentColor"`).

## Interaction Notes

### Mobile Touch
- `GestureListener` tracks touch timestamps (`nsh_core::time::Instant`) and movement deltas cleanly across native mobile and WebAssembly targets.
- `WpFeedback.haptic` maps directly to native device impact/selection/notification haptics.

### Desktop Keyboard & Mouse
- `GestureListener` treats mouse press/move/release identically for `Tap`, `DoubleTap`, `Hold`, `Drag*`, and `Flick` testing.
- `TransferControl` exposes clickable Pause/Resume/Cancel/Retry buttons accessible via keyboard focus.
