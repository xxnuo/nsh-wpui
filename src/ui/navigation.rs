//! Windows Phone / Metro navigation controls:
//! [`NavigationFrame`] (with [`WpNavController`], [`WpNavContext`], and
//! [`use_wp_nav`]), [`Tabs`] / [`TabsList`] / [`TabsTrigger`] /
//! [`TabsContent`] / [`Tab`], [`Sidebar`] / [`SidebarSection`] /
//! [`SidebarItem`] / [`SidebarHeader`] / [`SidebarFooter`] / [`SidebarTrigger`],
//! [`MasterDetails`], [`TitleBar`], [`Breadcrumb*`], [`Pagination*`],
//! [`Stepper`] / [`StepperItem`], [`Menubar*`], and [`NavigationMenu*`].

use std::rc::Rc;

use nsh_base::{
    MenuEvent, PopoverEvent, menu, menu_item, menu_separator, pagination_items, popover,
    title_bar as base_title_bar, toolbar,
};
use nsh_core::{
    AccessibilityCurrent, AccessibilityState, TouchEvent, TouchPhase,
    element::StyleRefinement,
    geometry::Axis,
    prelude::*,
};

use crate::{
    foundation::{
        feedback::{WpHaptic, trigger_haptic},
        icons::{IconName, icon},
        interaction::{
            attach_nav_gestures, bind_predictive_back, bind_system_back, bind_system_navigation,
            touch_hit_slop,
        },
        motion::{
            SlideDirection, continuum_in, play_motion, press_tilt, slide_in, swivel_in,
            timing_fast, transition_colors, trigger_wp_layout_spring, turnstile_back_in,
            turnstile_forward_in, wp_perspective_stage,
        },
        shorthand::ControlSize,
        typography,
    },
    theme::scoped_theme,
    tokens,
};

// ============================================================================
// NavigationFrame & WpNavController (Backstack Router with WP Transitions)
// ============================================================================

/// Page transition choreography used by [`NavigationFrame`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum WpTransition {
    /// WP Turnstile 3D Y-axis hinge entrance (`-28deg -> 0deg` forward, `24deg -> 0deg` back).
    #[default]
    Turnstile,
    /// WP Continuum scale + vertical rise entrance.
    Continuum,
    /// WP Swivel X-axis tilt entrance.
    Swivel,
    /// Metro directional horizontal slide entrance.
    Slide,
    /// WPToolkit `RollTransition` Z-axis planar spin entrance (`Roll.xaml`).
    Roll,
    /// WPToolkit `RotateTransition` `90deg` planar rotation entrance (`RotateIn90*.xaml`).
    Rotate,
    /// Instant switch without animation.
    None,
}

/// Backstack navigation controller provided via [`WpNavContext`] and [`use_wp_nav`].
#[derive(Clone)]
pub struct WpNavController {
    stack: Memo<Vec<SharedString>>,
    forward_stack: Memo<Vec<SharedString>>,
    current: Memo<SharedString>,
    push_fn: Rc<dyn Fn(SharedString, Option<WpTransition>)>,
    pop_fn: Rc<dyn Fn()>,
    forward_fn: Rc<dyn Fn()>,
    replace_fn: Rc<dyn Fn(SharedString, Option<WpTransition>)>,
    home_fn: Rc<dyn Fn()>,
}

impl WpNavController {
    /// Pushes a new route onto the backstack using the frame's default transition.
    pub fn push(&self, route: impl Into<SharedString>) {
        (self.push_fn)(route.into(), None);
    }

    /// Pushes a new route onto the backstack with an explicit [`WpTransition`].
    pub fn push_with(&self, route: impl Into<SharedString>, transition: WpTransition) {
        (self.push_fn)(route.into(), Some(transition));
    }

    /// Pops the top route from the backstack; returns `true` if a route was popped.
    pub fn pop(&self) -> bool {
        let can = self.can_go_back();
        if can {
            (self.pop_fn)();
        }
        can
    }

    /// Re-applies the most recently popped route from the forward history stack;
    /// returns `true` if a route was restored.
    pub fn go_forward(&self) -> bool {
        let can = self.can_go_forward();
        if can {
            (self.forward_fn)();
        }
        can
    }

    /// Replaces the active top route without growing the backstack.
    pub fn replace(&self, route: impl Into<SharedString>) {
        (self.replace_fn)(route.into(), None);
    }

    /// Pops back to the root home route (`stack[0]`).
    pub fn go_home(&self) {
        (self.home_fn)();
    }

    /// Returns the currently active route identifier.
    pub fn current(&self) -> SharedString {
        self.current.get()
    }

    /// Returns `true` when there is at least one previous route on the backstack.
    pub fn can_go_back(&self) -> bool {
        self.stack.with(|s| s.len() > 1)
    }

    /// Returns `true` when there is at least one forward route in history.
    pub fn can_go_forward(&self) -> bool {
        self.forward_stack.with(|s| !s.is_empty())
    }

    /// Returns the current backstack depth (`>= 1`).
    pub fn depth(&self) -> usize {
        self.stack.with(Vec::len)
    }

    /// Returns a snapshot of the full route backstack (root first, active last).
    pub fn stack(&self) -> Vec<SharedString> {
        self.stack.get()
    }

    /// Returns a snapshot of the forward history stack (most recently popped last).
    pub fn forward_stack(&self) -> Vec<SharedString> {
        self.forward_stack.get()
    }
}

/// Context wrapper holding the enclosing [`WpNavController`].
#[derive(Clone)]
pub struct WpNavContext(pub WpNavController);

/// Returns the [`WpNavController`] from the nearest enclosing [`NavigationFrame`], if any.
pub fn use_wp_nav() -> Option<WpNavController> {
    use_context::<WpNavContext>().map(|c| c.0)
}

/// Props of [`NavigationFrame`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationFrameProps {
    /// Controlled active route identifier. When provided, `onNavigate` reports requested route changes.
    pub route: Prop<Option<SharedString>>,
    /// Initial route identifier when uncontrolled (default `"home"`).
    #[prop(default = "home".into())]
    pub default_route: Prop<SharedString>,
    /// Transition choreography played on navigation (`"turnstile"`, `"continuum"`, `"swivel"`, `"slide"`, `"none"`).
    #[prop(default)]
    pub transition: Prop<WpTransition>,
    /// Enables edge-swipe back/forward gestures and desktop mouse Back/Forward side buttons (default `true`).
    #[prop(default = true)]
    pub enable_gestures: Prop<bool>,
    /// Enables Android system back (`on_back_press` / `on_back_progress`) and desktop `Alt+Left`/`Alt+Right` shortcuts (default `true`).
    #[prop(default = true)]
    pub enable_shortcuts: Prop<bool>,
    /// Content inside the navigation viewport (typically reads [`use_wp_nav`] to render the active route).
    pub children: Prop<Children>,
}

/// Events emitted by [`NavigationFrame`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavigationFrameEvent {
    /// Active route changed (via `push`, `pop`, `go_forward`, `replace`, or `go_home`).
    #[args(route)]
    Navigate(SharedString),
    /// Full backstack changed.
    #[args(stack)]
    StackChange(Vec<SharedString>),
    /// Popped back to an earlier route.
    Back,
    /// Moved forward to a previously popped route.
    Forward,
}

/// Windows Phone backstack navigation viewport with `push` / `pop` / `replace` /
/// `go_home` routing via [`use_wp_nav`] and WP `Turnstile` / `Continuum` /
/// `Swivel` / `Slide` page transitions.
#[component]
pub fn NavigationFrame(
    props: NavigationFrameProps,
    cx: Scope<NavigationFrameEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let initial = props
        .route
        .get_untracked()
        .unwrap_or_else(|| props.default_route.get_untracked());
    let own_stack = signal(vec![initial]);
    let own_forward = signal(Vec::<SharedString>::new());
    let next_transition = signal(None::<WpTransition>);
    let forward_dir = signal(true);

    effect(move || {
        if let Some(controlled) = props.route.get() {
            let matches_top = own_stack.with_untracked(|s| s.last() == Some(&controlled));
            if !matches_top {
                next_transition.set(None);
                let back_pos = own_stack.with_untracked(|s| {
                    s.iter().rposition(|r| r == &controlled)
                });
                if let Some(pos) = back_pos {
                    forward_dir.set(false);
                    own_stack.update(|s| s.truncate(pos + 1));
                } else {
                    forward_dir.set(true);
                    own_stack.update(|s| s.push(controlled));
                }
            }
        }
    });

    let stack = computed(move || {
        let mut s = own_stack.get();
        if s.is_empty() {
            s.push(props.default_route.get());
        }
        s
    });
    let forward_stack = computed(move || own_forward.get());

    let current = computed(move || {
        props
            .route
            .get()
            .or_else(|| own_stack.with(|s| s.last().cloned()))
            .unwrap_or_else(|| props.default_route.get())
    });

    let active_transition = computed(move || {
        next_transition
            .get()
            .unwrap_or_else(|| props.transition.get())
    });

    let frame_motion = motion();
    let play_for = move |tr: WpTransition, forward: bool| {
        let spec = match tr {
            WpTransition::Turnstile => Some(if forward {
                turnstile_forward_in()
            } else {
                turnstile_back_in()
            }),
            WpTransition::Continuum => Some(continuum_in()),
            WpTransition::Swivel => Some(swivel_in()),
            WpTransition::Slide => Some(slide_in(
                if forward {
                    SlideDirection::Right
                } else {
                    SlideDirection::Left
                },
                40.0,
            )),
            WpTransition::Roll => Some(crate::foundation::motion::roll_in()),
            WpTransition::Rotate => Some(crate::foundation::motion::rotate_in(forward)),
            WpTransition::None => None,
        };
        if let Some(spec) = spec {
            play_motion(&frame_motion, spec);
        }
    };

    effect(move || {
        let _cur = current.get();
        let tr = untracked(|| next_transition.get().unwrap_or_else(|| props.transition.get()));
        let fwd = untracked(|| forward_dir.get());
        untracked(|| play_for(tr, fwd));
    });

    let emit_stack = move |next: Vec<SharedString>, forward: bool, tr: Option<WpTransition>| {
        next_transition.set(tr);
        forward_dir.set(forward);
        let top = next
            .last()
            .cloned()
            .unwrap_or_else(|| props.default_route.get_untracked());
        own_stack.set(next.clone());
        cx.emit(NavigationFrameEvent::StackChange(next));
        cx.emit(NavigationFrameEvent::Navigate(top));
    };

    let pop_action: Rc<dyn Fn()> = Rc::new(move || {
        let mut next = own_stack.get_untracked();
        if next.len() > 1 {
            if let Some(popped) = next.pop() {
                own_forward.update(|f| f.push(popped));
            }
            emit_stack(next, false, None);
            cx.emit(NavigationFrameEvent::Back);
        }
    });
    let forward_action: Rc<dyn Fn()> = Rc::new(move || {
        let popped = own_forward.with_untracked(|f| f.last().cloned());
        if let Some(route) = popped {
            own_forward.update(|f| {
                let _ = f.pop();
            });
            let mut next = own_stack.get_untracked();
            next.push(route);
            emit_stack(next, true, None);
            cx.emit(NavigationFrameEvent::Forward);
        }
    });

    let controller = WpNavController {
        stack,
        forward_stack,
        current,
        push_fn: Rc::new(move |route: SharedString, tr: Option<WpTransition>| {
            own_forward.set(Vec::new());
            let mut next = own_stack.get_untracked();
            next.push(route);
            emit_stack(next, true, tr);
        }),
        pop_fn: pop_action.clone(),
        forward_fn: forward_action.clone(),
        replace_fn: Rc::new(move |route: SharedString, tr: Option<WpTransition>| {
            own_forward.set(Vec::new());
            let mut next = own_stack.get_untracked();
            if next.is_empty() {
                next.push(route);
            } else if let Some(last) = next.last_mut() {
                *last = route;
            }
            emit_stack(next, true, tr);
        }),
        home_fn: Rc::new(move || {
            let mut next = own_stack.get_untracked();
            if next.len() > 1 {
                own_forward.set(Vec::new());
                next.truncate(1);
                emit_stack(next, false, None);
                cx.emit(NavigationFrameEvent::Back);
            }
        }),
    };

    provide_context(WpNavContext(controller));

    let can_back_nav = move || {
        props.enable_shortcuts.get_untracked() && own_stack.with_untracked(|s| s.len() > 1)
    };
    let can_fwd_nav = move || {
        props.enable_shortcuts.get_untracked() && own_forward.with_untracked(|f| !f.is_empty())
    };
    {
        let pop_kb = pop_action.clone();
        let fwd_kb = forward_action.clone();
        bind_system_navigation(
            can_back_nav,
            move || pop_kb(),
            can_fwd_nav,
            move || fwd_kb(),
        );
    }
    let back_progress = bind_predictive_back(can_back_nav);

    let root = attach_nav_gestures(
        wp_perspective_stage(
            view()
                .w_full()
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .flex_col()
                .overflow_hidden()
                .bg(move || t.background())
                .text_color(move || t.foreground()),
        ),
        move || props.enable_gestures.get_untracked() && own_stack.with_untracked(|s| s.len() > 1),
        move || pop_action(),
        move || {
            props.enable_gestures.get_untracked()
                && own_forward.with_untracked(|f| !f.is_empty())
        },
        move || forward_action(),
    );

    root.child(
        view()
            .w_full()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .flex_col()
            .translate_x(move || px(back_progress.get() * 28.0))
            .style_with(move |s| match active_transition.get() {
                WpTransition::Turnstile => s.origin_left(),
                WpTransition::Swivel => s.origin_top(),
                WpTransition::Continuum
                | WpTransition::Slide
                | WpTransition::Roll
                | WpTransition::Rotate
                | WpTransition::None => s.origin_center(),
            })
            .bind_motion(&frame_motion)
            .child(props.children),
    )
}

// ============================================================================
// Tabs, TabsList, TabsTrigger, TabsContent, Tab
// ============================================================================

/// Visual style of [`Tabs`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum TabsVariant {
    /// WP7/8 Metro Pivot-inspired typographic tab bar (full foreground active, dimmed inactive).
    #[default]
    Underline,
    /// Sharp `0px` `2px`-bordered segmented strip with solid accent active fill.
    Segmented,
}

#[derive(Clone, Copy)]
struct TabsContext {
    value: Prop<Option<SharedString>>,
    own: Signal<Option<SharedString>>,
    tabs: Signal<Vec<SharedString>>,
    variant: Prop<TabsVariant>,
    size: Prop<ControlSize>,
    cx: Scope<TabsEvent>,
}

impl TabsContext {
    fn current(self) -> Option<SharedString> {
        self.value.get().or_else(|| self.own.get())
    }

    fn is(self, v: &SharedString) -> bool {
        self.current().as_ref() == Some(v)
    }

    fn seed(self, v: SharedString) {
        if self.value.with_untracked(Option::is_none) && self.own.with_untracked(Option::is_none) {
            self.own.set(Some(v));
        }
    }

    fn register_tab(self, v: SharedString) {
        self.tabs.update(|list| {
            if !list.contains(&v) {
                list.push(v);
            }
        });
    }

    fn request(self, next: SharedString) {
        let cur = untracked(move || self.value.get().or_else(|| self.own.get()));
        if cur.as_ref() == Some(&next) {
            return;
        }
        trigger_haptic(WpHaptic::Selection);
        trigger_wp_layout_spring();
        if self.value.with_untracked(Option::is_none) {
            self.own.set(Some(next.clone()));
        }
        self.cx.emit(TabsEvent::Change(next));
    }

    fn step(self, delta: isize) {
        let list = self.tabs.get_untracked();
        if list.len() < 2 {
            return;
        }
        let cur = untracked(move || self.value.get().or_else(|| self.own.get()));
        let idx = cur
            .as_ref()
            .and_then(|c| list.iter().position(|t| t == c))
            .unwrap_or(0);
        let next_idx = (idx as isize + delta).rem_euclid(list.len() as isize) as usize;
        if let Some(target) = list.get(next_idx).cloned() {
            self.request(target);
        }
    }
}

/// Props of [`Tabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    /// Controlled selected tab value.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected tab value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Visual variant (`"underline"` or `"segmented"`).
    #[prop(default)]
    pub variant: Prop<TabsVariant>,
    /// Control size tier (`"sm"`, `"md"`, `"lg"`).
    #[prop(default)]
    pub size: Prop<ControlSize>,
    /// Accessible label for the tab container.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`TabsList`] / [`TabsContent`] or direct [`Tab`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`Tabs`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabsEvent {
    /// Active tab changed.
    #[args(value)]
    Change(SharedString),
}

/// Sharp `0px` Metro tabs supporting both controlled (`value`) and uncontrolled
/// (`defaultValue`) usage with [`TabsList`]/[`TabsTrigger`]/[`TabsContent`] or [`Tab`].
#[component]
pub fn Tabs(props: TabsProps, cx: Scope<TabsEvent>) -> impl IntoElement {
    let own = signal(props.default_value.get_untracked());
    let tabs = signal(Vec::<SharedString>::new());
    let swipe_start = signal(None::<(f32, f32)>);
    let ctx = TabsContext {
        value: props.value,
        own,
        tabs,
        variant: props.variant,
        size: props.size,
        cx,
    };
    provide_context(ctx);
    view()
        .w_full()
        .min_w(px(0.0))
        .flex_col()
        .gap(px(tokens::SPACE_3))
        .optional_label(props.accessibility_label)
        .on_key_down(move |e: &KeyEvent| {
            if e.modifiers.ctrl && e.key.as_str() == "Tab" {
                ctx.step(if e.modifiers.shift { -1 } else { 1 });
            }
        })
        .on_touch(move |e: &TouchEvent| match e.phase {
            TouchPhase::Start => {
                if let Some(pt) = e.points.first() {
                    swipe_start.set(Some((pt.location.x.0, pt.location.y.0)));
                }
            }
            TouchPhase::End => {
                if let (Some((sx, sy)), Some(pt)) = (swipe_start.get_untracked(), e.points.first()) {
                    let dx = pt.location.x.0 - sx;
                    let dy = pt.location.y.0 - sy;
                    if dx.abs() >= 48.0 && dx.abs() > dy.abs() * 1.3 {
                        ctx.step(if dx < 0.0 { 1 } else { -1 });
                    }
                }
                swipe_start.set(None);
            }
            TouchPhase::Cancel => swipe_start.set(None),
            TouchPhase::Move => {}
        })
        .child(props.children)
}

/// Props of [`TabsList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsListProps {
    /// Accessible label for the tablist.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`TabsTrigger`] or [`Tab`] children.
    pub children: Prop<Children>,
}

/// Horizontal strip holding [`TabsTrigger`] or [`Tab`] items.
#[component]
pub fn TabsList(props: TabsListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let ctx = use_context::<TabsContext>();
    let segmented = move || ctx.is_some_and(|c| c.variant.get() == TabsVariant::Segmented);
    nsh_base::tabs()
        .min_w(px(0.0))
        .max_w(relative(1.0))
        .flex_row()
        .items_center()
        .accessibility_label(props.accessibility_label)
        .style_with(move |s| {
            if segmented() {
                s.self_start()
                    .max_w(relative(1.0))
                    .min_w(px(0.0))
                    .p(px(0.0))
                    .gap(px(0.0))
                    .bg(AdaptiveColor::TRANSPARENT)
                    .border_2()
                    .border_color(move || t.control_border())
            } else {
                s.w_full()
                    .min_w(px(0.0))
                    .gap(px(tokens::SPACE_4))
            }
        })
        .indicator_style(move |s: StyleRefinement| {
            if segmented() {
                s.top(px(0.0)).bottom(px(0.0)).bg(move || t.accent())
            } else {
                s.h(px(0.0)).bg(AdaptiveColor::TRANSPARENT)
            }
        })
        .child(props.children)
}

fn render_tab_item(
    value: Prop<SharedString>,
    label: impl Fn() -> Option<SharedString> + Copy + 'static,
    glyph: Prop<Option<IconName>>,
    disabled: Prop<bool>,
    suffix: Prop<Option<Slot>>,
    children: Children,
) -> impl IntoElement {
    let t = scoped_theme();
    let ctx = use_context::<TabsContext>();
    let size = ctx
        .map(|c| c.size)
        .unwrap_or_else(|| Prop::new(ControlSize::Medium));
    let segmented = move || ctx.is_some_and(|c| c.variant.get() == TabsVariant::Segmented);

    if let Some(c) = ctx
        && !disabled.get_untracked()
    {
        let initial_val = value.get_untracked();
        c.seed(initial_val.clone());
        c.register_tab(initial_val.clone());
        let rm_tabs = c.tabs;
        cleanup(move || {
            if let Some(mut list) = untracked(|| rm_tabs.try_get()) {
                list.retain(|v| v != &initial_val);
                rm_tabs.try_set(list);
            }
        });
    }

    let is_selected = move || ctx.is_some_and(|c| value.with(|v| c.is(v)));
    let h = move || match size.get() {
        ControlSize::Small => 28.0,
        ControlSize::Medium => 36.0,
        ControlSize::Large => 44.0,
    };
    let text_sz = move || match size.get() {
        ControlSize::Small => 13.0,
        ControlSize::Medium => tokens::TYPE_BODY,
        ControlSize::Large => 17.0,
    };

    nsh_base::tab()
        .selected(is_selected)
        .disabled(disabled)
        .accessibility_label(move || label().or_else(|| Some(value.get())))
        .on_press(move || {
            if let Some(c) = ctx {
                c.request(value.get_untracked());
            }
        })
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(tokens::SPACE_2))
        .min_w(px(0.0))
        .h(move || px(h()))
        .style_with(move |s| {
            if segmented() {
                s.px(px(tokens::SPACE_3))
            } else {
                s.px(px(tokens::SPACE_1))
            }
        })
        .text_color(move || t.dim())
        .hover(|s| s.text_color(move || t.foreground()))
        .active(|s| press_tilt(s, move || disabled.get()))
        .focus_visible(|s| {
            s.outline(px(tokens::BORDER))
                .outline_color(move || t.accent())
        })
        .selected_style(move |s| {
            if segmented() {
                s.text_color(move || t.on_accent())
            } else {
                s.text_color(move || t.foreground())
            }
        })
        .disabled_style(|s| s.text_color(move || t.disabled()))
        .child(dynamic(move || {
            glyph
                .get()
                .map(|name| icon(name).size(px(16.0)).into_element())
        }))
        .child(dynamic(move || {
            label().map(|lbl| {
                text(lbl)
                    .text_size(move || px(text_sz()))
                    .font_weight(FontWeight::NORMAL)
                    .style_when(is_selected, |s| s.font_weight(FontWeight::SEMIBOLD))
                    .into_element()
            })
        }))
        .child(children)
        .child(dynamic(move || {
            suffix.get().map(|s| {
                view()
                    .flex_row()
                    .items_center()
                    .slot(Some(s), |el| el)
                    .into_element()
            })
        }))
}

/// Props of [`TabsTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsTriggerProps {
    /// Unique identifier matching [`TabsContent::value`].
    pub value: Prop<SharedString>,
    /// Visible tab text.
    pub label: Prop<Option<SharedString>>,
    /// Optional leading Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Disables selection of this tab when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional trailing badge/counter slot.
    pub suffix: Prop<Option<Slot>>,
    /// Custom content inside the trigger.
    pub children: Prop<Children>,
}

/// Interactive tab trigger inside [`TabsList`].
#[component]
pub fn TabsTrigger(props: TabsTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let lbl = props.label;
    render_tab_item(
        props.value,
        move || lbl.get(),
        props.icon,
        props.disabled,
        props.suffix,
        props.children.get_untracked(),
    )
}

/// Props of [`Tab`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabProps {
    /// Unique identifier for the tab.
    pub value: Prop<SharedString>,
    /// Visible tab label.
    pub label: Prop<SharedString>,
    /// Optional leading Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Disables selection of this tab when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional trailing badge/counter slot.
    pub suffix: Prop<Option<Slot>>,
}

/// Standalone tab trigger alias (`<Tab value="..." label="..." />`).
#[component]
pub fn Tab(props: TabProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let lbl = props.label;
    render_tab_item(
        props.value,
        move || Some(lbl.get()),
        props.icon,
        props.disabled,
        props.suffix,
        Children::default(),
    )
}

/// Props of [`TabsContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsContentProps {
    /// Value matching the corresponding [`TabsTrigger`] / [`Tab`].
    pub value: Prop<SharedString>,
    /// Panel content shown when this tab is selected.
    pub children: Prop<Children>,
}

/// Content panel associated with a tab value inside [`Tabs`].
#[component]
pub fn TabsContent(props: TabsContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let ctx = use_context::<TabsContext>();
    let shown = computed(move || ctx.is_none_or(|c| props.value.with(|v| c.is(v))));
    view()
        .role(AccessibilityRole::TabPanel)
        .w_full()
        .min_w(px(0.0))
        .accessibility_elements_hidden(move || !shown.get())
        .style_when(move || !shown.get(), |s| s.hidden())
        .child(props.children)
}

crate::wp_sizable!(TabsElement);

impl TabsElement {
    /// Sharp `0px` underline tab style (`TabsVariant::Underline`).
    pub fn underline(self) -> Self {
        self.variant(TabsVariant::Underline)
    }
    /// Sharp `2px`-bordered segmented tab style (`TabsVariant::Segmented`).
    pub fn segmented(self) -> Self {
        self.variant(TabsVariant::Segmented)
    }
}

// ============================================================================
// Sidebar, SidebarSection, SidebarItem, SidebarHeader, SidebarFooter, SidebarTrigger
// ============================================================================

#[derive(Clone, Copy)]
struct SidebarContext {
    value: Prop<Option<SharedString>>,
    own_value: Signal<Option<SharedString>>,
    open: Memo<bool>,
    open_prop: Prop<Option<bool>>,
    own_open: Signal<bool>,
    cx: Scope<SidebarEvent>,
}

impl SidebarContext {
    fn current(self) -> Option<SharedString> {
        self.value.get().or_else(|| self.own_value.get())
    }

    fn is(self, v: &SharedString) -> bool {
        self.current().as_ref() == Some(v)
    }

    fn seed(self, v: SharedString) {
        if self.value.with_untracked(Option::is_none)
            && self.own_value.with_untracked(Option::is_none)
        {
            self.own_value.set(Some(v));
        }
    }

    fn toggle_open(self) {
        trigger_wp_layout_spring();
        let next = !self.open.get_untracked();
        if self.open_prop.get_untracked().is_none() {
            self.own_open.set(next);
        }
        self.cx.emit(SidebarEvent::OpenChange(next));
    }

    fn request(self, next: SharedString) {
        let cur = untracked(move || self.value.get().or_else(|| self.own_value.get()));
        if cur.as_ref() == Some(&next) {
            return;
        }
        trigger_wp_layout_spring();
        if self.value.with_untracked(Option::is_none) {
            self.own_value.set(Some(next.clone()));
        }
        self.cx.emit(SidebarEvent::Change(next));
    }
}

/// Props of [`Sidebar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarProps {
    /// Controlled selected item value.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected item value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Controlled expanded/collapsed state of the SplitView navigation pane.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `true`).
    #[prop(default = true)]
    pub default_open: Prop<bool>,
    /// Expanded width in points (default `224pt`).
    #[prop(default = 224.0)]
    pub width: Prop<f32>,
    /// Compact icon-rail width in points when collapsed (default `48pt`).
    #[prop(default = 48.0)]
    pub compact_width: Prop<f32>,
    /// Optional header slot above the scrollable item list.
    pub header: Prop<Option<Slot>>,
    /// Optional footer slot pinned to the bottom of the sidebar.
    pub footer: Prop<Option<Slot>>,
    /// Accessible label for the navigation landmark.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`SidebarSection`], [`SidebarItem`], [`SidebarHeader`], [`SidebarFooter`], [`SidebarTrigger`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`Sidebar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarEvent {
    /// Selected navigation item changed.
    #[args(value)]
    Change(SharedString),
    /// Collapsible pane open state changed.
    #[args(open)]
    OpenChange(bool),
}

/// Metro collapsible `SplitView` navigation pane with accent-highlighted
/// active typography, compact `48pt` icon rail mode, and `PhoneChromeBrush` surface.
#[component]
pub fn Sidebar(props: SidebarProps, cx: Scope<SidebarEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_value = signal(props.default_value.get_untracked());
    let own_open = signal(props.default_open.get_untracked());
    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));

    provide_context(SidebarContext {
        value: props.value,
        own_value,
        open: is_open,
        open_prop: props.open,
        own_open,
        cx,
    });

    let pane = timing_fast(
        view()
            .role(AccessibilityRole::Navigation)
            .optional_label(props.accessibility_label)
            .w(move || {
                if is_open.get() {
                    px(props.width.get())
                } else {
                    px(props.compact_width.get())
                }
            })
            .min_w(px(0.0))
            .max_w(relative(1.0))
            .flex_shrink_0()
            .h_full()
            .flex_col()
            .overflow_hidden()
            .bg(move || t.chrome())
            .text_color(move || t.foreground())
            .border_r(px(tokens::BORDER))
            .border_color(move || t.control_border())
            .transition_all(),
    );

    pane.slot(props.header.get(), |s| s)
        .child(
            crate::foundation::drag_scroll::wp_scroll()
                .flex_1()
                .min_h(px(0.0))
                .scrollbar(false)
                .child(nsh_base::tabs().flex_col().gap(px(2.0)).py(px(tokens::SPACE_2)).child(props.children)),
        )
        .slot(props.footer.get(), |s| s)
}

/// Props of [`SidebarSection`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarSectionProps {
    /// Section heading text (hidden when the sidebar is collapsed to compact rail).
    pub title: Prop<SharedString>,
    /// [`SidebarItem`] children in this section.
    pub children: Prop<Children>,
}

/// Titled group of [`SidebarItem`] entries.
#[component]
pub fn SidebarSection(props: SidebarSectionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let ctx = use_context::<SidebarContext>();
    let open = move || ctx.is_none_or(|c| c.open.get());
    view()
        .w_full()
        .flex_col()
        .gap(px(2.0))
        .child(when(open, move || {
            typography::kicker(text(move || props.title.get()))
                .px(px(tokens::SPACE_3))
                .pt(px(tokens::SPACE_3))
                .pb(px(tokens::SPACE_1))
                .text_color(move || t.subtle())
        }))
        .child(props.children)
}

/// Props of [`SidebarItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarItemProps {
    /// Unique identifier for controlled/uncontrolled selection.
    pub value: Prop<SharedString>,
    /// Display label.
    pub label: Prop<SharedString>,
    /// Optional Windows Phone icon shown in both expanded and compact modes.
    pub icon: Prop<Option<IconName>>,
    /// Disables selection when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional trailing badge/counter slot.
    pub suffix: Prop<Option<Slot>>,
}

/// Navigation row inside [`Sidebar`] with pure Metro accent foreground highlight and compact rail support.
#[component]
pub fn SidebarItem(props: SidebarItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let ctx = use_context::<SidebarContext>();
    if let Some(c) = ctx
        && !props.disabled.get_untracked()
    {
        c.seed(props.value.get_untracked());
    }
    let open = move || ctx.is_none_or(|c| c.open.get());
    let selected = move || ctx.is_some_and(|c| props.value.with(|v| c.is(v)));
    let value = props.value;
    let label = props.label;

    nsh_base::tab()
        .selected(selected)
        .disabled(props.disabled)
        .accessibility_label(move || Some(label.get()))
        .on_press(move || {
            if let Some(c) = ctx {
                c.request(value.get_untracked());
            }
        })
        .relative()
        .w_full()
        .min_w(px(0.0))
        .min_h(px(tokens::TOUCH_TARGET))
        .flex_row()
        .items_center()
        .style_with(move |s| {
            if open() {
                s.px(px(tokens::SPACE_3)).gap(px(tokens::SPACE_3))
            } else {
                s.px(px(0.0)).justify_center()
            }
        })
        .cursor_pointer()
        .bg(AdaptiveColor::TRANSPARENT)
        .text_color(move || t.foreground())
        .hover(|s| s.text_color(move || t.accent()))
        .active(|s| press_tilt(s, move || props.disabled.get()))
        .focus_visible(|s| {
            s.outline(px(tokens::BORDER))
                .outline_color(move || t.accent())
        })
        .selected_style(|s| s.bg(AdaptiveColor::TRANSPARENT).text_color(move || t.accent()))
        .disabled_style(|s| s.text_color(move || t.disabled()))
        .child(dynamic(move || {
            props.icon.get().map(|name| {
                icon(name)
                    .size(px(18.0))
                    .text_color(move || {
                        if props.disabled.get() {
                            t.disabled()
                        } else if selected() {
                            t.accent()
                        } else {
                            t.foreground()
                        }
                    })
                    .into_element()
            })
        }))
        .child(when(open, move || {
            typography::body(text(move || label.get()))
                .flex_1()
                .min_w(px(0.0))
                .number_of_lines(1)
                .font_weight(FontWeight::NORMAL)
                .style_when(selected, |s| s.font_weight(FontWeight::BOLD))
                .text_color(move || {
                    if props.disabled.get() {
                        t.disabled()
                    } else if selected() {
                        t.accent()
                    } else {
                        t.foreground()
                    }
                })
        }))
        .child(dynamic(move || {
            if open() {
                props.suffix.get().map(|s| {
                    view()
                        .flex_row()
                        .items_center()
                        .slot(Some(s), |el| el)
                        .into_element()
                })
            } else {
                None
            }
        }))
}

/// Props of [`SidebarHeader`] and [`SidebarFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarPartProps {
    /// Content inside the sidebar header or footer region.
    pub children: Prop<Children>,
}

/// Top header region inside [`Sidebar`].
#[component]
pub fn SidebarHeader(props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .w_full()
        .p(px(tokens::SPACE_3))
        .border_b(px(tokens::BORDER))
        .border_color(move || t.control_border())
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .child(props.children)
}

/// Bottom footer region inside [`Sidebar`].
#[component]
pub fn SidebarFooter(props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .w_full()
        .p(px(tokens::SPACE_3))
        .border_t(px(tokens::BORDER))
        .border_color(move || t.control_border())
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .child(props.children)
}

/// Props of [`SidebarTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarTriggerProps {
    /// Optional accessible label (defaults to `"Toggle navigation"`).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Custom content replacing the default menu icon.
    pub children: Prop<Children>,
}

/// Events emitted by [`SidebarTrigger`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarTriggerEvent {
    /// Trigger button was pressed.
    Press,
}

/// Hamburger / SplitView toggle button that collapses or expands the enclosing [`Sidebar`].
#[component]
pub fn SidebarTrigger(
    props: SidebarTriggerProps,
    cx: Scope<SidebarTriggerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let ctx = use_context::<SidebarContext>();
    let custom = !props.children.get_untracked().is_empty();
    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(move || {
                props
                    .accessibility_label
                    .get()
                    .unwrap_or_else(|| "Toggle navigation".into())
            })
            .focusable(true)
            .cursor_pointer()
            .size(px(tokens::TOUCH_TARGET))
            .flex_row()
            .items_center()
            .justify_center()
            .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
            .active(|s| press_tilt(s, || false))
            .on_press(move || {
                if let Some(c) = ctx {
                    c.toggle_open();
                }
                cx.emit(SidebarTriggerEvent::Press);
            }),
    )
    .child(when(
        move || !custom,
        move || icon(IconName::Menu).size(px(20.0)).text_color(move || t.foreground()),
    ))
    .child(props.children)
}

// ============================================================================
// MasterDetails (Responsive <720px Stacked vs >=720px Split)
// ============================================================================

/// Props of [`MasterDetails`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MasterDetailsProps {
    /// Controlled detail-open state on narrow viewports (`< breakpoint`).
    pub detail_open: Prop<Option<bool>>,
    /// Initial detail-open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_detail_open: Prop<bool>,
    /// Master pane width in split mode (default `300pt`).
    #[prop(default = 300.0)]
    pub master_width: Prop<f32>,
    /// Responsive breakpoint width in points (default `720pt`).
    #[prop(default = 720.0)]
    pub breakpoint: Prop<f32>,
    /// Master list pane slot.
    pub master: Prop<Option<Slot>>,
    /// Detail pane slot.
    pub detail: Prop<Option<Slot>>,
    /// Optional detail header title shown beside the narrow-mode back button.
    pub detail_title: Prop<Option<SharedString>>,
    /// Optional fallback slot rendered in split mode when `detail` is omitted.
    pub empty_detail: Prop<Option<Slot>>,
}

/// Events emitted by [`MasterDetails`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MasterDetailsEvent {
    /// Detail visibility changed on narrow viewports.
    #[args(open)]
    DetailOpenChange(bool),
    /// User pressed the stacked back button to return to the master pane.
    Back,
}

/// Responsive Metro master-details layout: stacked master->detail with back
/// button below `720px`, and side-by-side split pane at `>=720px`.
#[component]
pub fn MasterDetails(
    props: MasterDetailsProps,
    cx: Scope<MasterDetailsEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let width = signal(800.0_f32);
    let own_open = signal(props.default_detail_open.get_untracked());
    let detail_open = computed(move || props.detail_open.get().unwrap_or_else(|| own_open.get()));
    let is_split = computed(move || width.get() >= props.breakpoint.get());

    let detail_motion = motion();
    effect(move || {
        if !is_split.get() && detail_open.get() {
            play_motion(&detail_motion, slide_in(SlideDirection::Right, 36.0));
        }
    });

    let close_detail = move || {
        trigger_wp_layout_spring();
        if props.detail_open.get_untracked().is_none() {
            own_open.set(false);
        }
        cx.emit(MasterDetailsEvent::DetailOpenChange(false));
        cx.emit(MasterDetailsEvent::Back);
    };

    let can_stacked_back = move || !is_split.get_untracked() && detail_open.get_untracked();
    bind_system_back(can_stacked_back, close_detail);
    on_key("escape", move |_| {
        if can_stacked_back() {
            close_detail();
        }
    });

    attach_nav_gestures(
        view()
            .w_full()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .overflow_hidden()
            .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
            .bg(move || t.background())
            .text_color(move || t.foreground()),
        can_stacked_back,
        close_detail,
        || false,
        || {},
    )
        .child(dynamic(move || {
            if is_split.get() {
                view()
                    .size_full()
                    .min_w(px(0.0))
                    .flex_row()
                    .child(
                        view()
                            .w(move || px(props.master_width.get()))
                            .max_w(relative(1.0))
                            .min_w(px(0.0))
                            .flex_shrink_0()
                            .h_full()
                            .border_r(px(tokens::BORDER))
                            .border_color(move || t.control_border())
                            .flex_col()
                            .slot(props.master.get(), |s| s),
                    )
                    .child(
                        view()
                            .flex_1()
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .h_full()
                            .flex_col()
                            .child(dynamic(move || match props.detail.get() {
                                Some(slot) => view()
                                    .w_full()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .min_h(px(0.0))
                                    .flex_col()
                                    .slot(Some(slot), |s| s)
                                    .into_element(),
                                None => view()
                                    .w_full()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .min_h(px(0.0))
                                    .flex_col()
                                    .slot(props.empty_detail.get(), |s| s)
                                    .into_element(),
                            })),
                    )
                    .into_element()
            } else if detail_open.get() {
                view()
                    .size_full()
                    .min_w(px(0.0))
                    .flex_col()
                    .bind_motion(&detail_motion)
                    .child(
                        view()
                            .w_full()
                            .min_w(px(0.0))
                            .h(px(tokens::TOUCH_TARGET))
                            .px(px(tokens::SPACE_3))
                            .bg(move || t.chrome())
                            .border_b(px(tokens::BORDER))
                            .border_color(move || t.control_border())
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label("Back")
                                    .focusable(true)
                                    .cursor_pointer()
                                    .size(px(36.0))
                                    .hit_slop(touch_hit_slop(36.0, 36.0))
                                    .flex_shrink_0()
                                    .flex_row()
                                    .items_center()
                                    .justify_center()
                                    .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
                                    .on_press(close_detail)
                                    .child(
                                        icon(IconName::ArrowLeft)
                                            .size(px(18.0))
                                            .text_color(move || t.foreground()),
                                    ),
                            )
                            .child(dynamic(move || {
                                props.detail_title.get().map(|title| {
                                    typography::body(text(title))
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .number_of_lines(1)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || t.foreground())
                                        .into_element()
                                })
                            })),
                    )
                    .child(
                        view()
                            .w_full()
                            .flex_1()
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .flex_col()
                            .slot(props.detail.get(), |s| s),
                    )
                    .into_element()
            } else {
                view()
                    .size_full()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .flex_col()
                    .slot(props.master.get(), |s| s)
                    .into_element()
            }
        }))
}

// ============================================================================
// TitleBar (Desktop Metro Window Title Bar)
// ============================================================================

/// Props of [`TitleBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TitleBarProps {
    /// Window title shown at the leading edge of the bar.
    pub title: Prop<Option<SharedString>>,
    /// Optional Windows Phone icon before the title.
    pub icon: Prop<Option<IconName>>,
    /// Preserves original casing on `title` (default `true`); set to `false` for uppercase kicker styling.
    #[prop(default = true)]
    pub preserve_case: Prop<bool>,
    /// Interactive actions placed after the title, or full custom bar content when `title` and `icon` are omitted.
    pub children: Prop<Children>,
}

/// Desktop Metro window title bar wrapping `nsh_base::title_bar` with `PhoneChromeBrush`
/// styling, window dragging, and safe insets around platform window buttons.
#[component]
pub fn TitleBar(props: TitleBarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let has_header = props.icon.get_untracked().is_some() || props.title.get_untracked().is_some();
    let has_children = !props.children.get_untracked().is_empty();
    let preserve_case = props.preserve_case;

    let inner = view()
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .px(px(tokens::SPACE_4))
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(tokens::SPACE_3));

    let inner = if has_header {
        inner
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex_row()
                    .items_center()
                    .gap(px(tokens::SPACE_2))
                    .child(dynamic(move || {
                        props.icon.get().map(|name| {
                            icon(name)
                                .size(px(16.0))
                                .flex_shrink_0()
                                .text_color(move || t.accent())
                                .into_element()
                        })
                    }))
                    .child(dynamic(move || {
                        props.title.get().map(|title| {
                            let label = if preserve_case.get() {
                                text(title)
                                    .font_family(tokens::font_body())
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                            } else {
                                typography::kicker(text(title))
                            };
                            label
                                .flex_1()
                                .min_w(px(0.0))
                                .number_of_lines(1)
                                .text_color(move || t.foreground())
                                .into_element()
                        })
                    })),
            )
            .child(when(
                move || has_children,
                move || {
                    view()
                        .flex_shrink_0()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_2))
                        .child(props.children)
                },
            ))
    } else {
        inner.child(props.children)
    };

    base_title_bar()
        .w_full()
        .min_w(px(0.0))
        .min_h(px(36.0))
        .bg(move || t.chrome())
        .text_color(move || t.foreground())
        .border_b_1()
        .border_color(move || t.border())
        .child(inner)
}

// ============================================================================
// Breadcrumb*
// ============================================================================

/// Props of structural breadcrumb containers ([`Breadcrumb`], [`BreadcrumbList`], [`BreadcrumbItem`]).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbPartProps {
    /// Descendant elements.
    pub children: Prop<Children>,
}

/// Navigation landmark for Metro breadcrumbs.
#[component]
pub fn Breadcrumb(props: BreadcrumbPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .w_full()
        .min_w(px(0.0))
        .role(AccessibilityRole::Navigation)
        .label("breadcrumb")
        .child(props.children)
}

/// Wrapping row of breadcrumb items and separators.
#[component]
pub fn BreadcrumbList(props: BreadcrumbPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .w_full()
        .min_w(px(0.0))
        .role(AccessibilityRole::List)
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .text_color(move || t.subtle())
        .child(props.children)
}

/// One step item inside [`BreadcrumbList`].
#[component]
pub fn BreadcrumbItem(props: BreadcrumbPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .min_w(px(0.0))
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_1))
        .child(props.children)
}

/// Props of [`BreadcrumbLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbLinkProps {
    /// Visible link label.
    pub label: Prop<Option<SharedString>>,
    /// Optional target URL or route path.
    pub href: Prop<Option<SharedString>>,
    /// Optional custom link children.
    pub children: Prop<Children>,
}

/// Events emitted by [`BreadcrumbLink`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreadcrumbLinkEvent {
    /// Breadcrumb link was pressed.
    Press,
}

/// Navigable ancestor step inside [`BreadcrumbItem`].
#[component]
pub fn BreadcrumbLink(
    props: BreadcrumbLinkProps,
    cx: Scope<BreadcrumbLinkEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    nsh_base::link()
        .href(props.href)
        .cursor_pointer()
        .text_color(move || t.subtle())
        .hover(|s| s.text_color(move || t.accent()))
        .on_press(move || cx.emit(BreadcrumbLinkEvent::Press))
        .child(dynamic(move || {
            props
                .label
                .get()
                .map(|l| typography::body(text(l)).into_element())
        }))
        .child(props.children)
}

/// Props of [`BreadcrumbPage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbPageProps {
    /// Current page label.
    pub label: Prop<Option<SharedString>>,
    /// Custom content after or instead of `label`.
    pub children: Prop<Children>,
}

/// Current active page indicator at the end of a [`BreadcrumbList`].
#[component]
pub fn BreadcrumbPage(props: BreadcrumbPageProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    typography::body(text(move || props.label.get().unwrap_or_default()))
        .min_w(px(0.0))
        .role(AccessibilityRole::Link)
        .accessibility_state(AccessibilityState {
            disabled: true,
            current: Some(AccessibilityCurrent::Page),
            ..AccessibilityState::default()
        })
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(move || t.accent())
        .child(props.children)
}

/// Props of [`BreadcrumbSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbSeparatorProps {
    /// Separator icon (defaults to `ChevronRight`).
    pub icon: Prop<Option<IconName>>,
    /// Custom separator content replacing the default chevron.
    pub children: Prop<Children>,
}

/// Separator chevron rendered between breadcrumb steps.
#[component]
pub fn BreadcrumbSeparator(
    props: BreadcrumbSeparatorProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let custom = !props.children.get_untracked().is_empty();
    view()
        .accessibility_elements_hidden(true)
        .flex_row()
        .items_center()
        .child(dynamic(move || {
            let name = props
                .icon
                .get()
                .or((!custom).then_some(IconName::ChevronRight))?;
            Some(
                icon(name)
                    .size(px(14.0))
                    .text_color(move || t.dim())
                    .into_element(),
            )
        }))
        .child(props.children)
}

/// Props of [`BreadcrumbEllipsis`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbEllipsisProps {}

/// Collapsed breadcrumb indicator (`...`).
#[component]
pub fn BreadcrumbEllipsis(
    _props: BreadcrumbEllipsisProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .accessibility_elements_hidden(true)
        .size(px(28.0))
        .flex_row()
        .items_center()
        .justify_center()
        .child(
            text("...")
                .text_size(px(tokens::TYPE_BODY))
                .text_color(move || t.subtle()),
        )
}

// ============================================================================
// Pagination*
// ============================================================================

#[derive(Clone, Copy)]
struct PaginationContext {
    page: Memo<u32>,
    page_prop: Prop<Option<u32>>,
    own_page: Signal<u32>,
    total: Prop<u32>,
    disabled: Prop<bool>,
    cx: Scope<PaginationEvent>,
}

impl PaginationContext {
    fn go(self, next: u32) {
        let total = self.total.get_untracked().max(1);
        let clamped = next.clamp(1, total);
        if clamped == untracked(|| self.page.get()) {
            return;
        }
        trigger_wp_layout_spring();
        if self.page_prop.get_untracked().is_none() {
            self.own_page.set(clamped);
        }
        self.cx.emit(PaginationEvent::Change(clamped));
    }
}

/// Props of [`Pagination`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaginationProps {
    /// Controlled current page (`1`-based). When omitted, internal state starts at `defaultPage`.
    pub page: Prop<Option<u32>>,
    /// Initial page when uncontrolled (default `1`).
    #[prop(default = 1)]
    pub default_page: Prop<u32>,
    /// Total number of pages (`>= 1`, default `1`).
    #[prop(default = 1)]
    pub total_pages: Prop<u32>,
    /// Maximum visible page buttons including first and last (default `7`).
    #[prop(default = 7)]
    pub visible_pages: Prop<u32>,
    /// Disables all pagination buttons when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible label for the pagination navigation bar.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Optional composable [`PaginationContent`] children (renders an automatic Metro page bar when empty).
    pub children: Prop<Children>,
}

/// Events emitted by [`Pagination`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaginationEvent {
    /// Selected page number changed (`1`-based).
    #[args(page)]
    Change(u32),
}

fn metro_page_cell(
    label_text: SharedString,
    active: impl Fn() -> bool + Copy + 'static,
    disabled: impl Fn() -> bool + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> View {
    let t = scoped_theme();
    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .focusable(move || !disabled())
            .disabled(disabled)
            .cursor_pointer()
            .hit_slop(touch_hit_slop(36.0, 36.0))
            .min_w(px(36.0))
            .h(px(36.0))
            .px(px(tokens::SPACE_2))
            .border_2()
            .border_color(move || {
                if active() {
                    t.accent()
                } else if disabled() {
                    t.border()
                } else {
                    t.control_border()
                }
            })
            .bg(move || {
                if active() {
                    t.accent()
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .flex_row()
            .items_center()
            .justify_center()
            .hover(move |s| {
                if active() || disabled() {
                    s
                } else {
                    s.bg(move || t.foreground().opacity(0.08))
                }
            })
            .focus_visible(move |s| {
                s.outline(px(tokens::BORDER))
                    .outline_color(move || t.accent())
            })
            .active(move |s| press_tilt(s, disabled))
            .on_press(move || {
                if !disabled() {
                    trigger_haptic(WpHaptic::Selection);
                    on_press();
                }
            }),
    )
    .child(
        typography::body(text(label_text))
            .tabular_nums()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(move || {
                if active() {
                    t.on_accent()
                } else if disabled() {
                    t.disabled()
                } else {
                    t.foreground()
                }
            }),
    )
}

/// Sharp `0px` `2px`-bordered Metro pagination bar supporting both automatic page
/// generation and composable [`PaginationContent`] children.
#[component]
pub fn Pagination(props: PaginationProps, cx: Scope<PaginationEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_page = signal(props.default_page.get_untracked().max(1));
    let active_page = computed(move || {
        let total = props.total_pages.get().max(1);
        props
            .page
            .get()
            .unwrap_or_else(|| own_page.get())
            .clamp(1, total)
    });

    let p_ctx = PaginationContext {
        page: active_page,
        page_prop: props.page,
        own_page,
        total: props.total_pages,
        disabled: props.disabled,
        cx,
    };
    provide_context(p_ctx);
    let go = move |next: u32| p_ctx.go(next);

    let has_children = !props.children.get_untracked().is_empty();
    let swipe_start = signal(None::<(f32, f32)>);

    view()
        .role(AccessibilityRole::Navigation)
        .label(move || {
            props
                .accessibility_label
                .get()
                .unwrap_or_else(|| "Pagination".into())
        })
        .w_full()
        .min_w(px(0.0))
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(tokens::SPACE_1))
        .on_key_down(move |e: &KeyEvent| {
            if props.disabled.get_untracked() {
                return;
            }
            let cur = active_page.get_untracked();
            let total = props.total_pages.get_untracked().max(1);
            match e.key.as_str() {
                "ArrowLeft" if cur > 1 => {
                    trigger_haptic(WpHaptic::Selection);
                    go(cur - 1);
                }
                "ArrowRight" if cur < total => {
                    trigger_haptic(WpHaptic::Selection);
                    go(cur + 1);
                }
                "Home" if cur > 1 => {
                    trigger_haptic(WpHaptic::Selection);
                    go(1);
                }
                "End" if cur < total => {
                    trigger_haptic(WpHaptic::Selection);
                    go(total);
                }
                _ => {}
            }
        })
        .on_touch(move |e: &TouchEvent| {
            if props.disabled.get_untracked() {
                return;
            }
            match e.phase {
                TouchPhase::Start => {
                    if let Some(pt) = e.points.first() {
                        swipe_start.set(Some((pt.location.x.0, pt.location.y.0)));
                    }
                }
                TouchPhase::End => {
                    if let (Some((sx, sy)), Some(pt)) =
                        (swipe_start.get_untracked(), e.points.first())
                    {
                        let dx = pt.location.x.0 - sx;
                        let dy = pt.location.y.0 - sy;
                        if dx.abs() >= 44.0 && dx.abs() > dy.abs() * 1.3 {
                            let cur = active_page.get_untracked();
                            let total = props.total_pages.get_untracked().max(1);
                            if dx < 0.0 && cur < total {
                                trigger_haptic(WpHaptic::Selection);
                                go(cur + 1);
                            } else if dx > 0.0 && cur > 1 {
                                trigger_haptic(WpHaptic::Selection);
                                go(cur - 1);
                            }
                        }
                    }
                    swipe_start.set(None);
                }
                TouchPhase::Cancel => swipe_start.set(None),
                TouchPhase::Move => {}
            }
        })
        .child(if has_children {
            view()
                .w_full()
                .min_w(px(0.0))
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(tokens::SPACE_1))
                .child(props.children)
                .into_element()
        } else {
            view()
                .w_full()
                .min_w(px(0.0))
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(tokens::SPACE_1))
                .child(dynamic(move || {
                    let cur = active_page.get();
                    let total = props.total_pages.get().max(1);
                    let visible = props.visible_pages.get();
                    let items = pagination_items(cur, total, visible);
                    let mut out: Vec<AnyElement> = Vec::new();
                    out.push(
                        metro_page_cell(
                            "<".into(),
                            || false,
                            move || props.disabled.get() || active_page.get() <= 1,
                            move || go(active_page.get_untracked().saturating_sub(1)),
                        )
                        .into_element(),
                    );
                    if items.is_empty() {
                        out.push(
                            metro_page_cell(
                                "1".into(),
                                || true,
                                move || props.disabled.get(),
                                move || go(1),
                            )
                            .into_element(),
                        );
                    } else {
                        for item in items {
                            match item {
                                nsh_base::PaginationItem::Page(n) => {
                                    out.push(
                                        metro_page_cell(
                                            n.to_string().into(),
                                            move || active_page.get() == n,
                                            move || props.disabled.get(),
                                            move || go(n),
                                        )
                                        .into_element(),
                                    );
                                }
                                nsh_base::PaginationItem::Ellipsis(_) => {
                                    out.push(
                                        view()
                                            .size(px(36.0))
                                            .flex_row()
                                            .items_center()
                                            .justify_center()
                                            .child(
                                                typography::body(text("..."))
                                                    .text_color(move || t.subtle()),
                                            )
                                            .into_element(),
                                    );
                                }
                            }
                        }
                    }
                    out.push(
                        metro_page_cell(
                            ">".into(),
                            || false,
                            move || {
                                props.disabled.get()
                                    || active_page.get() >= props.total_pages.get().max(1)
                            },
                            move || go(active_page.get_untracked() + 1),
                        )
                        .into_element(),
                    );
                    out
                }))
                .into_element()
        })
}

/// Props of structural pagination containers ([`PaginationContent`], [`PaginationItem`]).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaginationPartProps {
    /// Child pagination elements.
    pub children: Prop<Children>,
}

/// Row container for composable pagination items.
#[component]
pub fn PaginationContent(props: PaginationPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::List)
        .w_full()
        .min_w(px(0.0))
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(tokens::SPACE_1))
        .child(props.children)
}

/// Wrapper item inside [`PaginationContent`].
#[component]
pub fn PaginationItem(props: PaginationPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view().flex_row().items_center().child(props.children)
}

/// Props of [`PaginationLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaginationLinkProps {
    /// Target page number (`1`-based).
    pub page: Prop<Option<u32>>,
    /// Explicit active highlight override.
    #[prop(default)]
    pub active: Prop<bool>,
    /// Disables the page link when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Label text (defaults to `page` number).
    pub label: Prop<Option<SharedString>>,
}

/// Events emitted by [`PaginationLink`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaginationLinkEvent {
    /// Page button was pressed.
    Press,
}

/// Composable page number button inside [`PaginationItem`].
#[component]
pub fn PaginationLink(
    props: PaginationLinkProps,
    cx: Scope<PaginationLinkEvent>,
) -> impl IntoElement {
    let ctx = use_context::<PaginationContext>();
    let text_lbl = props
        .label
        .get_untracked()
        .or_else(|| props.page.get_untracked().map(|p| p.to_string().into()))
        .unwrap_or_default();
    let is_active = move || {
        props.active.get()
            || props
                .page
                .get()
                .is_some_and(|p| ctx.is_some_and(|c| c.page.get() == p))
    };
    let is_disabled = move || props.disabled.get() || ctx.is_some_and(|c| c.disabled.get());
    metro_page_cell(text_lbl, is_active, is_disabled, move || {
        if let (Some(c), Some(p)) = (ctx, props.page.get_untracked()) {
            c.go(p);
        }
        cx.emit(PaginationLinkEvent::Press);
    })
}

/// Props of [`PaginationPrevious`] and [`PaginationNext`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaginationNavProps {
    /// Optional text label beside the chevron icon.
    pub label: Prop<Option<SharedString>>,
    /// Disables the button when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`PaginationPrevious`] and [`PaginationNext`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaginationNavEvent {
    /// Navigation button was pressed.
    Press,
}

/// Previous-page button for composable [`PaginationContent`].
#[component]
pub fn PaginationPrevious(
    props: PaginationNavProps,
    cx: Scope<PaginationNavEvent>,
) -> impl IntoElement {
    let ctx = use_context::<PaginationContext>();
    let is_disabled = move || {
        props.disabled.get()
            || ctx.is_some_and(|c| c.disabled.get() || c.page.get() <= 1)
    };
    let label = props
        .label
        .get_untracked()
        .unwrap_or_else(|| "prev".into());
    metro_page_cell(label, || false, is_disabled, move || {
        if let Some(c) = ctx {
            c.go(c.page.get_untracked().saturating_sub(1));
        }
        cx.emit(PaginationNavEvent::Press);
    })
}

/// Next-page button for composable [`PaginationContent`].
#[component]
pub fn PaginationNext(
    props: PaginationNavProps,
    cx: Scope<PaginationNavEvent>,
) -> impl IntoElement {
    let ctx = use_context::<PaginationContext>();
    let is_disabled = move || {
        props.disabled.get()
            || ctx.is_some_and(|c| c.disabled.get() || c.page.get() >= c.total.get().max(1))
    };
    let label = props
        .label
        .get_untracked()
        .unwrap_or_else(|| "next".into());
    metro_page_cell(label, || false, is_disabled, move || {
        if let Some(c) = ctx {
            c.go(c.page.get_untracked() + 1);
        }
        cx.emit(PaginationNavEvent::Press);
    })
}

/// Props of [`PaginationEllipsis`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaginationEllipsisProps {}

/// Ellipsis spacer (`...`) for composable [`PaginationContent`].
#[component]
pub fn PaginationEllipsis(
    _props: PaginationEllipsisProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .accessibility_elements_hidden(true)
        .size(px(36.0))
        .flex_row()
        .items_center()
        .justify_center()
        .child(typography::body(text("...")).text_color(move || t.subtle()))
}

// ============================================================================
// Stepper & StepperItem
// ============================================================================

#[derive(Clone, Copy)]
struct StepperContext {
    step: Memo<u32>,
    step_prop: Prop<Option<u32>>,
    own_step: Signal<u32>,
    orientation: Prop<Axis>,
    selectable: Prop<bool>,
    steps: Signal<Vec<u32>>,
    cx: Scope<StepperEvent>,
}

impl StepperContext {
    fn select(self, next: u32) {
        trigger_wp_layout_spring();
        if self.step_prop.get_untracked().is_none() {
            self.own_step.set(next);
        }
        self.cx.emit(StepperEvent::Change(next));
    }
}

/// Props of [`Stepper`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepperProps {
    /// Controlled active step number (`1`-based).
    pub step: Prop<Option<u32>>,
    /// Initial active step when uncontrolled (default `1`).
    #[prop(default = 1)]
    pub default_step: Prop<u32>,
    /// Layout orientation: `"horizontal"` (default) or `"vertical"`.
    #[prop(default = Axis::Horizontal)]
    pub orientation: Prop<Axis>,
    /// Allows tapping completed steps to navigate back to them (default `false`).
    #[prop(default)]
    pub selectable: Prop<bool>,
    /// [`StepperItem`] steps in order.
    pub children: Prop<Children>,
}

/// Events emitted by [`Stepper`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StepperEvent {
    /// Active step changed by tapping a selectable step.
    #[args(step)]
    Change(u32),
}

/// Sharp `0px` Metro step wizard indicator showing completed, current, upcoming,
/// and invalid steps horizontally or vertically.
#[component]
pub fn Stepper(props: StepperProps, cx: Scope<StepperEvent>) -> impl IntoElement {
    let own_step = signal(props.default_step.get_untracked().max(1));
    let active_step = computed(move || props.step.get().unwrap_or_else(|| own_step.get()).max(1));
    let steps = signal(Vec::<u32>::new());

    let s_ctx = StepperContext {
        step: active_step,
        step_prop: props.step,
        own_step,
        orientation: props.orientation,
        selectable: props.selectable,
        steps,
        cx,
    };
    provide_context(s_ctx);

    view()
        .role(AccessibilityRole::Group)
        .w_full()
        .min_w(px(0.0))
        .on_key_down(move |e: &KeyEvent| {
            if !props.selectable.get_untracked() {
                return;
            }
            let prev_key = matches!(e.key.as_str(), "ArrowLeft" | "ArrowUp");
            let cur = active_step.get_untracked();
            if prev_key && cur > 1 {
                trigger_haptic(WpHaptic::Selection);
                s_ctx.select(cur - 1);
            } else if e.key.as_str() == "Home" && cur > 1 {
                trigger_haptic(WpHaptic::Selection);
                s_ctx.select(1);
            }
        })
        .style_with(move |s| {
            if props.orientation.get() == Axis::Vertical {
                s.flex_col()
            } else {
                s.flex_row().items_start()
            }
        })
        .child(props.children)
}

/// Props of [`StepperItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepperItemProps {
    /// `1`-based step number in the [`Stepper`].
    pub step: Prop<u32>,
    /// Optional icon shown inside the step indicator box instead of the step number.
    pub icon: Prop<Option<IconName>>,
    /// Optional secondary description below the step title.
    pub description: Prop<Option<SharedString>>,
    /// Marks the step as invalid with `danger` accent styling.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Step title text or custom children.
    pub children: Prop<Children>,
}

/// Single step entry inside [`Stepper`].
#[component]
pub fn StepperItem(props: StepperItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let ctx = use_context::<StepperContext>();
    let step_num = props.step.get_untracked();
    if let Some(c) = ctx {
        c.steps.update(|list| {
            if !list.contains(&step_num) {
                list.push(step_num);
            }
        });
        let rm_steps = c.steps;
        cleanup(move || {
            if let Some(mut list) = untracked(|| rm_steps.try_get()) {
                list.retain(|&s| s != step_num);
                rm_steps.try_set(list);
            }
        });
    }

    let is_vertical = move || ctx.is_some_and(|c| c.orientation.get() == Axis::Vertical);
    let is_done = move || ctx.is_some_and(|c| props.step.get() < c.step.get());
    let is_current = move || ctx.is_some_and(|c| props.step.get() == c.step.get());
    let is_last = move || {
        ctx.is_none_or(|c| {
            let max_s = c.steps.with(|v| v.iter().copied().max().unwrap_or(step_num));
            props.step.get() >= max_s
        })
    };
    let can_press = move || ctx.is_some_and(|c| c.selectable.get()) && is_done();

    let box_indicator = view()
        .size(px(28.0))
        .flex_shrink_0()
        .border_2()
        .border_color(move || {
            if props.invalid.get() {
                t.danger()
            } else if is_done() || is_current() {
                t.accent()
            } else {
                t.control_border()
            }
        })
        .bg(move || {
            if props.invalid.get() {
                t.danger()
            } else if is_done() || is_current() {
                t.accent()
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .flex_row()
        .items_center()
        .justify_center()
        .child(dynamic(move || {
            if props.invalid.get() {
                icon(IconName::Close)
                    .size(px(14.0))
                    .text_color(move || t.on_accent())
                    .into_element()
            } else if is_done() {
                icon(IconName::Check)
                    .size(px(14.0))
                    .text_color(move || t.on_accent())
                    .into_element()
            } else if let Some(ic) = props.icon.get() {
                icon(ic)
                    .size(px(14.0))
                    .text_color(move || {
                        if is_current() {
                            t.on_accent()
                        } else {
                            t.foreground()
                        }
                    })
                    .into_element()
            } else {
                typography::caption(text(move || props.step.get().to_string()))
                    .tabular_nums()
                    .font_weight(FontWeight::BOLD)
                    .text_color(move || {
                        if is_current() {
                            t.on_accent()
                        } else {
                            t.foreground()
                        }
                    })
                    .into_element()
            }
        }));

    let trigger = view()
        .role(move || {
            if can_press() {
                AccessibilityRole::Button
            } else {
                AccessibilityRole::None
            }
        })
        .focusable(can_press)
        .hit_slop(touch_hit_slop(28.0, 28.0))
        .focus_visible(move |s| {
            s.outline(px(tokens::BORDER))
                .outline_color(move || t.accent())
        })
        .cursor(move || {
            if can_press() {
                Cursor::Pointer
            } else {
                Cursor::Default
            }
        })
        .min_w(px(0.0))
        .flex_row()
        .items_start()
        .gap(px(tokens::SPACE_2))
        .style_with(move |s| {
            if is_vertical() {
                s.w_full()
            } else {
                s.flex_shrink(1.0)
            }
        })
        .on_press(move || {
            if let Some(c) = ctx
                && can_press()
            {
                trigger_haptic(WpHaptic::Selection);
                c.select(props.step.get_untracked());
            }
        })
        .child(box_indicator)
        .child(
            view()
                .min_w(px(0.0))
                .flex_col()
                .gap(px(2.0))
                .style_with(move |s| {
                    if is_vertical() {
                        s.flex_1()
                    } else {
                        s.flex_shrink(1.0)
                    }
                })
                .children_each(props.children, move |child, _| {
                    typography::label_or_as_is(child, move || {
                        typography::body(text(""))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || t.foreground())
                    })
                })
                .child(dynamic(move || {
                    props.description.get().map(|d| {
                        typography::caption(text(d))
                            .text_color(move || t.subtle())
                            .into_element()
                    })
                })),
        );

    let connector = when(
        move || !is_last(),
        move || {
            view()
                .bg(move || if is_done() { t.accent() } else { t.border() })
                .style_with(move |s| {
                    if is_vertical() {
                        s.w(px(2.0))
                            .h(px(tokens::SPACE_4))
                            .ml(px(13.0))
                            .my(px(tokens::SPACE_1))
                    } else {
                        s.flex_1()
                            .min_w(px(8.0))
                            .h(px(2.0))
                            .mt(px(13.0))
                            .mx(px(tokens::SPACE_1))
                    }
                })
        },
    );

    view()
        .min_w(px(0.0))
        .style_with(move |s| {
            if is_vertical() {
                s.w_full().flex_col()
            } else if is_last() {
                s.max_w(relative(1.0)).flex_row().items_start().flex_shrink(1.0)
            } else {
                s.flex_row().items_start().flex_1()
            }
        })
        .child(trigger)
        .child(connector)
}

// ============================================================================
// Menubar*
// ============================================================================

/// Visual intent of a menu item inside [`Menubar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum MenuItemVariant {
    /// Standard menu item.
    #[default]
    Default,
    /// Destructive red-tinted action item.
    Destructive,
}

#[derive(Clone, Copy)]
struct MenubarRadioContext {
    value: Prop<Option<SharedString>>,
    own: Signal<Option<SharedString>>,
    cx: Scope<MenubarRadioGroupEvent>,
}

impl MenubarRadioContext {
    fn select(self, next: SharedString) {
        if self.value.get_untracked().is_none() {
            self.own.set(Some(next.clone()));
        }
        self.cx.emit(MenubarRadioGroupEvent::Change(next));
    }
}

/// Props of [`Menubar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarProps {
    /// [`MenubarMenu`] children laid out horizontally.
    pub children: Prop<Children>,
}

/// Sharp `0px` Metro horizontal menu bar built on `nsh_base::toolbar`.
#[component]
pub fn Menubar(props: MenubarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    toolbar()
        .w_full()
        .min_w(px(0.0))
        .min_h(px(36.0))
        .px(px(tokens::SPACE_1))
        .gap(px(tokens::SPACE_1))
        .flex_row()
        .flex_wrap()
        .items_center()
        .bg(move || t.chrome())
        .border_b(px(tokens::BORDER))
        .border_color(move || t.control_border())
        .child(props.children)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MenubarPhase {
    Trigger,
    Content,
}

#[derive(Clone, Copy)]
struct MenubarPhaseCtx {
    phase: MenubarPhase,
    open: Option<Prop<bool>>,
}

#[derive(Debug, Clone, PartialEq, Props)]
struct MenubarTriggerHostProps {
    #[prop(default)]
    open: Prop<bool>,
    children: Prop<Children>,
}

#[component]
fn MenubarTriggerHost(props: MenubarTriggerHostProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(MenubarPhaseCtx {
        phase: MenubarPhase::Trigger,
        open: Some(props.open),
    });
    view().flex_row().items_center().child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
struct MenubarContentHostProps {
    children: Prop<Children>,
}

#[component]
fn MenubarContentHost(props: MenubarContentHostProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(MenubarPhaseCtx {
        phase: MenubarPhase::Content,
        open: None,
    });
    view().flex_col().child(props.children)
}

/// Props of [`MenubarMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarMenuProps {
    /// Trigger label (optional when using an explicit [`MenubarTrigger`] child or `trigger` slot).
    pub label: Prop<Option<SharedString>>,
    /// Optional explicit trigger slot rendered on the menubar.
    pub trigger: Prop<Option<Slot>>,
    /// Controlled open state of the menu popup.
    pub open: Prop<Option<bool>>,
    /// Menu items (or [`MenubarTrigger`] + [`MenubarContent`]).
    pub children: Prop<Children>,
}

/// Events emitted by [`MenubarMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenubarMenuEvent {
    /// Menu open state changed.
    #[args(open)]
    OpenChange(bool),
}

/// Single dropdown menu entry inside [`Menubar`].
#[component]
pub fn MenubarMenu(props: MenubarMenuProps, cx: Scope<MenubarMenuEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let open = signal(false);
    let is_open = computed(move || open.get() || props.open.get() == Some(true));

    let trigger_host = view().child(dynamic(move || {
        if let Some(slot) = props.trigger.get() {
            slot.element().into_element()
        } else if let Some(lbl) = props.label.get() {
            view()
                .px(px(tokens::SPACE_3))
                .py(px(tokens::SPACE_1))
                .cursor_pointer()
                .bg(move || {
                    if is_open.get() {
                        t.accent()
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                })
                .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
                .child(
                    typography::body(text(lbl))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || {
                            if is_open.get() {
                                t.on_accent()
                            } else {
                                t.foreground()
                            }
                        }),
                )
                .into_element()
        } else {
            menubar_trigger_host()
                .open(move || is_open.get())
                .child(props.children)
                .into_element()
        }
    }));

    menu()
        .open(props.open)
        .align(Align::Start)
        .offset(px(4.0))
        .popup_style(move |s: StyleRefinement| {
            s.min_w(px(192.0))
                .p(px(tokens::SPACE_1))
                .bg(move || t.chrome())
                .border_2()
                .border_color(move || t.control_border())
                .text_color(move || t.foreground())
        })
        .on_open_change(move |e: &MenuEvent| {
            if let MenuEvent::OpenChange(now, _) = e {
                open.set(*now);
                cx.emit(MenubarMenuEvent::OpenChange(*now));
            }
        })
        .trigger(trigger_host)
        .child(menubar_content_host().child(props.children))
}

/// Props of [`MenubarTrigger`] and [`MenubarContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarSlotProps {
    /// Content inside the trigger or menu content wrapper.
    pub children: Prop<Children>,
}

/// Wrapper component for explicit trigger markup inside [`MenubarMenu`].
#[component]
pub fn MenubarTrigger(props: MenubarSlotProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let ctx = use_context::<MenubarPhaseCtx>();
    let in_content = ctx.is_some_and(|c| c.phase == MenubarPhase::Content);
    let is_open = move || ctx.and_then(|c| c.open).is_some_and(|o| o.get());
    view().child(dynamic(move || {
        if in_content {
            None
        } else {
            Some(
                view()
                    .flex_row()
                    .items_center()
                    .px(px(tokens::SPACE_3))
                    .py(px(tokens::SPACE_1))
                    .cursor_pointer()
                    .bg(move || {
                        if is_open() {
                            t.accent()
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
                    .text_color(move || {
                        if is_open() {
                            t.on_accent()
                        } else {
                            t.foreground()
                        }
                    })
                    .child(props.children)
                    .into_element(),
            )
        }
    }))
}

/// Wrapper component for menu items inside [`MenubarMenu`].
#[component]
pub fn MenubarContent(props: MenubarSlotProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let ctx = use_context::<MenubarPhaseCtx>();
    let in_trigger = ctx.is_some_and(|c| c.phase == MenubarPhase::Trigger);
    view().child(dynamic(move || {
        if in_trigger {
            None
        } else {
            Some(
                view()
                    .flex_col()
                    .gap(px(2.0))
                    .child(props.children)
                    .into_element(),
            )
        }
    }))
}

/// Props of [`MenubarItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarItemProps {
    /// Item label text.
    pub label: Prop<Option<SharedString>>,
    /// Optional leading icon.
    pub icon: Prop<Option<IconName>>,
    /// Indents label to align with checkable items.
    #[prop(default)]
    pub inset: Prop<bool>,
    /// Visual variant (`"default"` or `"destructive"`).
    #[prop(default)]
    pub variant: Prop<MenuItemVariant>,
    /// Disables selection when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Trailing shortcut or custom children.
    pub children: Prop<Children>,
}

/// Events emitted by [`MenubarItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenubarItemEvent {
    /// Item was selected.
    Select,
}

/// Actionable item inside [`MenubarMenu`].
#[component]
pub fn MenubarItem(props: MenubarItemProps, cx: Scope<MenubarItemEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let is_destructive = move || props.variant.get() == MenuItemVariant::Destructive;
    menu_item()
        .disabled(props.disabled)
        .destructive(is_destructive)
        .on_select(move || cx.emit(MenubarItemEvent::Select))
        .w_full()
        .min_h(px(32.0))
        .px(px(tokens::SPACE_2))
        .style_when(move || props.inset.get(), |s| s.pl(px(28.0)))
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .cursor_pointer()
        .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
        .disabled_style(|s| s.text_color(move || t.disabled()))
        .child(dynamic(move || {
            props.icon.get().map(|ic| {
                icon(ic)
                    .size(px(14.0))
                    .text_color(move || {
                        if is_destructive() {
                            t.danger()
                        } else {
                            t.foreground()
                        }
                    })
                    .into_element()
            })
        }))
        .child(dynamic(move || {
            props.label.get().map(|lbl| {
                typography::body(text(lbl))
                    .flex_1()
                    .min_w(px(0.0))
                    .text_color(move || {
                        if props.disabled.get() {
                            t.disabled()
                        } else if is_destructive() {
                            t.danger()
                        } else {
                            t.foreground()
                        }
                    })
                    .into_element()
            })
        }))
        .child(props.children)
}

/// Props of [`MenubarCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarCheckboxItemProps {
    /// Item label text.
    pub label: Prop<Option<SharedString>>,
    /// Controlled checked state.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Disables toggling when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Additional content after the label.
    pub children: Prop<Children>,
}

/// Events emitted by [`MenubarCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenubarCheckboxItemEvent {
    /// Checkbox item toggled; carries the requested next boolean value.
    #[args(checked)]
    CheckedChange(bool),
}

/// Checkable menu item inside [`MenubarMenu`].
#[component]
pub fn MenubarCheckboxItem(
    props: MenubarCheckboxItemProps,
    cx: Scope<MenubarCheckboxItemEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let checked = props.checked;
    menu_item()
        .checked(move || Some(checked.get()))
        .disabled(props.disabled)
        .on_select(move || cx.emit(MenubarCheckboxItemEvent::CheckedChange(!checked.get_untracked())))
        .w_full()
        .min_h(px(32.0))
        .px(px(tokens::SPACE_2))
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .cursor_pointer()
        .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
        .child(
            view()
                .w(px(16.0))
                .flex_row()
                .items_center()
                .justify_center()
                .child(when(
                    move || checked.get(),
                    move || icon(IconName::Check).size(px(14.0)).text_color(move || t.accent()),
                )),
        )
        .child(dynamic(move || {
            props.label.get().map(|lbl| {
                typography::body(text(lbl))
                    .flex_1()
                    .min_w(px(0.0))
                    .text_color(move || t.foreground())
                    .into_element()
            })
        }))
        .child(props.children)
}

/// Props of [`MenubarRadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarRadioGroupProps {
    /// Controlled selected radio value.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// [`MenubarRadioItem`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`MenubarRadioGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenubarRadioGroupEvent {
    /// Selected radio value changed.
    #[args(value)]
    Change(SharedString),
}

/// Exclusive selection group for [`MenubarRadioItem`]s.
#[component]
pub fn MenubarRadioGroup(
    props: MenubarRadioGroupProps,
    cx: Scope<MenubarRadioGroupEvent>,
) -> impl IntoElement {
    let own = signal(props.default_value.get_untracked());
    provide_context(MenubarRadioContext {
        value: props.value,
        own,
        cx,
    });
    view().role(AccessibilityRole::Group).flex_col().child(props.children)
}

/// Props of [`MenubarRadioItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarRadioItemProps {
    /// Value identifying this choice within [`MenubarRadioGroup`].
    pub value: Prop<Option<SharedString>>,
    /// Visible item label.
    pub label: Prop<Option<SharedString>>,
    /// Direct checked override when used outside [`MenubarRadioGroup`].
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Disables selection when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Additional trailing content.
    pub children: Prop<Children>,
}

/// Events emitted by [`MenubarRadioItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenubarRadioItemEvent {
    /// Radio item was selected.
    Select,
}

/// Radio choice item inside [`MenubarRadioGroup`].
#[component]
pub fn MenubarRadioItem(
    props: MenubarRadioItemProps,
    cx: Scope<MenubarRadioItemEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let group = use_context::<MenubarRadioContext>();
    let is_checked = move || {
        if let (Some(g), Some(val)) = (group, props.value.get()) {
            g.value.get().or_else(|| g.own.get()).as_ref() == Some(&val)
        } else {
            props.checked.get()
        }
    };
    menu_item()
        .role(Some(AccessibilityRole::MenuItemRadio))
        .checked(move || Some(is_checked()))
        .disabled(props.disabled)
        .on_select(move || {
            if let (Some(g), Some(val)) = (group, props.value.get_untracked()) {
                g.select(val);
            }
            cx.emit(MenubarRadioItemEvent::Select);
        })
        .w_full()
        .min_h(px(32.0))
        .px(px(tokens::SPACE_2))
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .cursor_pointer()
        .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
        .child(
            view()
                .w(px(16.0))
                .flex_row()
                .items_center()
                .justify_center()
                .child(when(
                    is_checked,
                    move || view().size(px(8.0)).rounded_full().bg(move || t.accent()),
                )),
        )
        .child(dynamic(move || {
            props.label.get().map(|lbl| {
                typography::body(text(lbl))
                    .flex_1()
                    .min_w(px(0.0))
                    .text_color(move || t.foreground())
                    .into_element()
            })
        }))
        .child(props.children)
}

/// Props of [`MenubarLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarLabelProps {
    /// Section heading text.
    pub label: Prop<SharedString>,
    /// Indents label to match checkable items.
    #[prop(default)]
    pub inset: Prop<bool>,
}

/// Non-interactive section label inside [`MenubarMenu`].
#[component]
pub fn MenubarLabel(props: MenubarLabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    typography::kicker(text(move || props.label.get()))
        .px(px(tokens::SPACE_2))
        .py(px(tokens::SPACE_1))
        .style_when(move || props.inset.get(), |s| s.pl(px(28.0)))
        .text_color(move || t.subtle())
}

/// Props of [`MenubarSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarSeparatorProps {}

/// Hairline divider inside [`MenubarMenu`].
#[component]
pub fn MenubarSeparator(_props: MenubarSeparatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    menu_separator()
        .w_full()
        .h(px(tokens::HAIRLINE))
        .my(px(tokens::SPACE_1))
        .bg(move || t.border())
}

/// Props of [`MenubarShortcut`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarShortcutProps {
    /// Keybinding hint text (e.g. `"Ctrl+S"`).
    pub keys: Prop<SharedString>,
}

/// Keyboard shortcut hint aligned to the trailing edge of a [`MenubarItem`].
#[component]
pub fn MenubarShortcut(props: MenubarShortcutProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view().flex_1().flex_row().justify_end().child(
        typography::caption(text(move || props.keys.get()))
            .font_family(tokens::font_mono())
            .text_color(move || t.subtle()),
    )
}

// ============================================================================
// NavigationMenu*
// ============================================================================

/// Props of [`NavigationMenu`] and [`NavigationMenuList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuPartProps {
    /// Child navigation menu items.
    pub children: Prop<Children>,
}

/// Top-level Metro horizontal navigation landmark.
#[component]
pub fn NavigationMenu(props: NavigationMenuPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Navigation)
        .max_w(relative(1.0))
        .min_w(px(0.0))
        .flex_row()
        .flex_wrap()
        .items_center()
        .child(props.children)
}

/// Horizontal row of [`NavigationMenuItem`] entries.
#[component]
pub fn NavigationMenuList(
    props: NavigationMenuPartProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Menubar)
        .max_w(relative(1.0))
        .min_w(px(0.0))
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(tokens::SPACE_1))
        .child(props.children)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NavMenuPhase {
    InlineOrTrigger,
    Popup,
}

#[derive(Clone, Copy)]
struct NavMenuStateCtx {
    open: Memo<bool>,
    has_content: Signal<bool>,
}

#[derive(Clone, Copy)]
struct NavMenuPhaseCtx {
    phase: NavMenuPhase,
    open: Option<Memo<bool>>,
    has_content: Option<Signal<bool>>,
}

#[derive(Debug, Clone, PartialEq, Props)]
struct NavMenuHostProps {
    children: Prop<Children>,
}

#[component]
fn NavMenuTriggerHost(props: NavMenuHostProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let state = use_context::<NavMenuStateCtx>();
    provide_context(NavMenuPhaseCtx {
        phase: NavMenuPhase::InlineOrTrigger,
        open: state.map(|s| s.open),
        has_content: state.map(|s| s.has_content),
    });
    view().flex_row().items_center().child(props.children)
}

#[component]
fn NavMenuContentHost(props: NavMenuHostProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let state = use_context::<NavMenuStateCtx>();
    provide_context(NavMenuPhaseCtx {
        phase: NavMenuPhase::Popup,
        open: state.map(|s| s.open),
        has_content: state.map(|s| s.has_content),
    });
    view().flex_col().child(props.children)
}

/// Props of [`NavigationMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuItemProps {
    /// Trigger label; when omitted, `children` compose [`NavigationMenuTrigger`]+[`NavigationMenuContent`] or a direct [`NavigationMenuLink`].
    pub label: Prop<Option<SharedString>>,
    /// Optional explicit trigger slot.
    pub trigger: Prop<Option<Slot>>,
    /// Controlled open state of the dropdown popover.
    pub open: Prop<Option<bool>>,
    /// Dropdown content or direct link child.
    pub children: Prop<Children>,
}

/// Events emitted by [`NavigationMenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavigationMenuItemEvent {
    /// Dropdown popover open state changed.
    #[args(open)]
    OpenChange(bool),
}

/// Navigation menu item with optional popover dropdown flyout.
#[component]
pub fn NavigationMenuItem(
    props: NavigationMenuItemProps,
    cx: Scope<NavigationMenuItemEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let open = signal(false);
    let has_content = signal(false);
    let label = props.label;
    let trigger = props.trigger;
    let children = props.children;
    let is_open = computed(move || open.get() || props.open.get() == Some(true));
    provide_context(NavMenuStateCtx {
        open: is_open,
        has_content,
    });

    let make_popover = move |trigger_el: AnyElement| {
        popover()
            .open(props.open)
            .placement(Placement::Bottom)
            .align(Align::Start)
            .offset(px(6.0))
            .popup_style(move |s: StyleRefinement| {
                s.p(px(tokens::SPACE_2))
                    .bg(move || t.chrome())
                    .border_2()
                    .border_color(move || t.control_border())
                    .text_color(move || t.foreground())
            })
            .on_open_change(move |e: &PopoverEvent| {
                if let PopoverEvent::OpenChange(now, _) = e {
                    if props.open.get_untracked().is_none() {
                        open.set(*now);
                    }
                    cx.emit(NavigationMenuItemEvent::OpenChange(*now));
                }
            })
            .trigger(trigger_el)
            .child(nav_menu_content_host().child(children))
            .into_element()
    };

    view().child(dynamic(move || {
        if let Some(slot) = trigger.get() {
            return make_popover(slot.element().into_element());
        }
        if let Some(lbl) = label.get() {
            let lbl_trigger = transition_colors(
                view()
                    .px(px(tokens::SPACE_3))
                    .py(px(tokens::SPACE_2))
                    .flex_row()
                    .items_center()
                    .gap(px(tokens::SPACE_1))
                    .cursor_pointer()
                    .bg(AdaptiveColor::TRANSPARENT)
                    .hover(|s| s.text_color(move || t.accent())),
            )
            .child(
                typography::body(text(lbl))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || {
                        if is_open.get() {
                            t.accent()
                        } else {
                            t.foreground()
                        }
                    }),
            )
            .child(
                icon(IconName::ChevronDown)
                    .size(px(14.0))
                    .rotate(move || if is_open.get() { deg(180.0) } else { deg(0.0) })
                    .text_color(move || {
                        if is_open.get() {
                            t.accent()
                        } else {
                            t.subtle()
                        }
                    }),
            )
            .into_element();
            return make_popover(lbl_trigger);
        }
        if has_content.get() {
            make_popover(nav_menu_trigger_host().child(children).into_element())
        } else {
            nav_menu_trigger_host().child(children).into_element()
        }
    }))
}

/// Trigger wrapper inside [`NavigationMenuItem`].
#[component]
pub fn NavigationMenuTrigger(
    props: NavigationMenuPartProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let ctx = use_context::<NavMenuPhaseCtx>();
    let in_popup = ctx.is_some_and(|c| c.phase == NavMenuPhase::Popup);
    let is_open = move || ctx.and_then(|c| c.open).is_some_and(|o| o.get());
    view().child(dynamic(move || {
        if in_popup {
            None
        } else {
            Some(
                transition_colors(
                    view()
                        .px(px(tokens::SPACE_3))
                        .py(px(tokens::SPACE_2))
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_1))
                        .cursor_pointer()
                        .bg(AdaptiveColor::TRANSPARENT)
                        .text_color(move || {
                            if is_open() {
                                t.accent()
                            } else {
                                t.foreground()
                            }
                        })
                        .hover(|s| s.text_color(move || t.accent())),
                )
                .child(props.children)
                .child(
                    icon(IconName::ChevronDown)
                        .size(px(14.0))
                        .rotate(move || if is_open() { deg(180.0) } else { deg(0.0) })
                        .text_color(move || {
                            if is_open() {
                                t.accent()
                            } else {
                                t.subtle()
                            }
                        }),
                )
                .into_element(),
            )
        }
    }))
}

/// Content wrapper inside [`NavigationMenuItem`].
#[component]
pub fn NavigationMenuContent(
    props: NavigationMenuPartProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let ctx = use_context::<NavMenuPhaseCtx>();
    let in_trigger = ctx.is_some_and(|c| c.phase == NavMenuPhase::InlineOrTrigger);
    if in_trigger && let Some(Some(sig)) = ctx.map(|c| c.has_content) {
        sig.set(true);
    }
    view().child(dynamic(move || {
        if in_trigger {
            None
        } else {
            Some(
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_1))
                    .child(props.children)
                    .into_element(),
            )
        }
    }))
}

/// Props of [`NavigationMenuLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuLinkProps {
    /// Marks this link as currently active.
    #[prop(default)]
    pub active: Prop<bool>,
    /// Optional screen reader label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Link label or rich content.
    pub children: Prop<Children>,
}

/// Events emitted by [`NavigationMenuLink`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavigationMenuLinkEvent {
    /// Navigation link was pressed.
    Select,
}

/// Navigable link inside [`NavigationMenu`] or [`NavigationMenuContent`].
#[component]
pub fn NavigationMenuLink(
    props: NavigationMenuLinkProps,
    cx: Scope<NavigationMenuLinkEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    transition_colors(
        view()
            .role(AccessibilityRole::Link)
            .optional_label(props.accessibility_label)
            .focusable(true)
            .cursor_pointer()
            .p(px(tokens::SPACE_2))
            .bg(AdaptiveColor::TRANSPARENT)
            .text_color(move || {
                if props.active.get() {
                    t.accent()
                } else {
                    t.foreground()
                }
            })
            .hover(|s| s.text_color(move || t.accent()))
            .active(|s| press_tilt(s, || false))
            .on_press(move || cx.emit(NavigationMenuLinkEvent::Select)),
    )
    .child(props.children)
}

pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<NavigationFrame>()
        .register::<Tabs>()
        .register::<TabsList>()
        .register::<TabsTrigger>()
        .register::<TabsContent>()
        .register::<Tab>()
        .register::<Sidebar>()
        .register::<SidebarSection>()
        .register::<SidebarItem>()
        .register::<SidebarHeader>()
        .register::<SidebarFooter>()
        .register::<SidebarTrigger>()
        .register::<MasterDetails>()
        .register::<TitleBar>()
        .register::<Breadcrumb>()
        .register::<BreadcrumbList>()
        .register::<BreadcrumbItem>()
        .register::<BreadcrumbLink>()
        .register::<BreadcrumbPage>()
        .register::<BreadcrumbSeparator>()
        .register::<BreadcrumbEllipsis>()
        .register::<Pagination>()
        .register::<PaginationContent>()
        .register::<PaginationItem>()
        .register::<PaginationLink>()
        .register::<PaginationPrevious>()
        .register::<PaginationNext>()
        .register::<PaginationEllipsis>()
        .register::<Stepper>()
        .register::<StepperItem>()
        .register::<Menubar>()
        .register::<MenubarMenu>()
        .register::<MenubarTrigger>()
        .register::<MenubarContent>()
        .register::<MenubarItem>()
        .register::<MenubarSeparator>()
        .register::<MenubarShortcut>()
        .register::<MenubarCheckboxItem>()
        .register::<MenubarRadioGroup>()
        .register::<MenubarRadioItem>()
        .register::<MenubarLabel>()
        .register::<NavigationMenu>()
        .register::<NavigationMenuList>()
        .register::<NavigationMenuItem>()
        .register::<NavigationMenuTrigger>()
        .register::<NavigationMenuContent>()
        .register::<NavigationMenuLink>();
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    use super::*;
    use crate::ui::actions::button;

    fn start_phone(root: impl Into<nsh_engine::App>) -> Headless {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(360.0), px(640.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(root)
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();
        app
    }

    #[component]
    fn NavFrameInner() -> impl IntoElement {
        let nav = use_wp_nav().expect("NavigationFrame provides WpNavController");
        let n_cur = nav.clone();
        let n_push = nav.clone();
        let n_swivel = nav.clone();
        let n_replace = nav.clone();
        let n_pop = nav.clone();
        let n_home = nav.clone();
        view()
            .p(px(tokens::SPACE_3))
            .gap(px(tokens::SPACE_2))
            .child(text(move || {
                format!("route={} depth={}", n_cur.current(), n_cur.depth())
            }))
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(tokens::SPACE_2))
                    .child(button("PushDetails").on_press(move || n_push.push("details")))
                    .child(button("PushSwivel").on_press(move || {
                        n_swivel.push_with("modal", WpTransition::Swivel);
                    }))
                    .child(button("ReplaceFinal").on_press(move || n_replace.replace("final")))
                    .child(button("PopBack").on_press(move || {
                        n_pop.pop();
                    }))
                    .child(button("GoHome").on_press(move || n_home.go_home())),
            )
    }

    #[component]
    fn ControlledNavView() -> impl IntoElement {
        let nav = use_wp_nav().expect("NavigationFrame provides WpNavController");
        text(move || format!("cview={}", nav.current()))
    }

    #[component]
    fn NavFrameHarness() -> impl IntoElement {
        crate::init();
        let controlled = signal(SharedString::from("c_home"));
        view()
            .size_full()
            .flex_col()
            .child(
                navigation_frame()
                    .default_route("home")
                    .transition(WpTransition::Turnstile)
                    .child(nav_frame_inner()),
            )
            .child(
                view()
                    .p(px(tokens::SPACE_2))
                    .gap(px(tokens::SPACE_2))
                    .child(text(move || format!("ctrl={}", controlled.get())))
                    .child(button("CtrlPush").on_press(move || controlled.set("c_next".into())))
                    .child(button("CtrlBack").on_press(move || controlled.set("c_home".into())))
                    .child(
                        navigation_frame()
                            .route(move || Some(controlled.get()))
                            .transition(WpTransition::Turnstile)
                            .child(controlled_nav_view()),
                    ),
            )
    }

    #[test]
    fn navigation_frame_bidirectional_turnstile_and_swivel_transitions() {
        let mut app = start_phone(nsh_testing::windowed_root::<NavFrameHarness>());
        app.wait_for("text:route=home depth=1").unwrap();
        app.wait_for("text:cview=c_home").unwrap();

        // Forward push (Turnstile -> turnstile_forward_in, origin_left)
        app.press("role:button[PushDetails]").unwrap();
        app.wait_for("text:route=details depth=2").unwrap();
        app.run_for(Duration::from_millis(350)).unwrap();

        // Push with explicit Swivel transition (origin_top)
        app.press("role:button[PushSwivel]").unwrap();
        app.wait_for("text:route=modal depth=3").unwrap();
        app.run_for(Duration::from_millis(280)).unwrap();

        // Forward replace
        app.press("role:button[ReplaceFinal]").unwrap();
        app.wait_for("text:route=final depth=3").unwrap();
        app.run_for(Duration::from_millis(350)).unwrap();

        // Back pop (Turnstile -> turnstile_back_in)
        app.press("role:button[PopBack]").unwrap();
        app.wait_for("text:route=details depth=2").unwrap();
        app.run_for(Duration::from_millis(320)).unwrap();

        // Go home (Turnstile -> turnstile_back_in)
        app.press("role:button[GoHome]").unwrap();
        app.wait_for("text:route=home depth=1").unwrap();
        app.run_for(Duration::from_millis(320)).unwrap();

        // Controlled route push -> back
        app.press("role:button[CtrlPush]").unwrap();
        app.wait_for("text:cview=c_next").unwrap();
        app.run_for(Duration::from_millis(350)).unwrap();
        app.press("role:button[CtrlBack]").unwrap();
        app.wait_for("text:cview=c_home").unwrap();
        app.run_for(Duration::from_millis(320)).unwrap();
    }

    #[component]
    fn PhoneWidthHarness() -> impl IntoElement {
        crate::init();
        let tab = signal(SharedString::from("one"));
        let seg = signal(SharedString::from("all"));
        let detail_open = signal(true);
        let step = signal(1_u32);
        let page = signal(1_u32);

        view()
            .w_full()
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(
                title_bar()
                    .test_id("phone-titlebar")
                    .title("Very Long Windows Phone Application Workspace Title That Should Truncate")
                    .icon(IconName::Grid)
                    .child(button("TBAct").small()),
            )
            .child(
                tabs()
                    .value(move || Some(tab.get()))
                    .on_change(move |v: &SharedString| tab.set(v.clone()))
                    .child(
                        tabs_list()
                            .child(tabs_trigger().value("one").label("TabOne"))
                            .child(tabs_trigger().value("two").label("TabTwo")),
                    )
                    .child(tabs_content().value("one").child(text("panel-one")))
                    .child(tabs_content().value("two").child(text("panel-two"))),
            )
            .child(
                tabs()
                    .variant(TabsVariant::Segmented)
                    .value(move || Some(seg.get()))
                    .on_change(move |v: &SharedString| seg.set(v.clone()))
                    .child(
                        tabs_list()
                            .child(tabs_trigger().value("all").label("SegAll"))
                            .child(tabs_trigger().value("apps").label("SegApps")),
                    ),
            )
            .child(
                view().h(px(120.0)).w_full().child(
                    master_details()
                        .test_id("phone-md")
                        .detail_open(move || Some(detail_open.get()))
                        .on_detail_open_change(move |open: &bool| detail_open.set(*open))
                        .detail_title("Extremely Long Contact Name That Must Not Overflow Phone")
                        .master(text("MasterListPane"))
                        .detail(text("DetailContentPane")),
                ),
            )
            .child(
                stepper()
                    .test_id("phone-stepper")
                    .step(move || Some(step.get()))
                    .selectable(true)
                    .on_change(move |s: &u32| step.set(*s))
                    .child(
                        stepper_item()
                            .step(1)
                            .description("Sign in")
                            .child(text("Account")),
                    )
                    .child(
                        stepper_item()
                            .step(2)
                            .description("Theme")
                            .child(text("Accent")),
                    )
                    .child(
                        stepper_item()
                            .step(3)
                            .description("Backup")
                            .child(text("OneDrive")),
                    ),
            )
            .child(
                pagination()
                    .test_id("phone-pagination")
                    .page(move || Some(page.get()))
                    .total_pages(10)
                    .on_change(move |p: &u32| page.set(*p)),
            )
    }

    #[test]
    fn phone_width_navigation_controls_fit_360pt_viewport() {
        let mut app = start_phone(nsh_testing::windowed_root::<PhoneWidthHarness>());
        app.wait_for("text:panel-one").unwrap();
        app.wait_for("text:DetailContentPane").unwrap();

        // TitleBar stays within 360pt width
        let tb = app.screen().layout("id:phone-titlebar").unwrap().unwrap();
        assert!(tb.bounds.size.width.0 <= 360.5, "titlebar width={:?}", tb.bounds.size.width);

        // Tabs switch cleanly with layout spring
        app.press("role:tab[TabTwo]").unwrap();
        app.wait_for("text:panel-two").unwrap();
        app.press("role:tab[SegApps]").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();

        // MasterDetails is stacked at 360pt (<720pt) and Back returns to master
        let md = app.screen().layout("id:phone-md").unwrap().unwrap();
        assert!(md.bounds.size.width.0 <= 360.5, "md width={:?}", md.bounds.size.width);
        app.press("role:button[Back]").unwrap();
        app.wait_for("text:MasterListPane").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();

        // Horizontal Stepper fits inside 360pt phone viewport without overflow
        let stepper_layout = app.screen().layout("id:phone-stepper").unwrap().unwrap();
        assert!(
            stepper_layout.bounds.size.width.0 <= 360.5,
            "stepper width={:?}",
            stepper_layout.bounds.size.width
        );
        let one_drive = app.screen().layout("text:OneDrive").unwrap().unwrap();
        assert!(
            one_drive.bounds.origin.x.0 + one_drive.bounds.size.width.0 <= 360.5,
            "OneDrive right edge={}",
            one_drive.bounds.origin.x.0 + one_drive.bounds.size.width.0
        );

        // Pagination fits inside 360pt phone viewport
        let pag = app.screen().layout("id:phone-pagination").unwrap().unwrap();
        assert!(pag.bounds.size.width.0 <= 360.5, "pagination width={:?}", pag.bounds.size.width);
    }
}
