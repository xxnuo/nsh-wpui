//! Cross-platform mobile and desktop interaction helpers for `nsh-wpui`.
//!
//! Bridges NSH `0.10+` native platform behaviors across Mobile (Android/iOS) and
//! Desktop (Linux/macOS/Windows):
//! - System back & predictive back gestures (`on_back_press`, `on_back_progress`)
//!   combined with desktop keyboard navigation (`Alt+Left` / `Alt+Right`,
//!   `Cmd+[` / `Cmd+]`), mouse side buttons (`AuxClickButton::Back` / `Forward`),
//!   and mobile edge-swipe back/forward gestures.
//! - Mobile software keyboard (IME) bottom avoidance (`ime_bottom_inset`) and
//!   four-sided `safe_area()` inset helpers (including landscape notches/cutouts).
//! - Touch target `hit_slop` expansion (`touch_hit_slop`) for compact visual icons
//!   so controls reach `>= 44pt` touch targets without inflating Metro chrome.
//! - Unified wheel stepping, desktop touchpad + mobile two-finger pinch-to-zoom,
//!   and vertical drum-column drag/fling/wheel/keyboard interaction.

use std::{cell::Cell, rc::Rc};

use nsh_core::{
    AuxClickButton, AuxClickEvent, BackPhase, BackProgressEvent, EdgeInsets, KeyEvent, PinchEvent,
    TouchEvent, TouchPhase, WheelEvent,
    element::GestureEvent,
    geometry::{Points, px},
    prelude::*,
};

use crate::foundation::{
    drag_scroll::{claim_pointer, is_pointer_claimed, release_pointer},
    feedback::{WpHaptic, trigger_haptic},
    motion::VelocityTracker,
};

/// Minimum recommended touch target size in logical points (`44pt`).
pub const MIN_TOUCH_TARGET: f32 = 44.0;

/// Width in logical points from the left or right viewport edge that activates
/// an edge-swipe back/forward gesture.
pub const EDGE_SWIPE_ZONE: f32 = 24.0;

/// Horizontal displacement threshold (points) to commit an edge-swipe gesture.
pub const EDGE_SWIPE_THRESHOLD: f32 = 64.0;

/// Horizontal flick velocity threshold (points/sec) to commit an edge-swipe gesture.
pub const EDGE_SWIPE_VELOCITY: f32 = 360.0;

/// Returns `base` plus the top system safe-area inset (status bar / notch).
#[inline]
pub fn safe_top(base: f32) -> Points {
    px(base + safe_area().top.0)
}

/// Returns `base` plus the bottom system safe-area inset (home indicator / nav bar).
#[inline]
pub fn safe_bottom(base: f32) -> Points {
    px(base + safe_area().bottom.0)
}

/// Returns `base` plus the left system safe-area inset (landscape display cutout).
#[inline]
pub fn safe_left(base: f32) -> Points {
    px(base + safe_area().left.0)
}

/// Returns `base` plus the right system safe-area inset (landscape display cutout).
#[inline]
pub fn safe_right(base: f32) -> Points {
    px(base + safe_area().right.0)
}

/// Returns `base` plus the larger of the bottom safe area and the active mobile
/// software keyboard (IME) height so bottom inputs and sheets stay visible above
/// the virtual keyboard.
#[inline]
pub fn ime_bottom_inset(base: f32) -> Points {
    px(base + safe_area().bottom.0.max(keyboard_height().0))
}

/// Computes symmetric `hit_slop` insets to expand a compact `visual_w × visual_h`
/// interactive control up to at least [`MIN_TOUCH_TARGET`] (`44pt`) on each axis
/// without changing its visual layout size.
#[inline]
pub fn touch_hit_slop(visual_w: f32, visual_h: f32) -> EdgeInsets {
    let hx = ((MIN_TOUCH_TARGET - visual_w).max(0.0) * 0.5).ceil();
    let hy = ((MIN_TOUCH_TARGET - visual_h).max(0.0) * 0.5).ceil();
    EdgeInsets {
        top: px(hy),
        right: px(hx),
        bottom: px(hy),
        left: px(hx),
    }
}

/// Registers mobile Android system back (`on_back_press`) and desktop back
/// shortcuts (`Alt+Left`, `Cmd+[` / `Ctrl+[`) for the current reactive owner.
pub fn bind_system_back(
    can_back: impl Fn() -> bool + 'static,
    on_back: impl Fn() + 'static,
) {
    let can_back = Rc::new(can_back);
    let on_back = Rc::new(on_back);

    {
        let can = can_back.clone();
        let go = on_back.clone();
        on_back_press(move || {
            if can() {
                go();
                true
            } else {
                false
            }
        });
    }

    for shortcut in ["alt+left", "mod+["] {
        let can = can_back.clone();
        let go = on_back.clone();
        on_key(shortcut, move |_| {
            if can() {
                go();
            }
        });
    }
}

/// Registers both back and forward system navigation handlers for the current
/// reactive owner:
/// - Android hardware / gesture back via `on_back_press`.
/// - Desktop Back shortcuts: `Alt+Left`, `Mod+[` (`Cmd+[` on macOS, `Ctrl+[` elsewhere).
/// - Desktop Forward shortcuts: `Alt+Right`, `Mod+]` (`Cmd+]` on macOS, `Ctrl+]` elsewhere).
pub fn bind_system_navigation(
    can_back: impl Fn() -> bool + 'static,
    on_back: impl Fn() + 'static,
    can_forward: impl Fn() -> bool + 'static,
    on_forward: impl Fn() + 'static,
) {
    bind_system_back(can_back, on_back);

    let can_forward = Rc::new(can_forward);
    let on_forward = Rc::new(on_forward);

    for shortcut in ["alt+right", "mod+]"] {
        let can = can_forward.clone();
        let go = on_forward.clone();
        on_key(shortcut, move |_| {
            if can() {
                go();
            }
        });
    }
}

/// Subscribes to Android 14+ predictive back gesture progress (`on_back_progress`)
/// and returns a reactive progress value in `0.0..=1.0` while `can_back()` holds.
pub fn bind_predictive_back(can_back: impl Fn() -> bool + 'static) -> Memo<f32> {
    let progress = signal(0.0_f32);
    on_back_progress(move |ev: &BackProgressEvent| {
        if !can_back() {
            progress.set(0.0);
            return;
        }
        match ev.phase {
            BackPhase::Start | BackPhase::Move => {
                progress.set(ev.progress.0.clamp(0.0, 1.0));
            }
            BackPhase::End | BackPhase::Cancel | _ => {
                progress.set(0.0);
            }
        }
    });
    computed(move || progress.get())
}

/// Attaches desktop mouse Back/Forward side buttons (`AuxClickButton::Back` /
/// `AuxClickButton::Forward`) and mobile/touch edge-swipe Back (left edge) and
/// Forward (right edge) gestures to an interactive element.
pub fn attach_nav_gestures<E: Interactive>(
    el: E,
    can_back: impl Fn() -> bool + 'static,
    on_back: impl Fn() + 'static,
    can_forward: impl Fn() -> bool + 'static,
    on_forward: impl Fn() + 'static,
) -> E {
    let can_back = Rc::new(can_back);
    let on_back = Rc::new(on_back);
    let can_forward = Rc::new(can_forward);
    let on_forward = Rc::new(on_forward);

    // Desktop mouse Back/Forward side buttons.
    let el = {
        let cb = can_back.clone();
        let ob = on_back.clone();
        let cf = can_forward.clone();
        let of = on_forward.clone();
        el.on_aux_click(move |ev: &AuxClickEvent| match ev.button {
            AuxClickButton::Back => {
                if cb() {
                    ob();
                }
            }
            AuxClickButton::Forward => {
                if cf() {
                    of();
                }
            }
            _ => {}
        })
    };

    // Edge-swipe gesture: (pointer_id, is_back_edge, start_x, start_y, engaged)
    let swipe: Rc<Cell<Option<(u32, bool, f32, f32, bool)>>> = Rc::new(Cell::new(None));
    let tracker = VelocityTracker::new();

    el.on_touch(move |ev: &TouchEvent| {
        let Some(pt) = ev.points.first() else {
            return;
        };
        let x = f32::from(pt.page.x);
        let y = f32::from(pt.page.y);

        match ev.phase {
            TouchPhase::Start => {
                if is_pointer_claimed(pt.id) {
                    swipe.set(None);
                    return;
                }
                let win_w = window().width.0.max(1.0);
                let left_edge = x <= EDGE_SWIPE_ZONE + safe_area().left.0;
                let right_edge = x >= (win_w - EDGE_SWIPE_ZONE - safe_area().right.0);
                if left_edge && can_back() {
                    tracker.reset();
                    tracker.push(x, y, ev.timestamp);
                    swipe.set(Some((pt.id, true, x, y, false)));
                } else if right_edge && can_forward() {
                    tracker.reset();
                    tracker.push(x, y, ev.timestamp);
                    swipe.set(Some((pt.id, false, x, y, false)));
                } else {
                    swipe.set(None);
                }
            }
            TouchPhase::Move => {
                let Some((pid, is_back, sx, sy, engaged)) = swipe.get() else {
                    return;
                };
                if pid != pt.id {
                    return;
                }
                if is_pointer_claimed(pt.id) && !engaged {
                    swipe.set(None);
                    return;
                }
                tracker.push(x, y, ev.timestamp);
                let dx = x - sx;
                let dy = y - sy;
                if !engaged {
                    if dy.abs() > 14.0 && dy.abs() > dx.abs() {
                        swipe.set(None);
                        return;
                    }
                    let valid_dir = if is_back { dx > 12.0 } else { dx < -12.0 };
                    if valid_dir && dx.abs() > dy.abs() * 1.25 {
                        claim_pointer(pt.id);
                        swipe.set(Some((pid, is_back, sx, sy, true)));
                    }
                }
            }
            TouchPhase::End => {
                if let Some((pid, is_back, sx, _, engaged)) = swipe.replace(None)
                    && pid == pt.id
                {
                    if engaged {
                        release_pointer(pt.id);
                        let dx = x - sx;
                        let (vx, _) = tracker.velocity();
                        let committed = if is_back {
                            dx >= EDGE_SWIPE_THRESHOLD || (dx > 24.0 && vx >= EDGE_SWIPE_VELOCITY)
                        } else {
                            dx <= -EDGE_SWIPE_THRESHOLD
                                || (dx < -24.0 && vx <= -EDGE_SWIPE_VELOCITY)
                        };
                        if committed {
                            trigger_haptic(WpHaptic::Light);
                            if is_back && can_back() {
                                on_back();
                            } else if !is_back && can_forward() {
                                on_forward();
                            }
                        }
                    }
                }
            }
            TouchPhase::Cancel => {
                if let Some((pid, _, _, _, engaged)) = swipe.replace(None)
                    && pid == pt.id
                    && engaged
                {
                    release_pointer(pt.id);
                }
            }
        }
    })
}

/// Converts a [`WheelEvent`] into `(dx, dy)` logical points (treating 1 line as `24pt`).
#[inline]
pub fn wheel_delta_points(ev: &WheelEvent) -> (f32, f32) {
    let p = ev.delta.points(px(24.0));
    (p.x.0, p.y.0)
}

/// Attaches accumulated mouse-wheel / trackpad discrete stepping to an element.
///
/// When `horizontal` is `true`, uses horizontal wheel delta `dx`, falling back
/// to `dy` when `Shift` is held or when `dx` is zero on a vertical-only mouse wheel.
/// Calls `on_step(delta)` with `+1` (next / down / right) or `-1` (prev / up / left).
pub fn attach_wheel_step<E: Interactive>(
    el: E,
    horizontal: bool,
    on_step: impl Fn(i32) + 'static,
) -> E {
    let accum = Rc::new(Cell::new(0.0_f32));
    el.on_wheel(move |ev: &WheelEvent| {
        let (dx, dy) = wheel_delta_points(ev);
        let raw = if horizontal {
            if dx.abs() > 0.5 {
                dx
            } else if ev.modifiers.shift || dy.abs() > 0.5 {
                dy
            } else {
                0.0
            }
        } else {
            dy
        };
        if raw.abs() < 0.01 {
            return;
        }
        let next = accum.get() + raw;
        const STEP_PTS: f32 = 24.0;
        if next.abs() >= STEP_PTS {
            let steps = (next / STEP_PTS).trunc() as i32;
            accum.set(next - (steps as f32) * STEP_PTS);
            let dir = if steps > 0 { 1 } else { -1 };
            on_step(dir);
        } else {
            accum.set(next);
        }
    })
}

/// Attaches unified pinch-to-zoom supporting BOTH desktop trackpad pinch
/// (`on_pinch`) AND mobile touchscreen two-finger pinch (`pinch_value` +
/// `on_pinch_start` / `on_pinch_end`).
///
/// `on_scale_factor` receives multiplicative scale ratios (e.g. `1.15` zooms in
/// 15%, `0.85` zooms out 15%).
pub fn attach_pinch_zoom<E: Interactive>(
    el: E,
    on_scale_factor: impl Fn(f32) + 'static,
) -> E {
    let on_scale = Rc::new(on_scale_factor);
    let pinch_anim = animated_value(1.0);
    let on_touchpad = on_scale.clone();
    let on_touch_end = on_scale;

    el.pinch_value(&pinch_anim)
        .on_pinch(move |ev: &PinchEvent| {
            let factor = (1.0 + ev.delta.0).clamp(0.5, 2.0);
            if (factor - 1.0).abs() > 0.001 {
                on_touchpad(factor);
            }
        })
        .on_pinch_start(move |_: &GestureEvent| {})
        .on_pinch_end(move |ev: &GestureEvent| {
            let factor = ev.value.clamp(0.25, 4.0);
            if (factor - 1.0).abs() > 0.01 {
                on_touch_end(factor);
            }
            pinch_anim.set(1.0);
        })
}

/// Attaches vertical drum-column gestures (mobile touch drag + velocity fling +
/// haptic selection ticks, desktop mouse wheel, and `ArrowUp`/`ArrowDown`/
/// `PageUp`/`PageDown` keyboard stepping) to an interactive column element.
///
/// `on_step(delta)` receives `+1` (next item) or `-1` (previous item), or larger
/// signed counts for `PageUp`/`PageDown` and fast flicks.
pub fn attach_drum_gestures<E: Interactive>(
    el: E,
    step_px: f32,
    on_step: impl Fn(i32) + 'static,
) -> E {
    let step_px = step_px.max(20.0);
    let on_step = Rc::new(on_step);
    let drag: Rc<Cell<Option<(u32, f32)>>> = Rc::new(Cell::new(None));
    let tracker = VelocityTracker::new();

    let on_touch_step = on_step.clone();
    let on_wheel_step = on_step.clone();
    let on_key_step = on_step;

    let el = el
        .on_touch(move |ev: &TouchEvent| {
            let Some(pt) = ev.points.first() else {
                return;
            };
            let x = f32::from(pt.page.x);
            let y = f32::from(pt.page.y);
            match ev.phase {
                TouchPhase::Start => {
                    claim_pointer(pt.id);
                    tracker.reset();
                    tracker.push(x, y, ev.timestamp);
                    drag.set(Some((pt.id, y)));
                }
                TouchPhase::Move => {
                    if let Some((pid, last_y)) = drag.get()
                        && pid == pt.id
                    {
                        tracker.push(x, y, ev.timestamp);
                        let dy = y - last_y;
                        if dy.abs() >= step_px {
                            let steps = (-dy / step_px).trunc() as i32;
                            if steps != 0 {
                                trigger_haptic(WpHaptic::Selection);
                                on_touch_step(steps);
                                drag.set(Some((pid, y)));
                            }
                        }
                    }
                }
                TouchPhase::End => {
                    if let Some((pid, _)) = drag.replace(None)
                        && pid == pt.id
                    {
                        release_pointer(pt.id);
                        let (_, vy) = tracker.velocity();
                        if vy.abs() >= 480.0 {
                            let fling = ((-vy / 360.0).round() as i32).clamp(-4, 4);
                            if fling != 0 {
                                trigger_haptic(WpHaptic::Selection);
                                on_touch_step(fling);
                            }
                        }
                    }
                }
                TouchPhase::Cancel => {
                    if let Some((pid, _)) = drag.replace(None)
                        && pid == pt.id
                    {
                        release_pointer(pt.id);
                    }
                }
            }
        })
        .on_key_down(move |ev: &KeyEvent| match ev.key.as_ref() {
            "ArrowUp" => {
                trigger_haptic(WpHaptic::Selection);
                on_key_step(-1);
            }
            "ArrowDown" => {
                trigger_haptic(WpHaptic::Selection);
                on_key_step(1);
            }
            "PageUp" => {
                trigger_haptic(WpHaptic::Selection);
                on_key_step(-5);
            }
            "PageDown" => {
                trigger_haptic(WpHaptic::Selection);
                on_key_step(5);
            }
            _ => {}
        });

    attach_wheel_step(el, false, move |dir| {
        trigger_haptic(WpHaptic::Selection);
        on_wheel_step(dir);
    })
}
