//! Windows Phone 7/8 (Metro UI) motion system: official logarithmic ease-out and
//! exponential ease-in curves, `Turnstile` / `Swivel` / `Continuum` / `Slide`
//! transitions, `Tilt` press feedback, and `loops_paused` lifecycle control.
//!
//! Every transition honors [`reduce_motion()`](nsh_core::prelude::reduce_motion)
//! (collapsing durations to `0ms` and skipping tilt/displacement), while
//! explicit wait indicators can use [`spin_loop`] and [`loops_paused`].

use std::{cell::RefCell, collections::VecDeque, rc::Rc, time::Duration};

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

/// Subtle 2.5D button & list-row tilt angle in degrees (`±3.5°`).
pub const CONTROL_TILT_MAX_DEG: f32 = 3.5;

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

/// Standard WP7/WP8 press-tilt feedback (subtle inward 2.5D tilt + `0.97` depression
/// while pressed), honoring `idle` (disabled/loading) and `reduce_motion()`.
pub fn press_tilt(
    s: StyleRefinement,
    idle: impl Fn() -> bool + Copy + 'static,
) -> StyleRefinement {
    let tilt_rad = 2.0_f32.to_radians();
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
            Radians(-tilt_rad)
        }
    })
}

fn tilt_with_max(
    s: StyleRefinement,
    max_deg: f32,
    norm_offset: impl Fn() -> (f32, f32) + Copy + 'static,
    idle: impl Fn() -> bool + Copy + 'static,
) -> StyleRefinement {
    let max_rad = max_deg.to_radians();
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
    tilt_with_max(s, TILE_TILT_MAX_DEG, norm_offset, idle)
}

/// Pointer-aware subtle 2.5D Metro tilt for buttons and list rows (`rotate_x`/`rotate_y`
/// up to `±3.5°` + `0.97` press scale), honoring `idle` and `reduce_motion()`.
pub fn control_tilt(
    s: StyleRefinement,
    norm_offset: impl Fn() -> (f32, f32) + Copy + 'static,
    idle: impl Fn() -> bool + Copy + 'static,
) -> StyleRefinement {
    tilt_with_max(s, CONTROL_TILT_MAX_DEG, norm_offset, idle)
}

/// WP `Turnstile` page entrance calibrated to Microsoft `TurnstileForwardIn.xaml`
/// (`RotateY` `-80° -> 0°`, `350ms` [`wp_ease_out`], `Opacity` `0 -> 1`).
pub fn turnstile_in() -> MotionSpec {
    turnstile_forward_in()
}

/// WP `Turnstile` page exit calibrated to Microsoft `TurnstileForwardOut.xaml`
/// (`RotateY` `0° -> 50°`, `250ms` [`wp_ease_in`], `Opacity` `1 -> 0`).
pub fn turnstile_out() -> MotionSpec {
    turnstile_forward_out()
}

/// WP `Swivel` X-axis dialog/MessageBox entrance calibrated to Microsoft
/// `SwivelForwardIn.xaml` (`RotateX` `-45° -> 0°`, `350ms` [`wp_ease_out`]).
pub fn swivel_in() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(350.0).easing(wp_ease_out()))
        .values(MotionChannel::Opacity, [0.0, 1.0])
        .values(MotionChannel::RotateX, [-45.0, 0.0])
}

/// WP `Swivel` X-axis dialog/MessageBox exit calibrated to Microsoft
/// `SwivelBackwardOut.xaml` (`RotateX` `0° -> 45°`, `250ms` [`wp_ease_in`], `Opacity` `1 -> 0`).
pub fn swivel_out() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(tokens::DURATION_NORMAL).easing(wp_ease_in()))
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

// ---- Spring & Layout Primitives -------------------------------------------

/// Snappy critically damped Metro spring (`220ms` response) for interactive UI
/// state changes (switches, indicators, quick snap-backs).
pub fn wp_spring_snappy() -> Spring {
    Spring::new(220.0)
}

/// Gesture-release Metro spring (`235ms` response) inheriting pointer release
/// `velocity` (`pt/s`, clamped to `±3600 pt/s`).
pub fn wp_spring_gesture(velocity: f32) -> Spring {
    let clamped = if velocity.is_finite() {
        velocity.clamp(-3600.0, 3600.0)
    } else {
        0.0
    };
    Spring {
        velocity: Some(clamped),
        ..Spring::new(235.0)
    }
}

/// Layout transition spring (`260ms` response, `0.88` damping ratio) for tile
/// resize/reorder/folder expansion and Pivot header rotation.
pub fn wp_layout_spring() -> Spring {
    Spring::new(260.0).damping_ratio(0.88)
}

/// Configures the next commit's layout changes to animate with [`wp_layout_spring`],
/// skipping when `reduce_motion()` is active.
pub fn trigger_wp_layout_spring() {
    if !reduce_motion() {
        nsh_core::element::animate_layout(nsh_core::element::LayoutAnimation::all(
            nsh_core::element::LayoutTransition::spring(wp_layout_spring()),
        ));
    }
}

// ---- Velocity Tracking -----------------------------------------------------

const VELOCITY_MAX_SAMPLES: usize = 5;
const VELOCITY_RESET_GAP_MS: f64 = 80.0;
const VELOCITY_MIN_SPAN_MS: f64 = 4.0;

#[derive(Clone, Copy, Debug)]
struct VelocitySample {
    x: f32,
    y: f32,
    timestamp_ms: f64,
}

#[derive(Debug, Default)]
struct VelocityTrackerState {
    samples: VecDeque<VelocitySample>,
}

/// Rolling pointer velocity tracker (`pt/s`) for gesture release springs.
///
/// Retains up to 5 recent samples, automatically resetting if the pointer pauses
/// for more than `80ms` between samples. Internally reference-counted so clones
/// can be shared across press/move/end closures.
#[derive(Clone, Debug, Default)]
pub struct VelocityTracker {
    inner: Rc<RefCell<VelocityTrackerState>>,
}

impl VelocityTracker {
    /// Creates an empty [`VelocityTracker`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears all recorded pointer samples.
    pub fn reset(&self) {
        self.inner.borrow_mut().samples.clear();
    }

    /// Records a pointer position `(x, y)` in `pt` at `timestamp_ms`.
    ///
    /// - Non-finite inputs are ignored.
    /// - Gaps `> 80ms` since the previous sample reset prior history.
    /// - Duplicate timestamps (`dt == 0.0`) update the latest sample's coordinates;
    ///   out-of-order timestamps (`dt < 0.0`) are ignored.
    pub fn push(&self, x: f32, y: f32, timestamp_ms: f64) {
        if !x.is_finite() || !y.is_finite() || !timestamp_ms.is_finite() {
            return;
        }
        let mut state = self.inner.borrow_mut();
        if let Some(last) = state.samples.back_mut() {
            let dt = timestamp_ms - last.timestamp_ms;
            if dt > VELOCITY_RESET_GAP_MS {
                state.samples.clear();
            } else if dt < 0.0 {
                return;
            } else if dt == 0.0 {
                last.x = x;
                last.y = y;
                return;
            }
        }
        if state.samples.len() >= VELOCITY_MAX_SAMPLES {
            state.samples.pop_front();
        }
        state.samples.push_back(VelocitySample { x, y, timestamp_ms });
    }

    /// Returns the estimated pointer velocity `(vx, vy)` in `pt/s`, or `(0.0, 0.0)`
    /// if fewer than 2 samples exist or the recorded span is `< 4.0ms`.
    pub fn velocity(&self) -> (f32, f32) {
        let state = self.inner.borrow();
        let (Some(first), Some(last)) = (state.samples.front(), state.samples.back()) else {
            return (0.0, 0.0);
        };
        if state.samples.len() < 2 {
            return (0.0, 0.0);
        }
        let dt_ms = last.timestamp_ms - first.timestamp_ms;
        if !dt_ms.is_finite() || dt_ms < VELOCITY_MIN_SPAN_MS {
            return (0.0, 0.0);
        }
        let dt_s = (dt_ms / 1000.0) as f32;
        if !dt_s.is_finite() || dt_s <= 0.0 {
            return (0.0, 0.0);
        }
        let vx = (last.x - first.x) / dt_s;
        let vy = (last.y - first.y) / dt_s;
        (
            if vx.is_finite() { vx } else { 0.0 },
            if vy.is_finite() { vy } else { 0.0 },
        )
    }
}

// ---- Overlay / Sheet Presence Lifecycle ------------------------------------

/// Mount/exit presence driver for Metro overlays, dialogs, sheets, and pickers.
///
/// Keeps the subtree [`mounted`](Self::mounted) during both its open state and
/// exit transition (`progress` animating `0 -> 1` with [`wp_ease_out`] on enter
/// and `1 -> 0` with [`wp_ease_in`] on exit), while marking [`closing`](Self::closing)
/// so [`pointer_events`](Self::pointer_events) yields [`PointerEvents::None`]
/// while dismissing. Re-opening mid-exit smoothly reverses from the current
/// [`progress`](Self::progress).
#[derive(Clone, Copy)]
pub struct WpPresence {
    /// Whether the animated layer should currently be mounted in the tree.
    pub mounted: Signal<bool>,
    /// Whether the layer is currently playing its exit transition (non-interactive).
    pub closing: Signal<bool>,
    /// Normalized visibility progress (`0.0` hidden .. `1.0` visible).
    pub progress: AnimatedValue,
    generation: Stored<u64>,
    enter_ms: f32,
    exit_ms: f32,
}

impl WpPresence {
    /// Creates a [`WpPresence`] following `open` with custom `enter_ms` and `exit_ms`
    /// durations. Honors `reduce_motion()`.
    pub fn new(open: impl Fn() -> bool + 'static, enter_ms: f32, exit_ms: f32) -> Self {
        let presence = Self {
            mounted: signal(false),
            closing: signal(false),
            progress: animated_value(0.0),
            generation: stored(0),
            enter_ms: enter_ms.max(0.0),
            exit_ms: exit_ms.max(0.0),
        };
        let open = computed(open);
        effect(move || {
            let open = open.get();
            untracked(|| presence.follow(open));
        });
        presence
    }

    /// Creates a [`WpPresence`] with standard Metro overlay timings
    /// ([`DURATION_NORMAL`](tokens::DURATION_NORMAL) enter,
    /// [`DURATION_FAST`](tokens::DURATION_FAST) exit).
    pub fn with_default(open: impl Fn() -> bool + 'static) -> Self {
        Self::new(open, tokens::DURATION_NORMAL, tokens::DURATION_FAST)
    }

    /// Returns [`PointerEvents::None`] while exiting so dismissing overlays never
    /// intercept taps, and [`PointerEvents::Auto`] otherwise.
    pub fn pointer_events(self) -> PointerEvents {
        if self.closing.get() {
            PointerEvents::None
        } else {
            PointerEvents::Auto
        }
    }

    fn follow(self, open: bool) {
        let reduce = reduce_motion();
        if open {
            let mounted = self.mounted.get_untracked();
            let closing = self.closing.get_untracked();
            if mounted && !closing {
                return;
            }
            self.next_change();
            let animate = !reduce && self.enter_ms > 0.0;
            if closing {
                self.closing.set(false);
            } else {
                self.progress.set(if animate { 0.0 } else { 1.0 });
                self.mounted.set(true);
            }
            if animate {
                let _ = self.progress.timing(1.0, self.enter_ms, wp_ease_out());
            } else {
                self.progress.set(1.0);
            }
        } else if self.mounted.get_untracked() && !self.closing.get_untracked() {
            let generation = self.next_change();
            let animate = !reduce && self.exit_ms > 0.0;
            if !animate {
                self.progress.set(0.0);
                self.mounted.set(false);
                return;
            }
            self.closing.set(true);
            let finish = move || {
                if self.generation.get() == generation && self.closing.get_untracked() {
                    self.closing.set(false);
                    self.mounted.set(false);
                }
            };
            let end = self.progress.timing(0.0, self.exit_ms, wp_ease_in());
            spawn(async move {
                if end.await {
                    finish();
                }
            });
            set_timeout(
                Duration::from_millis((self.exit_ms.max(0.0) as u64).saturating_add(24)),
                finish,
            );
        }
    }

    fn next_change(self) -> u64 {
        let next = self.generation.get().wrapping_add(1);
        self.generation.replace(next);
        next
    }
}

// ---- 3D Perspective & Bidirectional Turnstile ------------------------------

/// Applies a `1000pt` 3D perspective stage to `el` for `Turnstile` and `Swivel`
/// children.
pub fn wp_perspective_stage<E: Styled>(el: E) -> E {
    el.perspective(px(1000.0))
}

/// Forward `Turnstile` entrance calibrated to Microsoft `TurnstileForwardIn.xaml`
/// & `TurnstileFeatherEffect.cs` (`Opacity` `0 -> 1`, `RotateY` `-80° -> 0°`, `350ms` [`wp_ease_out`]).
pub fn turnstile_forward_in() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(350.0).easing(wp_ease_out()))
        .values(MotionChannel::Opacity, [0.0, 1.0])
        .values(MotionChannel::RotateY, [-80.0, 0.0])
}

/// Forward `Turnstile` exit calibrated to Microsoft `TurnstileForwardOut.xaml`
/// & `TurnstileFeatherEffect.cs` (`Opacity` `1 -> 0`, `RotateY` `0° -> 50°`, `250ms` [`wp_ease_in`]).
pub fn turnstile_forward_out() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(250.0).easing(wp_ease_in()))
        .values(MotionChannel::Opacity, [1.0, 0.0])
        .values(MotionChannel::RotateY, [0.0, 50.0])
}

/// Back `Turnstile` entrance calibrated to Microsoft `TurnstileBackwardIn.xaml`
/// & `TurnstileFeatherEffect.cs` (`Opacity` `0 -> 1`, `RotateY` `50° -> 0°`, `350ms` [`wp_ease_out`]).
pub fn turnstile_back_in() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(350.0).easing(wp_ease_out()))
        .values(MotionChannel::Opacity, [0.0, 1.0])
        .values(MotionChannel::RotateY, [50.0, 0.0])
}

/// Back `Turnstile` exit calibrated to Microsoft `TurnstileBackwardOut.xaml`
/// & `TurnstileFeatherEffect.cs` (`Opacity` `1 -> 0`, `RotateY` `0° -> -80°`, `250ms` [`wp_ease_in`]).
pub fn turnstile_back_out() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(250.0).easing(wp_ease_in()))
        .values(MotionChannel::Opacity, [1.0, 0.0])
        .values(MotionChannel::RotateY, [0.0, -80.0])
}

/// WPToolkit `RollTransition` Z-axis planar spin entrance (`Roll.xaml`, `-90° -> 0°`, `350ms`).
pub fn roll_in() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(350.0).easing(wp_ease_out()))
        .values(MotionChannel::Opacity, [0.0, 1.0])
        .values(MotionChannel::Rotate, [-90.0, 0.0])
}

/// WPToolkit `RotateTransition` `90°` planar rotation entrance
/// (`RotateIn90Clockwise.xaml` / `RotateIn90CounterClockwise.xaml`, `350ms`).
pub fn rotate_in(clockwise: bool) -> MotionSpec {
    let from = if clockwise { -90.0 } else { 90.0 };
    MotionSpec::new(KeyframeTiming::new(350.0).easing(wp_ease_out()))
        .values(MotionChannel::Opacity, [0.0, 1.0])
        .values(MotionChannel::Rotate, [from, 0.0])
}

/// WP8.1 / WinRT escalator-style Flyout and MenuFlyout entrance: crisp vertical
/// slide (`±32pt -> 0pt`) paired with fast opacity fade-in (`180ms` [`wp_ease_out`]).
pub fn escalator_in(from_bottom: bool) -> MotionSpec {
    let from_y = if from_bottom { 32.0 } else { -32.0 };
    MotionSpec::new(KeyframeTiming::new(180.0).easing(wp_ease_out()))
        .values(MotionChannel::Opacity, [0.0, 1.0])
        .values(MotionChannel::TranslateY, [from_y, 0.0])
}

/// WP8.1 / WinRT escalator-style Flyout and MenuFlyout exit: crisp vertical
/// slide (`0pt -> ±24pt`) paired with fast opacity fade-out (`140ms` [`wp_ease_in`]).
pub fn escalator_out(to_bottom: bool) -> MotionSpec {
    let to_y = if to_bottom { 24.0 } else { -24.0 };
    MotionSpec::new(KeyframeTiming::new(tokens::DURATION_FAST).easing(wp_ease_in()))
        .values(MotionChannel::Opacity, [1.0, 0.0])
        .values(MotionChannel::TranslateY, [0.0, to_y])
}

/// WinRT `PopupThemeTransition` entrance for ContentDialog and Flyout surfaces:
/// subtle scale-in (`0.94 -> 1.0`) and opacity fade-in (`180ms` [`wp_ease_out`]).
pub fn popup_in() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(180.0).easing(wp_ease_out()))
        .values(MotionChannel::Opacity, [0.0, 1.0])
        .values(MotionChannel::Scale, [0.94, 1.0])
}

/// WinRT `PopupThemeTransition` exit for ContentDialog and Flyout surfaces:
/// subtle scale-out (`1.0 -> 0.94`) and opacity fade-out (`140ms` [`wp_ease_in`]).
pub fn popup_out() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(tokens::DURATION_FAST).easing(wp_ease_in()))
        .values(MotionChannel::Opacity, [1.0, 0.0])
        .values(MotionChannel::Scale, [1.0, 0.94])
}

/// Windows Phone SplashScreen exit transition: gentle zoom-out scale (`1.0 -> 1.08`)
/// paired with smooth opacity fade-out (`250ms` [`wp_ease_in`]).
pub fn splash_out() -> MotionSpec {
    MotionSpec::new(KeyframeTiming::new(tokens::DURATION_NORMAL).easing(wp_ease_in()))
        .values(MotionChannel::Opacity, [1.0, 0.0])
        .values(MotionChannel::Scale, [1.0, 1.08])
}

// ---- Tile Pointer Geometry -------------------------------------------------

/// Converts local pointer coordinates `(x, y)` inside a box of size `(w, h)` into
/// normalized center-relative coordinates in `(-1.0..=1.0, -1.0..=1.0)` for
/// [`tile_tilt`]. Returns `(0.0, 0.0)` when dimensions are non-positive or any
/// input is non-finite.
pub fn norm_from_point(x: f32, y: f32, w: f32, h: f32) -> (f32, f32) {
    if !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0 || !x.is_finite() || !y.is_finite() {
        return (0.0, 0.0);
    }
    let half_w = w * 0.5;
    let half_h = h * 0.5;
    (
        ((x - half_w) / half_w).clamp(-1.0, 1.0),
        ((y - half_h) / half_h).clamp(-1.0, 1.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[test]
    fn spring_primitives_match_metro_physics() {
        let snappy = wp_spring_snappy();
        assert_eq!(snappy, Spring::new(220.0));
        assert!(snappy.velocity.is_none());

        let layout = wp_layout_spring();
        assert_eq!(layout, Spring::new(260.0).damping_ratio(0.88));

        let g_pos = wp_spring_gesture(5000.0);
        assert_eq!(g_pos.velocity, Some(3600.0));
        let g_neg = wp_spring_gesture(-5000.0);
        assert_eq!(g_neg.velocity, Some(-3600.0));
        let g_mid = wp_spring_gesture(-420.5);
        assert_eq!(g_mid.velocity, Some(-420.5));
        let g_nan = wp_spring_gesture(f32::NAN);
        assert_eq!(g_nan.velocity, Some(0.0));
    }

    #[test]
    fn velocity_tracker_computes_pt_per_sec_and_handles_edge_cases() {
        let tracker = VelocityTracker::new();
        assert_eq!(tracker.velocity(), (0.0, 0.0));

        // Single sample -> zero velocity
        tracker.push(10.0, 20.0, 100.0);
        assert_eq!(tracker.velocity(), (0.0, 0.0));

        // Span < 4ms -> zero velocity
        tracker.push(20.0, 30.0, 103.5);
        assert_eq!(tracker.velocity(), (0.0, 0.0));

        // Span >= 4ms -> exact pt/s from oldest to newest
        tracker.reset();
        tracker.push(0.0, 10.0, 0.0);
        tracker.push(25.0, -5.0, 25.0);
        tracker.push(50.0, -20.0, 50.0);
        let (vx, vy) = tracker.velocity();
        assert!((vx - 1000.0).abs() < 1e-3, "vx={vx}");
        assert!((vy - (-600.0)).abs() < 1e-3, "vy={vy}");

        // Retains at most 5 samples
        tracker.reset();
        for i in 0..8 {
            tracker.push(i as f32 * 10.0, 0.0, i as f64 * 10.0);
        }
        // Last 5 samples: t=30..70 (40ms), x=30..70 (40pt) -> 1000 pt/s
        let (vx, vy) = tracker.velocity();
        assert!((vx - 1000.0).abs() < 1e-3, "vx={vx}");
        assert!((vy - 0.0).abs() < 1e-3, "vy={vy}");

        // Pause > 80ms resets history
        tracker.push(100.0, 0.0, 200.0);
        assert_eq!(tracker.velocity(), (0.0, 0.0));

        // Duplicate timestamp updates last sample; decreasing timestamp is ignored
        tracker.push(120.0, 40.0, 200.0);
        tracker.push(999.0, 999.0, 190.0);
        tracker.push(140.0, 80.0, 220.0);
        let (vx, vy) = tracker.velocity();
        assert!((vx - 1000.0).abs() < 1e-3, "vx={vx}");
        assert!((vy - 2000.0).abs() < 1e-3, "vy={vy}");

        // Clone shares state
        let cloned = tracker.clone();
        cloned.reset();
        assert_eq!(tracker.velocity(), (0.0, 0.0));
    }

    #[test]
    fn norm_from_point_normalizes_and_clamps() {
        assert_eq!(norm_from_point(50.0, 50.0, 100.0, 100.0), (0.0, 0.0));
        assert_eq!(norm_from_point(0.0, 0.0, 100.0, 100.0), (-1.0, -1.0));
        assert_eq!(norm_from_point(100.0, 100.0, 100.0, 100.0), (1.0, 1.0));
        assert_eq!(norm_from_point(200.0, -40.0, 100.0, 80.0), (1.0, -1.0));
        assert_eq!(norm_from_point(10.0, 10.0, 0.0, 100.0), (0.0, 0.0));
        assert_eq!(norm_from_point(10.0, 10.0, 100.0, -5.0), (0.0, 0.0));
        assert_eq!(norm_from_point(f32::NAN, 10.0, 100.0, 100.0), (0.0, 0.0));
        assert_eq!(norm_from_point(10.0, f32::INFINITY, 100.0, 100.0), (0.0, 0.0));
    }

    #[test]
    fn bidirectional_turnstile_specs_have_expected_channels_and_durations() {
        let f_in = turnstile_forward_in();
        let f_out = turnstile_forward_out();
        let b_in = turnstile_back_in();
        let b_out = turnstile_back_out();

        assert_eq!(f_in.timing.duration_ms, 350.0);
        assert_eq!(f_out.timing.duration_ms, 250.0);
        assert_eq!(b_in.timing.duration_ms, 350.0);
        assert_eq!(b_out.timing.duration_ms, 250.0);

        assert_eq!(escalator_in(true).timing.duration_ms, 180.0);
        assert_eq!(escalator_in(false).timing.duration_ms, 180.0);
        assert_eq!(escalator_out(true).timing.duration_ms, tokens::DURATION_FAST);
        assert_eq!(escalator_out(false).timing.duration_ms, tokens::DURATION_FAST);
        assert_eq!(popup_in().timing.duration_ms, 180.0);
        assert_eq!(popup_out().timing.duration_ms, tokens::DURATION_FAST);
        assert_eq!(splash_out().timing.duration_ms, tokens::DURATION_NORMAL);

        // Ensure perspective stage compiles and applies cleanly to elements.
        let _staged = wp_perspective_stage(view());
    }

    #[component]
    fn PresenceHarness() -> impl IntoElement {
        crate::init();
        let open = signal(false);
        let presence = WpPresence::new(move || open.get(), 160.0, 120.0);
        let default_presence = WpPresence::with_default(move || open.get());
        view()
            .size_full()
            .child(
                view().child(text(move || {
                    format!(
                        "mounted={} closing={} pe={:?} def_mounted={}",
                        presence.mounted.get(),
                        presence.closing.get(),
                        presence.pointer_events(),
                        default_presence.mounted.get(),
                    )
                })),
            )
            .child(crate::button("OpenPresence").on_press(move || {
                trigger_wp_layout_spring();
                open.set(true);
            }))
            .child(crate::button("ClosePresence").on_press(move || {
                trigger_wp_layout_spring();
                open.set(false);
            }))
    }

    fn start_presence_app(reduce: bool) -> Headless {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(400.0), px(300.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<PresenceHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        config.environment.reduce_motion = reduce;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();
        app
    }

    #[test]
    fn wp_presence_lifecycle_enter_exit_and_reopen_interrupt() {
        let mut app = start_presence_app(false);
        app.wait_for("text:mounted=false closing=false pe=Auto def_mounted=false")
            .unwrap();

        // Open: mounts immediately, closing stays false, animates to 1.0 over 160ms.
        app.press("role:button[OpenPresence]").unwrap();
        app.wait_for("text:mounted=true closing=false pe=Auto def_mounted=true")
            .unwrap();
        app.run_for(Duration::from_millis(200)).unwrap();
        app.wait_for("text:mounted=true closing=false pe=Auto def_mounted=true")
            .unwrap();

        // Close: enters closing state (pointer_events = None), remains mounted during exit.
        app.press("role:button[ClosePresence]").unwrap();
        app.wait_for("text:mounted=true closing=true pe=None def_mounted=true")
            .unwrap();

        // Interrupt mid-exit (after 40ms of 120ms): re-opens cleanly without unmounting.
        app.run_for(Duration::from_millis(40)).unwrap();
        app.press("role:button[OpenPresence]").unwrap();
        app.wait_for("text:mounted=true closing=false pe=Auto def_mounted=true")
            .unwrap();

        // Wait past original exit timeout to prove stale generation timer does not unmount.
        app.run_for(Duration::from_millis(200)).unwrap();
        app.wait_for("text:mounted=true closing=false pe=Auto def_mounted=true")
            .unwrap();

        // Now close to completion -> unmounts after exit_ms (default 140ms exits first, then 120ms).
        app.press("role:button[ClosePresence]").unwrap();
        app.wait_for("text:mounted=true closing=true pe=None def_mounted=true")
            .unwrap();
        app.run_for(Duration::from_millis(200)).unwrap();
        app.wait_for("text:mounted=false closing=false pe=Auto def_mounted=false")
            .unwrap();
    }

    #[test]
    fn wp_presence_reduce_motion_toggles_immediately() {
        let mut app = start_presence_app(true);
        app.wait_for("text:mounted=false closing=false pe=Auto def_mounted=false")
            .unwrap();

        app.press("role:button[OpenPresence]").unwrap();
        app.wait_for("text:mounted=true closing=false pe=Auto def_mounted=true")
            .unwrap();

        app.press("role:button[ClosePresence]").unwrap();
        app.wait_for("text:mounted=false closing=false pe=Auto def_mounted=false")
            .unwrap();
    }
}
