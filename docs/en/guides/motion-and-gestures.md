---
title: "Motion & Gestures"
description: "Authentic Windows Phone transitions, 2.5D press tilt, spring physics, predictive back, desktop shortcuts and menus, pinch-zoom, wheel stepping, touch hit slop, IME avoidance, and safe-area insets."
section: guides
order: 5
---

`nsh-wpui` pairs calibrated Windows Phone Silverlight / XAML motion curves (`src/foundation/motion.rs`) with cross-platform mobile and desktop interaction helpers (`src/foundation/interaction.rs`, `src/foundation/drag_scroll.rs`).

## Authentic Metro Transitions & Curves

Metro motion uses two asymmetric Bezier curves:

- **Logarithmic ease-out (`wp_ease_out()`)**: `EASE_OUT_BEZIER = (0.1, 0.9, 0.2, 1.0)` — snappy launch, soft landing (entrances and state changes).
- **Exponential ease-in (`wp_ease_in()`)**: `EASE_IN_BEZIER = (0.7, 0.0, 1.0, 0.5)` — rapid acceleration off-screen (exits).

Standard timing tokens in `tokens`:

- `DURATION_FAST = 140.0` ms (press, focus, toggle switch, exits)
- `DURATION_NORMAL = 250.0` ms (panels, sheets, lists)
- `DURATION_SLOW = 360.0` ms (full-page 3D choreography)

### `WpTransition` and `MotionSpec` Factories

`NavigationFrame` accepts `WpTransition` (`Turnstile`, `Continuum`, `Swivel`, `Slide`, `Roll`, `Rotate`, `None`), backed by `MotionSpec` builders calibrated to the original Windows Phone Toolkit XAML storyboards:

| Transition | Helper(s) | Channels & Timing |
| --- | --- | --- |
| **Turnstile** (forward) | `turnstile_in()` / `turnstile_forward_in()`, `turnstile_out()` / `turnstile_forward_out()` | In: `RotateY -80° -> 0°`, `Opacity 0 -> 1`, `350ms` ease-out. Out: `RotateY 0° -> 50°`, `Opacity 1 -> 0`, `250ms` ease-in. |
| **Turnstile** (back) | `turnstile_back_in()`, `turnstile_back_out()` | In: `RotateY 50° -> 0°`, `Opacity 0 -> 1`, `350ms` ease-out. Out: `RotateY 0° -> -80°`, `Opacity 1 -> 0`, `250ms` ease-in. |
| **Swivel** | `swivel_in()`, `swivel_out()` | Dialog/MessageBox/`ContentDialog` X-axis tilt. In: `RotateX -45° -> 0°`, `350ms` ease-out. Out: `RotateX 0° -> 45°`, `250ms` ease-in. |
| **Continuum** | `continuum_in()`, `continuum_out()` | In: `Scale 0.92 -> 1.0`, `TranslateY 16 -> 0`, `250ms` ease-out. Out: `Scale 1.0 -> 0.92`, `TranslateY 0 -> -16`, `140ms` ease-in. |
| **Slide** | `slide_in(dir, distance)`, `slide_out(dir, distance)` | Directional (`SlideDirection::{Left, Right, Top, Bottom}`), default `36pt` offset (`250ms` in / `140ms` out). |
| **Roll** | `roll_in()` | Z-axis planar spin (`Rotate -90° -> 0°`, `Opacity 0 -> 1`, `350ms` ease-out). |
| **Rotate** | `rotate_in(clockwise)` | `90°` planar rotation (`-90° -> 0°` clockwise or `90° -> 0°` counter-clockwise, `350ms` ease-out). |
| **Escalator** | `escalator_in(from_bottom)`, `escalator_out(to_bottom)` | WP8.1/WinRT `Flyout` & `MenuFlyout` crisp vertical slide. In: `TranslateY ±32pt -> 0pt`, `Opacity 0 -> 1`, `180ms` ease-out. Out: `TranslateY 0pt -> ±24pt`, `Opacity 1 -> 0`, `140ms` ease-in. |
| **Popup** | `popup_in()`, `popup_out()` | WinRT `PopupThemeTransition` for full-screen `Flyout`, `TeachingTip`, and popups. In: `Scale 0.94 -> 1.0`, `Opacity 0 -> 1`, `180ms` ease-out. Out: `Scale 1.0 -> 0.94`, `Opacity 1 -> 0`, `140ms` ease-in. |
| **Splash Out** | `splash_out()` | `SplashScreen` launch exit zoom-fade (`Scale 1.0 -> 1.08`, `Opacity 1 -> 0`, `250ms` ease-in). |

Wrap 3D `Turnstile` and `Swivel` containers in `wp_perspective_stage(el)` to apply a `1000pt` perspective projection. Play specs with `play_motion(&handle, spec)`, which honors `reduce_motion()`.

### Overlay Lifecycle (`WpPresence`) and Reduced Motion

- **`WpPresence::new(open, enter_ms, exit_ms)`** / **`WpPresence::with_default(open)`**: Keeps overlays mounted during exit transitions (`closing = true`, `pointer_events()` yields `PointerEvents::None` so dismissing overlays never swallow taps). Re-opening mid-exit cleanly interrupts and reverses from the current `progress`.
- **Reduced motion**: `duration_ms`, `duration_fast`, `duration_normal`, and `duration_slow` collapse to `0.0` when `reduce_motion()` is active.
- **Endless loops**: `spin_loop(el, active, period_ms)` pauses automatically in `Lifecycle::Background` or when your predicate passed to `set_loops_paused(...)` returns `true` (`loops_paused()`).

## 2.5D Press Tilt

Windows Phone tiles and controls dip and tilt toward the pressed corner:

- **`press_tilt(style, idle)`**: Scales pressed elements down to `tokens::PRESS_SCALE` (`0.97`), skipping when `idle()` or `reduce_motion()` is true.
- **`tile_tilt(style, norm_offset, idle)`**: Adds `rotate_x` / `rotate_y` up to `TILE_TILT_MAX_DEG` (`±6.0°`) plus `0.97` scale.
- **`control_tilt(style, norm_offset, idle)`**: Subtle button and list-row tilt up to `CONTROL_TILT_MAX_DEG` (`±3.5°`) plus `0.97` scale.
- **`norm_from_point(x, y, w, h)`**: Converts local pointer coordinates inside `(w, h)` into clamped center-relative offsets in `(-1.0..=1.0, -1.0..=1.0)`.

## Spring Physics & Velocity Tracking

- **`wp_spring_snappy()`**: Critically damped `Spring::new(220.0)` for switches, indicators, and quick snap-backs.
- **`wp_spring_gesture(velocity)`**: `Spring::new(235.0)` inheriting release velocity in `pt/s`, clamped to `±3600.0 pt/s` (non-finite inputs become `0.0`).
- **`wp_layout_spring()`**: `Spring::new(260.0).damping_ratio(0.88)` for tile resize, reorder, folder expansion, and Pivot rotation. Call `trigger_wp_layout_spring()` before a state mutation (skips automatically under `reduce_motion()`).
- **`VelocityTracker`**: Reference-counted rolling tracker retaining up to 5 samples (`reset`, `push(x, y, timestamp_ms)`, `velocity() -> (vx, vy)`). Automatically resets across pauses `> 80ms` and ignores spans `< 4ms`.

## System Back, Predictive Back & Desktop Navigation

`src/foundation/interaction.rs` unifies mobile system back and desktop keyboard/mouse navigation:

- **Android Back & Predictive Back**:
  - `bind_system_back(can_back, on_back)` wires Android `on_back_press` plus desktop `alt+left` and `mod+[` (`Cmd+[` on macOS, `Ctrl+[` elsewhere).
  - `bind_system_navigation(can_back, on_back, can_forward, on_forward)` adds `alt+right` and `mod+]` for forward navigation.
  - `bind_predictive_back(can_back) -> Memo<f32>` subscribes to Android 14+ `on_back_progress` (`BackPhase::Start | Move | End | Cancel`) and exposes normalized progress in `0.0..=1.0`.
- **Mouse Side Buttons & Edge Swipe**:
  - `attach_nav_gestures(el, can_back, on_back, can_forward, on_forward)` binds desktop mouse `AuxClickButton::Back` / `AuxClickButton::Forward` and mobile left/right edge-swipe gestures (`EDGE_SWIPE_ZONE = 24.0pt` expanded by `safe_area().left/right`, `EDGE_SWIPE_THRESHOLD = 64.0pt`, `EDGE_SWIPE_VELOCITY = 360.0pt/s`).
- **Desktop Application Menu**:
  - Pair `NavigationFrame` / `WpShell` with NSH's `nsh_core::element::desktop::{MenuItem, set_application_menu}` as shown in `examples/gallery/src/lib.rs`, binding shortcuts like `"alt+left"`, `"alt+right"`, `"mod+t"`, `"mod+l"`, and `"mod+g"`.

```rust
use nsh_core::prelude::*;
use nsh_wpui::foundation::interaction::{
    attach_nav_gestures, bind_predictive_back, bind_system_navigation,
};

#[component]
pub fn NavigablePane() -> impl IntoElement {
    let depth = signal(1usize);
    let forward = signal(0usize);

    bind_system_navigation(
        move || depth.get() > 0,
        move || {
            depth.update(|d| *d = d.saturating_sub(1));
            forward.update(|f| *f += 1);
        },
        move || forward.get() > 0,
        move || {
            forward.update(|f| *f = f.saturating_sub(1));
            depth.update(|d| *d += 1);
        },
    );

    let back_progress = bind_predictive_back(move || depth.get() > 0);

    attach_nav_gestures(
        view()
            .size_full()
            .opacity(move || 1.0 - back_progress.get() * 0.15),
        move || depth.get() > 0,
        move || depth.update(|d| *d = d.saturating_sub(1)),
        move || forward.get() > 0,
        move || depth.update(|d| *d += 1),
    )
}
```

```tsx
import { signal } from "nsh";
import { NavigationFrame, WpShell } from "nsh-wpui";

export function NavigableApp() {
  const route = signal("home");

  return (
    <WpShell safeArea={true}>
      <NavigationFrame
        route={route()}
        transition="turnstile"
        enableGestures={true}
        enableShortcuts={true}
        onNavigate={({ route: next }) => route.set(next)}
      >
        <view className="p-6" />
      </NavigationFrame>
    </WpShell>
  );
}
```

## Mouse-Drag Scrolling & Pointer Claiming

NSH desktop backends reserve native scroll drags for touchscreens (`PointerType::Touch`). Use `wp_scroll()`, `wp_scroll_x()`, or `enable_mouse_drag_scroll(sc, horizontal)` from `src/foundation/drag_scroll.rs` so desktop mouse click-and-drag scrolls with momentum coasting while native mobile touch physics remain untouched.

Inner 2D/scrubbing controls (`InkPresenter`, `Map`, `PowerOffCurtain`, `MediaPlayer`, `WordFlowKeyboard`, `ListView` reorder grips, `StartScreen` edit-mode drags, `Switch`) call `claim_pointer(id)` on start and `release_pointer(id)` on end/cancel (`is_pointer_claimed(id)`) so enclosing scroll views, `Pivot`, `Panorama`, and `StartScreen` never hijack their gesture.

## Pinch-Zoom, Wheel Stepping & Drum Columns

- **`attach_pinch_zoom(el, on_scale_factor)`**: Unifies desktop trackpad `on_pinch` (`1.0 + delta`, clamped `0.5..=2.0`) and mobile two-finger `pinch_value` (`on_pinch_start` / `on_pinch_end`, clamped `0.25..=4.0`), emitting multiplicative scale ratios.
- **`wheel_delta_points(ev)`**: Converts a `WheelEvent` to `(dx, dy)` logical points (1 line = `24pt`).
- **`attach_wheel_step(el, horizontal, on_step)`**: Accumulates wheel delta into discrete `±1` steps every `24pt` (falling back from `dx` to `dy` when `Shift` is held or `dx` is zero on vertical-only wheels).
- **`attach_drum_gestures(el, step_px, on_step)`**: Powers `DatePicker`, `TimePicker`, and `LoopingSelector` columns with touch drag, velocity fling (`>= 480 pt/s`), haptic selection ticks (`WpHaptic::Selection`), mouse wheel stepping, and `ArrowUp` / `ArrowDown` / `PageUp` / `PageDown` keys.

## Touch Hit Slop (`>= 44pt`), IME & Safe Area

- **`touch_hit_slop(visual_w, visual_h) -> EdgeInsets`**: Computes symmetric `hit_slop` padding so compact icons (such as `20pt` glyphs or `40pt` circles) meet `MIN_TOUCH_TARGET` (`44.0pt`) on each axis without inflating Metro chrome.
- **`ime_bottom_inset(base) -> Points`**: Returns `px(base + safe_area().bottom.0.max(keyboard_height().0))` so bottom inputs, chat composers, and sheets rise cleanly above mobile software keyboards.
- **Four-sided `safe_area()` helpers**: `safe_top(base)`, `safe_bottom(base)`, `safe_left(base)`, and `safe_right(base)` add platform notch, status bar, home indicator, and landscape cutout insets to any base offset.
