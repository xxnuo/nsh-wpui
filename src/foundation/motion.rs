//! Windows Phone (Metro) motion system: official logarithmic ease-out and
//! exponential ease-in curves, `Turnstile` / `Swivel` / `Continuum` / `Slide`
//! transitions, `Tilt` press feedback, and `loops_paused` lifecycle control.
//!
//! Every transition honors [`reduce_motion()`](nsh_core::prelude::reduce_motion)
//! (collapsing durations to `0ms` and skipping tilt/displacement), while
//! explicit wait indicators can use [`spin_loop`] and [`loops_paused`].

use std::rc::Rc;

use nsh_core::{
    element::StyleRefinement,
    geometry::Radians,
    platform::Lifecycle,
    prelude::*,
};

use crate::tokens;

/// WP official Logarithmic ease-out (`cubic-bezier(0.1, 0.9, 0.2, 1.0)`):
/// snappy launch, smooth landing.
pub const EASE_OUT_BEZIER: (f32, f32, f32, f32) = (0.1, 0.9, 0.2, 1.0);

/// WP official Exponential ease-in (`cubic-bezier(0.7, 0.0, 1.0, 0.5)`):
/// rapid exit acceleration.
pub const EASE_IN_BEZIER: (f32, f32, f32, f32) = (0.7, 0.0, 1.0, 0.5);

/// Maximum 2.5D Live Tile tilt angle in degrees (`±6°`).
pub const TILE_TILT_MAX_DEG: f32 = 6.0;

/// Returns [`Easing::Bezier`] configured with the WP Logarithmic ease-out curve.
pub const fn wp_ease_out() -> Easing {
    Easing::Bezier(
        EASE_OUT_BEZIER.0,
        EASE_OUT_BEZIER.1,
        EASE_OUT_BEZIER.2,
        EASE_OUT_BEZIER.3,
    )
}

/// Returns [`Easing::Bezier`] configured with the WP Exponential ease-in curve.
pub const fn wp_ease_in() -> Easing {
    Easing::Bezier(
        EASE_IN_BEZIER.0,
        EASE_IN_BEZIER.1,
        EASE_IN_BEZIER.2,
        EASE_IN_BEZIER.3,
    )
}

/// Direction for Metro [`slide_in`] and [`slide_out`] transitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum SlideDirection {
    /// Slide in from / out toward the left edge.
    Left,
    /// Slide in from / out toward the right edge (default Pivot / SettingsFlyout).
    #[default]
    Right,
    /// Slide in from / out toward the top edge (StatusBar / ActionCenter / Toast).
    Top,
    /// Slide in from / out toward the bottom edge (ApplicationBar / Sheet).
    Bottom,
}

/// App-level endless-loop pause predicate (`None` means active unless backgrounded).
#[derive(Clone, Default)]
struct AppLoopsPaused(Option<Rc<dyn Fn() -> bool>>);

/// Pauses endless animations (spinners, indeterminate performance bars, shimmers)
/// while `paused` returns `true`, in addition to automatic pausing when the app
/// enters [`Lifecycle::Background`].
pub fn set_loops_paused(paused: impl Fn() -> bool + 'static) {
    if try_global::<AppLoopsPaused>().is_some() {
        global::<AppLoopsPaused>().set(AppLoopsPaused(Some(Rc::new(paused))));
    }
}

/// Returns `true` when endless loops should pause (`Lifecycle::Background` or
/// [`set_loops_paused`] predicate). Safe to read outside a runtime (`false`).
pub fn loops_paused() -> bool {
    let Some(app) = try_global::<AppLoopsPaused>() else {
        return false;
    };
    lifecycle() == Lifecycle::Background || app.get().0.is_some_and(|paused| paused())
}

/// Returns `ms` when animations are enabled, or `0.0` when `reduce_motion()` is active.
pub fn duration_ms(ms: f32) -> f32 {
    if reduce_motion() { 0.0 } else { ms }
}

/// Micro-interaction duration (`140ms`, or `0ms` with `reduce_motion()`).
pub fn duration_fast() -> f32 {
    duration_ms(tokens::DURATION_FAST)
}

/// Standard transition duration (`250ms`, or `0ms` with `reduce_motion()`).
pub fn duration_normal() -> f32 {
    duration_ms(tokens::DURATION_NORMAL)
}

/// Full-page Turnstile / Swivel duration (`360ms`, or `0ms` with `reduce_motion()`).
pub fn duration_slow() -> f32 {
    duration_ms(tokens::DURATION_SLOW)
}

/// Applies WP fast timing (`140ms`, Logarithmic ease-out) to `el`.
pub fn timing_fast<E: Styled>(el: E) -> E {
    el.duration(duration_fast)
        .ease_bezier(EASE_OUT_BEZIER.0, EASE_OUT_BEZIER.1, EASE_OUT_BEZIER.2, EASE_OUT_BEZIER.3)
}

/// Applies WP normal timing (`250ms`, Logarithmic ease-out) to `el`.
pub fn timing_normal<E: Styled>(el: E) -> E {
    el.duration(duration_normal)
        .ease_bezier(EASE_OUT_BEZIER.0, EASE_OUT_BEZIER.1, EASE_OUT_BEZIER.2, EASE_OUT_BEZIER.3)
}

/// Transitions all changed style properties on `el` with WP fast Logarithmic ease-out.
pub fn transition_all<E: Styled>(el: E) -> E {
    timing_fast(el.transition_all())
}

/// Transitions color properties on `el` with WP fast Logarithmic ease-out.
pub fn transition_colors<E: Styled>(el: E) -> E {
    timing_fast(el.transition_colors())
}

/// Transitions transform properties on `el` with WP fast Logarithmic ease-out.
pub fn transition_transform<E: Styled>(el: E) -> E {
    timing_fast(el.transition_transform())
}

/// Standard WP press-sink feedback (`0.97` scale while pressed), honoring `idle`
/// (disabled/loading) and `reduce_motion()`.
pub fn press_tilt(
    s: StyleRefinement,
    idle: impl Fn() -> bool + Copy + 'static,
) -> StyleRefinement {
    s.scale(move || {
        if idle() || reduce_motion() {
            1.0_f32
        } else {
            tokens::PRESS_SCALE
        }
    })
}

/// Pointer-aware 2.5D Metro Tile tilt (`rotate_x`/`rotate_y` up to `±6°` +
/// `0.97` scale), honoring `idle` and `reduce_motion()`.
///
/// `norm_offset` returns normalized pointer coordinates `(-1.0..=1.0, -1.0..=1.0)`
/// relative to the tile center.
pub fn tile_tilt(
    s: StyleRefinement,
    norm_offset: impl Fn() -> (f32, f32) + Copy + 'static,
    idle: impl Fn() -> bool + Copy + 'static,
) -> StyleRefinement {
    let max_rad = TILE_TILT_MAX_DEG.to_radians();
    s.scale(move || {
        if idle() || reduce_motion() {
            1.0_f32
        } else {
            tokens::PRESS_SCALE
        }
    })
    .rotate_x(move || {
        if idle() || reduce_motion() {
            Radians(0.0)
        } else {
            let (_, ny) = norm_offset();
            Radians(-ny.clamp(-1.0, 1.0) * max_rad)
        }
    })
    .rotate_y(move || {
        if idle() || reduce_motion() {
            Radians(0.0)
        } else {
            let (nx, _) = norm_offset();
            Radians(nx.clamp(-1.0, 1.0) * max_rad)
        }
    })
}

/// WP `Turnstile` page entrance (`RotateY` `-22° -> 0°`, `TranslateX` `24 -> 0`, `Opacity` `0 -> 1`).
pub fn turnstile_in() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(tokens::DURATION_SLOW).easing(wp_ease_out()))
        .values(MotionChannel::Opacity, [0.0, 1.0])
        .values(MotionChannel::RotateY, [-22.0, 0.0])
        .values(MotionChannel::TranslateX, [24.0, 0.0])
}

/// WP `Turnstile` page exit (`RotateY` `0° -> 22°`, `TranslateX` `0 -> -24`, `Opacity` `1 -> 0`).
pub fn turnstile_out() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(tokens::DURATION_NORMAL).easing(wp_ease_in()))
        .values(MotionChannel::Opacity, [1.0, 0.0])
        .values(MotionChannel::RotateY, [0.0, 22.0])
        .values(MotionChannel::TranslateX, [0.0, -24.0])
}

/// WP `Swivel` X-axis dialog/MessageBox entrance (`RotateX` `-45° -> 0°`, `Opacity` `0 -> 1`).
pub fn swivel_in() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(tokens::DURATION_NORMAL).easing(wp_ease_out()))
        .values(MotionChannel::Opacity, [0.0, 1.0])
        .values(MotionChannel::RotateX, [-45.0, 0.0])
}

/// WP `Swivel` X-axis dialog/MessageBox exit (`RotateX` `0° -> 45°`, `Opacity` `1 -> 0`).
pub fn swivel_out() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(tokens::DURATION_FAST).easing(wp_ease_in()))
        .values(MotionChannel::Opacity, [1.0, 0.0])
        .values(MotionChannel::RotateX, [0.0, 45.0])
}

/// WP `Continuum` entrance (`Scale` `0.92 -> 1.0`, `TranslateY` `16 -> 0`, `Opacity` `0 -> 1`).
pub fn continuum_in() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(tokens::DURATION_NORMAL).easing(wp_ease_out()))
        .values(MotionChannel::Opacity, [0.0, 1.0])
        .values(MotionChannel::Scale, [0.92, 1.0])
        .values(MotionChannel::TranslateY, [16.0, 0.0])
}

/// WP `Continuum` exit (`Scale` `1.0 -> 0.92`, `TranslateY` `0 -> -16`, `Opacity` `1 -> 0`).
pub fn continuum_out() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(tokens::DURATION_FAST).easing(wp_ease_in()))
        .values(MotionChannel::Opacity, [1.0, 0.0])
        .values(MotionChannel::Scale, [1.0, 0.92])
        .values(MotionChannel::TranslateY, [0.0, -16.0])
}

/// Metro directional `Slide` entrance (`distance` defaults to `36pt` if `<= 0`).
pub fn slide_in(direction: SlideDirection, distance: f32) -> MotionSpec {
    let dist = if distance > 0.0 { distance } else { 36.0 };
    let spec = MotionSpec::new(KeyframeTiming::new(tokens::DURATION_NORMAL).easing(wp_ease_out()))
        .values(MotionChannel::Opacity, [0.0, 1.0]);
    match direction {
        SlideDirection::Left => spec.values(MotionChannel::TranslateX, [-dist, 0.0]),
        SlideDirection::Right => spec.values(MotionChannel::TranslateX, [dist, 0.0]),
        SlideDirection::Top => spec.values(MotionChannel::TranslateY, [-dist, 0.0]),
        SlideDirection::Bottom => spec.values(MotionChannel::TranslateY, [dist, 0.0]),
    }
}

/// Metro directional `Slide` exit (`distance` defaults to `36pt` if `<= 0`).
pub fn slide_out(direction: SlideDirection, distance: f32) -> MotionSpec {
    let dist = if distance > 0.0 { distance } else { 36.0 };
    let spec = MotionSpec::new(KeyframeTiming::new(tokens::DURATION_FAST).easing(wp_ease_in()))
        .values(MotionChannel::Opacity, [1.0, 0.0]);
    match direction {
        SlideDirection::Left => spec.values(MotionChannel::TranslateX, [0.0, -dist]),
        SlideDirection::Right => spec.values(MotionChannel::TranslateX, [0.0, dist]),
        SlideDirection::Top => spec.values(MotionChannel::TranslateY, [0.0, -dist]),
        SlideDirection::Bottom => spec.values(MotionChannel::TranslateY, [0.0, dist]),
    }
}

/// Plays `spec` on `handle`, honoring `reduce_motion()` (`nsh-core` snaps to end values).
pub fn play_motion(handle: &Motion, spec: MotionSpec) {
    let _ = handle.play(spec);
}

/// Continuous orbital rotation loop for `ProgressRing` / `Spinner` while `active` is
/// `true` and [`loops_paused`] is `false`.
pub fn spin_loop<E: Element>(el: E, active: impl Fn() -> bool + 'static, period_ms: f32) -> E {
    let turn = motion();
    let running = computed(move || active() && !loops_paused());
    effect(move || {
        if running.get() {
            let _ = turn.play_ignoring_reduce_motion(
                MotionSpec::new(
                    KeyframeTiming::new(period_ms.max(100.0))
                        .easing(Easing::Linear)
                        .infinite(),
                )
                .values(MotionChannel::Rotate, [0.0, 360.0]),
            );
        } else {
            turn.stop();
        }
    });
    el.bind_motion(&turn)
}
