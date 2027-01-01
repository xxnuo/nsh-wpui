//! Windows Phone overlays: [`AlertDialog`] (`MessageBox`), [`Dialog`],
//! [`Sheet`], [`Drawer`], [`Popover`], [`HoverCard`], [`Tooltip`],
//! [`Command`], [`CommandDialog`], [`SelectionBar`], [`Toaster`] /
//! [`ToasterOutlet`] / [`Toasts`], [`ActionCenter`], [`ActionCenterToggle`],
//! [`LockScreen`], and [`TaskSwitcher`].

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    fmt,
    rc::Rc,
    time::Duration,
};

use nsh_base::{
    CommandEntry, ToastManager, ToastMotion, ToastOptions, ToastTransitionStatus,
    command as base_command, dialog as base_modal, hover_card as base_hover_card,
    input as base_input, popover as base_popover, sheet as base_sheet, toast as base_toast,
    toast_stack as base_toast_stack, toolbar as base_toolbar,
};
use nsh_core::{
    Checked, KeyEvent, MouseButton, MouseEvent, TouchEvent, TouchPhase,
    TransformKind,
    element::{
        Arg, ElementTarget, ImageSrc, JsHost, JsIn, JsKind, JsOwned, JsValue, Painter, PropError,
        TsTypes, canvas,
    },
    keymap::When,
    prelude::*,
    time::now,
};

use crate::{
    foundation::{
        drag_scroll::{wp_scroll, wp_scroll_x},
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        interaction::{
            attach_wheel_step, ime_bottom_inset, safe_bottom, safe_left, safe_right, safe_top,
            touch_hit_slop,
        },
        motion::{
            VelocityTracker, WpPresence, duration_fast, press_tilt, transition_all,
            transition_colors, wp_perspective_stage, wp_spring_gesture, wp_spring_snappy,
        },
        shorthand::ButtonVariant,
        typography::{FONT_DISPLAY, body, caption, kicker, reset_inherited, subtitle, title},
    },
    theme::{ThemeMode, WpAccent, WpThemeHandle},
    tokens,
    ui::{shells::StartTileItem, soft_input::pin_pad},
};

// ===========================================================================
// Shared Internal Helpers
// ===========================================================================

/// Shared controlled/uncontrolled open state for modal & popup overlays.
#[derive(Clone)]
pub(crate) struct OpenContext {
    get: Rc<dyn Fn() -> bool>,
    set: Rc<dyn Fn(bool)>,
    pub(crate) title: Signal<Option<SharedString>>,
    pub(crate) description: Signal<Option<SharedString>>,
}

impl OpenContext {
    /// Creates a new controlled/uncontrolled overlay open context.
    pub(crate) fn new(
        open: Prop<Option<bool>>,
        default_open: Prop<bool>,
        changed: impl Fn(bool) + 'static,
    ) -> Self {
        Self::with_external(open, default_open, None, changed)
    }

    /// Creates an open context that falls back to an external shell state
    /// `(get, set)` when `open` is `None`, or internal `own` state when
    /// `external` is `None`.
    pub(crate) fn with_external(
        open: Prop<Option<bool>>,
        default_open: Prop<bool>,
        external: Option<(Rc<dyn Fn() -> bool>, Rc<dyn Fn(bool)>)>,
        changed: impl Fn(bool) + 'static,
    ) -> Self {
        let own = signal(default_open.get_untracked());
        let ext_get = external.as_ref().map(|(g, _)| g.clone());
        let ext_set = external.map(|(_, s)| s);
        let get = move || match open.get() {
            Some(v) => v,
            None => match &ext_get {
                Some(g) => g(),
                None => own.get(),
            },
        };
        let get_for_set = get.clone();
        let set = move |next: bool| {
            if untracked(&get_for_set) == next {
                return;
            }
            if open.get_untracked().is_none() {
                if let Some(s) = &ext_set {
                    s(next);
                } else {
                    own.set(next);
                }
            }
            changed(next);
        };
        Self {
            get: Rc::new(get),
            set: Rc::new(set),
            title: signal(None),
            description: signal(None),
        }
    }

    /// Provides this context into the current component scope.
    pub(crate) fn provide(self) -> Self {
        provide_context(self.clone());
        self
    }

    /// Reads an enclosing [`OpenContext`] if present.
    pub(crate) fn try_of() -> Option<Self> {
        use_context::<OpenContext>()
    }

    /// Reads the enclosing [`OpenContext`] or panics with `part`.
    pub(crate) fn of(part: &str) -> Self {
        Self::try_of().unwrap_or_else(|| {
            panic!("{part} must be rendered inside its overlay root (AlertDialog, Dialog, Sheet, Drawer)")
        })
    }

    /// Returns whether the overlay is currently open.
    pub(crate) fn get(&self) -> bool {
        (self.get)()
    }

    /// Requests opening or closing the overlay.
    pub(crate) fn set(&self, open: bool) {
        (self.set)(open)
    }

    /// Registers an accessible title supplier for the overlay root.
    pub(crate) fn register_title(&self, val: impl Fn() -> Option<SharedString> + 'static) {
        let slot = self.title;
        effect(move || slot.set(val()));
        cleanup(move || slot.set(None));
    }

    /// Registers an accessible description supplier for the overlay root.
    pub(crate) fn register_description(&self, val: impl Fn() -> Option<SharedString> + 'static) {
        let slot = self.description;
        effect(move || slot.set(val()));
        cleanup(move || slot.set(None));
    }
}

fn attach_trigger_press(
    v: View,
    disabled: Prop<bool>,
    on_activate: impl Fn() + 'static,
) -> View {
    let cb: Rc<dyn Fn()> = Rc::new(on_activate);
    let cb_mouse = cb.clone();
    let mouse_handled = Rc::new(Cell::new(false));
    let mouse_flag_up = mouse_handled.clone();
    v.on_mouse_up(move |e: &MouseEvent| {
        if e.button == Some(MouseButton::Left) && !disabled.get_untracked() {
            mouse_flag_up.set(true);
            let clear = mouse_flag_up.clone();
            set_timeout(Duration::ZERO, move || clear.set(false));
            cb_mouse();
        }
    })
    .on_press(move || {
        if mouse_handled.replace(false) {
            return;
        }
        if !disabled.get_untracked() {
            cb();
        }
    })
}

fn render_slot_trigger(slot: Prop<Option<Slot>>, state: OpenContext) -> AnyElement {
    slot.place(move |trigger| {
        let expanded = state.clone();
        let toggle = state.clone();
        trigger
            .accessibility_state(move || AccessibilityState {
                expanded: Some(expanded.get()),
                has_popup: true,
                ..AccessibilityState::default()
            })
            .on_press(move || toggle.set(!untracked(|| toggle.get())))
    })
}

/// Metro rectangular `2px` border button with reverse-video press and tilt.
pub(crate) fn wp_action_button(
    t: WpThemeHandle,
    label_text: impl Fn() -> SharedString + Copy + 'static,
    variant: impl Fn() -> ButtonVariant + Copy + 'static,
    disabled: impl Fn() -> bool + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> View {
    transition_all(view())
        .role(AccessibilityRole::Button)
        .cursor_pointer()
        .disabled(disabled)
        .label(label_text)
        .min_h(px(tokens::TOUCH_TARGET))
        .px(px(tokens::SPACE_4))
        .py(px(tokens::SPACE_2))
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(tokens::SPACE_2))
        .bg(move || match variant() {
            ButtonVariant::Primary => t.accent(),
            ButtonVariant::Secondary => t.surface(),
            ButtonVariant::Danger => t.danger(),
            ButtonVariant::Ghost | ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
            ButtonVariant::Default => AdaptiveColor::TRANSPARENT,
        })
        .border_color(move || match variant() {
            ButtonVariant::Primary => t.accent(),
            ButtonVariant::Secondary => t.control_border(),
            ButtonVariant::Danger => t.danger(),
            ButtonVariant::Ghost | ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
            ButtonVariant::Default => t.control_border(),
        })
        .text_color(move || match variant() {
            ButtonVariant::Primary => t.on_accent(),
            ButtonVariant::Danger => {
                let bg = t.danger();
                AdaptiveColor::new(
                    crate::theme::on_accent_for(bg.light),
                    crate::theme::on_accent_for(bg.dark),
                )
            }
            ButtonVariant::Link => t.accent(),
            _ => t.foreground(),
        })
        .hover(move |s| {
            s.bg(move || match variant() {
                ButtonVariant::Primary => t.accent_light(),
                ButtonVariant::Danger => t.danger().opacity(0.85),
                _ => t.foreground().opacity(0.10),
            })
        })
        .active(move |s| {
            press_tilt(s, disabled)
                .bg(move || match variant() {
                    ButtonVariant::Primary => t.accent_dark(),
                    ButtonVariant::Danger => t.contrast_bg(),
                    ButtonVariant::Default => t.accent(),
                    _ => t.contrast_bg(),
                })
                .border_color(move || match variant() {
                    ButtonVariant::Default => t.accent(),
                    ButtonVariant::Primary => t.accent_dark(),
                    ButtonVariant::Danger => t.contrast_bg(),
                    _ => t.contrast_bg(),
                })
                .text_color(move || match variant() {
                    ButtonVariant::Primary | ButtonVariant::Default => t.on_accent(),
                    _ => t.contrast_fg(),
                })
        })
        .disabled_style(|s| s.opacity(0.4))
        .on_press(on_press)
        .child(body(text(move || label_text().to_lowercase())).font_weight(FontWeight::SEMIBOLD))
}

fn wp_close_icon_button(t: WpThemeHandle, on_press: impl Fn() + 'static) -> View {
    transition_colors(view())
        .role(AccessibilityRole::Button)
        .label("Close")
        .cursor_pointer()
        .size(px(36.0))
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .border_color(move || t.border())
        .flex_row()
        .items_center()
        .justify_center()
        .text_color(move || t.foreground())
        .hover(move |s| s.bg(move || t.foreground().opacity(0.10)))
        .active(move |s| {
            s.bg(move || t.contrast_bg())
                .text_color(move || t.contrast_fg())
        })
        .on_press(on_press)
        .child(icon(IconName::Close).size(px(16.0)))
}

fn wp_overlay_surface<E: Styled>(el: E, t: WpThemeHandle) -> E {
    reset_inherited(el)
        .bg(move || t.chrome())
        .text_color(move || t.foreground())
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .border_color(move || t.control_border())
}

// ===========================================================================
// 1. AlertDialog / MessageBox
// ===========================================================================

/// Props of [`AlertDialog`] (and Rust alias [`MessageBox`]).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogProps {
    /// Controlled open state; write back in `onOpenChange`.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (`false` by default).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional trigger element slot; alternatively place [`AlertDialogTrigger`] as a child.
    pub trigger: Prop<Option<Slot>>,
    /// Trigger and [`AlertDialogContent`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`AlertDialog`] (and [`MessageBox`]).
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertDialogEvent {
    /// Emitted when the dialog requests to open or close.
    #[args(open)]
    OpenChange(bool),
}

/// Windows Phone `MessageBox` / `AlertDialog`: top-docked full-width
/// `PhoneChromeBrush` decision dialog with `Swivel` entrance and `2px` sharp actions.
#[component]
pub fn AlertDialog(props: AlertDialogProps, cx: Scope<AlertDialogEvent>) -> impl IntoElement {
    let state = OpenContext::new(props.open, props.default_open, move |open| {
        cx.emit(AlertDialogEvent::OpenChange(open));
    })
    .provide();
    view()
        .child(render_slot_trigger(props.trigger, state))
        .child(props.children)
}

/// Props of [`AlertDialogTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogTriggerProps {
    /// Disables opening the alert dialog when pressed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Trigger content (button or interactive element).
    pub children: Prop<Children>,
}

/// Trigger element that opens its enclosing [`AlertDialog`] / [`MessageBox`].
#[component]
pub fn AlertDialogTrigger(props: AlertDialogTriggerProps) -> impl IntoElement {
    let state = OpenContext::of("AlertDialogTrigger");
    let expanded = state.clone();
    let open_now = state.clone();
    attach_trigger_press(
        view()
            .role(AccessibilityRole::Button)
            .cursor_pointer()
            .disabled(props.disabled)
            .accessibility_state(move || AccessibilityState {
                expanded: Some(expanded.get()),
                has_popup: true,
                ..AccessibilityState::default()
            }),
        props.disabled,
        move || open_now.set(true),
    )
    .child(props.children)
}

/// Props of [`AlertDialogContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogContentProps {
    /// Whether pressing Escape closes the alert dialog (default `true`).
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Whether pressing the dimmed backdrop closes the alert dialog (default `false` for WP MessageBox).
    #[prop(default)]
    pub close_on_backdrop_press: Prop<bool>,
    /// Optional Tailwind classes applied to the `PhoneChromeBrush` dialog panel.
    pub class: Prop<Option<SharedString>>,
    /// Dialog header, description, and footer actions, built on each opening.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Top-docked full-width `PhoneChromeBrush` surface of an [`AlertDialog`] / [`MessageBox`].
#[component]
pub fn AlertDialogContent(props: AlertDialogContentProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let state = OpenContext::of("AlertDialogContent");
    let shown = state.clone();
    let presence = WpPresence::with_default(move || shown.get());
    let rotate_x = presence.progress.interpolate(&[0.0, 1.0], &[-45.0, 0.0]);
    when(
        move || presence.mounted.get(),
        move || {
            let title_sig = state.title;
            let desc_sig = state.description;
            let cancel_state = state.clone();
            let scrim_state = state.clone();
            base_modal()
                .role(AccessibilityRole::AlertDialog)
                .status_bar_translucent(true)
                .animation(ModalAnimation::None)
                .pointer_events(move || presence.pointer_events())
                .label(move || title_sig.get().unwrap_or_default())
                .accessibility_description(move || desc_sig.get().unwrap_or_default())
                .close_on_escape(false)
                .on_cancel(move || {
                    if !presence.closing.get_untracked()
                        && props.close_on_escape.get_untracked()
                    {
                        cancel_state.set(false);
                    }
                })
                .flex_1()
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .bg(move || t.scrim())
                        .bind_opacity(&presence.progress)
                        .pointer_events(move || presence.pointer_events())
                        .focusable(false)
                        .on_press(move || {
                            if !presence.closing.get_untracked()
                                && props.close_on_backdrop_press.get_untracked()
                            {
                                scrim_state.set(false);
                            }
                        }),
                )
                .child(
                    wp_perspective_stage(
                        view()
                            .absolute()
                            .inset_0()
                            .flex_col()
                            .items_stretch()
                            .justify_start()
                            .pointer_events(move || {
                                if presence.closing.get() {
                                    PointerEvents::None
                                } else {
                                    PointerEvents::BoxNone
                                }
                            }),
                    )
                    .child(
                        reset_inherited(view())
                            .origin_top()
                            .bind_opacity(&presence.progress)
                            .bind_transform(TransformKind::RotateX, &rotate_x)
                            .pointer_events(move || presence.pointer_events())
                            .w_full()
                            .bg(move || t.chrome())
                            .text_color(move || t.foreground())
                            .border_b(px(tokens::BORDER))
                            .border_color(move || t.border())
                            .pl(move || safe_left(tokens::SPACE_6))
                            .pr(move || safe_right(tokens::SPACE_6))
                            .pt(move || px(tokens::SPACE_6 + safe_area().top.0))
                            .pb(px(tokens::SPACE_6))
                            .gap(px(tokens::SPACE_4))
                            .app_class(props.class)
                            .child(props.children),
                    ),
                )
        },
    )
}

/// Props of [`AlertDialogHeader`] and [`AlertDialogFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogSectionProps {
    /// Child elements of this dialog section.
    pub children: Prop<Children>,
}

/// Header container of an [`AlertDialog`] / [`MessageBox`].
#[component]
pub fn AlertDialogHeader(props: AlertDialogSectionProps) -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(tokens::SPACE_2))
        .child(props.children)
}

/// Footer action row of an [`AlertDialog`] / [`MessageBox`].
#[component]
pub fn AlertDialogFooter(props: AlertDialogSectionProps) -> impl IntoElement {
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(tokens::SPACE_3))
        .pt(px(tokens::SPACE_2))
        .child(props.children)
}

/// Props of [`AlertDialogTitle`] and [`AlertDialogDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogTextProps {
    /// Text content to display.
    pub text: Prop<SharedString>,
}

/// `24pt` Light Metro title of an [`AlertDialog`] / [`MessageBox`].
#[component]
pub fn AlertDialogTitle(props: AlertDialogTextProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    OpenContext::of("AlertDialogTitle").register_title(move || Some(props.text.get()));
    title(text(props.text)).text_color(move || t.foreground())
}

/// Secondary description text of an [`AlertDialog`] / [`MessageBox`].
#[component]
pub fn AlertDialogDescription(props: AlertDialogTextProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    OpenContext::of("AlertDialogDescription").register_description(move || Some(props.text.get()));
    body(text(props.text)).text_color(move || t.subtle())
}

/// Props of [`AlertDialogAction`] and [`AlertDialogCancel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogActionProps {
    /// Button label text.
    pub label: Prop<SharedString>,
    /// Visual button variant (`Primary` by default for Action, `Default` for Cancel).
    pub variant: Prop<Option<ButtonVariant>>,
    /// Disables pressing this button.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`AlertDialogAction`] and [`AlertDialogCancel`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertDialogActionEvent {
    /// Emitted when the action button is pressed.
    Press,
}

/// Confirming action button inside [`AlertDialogFooter`] that emits `onPress` and closes.
#[component]
pub fn AlertDialogAction(
    props: AlertDialogActionProps,
    cx: Scope<AlertDialogActionEvent>,
) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let state = OpenContext::of("AlertDialogAction");
    wp_action_button(
        t,
        move || props.label.get(),
        move || props.variant.get().unwrap_or(ButtonVariant::Default),
        move || props.disabled.get(),
        move || {
            cx.emit(AlertDialogActionEvent::Press);
            state.set(false);
        },
    )
    .flex_1()
}

/// Cancelling action button inside [`AlertDialogFooter`] that closes the dialog.
#[component]
pub fn AlertDialogCancel(
    props: AlertDialogActionProps,
    cx: Scope<AlertDialogActionEvent>,
) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let state = OpenContext::of("AlertDialogCancel");
    wp_action_button(
        t,
        move || props.label.get(),
        move || props.variant.get().unwrap_or(ButtonVariant::Default),
        move || props.disabled.get(),
        move || {
            cx.emit(AlertDialogActionEvent::Press);
            state.set(false);
        },
    )
    .flex_1()
}

/// Rust type alias for Windows Phone [`AlertDialog`].
pub type MessageBox = AlertDialog;
/// Rust props alias for [`AlertDialogProps`].
pub type MessageBoxProps = AlertDialogProps;
/// Rust event alias for [`AlertDialogEvent`].
pub type MessageBoxEvent = AlertDialogEvent;
/// Rust element alias for [`AlertDialogElement`].
pub type MessageBoxElement = AlertDialogElement;
/// Rust alias for [`AlertDialogTrigger`].
pub type MessageBoxTrigger = AlertDialogTrigger;
/// Rust alias for [`AlertDialogContent`].
pub type MessageBoxContent = AlertDialogContent;
/// Rust alias for [`AlertDialogHeader`].
pub type MessageBoxHeader = AlertDialogHeader;
/// Rust alias for [`AlertDialogFooter`].
pub type MessageBoxFooter = AlertDialogFooter;
/// Rust alias for [`AlertDialogTitle`].
pub type MessageBoxTitle = AlertDialogTitle;
/// Rust alias for [`AlertDialogDescription`].
pub type MessageBoxDescription = AlertDialogDescription;
/// Rust alias for [`AlertDialogAction`].
pub type MessageBoxAction = AlertDialogAction;
/// Rust alias for [`AlertDialogCancel`].
pub type MessageBoxCancel = AlertDialogCancel;

// ===========================================================================
// 2. Dialog
// ===========================================================================

/// Placement of a [`DialogContent`] panel on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DialogPlacement {
    /// Windows Phone top-docked full-width `PhoneChromeBrush` dialog (default).
    #[default]
    Top,
    /// Centered Metro card modal (`max-w-[480px]`).
    Center,
}

/// Props of [`Dialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Controlled open state; write back in `onOpenChange`.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional trigger slot; alternatively place [`DialogTrigger`] as a child.
    pub trigger: Prop<Option<Slot>>,
    /// Trigger and [`DialogContent`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`Dialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// Emitted when the dialog requests to open or close.
    #[args(open)]
    OpenChange(bool),
}

/// Metro modal dialog supporting controlled/uncontrolled `open` state,
/// top-docked WP `PhoneChromeBrush` or centered desktop placement, and `Swivel` motion.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let state = OpenContext::new(props.open, props.default_open, move |open| {
        cx.emit(DialogEvent::OpenChange(open));
    })
    .provide();
    view()
        .child(render_slot_trigger(props.trigger, state))
        .child(props.children)
}

/// Props of [`DialogTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogTriggerProps {
    /// Disables opening when pressed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Trigger content.
    pub children: Prop<Children>,
}

/// Trigger element that opens its enclosing [`Dialog`].
#[component]
pub fn DialogTrigger(props: DialogTriggerProps) -> impl IntoElement {
    let state = OpenContext::of("DialogTrigger");
    let expanded = state.clone();
    let toggle = state.clone();
    attach_trigger_press(
        view()
            .role(AccessibilityRole::Button)
            .cursor_pointer()
            .disabled(props.disabled)
            .accessibility_state(move || AccessibilityState {
                expanded: Some(expanded.get()),
                has_popup: true,
                ..AccessibilityState::default()
            }),
        props.disabled,
        move || toggle.set(true),
    )
    .child(props.children)
}

#[derive(Clone, Copy)]
struct DialogLayoutContext {
    placement: Prop<DialogPlacement>,
    show_close_button: Prop<bool>,
}

/// Props of [`DialogContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogContentProps {
    /// Shows the top-right close `×` button (default `false`, authentic WP7/8 Metro style).
    #[prop(default)]
    pub show_close_button: Prop<bool>,
    /// Whether clicking the dimmed backdrop closes the dialog (default `true`).
    #[prop(default = true)]
    pub close_on_backdrop_press: Prop<bool>,
    /// Whether pressing Escape closes the dialog (default `true`).
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// Screen placement: `"top"` (WP full-width) or `"center"` (default `"top"`).
    #[prop(default)]
    pub placement: Prop<DialogPlacement>,
    /// Optional Tailwind classes applied to the dialog panel.
    pub class: Prop<Option<SharedString>>,
    /// Dialog body, built lazily on each opening.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Content surface of a [`Dialog`] with `Swivel` entrance over `scrim`.
#[component]
pub fn DialogContent(props: DialogContentProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let state = OpenContext::of("DialogContent");
    provide_context(DialogLayoutContext {
        placement: props.placement,
        show_close_button: props.show_close_button,
    });
    let shown = state.clone();
    let presence = WpPresence::with_default(move || shown.get());
    let rotate_x = presence.progress.interpolate(&[0.0, 1.0], &[-45.0, 0.0]);
    when(
        move || presence.mounted.get(),
        move || {
            let title_sig = state.title;
            let desc_sig = state.description;
            let cancel_state = state.clone();
            let scrim_state = state.clone();
            let close_state = state.clone();
            let is_center = move || props.placement.get() == DialogPlacement::Center;
            base_modal()
                .role(AccessibilityRole::Dialog)
                .status_bar_translucent(true)
                .animation(ModalAnimation::None)
                .pointer_events(move || presence.pointer_events())
                .label(move || title_sig.get().unwrap_or_default())
                .accessibility_description(move || desc_sig.get().unwrap_or_default())
                .close_on_escape(false)
                .on_cancel(move || {
                    if !presence.closing.get_untracked()
                        && props.close_on_escape.get_untracked()
                    {
                        cancel_state.set(false);
                    }
                })
                .flex_1()
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .bg(move || t.scrim())
                        .bind_opacity(&presence.progress)
                        .pointer_events(move || presence.pointer_events())
                        .focusable(false)
                        .on_press(move || {
                            if !presence.closing.get_untracked()
                                && props.close_on_backdrop_press.get_untracked()
                            {
                                scrim_state.set(false);
                            }
                        }),
                )
                .child(
                    wp_perspective_stage(
                        view()
                            .absolute()
                            .inset_0()
                            .flex_col()
                            .pb(move || {
                                ime_bottom_inset(if is_center() {
                                    tokens::SPACE_4
                                } else {
                                    0.0
                                })
                            })
                            .style_when(is_center, |s| {
                                s.items_center()
                                    .justify_center()
                                    .pt(move || safe_top(tokens::SPACE_4))
                                    .pl(move || safe_left(tokens::SPACE_4))
                                    .pr(move || safe_right(tokens::SPACE_4))
                            })
                            .style_when(move || !is_center(), |s| {
                                s.items_stretch().justify_start()
                            })
                            .pointer_events(move || {
                                if presence.closing.get() {
                                    PointerEvents::None
                                } else {
                                    PointerEvents::BoxNone
                                }
                            }),
                    )
                    .child(
                        reset_inherited(view())
                            .origin_top()
                            .bind_opacity(&presence.progress)
                            .bind_transform(TransformKind::RotateX, &rotate_x)
                            .pointer_events(move || presence.pointer_events())
                            .relative()
                            .w_full()
                            .max_w(relative(1.0))
                            .style_when(
                                move || is_center() && window().width >= px(600.0),
                                |s| s.max_w(px(480.0)),
                            )
                            .style_when(is_center, |s| {
                                s.border(px(tokens::BORDER))
                                    .border_color(move || t.control_border())
                            })
                            .style_when(move || !is_center(), |s| {
                                s.border_b(px(tokens::BORDER))
                                    .border_color(move || t.border())
                            })
                            .bg(move || t.chrome())
                            .text_color(move || t.foreground())
                            .rounded(px(tokens::RADIUS))
                            .pl(move || {
                                if is_center() {
                                    px(tokens::SPACE_6)
                                } else {
                                    safe_left(tokens::SPACE_6)
                                }
                            })
                            .pr(move || {
                                if is_center() {
                                    px(tokens::SPACE_6)
                                } else {
                                    safe_right(tokens::SPACE_6)
                                }
                            })
                            .pb(px(tokens::SPACE_6))
                            .pt(move || {
                                px(tokens::SPACE_6 + if is_center() { 0.0 } else { safe_area().top.0 })
                            })
                            .gap(px(tokens::SPACE_4))
                            .app_class(props.class)
                            .child(props.children)
                            .child(when(
                                move || props.show_close_button.get(),
                                move || {
                                    let close_state = close_state.clone();
                                    view()
                                        .absolute()
                                        .top(move || {
                                            px(tokens::SPACE_4
                                                + if is_center() { 0.0 } else { safe_area().top.0 })
                                        })
                                        .right(move || {
                                            if is_center() {
                                                px(tokens::SPACE_4)
                                            } else {
                                                safe_right(tokens::SPACE_4)
                                            }
                                        })
                                        .child(wp_close_icon_button(t, move || {
                                            close_state.set(false)
                                        }))
                                },
                            )),
                    ),
                )
        },
    )
}

/// Props of [`DialogHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogHeaderProps {
    /// Header elements ([`DialogTitle`], [`DialogDescription`]).
    pub children: Prop<Children>,
}

/// Header container of a [`Dialog`].
#[component]
pub fn DialogHeader(props: DialogHeaderProps) -> impl IntoElement {
    let layout = use_context::<DialogLayoutContext>();
    view()
        .flex_col()
        .gap(px(tokens::SPACE_2))
        .style_when(
            move || layout.is_some_and(|l| l.show_close_button.get()),
            |s| s.pr(px(40.0)),
        )
        .child(props.children)
}

/// Props of [`DialogFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogFooterProps {
    /// Appends a standard Metro `"close"` button at the end of the footer.
    #[prop(default)]
    pub show_close_button: Prop<bool>,
    /// Footer action buttons.
    pub children: Prop<Children>,
}

/// Footer container of a [`Dialog`].
#[component]
pub fn DialogFooter(props: DialogFooterProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let state = OpenContext::of("DialogFooter");
    let layout = use_context::<DialogLayoutContext>();
    let is_center = move || layout.is_some_and(|l| l.placement.get() == DialogPlacement::Center);
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .style_when(is_center, |s| s.justify_end())
        .style_when(move || !is_center(), |s| s.justify_start())
        .gap(px(tokens::SPACE_3))
        .pt(px(tokens::SPACE_2))
        .child(props.children)
        .child(when(
            move || props.show_close_button.get(),
            move || {
                let state = state.clone();
                wp_action_button(
                    t,
                    || crate::wp_text("close"),
                    || ButtonVariant::Default,
                    || false,
                    move || state.set(false),
                )
            },
        ))
}

/// Props of [`DialogTitle`] and [`DialogDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogTextProps {
    /// Text content to display.
    pub text: Prop<SharedString>,
}

/// `24pt` Light Metro title of a [`Dialog`].
#[component]
pub fn DialogTitle(props: DialogTextProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    OpenContext::of("DialogTitle").register_title(move || Some(props.text.get()));
    title(text(props.text)).text_color(move || t.foreground())
}

/// Secondary description text of a [`Dialog`].
#[component]
pub fn DialogDescription(props: DialogTextProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    OpenContext::of("DialogDescription").register_description(move || Some(props.text.get()));
    body(text(props.text)).text_color(move || t.subtle())
}

/// Props of [`DialogClose`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogCloseProps {
    /// Optional button slot that closes the dialog on press.
    pub button: Prop<Option<Slot>>,
    /// Fallback children if `button` slot is not provided.
    pub children: Prop<Children>,
}

/// Element that closes its enclosing [`Dialog`] when pressed.
#[component]
pub fn DialogClose(props: DialogCloseProps) -> impl IntoElement {
    let state = OpenContext::of("DialogClose");
    if props.button.get_untracked().is_some() {
        let s = state.clone();
        props.button.place(move |btn| {
            let s_inner = s.clone();
            btn.on_press(move || s_inner.set(false))
        })
    } else {
        view()
            .cursor_pointer()
            .on_press(move || state.set(false))
            .child(props.children)
            .into_element()
    }
}

// ===========================================================================
// 3. Sheet & Drawer (SettingsFlyout `346px` / `646px` & Bottom Sheet)
// ===========================================================================

/// Edge from which a [`Sheet`] slides in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SheetSide {
    /// Slides down from the top edge.
    Top,
    /// Slides in from the right edge (default WP/Win8 `SettingsFlyout`).
    #[default]
    Right,
    /// Slides up from the bottom edge.
    Bottom,
    /// Slides in from the left edge.
    Left,
}

impl SheetSide {
    fn placement(self) -> Placement {
        match self {
            SheetSide::Top => Placement::Top,
            SheetSide::Right => Placement::Right,
            SheetSide::Bottom => Placement::Bottom,
            SheetSide::Left => Placement::Left,
        }
    }
}

/// Metro `SettingsFlyout` width tier for left/right [`SheetContent`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SheetFlyoutSize {
    /// Standard Windows 8 / Metro narrow `SettingsFlyout` (`346px`).
    #[default]
    Narrow,
    /// Wide Windows 8 / Metro `SettingsFlyout` (`646px`).
    Wide,
    /// Natural content width up to `85%` of viewport.
    Auto,
}

/// Props of [`Sheet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetProps {
    /// Controlled open state; write back in `onOpenChange`.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional trigger slot; alternatively place [`SheetTrigger`] as a child.
    pub trigger: Prop<Option<Slot>>,
    /// Trigger and [`SheetContent`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`Sheet`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SheetEvent {
    /// Emitted when the sheet requests to open or close.
    #[args(open)]
    OpenChange(bool),
}

/// Metro edge flyout / `SettingsFlyout` container (`346px` narrow or `646px` wide).
#[component]
pub fn Sheet(props: SheetProps, cx: Scope<SheetEvent>) -> impl IntoElement {
    let state = OpenContext::new(props.open, props.default_open, move |open| {
        cx.emit(SheetEvent::OpenChange(open));
    })
    .provide();
    view()
        .child(render_slot_trigger(props.trigger, state))
        .child(props.children)
}

/// Rust type alias for Windows 8 / Metro [`Sheet`] (`SettingsFlyout`).
pub type SettingsFlyout = Sheet;

/// Props of [`SheetTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetTriggerProps {
    /// Disables opening when pressed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Trigger content.
    pub children: Prop<Children>,
}

/// Trigger element that opens its enclosing [`Sheet`].
#[component]
pub fn SheetTrigger(props: SheetTriggerProps) -> impl IntoElement {
    let state = OpenContext::of("SheetTrigger");
    let expanded = state.clone();
    let toggle = state.clone();
    attach_trigger_press(
        view()
            .role(AccessibilityRole::Button)
            .cursor_pointer()
            .disabled(props.disabled)
            .accessibility_state(move || AccessibilityState {
                expanded: Some(expanded.get()),
                has_popup: true,
                ..AccessibilityState::default()
            }),
        props.disabled,
        move || toggle.set(true),
    )
    .child(props.children)
}

/// Props of [`SheetContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetContentProps {
    /// Edge from which the sheet slides (`"right"` by default).
    #[prop(default)]
    pub side: Prop<SheetSide>,
    /// Metro flyout width preset (`"narrow"` `346px`, `"wide"` `646px`, or `"auto"`).
    #[prop(default)]
    pub flyout_size: Prop<SheetFlyoutSize>,
    /// Shows the top-right close `×` button (default `true`).
    #[prop(default = true)]
    pub show_close_button: Prop<bool>,
    /// Optional Tailwind classes applied to the sliding panel.
    pub class: Prop<Option<SharedString>>,
    /// Sheet content built lazily on each opening.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Sliding panel of a [`Sheet`] / `SettingsFlyout`.
#[component]
pub fn SheetContent(props: SheetContentProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let state = OpenContext::of("SheetContent");
    let shown = state.clone();
    let closer = state.clone();
    let swipe_close = state.clone();
    let title_sig = state.title;
    let swipe_start = stored(None::<(f32, f32)>);
    base_sheet()
        .open(move || Some(shown.get()))
        .side(move || props.side.get().placement())
        .close_on_swipe(true)
        .accessibility_label(move || title_sig.get())
        .backdrop_style(move |s| s.bg(move || t.scrim()))
        .popup_class(props.class)
        .popup_style(move |s| {
            let side = props.side.get();
            let flyout = props.flyout_size.get();
            let s = s
                .bg(move || t.chrome())
                .text_color(move || t.foreground())
                .rounded(px(tokens::RADIUS))
                .flex_col()
                .gap(px(tokens::SPACE_4))
                .pt(move || {
                    if matches!(side, SheetSide::Bottom) {
                        px(tokens::SPACE_6)
                    } else {
                        safe_top(tokens::SPACE_6)
                    }
                })
                .pb(move || match side {
                    SheetSide::Top => ime_bottom_inset(tokens::SPACE_6),
                    _ => safe_bottom(tokens::SPACE_6),
                })
                .pl(move || {
                    if matches!(side, SheetSide::Right) {
                        px(tokens::SPACE_6)
                    } else {
                        safe_left(tokens::SPACE_6)
                    }
                })
                .pr(move || {
                    if matches!(side, SheetSide::Left) {
                        px(tokens::SPACE_6)
                    } else {
                        safe_right(tokens::SPACE_6)
                    }
                });
            match side {
                SheetSide::Right => {
                    let s = match flyout {
                        SheetFlyoutSize::Narrow => s.w(px(346.0)).max_w(relative(1.0)),
                        SheetFlyoutSize::Wide => s.w(px(646.0)).max_w(relative(1.0)),
                        SheetFlyoutSize::Auto => s.max_w(relative(0.85)),
                    };
                    s.h_full()
                        .border_l(px(tokens::BORDER))
                        .border_color(move || t.border())
                }
                SheetSide::Left => {
                    let s = match flyout {
                        SheetFlyoutSize::Narrow => s.w(px(346.0)).max_w(relative(1.0)),
                        SheetFlyoutSize::Wide => s.w(px(646.0)).max_w(relative(1.0)),
                        SheetFlyoutSize::Auto => s.max_w(relative(0.85)),
                    };
                    s.h_full()
                        .border_r(px(tokens::BORDER))
                        .border_color(move || t.border())
                }
                SheetSide::Top => s
                    .w_full()
                    .border_b(px(tokens::BORDER))
                    .border_color(move || t.border()),
                SheetSide::Bottom => s
                    .w_full()
                    .border_t(px(tokens::BORDER))
                    .border_color(move || t.border()),
            }
        })
        .on_open_change(move |e: &nsh_base::SheetEvent| {
            if let nsh_base::SheetEvent::OpenChange(open, _) = e {
                state.set(*open);
            }
        })
        .child(
            view()
                .w_full()
                .flex_1()
                .flex_col()
                .gap(px(tokens::SPACE_4))
                .on_touch(move |ev: &TouchEvent| {
                    let side = props.side.get_untracked();
                    if matches!(side, SheetSide::Bottom) {
                        return;
                    }
                    let Some(pt) = ev.points.first() else {
                        return;
                    };
                    let (x, y) = (f32::from(pt.page.x), f32::from(pt.page.y));
                    match ev.phase {
                        TouchPhase::Start => {
                            swipe_start.replace(Some((x, y)));
                        }
                        TouchPhase::End => {
                            if let Some((sx, sy)) = swipe_start.replace(None) {
                                let dx = x - sx;
                                let dy = y - sy;
                                let should_close = match side {
                                    SheetSide::Left => dx < -56.0 && dx.abs() > dy.abs(),
                                    SheetSide::Right => dx > 56.0 && dx.abs() > dy.abs(),
                                    SheetSide::Top => dy < -48.0 && dy.abs() > dx.abs(),
                                    SheetSide::Bottom => false,
                                };
                                if should_close {
                                    swipe_close.set(false);
                                }
                            }
                        }
                        TouchPhase::Cancel => {
                            swipe_start.replace(None);
                        }
                        TouchPhase::Move => {}
                    }
                })
                .child(props.children),
        )
        .child(when(
            move || props.show_close_button.get(),
            move || {
                let closer = closer.clone();
                view()
                    .absolute()
                    .top(move || {
                        if matches!(props.side.get(), SheetSide::Bottom) {
                            px(tokens::SPACE_4)
                        } else {
                            safe_top(tokens::SPACE_4)
                        }
                    })
                    .right(move || safe_right(tokens::SPACE_4))
                    .child(wp_close_icon_button(t, move || closer.set(false)))
            },
        ))
}

/// Props of [`SheetHeader`] and [`SheetFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetSectionProps {
    /// Children inside this section.
    pub children: Prop<Children>,
}

/// Header container of a [`Sheet`].
#[component]
pub fn SheetHeader(props: SheetSectionProps) -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(tokens::SPACE_2))
        .pr(px(40.0))
        .child(props.children)
}

/// Footer action container pinned to the bottom of a [`Sheet`].
#[component]
pub fn SheetFooter(props: SheetSectionProps) -> impl IntoElement {
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_end()
        .gap(px(tokens::SPACE_3))
        .pt(px(tokens::SPACE_2))
        .child(props.children)
}

/// Props of [`SheetTitle`] and [`SheetDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetTextProps {
    /// Text content to display.
    pub text: Prop<SharedString>,
}

/// `24pt` Light Metro title of a [`Sheet`].
#[component]
pub fn SheetTitle(props: SheetTextProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    OpenContext::of("SheetTitle").register_title(move || Some(props.text.get()));
    title(text(props.text)).text_color(move || t.foreground())
}

/// Subtle description text of a [`Sheet`].
#[component]
pub fn SheetDescription(props: SheetTextProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    OpenContext::of("SheetDescription").register_description(move || Some(props.text.get()));
    body(text(props.text)).text_color(move || t.subtle())
}

/// Props of [`SheetClose`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetCloseProps {
    /// Optional button slot that closes the sheet on press.
    pub button: Prop<Option<Slot>>,
    /// Fallback children when `button` is omitted.
    pub children: Prop<Children>,
}

/// Element that closes its enclosing [`Sheet`] when pressed.
#[component]
pub fn SheetClose(props: SheetCloseProps) -> impl IntoElement {
    let state = OpenContext::of("SheetClose");
    if props.button.get_untracked().is_some() {
        let s = state.clone();
        props.button.place(move |btn| {
            let s_inner = s.clone();
            btn.on_press(move || s_inner.set(false))
        })
    } else {
        view()
            .cursor_pointer()
            .on_press(move || state.set(false))
            .child(props.children)
            .into_element()
    }
}

/// Direction from which a [`Drawer`] slides in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DrawerDirection {
    /// Top edge drawer.
    Top,
    /// Right edge drawer.
    Right,
    /// Bottom edge swipeable sheet (default).
    #[default]
    Bottom,
    /// Left edge drawer.
    Left,
}

impl DrawerDirection {
    fn placement(self) -> Placement {
        match self {
            DrawerDirection::Top => Placement::Top,
            DrawerDirection::Right => Placement::Right,
            DrawerDirection::Bottom => Placement::Bottom,
            DrawerDirection::Left => Placement::Left,
        }
    }
}

/// Props of [`Drawer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerProps {
    /// Controlled open state; write back in `onOpenChange`.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional trigger slot; alternatively place [`DrawerTrigger`] as a child.
    pub trigger: Prop<Option<Slot>>,
    /// Trigger and [`DrawerContent`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`Drawer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrawerEvent {
    /// Emitted when the drawer requests to open or close.
    #[args(open)]
    OpenChange(bool),
}

/// Swipe-dismissible Metro [`Drawer`] (bottom sheet by default, or top/left/right).
#[component]
pub fn Drawer(props: DrawerProps, cx: Scope<DrawerEvent>) -> impl IntoElement {
    let state = OpenContext::new(props.open, props.default_open, move |open| {
        cx.emit(DrawerEvent::OpenChange(open));
    })
    .provide();
    view()
        .child(render_slot_trigger(props.trigger, state))
        .child(props.children)
}

/// Props of [`DrawerTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerTriggerProps {
    /// Disables opening when pressed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Trigger content.
    pub children: Prop<Children>,
}

/// Trigger element that opens its enclosing [`Drawer`].
#[component]
pub fn DrawerTrigger(props: DrawerTriggerProps) -> impl IntoElement {
    let state = OpenContext::of("DrawerTrigger");
    let expanded = state.clone();
    let toggle = state.clone();
    attach_trigger_press(
        view()
            .role(AccessibilityRole::Button)
            .cursor_pointer()
            .disabled(props.disabled)
            .accessibility_state(move || AccessibilityState {
                expanded: Some(expanded.get()),
                has_popup: true,
                ..AccessibilityState::default()
            }),
        props.disabled,
        move || toggle.set(true),
    )
    .child(props.children)
}

/// Props of [`DrawerContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerContentProps {
    /// Edge from which the drawer enters (`"bottom"` by default).
    #[prop(default)]
    pub direction: Prop<DrawerDirection>,
    /// Optional Tailwind classes applied to the drawer panel.
    pub class: Prop<Option<SharedString>>,
    /// Drawer content built lazily on each opening.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Sliding panel of a [`Drawer`] with swipe-to-dismiss and sharp Metro grab handle.
#[component]
pub fn DrawerContent(props: DrawerContentProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let state = OpenContext::of("DrawerContent");
    let shown = state.clone();
    let swipe_close = state.clone();
    let title_sig = state.title;
    let swipe_start = stored(None::<(f32, f32)>);
    base_sheet()
        .open(move || Some(shown.get()))
        .side(move || props.direction.get().placement())
        .close_on_swipe(true)
        .accessibility_label(move || title_sig.get())
        .backdrop_style(move |s| s.bg(move || t.scrim()))
        .popup_class(props.class)
        .popup_style(move |s| {
            let dir = props.direction.get();
            let s = s
                .bg(move || t.chrome())
                .text_color(move || t.foreground())
                .rounded(px(tokens::RADIUS))
                .flex_col()
                .gap(px(tokens::SPACE_4))
                .pt(move || {
                    if matches!(dir, DrawerDirection::Bottom) {
                        px(tokens::SPACE_6)
                    } else {
                        safe_top(tokens::SPACE_6)
                    }
                })
                .pb(move || match dir {
                    DrawerDirection::Top => ime_bottom_inset(tokens::SPACE_6),
                    _ => safe_bottom(tokens::SPACE_6),
                })
                .pl(move || {
                    if matches!(dir, DrawerDirection::Right) {
                        px(tokens::SPACE_6)
                    } else {
                        safe_left(tokens::SPACE_6)
                    }
                })
                .pr(move || {
                    if matches!(dir, DrawerDirection::Left) {
                        px(tokens::SPACE_6)
                    } else {
                        safe_right(tokens::SPACE_6)
                    }
                });
            match dir {
                DrawerDirection::Bottom => s
                    .w_full()
                    .border_t(px(tokens::BORDER))
                    .border_color(move || t.accent()),
                DrawerDirection::Top => s
                    .w_full()
                    .border_b(px(tokens::BORDER))
                    .border_color(move || t.accent()),
                DrawerDirection::Right => s
                    .h_full()
                    .w(px(346.0))
                    .max_w(relative(1.0))
                    .border_l(px(tokens::BORDER))
                    .border_color(move || t.border()),
                DrawerDirection::Left => s
                    .h_full()
                    .w(px(346.0))
                    .max_w(relative(1.0))
                    .border_r(px(tokens::BORDER))
                    .border_color(move || t.border()),
            }
        })
        .on_open_change(move |e: &nsh_base::SheetEvent| {
            if let nsh_base::SheetEvent::OpenChange(open, _) = e {
                state.set(*open);
            }
        })
        .child(
            view()
                .w_full()
                .flex_1()
                .flex_col()
                .gap(px(tokens::SPACE_4))
                .on_touch(move |ev: &TouchEvent| {
                    let dir = props.direction.get_untracked();
                    if matches!(dir, DrawerDirection::Bottom) {
                        return;
                    }
                    let Some(pt) = ev.points.first() else {
                        return;
                    };
                    let (x, y) = (f32::from(pt.page.x), f32::from(pt.page.y));
                    match ev.phase {
                        TouchPhase::Start => {
                            swipe_start.replace(Some((x, y)));
                        }
                        TouchPhase::End => {
                            if let Some((sx, sy)) = swipe_start.replace(None) {
                                let dx = x - sx;
                                let dy = y - sy;
                                let should_close = match dir {
                                    DrawerDirection::Left => dx < -56.0 && dx.abs() > dy.abs(),
                                    DrawerDirection::Right => dx > 56.0 && dx.abs() > dy.abs(),
                                    DrawerDirection::Top => dy < -48.0 && dy.abs() > dx.abs(),
                                    DrawerDirection::Bottom => false,
                                };
                                if should_close {
                                    swipe_close.set(false);
                                }
                            }
                        }
                        TouchPhase::Cancel => {
                            swipe_start.replace(None);
                        }
                        TouchPhase::Move => {}
                    }
                })
                .child(props.children),
        )
}

/// Props of [`DrawerHeader`] and [`DrawerFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerSectionProps {
    /// Children inside this section.
    pub children: Prop<Children>,
}

/// Header container of a [`Drawer`].
#[component]
pub fn DrawerHeader(props: DrawerSectionProps) -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(tokens::SPACE_2))
        .child(props.children)
}

/// Footer action container of a [`Drawer`].
#[component]
pub fn DrawerFooter(props: DrawerSectionProps) -> impl IntoElement {
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_end()
        .gap(px(tokens::SPACE_3))
        .pt(px(tokens::SPACE_2))
        .child(props.children)
}

/// Props of [`DrawerTitle`] and [`DrawerDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerTextProps {
    /// Text content to display.
    pub text: Prop<SharedString>,
}

/// `24pt` Light Metro title of a [`Drawer`].
#[component]
pub fn DrawerTitle(props: DrawerTextProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    OpenContext::of("DrawerTitle").register_title(move || Some(props.text.get()));
    title(text(props.text)).text_color(move || t.foreground())
}

/// Subtle description text of a [`Drawer`].
#[component]
pub fn DrawerDescription(props: DrawerTextProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    OpenContext::of("DrawerDescription").register_description(move || Some(props.text.get()));
    body(text(props.text)).text_color(move || t.subtle())
}

/// Props of [`DrawerClose`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerCloseProps {
    /// Optional button slot that closes the drawer on press.
    pub button: Prop<Option<Slot>>,
    /// Fallback children when `button` is omitted.
    pub children: Prop<Children>,
}

/// Element that closes its enclosing [`Drawer`] when pressed.
#[component]
pub fn DrawerClose(props: DrawerCloseProps) -> impl IntoElement {
    let state = OpenContext::of("DrawerClose");
    if props.button.get_untracked().is_some() {
        let s = state.clone();
        props.button.place(move |btn| {
            let s_inner = s.clone();
            btn.on_press(move || s_inner.set(false))
        })
    } else {
        view()
            .cursor_pointer()
            .on_press(move || state.set(false))
            .child(props.children)
            .into_element()
    }
}

// ===========================================================================
// 4. Popover, HoverCard, Tooltip
// ===========================================================================

#[derive(Clone)]
struct PopoverContext {
    inline_mode: bool,
    open: OpenContext,
    anchor: ElementRef,
    side: Prop<Placement>,
    align: Prop<Align>,
    side_offset: Prop<f32>,
}

/// Props of [`Popover`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverProps {
    /// Controlled open state; write back in `onOpenChange`.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Preferred side of the trigger (`"bottom"` by default).
    #[prop(default)]
    pub side: Prop<Placement>,
    /// Alignment along the trigger edge (`"center"` by default).
    #[prop(default)]
    pub align: Prop<Align>,
    /// Gap between trigger and popup in points (default `4.0`).
    #[prop(default = 4.0)]
    pub side_offset: Prop<f32>,
    /// Optional trigger slot; omit when using [`PopoverTrigger`] as a child.
    pub trigger: Prop<Option<Slot>>,
    /// Trigger and/or [`PopoverContent`] children.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Popover`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PopoverEvent {
    /// Emitted when the popover asks to open or close.
    #[args(open)]
    OpenChange(bool),
}

/// Sharp `0px` `2px`-bordered Metro anchored popup. Supports both `trigger` slot
/// and sibling `<PopoverTrigger>` + `<PopoverContent>` children.
#[component]
pub fn Popover(props: PopoverProps, cx: Scope<PopoverEvent>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let has_slot = props.trigger.get_untracked().is_some();
    let state = OpenContext::new(props.open, props.default_open, move |open| {
        cx.emit(PopoverEvent::OpenChange(open));
    });
    let anchor = element_ref();
    provide_context(PopoverContext {
        inline_mode: !has_slot,
        open: state.clone(),
        anchor,
        side: props.side,
        align: props.align,
        side_offset: props.side_offset,
    });
    if has_slot {
        let shown = state.clone();
        let change_state = state.clone();
        let trigger_state = state.clone();
        base_popover()
            .open(move || Some(shown.get()))
            .placement(props.side)
            .align(props.align)
            .offset(move || Points(props.side_offset.get()))
            .popup_style(move |s| {
                wp_overlay_surface(s, t)
                    .min_w(px(220.0))
                    .p(px(tokens::SPACE_4))
            })
            .on_open_change(move |e: &nsh_base::PopoverEvent| {
                if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                    change_state.set(*next);
                }
            })
            .trigger(props.trigger.place(move |tr| {
                let s = trigger_state.clone();
                tr.on_press(move || s.set(!untracked(|| s.get())))
            }))
            .child(props.children)
            .into_element()
    } else {
        view().child(props.children).into_element()
    }
}

/// Props of [`PopoverTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverTriggerProps {
    /// Disables toggling when pressed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Trigger content.
    pub children: Prop<Children>,
}

/// Trigger element for [`Popover`].
#[component]
pub fn PopoverTrigger(props: PopoverTriggerProps) -> impl IntoElement {
    let ctx = use_context::<PopoverContext>();
    let mut el = view()
        .role(AccessibilityRole::Button)
        .cursor_pointer()
        .disabled(props.disabled);
    if let Some(ctx) = ctx {
        let open_acc = ctx.open.clone();
        let open_toggle = ctx.open.clone();
        el = attach_trigger_press(
            el.element_ref(&ctx.anchor)
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(open_acc.get()),
                    has_popup: true,
                    ..AccessibilityState::default()
                }),
            props.disabled,
            move || open_toggle.set(!untracked(|| open_toggle.get())),
        );
    }
    el.child(props.children)
}

/// Props of [`PopoverContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverContentProps {
    /// Optional Tailwind classes applied to the popup card.
    pub class: Prop<Option<SharedString>>,
    /// Content rendered inside the popover card.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Sharp `0px` `2px`-bordered Metro card displayed by [`Popover`].
#[component]
pub fn PopoverContent(props: PopoverContentProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let ctx = use_context::<PopoverContext>();
    match ctx {
        Some(c) if c.inline_mode => {
            let shown = c.open.clone();
            let change_state = c.open.clone();
            let anchor_target = c.anchor;
            base_popover()
                .open(move || Some(shown.get()))
                .anchor(move || Option::<ElementTarget>::from(anchor_target))
                .placement(c.side)
                .align(c.align)
                .offset(move || Points(c.side_offset.get()))
                .popup_class(props.class)
                .popup_style(move |s| {
                    wp_overlay_surface(s, t)
                        .min_w(px(220.0))
                        .p(px(tokens::SPACE_4))
                })
                .on_open_change(move |e: &nsh_base::PopoverEvent| {
                    if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                        change_state.set(*next);
                    }
                })
                .child(
                    view()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(props.children),
                )
                .into_element()
        }
        _ => view()
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .app_class(props.class)
            .child(props.children)
            .into_element(),
    }
}

#[derive(Clone)]
struct HoverCardContext {
    inline_mode: bool,
    open: OpenContext,
    anchor: ElementRef,
    side: Prop<Placement>,
    align: Prop<Align>,
    side_offset: Prop<f32>,
    open_delay: Prop<f64>,
    close_delay: Prop<f64>,
    over_trigger: Stored<bool>,
    over_card: Stored<bool>,
    pending: Stored<Option<Spawned<()>>>,
}

impl HoverCardContext {
    fn schedule(&self, next: bool, delay_ms: f64) {
        if let Some(task) = self.pending.replace(None) {
            task.cancel();
        }
        let open = self.open.clone();
        let over_trigger = self.over_trigger;
        let over_card = self.over_card;
        let pending = self.pending;
        let ms = delay_ms.max(0.0) as u64;
        let task = set_timeout(Duration::from_millis(ms), move || {
            pending.replace(None);
            if next || (!over_trigger.get() && !over_card.get()) {
                open.set(next);
            }
        });
        self.pending.replace(Some(task));
    }
}

/// Props of [`HoverCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HoverCardProps {
    /// Controlled open state; write back in `onOpenChange`.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Delay in milliseconds before opening on hover (default `400.0`).
    #[prop(default = 400.0)]
    pub open_delay: Prop<f64>,
    /// Delay in milliseconds before closing after pointer leaves (default `200.0`).
    #[prop(default = 200.0)]
    pub close_delay: Prop<f64>,
    /// Side of the trigger (`"bottom"` by default).
    #[prop(default)]
    pub side: Prop<Placement>,
    /// Alignment along the trigger (`"center"` by default).
    #[prop(default)]
    pub align: Prop<Align>,
    /// Gap between trigger and hover card in points (default `4.0`).
    #[prop(default = 4.0)]
    pub side_offset: Prop<f32>,
    /// Optional trigger slot; omit when using [`HoverCardTrigger`] as a child.
    pub trigger: Prop<Option<Slot>>,
    /// Trigger and/or [`HoverCardContent`] children.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`HoverCard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HoverCardEvent {
    /// Emitted when the hover card requests to open or close.
    #[args(open)]
    OpenChange(bool),
}

/// Sharp `0px` `2px`-bordered Metro preview card shown when hovering its trigger.
#[component]
pub fn HoverCard(props: HoverCardProps, cx: Scope<HoverCardEvent>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let has_slot = props.trigger.get_untracked().is_some();
    let state = OpenContext::new(props.open, props.default_open, move |open| {
        cx.emit(HoverCardEvent::OpenChange(open));
    });
    let anchor = element_ref();
    provide_context(HoverCardContext {
        inline_mode: !has_slot,
        open: state.clone(),
        anchor,
        side: props.side,
        align: props.align,
        side_offset: props.side_offset,
        open_delay: props.open_delay,
        close_delay: props.close_delay,
        over_trigger: stored(false),
        over_card: stored(false),
        pending: stored(None),
    });
    if has_slot {
        let shown = state.clone();
        let change = state.clone();
        base_hover_card()
            .open(move || Some(shown.get()))
            .open_delay(props.open_delay)
            .close_delay(props.close_delay)
            .placement(props.side)
            .align(props.align)
            .offset(move || Points(props.side_offset.get()))
            .popup_style(move |s| {
                wp_overlay_surface(s, t)
                    .w(px(260.0))
                    .max_w(relative(1.0))
                    .p(px(tokens::SPACE_4))
            })
            .on_open_change(move |e: &nsh_base::HoverCardEvent| {
                if let nsh_base::HoverCardEvent::OpenChange(next, _) = e {
                    change.set(*next);
                }
            })
            .trigger(props.trigger.place(|tr| tr))
            .child(props.children)
            .into_element()
    } else {
        view().child(props.children).into_element()
    }
}

/// Props of [`HoverCardTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HoverCardTriggerProps {
    /// Trigger content.
    pub children: Prop<Children>,
}

/// Trigger element for [`HoverCard`].
#[component]
pub fn HoverCardTrigger(props: HoverCardTriggerProps) -> impl IntoElement {
    let ctx = use_context::<HoverCardContext>();
    let mut el = view().cursor_pointer();
    if let Some(c) = ctx.filter(|c| c.inline_mode) {
        let enter_ctx = c.clone();
        let leave_ctx = c.clone();
        let press_ctx = c.clone();
        let focus_ctx = c.clone();
        let blur_ctx = c.clone();
        el = el
            .element_ref(&c.anchor)
            .focusable(true)
            .on_mouse_enter(move |_: &MouseEvent| {
                enter_ctx.over_trigger.replace(true);
                enter_ctx.schedule(true, enter_ctx.open_delay.get_untracked());
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                leave_ctx.over_trigger.replace(false);
                leave_ctx.schedule(false, leave_ctx.close_delay.get_untracked());
            })
            .on_press(move || {
                let next = !press_ctx.open.get();
                press_ctx.open.set(next);
            })
            .on_focus(move || {
                focus_ctx.open.set(true);
            })
            .on_blur(move || {
                blur_ctx.schedule(false, blur_ctx.close_delay.get_untracked());
            });
    }
    el.child(props.children)
}

/// Props of [`HoverCardContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HoverCardContentProps {
    /// Optional Tailwind classes applied to the preview card.
    pub class: Prop<Option<SharedString>>,
    /// Preview card content.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Sharp `0px` `2px`-bordered preview surface of a [`HoverCard`].
#[component]
pub fn HoverCardContent(props: HoverCardContentProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let ctx = use_context::<HoverCardContext>();
    match ctx {
        Some(c) if c.inline_mode => {
            let shown = c.open.clone();
            let change = c.open.clone();
            let enter_ctx = c.clone();
            let leave_ctx = c.clone();
            let anchor_target = c.anchor;
            base_popover()
                .open(move || Some(shown.get()))
                .anchor(move || Option::<ElementTarget>::from(anchor_target))
                .placement(c.side)
                .align(c.align)
                .offset(move || Points(c.side_offset.get()))
                .popup_class(props.class)
                .popup_style(move |s| {
                    wp_overlay_surface(s, t)
                        .w(px(260.0))
                        .max_w(relative(1.0))
                        .p(px(tokens::SPACE_4))
                })
                .on_open_change(move |e: &nsh_base::PopoverEvent| {
                    if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                        change.set(*next);
                    }
                })
                .child(
                    view()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .on_mouse_enter(move |_: &MouseEvent| {
                            enter_ctx.over_card.replace(true);
                            if let Some(task) = enter_ctx.pending.replace(None) {
                                task.cancel();
                            }
                        })
                        .on_mouse_leave(move |_: &MouseEvent| {
                            leave_ctx.over_card.replace(false);
                            leave_ctx.schedule(false, leave_ctx.close_delay.get_untracked());
                        })
                        .child(props.children),
                )
                .into_element()
        }
        _ => view()
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .app_class(props.class)
            .child(props.children)
            .into_element(),
    }
}

/// Props of [`Tooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipProps {
    /// Text shown inside the sharp Metro tooltip.
    pub label: Prop<SharedString>,
    /// Optional shortcut text displayed after the label in monospace.
    pub shortcut: Prop<Option<SharedString>>,
    /// Side of the trigger when wrapping `children` (default `"top"`).
    #[prop(default = Placement::Top)]
    pub side: Prop<Placement>,
    /// Delay in milliseconds before showing on hover when wrapping `children` (default `350`).
    #[prop(default = 350.0)]
    pub delay_duration: Prop<f64>,
    /// Optional wrapped target element; omit when passing `<Tooltip label="..." />` to `.tooltip(...)`.
    pub children: Prop<Children>,
}

fn tooltip_bubble(
    t: WpThemeHandle,
    label_prop: Prop<SharedString>,
    shortcut_prop: Prop<Option<SharedString>>,
) -> View {
    reset_inherited(view())
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .max_w(relative(1.0))
        .px(px(tokens::SPACE_3))
        .py(px(tokens::SPACE_1))
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .border_color(move || t.control_border())
        .bg(move || t.chrome())
        .child(caption(text(move || label_prop.get())).text_color(move || t.foreground()))
        .child(dynamic(move || {
            shortcut_prop.get().map(|keys| {
                caption(text(keys))
                    .font_family(tokens::font_mono())
                    .text_color(move || t.subtle())
            })
        }))
}

/// Sharp `0px` `2px`-bordered Metro tooltip. Works both as a `.tooltip(...)`
/// slot (`<Tooltip label="Save" />`) and as a wrapper around a child element.
#[component]
pub fn Tooltip(props: TooltipProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    if props.children.get_untracked().is_empty() {
        tooltip_bubble(t, props.label, props.shortcut).into_element()
    } else {
        let anchor = element_ref();
        let touch_open = signal(false);
        let hide_gen = stored(0_u64);
        view()
            .element_ref(&anchor)
            .tooltip(
                nsh_base::tooltip()
                    .placement(props.side)
                    .delay(props.delay_duration)
                    .offset(px(6.0))
                    .child(tooltip_bubble(t, props.label, props.shortcut)),
            )
            .on_long_press(move || {
                trigger_haptic(WpHaptic::Light);
                touch_open.set(true);
                let generation = hide_gen.get().wrapping_add(1);
                hide_gen.replace(generation);
                if try_os().is_some() {
                    set_timeout(Duration::from_millis(2200), move || {
                        if hide_gen.get() == generation {
                            let _ = touch_open.try_set(false);
                        }
                    });
                }
            })
            .child(props.children)
            .child(
                base_popover()
                    .open(move || Some(touch_open.get()))
                    .anchor(move || Option::<ElementTarget>::from(anchor))
                    .placement(props.side)
                    .offset(px(6.0))
                    .on_open_change(move |e: &nsh_base::PopoverEvent| {
                        if let nsh_base::PopoverEvent::OpenChange(open, _) = e {
                            touch_open.set(*open);
                        }
                    })
                    .child(tooltip_bubble(t, props.label, props.shortcut)),
            )
            .into_element()
    }
}

// ===========================================================================
// 5. Command, CommandDialog & Composable Command Parts
// ===========================================================================

/// Data entry for data-driven [`Command`] / [`CommandDialog`] (`items` prop).
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct CommandOption {
    /// Unique identifier emitted in `onSelect`.
    pub id: SharedString,
    /// Display label matched by the search query.
    pub label: SharedString,
    /// Optional Windows Phone icon before the label.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// Optional keyboard shortcut displayed at the trailing edge.
    #[prop(skip_none)]
    pub shortcut: Option<SharedString>,
    /// Extra search keywords matched alongside `label`.
    #[prop(default)]
    pub keywords: Vec<SharedString>,
    /// Group heading for adjacent items.
    #[prop(skip_none)]
    pub group: Option<SharedString>,
    /// Disables selecting this item.
    #[prop(default)]
    pub disabled: bool,
    /// Marks this item as currently active/checked.
    #[prop(default)]
    pub checked: bool,
}

impl CommandOption {
    /// Creates a new [`CommandOption`] with `id` and display `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            ..Self::default()
        }
    }

    /// Sets the leading icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the trailing shortcut text.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Adds extra search keywords.
    pub fn keywords<I, S>(mut self, keywords: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.keywords.extend(keywords.into_iter().map(Into::into));
        self
    }

    /// Sets the group heading.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Sets whether this item is disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets whether this item is checked/active.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    fn to_base(&self) -> nsh_base::CommandItem {
        let mut item = nsh_base::CommandItem::new(self.id.clone(), self.label.clone())
            .keywords(self.keywords.iter().cloned())
            .disabled(self.disabled)
            .checked(self.checked);
        if let Some(group) = &self.group {
            item = item.group(group.clone());
        }
        if let Some(shortcut) = &self.shortcut {
            item = item.shortcut(shortcut.clone());
        }
        item
    }
}

#[derive(Clone)]
struct CommandContext {
    query: Signal<SharedString>,
    input_focused: Signal<bool>,
    registered: Rc<RefCell<Vec<(u64, String, u64)>>>,
    version: Signal<u64>,
    next_id: Rc<Cell<u64>>,
    on_select: Rc<dyn Fn(SharedString)>,
    on_query_change: Rc<dyn Fn(SharedString)>,
    on_cancel: Rc<dyn Fn()>,
}

impl CommandContext {
    fn register_item(&self, group_id: u64, search_text: String) -> u64 {
        let id = self.next_id.get() + 1;
        self.next_id.set(id);
        self.registered.borrow_mut().push((id, search_text, group_id));
        self.version.set(self.version.get_untracked().wrapping_add(1));
        id
    }

    fn unregister_item(&self, id: u64) {
        self.registered.borrow_mut().retain(|(i, _, _)| *i != id);
        let v = self.version;
        let _ = v.try_get();
        v.update(|n| *n = n.wrapping_add(1));
    }

    fn matches(&self, needle_source: &str) -> bool {
        let q = self.query.get().trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        needle_source.to_lowercase().contains(&q)
    }

    fn any_match(&self) -> bool {
        let _ = self.version.get();
        let q = self.query.get().trim().to_lowercase();
        if q.is_empty() {
            return !self.registered.borrow().is_empty();
        }
        self.registered
            .borrow()
            .iter()
            .any(|(_, s, _)| s.to_lowercase().contains(&q))
    }

    fn group_has_match(&self, group_id: u64) -> bool {
        let _ = self.version.get();
        let q = self.query.get().trim().to_lowercase();
        self.registered
            .borrow()
            .iter()
            .filter(|(_, _, gid)| *gid == group_id)
            .any(|(_, s, _)| q.is_empty() || s.to_lowercase().contains(&q))
    }
}

#[derive(Clone, Copy)]
struct CommandGroupContext {
    id: u64,
}

/// Props of [`Command`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandProps {
    /// Data-driven items for virtualized `nsh_base::Command`; omit to use composable children.
    #[prop(default)]
    pub items: Prop<Vec<CommandOption>>,
    /// Controlled search query.
    pub query: Prop<Option<SharedString>>,
    /// Search placeholder text (default `"type a command or search..."`).
    pub placeholder: Prop<Option<SharedString>>,
    /// Empty state message shown when no item matches (default `"no results found"`).
    pub empty: Prop<Option<SharedString>>,
    /// Focus the search input automatically on mount.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Accessible label for the command list.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Composable children (`CommandInput`, `CommandList`, `CommandEmpty`, `CommandGroup`, `CommandItem`, `CommandSeparator`).
    pub children: Prop<Children>,
}

/// Events emitted by [`Command`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandEvents {
    /// Emitted when an item is selected (`id` or `label`).
    #[args(id)]
    Select(SharedString),
    /// Emitted when the search query changes.
    #[args(query)]
    QueryChange(SharedString),
    /// Emitted when Escape is pressed with an empty query.
    Cancel,
}

/// Metro command palette supporting both data-driven `items` and composable
/// `<CommandInput>` / `<CommandList>` / `<CommandGroup>` / `<CommandItem>` children.
#[component]
pub fn Command(props: CommandProps, cx: Scope<CommandEvents>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let items_prop = props.items;
    let has_data_items = items_prop.with_untracked(|v| !v.is_empty())
        || props.children.get_untracked().is_empty();

    if has_data_items {
        let base_items = computed(move || {
            items_prop.with(|list| list.iter().map(CommandOption::to_base).collect::<Vec<_>>())
        });
        let empty = props.empty;
        base_command()
            .items(base_items)
            .query(props.query)
            .placeholder(move || {
                props
                    .placeholder
                    .get()
                    .or_else(|| Some("type a command or search...".into()))
            })
            .auto_focus(props.auto_focus)
            .accessibility_label(props.accessibility_label)
            .style_with(move |s| {
                wp_overlay_surface(s, t)
                    .w_full()
                    .flex_col()
                    .overflow_hidden()
            })
            .search_bar_style(move |s| {
                s.flex_row()
                    .items_center()
                    .gap(px(tokens::SPACE_2))
                    .px(px(tokens::SPACE_3))
                    .py(px(tokens::SPACE_2))
                    .border_b(px(tokens::BORDER))
                    .border_color(move || t.border())
            })
            .search_prefix(
                icon(IconName::Search)
                    .size(px(16.0))
                    .text_color(move || t.subtle()),
            )
            .search_style(move |s| {
                s.w_full()
                    .flex_1()
                    .min_h(px(36.0))
                    .text_color(move || t.foreground())
                    .placeholder_color(move || t.dim())
                    .text_size(px(tokens::TYPE_BODY))
            })
            .list_style(|s| s.max_h(px(320.0)).py(px(tokens::SPACE_1)))
            .item_class(Some("focus:bg-wp-accent focus:text-on-accent hover:bg-foreground/8 disabled:opacity-40".into()))
            .item_style(move |s| {
                s.flex_col()
                    .items_stretch()
                    .px(px(tokens::SPACE_3))
                    .py(px(tokens::SPACE_2))
                    .min_h(px(tokens::TOUCH_TARGET))
                    .justify_center()
                    .text_color(move || t.foreground())
            })
            .group_style(move |s| {
                s.px(px(tokens::SPACE_3))
                    .pt(px(tokens::SPACE_3))
                    .pb(px(tokens::SPACE_1))
                    .text_size(px(tokens::TYPE_KICKER))
                    .font_weight(FontWeight::SEMIBOLD)
                    .uppercase()
                    .text_color(move || t.subtle())
            })
            .separator_style(move |s| {
                s.h(px(tokens::HAIRLINE))
                    .my(px(tokens::SPACE_1))
                    .bg(move || t.border())
            })
            .render_item(move |entry: &CommandEntry| {
                let item = items_prop
                    .with_untracked(|list| list.iter().find(|i| i.id == entry.id).cloned());
                let (glyph, shortcut) = item.map(|i| (i.icon, i.shortcut)).unwrap_or_default();
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(tokens::SPACE_3))
                    .child(glyph.map(|name| icon(name).size(px(16.0))))
                    .child(body(text(entry.label.clone())).flex_1())
                    .child(shortcut.map(|keys| {
                        caption(text(keys))
                            .font_family(tokens::font_mono())
                            .opacity(0.75)
                    }))
            })
            .empty(dynamic(move || {
                let words = empty.get().unwrap_or_else(|| "no results found".into());
                Some(
                    view()
                        .py(px(tokens::SPACE_6))
                        .px(px(tokens::SPACE_4))
                        .items_center()
                        .child(body(text(words)).text_color(move || t.subtle()))
                        .into_element(),
                )
            }))
            .on_select(move |id: &SharedString| cx.emit(CommandEvents::Select(id.clone())))
            .on_query_change(move |q: &SharedString| cx.emit(CommandEvents::QueryChange(q.clone())))
            .on_cancel(move || cx.emit(CommandEvents::Cancel))
            .into_element()
    } else {
        let query = signal(props.query.get_untracked().unwrap_or_default());
        effect(move || {
            if let Some(q) = props.query.get() {
                query.set(q);
            }
        });
        let ctx = CommandContext {
            query,
            input_focused: signal(false),
            registered: Rc::new(RefCell::new(Vec::new())),
            version: signal(0),
            next_id: Rc::new(Cell::new(0)),
            on_select: Rc::new(move |id| cx.emit(CommandEvents::Select(id))),
            on_query_change: Rc::new(move |q| cx.emit(CommandEvents::QueryChange(q))),
            on_cancel: Rc::new(move || cx.emit(CommandEvents::Cancel)),
        };
        let key_ctx = ctx.clone();
        let esc_ctx = ctx.clone();
        let handle_escape = Rc::new(move || {
            if !esc_ctx.query.get_untracked().is_empty() {
                let empty: SharedString = "".into();
                esc_ctx.query.set(empty.clone());
                (esc_ctx.on_query_change)(empty);
            } else {
                (esc_ctx.on_cancel)();
            }
        });
        let esc_window = handle_escape.clone();
        let focus_sig = ctx.input_focused;
        effect(move || {
            if !focus_sig.get() {
                return;
            }
            let esc = esc_window.clone();
            on_key_with(
                "escape",
                KeyOptions {
                    when: When::Always,
                    repeat: false,
                    ..Default::default()
                },
                move |_| esc(),
            );
        });
        let esc_view = handle_escape;
        provide_context(ctx);
        wp_overlay_surface(view(), t)
            .w_full()
            .flex_col()
            .overflow_hidden()
            .on_key_down(move |e: &KeyEvent| {
                if !key_ctx.input_focused.get_untracked() && e.key.eq_ignore_ascii_case("escape") {
                    esc_view();
                }
            })
            .child(props.children)
            .into_element()
    }
}

/// Props of [`CommandDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandDialogProps {
    /// Controlled open state; write back in `onOpenChange`.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional accessible dialog title (default `"Command Palette"`).
    pub title: Prop<Option<SharedString>>,
    /// Data-driven items passed to the inner [`Command`].
    #[prop(default)]
    pub items: Prop<Vec<CommandOption>>,
    /// Search placeholder text.
    pub placeholder: Prop<Option<SharedString>>,
    /// Empty state message.
    pub empty: Prop<Option<SharedString>>,
    /// Composable children when `items` is empty.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`CommandDialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandDialogEvent {
    /// Emitted when the command dialog opens or closes.
    #[args(open)]
    OpenChange(bool),
    /// Emitted when a command item is selected.
    #[args(id)]
    Select(SharedString),
}

/// Modal Metro dialog hosting a [`Command`] palette with `Swivel` entrance.
#[component]
pub fn CommandDialog(props: CommandDialogProps, cx: Scope<CommandDialogEvent>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let state = OpenContext::new(props.open, props.default_open, move |open| {
        cx.emit(CommandDialogEvent::OpenChange(open));
    })
    .provide();
    let shown = state.clone();
    let presence = WpPresence::with_default(move || shown.get());
    let rotate_x = presence.progress.interpolate(&[0.0, 1.0], &[-45.0, 0.0]);
    when(
        move || presence.mounted.get(),
        move || {
            let cancel_state = state.clone();
            let scrim_state = state.clone();
            let cancel_cmd = state.clone();
            let select_cmd = state.clone();
            base_modal()
                .role(AccessibilityRole::Dialog)
                .status_bar_translucent(true)
                .animation(ModalAnimation::None)
                .pointer_events(move || presence.pointer_events())
                .label(move || props.title.get().unwrap_or_else(|| "Command Palette".into()))
                .close_on_escape(false)
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        cancel_state.set(false);
                    }
                })
                .flex_1()
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .bg(move || t.scrim())
                        .bind_opacity(&presence.progress)
                        .pointer_events(move || presence.pointer_events())
                        .focusable(false)
                        .on_press(move || {
                            if !presence.closing.get_untracked() {
                                scrim_state.set(false);
                            }
                        }),
                )
                .child(
                    wp_perspective_stage(
                        view()
                            .absolute()
                            .inset_0()
                            .flex_col()
                            .items_center()
                            .justify_start()
                            .pt(move || px(56.0 + safe_area().top.0))
                            .pb(move || ime_bottom_inset(tokens::SPACE_4))
                            .pl(move || safe_left(tokens::SPACE_4))
                            .pr(move || safe_right(tokens::SPACE_4))
                            .pointer_events(move || {
                                if presence.closing.get() {
                                    PointerEvents::None
                                } else {
                                    PointerEvents::BoxNone
                                }
                            }),
                    )
                    .child(
                        view()
                            .origin_top()
                            .bind_opacity(&presence.progress)
                            .bind_transform(TransformKind::RotateX, &rotate_x)
                            .pointer_events(move || presence.pointer_events())
                            .w_full()
                            .max_w(relative(1.0))
                            .style_when(
                                move || window().width >= px(600.0),
                                |s| s.max_w(px(480.0)),
                            )
                            .child(
                                command()
                                    .items(props.items)
                                    .placeholder(props.placeholder)
                                    .empty(props.empty)
                                    .auto_focus(true)
                                    .on_select(move |id: &SharedString| {
                                        cx.emit(CommandDialogEvent::Select(id.clone()));
                                        select_cmd.set(false);
                                    })
                                    .on_cancel(move || cancel_cmd.set(false))
                                    .child(props.children),
                            ),
                    ),
                )
        },
    )
}

/// Props of [`CommandInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandInputProps {
    /// Placeholder text shown when query is empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Controlled query value (optional).
    pub value: Prop<Option<SharedString>>,
    /// Focus input automatically when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
}

/// Events emitted by [`CommandInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandInputEvent {
    /// Emitted whenever the search text changes.
    #[args(value)]
    ValueChange(SharedString),
}

/// Search field for a composable [`Command`].
#[component]
pub fn CommandInput(props: CommandInputProps, cx: Scope<CommandInputEvent>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let ctx = use_context::<CommandContext>();
    let ctx_val = ctx.clone();
    let val = move || {
        props
            .value
            .get()
            .or_else(|| ctx_val.as_ref().map(|c| c.query.get()))
            .unwrap_or_default()
            .to_string()
    };
    let placeholder = move || {
        props
            .placeholder
            .get()
            .unwrap_or_else(|| "type a command or search...".into())
            .to_string()
    };
    let focus_ctx = ctx.clone();
    let blur_ctx = ctx.clone();
    view()
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .px(px(tokens::SPACE_3))
        .py(px(tokens::SPACE_2))
        .border_b(px(tokens::BORDER))
        .border_color(move || t.border())
        .child(
            icon(IconName::Search)
                .size(px(16.0))
                .text_color(move || t.subtle()),
        )
        .child(
            base_input()
                .flex_1()
                .min_h(px(36.0))
                .value(val)
                .placeholder(placeholder)
                .return_key_type(ReturnKeyType::Search)
                .auto_focus(props.auto_focus)
                .text_color(move || t.foreground())
                .placeholder_color(move || {
                    let c = t.dim();
                    match t.mode() {
                        crate::theme::ThemeMode::Light => c.light,
                        crate::theme::ThemeMode::Dark => c.dark,
                    }
                })
                .text_size(px(tokens::TYPE_BODY))
                .on_focus(move || {
                    if let Some(c) = &focus_ctx {
                        c.input_focused.set(true);
                    }
                })
                .on_blur(move || {
                    if let Some(c) = &blur_ctx {
                        c.input_focused.set(false);
                    }
                })
                .on_change(move |next: &str| {
                    let next_ss: SharedString = next.to_owned().into();
                    if let Some(c) = &ctx {
                        c.query.set(next_ss.clone());
                        (c.on_query_change)(next_ss.clone());
                    }
                    cx.emit(CommandInputEvent::ValueChange(next_ss));
                }),
        )
}

/// Props of [`CommandList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandListProps {
    /// Scrollable list contents (`CommandEmpty`, `CommandGroup`, `CommandItem`, `CommandSeparator`).
    pub children: Prop<Children>,
}

/// Scrollable Metro container for composable [`Command`] items and groups.
#[component]
pub fn CommandList(props: CommandListProps) -> impl IntoElement {
    wp_scroll()
        .max_h(px(320.0))
        .py(px(tokens::SPACE_1))
        .child(props.children)
}

/// Props of [`CommandEmpty`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandEmptyProps {
    /// Message shown when no items match the current query.
    pub text: Prop<Option<SharedString>>,
    /// Optional custom empty state content.
    pub children: Prop<Children>,
}

/// Empty state shown inside [`CommandList`] when no [`CommandItem`] matches.
#[component]
pub fn CommandEmpty(props: CommandEmptyProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let ctx = use_context::<CommandContext>();
    let is_empty = move || ctx.as_ref().is_some_and(|c| !c.any_match());
    when(is_empty, move || {
        view()
            .py(px(tokens::SPACE_6))
            .px(px(tokens::SPACE_4))
            .items_center()
            .child(dynamic(move || {
                props
                    .text
                    .get()
                    .map(|msg| body(text(msg)).text_color(move || t.subtle()).into_element())
            }))
            .child(props.children)
    })
}

/// Props of [`CommandGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandGroupProps {
    /// Uppercase Metro group heading.
    pub heading: Prop<Option<SharedString>>,
    /// [`CommandItem`] children belonging to this group.
    pub children: Prop<Children>,
}

/// Section container with uppercase kicker heading inside [`CommandList`].
#[component]
pub fn CommandGroup(props: CommandGroupProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let ctx = use_context::<CommandContext>();
    let gid = ctx.as_ref().map_or(0, |c| {
        let id = c.next_id.get() + 1;
        c.next_id.set(id);
        id
    });
    provide_context(CommandGroupContext { id: gid });
    let visible = move || ctx.as_ref().is_none_or(|c| c.group_has_match(gid));
    view()
        .style_when(move || !visible(), |s| s.hidden())
        .flex_col()
        .child(dynamic(move || {
            props.heading.get().map(|h| {
                kicker(text(h))
                    .px(px(tokens::SPACE_3))
                    .pt(px(tokens::SPACE_3))
                    .pb(px(tokens::SPACE_1))
                    .text_color(move || t.subtle())
                    .into_element()
            })
        }))
        .child(props.children)
}

/// Props of [`CommandItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandItemProps {
    /// Visible label of the command item.
    pub label: Prop<SharedString>,
    /// Optional value/id emitted on select (defaults to `label`).
    pub value: Prop<Option<SharedString>>,
    /// Optional leading Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Disables selecting this item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Trailing content such as [`CommandShortcut`].
    pub children: Prop<Children>,
}

/// Events emitted by [`CommandItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandItemEvent {
    /// Emitted when this command item is chosen.
    Select,
}

/// Interactive Metro command row inside [`CommandGroup`] / [`CommandList`].
#[component]
pub fn CommandItem(props: CommandItemProps, cx: Scope<CommandItemEvent>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let ctx = use_context::<CommandContext>();
    let group_id = use_context::<CommandGroupContext>().map_or(0, |g| g.id);
    if let Some(c) = &ctx {
        let initial = props.label.get_untracked().to_string();
        let reg_id = c.register_item(group_id, initial);
        let c_clean = c.clone();
        cleanup(move || c_clean.unregister_item(reg_id));
    }
    let filter_ctx = ctx.clone();
    let matches = move || {
        let lbl = props.label.get();
        filter_ctx.as_ref().is_none_or(|c| c.matches(&lbl))
    };
    let on_ctx = ctx.clone();
    transition_colors(view())
        .style_when(move || !matches(), |s| s.hidden())
        .role(AccessibilityRole::Button)
        .cursor_pointer()
        .disabled(props.disabled)
        .min_h(px(tokens::TOUCH_TARGET))
        .px(px(tokens::SPACE_3))
        .py(px(tokens::SPACE_2))
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_3))
        .text_color(move || t.foreground())
        .hover(move |s| s.bg(move || t.foreground().opacity(0.08)))
        .focus(move |s| s.bg(move || t.accent()).text_color(move || t.on_accent()))
        .active(move |s| {
            press_tilt(s, move || props.disabled.get())
                .bg(move || t.accent())
                .text_color(move || t.on_accent())
        })
        .disabled_style(|s| s.opacity(0.4))
        .on_press(move || {
            if props.disabled.get_untracked() {
                return;
            }
            cx.emit(CommandItemEvent::Select);
            if let Some(c) = &on_ctx {
                let id = props
                    .value
                    .get_untracked()
                    .unwrap_or_else(|| props.label.get_untracked());
                (c.on_select)(id);
            }
        })
        .child(dynamic(move || {
            props.icon.get().map(|name| icon(name).size(px(16.0)))
        }))
        .child(body(text(move || props.label.get())).flex_1())
        .child(props.children)
}

/// Hairline separator between groups inside [`CommandList`].
#[component]
pub fn CommandSeparator() -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    view()
        .w_full()
        .h(px(tokens::HAIRLINE))
        .my(px(tokens::SPACE_1))
        .bg(move || t.border())
}

/// Props of [`CommandShortcut`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandShortcutProps {
    /// Shortcut text displayed at the trailing end of a [`CommandItem`].
    pub keys: Prop<SharedString>,
}

/// Trailing monospace keyboard shortcut hint inside [`CommandItem`].
#[component]
pub fn CommandShortcut(props: CommandShortcutProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    caption(text(props.keys))
        .font_family(tokens::font_mono())
        .text_color(move || t.subtle())
}

// ===========================================================================
// 6. SelectionBar, SelectionBarAction, SelectionBarClear
// ===========================================================================

/// Edge where a [`SelectionBar`] docks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SelectionBarEdge {
    /// Sticky bar docked at the bottom edge (default).
    #[default]
    Bottom,
    /// Sticky bar docked at the top edge.
    Top,
}

#[derive(Clone)]
struct SelectionBarContext {
    clear: Rc<dyn Fn()>,
}

/// Props of [`SelectionBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectionBarProps {
    /// Number of selected items; when `open` is `None`, the bar shows while `count > 0`.
    #[prop(default)]
    pub count: Prop<u32>,
    /// Explicit controlled visibility override.
    pub open: Prop<Option<bool>>,
    /// Custom selection count label (defaults to `"{count} selected"`).
    pub label: Prop<Option<SharedString>>,
    /// Edge where the sticky Metro bar docks (`"bottom"` or `"top"`).
    #[prop(default)]
    pub edge: Prop<SelectionBarEdge>,
    /// Action buttons ([`SelectionBarAction`], [`SelectionBarClear`]).
    pub children: Prop<Children>,
}

/// Events emitted by [`SelectionBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectionBarEvent {
    /// Emitted when [`SelectionBarClear`] is pressed or Escape is hit in the bar.
    Clear,
}

/// Sticky Metro multi-select action bar showing selected item count and bulk actions.
#[component]
pub fn SelectionBar(props: SelectionBarProps, cx: Scope<SelectionBarEvent>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let is_open = move || props.open.get().unwrap_or_else(|| props.count.get() > 0);
    let presence = WpPresence::with_default(is_open);
    let slide_top = presence.progress.interpolate(&[0.0, 1.0], &[-24.0, 0.0]);
    let slide_bottom = presence.progress.interpolate(&[0.0, 1.0], &[24.0, 0.0]);
    provide_context(SelectionBarContext {
        clear: Rc::new(move || cx.emit(SelectionBarEvent::Clear)),
    });
    when(move || presence.mounted.get(), move || {
        let count_text = move || {
            props
                .label
                .get()
                .unwrap_or_else(|| format!("{} selected", props.count.get()).into())
        };
        let is_top = move || props.edge.get() == SelectionBarEdge::Top;
        let v = view()
            .w_full()
            .pointer_events(move || presence.pointer_events())
            .bind_opacity(&presence.progress);
        let v = if props.edge.get_untracked() == SelectionBarEdge::Top {
            v.bind_translate_y(&slide_top)
        } else {
            v.bind_translate_y(&slide_bottom)
        };
        v
            .on_key_down(move |e: &KeyEvent| {
                if e.key == "Escape" {
                    cx.emit(SelectionBarEvent::Clear);
                }
            })
            .child(
                base_toolbar()
                    .accessibility_label(move || Some(count_text()))
                    .w_full()
                    .min_h(px(56.0))
                    .px(px(tokens::SPACE_4))
                    .py(px(tokens::SPACE_2))
                    .bg(move || t.chrome())
                    .text_color(move || t.foreground())
                    .rounded(px(tokens::RADIUS))
                    .style_when(is_top, |s| {
                        s.border_b(px(tokens::ACCENT_BAR))
                            .border_color(move || t.accent())
                    })
                    .style_when(move || !is_top(), |s| {
                        s.border_t(px(tokens::ACCENT_BAR))
                            .border_color(move || t.accent())
                    })
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(tokens::SPACE_3))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_3))
                            .child(
                                view()
                                    .px(px(tokens::SPACE_2))
                                    .py(px(tokens::SPACE_1))
                                    .bg(move || t.accent())
                                    .text_color(move || t.on_accent())
                                    .child(
                                        body(text(move || props.count.get().to_string()))
                                            .font_weight(FontWeight::BOLD)
                                            .tabular_nums(),
                                    ),
                            )
                            .child(subtitle(text(count_text)).text_color(move || t.foreground())),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(tokens::SPACE_2))
                            .child(props.children),
                    ),
            )
    })
}

/// Props of [`SelectionBarAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectionBarActionProps {
    /// Action label text.
    pub label: Prop<SharedString>,
    /// Optional leading Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Renders the action in destructive danger styling.
    #[prop(default)]
    pub destructive: Prop<bool>,
    /// Disables the action button.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`SelectionBarAction`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectionBarActionEvent {
    /// Emitted when this bulk action is pressed.
    Press,
}

/// Action button inside a [`SelectionBar`].
#[component]
pub fn SelectionBarAction(
    props: SelectionBarActionProps,
    cx: Scope<SelectionBarActionEvent>,
) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let disabled = move || props.disabled.get();
    let destructive = move || props.destructive.get();
    transition_all(view())
        .role(AccessibilityRole::Button)
        .cursor_pointer()
        .disabled(disabled)
        .label(move || props.label.get())
        .min_h(px(36.0))
        .hit_slop(touch_hit_slop(44.0, 36.0))
        .px(px(tokens::SPACE_3))
        .py(px(tokens::SPACE_1))
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .border_color(move || {
            if destructive() {
                t.danger()
            } else {
                t.control_border()
            }
        })
        .text_color(move || {
            if destructive() {
                t.danger()
            } else {
                t.foreground()
            }
        })
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .hover(move |s| {
            s.bg(move || {
                if destructive() {
                    t.danger().opacity(0.15)
                } else {
                    t.foreground().opacity(0.10)
                }
            })
        })
        .active(move |s| {
            press_tilt(s, disabled)
                .bg(move || {
                    if destructive() {
                        t.danger()
                    } else {
                        t.contrast_bg()
                    }
                })
                .text_color(move || {
                    if destructive() {
                        t.on_accent()
                    } else {
                        t.contrast_fg()
                    }
                })
        })
        .disabled_style(|s| s.opacity(0.4))
        .on_press(move || {
            if !disabled() {
                cx.emit(SelectionBarActionEvent::Press);
            }
        })
        .child(dynamic(move || {
            props.icon.get().map(|name| icon(name).size(px(16.0)))
        }))
        .child(body(text(move || props.label.get().to_lowercase())))
}

/// Props of [`SelectionBarClear`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectionBarClearProps {
    /// Optional label (defaults to an `×` icon + `"clear"`).
    pub label: Prop<Option<SharedString>>,
    /// Disables the clear button.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`SelectionBarClear`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectionBarClearEvent {
    /// Emitted when the clear button is pressed.
    Press,
}

/// Clear-selection button inside a [`SelectionBar`] that emits `onClear` on the bar.
#[component]
pub fn SelectionBarClear(
    props: SelectionBarClearProps,
    cx: Scope<SelectionBarClearEvent>,
) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let bar = use_context::<SelectionBarContext>();
    let disabled = move || props.disabled.get();
    transition_all(view())
        .role(AccessibilityRole::Button)
        .cursor_pointer()
        .disabled(disabled)
        .label(move || props.label.get().unwrap_or_else(|| "Clear selection".into()))
        .min_h(px(36.0))
        .hit_slop(touch_hit_slop(44.0, 36.0))
        .px(px(tokens::SPACE_3))
        .py(px(tokens::SPACE_1))
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .border_color(move || t.border())
        .text_color(move || t.subtle())
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_1))
        .hover(move |s| {
            s.bg(move || t.foreground().opacity(0.10))
                .text_color(move || t.foreground())
        })
        .active(move |s| {
            press_tilt(s, disabled)
                .bg(move || t.contrast_bg())
                .text_color(move || t.contrast_fg())
        })
        .disabled_style(|s| s.opacity(0.4))
        .on_press(move || {
            if !disabled() {
                cx.emit(SelectionBarClearEvent::Press);
                if let Some(b) = &bar {
                    (b.clear)();
                }
            }
        })
        .child(icon(IconName::Close).size(px(14.0)))
        .child(dynamic(move || {
            props
                .label
                .get()
                .map(|lbl| body(text(lbl.to_lowercase())).into_element())
        }))
}

// ===========================================================================
// 7. Toaster, ToasterOutlet, Toasts (#[module]), toast() / toast_with()
// ===========================================================================

/// Semantic banner tone of a Windows Phone [`Toast`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum ToastKind {
    /// Accent banner notice (default).
    #[default]
    Info,
    /// Success green banner notice.
    Success,
    /// Warning amber/orange banner notice.
    Warning,
    /// Error/danger red banner notice (persists until dismissed unless `timeout` is set).
    Error,
}

impl ToastKind {
    fn icon_name(self) -> IconName {
        match self {
            ToastKind::Info => IconName::Bell,
            ToastKind::Success => IconName::Check,
            ToastKind::Warning => IconName::Warning,
            ToastKind::Error => IconName::Alert,
        }
    }
}

/// Configuration for a Windows Phone top accent banner toast shown by [`toast_with`]
/// or TSX `toast(...)`.
#[derive(Clone)]
pub struct Toast {
    title: SharedString,
    description: Option<SharedString>,
    kind: ToastKind,
    action: Option<(SharedString, Rc<dyn Fn()>)>,
    timeout: Option<Option<Duration>>,
    id: Option<SharedString>,
}

impl fmt::Debug for Toast {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Toast")
            .field("title", &self.title)
            .field("description", &self.description)
            .field("kind", &self.kind)
            .field("action", &self.action.as_ref().map(|(l, _)| l))
            .field("timeout", &self.timeout)
            .field("id", &self.id)
            .finish()
    }
}

impl Toast {
    /// Creates a new [`Toast`] notice with `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            kind: ToastKind::Info,
            action: None,
            timeout: None,
            id: None,
        }
    }

    /// Sets secondary body text shown alongside `title`.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the semantic banner [`ToastKind`].
    pub fn kind(mut self, kind: ToastKind) -> Self {
        self.kind = kind;
        self
    }

    /// Marks this toast as [`ToastKind::Info`].
    pub fn info(self) -> Self {
        self.kind(ToastKind::Info)
    }

    /// Marks this toast as [`ToastKind::Success`].
    pub fn success(self) -> Self {
        self.kind(ToastKind::Success)
    }

    /// Marks this toast as [`ToastKind::Warning`].
    pub fn warning(self) -> Self {
        self.kind(ToastKind::Warning)
    }

    /// Marks this toast as [`ToastKind::Error`].
    pub fn error(self) -> Self {
        self.kind(ToastKind::Error)
    }

    /// Adds an inline action button that runs `on_action` and dismisses the toast.
    pub fn action(mut self, label: impl Into<SharedString>, on_action: impl Fn() + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(on_action)));
        self
    }

    /// Sets auto-dismiss timeout (`None` makes the toast persistent until dismissed).
    pub fn timeout(mut self, timeout: impl Into<Option<Duration>>) -> Self {
        self.timeout = Some(timeout.into());
        self
    }

    /// Assigns an explicit toast `id` (replacing any active toast with the same `id`).
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }
}

#[derive(Clone, PartialEq)]
struct ToastEntryData {
    title: SharedString,
    description: Option<SharedString>,
    kind: ToastKind,
    action_label: Option<SharedString>,
}

fn field_opt<T: JsValue>(value: JsIn<'_>, key: &str) -> Result<Option<T>, PropError> {
    let owned = value.field(key)?;
    let field = owned.get();
    if field.is_nullish() {
        return Ok(None);
    }
    T::from_js(field)
        .map(Some)
        .map_err(|e| PropError(format!("`{key}`: {e}")))
}

impl JsValue for Toast {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("Toast", |types| {
            let kind = <ToastKind as JsValue>::ts_type(types);
            let on_action = <Callback<()> as Arg>::ts_type(types);
            format!(
                "/** A notice for `toast` (either a string or an options object). */\n\
                 export type Toast = string | {{\n  \
                   /** The notice title (\"Saved\"). */\n  title: string;\n  \
                   /** Optional secondary message. */\n  description?: string;\n  \
                   /** Banner tone (`info`, `success`, `warning`, `error`). */\n  kind?: {kind};\n  \
                   /** Optional inline action button. */\n  \
                   action?: {{ /** Button label. */ label: string; /** Runs on press. */ onAction: {on_action} }};\n  \
                   /** Milliseconds before auto-dismiss; `null` stays until dismissed. */\n  \
                   timeout?: number | null;\n  \
                   /** Explicit toast identifier. */\n  id?: string;\n}};"
            )
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() == JsKind::String {
            let title: String = JsValue::from_js(value)?;
            return Ok(Toast::new(title));
        }
        if value.kind() != JsKind::Object {
            return Err(value.expected("a string or toast object { title, .. }"));
        }
        let title: String =
            field_opt(value, "title")?.ok_or_else(|| PropError("`title` is missing".into()))?;
        let mut toast = Toast::new(title);
        if let Some(description) = field_opt::<String>(value, "description")? {
            toast = toast.description(description);
        }
        if let Some(kind) = field_opt::<ToastKind>(value, "kind")? {
            toast = toast.kind(kind);
        }
        let action_owned = value.field("action")?;
        let action_val = action_owned.get();
        if !action_val.is_nullish() {
            let label: String = field_opt(action_val, "label")?
                .ok_or_else(|| PropError("`action.label` is missing".into()))?;
            let run: Callback<()> =
                <Callback<()> as Arg>::from_js(action_val.field("onAction")?.get())?;
            toast = toast.action(label, move || run.post(()));
        }
        let timeout_owned = value.field("timeout")?;
        let timeout_val = timeout_owned.get();
        match timeout_val.kind() {
            JsKind::Undefined => {}
            JsKind::Null => toast = toast.timeout(None),
            _ => {
                let ms = timeout_val
                    .as_number()
                    .ok_or_else(|| timeout_val.expected("milliseconds or null"))?;
                toast = toast.timeout(Duration::from_secs_f64(ms.max(0.0) / 1000.0));
            }
        }
        if let Some(id) = field_opt::<SharedString>(value, "id")? {
            toast = toast.id(id);
        }
        Ok(toast)
    }

    fn to_js<'a>(&self, _host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Err(PropError("a toast is not sent to JS".into()))
    }
}

/// Default Windows Phone banner toast lifetime (`4500ms`).
pub const TOAST_TIMEOUT_MS: u32 = 4500;

fn wp_toast_motion() -> ToastMotion {
    let mut m = ToastMotion::default();
    m.duration = Duration::from_millis(220);
    m.exit_duration = Duration::from_millis(160);
    m.collapsed_visible = 2;
    m.collapsed_peek = Points(6.0);
    m.expanded_gap = Points(4.0);
    m.collapsed_scale_step = 0.0;
    m
}

thread_local! {
    static TOAST_NEXT_ID: Cell<u64> = const { Cell::new(0) };
    static TOAST_MANAGER: RefCell<ToastManager<SharedString, ToastEntryData>> =
        RefCell::new(ToastManager::new(wp_toast_motion()));
    static TOAST_ACTIONS: RefCell<HashMap<SharedString, Rc<dyn Fn()>>> = RefCell::new(HashMap::new());
    static TOAST_VERSION: RefCell<Option<Signal<u64>>> = const { RefCell::new(None) };
}

fn next_toast_id() -> SharedString {
    TOAST_NEXT_ID.with(|c| {
        let n = c.get() + 1;
        c.set(n);
        format!("wp-toast-{n}").into()
    })
}

fn bump_toasts() {
    TOAST_VERSION.with_borrow(|sig| {
        if let Some(s) = sig {
            s.update(|n| *n = n.wrapping_add(1));
        }
    });
}

/// Shows a Windows Phone top accent banner toast with `title`, returning its id.
pub fn toast(title: impl Into<SharedString>) -> SharedString {
    toast_with(Toast::new(title))
}

/// Shows a configured [`Toast`] in the mounted [`Toaster`] / [`ToasterOutlet`], returning its id.
pub fn toast_with(toast: Toast) -> SharedString {
    let id = toast.id.unwrap_or_else(next_toast_id);
    let timeout = match toast.timeout {
        Some(opt) => opt,
        None if toast.kind == ToastKind::Error => None,
        None => Some(Duration::from_millis(u64::from(TOAST_TIMEOUT_MS))),
    };
    let action_label = match toast.action {
        Some((label, cb)) => {
            TOAST_ACTIONS.with_borrow_mut(|map| map.insert(id.clone(), cb));
            Some(label)
        }
        None => {
            TOAST_ACTIONS.with_borrow_mut(|map| map.remove(&id));
            None
        }
    };
    let entry = ToastEntryData {
        title: toast.title,
        description: toast.description,
        kind: toast.kind,
        action_label,
    };
    TOAST_MANAGER.with_borrow_mut(|m| {
        m.dismiss(&id, now());
        m.push(id.clone(), entry, ToastOptions::timeout(timeout), now());
    });
    bump_toasts();
    id
}

/// Dismisses the toast identified by `id`.
pub fn dismiss_toast(id: &str) {
    let key: SharedString = id.to_owned().into();
    TOAST_ACTIONS.with_borrow_mut(|map| map.remove(&key));
    TOAST_MANAGER.with_borrow_mut(|m| m.dismiss(&key, now()));
    bump_toasts();
}

/// Dismisses all currently visible toasts.
pub fn dismiss_all_toasts() {
    TOAST_ACTIONS.with_borrow_mut(|map| map.clear());
    TOAST_MANAGER.with_borrow_mut(|m| {
        let ids: Vec<SharedString> = m.visible(64).map(|(id, _, _)| id.clone()).collect();
        for id in ids {
            m.dismiss(&id, now());
        }
    });
    bump_toasts();
}

/// Props for [`ToasterOutlet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToasterOutletProps {
    /// Pause auto-dismiss countdown while the pointer hovers or touches a toast (default `true`).
    #[prop(default = true)]
    pub pause_on_hover: Prop<bool>,
}

/// Props for [`Toaster`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToasterProps {
    /// Pause auto-dismiss countdown while the pointer hovers or touches a toast (default `true`).
    #[prop(default = true)]
    pub pause_on_hover: Prop<bool>,
}

fn render_toast_outlet_view(t: WpThemeHandle, pause_on_hover: Prop<bool>) -> impl IntoElement {
    let version = signal(0_u64);
    TOAST_VERSION.with_borrow_mut(|slot| *slot = Some(version));
    let hovered_ids: Rc<RefCell<HashSet<SharedString>>> = Rc::new(RefCell::new(HashSet::new()));
    let touched_ids: Rc<RefCell<HashSet<SharedString>>> = Rc::new(RefCell::new(HashSet::new()));
    let hovered_tick = Rc::clone(&hovered_ids);
    let touched_tick = Rc::clone(&touched_ids);
    let timer = set_interval(Duration::from_millis(50), move || {
        let paused = pause_on_hover.get_untracked()
            && (!hovered_tick.borrow().is_empty() || !touched_tick.borrow().is_empty());
        let changed = TOAST_MANAGER.with_borrow_mut(|m| m.advance(now(), paused).changed);
        if changed {
            version.update(|n| *n = n.wrapping_add(1));
        }
    });
    let hovered_all_cleanup = Rc::clone(&hovered_ids);
    let touched_all_cleanup = Rc::clone(&touched_ids);
    cleanup(move || {
        timer.cancel();
        hovered_all_cleanup.borrow_mut().clear();
        touched_all_cleanup.borrow_mut().clear();
        let _ = TOAST_VERSION.try_with(|slot| *slot.borrow_mut() = None);
    });

    let items = computed(move || {
        let _ = version.get();
        TOAST_MANAGER.with_borrow(|m| {
            m.visible(3)
                .map(|(id, data, status)| (id.clone(), data.clone(), status))
                .collect::<Vec<_>>()
        })
    });

    base_toast_stack()
        .placement(nsh_base::Anchor::TopCenter)
        .motion(wp_toast_motion())
        .pointer_events(PointerEvents::BoxNone)
        .on_cancel(move || {
            let newest = TOAST_MANAGER.with_borrow(|m| m.visible(1).next().map(|(id, _, _)| id.clone()));
            if let Some(id) = newest {
                dismiss_toast(&id);
            }
        })
        .w_full()
        .child(each(
            items,
            |(id, _, _)| id.clone(),
            move |row, _| {
                let id_for_dismiss = row.with_untracked(|(id, _, _)| id.clone());
                let id_for_btn = id_for_dismiss.clone();
                let id_for_swipe = id_for_dismiss.clone();
                let id_for_action = id_for_dismiss.clone();
                let id_for_enter = id_for_dismiss.clone();
                let id_for_leave = id_for_dismiss.clone();
                let id_for_touch = id_for_dismiss.clone();
                let id_for_cleanup = id_for_dismiss.clone();
                let hovered_cleanup = Rc::clone(&hovered_ids);
                let touched_cleanup = Rc::clone(&touched_ids);
                cleanup(move || {
                    hovered_cleanup.borrow_mut().remove(&id_for_cleanup);
                    touched_cleanup.borrow_mut().remove(&id_for_cleanup);
                });
                let clear_interaction = {
                    let hovered_ids = Rc::clone(&hovered_ids);
                    let touched_ids = Rc::clone(&touched_ids);
                    Rc::new(move |id: &SharedString| {
                        hovered_ids.borrow_mut().remove(id);
                        touched_ids.borrow_mut().remove(id);
                    })
                };
                let clear_on_dismiss = Rc::clone(&clear_interaction);
                let clear_on_swipe = Rc::clone(&clear_interaction);
                let clear_on_action = Rc::clone(&clear_interaction);
                let clear_on_btn = Rc::clone(&clear_interaction);
                let hovered_enter = Rc::clone(&hovered_ids);
                let hovered_leave = Rc::clone(&hovered_ids);
                let touched_ev = Rc::clone(&touched_ids);
                let swipe_start_y = stored(None::<f32>);
                let data = row.with_untracked(|(_, d, _)| d.clone());
                let kind = data.kind;
                let bg_color = move || match kind {
                    ToastKind::Info => t.accent(),
                    ToastKind::Success => t.success(),
                    ToastKind::Warning => t.warning(),
                    ToastKind::Error => t.danger(),
                };
                let fg_color = move || match kind {
                    ToastKind::Info => t.on_accent(),
                    _ => t.contrast_fg(),
                };
                base_toast()
                    .transition_status(move || row.get().2)
                    .pointer_events(move || {
                        if row.get().2 == ToastTransitionStatus::Ending {
                            PointerEvents::None
                        } else {
                            PointerEvents::Auto
                        }
                    })
                    .swipe_direction(Some(nsh_base::SwipeDirection::Right))
                    .accessibility_label(move || {
                        let d = &row.get().1;
                        Some(match &d.description {
                            Some(desc) => format!("{} — {}", d.title, desc).into(),
                            None => d.title.clone(),
                        })
                    })
                    .on_mouse_enter(move |_: &MouseEvent| {
                        hovered_enter.borrow_mut().insert(id_for_enter.clone());
                    })
                    .on_mouse_leave(move |_: &MouseEvent| {
                        hovered_leave.borrow_mut().remove(&id_for_leave);
                    })
                    .on_dismiss_request(move || {
                        clear_on_dismiss(&id_for_dismiss);
                        dismiss_toast(&id_for_dismiss);
                    })
                    .w_full()
                    .min_h(px(48.0))
                    .pl(move || safe_left(tokens::SPACE_4))
                    .pr(move || safe_right(tokens::SPACE_4))
                    .py(px(tokens::SPACE_3))
                    .rounded(px(tokens::RADIUS))
                    .bg(bg_color)
                    .text_color(fg_color)
                    .border_b(px(tokens::BORDER))
                    .border_color(move || t.contrast_bg().opacity(0.20))
                    .transition_all()
                    .duration(duration_fast)
                    .starting_class("opacity-0 -translate-y-full")
                    .ending_class("opacity-0 -translate-y-full")
                    .child(
                        view()
                            .w_full()
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_3))
                            .on_touch(move |ev: &TouchEvent| {
                                match ev.phase {
                                    TouchPhase::Start => {
                                        touched_ev.borrow_mut().insert(id_for_touch.clone());
                                        if let Some(pt) = ev.points.first() {
                                            swipe_start_y.replace(Some(f32::from(pt.page.y)));
                                        }
                                    }
                                    TouchPhase::End => {
                                        touched_ev.borrow_mut().remove(&id_for_touch);
                                        if let Some(pt) = ev.points.first()
                                            && let Some(sy) = swipe_start_y.replace(None)
                                            && f32::from(pt.page.y) - sy < -28.0
                                        {
                                            clear_on_swipe(&id_for_swipe);
                                            dismiss_toast(&id_for_swipe);
                                        }
                                    }
                                    TouchPhase::Cancel => {
                                        touched_ev.borrow_mut().remove(&id_for_touch);
                                        swipe_start_y.replace(None);
                                    }
                                    TouchPhase::Move => {}
                                }
                            })
                            .child(icon(kind.icon_name()).size(px(18.0)))
                            .child(
                                view()
                                    .flex_1()
                                    .flex_row()
                                    .flex_wrap()
                                    .items_baseline()
                                    .gap(px(tokens::SPACE_2))
                                    .child(
                                        body(text(data.title.clone())).font_weight(FontWeight::BOLD),
                                    )
                                    .child(data.description.clone().map(|desc| {
                                        body(text(desc)).opacity(0.92)
                                    })),
                            )
                            .child(data.action_label.clone().map(|label| {
                                let id_a = id_for_action.clone();
                                let clear_a = Rc::clone(&clear_on_action);
                                view()
                                    .role(AccessibilityRole::Button)
                                    .cursor_pointer()
                                    .px(px(tokens::SPACE_3))
                                    .py(px(tokens::SPACE_1))
                                    .border(px(tokens::BORDER))
                                    .border_color(fg_color)
                                    .on_press(move || {
                                        let cb = TOAST_ACTIONS.with_borrow(|map| map.get(&id_a).cloned());
                                        if let Some(cb) = cb {
                                            cb();
                                        }
                                        clear_a(&id_a);
                                        dismiss_toast(&id_a);
                                    })
                                    .child(caption(text(label.to_lowercase())).font_weight(FontWeight::BOLD))
                            }))
                            .child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label("Dismiss notification")
                                    .cursor_pointer()
                                    .p(px(tokens::SPACE_1))
                                    .hit_slop(touch_hit_slop(24.0, 24.0))
                                    .on_press(move || {
                                        clear_on_btn(&id_for_btn);
                                        dismiss_toast(&id_for_btn);
                                    })
                                    .child(icon(IconName::Close).size(px(16.0))),
                            ),
                    )
            },
        ))
}

/// Embedded top full-width Windows Phone accent toast banner outlet (place inside a `WpShell`
/// or page header container).
#[component]
pub fn ToasterOutlet(props: ToasterOutletProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    render_toast_outlet_view(t, props.pause_on_hover)
}

/// Floating top full-width Windows Phone accent toast overlay. Mount once near the app root.
#[component]
pub fn Toaster(props: ToasterProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    overlay()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .pt(move || px(safe_area().top.0))
        .pointer_events(PointerEvents::BoxNone)
        .child(render_toast_outlet_view(t, props.pause_on_hover))
}

/// Imperative Windows Phone toast module exported to TSX (`toast`, `dismissToast`, `dismissAllToasts`, `TOAST_TIMEOUT`).
#[module]
pub struct Toasts;

#[module(flat)]
impl Toasts {
    /// Default Windows Phone banner toast duration in milliseconds (`4500`).
    pub const TOAST_TIMEOUT: u32 = TOAST_TIMEOUT_MS;

    /// Displays a Windows Phone top accent banner toast and returns its identifier.
    pub fn toast(toast: Toast, cx: CallCx) -> SharedString {
        let id = toast.id.clone().unwrap_or_else(next_toast_id);
        let t = toast.id(id.clone());
        cx.start(async move {
            toast_with(t);
        });
        id
    }

    /// Dismisses a visible toast by its `id`.
    pub fn dismiss_toast(id: SharedString, cx: CallCx) {
        cx.start(async move {
            dismiss_toast(&id);
        });
    }

    /// Dismisses all visible toasts.
    pub fn dismiss_all_toasts(cx: CallCx) {
        cx.start(async move {
            dismiss_all_toasts();
        });
    }
}

// ===========================================================================
// 8. Whole-System Shell Overlays: ActionCenter, ActionCenterToggle,
//    LockScreen, TaskSwitcher
// ===========================================================================

/// Quick-setting tile descriptor for [`ActionCenter`].
#[derive(Debug, Clone, PartialEq, JsObject)]
#[non_exhaustive]
pub struct QuickActionItem {
    /// Unique identifier emitted in `onQuickAction`.
    pub id: SharedString,
    /// Short lowercase Windows Phone label (`"wi-fi"`, `"bluetooth"`, ...).
    pub label: SharedString,
    /// Tile icon.
    pub icon: IconName,
    /// Whether this quick toggle is currently active (`PhoneAccentBrush` fill).
    #[prop(default)]
    pub active: bool,
    /// Optional status detail (e.g. `"75%"`).
    #[prop(skip_none)]
    pub detail: Option<SharedString>,
}

impl QuickActionItem {
    /// Creates a new quick-action tile item.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: IconName,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            active: false,
            detail: None,
        }
    }

    /// Sets whether this quick toggle is active.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Sets optional secondary detail text.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// Notification feed item rendered inside [`ActionCenter`].
#[derive(Debug, Clone, PartialEq, JsObject)]
#[non_exhaustive]
pub struct NotificationItem {
    /// Unique identifier for press/dismiss callbacks.
    pub id: SharedString,
    /// Originating app name used to group notifications.
    pub app: SharedString,
    /// Notification headline.
    pub title: SharedString,
    /// Optional notification body text.
    #[prop(skip_none)]
    pub body: Option<SharedString>,
    /// Optional timestamp label (`"2m ago"`).
    #[prop(skip_none)]
    pub time: Option<SharedString>,
    /// Optional app icon.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
}

impl NotificationItem {
    /// Creates a new notification item grouped under `app`.
    pub fn new(
        id: impl Into<SharedString>,
        app: impl Into<SharedString>,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            app: app.into(),
            title: title.into(),
            body: None,
            time: None,
            icon: None,
        }
    }

    /// Sets the notification body text.
    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// Sets the relative time label.
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }

    /// Sets the app icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Props of [`ActionCenterToggle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ActionCenterToggleProps {
    /// Short lowercase quick-setting label (`"wi-fi"`).
    pub label: Prop<SharedString>,
    /// Windows Phone icon centered inside the tile.
    #[prop(default = IconName::Settings)]
    pub icon: Prop<IconName>,
    /// Controlled active state.
    pub active: Prop<Option<bool>>,
    /// Initial active state when uncontrolled.
    #[prop(default)]
    pub default_active: Prop<bool>,
    /// Optional secondary status text (`"100%"`).
    pub detail: Prop<Option<SharedString>>,
    /// Disables pressing this tile.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`ActionCenterToggle`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ActionCenterToggleEvent {
    /// Emitted when the quick-action tile is toggled.
    #[args(active)]
    Change(bool),
}

/// Windows Phone quick-action toggle tile used inside [`ActionCenter`] or standalone quick-settings bars.
#[component]
pub fn ActionCenterToggle(
    props: ActionCenterToggleProps,
    cx: Scope<ActionCenterToggleEvent>,
) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let own = signal(props.default_active.get_untracked());
    let is_active = move || props.active.get().unwrap_or_else(|| own.get());
    let disabled = move || props.disabled.get();

    transition_all(view())
        .role(AccessibilityRole::Button)
        .cursor_pointer()
        .disabled(disabled)
        .label(move || props.label.get())
        .accessibility_state(move || AccessibilityState {
            pressed: Some(if is_active() {
                Checked::True
            } else {
                Checked::False
            }),
            ..AccessibilityState::default()
        })
        .w_full()
        .min_w(px(0.0))
        .min_h(px(64.0))
        .p(px(tokens::SPACE_2))
        .rounded(px(tokens::RADIUS))
        .bg(move || if is_active() { t.accent() } else { t.inset() })
        .text_color(move || {
            if is_active() {
                t.on_accent()
            } else {
                t.foreground()
            }
        })
        .active(move |s| press_tilt(s, disabled))
        .disabled_style(|s| s.opacity(0.4))
        .flex_col()
        .justify_between()
        .items_start()
        .on_press(move || {
            if disabled() {
                return;
            }
            let next = !untracked(is_active);
            if props.active.get_untracked().is_none() {
                own.set(next);
            }
            cx.emit(ActionCenterToggleEvent::Change(next));
        })
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .child(dynamic(move || Some(icon(props.icon.get()).size(px(20.0)))))
                .child(dynamic(move || {
                    props
                        .detail
                        .get()
                        .map(|d| caption(text(d)).tabular_nums().opacity(0.85))
                })),
        )
        .child(caption(text(move || props.label.get().to_lowercase())).number_of_lines(1))
}

/// Props of [`ActionCenter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ActionCenterProps {
    /// Controlled open state; write back in `onOpenChange`.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Quick-action toggle items (defaults to 5 Windows Phone tiles: Wi-Fi, Bluetooth, Airplane, Brightness, Theme).
    pub quick_actions: Prop<Option<Vec<QuickActionItem>>>,
    /// Notification feed items grouped by `app`.
    #[prop(default)]
    pub notifications: Prop<Vec<NotificationItem>>,
    /// Optional battery percentage (`0..=100`).
    pub battery_percent: Prop<Option<u32>>,
    /// Whether the device is charging.
    #[prop(default)]
    pub charging: Prop<bool>,
    /// Optional formatted time override (uses local clock when omitted).
    pub time_text: Prop<Option<SharedString>>,
    /// Optional formatted date override (uses local date when omitted).
    pub date_text: Prop<Option<SharedString>>,
    /// Optional custom quick-action or footer children.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`ActionCenter`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ActionCenterEvent {
    /// Emitted when Action Center opens or closes.
    #[args(open)]
    OpenChange(bool),
    /// Emitted when a built-in quick-action tile (`id`) is toggled.
    #[args(id)]
    QuickAction(SharedString),
    /// Emitted when a notification row (`id`) is tapped.
    #[args(id)]
    NotificationPress(SharedString),
    /// Emitted when a notification row (`id`) is dismissed.
    #[args(id)]
    NotificationDismiss(SharedString),
    /// Emitted when `"clear all"` is pressed.
    ClearAll,
    /// Emitted when `"all settings"` is pressed.
    AllSettings,
}

fn default_quick_actions() -> Vec<QuickActionItem> {
    vec![
        QuickActionItem::new("wifi", "wi-fi", IconName::Wifi).active(true),
        QuickActionItem::new("bluetooth", "bluetooth", IconName::Bluetooth),
        QuickActionItem::new("airplane", "airplane mode", IconName::Airplane),
        QuickActionItem::new("brightness", "brightness", IconName::Sun)
            .active(true)
            .detail("100%"),
        QuickActionItem::new("theme", "theme", IconName::Moon),
    ]
}

fn local_clock_pair() -> (SharedString, SharedString) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let now = chrono::Local::now();
        (
            now.format("%H:%M").to_string().into(),
            now.format("%A, %B %-d").to_string().to_lowercase().into(),
        )
    }
    #[cfg(target_arch = "wasm32")]
    {
        ("12:00".into(), "monday, january 1".into())
    }
}

/// Windows Phone pull-down / expandable Action Center drawer featuring 4–5
/// quick-action toggle tiles, grouped dismissible notifications, and `"clear all"`.
#[component]
pub fn ActionCenter(props: ActionCenterProps, cx: Scope<ActionCenterEvent>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let shell_ctx = crate::ui::shells::use_wp_shell();
    let shell_ext = shell_ctx.map(|sh| {
        let g = sh.clone();
        let s = sh;
        (
            Rc::new(move || g.action_center_open()) as Rc<dyn Fn() -> bool>,
            Rc::new(move |next: bool| s.set_action_center(next)) as Rc<dyn Fn(bool)>,
        )
    });
    let state = OpenContext::with_external(props.open, props.default_open, shell_ext, move |open| {
        cx.emit(ActionCenterEvent::OpenChange(open));
    });
    let own_toggles = signal(HashMap::<SharedString, bool>::new());
    let saved_radios = signal(None::<HashMap<SharedString, bool>>);
    let shown = state.clone();
    let close_sheet = state.clone();
    let close_handle = state.clone();

    base_sheet()
        .open(move || Some(shown.get()))
        .side(Placement::Top)
        .accessibility_label(Some("Action Center".into()))
        .backdrop_style(move |s| s.bg(move || t.scrim()))
        .popup_style(move |s| {
            reset_inherited(s)
                .w_full()
                .max_h(px(620.0))
                .overflow_hidden()
                .bg(move || t.chrome())
                .text_color(move || t.foreground())
                .rounded(px(tokens::RADIUS))
                .pl(move || safe_left(18.0))
                .pr(move || safe_right(18.0))
                .pt(move || px(tokens::SPACE_3 + safe_area().top.0))
                .pb(px(tokens::SPACE_2))
                .gap(px(tokens::SPACE_3))
        })
        .on_open_change(move |e: &nsh_base::SheetEvent| {
            if let nsh_base::SheetEvent::OpenChange(open, _) = e {
                state.set(*open);
            }
        })
        .child(dynamic(move || {
            let (def_time, def_date) = local_clock_pair();
            let time_str = props.time_text.get().unwrap_or(def_time);
            let date_str = props.date_text.get().unwrap_or(def_date);
            let batt = props.battery_percent.get().unwrap_or(92);
            let charging = props.charging.get();

            let qa_opt = props.quick_actions.get();
            let is_controlled_qa = qa_opt.is_some();
            let actions = qa_opt.unwrap_or_else(default_quick_actions);
            let radio_defaults: Rc<Vec<(SharedString, bool)>> = Rc::new(
                actions
                    .iter()
                    .filter(|qa| matches!(qa.id.as_ref(), "wifi" | "bluetooth" | "cellular"))
                    .map(|qa| (qa.id.clone(), qa.active))
                    .collect(),
            );

            let notifs = props.notifications.get();
            let mut groups: Vec<(SharedString, Vec<NotificationItem>)> = Vec::new();
            for item in notifs {
                if let Some((_, list)) = groups.iter_mut().find(|(app, _)| *app == item.app) {
                    list.push(item);
                } else {
                    groups.push((item.app.clone(), vec![item]));
                }
            }
            let has_notifs = !groups.is_empty();
            let close_settings = close_sheet.clone();
            let close_row = close_sheet.clone();
            let close_body_swipe = close_sheet.clone();
            let body_swipe_start = stored(None::<(f32, f32)>);

            view()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_4))
                .on_touch(move |ev: &TouchEvent| {
                    let Some(pt) = ev.points.first() else {
                        return;
                    };
                    let (x, y) = (f32::from(pt.page.x), f32::from(pt.page.y));
                    match ev.phase {
                        TouchPhase::Start => {
                            body_swipe_start.replace(Some((x, y)));
                        }
                        TouchPhase::End => {
                            if let Some((sx, sy)) = body_swipe_start.replace(None) {
                                let dx = x - sx;
                                let dy = y - sy;
                                if dy < -56.0 && dy.abs() > dx.abs() * 1.4 {
                                    close_body_swipe.set(false);
                                }
                            }
                        }
                        TouchPhase::Cancel => {
                            body_swipe_start.replace(None);
                        }
                        TouchPhase::Move => {}
                    }
                })
                // Top clock + date + battery row
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_end()
                        .justify_between()
                        .child(
                            view()
                                .flex_col()
                                .child(
                                    title(text(time_str))
                                        .tabular_nums()
                                        .text_color(move || t.foreground()),
                                )
                                .child(caption(text(date_str)).text_color(move || t.subtle())),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_1))
                                .text_color(move || t.subtle())
                                .child(
                                    icon(if charging {
                                        IconName::BatteryCharging
                                    } else {
                                        IconName::Battery
                                    })
                                    .size(px(16.0)),
                                )
                                .child(caption(text(format!("{batt}%"))).tabular_nums()),
                        ),
                )
                // Quick-action toggle strip (4-5 Windows Phone tiles)
                .child(
                    view()
                        .grid()
                        .grid_cols(actions.len().clamp(4, 5) as u16)
                        .w_full()
                        .gap(px(tokens::SPACE_1))
                        .children(actions.into_iter().map(move |qa| {
                            let id = qa.id.clone();
                            let id_click = qa.id.clone();
                            let controlled_active = qa.active;
                            let radio_defaults = radio_defaults.clone();
                            let active = move || {
                                if is_controlled_qa {
                                    controlled_active
                                } else {
                                    own_toggles
                                        .with(|m| m.get(&id).copied())
                                        .unwrap_or(controlled_active)
                                }
                            };
                            action_center_toggle()
                                .label(qa.label.clone())
                                .icon(qa.icon)
                                .active(move || Some(active()))
                                .detail(qa.detail.clone())
                                .on_change(move |next: &bool| {
                                    let next = *next;
                                    trigger_haptic(WpHaptic::Selection);
                                    if !is_controlled_qa {
                                        if id_click == "airplane" {
                                            if next {
                                                let mut snapshot = HashMap::new();
                                                own_toggles.update(|m| {
                                                    m.insert(id_click.clone(), true);
                                                    for (rk, rdef) in radio_defaults.iter() {
                                                        let prev = m
                                                            .get(rk)
                                                            .copied()
                                                            .unwrap_or(*rdef);
                                                        snapshot.insert(rk.clone(), prev);
                                                        m.insert(rk.clone(), false);
                                                    }
                                                });
                                                saved_radios.set(Some(snapshot));
                                            } else {
                                                let restored = saved_radios.get_untracked();
                                                saved_radios.set(None);
                                                own_toggles.update(|m| {
                                                    m.insert(id_click.clone(), false);
                                                    if let Some(prev_map) = restored {
                                                        for (rk, was_on) in prev_map {
                                                            m.insert(rk, was_on);
                                                        }
                                                    }
                                                });
                                            }
                                        } else {
                                            own_toggles.update(|m| {
                                                m.insert(id_click.clone(), next);
                                            });
                                        }
                                    }
                                    if id_click == "theme" {
                                        let next_mode = match t.mode() {
                                            crate::ThemeMode::Dark => crate::ThemeMode::Light,
                                            crate::ThemeMode::Light => crate::ThemeMode::Dark,
                                        };
                                        crate::set_mode(next_mode);
                                    }
                                    cx.emit(ActionCenterEvent::QuickAction(id_click.clone()));
                                })
                        })),
                )
                // Utility link bar ("ALL SETTINGS" / "CLEAR ALL")
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .py(px(tokens::SPACE_1))
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .cursor_pointer()
                                .hit_slop(touch_hit_slop(44.0, 20.0))
                                .on_press(move || {
                                    close_settings.set(false);
                                    cx.emit(ActionCenterEvent::AllSettings);
                                })
                                .child(
                                    caption(text("all settings"))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || t.foreground()),
                                ),
                        )
                        .child(has_notifs.then(|| {
                            view()
                                .role(AccessibilityRole::Button)
                                .cursor_pointer()
                                .hit_slop(touch_hit_slop(44.0, 20.0))
                                .on_press(move || cx.emit(ActionCenterEvent::ClearAll))
                                .child(
                                    caption(text("clear all"))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || t.foreground()),
                                )
                        })),
                )
                // Grouped notification feed
                .child(
                    wp_scroll()
                        .w_full()
                        .max_h(px(280.0))
                        .child(
                            view()
                                .w_full()
                                .flex_col()
                                .gap(px(tokens::SPACE_3))
                                .pb(px(tokens::SPACE_3))
                                .when(!has_notifs, |v| {
                                    v.child(
                                        view()
                                            .py(px(tokens::SPACE_6))
                                            .items_center()
                                            .child(
                                                body(text("no new notifications"))
                                                    .text_color(move || t.dim()),
                                            ),
                                    )
                                })
                                .children(groups.into_iter().map(move |(app, items)| {
                                    let close_item = close_row.clone();
                                    let group_icon = items.first().and_then(|it| it.icon).unwrap_or(IconName::Bell);
                                    view()
                                        .flex_col()
                                        .gap(px(tokens::SPACE_1))
                                        .child(
                                            view()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_2))
                                                .child(
                                                    icon(group_icon)
                                                        .size(px(14.0))
                                                        .text_color(move || t.subtle()),
                                                )
                                                .child(
                                                    kicker(text(app))
                                                        .text_color(move || t.subtle()),
                                                ),
                                        )
                                        .children(items.into_iter().map(move |item| {
                                            let id_press = item.id.clone();
                                            let id_dismiss = item.id.clone();
                                            let id_swipe = item.id.clone();
                                            let close_it = close_item.clone();
                                            let row_swipe = stored(None::<(f32, f32)>);
                                            let row_swiped = stored(false);
                                            transition_colors(view())
                                                .w_full()
                                                .px(px(0.0))
                                                .py(px(tokens::SPACE_2))
                                                .bg(AdaptiveColor::TRANSPARENT)
                                                .flex_row()
                                                .items_start()
                                                .gap(px(tokens::SPACE_2))
                                                .hover(move |s| s.bg(move || t.foreground().opacity(0.08)))
                                                .on_touch(move |ev: &TouchEvent| {
                                                    let Some(pt) = ev.points.first() else {
                                                        return;
                                                    };
                                                    let (x, y) = (f32::from(pt.page.x), f32::from(pt.page.y));
                                                    match ev.phase {
                                                        TouchPhase::Start => {
                                                            row_swiped.replace(false);
                                                            row_swipe.replace(Some((x, y)));
                                                        }
                                                        TouchPhase::End => {
                                                            if let Some((sx, sy)) = row_swipe.replace(None) {
                                                                let dx = x - sx;
                                                                let dy = y - sy;
                                                                if dx > 64.0 && dx.abs() > dy.abs() * 1.3 {
                                                                    row_swiped.replace(true);
                                                                    trigger_haptic(WpHaptic::Light);
                                                                    cx.emit(
                                                                        ActionCenterEvent::NotificationDismiss(
                                                                            id_swipe.clone(),
                                                                        ),
                                                                    );
                                                                }
                                                            }
                                                        }
                                                        TouchPhase::Cancel => {
                                                            row_swipe.replace(None);
                                                        }
                                                        TouchPhase::Move => {}
                                                    }
                                                })
                                                .on_press(move || {
                                                    if row_swiped.replace(false) {
                                                        return;
                                                    }
                                                    close_it.set(false);
                                                    cx.emit(ActionCenterEvent::NotificationPress(
                                                        id_press.clone(),
                                                    ));
                                                })
                                                .child(
                                                    view()
                                                        .flex_1()
                                                        .flex_col()
                                                        .gap(px(2.0))
                                                        .child(
                                                            view()
                                                                .w_full()
                                                                .flex_row()
                                                                .items_baseline()
                                                                .justify_between()
                                                                .gap(px(tokens::SPACE_2))
                                                                .child(
                                                                    body(text(item.title))
                                                                        .font_weight(FontWeight::SEMIBOLD)
                                                                        .flex_1()
                                                                        .min_w(px(0.0)),
                                                                )
                                                                .child(item.time.map(|tm| {
                                                                    caption(text(tm))
                                                                        .text_color(move || t.subtle())
                                                                })),
                                                        )
                                                        .child(item.body.map(|b| {
                                                            caption(text(b))
                                                                .text_color(move || t.subtle())
                                                        })),
                                                )
                                                .child(
                                                    view()
                                                        .role(AccessibilityRole::Button)
                                                        .label("Dismiss")
                                                        .cursor_pointer()
                                                        .p(px(tokens::SPACE_1))
                                                        .hit_slop(touch_hit_slop(20.0, 20.0))
                                                        .text_color(move || t.subtle())
                                                        .on_press(move || {
                                                            cx.emit(
                                                                ActionCenterEvent::NotificationDismiss(
                                                                    id_dismiss.clone(),
                                                                ),
                                                            );
                                                        })
                                                        .child(icon(IconName::Close).size(px(12.0))),
                                                )
                                        }))
                                })),
                        ),
                )
        }))
        .child(props.children)
        // Pull-up close handle
        .child(
            view()
                .role(AccessibilityRole::Button)
                .label("Close Action Center")
                .cursor_pointer()
                .w_full()
                .pt(px(tokens::SPACE_1))
                .items_center()
                .on_press({
                    let close_tap = close_handle.clone();
                    move || close_tap.set(false)
                })
                .on_touch({
                    let handle_drag_y = Cell::new(None::<f32>);
                    move |ev: &TouchEvent| {
                        let Some(pt) = ev.points.first() else {
                            return;
                        };
                        let y = f32::from(pt.page.y);
                        match ev.phase {
                            TouchPhase::Start => handle_drag_y.set(Some(y)),
                            TouchPhase::Move => {
                                if let Some(sy) = handle_drag_y.get()
                                    && y - sy <= -28.0
                                {
                                    handle_drag_y.set(None);
                                    close_handle.set(false);
                                }
                            }
                            TouchPhase::End | TouchPhase::Cancel => handle_drag_y.set(None),
                        }
                    }
                })
                .child(
                    view()
                        .w(px(48.0))
                        .h(px(tokens::ACCENT_BAR))
                        .bg(move || t.dim()),
                ),
        )
}

/// Notification counter badge rendered on [`LockScreen`].
#[derive(Debug, Clone, PartialEq, JsObject)]
#[non_exhaustive]
pub struct LockBadge {
    /// Icon representing the app/channel.
    pub icon: IconName,
    /// Unread counter displayed beside the icon.
    pub count: u32,
    /// Optional accessible label.
    #[prop(skip_none)]
    pub label: Option<SharedString>,
}

impl LockBadge {
    /// Creates a new lock-screen notification badge.
    pub fn new(icon: IconName, count: u32) -> Self {
        Self {
            icon,
            count,
            label: None,
        }
    }

    /// Sets an accessible label for this badge.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// Background presentation mode of [`LockScreen`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum LockWallpaperMode {
    /// Solid or accent-tinted Metro backdrop (default).
    #[default]
    Accent,
    /// Procedural atmospheric Bing Daily geometric wallpaper with optional caption.
    BingDaily,
    /// Custom user photo wallpaper from `wallpaper_src`.
    Photo,
}

/// Props of [`LockScreen`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LockScreenProps {
    /// Controlled locked state; write back in `onLockedChange`.
    pub locked: Prop<Option<bool>>,
    /// Initial locked state when uncontrolled (default `true`).
    #[prop(default = true)]
    pub default_locked: Prop<bool>,
    /// Oversized `72pt` Light clock override (defaults to local time).
    pub time: Prop<Option<SharedString>>,
    /// Formatted date override (defaults to local weekday/month/day).
    pub date: Prop<Option<SharedString>>,
    /// Optional detailed notification/calendar line under the date.
    pub detail: Prop<Option<SharedString>>,
    /// Notification icon+count badges shown below the detail line.
    #[prop(default)]
    pub badges: Prop<Vec<LockBadge>>,
    /// Optional now-playing track title.
    pub media_title: Prop<Option<SharedString>>,
    /// Optional now-playing artist name.
    pub media_artist: Prop<Option<SharedString>>,
    /// Whether media playback is currently active.
    #[prop(default)]
    pub media_playing: Prop<bool>,
    /// Optional album artwork URI/path displayed as the lock screen wallpaper while `media_playing` is `true`.
    pub media_artwork: Prop<Option<SharedString>>,
    /// Uses an accent-tinted backdrop instead of pure `background` (default `false`).
    #[prop(default)]
    pub wallpaper_accent: Prop<bool>,
    /// Lock screen wallpaper mode (`"accent"`, `"bing-daily"`, `"photo"`).
    #[prop(default)]
    pub wallpaper_mode: Prop<LockWallpaperMode>,
    /// Optional photo URI/path used when `wallpaper_mode` is `"photo"`.
    pub wallpaper_src: Prop<Option<SharedString>>,
    /// Optional Bing Daily / photo attribution caption shown at top-right.
    pub wallpaper_caption: Prop<Option<SharedString>>,
    /// Detailed upcoming appointment title shown above `detail`.
    pub calendar_title: Prop<Option<SharedString>>,
    /// Detailed upcoming appointment time range.
    pub calendar_time: Prop<Option<SharedString>>,
    /// Detailed upcoming appointment location.
    pub calendar_location: Prop<Option<SharedString>>,
    /// Requires numeric PIN verification via [`PinPad`](crate::PinPad) before unlocking.
    #[prop(default)]
    pub pin_required: Prop<bool>,
    /// Optional expected PIN string verified locally before emitting `Unlock`.
    pub expected_pin: Prop<Option<SharedString>>,
    /// Enables swiping left (or tapping pill) into Kid's Corner.
    #[prop(default)]
    pub kids_corner_enabled: Prop<bool>,
    /// Restricted app tiles accessible inside Kid's Corner.
    #[prop(default)]
    pub kids_apps: Prop<Vec<StartTileItem>>,
    /// Optional extra content inside the lock screen canvas.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`LockScreen`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LockScreenEvent {
    /// Emitted when the locked state changes.
    #[args(locked)]
    LockedChange(bool),
    /// Emitted when the user swipes up or taps to unlock (after PIN if required).
    Unlock,
    /// Emitted when the user submits a PIN on the integrated PIN keypad.
    #[args(pin)]
    PinVerify(SharedString),
    /// Emitted when PIN verification succeeds.
    PinSuccess,
    /// Emitted when PIN verification fails against `expected_pin`.
    PinFailure,
    /// Emitted when an app tile is launched from Kid's Corner.
    #[args(id)]
    KidsCornerLaunch(SharedString),
    /// Emitted when play/pause is pressed on the media controls.
    MediaToggle,
    /// Emitted when next track is pressed on the media controls.
    MediaNext,
    /// Emitted when previous track is pressed on the media controls.
    MediaPrev,
}

type LockCanvasColor = nsh_core::color::Hsla;

fn lock_canvas_color(t: WpThemeHandle, ac: AdaptiveColor) -> LockCanvasColor {
    if t.mode() == ThemeMode::Dark {
        ac.dark
    } else {
        ac.light
    }
}

/// Windows Phone full-canvas Lock Screen with `72pt` Light clock, formatted date,
/// detailed calendar slot, Bing/photo wallpaper, notification counter badges,
/// now-playing controls, finger-tracking drag-up curtain, integrated [`PinPad`](crate::PinPad),
/// and swipe-left Kid's Corner sub-pane.
#[component]
pub fn LockScreen(props: LockScreenProps, cx: Scope<LockScreenEvent>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let shell_ctx = crate::ui::shells::use_wp_shell();
    let in_wp_shell = shell_ctx.is_some();
    let shell_ext = shell_ctx.map(|sh| {
        let g = sh.clone();
        let s = sh;
        (
            Rc::new(move || g.is_locked()) as Rc<dyn Fn() -> bool>,
            Rc::new(move |next: bool| s.set_locked(next)) as Rc<dyn Fn(bool)>,
        )
    });
    let state = OpenContext::with_external(props.locked, props.default_locked, shell_ext, move |locked| {
        cx.emit(LockScreenEvent::LockedChange(locked));
    });
    let shown = state.clone();
    let is_locked = move || shown.get();
    let presence = WpPresence::with_default(is_locked);
    let curtain_y = animated_value(0.0);
    let curtain_x = animated_value(0.0);
    let drag_y_val = stored(0.0_f32);
    let drag_x_val = stored(0.0_f32);
    let viewport_w = signal(360.0_f32);
    let viewport_h = signal(640.0_f32);
    let tracker = VelocityTracker::new();
    let unlocking = stored(false);
    let unlock_gen = stored(0_u64);
    let bounce_gen = stored(0_u64);
    let touch_swipe_start = stored(None::<(f32, f32)>);
    let canvas_mouse_down = stored(None::<(f32, f32)>);
    let sub_control_hit = stored(false);
    let pin_stage = signal(false);
    let pin_error = signal(None::<SharedString>);
    let kids_open = signal(false);

    let prev_locked = stored(
        props
            .locked
            .get_untracked()
            .unwrap_or_else(|| props.default_locked.get_untracked()),
    );
    let shown_reset = state.clone();
    let relock_tracker = tracker.clone();
    effect(move || {
        let now_locked = shown_reset.get();
        let was_locked = prev_locked.get();
        if now_locked != was_locked {
            prev_locked.replace(now_locked);
            if now_locked {
                unlocking.replace(false);
                unlock_gen.replace(unlock_gen.get().wrapping_add(1));
                bounce_gen.replace(bounce_gen.get().wrapping_add(1));
                drag_y_val.replace(0.0);
                drag_x_val.replace(0.0);
                curtain_y.set(0.0);
                curtain_x.set(0.0);
                relock_tracker.reset();
                pin_stage.set(false);
                pin_error.set(None);
                kids_open.set(false);
            }
        }
    });

    let unmount_tracker = tracker.clone();
    effect(move || {
        if !presence.mounted.get() {
            unlocking.replace(false);
            drag_y_val.replace(0.0);
            drag_x_val.replace(0.0);
            curtain_y.set(0.0);
            curtain_x.set(0.0);
            unmount_tracker.reset();
        }
    });

    let unlock_now: Rc<dyn Fn()> = Rc::new(move || {
        drag_y_val.replace(0.0);
        drag_x_val.replace(0.0);
        pin_stage.set(false);
        pin_error.set(None);
        kids_open.set(false);
        play_sound(WpSound::Unlock);
        trigger_haptic(WpHaptic::Success);
        state.set(false);
        cx.emit(LockScreenEvent::Unlock);
    });

    let request_unlock: Rc<dyn Fn()> = {
        let unlock_now = unlock_now.clone();
        Rc::new(move || {
            drag_y_val.replace(0.0);
            drag_x_val.replace(0.0);
            if props.pin_required.get_untracked() {
                pin_error.set(None);
                pin_stage.set(true);
            } else {
                if !reduce_motion() {
                    let _ = curtain_y.spring(-48.0, wp_spring_snappy());
                }
                unlock_now();
            }
        })
    };

    when(move || presence.mounted.get(), move || {
        let (def_time, def_date) = local_clock_pair();
        let req_unlock_btn = request_unlock.clone();
        let unlock_swipe = unlock_now.clone();
        let unlock_pin_ok = unlock_now.clone();
        let bg = move || {
            if props.wallpaper_accent.get() {
                t.accent_dark()
            } else {
                t.background()
            }
        };
        let fg = move || {
            if props.wallpaper_accent.get() {
                t.on_accent()
            } else {
                t.foreground()
            }
        };

        let wallpaper_layer = dynamic(move || {
            if props.media_playing.get()
                && let Some(artwork) = props
                    .media_artwork
                    .get()
                    .filter(|s| !s.trim().is_empty())
            {
                return Some(
                    view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::None)
                        .child(
                            image(ImageSrc::from(artwork))
                                .size_full()
                                .object_fit(ResizeMode::Cover),
                        )
                        .child(
                            view()
                                .absolute()
                                .inset_0()
                                .bg(move || t.scrim().opacity(0.35)),
                        )
                        .into_element(),
                );
            }
            let mode = props.wallpaper_mode.get();
            match mode {
                LockWallpaperMode::Photo => {
                    if let Some(src) = props.wallpaper_src.get() {
                        return Some(
                            view()
                                .absolute()
                                .inset_0()
                                .pointer_events(PointerEvents::None)
                                .child(
                                    image(ImageSrc::from(src))
                                        .size_full()
                                        .object_fit(ResizeMode::Cover),
                                )
                                .child(
                                    view()
                                        .absolute()
                                        .inset_0()
                                        .bg(move || t.scrim().opacity(0.35)),
                                )
                                .into_element(),
                        );
                    }
                    None
                }
                LockWallpaperMode::BingDaily => {
                    let wp_size = signal((360.0_f32, 640.0_f32));
                    Some(
                        view()
                            .absolute()
                            .inset_0()
                            .pointer_events(PointerEvents::None)
                            .on_layout(move |b: &Bounds<Points>| {
                                wp_size.set((b.size.width.0.max(1.0), b.size.height.0.max(1.0)));
                            })
                            .child(
                                canvas(move || {
                                    let (w, h) = wp_size.get();
                                    let c1 = lock_canvas_color(t, t.accent_dark());
                                    let c2 = lock_canvas_color(t, t.accent());
                                    let c3 = lock_canvas_color(t, t.accent_light());
                                    Painter::new()
                                        .fill_color(c1.opacity(0.35))
                                        .fill_rect(px(0.0), px(0.0), px(w), px(h))
                                        .fill_color(c2.opacity(0.24))
                                        .fill_rect(
                                            px(w * 0.15),
                                            px(h * 0.12),
                                            px(w * 0.72),
                                            px(h * 0.42),
                                        )
                                        .fill_color(c3.opacity(0.18))
                                        .fill_rect(
                                            px(0.0),
                                            px(h * 0.52),
                                            px(w),
                                            px(h * 0.48),
                                        )
                                })
                                .size_full(),
                            )
                            .into_element(),
                    )
                }
                LockWallpaperMode::Accent => None,
            }
        });

        let finish_tracker = tracker.clone();
        let finish_drag = {
            let unlock_swipe = unlock_swipe.clone();
            Rc::new(move || {
                let dy = drag_y_val.get();
                let dx = drag_x_val.get();
                let (vx, vy) = finish_tracker.velocity();
                if props.kids_corner_enabled.get_untracked()
                    && (dx < -80.0 || (dx < -36.0 && vx < -420.0))
                    && dy > -60.0
                {
                    drag_x_val.replace(0.0);
                    drag_y_val.replace(0.0);
                    if reduce_motion() {
                        curtain_x.set(0.0);
                        curtain_y.set(0.0);
                    } else {
                        let _ = curtain_x.spring(0.0, wp_spring_gesture(vx));
                        let _ = curtain_y.spring(0.0, wp_spring_snappy());
                    }
                    kids_open.set(true);
                } else if dy < -120.0 || (dy < -36.0 && vy < -420.0) {
                    if props.pin_required.get_untracked() {
                        drag_y_val.replace(0.0);
                        drag_x_val.replace(0.0);
                        if reduce_motion() {
                            curtain_y.set(0.0);
                            curtain_x.set(0.0);
                        } else {
                            let _ = curtain_y.spring(0.0, wp_spring_gesture(vy));
                            let _ = curtain_x.spring(0.0, wp_spring_snappy());
                        }
                        pin_error.set(None);
                        pin_stage.set(true);
                    } else if !unlocking.get() {
                        unlocking.replace(true);
                        let generation = unlock_gen.get().wrapping_add(1);
                        unlock_gen.replace(generation);
                        if reduce_motion() {
                            curtain_y.set(0.0);
                            curtain_x.set(0.0);
                            unlock_swipe();
                        } else {
                            let vh = viewport_h.get_untracked().max(480.0);
                            let end = curtain_y.spring(-vh, wp_spring_gesture(vy));
                            let done = Rc::new(Cell::new(false));
                            let done_spawn = done.clone();
                            let finish_spawn = unlock_swipe.clone();
                            let finish_timer = unlock_swipe.clone();
                            spawn(async move {
                                if end.await
                                    && !done_spawn.replace(true)
                                    && unlock_gen.get() == generation
                                {
                                    finish_spawn();
                                }
                            });
                            set_timeout(Duration::from_millis(260), move || {
                                if !done.replace(true) && unlock_gen.get() == generation {
                                    finish_timer();
                                }
                            });
                        }
                    }
                } else {
                    drag_y_val.replace(0.0);
                    drag_x_val.replace(0.0);
                    if reduce_motion() {
                        curtain_y.set(0.0);
                        curtain_x.set(0.0);
                    } else {
                        let _ = curtain_y.spring(0.0, wp_spring_gesture(vy));
                        let _ = curtain_x.spring(0.0, wp_spring_gesture(vx));
                    }
                }
            })
        };
        let trigger_hint_bounce: Rc<dyn Fn()> = Rc::new(move || {
            if reduce_motion()
                || presence.closing.get_untracked()
                || unlocking.get()
                || pin_stage.get_untracked()
                || kids_open.get_untracked()
            {
                return;
            }
            let g = bounce_gen.get().wrapping_add(1);
            bounce_gen.replace(g);
            drag_y_val.replace(-48.0);
            let _ = curtain_y.spring(-48.0, wp_spring_snappy());
            set_timeout(Duration::from_millis(180), move || {
                if bounce_gen.get() == g
                    && !unlocking.get()
                    && !presence.closing.get_untracked()
                {
                    drag_y_val.replace(0.0);
                    let _ = curtain_y.spring(0.0, wp_spring_snappy());
                }
            });
        });

        let finish_touch = finish_drag;
        let t_touch = tracker.clone();
        let req_unlock_key = request_unlock.clone();
        let req_unlock_wheel = request_unlock.clone();
        let bounce_touch = trigger_hint_bounce.clone();
        let bounce_mouse = trigger_hint_bounce;

        let curtain = attach_wheel_step(
            view()
                .relative()
                .size_full()
                .focusable(true)
                .bg(bg)
                .text_color(fg)
                .bind_translate_y(&curtain_y)
                .bind_translate_x(&curtain_x)
                .flex_col()
                .justify_between()
                .pt(move || {
                    px(tokens::SPACE_6 + if in_wp_shell { 0.0 } else { safe_area().top.0 })
                })
                .pb(move || {
                    px(tokens::SPACE_6 + if in_wp_shell { 0.0 } else { safe_area().bottom.0 })
                })
                .pl(move || {
                    if in_wp_shell {
                        px(tokens::SPACE_6)
                    } else {
                        safe_left(tokens::SPACE_6)
                    }
                })
                .pr(move || {
                    if in_wp_shell {
                        px(tokens::SPACE_6)
                    } else {
                        safe_right(tokens::SPACE_6)
                    }
                })
                .on_key_down(move |ev: &KeyEvent| {
                    if presence.closing.get_untracked() || unlocking.get() {
                        return;
                    }
                    match ev.key.as_str() {
                        "Escape" => {
                            if pin_stage.get_untracked() {
                                pin_stage.set(false);
                                pin_error.set(None);
                            } else if kids_open.get_untracked() {
                                kids_open.set(false);
                            }
                        }
                        " " | "Enter" | "ArrowUp" => {
                            if !pin_stage.get_untracked() && !kids_open.get_untracked() {
                                req_unlock_key();
                            }
                        }
                        "ArrowLeft" => {
                            if props.kids_corner_enabled.get_untracked()
                                && !pin_stage.get_untracked()
                                && !kids_open.get_untracked()
                            {
                                kids_open.set(true);
                            }
                        }
                        _ => {}
                    }
                })
                .on_press_down(move |e: &PressEvent| {
                    if presence.closing.get_untracked()
                        || unlocking.get()
                        || pin_stage.get_untracked()
                        || kids_open.get_untracked()
                    {
                        return;
                    }
                    canvas_mouse_down.replace(Some((e.page_position.x.0, e.page_position.y.0)));
                })
                .on_mouse_up(move |e: &MouseEvent| {
                    let was_sub = sub_control_hit.replace(false);
                    if let Some((sx, sy)) = canvas_mouse_down.replace(None)
                        && !was_sub
                        && (e.page_position.x.0 - sx).hypot(e.page_position.y.0 - sy) < 8.0
                    {
                        bounce_mouse();
                    }
                })
                .on_touch(move |e: &TouchEvent| {
                    let Some(pt) = e.points.first() else {
                        return;
                    };
                    let x = f32::from(pt.page.x);
                    let y = f32::from(pt.page.y);
                    match e.phase {
                        TouchPhase::Start => {
                            if presence.closing.get_untracked() || unlocking.get() {
                                return;
                            }
                            bounce_gen.replace(bounce_gen.get().wrapping_add(1));
                            touch_swipe_start.replace(Some((x, y)));
                            t_touch.reset();
                            t_touch.push(x, y, e.timestamp);
                        }
                        TouchPhase::Move => {
                            if let Some((sx, sy)) = touch_swipe_start.get() {
                                let dx = x - sx;
                                let dy = y - sy;
                                if dy.abs() >= dx.abs() {
                                    let clamped =
                                        dy.clamp(-viewport_h.get_untracked().max(480.0), 0.0);
                                    drag_y_val.replace(clamped);
                                    curtain_y.set(clamped);
                                } else if props.kids_corner_enabled.get_untracked() {
                                    let clamped =
                                        dx.clamp(-viewport_w.get_untracked().max(320.0), 0.0);
                                    drag_x_val.replace(clamped);
                                    curtain_x.set(clamped);
                                }
                                t_touch.push(x, y, e.timestamp);
                            }
                        }
                        TouchPhase::End => {
                            let was_sub = sub_control_hit.replace(false);
                            if let Some((sx, sy)) = touch_swipe_start.replace(None) {
                                if !was_sub && (x - sx).hypot(y - sy) < 8.0 {
                                    drag_x_val.replace(0.0);
                                    curtain_x.set(0.0);
                                    bounce_touch();
                                } else {
                                    finish_touch();
                                }
                            }
                        }
                        TouchPhase::Cancel => {
                            sub_control_hit.replace(false);
                            if touch_swipe_start.replace(None).is_some() {
                                finish_touch();
                            }
                        }
                    }
                }),
            false,
            move |dir| {
                if !presence.closing.get_untracked()
                    && !unlocking.get()
                    && !pin_stage.get_untracked()
                    && !kids_open.get_untracked()
                    && dir < 0
                {
                    req_unlock_wheel();
                }
            },
        )
        .child(wallpaper_layer)
        // Top row: now-playing bar + wallpaper caption + Kid's Corner pill
        .child(
            view()
                .relative()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_2))
                .child(dynamic(move || {
                    props.media_title.get().map(|track| {
                        view()
                            .w_full()
                            .p(px(tokens::SPACE_3))
                            .bg(move || t.chrome().opacity(0.85))
                            .text_color(move || t.foreground())
                            .border_l(px(tokens::ACCENT_BAR))
                            .border_color(move || t.accent())
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(tokens::SPACE_3))
                            .child(
                                view()
                                    .flex_1()
                                    .flex_col()
                                    .child(body(text(track)).font_weight(FontWeight::SEMIBOLD))
                                    .child(dynamic(move || {
                                        props
                                            .media_artist
                                            .get()
                                            .map(|a| caption(text(a)).text_color(move || t.subtle()))
                                    })),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_2))
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label("Previous track")
                                            .cursor_pointer()
                                            .p(px(tokens::SPACE_2))
                                            .hit_slop(touch_hit_slop(34.0, 34.0))
                                            .on_press_down(move |_: &PressEvent| {
                                                sub_control_hit.replace(true);
                                            })
                                            .on_touch(move |e: &TouchEvent| {
                                                if e.phase == TouchPhase::Start {
                                                    sub_control_hit.replace(true);
                                                }
                                            })
                                            .on_press(move || {
                                                sub_control_hit.replace(true);
                                                cx.emit(LockScreenEvent::MediaPrev);
                                            })
                                            .child(icon(IconName::SkipPrev).size(px(18.0))),
                                    )
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label("Play or pause")
                                            .cursor_pointer()
                                            .p(px(tokens::SPACE_2))
                                            .hit_slop(touch_hit_slop(34.0, 34.0))
                                            .on_press_down(move |_: &PressEvent| {
                                                sub_control_hit.replace(true);
                                            })
                                            .on_touch(move |e: &TouchEvent| {
                                                if e.phase == TouchPhase::Start {
                                                    sub_control_hit.replace(true);
                                                }
                                            })
                                            .on_press(move || {
                                                sub_control_hit.replace(true);
                                                cx.emit(LockScreenEvent::MediaToggle);
                                            })
                                            .child(dynamic(move || {
                                                icon(if props.media_playing.get() {
                                                    IconName::Pause
                                                } else {
                                                    IconName::Play
                                                })
                                                .size(px(18.0))
                                            })),
                                    )
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label("Next track")
                                            .cursor_pointer()
                                            .p(px(tokens::SPACE_2))
                                            .on_press_down(move |_: &PressEvent| {
                                                sub_control_hit.replace(true);
                                            })
                                            .on_touch(move |e: &TouchEvent| {
                                                if e.phase == TouchPhase::Start {
                                                    sub_control_hit.replace(true);
                                                }
                                            })
                                            .on_press(move || {
                                                sub_control_hit.replace(true);
                                                cx.emit(LockScreenEvent::MediaNext);
                                            })
                                            .child(icon(IconName::SkipNext).size(px(18.0))),
                                    ),
                            )
                            .into_element()
                    })
                }))
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(dynamic(move || {
                            props.wallpaper_caption.get().map(|cap| {
                                caption(text(cap))
                                    .opacity(0.75)
                                    .into_element()
                            })
                        }))
                        .child(when(
                            move || props.kids_corner_enabled.get(),
                            move || {
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label("Kid's Corner")
                                    .cursor_pointer()
                                    .px(px(tokens::SPACE_3))
                                    .py(px(tokens::SPACE_1))
                                    .border_1()
                                    .border_color(move || fg().opacity(0.35))
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_1))
                                    .on_press_down(move |_: &PressEvent| {
                                        sub_control_hit.replace(true);
                                    })
                                    .on_touch(move |e: &TouchEvent| {
                                        if e.phase == TouchPhase::Start {
                                            sub_control_hit.replace(true);
                                        }
                                    })
                                    .on_press(move || {
                                        sub_control_hit.replace(true);
                                        kids_open.set(true);
                                    })
                                    .child(caption(text("kid's corner")))
                                    .child(icon(IconName::ChevronRight).size(px(12.0)))
                            },
                        )),
                ),
        )
        // Flexible spacer pushing clock to bottom-left
        .child(view().flex_1())
        // Middle / lower-left WP clock, date, calendar, detail & badges
        .child(
            view()
                .relative()
                .flex_col()
                .gap(px(tokens::SPACE_2))
                .pb(px(tokens::SPACE_6))
                .child(
                    text(move || props.time.get().unwrap_or_else(|| def_time.clone()))
                        .font_family(FONT_DISPLAY)
                        .font_weight(FontWeight::LIGHT)
                        .text_size(px(tokens::TYPE_PANORAMA))
                        .line_height(px(102.0))
                        .tabular_nums(),
                )
                .child(title(text(move || {
                    props.date.get().unwrap_or_else(|| def_date.clone())
                })))
                .child(dynamic(move || {
                    props.calendar_title.get().map(|ct| {
                        view()
                            .mt(px(tokens::SPACE_1))
                            .pl(px(tokens::SPACE_2))
                            .border_l(px(tokens::ACCENT_BAR))
                            .border_color(move || t.accent())
                            .flex_col()
                            .child(body(text(ct)).font_weight(FontWeight::SEMIBOLD))
                            .child(dynamic(move || {
                                props
                                    .calendar_time
                                    .get()
                                    .map(|tm| caption(text(tm)).opacity(0.85))
                            }))
                            .child(dynamic(move || {
                                props
                                    .calendar_location
                                    .get()
                                    .map(|loc| caption(text(loc)).opacity(0.75))
                            }))
                            .into_element()
                    })
                }))
                .child(dynamic(move || {
                    props
                        .detail
                        .get()
                        .map(|d| body(text(d)).opacity(0.85))
                }))
                .child(dynamic(move || {
                    let list = props.badges.get();
                    (!list.is_empty()).then(|| {
                        view()
                            .pt(px(tokens::SPACE_2))
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(px(tokens::SPACE_4))
                            .children(list.into_iter().map(|b| {
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_1))
                                    .child(icon(b.icon).size(px(20.0)))
                                    .child(
                                        subtitle(text(b.count.to_string())).tabular_nums(),
                                    )
                            }))
                    })
                }))
                .child(props.children),
        )
        // Bottom swipe-up / tap unlock hit target (pure WP7/8 curtain without modern divider or hint text)
        .child(
            view()
                .relative()
                .role(AccessibilityRole::Button)
                .label("Unlock")
                .cursor_pointer()
                .w_full()
                .h(px(tokens::TOUCH_TARGET))
                .on_press_down(move |_: &PressEvent| {
                    sub_control_hit.replace(true);
                })
                .on_touch(move |e: &TouchEvent| {
                    if e.phase == TouchPhase::Start {
                        sub_control_hit.replace(true);
                    }
                })
                .on_press(move || {
                    sub_control_hit.replace(true);
                    req_unlock_btn();
                }),
        );

        let pin_overlay = when(
            move || pin_stage.get(),
            move || {
                let unlock_ok = unlock_pin_ok.clone();
                view()
                    .absolute()
                    .inset_0()
                    .z_index(45)
                    .bg(move || t.background())
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .p(px(tokens::SPACE_6))
                    .pt(move || {
                        px(tokens::SPACE_6 + if in_wp_shell { 0.0 } else { safe_area().top.0 })
                    })
                    .pb(move || {
                        px(tokens::SPACE_6 + if in_wp_shell { 0.0 } else { safe_area().bottom.0 })
                    })
                    .child(
                        pin_pad()
                            .title("enter PIN")
                            .error(move || pin_error.get())
                            .on_submit(move |entered: &SharedString| {
                                cx.emit(LockScreenEvent::PinVerify(entered.clone()));
                                match props.expected_pin.get_untracked() {
                                    Some(expected) if expected != *entered => {
                                        play_sound(WpSound::Error);
                                        trigger_haptic(WpHaptic::Error);
                                        pin_error.set(Some("incorrect PIN — try again".into()));
                                        cx.emit(LockScreenEvent::PinFailure);
                                    }
                                    _ => {
                                        pin_error.set(None);
                                        cx.emit(LockScreenEvent::PinSuccess);
                                        unlock_ok();
                                    }
                                }
                            })
                            .on_cancel(move || {
                                pin_error.set(None);
                                pin_stage.set(false);
                            }),
                    )
            },
        );

        let kids_overlay = when(
            move || kids_open.get() && props.kids_corner_enabled.get(),
            move || {
                let apps = props.kids_apps.get();
                view()
                    .absolute()
                    .inset_0()
                    .z_index(44)
                    .bg(move || t.background())
                    .text_color(move || t.foreground())
                    .flex_col()
                    .p(px(tokens::SPACE_6))
                    .pt(move || {
                        px(tokens::SPACE_6 + if in_wp_shell { 0.0 } else { safe_area().top.0 })
                    })
                    .pb(move || {
                        px(tokens::SPACE_6 + if in_wp_shell { 0.0 } else { safe_area().bottom.0 })
                    })
                    .gap(px(tokens::SPACE_4))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                view()
                                    .flex_col()
                                    .child(kicker(text("KID'S CORNER")).text_color(move || t.accent()))
                                    .child(title(text("play space")).text_color(move || t.foreground())),
                            )
                            .child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label("Exit Kid's Corner")
                                    .cursor_pointer()
                                    .px(px(tokens::SPACE_3))
                                    .py(px(tokens::SPACE_2))
                                    .border(px(tokens::BORDER))
                                    .border_color(move || t.control_border())
                                    .on_press(move || kids_open.set(false))
                                    .child(caption(text("back to lock screen"))),
                            ),
                    )
                    .child(
                        wp_scroll()
                            .flex_1()
                            .child(
                                view()
                                    .grid()
                                    .grid_cols(2)
                                    .gap(px(tokens::SPACE_3))
                                    .children(apps.into_iter().map(move |app_tile| {
                                        let aid = app_tile.id.clone();
                                        let tile_accent = app_tile.accent;
                                        let tbg = move || match tile_accent {
                                            Some(a) => {
                                                let c = crate::theme::Theme::dark(a).accent;
                                                AdaptiveColor::new(c, c)
                                            }
                                            None => t.accent(),
                                        };
                                        let tfg = move || match tile_accent {
                                            Some(a) => {
                                                let c = crate::theme::Theme::dark(a).on_accent;
                                                AdaptiveColor::new(c, c)
                                            }
                                            None => t.on_accent(),
                                        };
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .focusable(true)
                                            .cursor_pointer()
                                            .h(px(116.0))
                                            .p(px(tokens::SPACE_3))
                                            .bg(tbg)
                                            .text_color(tfg)
                                            .flex_col()
                                            .justify_between()
                                            .on_press(move || {
                                                cx.emit(LockScreenEvent::KidsCornerLaunch(
                                                    aid.clone(),
                                                ));
                                            })
                                            .child(
                                                icon(app_tile.icon.unwrap_or(IconName::Grid))
                                                    .size(px(32.0))
                                                    .text_color(tfg),
                                            )
                                            .child(
                                                body(text(app_tile.title))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(tfg)
                                                    .number_of_lines(1),
                                            )
                                    })),
                            ),
                    )
            },
        );

        let inner = view()
            .pointer_events(move || presence.pointer_events())
            .bind_opacity(&presence.progress)
            .on_layout(move |b: &Bounds<Points>| {
                viewport_w.set(b.size.width.0.max(1.0));
                viewport_h.set(b.size.height.0.max(1.0));
            })
            .overflow_hidden()
            .child(curtain)
            .child(kids_overlay)
            .child(pin_overlay);

        if in_wp_shell {
            inner.absolute().inset_0().z_index(40).into_element()
        } else {
            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .child(inner.size_full())
                .into_element()
        }
    })
}

/// Running app card descriptor for [`TaskSwitcher`].
#[derive(Debug, Clone, PartialEq, JsObject)]
#[non_exhaustive]
pub struct TaskCard {
    /// Unique identifier for switch/close events.
    pub id: SharedString,
    /// App/page title displayed on the card header.
    pub title: SharedString,
    /// Optional preview subtitle or route description.
    #[prop(skip_none)]
    pub subtitle: Option<SharedString>,
    /// Optional app icon.
    #[prop(skip_none)]
    pub icon: Option<IconName>,
    /// Highlights this card as the active foreground app.
    #[prop(default)]
    pub active: bool,
    /// Optional accent preset tinting the card header strip.
    #[prop(skip_none)]
    pub accent: Option<WpAccent>,
}

impl TaskCard {
    /// Creates a new [`TaskCard`] with `id` and `title`.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            icon: None,
            active: false,
            accent: None,
        }
    }

    /// Sets the preview subtitle text.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets the card icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Marks this card as the currently active task.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Overrides the card header accent preset.
    pub fn accent(mut self, accent: WpAccent) -> Self {
        self.accent = Some(accent);
        self
    }
}

/// Props of [`TaskSwitcher`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TaskSwitcherProps {
    /// Controlled open state; write back in `onOpenChange`.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// List of running app/page cards.
    #[prop(default)]
    pub tasks: Prop<Vec<TaskCard>>,
    /// Empty message when `tasks` is empty (default `"no running apps"`).
    pub empty_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`TaskSwitcher`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TaskSwitcherEvent {
    /// Emitted when the task switcher opens or closes.
    #[args(open)]
    OpenChange(bool),
    /// Emitted when a task card is tapped to switch to it.
    #[args(id)]
    Select(SharedString),
    /// Emitted when a task card's `×` close button is pressed.
    #[args(id)]
    CloseTask(SharedString),
}

/// Windows Phone horizontal multitasking card switcher showing running app/page
/// cards with accent headers, tap-to-switch, and close `×` buttons.
#[component]
pub fn TaskSwitcher(props: TaskSwitcherProps, cx: Scope<TaskSwitcherEvent>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let shell_ctx = crate::ui::shells::use_wp_shell();
    let shell_ext = shell_ctx.map(|sh| {
        let g = sh.clone();
        let s = sh;
        (
            Rc::new(move || g.task_switcher_open()) as Rc<dyn Fn() -> bool>,
            Rc::new(move |next: bool| s.set_task_switcher(next)) as Rc<dyn Fn(bool)>,
        )
    });
    let state = OpenContext::with_external(props.open, props.default_open, shell_ext, move |open| {
        cx.emit(TaskSwitcherEvent::OpenChange(open));
    });
    let shown = state.clone();
    let presence = WpPresence::with_default(move || shown.get());
    let scale = presence.progress.interpolate(&[0.0, 1.0], &[0.92, 1.0]);
    let translate_y = presence.progress.interpolate(&[0.0, 1.0], &[16.0, 0.0]);

    when(
        move || presence.mounted.get(),
        move || {
            let cancel_state = state.clone();
            let scrim_state = state.clone();
            let close_top = state.clone();
            let pick_close = state.clone();
            let pick_key_close = state.clone();
            let focused_idx = signal(0_usize);

            base_modal()
                .role(AccessibilityRole::Dialog)
                .status_bar_translucent(true)
                .animation(ModalAnimation::None)
                .pointer_events(move || presence.pointer_events())
                .label("Task Switcher")
                .close_on_escape(false)
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        cancel_state.set(false);
                    }
                })
                .flex_1()
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .bg(move || t.scrim())
                        .bind_opacity(&presence.progress)
                        .pointer_events(move || presence.pointer_events())
                        .focusable(false)
                        .on_press(move || {
                            if !presence.closing.get_untracked() {
                                scrim_state.set(false);
                            }
                        }),
                )
                .child(
                    attach_wheel_step(
                        view()
                            .absolute()
                            .inset_0()
                            .focusable(true)
                            .bind_opacity(&presence.progress)
                            .bind_scale(&scale)
                            .bind_translate_y(&translate_y)
                            .flex_col()
                            .justify_center()
                            .gap(px(tokens::SPACE_4))
                            .pl(move || safe_left(tokens::SPACE_6))
                            .pr(move || safe_right(tokens::SPACE_6))
                            .pt(move || px(tokens::SPACE_6 + safe_area().top.0))
                            .pb(move || px(tokens::SPACE_6 + safe_area().bottom.0))
                            .on_key_down(move |ev: &KeyEvent| {
                                let list = props.tasks.get_untracked();
                                if list.is_empty() {
                                    return;
                                }
                                let idx = focused_idx.get_untracked().min(list.len() - 1);
                                match ev.key.as_str() {
                                    "ArrowLeft" => {
                                        focused_idx.set(idx.saturating_sub(1));
                                    }
                                    "ArrowRight" => {
                                        focused_idx.set((idx + 1).min(list.len() - 1));
                                    }
                                    "Enter" | " " => {
                                        let id = list[idx].id.clone();
                                        pick_key_close.set(false);
                                        cx.emit(TaskSwitcherEvent::Select(id));
                                    }
                                    "Delete" | "Backspace" => {
                                        let id = list[idx].id.clone();
                                        cx.emit(TaskSwitcherEvent::CloseTask(id));
                                    }
                                    _ => {}
                                }
                            })
                            .pointer_events(move || {
                                if presence.closing.get() {
                                    PointerEvents::None
                                } else {
                                    PointerEvents::BoxNone
                                }
                            }),
                        true,
                        move |dir| {
                            let len = props.tasks.with_untracked(Vec::len);
                            if len == 0 {
                                return;
                            }
                            let cur = focused_idx.get_untracked().min(len - 1);
                            let next = if dir > 0 {
                                (cur + 1).min(len - 1)
                            } else {
                                cur.saturating_sub(1)
                            };
                            focused_idx.set(next);
                        },
                    )
                        .child(
                            view()
                                .w_full()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    kicker(text("running apps"))
                                        .text_color(move || t.foreground()),
                                )
                                .child(wp_close_icon_button(t, move || close_top.set(false))),
                        )
                        .child(dynamic(move || {
                            let list = props.tasks.get();
                            if list.is_empty() {
                                let msg: SharedString = props
                                    .empty_label
                                    .get()
                                    .unwrap_or_else(|| "no running apps".into());
                                view()
                                    .w_full()
                                    .py(px(48.0))
                                    .items_center()
                                    .bg(move || t.chrome())
                                    .border(px(tokens::BORDER))
                                    .border_color(move || t.border())
                                    .child(subtitle(text(msg)).text_color(move || t.subtle()))
                                    .into_element()
                            } else {
                                let pick_close = pick_close.clone();
                                wp_scroll_x()
                                    .w_full()
                                    .child(
                                        view()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(tokens::SPACE_4))
                                            .py(px(tokens::SPACE_2))
                                            .children(list.into_iter().enumerate().map(move |(card_i, card)| {
                                                let id_pick = card.id.clone();
                                                let id_close = card.id.clone();
                                                let id_swipe_close = card.id.clone();
                                                let picker = pick_close.clone();
                                                let active = card.active;
                                                let card_accent = card.accent;
                                                let card_swipe = stored(None::<(f32, f32)>);
                                                let card_swiped = stored(false);
                                                let card_drag_y = animated_value(0.0_f32);
                                                let card_opacity = card_drag_y
                                                    .interpolate(&[0.0, 220.0], &[1.0, 0.15]);
                                                let header_bg = move || match card_accent {
                                                    Some(a) => {
                                                        let c = t.theme().with_accent(a).accent();
                                                        AdaptiveColor::new(c, c)
                                                    }
                                                    None => t.accent(),
                                                };
                                                let header_fg = move || match card_accent {
                                                    Some(a) => {
                                                        let c = t.theme().with_accent(a).on_accent();
                                                        AdaptiveColor::new(c, c)
                                                    }
                                                    None => t.on_accent(),
                                                };

                                                view()
                                                    .flex_shrink_0()
                                                    .w(px(220.0))
                                                    .h(px(320.0))
                                                    .bind_translate_y(&card_drag_y)
                                                    .bind_opacity(&card_opacity)
                                                    .flex_col()
                                                    .bg(move || t.background())
                                                    .rounded(px(tokens::RADIUS))
                                                    .border(px(tokens::BORDER))
                                                    .border_color(move || {
                                                        if active || focused_idx.get() == card_i {
                                                            t.accent()
                                                        } else {
                                                            t.control_border()
                                                        }
                                                    })
                                                    .on_touch(move |ev: &TouchEvent| {
                                                        let Some(pt) = ev.points.first() else {
                                                            return;
                                                        };
                                                        let (x, y) = (f32::from(pt.page.x), f32::from(pt.page.y));
                                                        match ev.phase {
                                                            TouchPhase::Start => {
                                                                card_swiped.replace(false);
                                                                card_swipe.replace(Some((x, y)));
                                                            }
                                                            TouchPhase::Move => {
                                                                if let Some((sx, sy)) = card_swipe.get() {
                                                                    let dx = x - sx;
                                                                    let dy = y - sy;
                                                                    if dy > 0.0 && dy > dx.abs() * 0.8 {
                                                                        card_drag_y.set(dy.clamp(0.0, 240.0));
                                                                    } else {
                                                                        card_drag_y.set(0.0);
                                                                    }
                                                                }
                                                            }
                                                            TouchPhase::End => {
                                                                if let Some((sx, sy)) = card_swipe.replace(None) {
                                                                    let dx = x - sx;
                                                                    let dy = y - sy;
                                                                    if dy > 64.0 && dy.abs() > dx.abs() * 1.3 {
                                                                        card_swiped.replace(true);
                                                                        trigger_haptic(WpHaptic::Medium);
                                                                        if !reduce_motion() {
                                                                            let _ = card_drag_y.spring(
                                                                                220.0,
                                                                                wp_spring_snappy(),
                                                                            );
                                                                        }
                                                                        cx.emit(TaskSwitcherEvent::CloseTask(
                                                                            id_swipe_close.clone(),
                                                                        ));
                                                                    } else if reduce_motion() {
                                                                        card_drag_y.set(0.0);
                                                                    } else {
                                                                        let _ = card_drag_y.spring(
                                                                            0.0,
                                                                            wp_spring_snappy(),
                                                                        );
                                                                    }
                                                                }
                                                            }
                                                            TouchPhase::Cancel => {
                                                                card_swipe.replace(None);
                                                                if reduce_motion() {
                                                                    card_drag_y.set(0.0);
                                                                } else {
                                                                    let _ = card_drag_y.spring(
                                                                        0.0,
                                                                        wp_spring_snappy(),
                                                                    );
                                                                }
                                                            }
                                                        }
                                                    })
                                                    // Header strip + close button
                                                    .child(
                                                        view()
                                                            .w_full()
                                                            .px(px(tokens::SPACE_3))
                                                            .py(px(tokens::SPACE_2))
                                                            .bg(header_bg)
                                                            .text_color(header_fg)
                                                            .flex_row()
                                                            .items_center()
                                                            .justify_between()
                                                            .gap(px(tokens::SPACE_2))
                                                            .child(
                                                                view()
                                                                    .flex_1()
                                                                    .flex_row()
                                                                    .items_center()
                                                                    .gap(px(tokens::SPACE_2))
                                                                    .child(
                                                                        card.icon.map(|ic| {
                                                                            icon(ic).size(px(16.0))
                                                                        }),
                                                                    )
                                                                    .child(
                                                                        body(text(
                                                                            card.title.clone(),
                                                                        ))
                                                                        .font_weight(
                                                                            FontWeight::SEMIBOLD,
                                                                        )
                                                                        .number_of_lines(1),
                                                                    ),
                                                            )
                                                            .child(
                                                                view()
                                                                    .role(AccessibilityRole::Button)
                                                                    .label("Close app")
                                                                    .cursor_pointer()
                                                                    .p(px(tokens::SPACE_1))
                                                                    .hit_slop(touch_hit_slop(22.0, 22.0))
                                                                    .on_press(move || {
                                                                        cx.emit(
                                                                            TaskSwitcherEvent::CloseTask(
                                                                                id_close.clone(),
                                                                            ),
                                                                        );
                                                                    })
                                                                    .child(
                                                                        icon(IconName::Close)
                                                                            .size(px(14.0)),
                                                                    ),
                                                            ),
                                                    )
                                                    // Tap-to-switch preview body
                                                    .child(
                                                        transition_all(view())
                                                            .role(AccessibilityRole::Button)
                                                            .label(card.title.clone())
                                                            .cursor_pointer()
                                                            .flex_1()
                                                            .w_full()
                                                            .p(px(tokens::SPACE_4))
                                                            .bg(move || t.surface())
                                                            .justify_between()
                                                            .hover(move |s| s.bg(move || t.inset()))
                                                            .active(|s| press_tilt(s, || false))
                                                            .on_press(move || {
                                                                if card_swiped.replace(false) {
                                                                    return;
                                                                }
                                                                picker.set(false);
                                                                cx.emit(TaskSwitcherEvent::Select(
                                                                    id_pick.clone(),
                                                                ));
                                                            })
                                                            .child(
                                                                view()
                                                                    .flex_col()
                                                                    .gap(px(tokens::SPACE_2))
                                                                    .child(
                                                                        title(text(
                                                                            card.title
                                                                                .to_lowercase(),
                                                                        ))
                                                                        .text_color(move || {
                                                                            t.foreground()
                                                                        }),
                                                                    )
                                                                    .child(card.subtitle.map(
                                                                        |sub| {
                                                                            body(text(sub))
                                                                                .text_color(
                                                                                    move || {
                                                                                        t.subtle()
                                                                                    },
                                                                                )
                                                                        },
                                                                    )),
                                                            )
                                                            .child(
                                                                caption(text(if active {
                                                                    "active"
                                                                } else {
                                                                    "tap to switch"
                                                                }))
                                                                .text_color(move || {
                                                                    if active {
                                                                        t.accent()
                                                                    } else {
                                                                        t.dim()
                                                                    }
                                                                }),
                                                            ),
                                                    )
                                            })),
                                    )
                                    .into_element()
                            }
                        })),
                )
        },
    )
}

// ===========================================================================
// Rust Alias Constructors & Registration
// ===========================================================================

/// Creates an [`AlertDialog`] via its Windows Phone [`MessageBox`] alias.
pub fn message_box() -> MessageBoxElement {
    alert_dialog()
}

/// Creates a Windows 8 / Metro `SettingsFlyout` ([`Sheet`]).
pub fn settings_flyout() -> SheetElement {
    sheet()
}

/// Registers all M5 overlay components and the [`Toasts`] module for TSX.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<AlertDialog>()
        .register::<AlertDialogTrigger>()
        .register::<AlertDialogContent>()
        .register::<AlertDialogHeader>()
        .register::<AlertDialogFooter>()
        .register::<AlertDialogTitle>()
        .register::<AlertDialogDescription>()
        .register::<AlertDialogAction>()
        .register::<AlertDialogCancel>()
        .register::<Dialog>()
        .register::<DialogTrigger>()
        .register::<DialogContent>()
        .register::<DialogHeader>()
        .register::<DialogFooter>()
        .register::<DialogTitle>()
        .register::<DialogDescription>()
        .register::<DialogClose>()
        .register::<Sheet>()
        .register::<SheetTrigger>()
        .register::<SheetContent>()
        .register::<SheetHeader>()
        .register::<SheetFooter>()
        .register::<SheetTitle>()
        .register::<SheetDescription>()
        .register::<SheetClose>()
        .register::<Drawer>()
        .register::<DrawerTrigger>()
        .register::<DrawerContent>()
        .register::<DrawerHeader>()
        .register::<DrawerFooter>()
        .register::<DrawerTitle>()
        .register::<DrawerDescription>()
        .register::<DrawerClose>()
        .register::<Popover>()
        .register::<PopoverTrigger>()
        .register::<PopoverContent>()
        .register::<HoverCard>()
        .register::<HoverCardTrigger>()
        .register::<HoverCardContent>()
        .register::<Tooltip>()
        .register::<Command>()
        .register::<CommandDialog>()
        .register::<CommandInput>()
        .register::<CommandList>()
        .register::<CommandEmpty>()
        .register::<CommandGroup>()
        .register::<CommandItem>()
        .register::<CommandSeparator>()
        .register::<CommandShortcut>()
        .register::<SelectionBar>()
        .register::<SelectionBarAction>()
        .register::<SelectionBarClear>()
        .register::<Toaster>()
        .register::<ToasterOutlet>()
        .register::<ActionCenter>()
        .register::<ActionCenterToggle>()
        .register::<LockScreen>()
        .register::<TaskSwitcher>()
        .module::<Toasts>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::{DragOptions, Headless};

    #[component]
    fn OverlaysMotionHarness() -> impl IntoElement {
        crate::init();
        let dlg_open = signal(false);
        let ac_open = signal(true);
        let lock_open = signal(true);
        let unlocked_count = signal(0_u32);

        view()
            .size_full()
            .child(text(move || format!("unlocked={}", unlocked_count.get())))
            .child(crate::button("OpenDlg").on_press(move || dlg_open.set(true)))
            .child(
                dialog()
                    .open(move || Some(dlg_open.get()))
                    .on_open_change(move |v: &bool| dlg_open.set(*v))
                    .child(
                        dialog_content()
                            .child(dialog_header().child(dialog_title().text("Swivel Dialog")))
                            .child(dialog_footer().show_close_button(true)),
                    ),
            )
            .child(
                action_center()
                    .open(move || Some(ac_open.get()))
                    .on_open_change(move |v: &bool| ac_open.set(*v)),
            )
            .child(
                lock_screen()
                    .locked(move || Some(lock_open.get()))
                    .on_locked_change(move |v: &bool| lock_open.set(*v))
                    .on_unlock(move || unlocked_count.update(|n| *n += 1)),
            )
    }

    fn start_overlays_app() -> Headless {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(360.0), px(720.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<OverlaysMotionHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();
        app
    }

    #[test]
    fn overlays_presence_exit_action_center_row_and_lockscreen_drag() {
        let mut app = start_overlays_app();

        // ActionCenter 5 quick-action toggles stay on a single row at 360pt width
        app.wait_for("text:wi-fi").unwrap();
        app.wait_for("text:theme").unwrap();
        app.press("label:Close Action Center").unwrap();
        app.run_for(Duration::from_millis(250)).unwrap();

        // Short LockScreen drag (<36pt) springs back without unlocking
        app.drag(
            "label:Unlock",
            Point::new(px(0.0), px(-20.0)),
            DragOptions::default(),
        )
        .unwrap();
        app.run_for(Duration::from_millis(250)).unwrap();
        assert!(app.screen().matches("label:Unlock").unwrap());
        assert!(app.shows("unlocked=0"));

        // Full swipe up flies curtain off-screen and unlocks after spring
        app.drag(
            "label:Unlock",
            Point::new(px(0.0), px(-200.0)),
            DragOptions::default(),
        )
        .unwrap();
        app.run_for(Duration::from_millis(500)).unwrap();
        app.wait_for("text:unlocked=1").unwrap();
        app.wait_for_gone("label:Unlock", Duration::from_millis(500))
            .unwrap();

        // Dialog opens and plays smooth Swivel exit before unmounting
        app.press("role:button[OpenDlg]").unwrap();
        app.wait_for("text:Swivel Dialog").unwrap();
        app.press("role:button[close]").unwrap();
        assert!(app.shows("Swivel Dialog"));
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for_gone("text:Swivel Dialog", Duration::from_millis(500))
            .unwrap();
    }

    #[component]
    fn StageOneOverlaysUpgradeHarness() -> impl IntoElement {
        crate::init();
        let ac_open = signal(true);
        let lock_open = signal(false);
        let switcher_open = signal(false);
        let closed_task = signal(SharedString::from("none"));
        let unlocked = signal(0_u32);
        let tasks = vec![
            TaskCard::new("mail", "Mail").subtitle("Inbox"),
            TaskCard::new("music", "Music").subtitle("Now Playing"),
        ];

        view()
            .size_full()
            .flex_col()
            .child(text(move || format!("unlocked={}", unlocked.get())))
            .child(text(move || format!("closed={}", closed_task.get())))
            .child(crate::button("ShowLock").on_press(move || lock_open.set(true)))
            .child(crate::button("ShowSwitcher").on_press(move || switcher_open.set(true)))
            .child(
                action_center()
                    .open(move || Some(ac_open.get()))
                    .on_open_change(move |v: &bool| ac_open.set(*v)),
            )
            .child(
                lock_screen()
                    .locked(move || Some(lock_open.get()))
                    .time(Some("09:41".into()))
                    .media_title(Some("Midnight City".into()))
                    .media_playing(true)
                    .media_artwork(Some("data:image/png;base64,iVBORw0KGgo=".into()))
                    .on_locked_change(move |v: &bool| lock_open.set(*v))
                    .on_unlock(move || unlocked.update(|n| *n += 1)),
            )
            .child(
                task_switcher()
                    .open(move || Some(switcher_open.get()))
                    .tasks(tasks)
                    .on_open_change(move |v: &bool| switcher_open.set(*v))
                    .on_close_task(move |id: &SharedString| closed_task.set(id.clone())),
            )
    }

    #[test]
    fn action_center_airplane_memory_lockscreen_bounce_and_task_switcher_swipe() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(360.0), px(720.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<StageOneOverlaysUpgradeHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();

        let pressed = |app: &Headless, name: &str| {
            let sel = format!("role:button[{name}]");
            app.screen()
                .accessibility(Some(&sel))
                .unwrap()
                .unwrap()
                .pressed
        };

        // ActionCenter default: wi-fi is active, bluetooth is inactive
        assert_eq!(pressed(&app, "wi-fi"), Some(Checked::True));
        assert_eq!(pressed(&app, "bluetooth"), Some(Checked::False));
        // Enable bluetooth, then enable airplane mode -> both wi-fi & bluetooth turn off
        app.press("role:button[bluetooth]").unwrap();
        assert_eq!(pressed(&app, "bluetooth"), Some(Checked::True));
        app.press("role:button[airplane mode]").unwrap();
        assert_eq!(pressed(&app, "airplane mode"), Some(Checked::True));
        assert_eq!(pressed(&app, "wi-fi"), Some(Checked::False));
        assert_eq!(pressed(&app, "bluetooth"), Some(Checked::False));
        // Disable airplane mode -> wi-fi & bluetooth restore to active
        app.press("role:button[airplane mode]").unwrap();
        assert_eq!(pressed(&app, "airplane mode"), Some(Checked::False));
        assert_eq!(pressed(&app, "wi-fi"), Some(Checked::True));
        assert_eq!(pressed(&app, "bluetooth"), Some(Checked::True));
        app.press("label:Close Action Center").unwrap();
        app.run_for(Duration::from_millis(250)).unwrap();

        // LockScreen renders with media_artwork and tapping clock (<8pt) triggers hint bounce (stays locked)
        app.press("role:button[ShowLock]").unwrap();
        app.wait_for("text:09:41").unwrap();
        app.drag(
            "text:09:41",
            Point::new(px(0.0), px(-2.0)),
            DragOptions::default(),
        )
        .unwrap();
        app.run_for(Duration::from_millis(80)).unwrap();
        assert!(app.shows("unlocked=0"));
        assert!(app.shows("09:41"));
        app.run_for(Duration::from_millis(320)).unwrap();
        assert!(app.shows("unlocked=0"));
        assert!(app.shows("09:41"));
        // Pressing Unlock still unlocks immediately
        app.press("label:Unlock").unwrap();
        app.run_for(Duration::from_millis(260)).unwrap();
        app.wait_for("text:unlocked=1").unwrap();

        // TaskSwitcher downward swipe closes task
        app.press("role:button[ShowSwitcher]").unwrap();
        app.wait_for("text:RUNNING APPS").unwrap();
        app.drag(
            "role:button[Mail]",
            Point::new(px(0.0), px(120.0)),
            DragOptions::default(),
        )
        .unwrap();
        app.run_for(Duration::from_millis(200)).unwrap();
        app.wait_for("text:closed=mail").unwrap();
    }
}
