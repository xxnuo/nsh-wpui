//! Windows Phone (Metro UI) feedback controls: [`Progress`],
//! [`PerformanceProgressBar`], [`ProgressRing`] ([`Spinner`]), [`Skeleton`],
//! [`Shimmer`], [`Alert`], [`AlertTitle`], [`AlertDescription`],
//! [`AlertAction`], and [`ErrorBar`].
//!
//! All indicators honor [`loops_paused()`] and [`reduce_motion()`], use sharp
//! `0px` Metro geometry (aside from circular orbital [`ProgressRing`] dots), and
//! resolve colors reactively through [`ThemeScope`](crate::ThemeScope).

use nsh_base::progress as base_progress;
use nsh_core::{LiveRegion, element::IntoProp, geometry::Bounds, prelude::*};

use crate::foundation::icons::{IconName, icon};
use crate::foundation::motion::{duration_fast, loops_paused, press_tilt, wp_ease_in, wp_ease_out};
use crate::foundation::typography::{FONT_BODY, FONT_DISPLAY};
use crate::theme::WpThemeHandle;
use crate::tokens;

// ---------------------------------------------------------------------------
// Public Enums & Shared Helpers
// ---------------------------------------------------------------------------

/// Operational state for Windows Phone progress indicators (`Progress`,
/// `PerformanceProgressBar`, `ProgressRing`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ProgressState {
    /// Normal active progress rendered with `PhoneAccentBrush`.
    #[default]
    Normal,
    /// Paused progress (`win-paused`) rendered in `warning` brush.
    Paused,
    /// Errored progress (`win-error`) rendered in `danger` brush.
    Error,
}

impl ProgressState {
    fn color(self, t: WpThemeHandle) -> AdaptiveColor {
        match self {
            Self::Normal => t.accent(),
            Self::Paused => t.warning(),
            Self::Error => t.danger(),
        }
    }
}

/// Surface tone variant for [`Skeleton`] and [`Shimmer`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SkeletonVariant {
    /// Recessed `inset` loading block (default).
    #[default]
    Inset,
    /// Elevated `surface` loading block.
    Surface,
}

/// Semantic severity variant for [`Alert`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AlertVariant {
    /// `PhoneAccentBrush` `3px` leading stripe.
    #[default]
    Default,
    /// Informational `info` `3px` stripe.
    Info,
    /// Success `success` `3px` stripe.
    Success,
    /// Warning `warning` `3px` stripe.
    Warning,
    /// Error / destructive `danger` `3px` stripe.
    Danger,
}

impl AlertVariant {
    fn stripe(self, t: WpThemeHandle) -> AdaptiveColor {
        match self {
            Self::Default => t.accent(),
            Self::Info => t.info(),
            Self::Success => t.success(),
            Self::Warning => t.warning(),
            Self::Danger => t.danger(),
        }
    }

    fn default_icon(self) -> IconName {
        match self {
            Self::Default | Self::Info => IconName::Info,
            Self::Success => IconName::Check,
            Self::Warning => IconName::Warning,
            Self::Danger => IconName::Alert,
        }
    }
}

/// Severity tone for [`ErrorBar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ErrorBarTone {
    /// Critical / error banner (`danger` fill, default).
    #[default]
    Error,
    /// Warning banner (`warning` fill).
    Warning,
    /// Informational accent banner (`accent` fill).
    Info,
    /// Success confirmation banner (`success` fill).
    Success,
}

impl ErrorBarTone {
    fn bg(self, t: WpThemeHandle) -> AdaptiveColor {
        match self {
            Self::Error => t.danger(),
            Self::Warning => t.warning(),
            Self::Info => t.accent(),
            Self::Success => t.success(),
        }
    }
}

#[derive(Clone, Copy)]
struct AlertContext {
    variant: Prop<AlertVariant>,
}

fn contrast_for(bg: AdaptiveColor) -> AdaptiveColor {
    AdaptiveColor::new(
        crate::theme::on_accent_for(bg.light),
        crate::theme::on_accent_for(bg.dark),
    )
}

mod components {
    use super::*;

    /// Props of [`Progress`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct ProgressProps {
        /// Current completion percentage from `0.0` to `100.0`.
        #[prop(default)]
        pub value: Prop<f32>,
        /// Visual progress state (`normal`, `paused`, `error`).
        #[prop(default)]
        pub state: Prop<ProgressState>,
        /// Bar track thickness in points (`6.0` by default).
        #[prop(default = 6.0)]
        pub height: Prop<f32>,
        /// Accessible name describing the operation in progress.
        #[prop(default)]
        pub accessibility_label: Prop<Option<SharedString>>,
        /// Optional label or percentage text rendered below the bar.
        pub children: Prop<Children>,
    }

    /// Determinate Windows Phone progress bar with sharp `0px` `inset` track and
    /// `PhoneAccentBrush` indicator fill (`paused` / `error` states supported).
    #[component]
    pub fn Progress(props: ProgressProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let state = props.state;
        let height = props.height;

        base_progress()
            .value(props.value)
            .accessibility_label(props.accessibility_label)
            .flex_col()
            .w_full()
            .gap(px(tokens::SPACE_1))
            .track_style(move |s| {
                s.w_full()
                    .h(move || px(height.get().max(2.0)))
                    .rounded(px(tokens::RADIUS))
                    .bg(move || t.inset())
                    .overflow_hidden()
            })
            .indicator_style(move |s| {
                s.h_full()
                    .rounded(px(tokens::RADIUS))
                    .bg(move || state.get().color(t))
                    .transition()
                    .duration(duration_fast)
            })
            .child(props.children)
    }

    const PERF_BAR_H: f32 = 4.0;
    const PERF_DOT_SIZE: f32 = 4.0;

    /// Props of [`PerformanceProgressBar`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct PerformanceProgressBarProps {
        /// Whether the indeterminate 5-dot animation is running (`true` by default).
        #[prop(default = true)]
        pub active: Prop<bool>,
        /// Optional alias for `active` (`Some(false)` cleanly collapses the bar to idle `0px` height).
        pub loading: Prop<Option<bool>>,
        /// Visual state (`normal`, `paused`, `error`).
        #[prop(default)]
        pub state: Prop<ProgressState>,
        /// Accessible label read by screen readers (defaults to `"Loading"`).
        #[prop(default)]
        pub accessibility_label: Prop<Option<SharedString>>,
    }

    /// Authentic Windows Phone 5-dot `PerformanceProgressBar` (`4px` height,
    /// five `4x4` accent squares following WPToolkit `4.4s` / `200ms`-staggered
    /// glide keyframes) honoring [`loops_paused()`], `reduce_motion()`, and
    /// clean `0px` collapse when `loading` / `active` is `false`.
    #[component]
    pub fn PerformanceProgressBar(
        props: PerformanceProgressBarProps,
        _cx: Scope<NoEvent>,
    ) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let active = props.active;
        let loading = props.loading;
        let state = props.state;
        let width = signal(0.0_f32);

        let is_loading = computed(move || loading.get().unwrap_or_else(|| active.get()));

        let running = computed(move || {
            is_loading.get()
                && state.get() == ProgressState::Normal
                && !loops_paused()
                && !reduce_motion()
                && width.get() > 0.0
        });

        let dots: [(AnimatedValue, AnimatedValue); 5] =
            std::array::from_fn(|_| (animated_value(-PERF_DOT_SIZE), animated_value(0.0)));

        effect(move || {
            let w = width.get();
            let shown = is_loading.get();
            if !running.get() {
                for (i, (x, op)) in dots.iter().enumerate() {
                    x.stop();
                    op.stop();
                    if shown && w > 0.0 {
                        let center = w * 0.5 + (i as f32 - 2.0) * 12.0 - PERF_DOT_SIZE * 0.5;
                        x.set(center);
                        op.set(1.0);
                    } else {
                        x.set(-PERF_DOT_SIZE);
                        op.set(0.0);
                    }
                }
                return;
            }
            let anims: Vec<Animation> = dots
                .iter()
                .enumerate()
                .flat_map(|(i, (x, op))| {
                    let delay = i as f32 * 200.0;
                    let timing = KeyframeTiming::new(4400.0).delay(delay).infinite();
                    let x_anim = Animation::keyframes(
                        x,
                        [
                            Keyframe::at(0.0, -PERF_DOT_SIZE).ease(wp_ease_out()),
                            Keyframe::at(0.114, w * 0.331).ease(Easing::Linear),
                            Keyframe::at(0.455, w * 0.661).ease(wp_ease_in()),
                            Keyframe::at(0.568, w + PERF_DOT_SIZE),
                            Keyframe::at(1.0, w + PERF_DOT_SIZE),
                        ],
                        timing.clone(),
                    );
                    let op_anim = Animation::keyframes(
                        op,
                        [
                            Keyframe::at(0.0, 1.0),
                            Keyframe::at(0.56, 1.0),
                            Keyframe::at(0.57, 0.0),
                            Keyframe::at(1.0, 0.0),
                        ],
                        timing,
                    );
                    [x_anim, op_anim]
                })
                .collect();
            let _ = Animation::parallel(anims).start();
        });

        view()
            .accessible(true)
            .role(AccessibilityRole::Progressbar)
            .label(move || {
                props
                    .accessibility_label
                    .get()
                    .unwrap_or_else(|| crate::wp_text("loading"))
            })
            .accessibility_state(move || AccessibilityState {
                busy: is_loading.get(),
                ..AccessibilityState::default()
            })
            .relative()
            .w_full()
            .h(move || {
                if is_loading.get() {
                    px(PERF_BAR_H)
                } else {
                    px(0.0)
                }
            })
            .opacity(move || if is_loading.get() { 1.0_f32 } else { 0.0_f32 })
            .overflow_hidden()
            .on_layout(move |b: &Bounds<Points>| {
                let w = b.size.width.0;
                if w.is_finite() && (w - width.get_untracked()).abs() > 0.5 {
                    width.set(w);
                }
            })
            .children(dots.into_iter().map(move |(x, op)| {
                view()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .size(px(PERF_DOT_SIZE))
                    .rounded(px(tokens::RADIUS))
                    .bg(move || state.get().color(t))
                    .bind_translate_x(&x)
                    .bind_opacity(&op)
                    .accessibility_elements_hidden(true)
                    .into_element()
            }))
    }

    /// Props of [`ProgressRing`] (and Rust alias [`Spinner`]).
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct ProgressRingProps {
        /// Whether the orbital ring animation is active (`true` by default).
        #[prop(default = true)]
        pub active: Prop<bool>,
        /// Diameter of the ring in points (`36.0` by default).
        #[prop(default = 36.0)]
        pub size: Prop<f32>,
        /// Visual state (`normal`, `paused`, `error`).
        #[prop(default)]
        pub state: Prop<ProgressState>,
        /// Accessible name read by screen readers (defaults to `"Loading"`).
        #[prop(default)]
        pub accessibility_label: Prop<Option<SharedString>>,
    }

    /// Metro 5-dot orbital [`ProgressRing`] (Rust alias [`Spinner`]) honoring
    /// [`loops_paused()`] and `reduce_motion()`.
    #[component]
    pub fn ProgressRing(props: ProgressRingProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let active = props.active;
        let size = props.size;
        let state = props.state;

        let running = computed(move || {
            active.get()
                && state.get() == ProgressState::Normal
                && !loops_paused()
                && !reduce_motion()
        });

        let dots: [(AnimatedValue, AnimatedValue); 5] =
            std::array::from_fn(|i| (animated_value(225.0 + i as f32 * 24.0), animated_value(1.0)));

        effect(move || {
            if !running.get() {
                for (i, (angle, op)) in dots.iter().enumerate() {
                    angle.stop();
                    op.stop();
                    angle.set(225.0 + i as f32 * 28.0);
                    op.set(if active.get() { 1.0 } else { 0.0 });
                }
                return;
            }
            let anims: Vec<Animation> = dots
                .iter()
                .enumerate()
                .flat_map(|(i, (angle, op))| {
                    let delay = i as f32 * 160.0;
                    let timing = KeyframeTiming::new(3200.0).delay(delay).infinite();
                    let rot = Animation::keyframes(
                        angle,
                        [
                            Keyframe::at(0.0, 225.0).ease(wp_ease_out()),
                            Keyframe::at(0.10, 345.0).ease(Easing::Linear),
                            Keyframe::at(0.35, 465.0).ease(wp_ease_out()),
                            Keyframe::at(0.65, 690.0).ease(Easing::Linear),
                            Keyframe::at(0.76, 945.0),
                            Keyframe::at(1.0, 945.0),
                        ],
                        timing.clone(),
                    );
                    let vis = Animation::keyframes(
                        op,
                        [
                            Keyframe::at(0.0, 1.0),
                            Keyframe::at(0.74, 1.0),
                            Keyframe::at(0.77, 0.0),
                            Keyframe::at(1.0, 0.0),
                        ],
                        timing,
                    );
                    [rot, vis]
                })
                .collect();
            let _ = Animation::parallel(anims).start();
        });

        let ring_size = move || size.get().max(16.0);
        let dot_size = move || (ring_size() * 0.16).round().clamp(4.0, 8.0);
        let arm_inset = move || (dot_size() * 0.5).round().max(2.0);

        view()
            .accessible(true)
            .role(AccessibilityRole::Progressbar)
            .label(move || {
                props
                    .accessibility_label
                    .get()
                    .unwrap_or_else(|| crate::wp_text("loading"))
            })
            .accessibility_state(move || AccessibilityState {
                busy: active.get(),
                ..AccessibilityState::default()
            })
            .relative()
            .flex_shrink_0()
            .w(move || px(ring_size()))
            .h(move || px(ring_size()))
            .children(dots.into_iter().map(move |(angle, op)| {
                view()
                    .absolute()
                    .inset_0()
                    .flex_col()
                    .items_center()
                    .justify_start()
                    .p(move || px(arm_inset()))
                    .bind_rotate(&angle)
                    .bind_opacity(&op)
                    .accessibility_elements_hidden(true)
                    .child(
                        view()
                            .flex_shrink_0()
                            .w(move || px(dot_size()))
                            .h(move || px(dot_size()))
                            .rounded_full()
                            .bg(move || state.get().color(t)),
                    )
                    .into_element()
            }))
    }

    /// Props of [`Skeleton`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct SkeletonProps {
        /// Surface tone (`inset` or `surface`).
        #[prop(default)]
        pub variant: Prop<SkeletonVariant>,
        /// Renders a circular placeholder when `true`; sharp `0px` Metro block by default.
        #[prop(default)]
        pub circle: Prop<bool>,
        /// Pulses opacity when `true` and motion is allowed (`true` by default).
        #[prop(default = true)]
        pub animate: Prop<bool>,
        /// Optional nested placeholders.
        pub children: Prop<Children>,
    }

    /// Flat `0px` Metro loading placeholder block in `surface` or `inset` tone,
    /// honoring [`loops_paused()`] and `reduce_motion()`.
    #[component]
    pub fn Skeleton(props: SkeletonProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let variant = props.variant;
        let circle = props.circle;
        let animate = props.animate;

        let pulse = animated_value(1.0);
        let runs = computed(move || animate.get() && !loops_paused() && !reduce_motion());

        effect(move || {
            if runs.get() {
                let _ = pulse.keyframes(
                    [
                        Keyframe::at(0.0, 1.0),
                        Keyframe::at(0.5, 0.45),
                        Keyframe::at(1.0, 1.0),
                    ],
                    KeyframeTiming::new(1500.0)
                        .easing(Easing::Bezier(0.4, 0.0, 0.6, 1.0))
                        .infinite(),
                );
            } else {
                pulse.stop();
                pulse.set(1.0);
            }
        });

        view()
            .accessibility_elements_hidden(true)
            .pointer_events(PointerEvents::None)
            .style_when(move || !circle.get(), |s| s.rounded(px(tokens::RADIUS)))
            .style_when(move || circle.get(), |s| s.rounded_full())
            .bg(move || match variant.get() {
                SkeletonVariant::Inset => t.inset(),
                SkeletonVariant::Surface => t.surface(),
            })
            .bind_opacity(&pulse)
            .child(props.children)
    }

    /// Props of [`Shimmer`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct ShimmerProps {
        /// Optional status text rendered with a sweeping highlight (`"Loading..."`).
        #[prop(default)]
        pub text: Prop<Option<SharedString>>,
        /// Surface tone (`inset` or `surface`) when used as a flat loading block.
        #[prop(default)]
        pub variant: Prop<SkeletonVariant>,
        /// Enables sweeping shimmer motion (`true` by default).
        #[prop(default = true)]
        pub animate: Prop<bool>,
        /// Optional children inside the shimmer block.
        pub children: Prop<Children>,
    }

    /// Flat `0px` Metro shimmer block (or sweeping text shimmer when `text` is set),
    /// honoring [`loops_paused()`] and `reduce_motion()`.
    #[component]
    pub fn Shimmer(props: ShimmerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let label = props.text;
        let variant = props.variant;
        let animate = props.animate;
        let width = signal(0.0_f32);

        let sweep = animated_value(-80.0);
        let runs = computed(move || {
            animate.get() && !loops_paused() && !reduce_motion() && width.get() > 0.0
        });

        effect(move || {
            let w = width.get();
            if runs.get() {
                let _ = sweep.keyframes(
                    [Keyframe::at(0.0, -96.0), Keyframe::at(1.0, w + 96.0)],
                    KeyframeTiming::new(1600.0).easing(Easing::Linear).infinite(),
                );
            } else {
                sweep.stop();
            }
        });

        view()
            .relative()
            .overflow_hidden()
            .rounded(px(tokens::RADIUS))
            .bg(move || match variant.get() {
                SkeletonVariant::Inset => t.inset(),
                SkeletonVariant::Surface => t.surface(),
            })
            .on_layout(move |b: &Bounds<Points>| {
                let w = b.size.width.0;
                if w.is_finite() && (w - width.get_untracked()).abs() > 0.5 {
                    width.set(w);
                }
            })
            .child(
                view()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(0.0))
                    .w(px(96.0))
                    .bg(move || t.foreground().opacity(0.08))
                    .bind_translate_x(&sweep)
                    .style_when(move || !runs.get(), |s| s.hidden())
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true),
            )
            .child(dynamic(move || {
                label.get().map(|s| {
                    text(s)
                        .px(px(tokens::SPACE_2))
                        .py(px(tokens::SPACE_1))
                        .font_family(FONT_BODY)
                        .text_size(px(tokens::TYPE_BODY))
                        .text_color(move || t.subtle())
                        .into_element()
                })
            }))
            .child(props.children)
    }

    /// Props of [`Alert`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct AlertProps {
        /// Semantic severity variant (`default`, `info`, `success`, `warning`, `danger`).
        #[prop(default)]
        pub variant: Prop<AlertVariant>,
        /// Optional leading Windows Phone icon overriding the variant default (pass `None` to auto-pick or omit).
        #[prop(default)]
        pub icon: Prop<Option<IconName>>,
        /// Shows the variant's default icon when `icon` is omitted (`true` by default).
        #[prop(default = true)]
        pub show_icon: Prop<bool>,
        /// Screen-reader role (`alert` by default).
        #[prop(default)]
        pub role: Prop<Option<AccessibilityRole>>,
        /// [`AlertTitle`], [`AlertDescription`], and [`AlertAction`] children.
        pub children: Prop<Children>,
    }

    /// Inline Windows Phone Metro callout with a `3px` (`ACCENT_BAR`) leading semantic
    /// stripe and borderless Content-over-Chrome typography.
    #[component]
    pub fn Alert(props: AlertProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let variant = props.variant;
        let icon_prop = props.icon;
        let show_icon = props.show_icon;
        let role_prop = props.role;

        provide_context(AlertContext { variant });

        let role = move || role_prop.get().unwrap_or(AccessibilityRole::Alert);

        view()
            .role(role)
            .accessibility_live_region(move || match role() {
                AccessibilityRole::Alert => LiveRegion::Assertive,
                AccessibilityRole::Summary => LiveRegion::Polite,
                _ => LiveRegion::None,
            })
            .flex_row()
            .items_start()
            .w_full()
            .gap(px(tokens::SPACE_3))
            .px(px(tokens::SPACE_4))
            .py(px(tokens::SPACE_2))
            .rounded(px(tokens::RADIUS))
            .border_s(px(tokens::ACCENT_BAR))
            .border_color(move || variant.get().stripe(t))
            .bg(AdaptiveColor::TRANSPARENT)
            .text_color(move || t.foreground())
            .child(dynamic(move || {
                let resolved = icon_prop
                    .get()
                    .or_else(|| show_icon.get().then(|| variant.get().default_icon()));
                resolved.map(|name| {
                    view()
                        .flex_shrink_0()
                        .pt(px(2.0))
                        .text_color(move || variant.get().stripe(t))
                        .child(icon(name).size(px(18.0)))
                        .into_element()
                })
            }))
            .child(
                view()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.0))
                    .gap(px(tokens::SPACE_1))
                    .child(props.children),
            )
    }

    /// Props of [`AlertTitle`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct AlertTitleProps {
        /// Optional title text.
        #[prop(default)]
        pub title: Prop<Option<SharedString>>,
        /// Optional inline content.
        pub children: Prop<Children>,
    }

    /// Title line inside an [`Alert`].
    #[component]
    pub fn AlertTitle(props: AlertTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let ctx = use_context::<AlertContext>();
        let title = props.title;

        text(move || title.get().unwrap_or_default())
            .font_family(FONT_BODY)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(tokens::TYPE_BODY))
            .line_height(px(20.0))
            .text_color(move || match ctx.map(|c| c.variant.get()) {
                Some(AlertVariant::Danger) => t.danger(),
                _ => t.foreground(),
            })
            .child(props.children)
    }

    /// Props of [`AlertDescription`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct AlertDescriptionProps {
        /// Optional description text.
        #[prop(default)]
        pub description: Prop<Option<SharedString>>,
        /// Optional inline content.
        pub children: Prop<Children>,
    }

    /// Supporting description text inside an [`Alert`].
    #[component]
    pub fn AlertDescription(props: AlertDescriptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let description = props.description;

        view()
            .flex_col()
            .gap(px(tokens::SPACE_1))
            .child(dynamic(move || {
                description.get().filter(|d| !d.is_empty()).map(|d| {
                    text(d)
                        .font_family(FONT_BODY)
                        .text_size(px(tokens::TYPE_BODY))
                        .line_height(px(20.0))
                        .text_color(move || t.subtle())
                        .into_element()
                })
            }))
            .child(props.children)
    }

    /// Props of [`AlertAction`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct AlertActionProps {
        /// Action buttons or links placed inside the alert.
        pub children: Prop<Children>,
    }

    /// Action container inside an [`Alert`].
    #[component]
    pub fn AlertAction(props: AlertActionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        view()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(tokens::SPACE_2))
            .pt(px(tokens::SPACE_1))
            .child(props.children)
    }

    /// Props of [`ErrorBar`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct ErrorBarProps {
        /// Primary error or status message displayed in the banner.
        #[prop(default)]
        pub message: Prop<SharedString>,
        /// Controlled open/visible state; omit to manage visibility internally from `default_open`.
        #[prop(default)]
        pub open: Prop<Option<bool>>,
        /// Initial visibility when `open` is omitted (`true` by default).
        #[prop(default = true)]
        pub default_open: Prop<bool>,
        /// Severity tone (`error`, `warning`, `info`, `success`).
        #[prop(default)]
        pub tone: Prop<ErrorBarTone>,
        /// Optional explicit action button label (e.g. `"retry"`).
        #[prop(default)]
        pub action_label: Prop<Option<SharedString>>,
        /// Label for the explicit dismiss button (`"close"` by default per Win8 ErrorBar spec).
        #[prop(default = SharedString::from("close"))]
        pub close_label: Prop<SharedString>,
        /// Optional custom trailing action elements.
        pub children: Prop<Children>,
    }

    /// Events emitted by [`ErrorBar`].
    #[derive(Debug, Clone, PartialEq, Event)]
    pub enum ErrorBarEvent {
        /// Emitted when visibility changes (e.g. `false` when dismissed via Close).
        #[args(open)]
        OpenChange(bool),
        /// Emitted when the explicit Close button is pressed.
        Close,
        /// Emitted when the optional action button is pressed.
        Action,
    }

    /// Windows 8 / Windows Phone 3rd-level top notification banner with an explicit
    /// text `Close` button, controlled/uncontrolled `open` state, and optional action button.
    #[component]
    pub fn ErrorBar(props: ErrorBarProps, cx: Scope<ErrorBarEvent>) -> impl IntoElement {
        let t = crate::theme::scoped_theme();
        let message = props.message;
        let open_prop = props.open;
        let tone = props.tone;
        let action_label = props.action_label;
        let close_label = props.close_label;

        let own_open = signal(props.default_open.get_untracked());
        let is_open = computed(move || open_prop.get().unwrap_or_else(|| own_open.get()));

        let bg = move || tone.get().bg(t);
        let fg = move || contrast_for(bg());

        let banner_btn = move |label_text: Reactive<SharedString>, on_tap: Box<dyn Fn()>| {
            view()
                .role(AccessibilityRole::Button)
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .min_h(px(36.0))
                .px(px(tokens::SPACE_3))
                .rounded(px(tokens::RADIUS))
                .border(px(tokens::BORDER))
                .border_color(fg)
                .bg(AdaptiveColor::TRANSPARENT)
                .text_color(fg)
                .font_family(FONT_BODY)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(13.0))
                .lowercase()
                .cursor_pointer()
                .hover(move |s| s.bg(move || fg().opacity(0.18)))
                .active(move |s| press_tilt(s, || false).bg(fg).text_color(bg))
                .on_press(move || on_tap())
                .child(text(label_text))
        };

        view()
            .role(AccessibilityRole::Alert)
            .accessibility_live_region(move || LiveRegion::Assertive)
            .style_when(move || !is_open.get(), |s| s.hidden())
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .w_full()
            .gap(px(tokens::SPACE_3))
            .px(px(tokens::SPACE_4))
            .py(px(tokens::SPACE_3))
            .rounded(px(tokens::RADIUS))
            .bg(bg)
            .text_color(fg)
            .child(
                text(move || message.get())
                    .flex_1()
                    .min_w(px(0.0))
                    .font_family(FONT_DISPLAY)
                    .font_weight(FontWeight::NORMAL)
                    .text_size(px(tokens::TYPE_BODY))
                    .line_height(px(20.0))
                    .text_color(fg),
            )
            .child(
                view()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(tokens::SPACE_2))
                    .child(props.children)
                    .child(dynamic(move || {
                        action_label.get().map(|lbl| {
                            banner_btn(
                                Reactive::Static(lbl),
                                Box::new(move || {
                                    cx.emit(ErrorBarEvent::Action);
                                }),
                            )
                            .into_element()
                        })
                    }))
                    .child(banner_btn(
                        close_label.into_reactive(),
                        Box::new(move || {
                            if open_prop.get_untracked().is_none() {
                                own_open.set(false);
                            }
                            cx.emit(ErrorBarEvent::OpenChange(false));
                            cx.emit(ErrorBarEvent::Close);
                        }),
                    )),
            )
    }
}

pub use components::{
    Alert, AlertAction, AlertActionElement, AlertActionProps, AlertDescription,
    AlertDescriptionElement, AlertDescriptionProps, AlertElement, AlertProps, AlertTitle,
    AlertTitleElement, AlertTitleProps, ErrorBar, ErrorBarElement, ErrorBarEvent, ErrorBarProps,
    PerformanceProgressBar, PerformanceProgressBarElement, PerformanceProgressBarProps, Progress,
    ProgressElement, ProgressProps, ProgressRing, ProgressRingElement, ProgressRingProps, Shimmer,
    ShimmerElement, ShimmerProps, Skeleton, SkeletonElement, SkeletonProps, alert, alert_action,
    performance_progress_bar, progress_ring, shimmer, skeleton,
};

// ---------------------------------------------------------------------------
// Rust Ergonomic Constructors & Aliases
// ---------------------------------------------------------------------------

/// Creates a determinate Metro [`Progress`] bar at `value` percent (`0..=100`).
pub fn progress(value: f32) -> ProgressElement {
    components::progress().value(value)
}

/// Rust alias for [`ProgressRing`].
pub type Spinner = ProgressRing;
/// Rust element builder alias for [`ProgressRingElement`].
pub type SpinnerElement = ProgressRingElement;
/// Rust props alias for [`ProgressRingProps`].
pub type SpinnerProps = ProgressRingProps;

/// Creates a Metro orbital [`Spinner`] (alias of [`progress_ring`]).
pub fn spinner() -> ProgressRingElement {
    progress_ring()
}

impl AlertElement {
    /// Sets the alert variant to `AlertVariant::Info`.
    pub fn info(self) -> Self {
        self.variant(AlertVariant::Info)
    }
    /// Sets the alert variant to `AlertVariant::Success`.
    pub fn success(self) -> Self {
        self.variant(AlertVariant::Success)
    }
    /// Sets the alert variant to `AlertVariant::Warning`.
    pub fn warning(self) -> Self {
        self.variant(AlertVariant::Warning)
    }
    /// Sets the alert variant to `AlertVariant::Danger`.
    pub fn danger(self) -> Self {
        self.variant(AlertVariant::Danger)
    }
}

/// Creates an [`AlertTitle`] displaying `title`.
pub fn alert_title(title: impl IntoReactive<SharedString>) -> AlertTitleElement {
    let title: Prop<SharedString> = title.into_reactive().into();
    components::alert_title().title(move || Some(title.get()))
}

/// Creates an [`AlertDescription`] displaying `description`.
pub fn alert_description(description: impl IntoReactive<SharedString>) -> AlertDescriptionElement {
    let description: Prop<SharedString> = description.into_reactive().into();
    components::alert_description().description(move || Some(description.get()))
}

/// Creates a Win8 / WP [`ErrorBar`] notification banner displaying `message`.
pub fn error_bar<M>(message: impl IntoProp<SharedString, M>) -> ErrorBarElement {
    components::error_bar().message(message)
}

// ---------------------------------------------------------------------------
// TSX Registration
// ---------------------------------------------------------------------------

/// Registers all M2 feedback components for TSX (`import { ... } from "nsh-wpui"`).
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<Progress>()
        .register::<PerformanceProgressBar>()
        .register::<ProgressRing>()
        .register::<Skeleton>()
        .register::<Shimmer>()
        .register::<Alert>()
        .register::<AlertTitle>()
        .register::<AlertDescription>()
        .register::<AlertAction>()
        .register::<ErrorBar>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn PerfBarHarness() -> impl IntoElement {
        crate::init();
        let is_loading = signal(true);
        view()
            .w_full()
            .h_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .child(text(move || format!("loading={}", is_loading.get())))
            .child(
                performance_progress_bar()
                    .test_id("perf-bar")
                    .loading(move || Some(is_loading.get()))
                    .accessibility_label("SyncBar"),
            )
            .child(
                view()
                    .role(AccessibilityRole::Button)
                    .label("StopLoading")
                    .min_h(px(36.0))
                    .on_press(move || is_loading.set(false))
                    .child(text("StopLoading")),
            )
    }

    #[test]
    fn performance_progress_bar_is_4px_with_five_4x4_dots_and_collapses_when_idle() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(412.0), px(800.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<PerfBarHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        let bar_layout = app.screen().layout("id:perf-bar").unwrap().unwrap();
        assert!(
            (bar_layout.bounds.size.height.0 - 4.0).abs() < 0.5,
            "PerformanceProgressBar active height should be 4px, got {}",
            bar_layout.bounds.size.height.0
        );

        let nodes = app.screen().layout_nodes();
        let bar_node = nodes
            .iter()
            .find(|n| {
                (n.bounds.origin.x.0 - bar_layout.bounds.origin.x.0).abs() < 0.5
                    && (n.bounds.origin.y.0 - bar_layout.bounds.origin.y.0).abs() < 0.5
                    && (n.bounds.size.width.0 - bar_layout.bounds.size.width.0).abs() < 0.5
                    && (n.bounds.size.height.0 - 4.0).abs() < 0.5
            })
            .expect("PerformanceProgressBar layout node missing");
        let dots_count = nodes
            .iter()
            .filter(|n| {
                n.parent == bar_node.id
                    && (n.bounds.size.width.0 - 4.0).abs() < 0.5
                    && (n.bounds.size.height.0 - 4.0).abs() < 0.5
            })
            .count();
        assert_eq!(dots_count, 5, "expected 5 4x4 dots inside PerformanceProgressBar");

        // Collapse when loading becomes false
        app.press("role:button[StopLoading]").unwrap();
        app.wait_for("text:loading=false").unwrap();
        let collapsed = app.screen().layout("id:perf-bar").unwrap();
        assert!(
            collapsed
                .as_ref()
                .is_none_or(|l| l.bounds.size.height.0.abs() < 0.5),
            "PerformanceProgressBar should collapse to 0px/hidden when loading=false, got {collapsed:?}"
        );
    }
}
