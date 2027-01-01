//! Windows Phone menus: [`Menu`], [`ContextMenu`] (with authentic WP
//! `contrast_bg` card over dimmed `scrim` and `0.94` scaled background feel),
//! and [`DropdownMenu`] with checkbox, radio group, submenu, and shortcut parts.

use std::{cell::{Cell, RefCell}, collections::HashMap, rc::Rc, time::Duration};

use nsh_base::{
    ContextMenuEvents as BaseContextMenuEvents, MenuEvent as BaseMenuEvent,
    context_menu as base_context_menu, dialog as base_modal, menu as base_menu,
    menu_item as base_menu_item, menu_separator as base_menu_separator, popover as base_popover,
    submenu as base_submenu,
};
use nsh_core::{
    ContextMenuEvent as CoreContextMenuEvent, KeyEvent, MouseButton, MouseEvent, TouchEvent,
    TouchPhase,
    element::{ElementTarget, StyleRefinement},
    prelude::*,
};

use crate::{
    foundation::{
        feedback::{WpHaptic, trigger_haptic},
        icons::{IconName, icon},
        interaction::{safe_left, safe_right},
        motion::{
            press_tilt, swivel_in, play_motion, transition_all, transition_colors,
            transition_transform,
        },
        typography::{body, caption, kicker, reset_inherited, subtitle},
    },
    theme::WpThemeHandle,
    tokens,
    ui::overlays::OpenContext,
};

// ===========================================================================
// Shared Menu Helpers & Contexts
// ===========================================================================

/// Visual item variant shared across Windows Phone menus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum MenuItemVariant {
    /// Standard menu item foreground.
    #[default]
    Default,
    /// Destructive action highlighted with `danger` brush.
    Destructive,
}

#[derive(Clone)]
struct MenuRadioContext {
    value: Signal<Option<SharedString>>,
    select: Rc<dyn Fn(SharedString)>,
}

#[derive(Clone)]
struct MenuChecksContext {
    checks: Signal<HashMap<SharedString, bool>>,
    radios: Signal<HashMap<SharedString, SharedString>>,
}

impl MenuChecksContext {
    fn new() -> Self {
        Self {
            checks: signal(HashMap::new()),
            radios: signal(HashMap::new()),
        }
    }
}

#[derive(Clone, Copy)]
struct MenuModeContext {
    uses_base_menu: bool,
    disabled: Prop<bool>,
    is_zoom_enabled: Prop<bool>,
}

#[derive(Clone)]
struct SubmenuContext {
    uses_base_menu: bool,
    open: Signal<bool>,
    anchor: ElementRef,
    disabled: Prop<bool>,
}

/// Roving keyboard focus registry for inline / modal WP menu surfaces that are
/// not backed by `nsh_base::Menu`.
#[derive(Clone, Default)]
struct MenuFocusContext {
    items: Rc<RefCell<Vec<ElementRef>>>,
    active_index: Rc<Cell<Option<usize>>>,
}

impl MenuFocusContext {
    fn register(&self, node: ElementRef) {
        self.items.borrow_mut().push(node);
        let list = self.items.clone();
        cleanup(move || {
            list.borrow_mut().retain(|el| *el != node);
        });
    }

    fn handle_key(&self, ev: &KeyEvent) {
        let items = self.items.borrow();
        let len = items.len();
        if len == 0 {
            return;
        }
        let next = match ev.key.as_str() {
            "ArrowDown" => match self.active_index.get() {
                Some(i) => (i + 1) % len,
                None => 0,
            },
            "ArrowUp" => match self.active_index.get() {
                Some(i) => (i + len - 1) % len,
                None => len - 1,
            },
            "Home" => 0,
            "End" => len - 1,
            _ => return,
        };
        self.active_index.set(Some(next));
        if let Some(el) = items.get(next) {
            el.focus();
        }
    }
}

fn wp_menu_popup_style(s: StyleRefinement, t: WpThemeHandle, contrast: bool) -> StyleRefinement {
    reset_inherited(s)
        .min_w(px(210.0))
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .border_color(move || t.control_border())
        .py(px(if contrast {
            tokens::SPACE_3
        } else {
            tokens::SPACE_1
        }))
        .bg(move || {
            if contrast {
                t.contrast_bg()
            } else {
                t.chrome()
            }
        })
        .text_color(move || {
            if contrast {
                t.contrast_fg()
            } else {
                t.foreground()
            }
        })
}

fn menu_fg(t: WpThemeHandle, contrast: bool, danger: bool) -> AdaptiveColor {
    if danger {
        t.danger()
    } else if contrast {
        t.contrast_fg()
    } else {
        t.foreground()
    }
}

fn menu_subtle(t: WpThemeHandle, contrast: bool) -> AdaptiveColor {
    if contrast {
        t.contrast_fg().opacity(0.65)
    } else {
        t.subtle()
    }
}

fn menu_border(t: WpThemeHandle, contrast: bool) -> AdaptiveColor {
    if contrast {
        t.contrast_fg().opacity(0.20)
    } else {
        t.border()
    }
}

fn render_menu_row_inner(
    t: WpThemeHandle,
    contrast: bool,
    disabled: Prop<bool>,
    danger: Prop<bool>,
    inset: Prop<bool>,
    icon_name: Prop<Option<IconName>>,
    label_prop: Prop<Option<SharedString>>,
    children: Prop<Children>,
    close_on_select: Option<bool>,
    checked: Option<Prop<bool>>,
    is_radio: bool,
    on_select: impl Fn() + 'static,
) -> impl IntoElement {
    let open_ctx = OpenContext::try_of();
    let mode_ctx = use_context::<MenuModeContext>();
    let focus_ctx = use_context::<MenuFocusContext>();
    let uses_base = mode_ctx.is_some_and(|m| m.uses_base_menu);
    let close_flag = close_on_select.unwrap_or(!checked.is_some());
    let row_ref = element_ref();
    if !uses_base
        && let Some(fc) = focus_ctx
    {
        fc.register(row_ref);
    }

    let item_px = if contrast {
        tokens::SPACE_4
    } else {
        tokens::SPACE_3
    };
    let item_py = if contrast { 12.0 } else { tokens::SPACE_2 };

    let mut row = base_menu_item()
        .element_ref(&row_ref)
        .disabled(disabled)
        .destructive(danger)
        .close_on_select(close_flag)
        .min_h(px(tokens::TOUCH_TARGET))
        .px(px(item_px))
        .py(px(item_py))
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_3))
        .text_color(move || menu_fg(t, contrast, danger.get()))
        .hover(move |s| {
            s.bg(move || {
                if danger.get() {
                    t.danger().opacity(0.14)
                } else {
                    t.accent()
                }
            })
            .text_color(move || {
                if danger.get() {
                    t.danger()
                } else {
                    t.on_accent()
                }
            })
        })
        .focus(move |s| {
            s.bg(move || {
                if danger.get() {
                    t.danger()
                } else {
                    t.accent()
                }
            })
            .text_color(move || t.on_accent())
        })
        .active(move |s| {
            press_tilt(s, move || disabled.get())
                .bg(move || {
                    if danger.get() {
                        t.danger()
                    } else {
                        t.accent()
                    }
                })
                .text_color(move || t.on_accent())
        })
        .disabled_style(|s| s.opacity(0.4))
        .on_select(move || {
            on_select();
            if !uses_base && close_flag {
                if let Some(oc) = &open_ctx {
                    oc.set(false);
                }
            }
        });

    if let Some(c) = checked {
        row = row.checked(move || Some(c.get()));
        if is_radio {
            row = row.role(Some(AccessibilityRole::MenuItemRadio));
        }
    }

    let leading_slot = dynamic(move || {
        if let Some(c) = checked {
            let active = c.get();
            if is_radio {
                Some(
                    view()
                        .size(px(16.0))
                        .rounded_full()
                        .border(px(tokens::BORDER))
                        .border_color(move || menu_fg(t, contrast, false))
                        .items_center()
                        .justify_center()
                        .child(active.then(|| {
                            view()
                                .size(px(8.0))
                                .rounded_full()
                                .bg(move || t.accent())
                        }))
                        .into_element(),
                )
            } else {
                Some(
                    view()
                        .size(px(16.0))
                        .border(px(tokens::BORDER))
                        .border_color(move || menu_fg(t, contrast, false))
                        .items_center()
                        .justify_center()
                        .bg(move || {
                            if active {
                                t.accent()
                            } else {
                                AdaptiveColor::TRANSPARENT
                            }
                        })
                        .text_color(move || t.on_accent())
                        .child(active.then(|| icon(IconName::Check).size(px(12.0))))
                        .into_element(),
                )
            }
        } else if let Some(name) = icon_name.get() {
            Some(icon(name).size(px(16.0)).into_element())
        } else if inset.get() {
            Some(view().w(px(16.0)).into_element())
        } else {
            None
        }
    });

    row.child(leading_slot)
        .child(dynamic(move || {
            label_prop.get().map(|lbl| {
                if contrast {
                    text(lbl.to_lowercase())
                        .font_family(tokens::font_display())
                        .font_weight(FontWeight::LIGHT)
                        .text_size(px(tokens::TYPE_TITLE))
                        .line_height(px(28.0))
                        .flex_1()
                        .number_of_lines(1)
                        .into_element()
                } else {
                    body(text(lbl.to_lowercase()))
                        .flex_1()
                        .number_of_lines(1)
                        .into_element()
                }
            })
        }))
        .child(children)
}

// ===========================================================================
// 1. Simple Menu Family (Menu, MenuItem, MenuSeparator, MenuLabel)
// ===========================================================================

/// Props of [`Menu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuProps {
    /// Element that opens the menu when pressed.
    pub trigger: Prop<Option<Slot>>,
    /// Controlled open state; write back in `onOpenChange`.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Side of the trigger where the menu appears (default `"bottom"`).
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along the trigger edge (default `"start"`).
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Optional Tailwind classes applied to the menu popup.
    pub content_class: Prop<Option<SharedString>>,
    /// Menu items (`MenuItem`, `MenuSeparator`, `MenuLabel`), created on open.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Menu`] and [`ContextMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuEvent {
    /// Emitted when the menu asks to open or close.
    #[args(open)]
    OpenChange(bool),
}

/// Sharp Metro declarative menu anchored under its `trigger` (`MenuItem`,
/// `MenuSeparator`, `MenuLabel`).
#[component]
pub fn Menu(props: MenuProps, cx: Scope<MenuEvent>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    provide_context(MenuModeContext {
        uses_base_menu: true,
        disabled: false.into(),
        is_zoom_enabled: false.into(),
    });
    provide_context(MenuChecksContext::new());
    let mut menu = base_menu()
        .placement(props.placement)
        .align(props.align)
        .offset(px(4.0))
        .open(props.open)
        .default_open(props.default_open)
        .popup_class(props.content_class)
        .popup_style(move |s| wp_menu_popup_style(s, t, false))
        .on_open_change(move |e: &BaseMenuEvent| {
            if let BaseMenuEvent::OpenChange(next, _) = e {
                cx.emit(MenuEvent::OpenChange(*next));
            }
        })
        .child(props.children);
    if props.trigger.get_untracked().is_some() {
        menu = menu.trigger(props.trigger.place(|tr| tr));
    }
    menu
}

/// Props of [`MenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuItemProps {
    /// Visible row label.
    pub label: Prop<SharedString>,
    /// Optional leading Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Optional trailing shortcut string (e.g. `"Ctrl+S"`).
    pub shortcut: Prop<Option<SharedString>>,
    /// Optional checkbox state; when `Some`, renders a Metro check square.
    pub checked: Prop<Option<bool>>,
    /// Highlights this item with `danger` styling.
    #[prop(default)]
    pub danger: Prop<bool>,
    /// Disables selecting this item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Whether choosing this item closes the menu (`true` by default, `false` when checkable).
    pub close_on_select: Prop<Option<bool>>,
}

/// Events emitted by [`MenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuItemEvent {
    /// Emitted when the item is chosen.
    Select,
}

/// Row inside a [`Menu`] with sharp Metro focus/hover highlight.
#[component]
pub fn MenuItem(props: MenuItemProps, cx: Scope<MenuItemEvent>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let is_checkable = props.checked.with_untracked(Option::is_some);
    let close = props.close_on_select.get_untracked().unwrap_or(!is_checkable);
    let mut row = base_menu_item()
        .disabled(props.disabled)
        .destructive(props.danger)
        .close_on_select(close)
        .min_h(px(tokens::TOUCH_TARGET))
        .px(px(tokens::SPACE_3))
        .py(px(tokens::SPACE_2))
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_3))
        .text_color(move || menu_fg(t, false, props.danger.get()))
        .hover(move |s| {
            s.bg(move || {
                if props.danger.get() {
                    t.danger().opacity(0.14)
                } else {
                    t.accent()
                }
            })
            .text_color(move || {
                if props.danger.get() {
                    t.danger()
                } else {
                    t.on_accent()
                }
            })
        })
        .focus(move |s| {
            s.bg(move || {
                if props.danger.get() {
                    t.danger()
                } else {
                    t.accent()
                }
            })
            .text_color(move || t.on_accent())
        })
        .disabled_style(|s| s.opacity(0.4))
        .on_select(move || cx.emit(MenuItemEvent::Select))
        .child(dynamic(move || {
            props.icon.get().map(|name| icon(name).size(px(16.0)))
        }))
        .child(body(text(move || props.label.get().to_lowercase())).flex_1().number_of_lines(1))
        .child(dynamic(move || {
            props.shortcut.get().map(|keys| {
                caption(text(keys))
                    .font_family(tokens::font_mono())
                    .text_color(move || t.subtle())
            })
        }));

    if is_checkable {
        let checked = props.checked;
        row = row
            .checked(move || Some(checked.get().unwrap_or(false)))
            .child(
                view()
                    .size(px(16.0))
                    .border(px(tokens::BORDER))
                    .border_color(move || t.control_border())
                    .items_center()
                    .justify_center()
                    .bg(move || {
                        if checked.get().unwrap_or(false) {
                            t.accent()
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .text_color(move || t.on_accent())
                    .child(dynamic(move || {
                        checked
                            .get()
                            .unwrap_or(false)
                            .then(|| icon(IconName::Check).size(px(12.0)))
                    })),
            );
    }
    row
}

/// Hairline separator between groups inside [`Menu`].
#[component]
pub fn MenuSeparator() -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    base_menu_separator()
        .w_full()
        .h(px(tokens::HAIRLINE))
        .my(px(tokens::SPACE_1))
        .bg(move || t.border())
}

/// Props of [`MenuLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuLabelProps {
    /// Section heading text.
    pub label: Prop<SharedString>,
}

/// Non-interactive uppercase kicker heading inside [`Menu`].
#[component]
pub fn MenuLabel(props: MenuLabelProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    kicker(text(props.label))
        .px(px(tokens::SPACE_3))
        .py(px(tokens::SPACE_1))
        .text_color(move || t.subtle())
}

// ===========================================================================
// 2. ContextMenu Family (Authentic WP Contrast Card + 0.94 Scaled Background)
// ===========================================================================

/// Props of [`ContextMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuProps {
    /// Controlled open state; write back in `onOpenChange`.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Disables opening the context menu.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Enables the Windows Phone background zoom (`0.94`) and scrim dim while open (WPToolkit `IsZoomEnabled`, default `true`).
    #[prop(default = true)]
    pub is_zoom_enabled: Prop<bool>,
    /// Optional target slot; omit when using [`ContextMenuTrigger`] and [`ContextMenuContent`] as children.
    pub trigger: Prop<Option<Slot>>,
    /// Optional menu rows slot (when using `trigger` + `menu` slot style).
    pub menu: Prop<Option<Slot>>,
    /// Optional Tailwind classes applied to the menu card.
    pub content_class: Prop<Option<SharedString>>,
    /// [`ContextMenuTrigger`] + [`ContextMenuContent`] (or menu items when `trigger` slot is given).
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Authentic Windows Phone `ContextMenu`: dims the screen with `scrim` and
/// scales the background target to `0.94` when `is_zoom_enabled` is `true`,
/// presenting a sharp `2px`-bordered `contrast_bg` menu card with generous
/// Metro `PhoneFontSizeLarge` items.
#[component]
pub fn ContextMenu(props: ContextMenuProps, cx: Scope<MenuEvent>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let has_slot = props.trigger.get_untracked().is_some();
    provide_context(MenuChecksContext::new());

    provide_context(MenuModeContext {
        uses_base_menu: has_slot,
        disabled: props.disabled,
        is_zoom_enabled: props.is_zoom_enabled,
    });

    if has_slot {
        let slot_open = signal(false);
        let is_open = move || props.open.get().unwrap_or_else(|| slot_open.get());
        let zoom = props.is_zoom_enabled;
        let mut root = base_context_menu()
            .open(props.open)
            .disabled(props.disabled)
            .offset(px(2.0))
            .backdrop_style(move |s| {
                s.bg(move || {
                    if zoom.get() {
                        t.scrim()
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                })
            })
            .popup_class(props.content_class)
            .popup_style(move |s| wp_menu_popup_style(s, t, true))
            .on_open_change(move |e: &BaseContextMenuEvents| {
                if let BaseContextMenuEvents::OpenChange(next, _) = e {
                    if *next {
                        trigger_haptic(WpHaptic::Medium);
                    }
                    if props.open.get_untracked().is_none() {
                        slot_open.set(*next);
                    }
                    cx.emit(MenuEvent::OpenChange(*next));
                }
            })
            .trigger(props.trigger.place(move |tr| {
                transition_transform(tr)
                    .scale(move || {
                        if is_open() && zoom.get() {
                            0.94_f32
                        } else {
                            1.0_f32
                        }
                    })
                    .style_when(is_open, |s| {
                        s.outline(px(tokens::BORDER))
                            .outline_color(move || t.accent())
                    })
            }));
        if props.menu.get_untracked().is_some() {
            root = root.child(
                view()
                    .flex_col()
                    .slot(props.menu.get_untracked(), |s| s.flex_col()),
            );
        }
        root.child(props.children).into_element()
    } else {
        OpenContext::new(props.open, props.default_open, move |open| {
            cx.emit(MenuEvent::OpenChange(open));
        })
        .provide();
        view().child(props.children).into_element()
    }
}

/// Props of [`ContextMenuTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuTriggerProps {
    /// Disables opening via secondary click or long-press.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Target content area; scales to `0.94` while the menu is open.
    pub children: Prop<Children>,
}

/// Target area for a [`ContextMenu`] that opens on secondary click or touch hold
/// and scales down to `0.94` while open (when `is_zoom_enabled` is `true`).
#[component]
pub fn ContextMenuTrigger(props: ContextMenuTriggerProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let state = OpenContext::of("ContextMenuTrigger");
    let mode = use_context::<MenuModeContext>();
    let uses_base = mode.is_some_and(|m| m.uses_base_menu);
    let root_disabled = mode.map_or_else(|| Prop::from(false), |m| m.disabled);
    let zoom_enabled = mode.map_or_else(|| Prop::from(true), |m| m.is_zoom_enabled);
    let scale_open = state.clone();
    let highlight_open = state.clone();
    let mut el = transition_transform(view())
        .scale(move || {
            if scale_open.get() && zoom_enabled.get() {
                0.94_f32
            } else {
                1.0_f32
            }
        })
        .style_when(move || highlight_open.get(), |s| {
            s.outline(px(tokens::BORDER))
                .outline_color(move || t.accent())
        })
        .child(props.children);

    if !uses_base {
        let open_ctx = state.clone();
        let hold_ctx = state.clone();
        let pending_hold = stored(None::<Spawned<()>>);
        let hold_origin = stored(None::<(f32, f32)>);
        el = el
            .on_context_menu(move |_e: &CoreContextMenuEvent| {
                if !props.disabled.get_untracked() && !root_disabled.get_untracked() {
                    trigger_haptic(WpHaptic::Medium);
                    open_ctx.set(true);
                }
            })
            .on_touch(move |e: &TouchEvent| {
                if props.disabled.get_untracked() || root_disabled.get_untracked() {
                    return;
                }
                let pt = e.points.first().map(|p| (f32::from(p.page.x), f32::from(p.page.y)));
                match e.phase {
                    TouchPhase::Start => {
                        if let Some(t) = pending_hold.replace(None) {
                            t.cancel();
                        }
                        hold_origin.replace(pt);
                        let h = hold_ctx.clone();
                        let task = set_timeout(Duration::from_millis(420), move || {
                            pending_hold.replace(None);
                            hold_origin.replace(None);
                            trigger_haptic(WpHaptic::Medium);
                            h.set(true);
                        });
                        pending_hold.replace(Some(task));
                    }
                    TouchPhase::Move => {
                        if let (Some((sx, sy)), Some((x, y))) = (hold_origin.get(), pt)
                            && (x - sx).hypot(y - sy) > 10.0
                        {
                            hold_origin.replace(None);
                            if let Some(t) = pending_hold.replace(None) {
                                t.cancel();
                            }
                        }
                    }
                    TouchPhase::End | TouchPhase::Cancel => {
                        hold_origin.replace(None);
                        if let Some(t) = pending_hold.replace(None) {
                            t.cancel();
                        }
                    }
                }
            });
    }
    el
}

/// Props of [`ContextMenuContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuContentProps {
    /// Optional Tailwind classes applied to the `contrast_bg` menu card.
    pub class: Prop<Option<SharedString>>,
    /// Menu items, groups, labels, separators, and submenus.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// High-contrast full-width `contrast_bg` band surface of a [`ContextMenu`] rendered over `scrim`.
#[component]
pub fn ContextMenuContent(props: ContextMenuContentProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let mode = use_context::<MenuModeContext>();
    let uses_base = mode.is_some_and(|m| m.uses_base_menu);
    let zoom_enabled = mode.map_or_else(|| Prop::from(true), |m| m.is_zoom_enabled);

    if uses_base {
        view()
            .flex_col()
            .app_class(props.class)
            .child(props.children)
            .into_element()
    } else {
        let state = OpenContext::of("ContextMenuContent");
        let shown = state.clone();
        when(
            move || shown.get(),
            move || {
                let cancel_s = state.clone();
                let scrim_s = state.clone();
                let focus_ctx = MenuFocusContext::default();
                provide_context(focus_ctx.clone());
                let anim = motion();
                play_motion(&anim, swivel_in());
                base_modal()
                    .role(AccessibilityRole::Menu)
                    .status_bar_translucent(true)
                    .animation(ModalAnimation::Fade)
                    .label("Context Menu")
                    .close_on_escape(false)
                    .on_cancel(move || cancel_s.set(false))
                    .flex_1()
                    .child(
                        view()
                            .absolute()
                            .inset_0()
                            .bg(move || {
                                if zoom_enabled.get() {
                                    t.scrim()
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                            .focusable(false)
                            .on_press(move || scrim_s.set(false)),
                    )
                    .child(
                        view()
                            .absolute()
                            .inset_0()
                            .items_stretch()
                            .justify_center()
                            .py(px(tokens::SPACE_6))
                            .pointer_events(PointerEvents::BoxNone)
                            .child(
                                reset_inherited(view())
                                    .focusable(true)
                                    .on_key_down(move |ev: &KeyEvent| focus_ctx.handle_key(ev))
                                    .bind_motion(&anim)
                                    .w_full()
                                    .bg(move || t.contrast_bg())
                                    .text_color(move || t.contrast_fg())
                                    .border_t(px(tokens::BORDER))
                                    .border_b(px(tokens::BORDER))
                                    .border_color(move || t.accent())
                                    .rounded(px(tokens::RADIUS))
                                    .py(px(tokens::SPACE_3))
                                    .pl(move || safe_left(0.0))
                                    .pr(move || safe_right(0.0))
                                    .flex_col()
                                    .app_class(props.class)
                                    .child(props.children),
                            ),
                    )
            },
        )
        .into_element()
    }
}

/// Props of [`ContextMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuItemProps {
    /// Item label text.
    pub label: Prop<Option<SharedString>>,
    /// Optional leading icon.
    pub icon: Prop<Option<IconName>>,
    /// Indents label to align with checkable items.
    #[prop(default)]
    pub inset: Prop<bool>,
    /// Visual item variant (`"default"` or `"destructive"`).
    #[prop(default)]
    pub variant: Prop<MenuItemVariant>,
    /// Disables choosing this item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Trailing content such as [`ContextMenuShortcut`].
    pub children: Prop<Children>,
}

/// Events emitted by [`ContextMenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContextMenuItemEvent {
    /// Emitted when the item is selected.
    Select,
}

/// Action item inside a [`ContextMenu`].
#[component]
pub fn ContextMenuItem(
    props: ContextMenuItemProps,
    cx: Scope<ContextMenuItemEvent>,
) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let variant = props.variant;
    let danger_sig = computed(move || variant.get() == MenuItemVariant::Destructive);
    let danger_prop: Prop<bool> = danger_sig.into();
    render_menu_row_inner(
        t,
        true,
        props.disabled,
        danger_prop,
        props.inset,
        props.icon,
        props.label,
        props.children,
        Some(true),
        None,
        false,
        move || cx.emit(ContextMenuItemEvent::Select),
    )
}

/// Props of [`ContextMenuCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuCheckboxItemProps {
    /// Item label text.
    pub label: Prop<Option<SharedString>>,
    /// Controlled checked state (`Some(true)` shows a Metro checkmark); write back in `onCheckedChange`.
    pub checked: Prop<Option<bool>>,
    /// Initial checked state when uncontrolled (`false` by default).
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// Disables toggling this item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional trailing content.
    pub children: Prop<Children>,
}

/// Events emitted by [`ContextMenuCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContextMenuCheckboxItemEvent {
    /// Emitted with the toggled `checked` value on select.
    #[args(checked)]
    CheckedChange(bool),
}

/// Checkable toggle item inside a [`ContextMenu`].
#[component]
pub fn ContextMenuCheckboxItem(
    props: ContextMenuCheckboxItemProps,
    cx: Scope<ContextMenuCheckboxItemEvent>,
) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let checks_ctx = use_context::<MenuChecksContext>();
    let fallback_own = signal(props.default_checked.get_untracked());
    let default_val = props.default_checked.get_untracked();
    let item_key: SharedString = props
        .label
        .get_untracked()
        .unwrap_or_else(|| "__context_checkbox__".into());
    let key_read = item_key.clone();
    let key_write = item_key;
    let ctx_read = checks_ctx.clone();
    let ctx_write = checks_ctx;
    let is_checked = computed(move || match props.checked.get() {
        Some(v) => v,
        None => match &ctx_read {
            Some(c) => c.checks.with(|m| m.get(&key_read).copied()).unwrap_or(default_val),
            None => fallback_own.get(),
        },
    });
    let checked_prop: Prop<bool> = is_checked.into();
    let no_danger: Prop<bool> = false.into();
    let no_inset: Prop<bool> = false.into();
    let no_icon: Prop<Option<IconName>> = None.into();
    render_menu_row_inner(
        t,
        true,
        props.disabled,
        no_danger,
        no_inset,
        no_icon,
        props.label,
        props.children,
        Some(false),
        Some(checked_prop),
        false,
        move || {
            let next = !is_checked.get_untracked();
            if props.checked.get_untracked().is_none() {
                if let Some(c) = &ctx_write {
                    c.checks.update(|m| {
                        m.insert(key_write.clone(), next);
                    });
                } else {
                    fallback_own.set(next);
                }
            }
            cx.emit(ContextMenuCheckboxItemEvent::CheckedChange(next));
        },
    )
}

/// Props of [`ContextMenuRadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuRadioGroupProps {
    /// Controlled selected value; write back in `onValueChange`.
    pub value: Prop<Option<SharedString>>,
    /// Initial value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// [`ContextMenuRadioItem`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`ContextMenuRadioGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContextMenuRadioGroupEvent {
    /// Emitted when a radio item inside the group is selected.
    #[args(value)]
    ValueChange(SharedString),
}

/// Mutually exclusive radio group inside a [`ContextMenu`].
#[component]
pub fn ContextMenuRadioGroup(
    props: ContextMenuRadioGroupProps,
    cx: Scope<ContextMenuRadioGroupEvent>,
) -> impl IntoElement {
    let checks_ctx = use_context::<MenuChecksContext>();
    let default_val = props.default_value.get_untracked();
    let group_key: SharedString = format!(
        "ctx_radio:{}",
        default_val.as_deref().unwrap_or("__default__")
    )
    .into();
    let own = signal(default_val.clone());
    let current = signal(None::<SharedString>);
    let key_read = group_key.clone();
    let ctx_read = checks_ctx.clone();
    effect(move || {
        let next = match props.value.get() {
            Some(v) => Some(v),
            None => match &ctx_read {
                Some(c) => c
                    .radios
                    .with(|m| m.get(&key_read).cloned())
                    .or_else(|| default_val.clone()),
                None => own.get(),
            },
        };
        current.set(next);
    });
    provide_context(MenuRadioContext {
        value: current,
        select: Rc::new(move |val: SharedString| {
            if props.value.get_untracked().is_none() {
                if let Some(c) = &checks_ctx {
                    c.radios.update(|m| {
                        m.insert(group_key.clone(), val.clone());
                    });
                } else {
                    own.set(Some(val.clone()));
                }
            }
            cx.emit(ContextMenuRadioGroupEvent::ValueChange(val));
        }),
    });
    view().flex_col().child(props.children)
}

/// Props of [`ContextMenuRadioItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuRadioItemProps {
    /// Item label text.
    pub label: Prop<Option<SharedString>>,
    /// Value matched against enclosing [`ContextMenuRadioGroup`].
    pub value: Prop<Option<SharedString>>,
    /// Explicit checked override when used outside a radio group.
    pub checked: Prop<Option<bool>>,
    /// Disables selecting this radio item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional trailing content.
    pub children: Prop<Children>,
}

/// Events emitted by [`ContextMenuRadioItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContextMenuRadioItemEvent {
    /// Emitted when this radio item is selected.
    Select,
}

/// Radio choice item inside a [`ContextMenuRadioGroup`].
#[component]
pub fn ContextMenuRadioItem(
    props: ContextMenuRadioItemProps,
    cx: Scope<ContextMenuRadioItemEvent>,
) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let group = use_context::<MenuRadioContext>();
    let g_read = group.clone();
    let is_checked = computed(move || {
        if let Some(c) = props.checked.get() {
            return c;
        }
        match (&g_read, props.value.get()) {
            (Some(g), Some(v)) => g.value.get().as_ref() == Some(&v),
            _ => false,
        }
    });
    let checked_prop: Prop<bool> = is_checked.into();
    let no_danger: Prop<bool> = false.into();
    let no_inset: Prop<bool> = false.into();
    let no_icon: Prop<Option<IconName>> = None.into();
    render_menu_row_inner(
        t,
        true,
        props.disabled,
        no_danger,
        no_inset,
        no_icon,
        props.label,
        props.children,
        Some(true),
        Some(checked_prop),
        true,
        move || {
            if let (Some(g), Some(v)) = (&group, props.value.get_untracked()) {
                (g.select)(v);
            }
            cx.emit(ContextMenuRadioItemEvent::Select);
        },
    )
}

/// Props of [`ContextMenuLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuLabelProps {
    /// Heading label text.
    pub label: Prop<SharedString>,
    /// Indents label to align with checkable items.
    #[prop(default)]
    pub inset: Prop<bool>,
}

/// Non-interactive uppercase kicker heading inside a [`ContextMenu`].
#[component]
pub fn ContextMenuLabel(props: ContextMenuLabelProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    kicker(text(props.label))
        .px(px(tokens::SPACE_3))
        .py(px(tokens::SPACE_1))
        .style_when(move || props.inset.get(), |s| s.pl(px(36.0)))
        .text_color(move || menu_subtle(t, true))
}

/// Hairline separator between groups inside a [`ContextMenu`].
#[component]
pub fn ContextMenuSeparator() -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    base_menu_separator()
        .w_full()
        .h(px(tokens::HAIRLINE))
        .my(px(tokens::SPACE_1))
        .bg(move || menu_border(t, true))
}

/// Props of [`ContextMenuShortcut`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuShortcutProps {
    /// Shortcut text displayed at the trailing end of an item.
    pub keys: Prop<SharedString>,
}

/// Monospace shortcut hint inside a [`ContextMenuItem`].
#[component]
pub fn ContextMenuShortcut(props: ContextMenuShortcutProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    caption(text(props.keys))
        .font_family(tokens::font_mono())
        .text_color(move || menu_subtle(t, true))
}

/// Props of [`ContextMenuSub`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuSubProps {
    /// Optional trigger label when omitting [`ContextMenuSubTrigger`].
    pub label: Prop<Option<SharedString>>,
    /// Disables opening the submenu.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Either [`ContextMenuSubTrigger`] + [`ContextMenuSubContent`] or direct submenu items.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Submenu container inside a [`ContextMenu`].
#[component]
pub fn ContextMenuSub(props: ContextMenuSubProps) -> impl IntoElement {
    let mode = use_context::<MenuModeContext>();
    let uses_base = mode.is_some_and(|m| m.uses_base_menu);
    let sub_ctx = SubmenuContext {
        uses_base_menu: uses_base,
        open: signal(false),
        anchor: element_ref(),
        disabled: props.disabled,
    };
    provide_context(sub_ctx.clone());

    if let Some(lbl) = props.label.get_untracked() {
        if uses_base {
            let t = crate::theme::scoped_theme();
            base_submenu()
                .disabled(props.disabled)
                .trigger(
                    view()
                        .min_h(px(tokens::TOUCH_TARGET))
                        .px(px(tokens::SPACE_3))
                        .py(px(tokens::SPACE_2))
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(tokens::SPACE_3))
                        .text_color(move || t.contrast_fg())
                        .child(subtitle(text(lbl.to_lowercase())))
                        .child(icon(IconName::ChevronRight).size(px(16.0))),
                )
                .child(props.children)
                .into_element()
        } else {
            view()
                .flex_col()
                .child(context_menu_sub_trigger().label(lbl))
                .child(context_menu_sub_content().child(props.children))
                .into_element()
        }
    } else {
        view().flex_col().child(props.children).into_element()
    }
}

/// Props of [`ContextMenuSubTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuSubTriggerProps {
    /// Submenu trigger label.
    pub label: Prop<SharedString>,
    /// Indents label to align with checkable items.
    #[prop(default)]
    pub inset: Prop<bool>,
    /// Optional trailing content.
    pub children: Prop<Children>,
}

/// Trigger row that expands/opens a [`ContextMenuSub`].
#[component]
pub fn ContextMenuSubTrigger(props: ContextMenuSubTriggerProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let sub = use_context::<SubmenuContext>();
    let sub_disabled = sub.as_ref().map(|s| s.disabled);
    let is_disabled = move || sub_disabled.is_some_and(|d| d.get());
    let open = sub.as_ref().map(|s| s.open);
    let focus_ctx = use_context::<MenuFocusContext>();
    let sub_ref = element_ref();
    if let Some(fc) = focus_ctx {
        fc.register(sub_ref);
    }
    let mut row = transition_colors(view())
        .element_ref(&sub_ref)
        .role(AccessibilityRole::Menuitem)
        .focusable(move || !is_disabled())
        .cursor_pointer()
        .disabled(is_disabled)
        .min_h(px(tokens::TOUCH_TARGET))
        .px(px(tokens::SPACE_4))
        .py(px(12.0))
        .style_when(move || props.inset.get(), |s| s.pl(px(36.0)))
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(tokens::SPACE_3))
        .text_color(move || t.contrast_fg())
        .hover(move |s| s.bg(move || t.accent()).text_color(move || t.on_accent()))
        .active(move |s| {
            press_tilt(s, is_disabled)
                .bg(move || t.accent())
                .text_color(move || t.on_accent())
        })
        .disabled_style(|s| s.opacity(0.4).cursor(Cursor::Default))
        .on_mouse_enter(move |_: &MouseEvent| {
            if !is_disabled()
                && let Some(o) = open
            {
                o.set(true);
            }
        })
        .on_key_down(move |ev: &KeyEvent| {
            if is_disabled() {
                return;
            }
            if let Some(o) = open {
                match ev.key.as_str() {
                    "ArrowRight" | "Enter" | " " => o.set(true),
                    "ArrowLeft" | "Escape" => o.set(false),
                    _ => {}
                }
            }
        })
        .on_press(move || {
            if !is_disabled() {
                if let Some(o) = open {
                    o.set(!o.get_untracked());
                }
            }
        });
    if let Some(s) = &sub {
        row = row.element_ref(&s.anchor);
    }
    row.child(
        text(move || props.label.get().to_lowercase())
            .font_family(tokens::font_display())
            .font_weight(FontWeight::LIGHT)
            .text_size(px(tokens::TYPE_TITLE))
            .line_height(px(28.0))
            .flex_1(),
    )
    .child(props.children)
    .child(icon(IconName::ChevronRight).size(px(16.0)))
}

/// Props of [`ContextMenuSubContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuSubContentProps {
    /// Optional Tailwind classes applied to the submenu container.
    pub class: Prop<Option<SharedString>>,
    /// Submenu items.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Submenu card / expandable list for [`ContextMenuSub`].
#[component]
pub fn ContextMenuSubContent(props: ContextMenuSubContentProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let sub = use_context::<SubmenuContext>();
    let is_open = move || sub.as_ref().is_some_and(|s| s.open.get());
    when(is_open, move || {
        view()
            .pl(px(tokens::SPACE_4))
            .border_l(px(tokens::ACCENT_BAR))
            .border_color(move || t.accent())
            .flex_col()
            .app_class(props.class)
            .child(props.children)
    })
}

// ===========================================================================
// 3. DropdownMenu Family
// ===========================================================================

#[derive(Clone)]
struct DropdownContext {
    inline_mode: bool,
    open: OpenContext,
    anchor: ElementRef,
    side: Prop<Placement>,
    align: Prop<Align>,
    side_offset: Prop<f32>,
}

/// Props of [`DropdownMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuProps {
    /// Controlled open state; write back in `onOpenChange`.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Preferred side of the trigger (`"bottom"` by default).
    #[prop(default)]
    pub side: Prop<Placement>,
    /// Alignment along the trigger edge (`"start"` by default).
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Gap between trigger and menu in points (default `4.0`).
    #[prop(default = 4.0)]
    pub side_offset: Prop<f32>,
    /// Optional Tailwind classes applied to the popup container.
    pub content_class: Prop<Option<SharedString>>,
    /// Optional trigger slot; omit when placing [`DropdownMenuTrigger`] as a child.
    pub trigger: Prop<Option<Slot>>,
    /// [`DropdownMenuTrigger`] + [`DropdownMenuContent`] (or items when `trigger` slot is given).
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`DropdownMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuEvent {
    /// Emitted when the dropdown menu asks to open or close.
    #[args(open)]
    OpenChange(bool),
}

/// Sharp `0px` `2px`-bordered Metro dropdown menu supporting both `trigger` slot
/// and sibling `<DropdownMenuTrigger>` + `<DropdownMenuContent>` children.
#[component]
pub fn DropdownMenu(props: DropdownMenuProps, cx: Scope<DropdownMenuEvent>) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let has_slot = props.trigger.get_untracked().is_some();
    provide_context(MenuChecksContext::new());
    provide_context(MenuModeContext {
        uses_base_menu: has_slot,
        disabled: false.into(),
        is_zoom_enabled: false.into(),
    });

    if has_slot {
        let anchor = element_ref();
        provide_context(DropdownContext {
            inline_mode: false,
            open: OpenContext::new(props.open, props.default_open, |_| {}),
            anchor,
            side: props.side,
            align: props.align,
            side_offset: props.side_offset,
        });
        base_menu()
            .open(props.open)
            .default_open(props.default_open)
            .placement(props.side)
            .align(props.align)
            .offset(move || Points(props.side_offset.get()))
            .popup_class(props.content_class)
            .popup_style(move |s| wp_menu_popup_style(s, t, false))
            .on_open_change(move |e: &BaseMenuEvent| {
                if let BaseMenuEvent::OpenChange(next, _) = e {
                    cx.emit(DropdownMenuEvent::OpenChange(*next));
                }
            })
            .trigger(props.trigger.place(|tr| tr))
            .child(props.children)
            .into_element()
    } else {
        let state = OpenContext::new(props.open, props.default_open, move |open| {
            cx.emit(DropdownMenuEvent::OpenChange(open));
        })
        .provide();
        let anchor = element_ref();
        provide_context(DropdownContext {
            inline_mode: true,
            open: state,
            anchor,
            side: props.side,
            align: props.align,
            side_offset: props.side_offset,
        });
        view().child(props.children).into_element()
    }
}

/// Props of [`DropdownMenuTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuTriggerProps {
    /// Optional button label when not wrapping custom trigger children.
    pub label: Prop<Option<SharedString>>,
    /// Optional leading icon when using `label`.
    pub icon: Prop<Option<IconName>>,
    /// Disables opening the menu.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Custom trigger child elements.
    pub children: Prop<Children>,
}

/// Trigger element for [`DropdownMenu`]. Works both inside `trigger` slot and
/// as a direct child of `<DropdownMenu>`.
#[component]
pub fn DropdownMenuTrigger(props: DropdownMenuTriggerProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let dd = use_context::<DropdownContext>();
    let has_custom = !props.children.get_untracked().is_empty();
    let disabled = move || props.disabled.get();

    let mut el = if has_custom {
        view()
            .role(AccessibilityRole::Button)
            .disabled(disabled)
            .child(props.children)
    } else {
        transition_all(view())
            .role(AccessibilityRole::Button)
            .disabled(disabled)
            .min_h(px(tokens::TOUCH_TARGET))
            .px(px(tokens::SPACE_4))
            .py(px(tokens::SPACE_2))
            .rounded(px(tokens::RADIUS))
            .border(px(tokens::BORDER))
            .border_color(move || t.control_border())
            .text_color(move || t.foreground())
            .flex_row()
            .items_center()
            .gap(px(tokens::SPACE_2))
            .hover(move |s| s.bg(move || t.foreground().opacity(0.08)))
            .active(move |s| {
                press_tilt(s, disabled)
                    .bg(move || t.contrast_bg())
                    .text_color(move || t.contrast_fg())
            })
            .disabled_style(|s| s.opacity(0.4))
            .child(dynamic(move || {
                props.icon.get().map(|name| icon(name).size(px(16.0)))
            }))
            .child(dynamic(move || {
                props
                    .label
                    .get()
                    .map(|lbl| body(text(lbl.to_lowercase())).font_weight(FontWeight::SEMIBOLD))
            }))
            .child(icon(IconName::ChevronDown).size(px(14.0)))
    };

    if let Some(c) = dd.filter(|c| c.inline_mode) {
        let acc_open = c.open.clone();
        let mouse_open = c.open.clone();
        let press_open = c.open.clone();
        let mouse_handled = Rc::new(Cell::new(false));
        let mouse_flag_up = mouse_handled.clone();
        el = el
            .element_ref(&c.anchor)
            .accessibility_state(move || AccessibilityState {
                expanded: Some(acc_open.get()),
                has_popup: true,
                ..AccessibilityState::default()
            })
            .on_mouse_up(move |e: &MouseEvent| {
                if e.button == Some(MouseButton::Left) && !disabled() {
                    mouse_flag_up.set(true);
                    let clear = mouse_flag_up.clone();
                    set_timeout(Duration::ZERO, move || clear.set(false));
                    mouse_open.set(!untracked(|| mouse_open.get()));
                }
            })
            .on_press(move || {
                if mouse_handled.replace(false) {
                    return;
                }
                if !disabled() {
                    press_open.set(!untracked(|| press_open.get()));
                }
            });
    }
    el
}

/// Props of [`DropdownMenuContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuContentProps {
    /// Optional Tailwind classes applied to the menu popup.
    pub class: Prop<Option<SharedString>>,
    /// Menu items, labels, separators, groups, and submenus.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Popup card container of a [`DropdownMenu`].
#[component]
pub fn DropdownMenuContent(props: DropdownMenuContentProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let dd = use_context::<DropdownContext>();
    match dd {
        Some(c) if c.inline_mode => {
            let shown = c.open.clone();
            let change = c.open.clone();
            let anchor_target = c.anchor;
            let focus_ctx = MenuFocusContext::default();
            provide_context(focus_ctx.clone());
            base_popover()
                .open(move || Some(shown.get()))
                .anchor(move || Option::<ElementTarget>::from(anchor_target))
                .placement(c.side)
                .align(c.align)
                .offset(move || Points(c.side_offset.get()))
                .popup_class(props.class)
                .popup_style(move |s| wp_menu_popup_style(s, t, false))
                .on_open_change(move |e: &nsh_base::PopoverEvent| {
                    if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                        change.set(*next);
                    }
                })
                .child(
                    view()
                        .focusable(true)
                        .on_key_down(move |ev: &KeyEvent| focus_ctx.handle_key(ev))
                        .flex_col()
                        .child(props.children),
                )
                .into_element()
        }
        _ => view()
            .flex_col()
            .app_class(props.class)
            .child(props.children)
            .into_element(),
    }
}

/// Props of [`DropdownMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuItemProps {
    /// Visible label text.
    pub label: Prop<Option<SharedString>>,
    /// Optional leading Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Indents label to align with checkable items.
    #[prop(default)]
    pub inset: Prop<bool>,
    /// Visual item variant (`"default"` or `"destructive"`).
    #[prop(default)]
    pub variant: Prop<MenuItemVariant>,
    /// Disables choosing this item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Trailing content such as [`DropdownMenuShortcut`].
    pub children: Prop<Children>,
}

/// Events emitted by [`DropdownMenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuItemEvent {
    /// Emitted when the item is chosen.
    Select,
}

/// Action item inside a [`DropdownMenu`].
#[component]
pub fn DropdownMenuItem(
    props: DropdownMenuItemProps,
    cx: Scope<DropdownMenuItemEvent>,
) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let variant = props.variant;
    let danger_sig = computed(move || variant.get() == MenuItemVariant::Destructive);
    let danger_prop: Prop<bool> = danger_sig.into();
    render_menu_row_inner(
        t,
        false,
        props.disabled,
        danger_prop,
        props.inset,
        props.icon,
        props.label,
        props.children,
        Some(true),
        None,
        false,
        move || cx.emit(DropdownMenuItemEvent::Select),
    )
}

/// Props of [`DropdownMenuCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuCheckboxItemProps {
    /// Visible label text.
    pub label: Prop<Option<SharedString>>,
    /// Controlled checked state (`Some(true)` shows a Metro checkmark); write back in `onCheckedChange`.
    pub checked: Prop<Option<bool>>,
    /// Initial checked state when uncontrolled (`false` by default).
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// Disables toggling this item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional trailing content.
    pub children: Prop<Children>,
}

/// Events emitted by [`DropdownMenuCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuCheckboxItemEvent {
    /// Emitted with the toggled `checked` state on select.
    #[args(checked)]
    CheckedChange(bool),
}

/// Checkable toggle item inside a [`DropdownMenu`].
#[component]
pub fn DropdownMenuCheckboxItem(
    props: DropdownMenuCheckboxItemProps,
    cx: Scope<DropdownMenuCheckboxItemEvent>,
) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let checks_ctx = use_context::<MenuChecksContext>();
    let fallback_own = signal(props.default_checked.get_untracked());
    let default_val = props.default_checked.get_untracked();
    let item_key: SharedString = props
        .label
        .get_untracked()
        .unwrap_or_else(|| "__dropdown_checkbox__".into());
    let key_read = item_key.clone();
    let key_write = item_key;
    let ctx_read = checks_ctx.clone();
    let ctx_write = checks_ctx;
    let is_checked = computed(move || match props.checked.get() {
        Some(v) => v,
        None => match &ctx_read {
            Some(c) => c.checks.with(|m| m.get(&key_read).copied()).unwrap_or(default_val),
            None => fallback_own.get(),
        },
    });
    let checked_prop: Prop<bool> = is_checked.into();
    let no_danger: Prop<bool> = false.into();
    let no_inset: Prop<bool> = false.into();
    let no_icon: Prop<Option<IconName>> = None.into();
    render_menu_row_inner(
        t,
        false,
        props.disabled,
        no_danger,
        no_inset,
        no_icon,
        props.label,
        props.children,
        Some(false),
        Some(checked_prop),
        false,
        move || {
            let next = !is_checked.get_untracked();
            if props.checked.get_untracked().is_none() {
                if let Some(c) = &ctx_write {
                    c.checks.update(|m| {
                        m.insert(key_write.clone(), next);
                    });
                } else {
                    fallback_own.set(next);
                }
            }
            cx.emit(DropdownMenuCheckboxItemEvent::CheckedChange(next));
        },
    )
}

/// Props of [`DropdownMenuRadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuRadioGroupProps {
    /// Controlled selected value; write back in `onValueChange`.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// [`DropdownMenuRadioItem`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`DropdownMenuRadioGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuRadioGroupEvent {
    /// Emitted when a radio choice is selected.
    #[args(value)]
    ValueChange(SharedString),
}

/// Mutually exclusive radio group inside a [`DropdownMenu`].
#[component]
pub fn DropdownMenuRadioGroup(
    props: DropdownMenuRadioGroupProps,
    cx: Scope<DropdownMenuRadioGroupEvent>,
) -> impl IntoElement {
    let checks_ctx = use_context::<MenuChecksContext>();
    let default_val = props.default_value.get_untracked();
    let group_key: SharedString = format!(
        "dd_radio:{}",
        default_val.as_deref().unwrap_or("__default__")
    )
    .into();
    let own = signal(default_val.clone());
    let current = signal(None::<SharedString>);
    let key_read = group_key.clone();
    let ctx_read = checks_ctx.clone();
    effect(move || {
        let next = match props.value.get() {
            Some(v) => Some(v),
            None => match &ctx_read {
                Some(c) => c
                    .radios
                    .with(|m| m.get(&key_read).cloned())
                    .or_else(|| default_val.clone()),
                None => own.get(),
            },
        };
        current.set(next);
    });
    provide_context(MenuRadioContext {
        value: current,
        select: Rc::new(move |val: SharedString| {
            if props.value.get_untracked().is_none() {
                if let Some(c) = &checks_ctx {
                    c.radios.update(|m| {
                        m.insert(group_key.clone(), val.clone());
                    });
                } else {
                    own.set(Some(val.clone()));
                }
            }
            cx.emit(DropdownMenuRadioGroupEvent::ValueChange(val));
        }),
    });
    view().flex_col().child(props.children)
}

/// Props of [`DropdownMenuRadioItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuRadioItemProps {
    /// Visible label text.
    pub label: Prop<Option<SharedString>>,
    /// Value matched against enclosing [`DropdownMenuRadioGroup`].
    pub value: Prop<Option<SharedString>>,
    /// Explicit checked state when used outside a radio group.
    pub checked: Prop<Option<bool>>,
    /// Disables selecting this radio item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional trailing content.
    pub children: Prop<Children>,
}

/// Events emitted by [`DropdownMenuRadioItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuRadioItemEvent {
    /// Emitted when this radio item is chosen.
    Select,
}

/// Radio choice item inside a [`DropdownMenuRadioGroup`].
#[component]
pub fn DropdownMenuRadioItem(
    props: DropdownMenuRadioItemProps,
    cx: Scope<DropdownMenuRadioItemEvent>,
) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let group = use_context::<MenuRadioContext>();
    let g_read = group.clone();
    let is_checked = computed(move || {
        if let Some(c) = props.checked.get() {
            return c;
        }
        match (&g_read, props.value.get()) {
            (Some(g), Some(v)) => g.value.get().as_ref() == Some(&v),
            _ => false,
        }
    });
    let checked_prop: Prop<bool> = is_checked.into();
    let no_danger: Prop<bool> = false.into();
    let no_inset: Prop<bool> = false.into();
    let no_icon: Prop<Option<IconName>> = None.into();
    render_menu_row_inner(
        t,
        false,
        props.disabled,
        no_danger,
        no_inset,
        no_icon,
        props.label,
        props.children,
        Some(true),
        Some(checked_prop),
        true,
        move || {
            if let (Some(g), Some(v)) = (&group, props.value.get_untracked()) {
                (g.select)(v);
            }
            cx.emit(DropdownMenuRadioItemEvent::Select);
        },
    )
}

/// Props of [`DropdownMenuLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuLabelProps {
    /// Heading label text.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Indents label to align with checkable items.
    #[prop(default)]
    pub inset: Prop<bool>,
    /// Optional custom label content.
    pub children: Prop<Children>,
}

/// Non-interactive uppercase kicker heading inside a [`DropdownMenu`].
#[component]
pub fn DropdownMenuLabel(props: DropdownMenuLabelProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    view()
        .px(px(tokens::SPACE_3))
        .py(px(tokens::SPACE_1))
        .style_when(move || props.inset.get(), |s| s.pl(px(36.0)))
        .child(dynamic(move || {
            let lbl = props.label.get();
            (!lbl.is_empty()).then(|| kicker(text(lbl)).text_color(move || t.subtle()))
        }))
        .child(props.children)
}

/// Hairline separator between groups inside a [`DropdownMenu`].
#[component]
pub fn DropdownMenuSeparator() -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    base_menu_separator()
        .w_full()
        .h(px(tokens::HAIRLINE))
        .my(px(tokens::SPACE_1))
        .bg(move || t.border())
}

/// Props of [`DropdownMenuShortcut`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuShortcutProps {
    /// Shortcut text displayed at the trailing end of an item.
    pub keys: Prop<SharedString>,
}

/// Monospace shortcut hint inside a [`DropdownMenuItem`].
#[component]
pub fn DropdownMenuShortcut(props: DropdownMenuShortcutProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    caption(text(props.keys))
        .font_family(tokens::font_mono())
        .text_color(move || t.subtle())
}

/// Props of [`DropdownMenuSub`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSubProps {
    /// Optional trigger label when omitting [`DropdownMenuSubTrigger`].
    pub label: Prop<Option<SharedString>>,
    /// Disables opening the submenu.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Either [`DropdownMenuSubTrigger`] + [`DropdownMenuSubContent`] or direct submenu items.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Submenu container inside a [`DropdownMenu`].
#[component]
pub fn DropdownMenuSub(props: DropdownMenuSubProps) -> impl IntoElement {
    let mode = use_context::<MenuModeContext>();
    let uses_base = mode.is_some_and(|m| m.uses_base_menu);
    let sub_ctx = SubmenuContext {
        uses_base_menu: uses_base,
        open: signal(false),
        anchor: element_ref(),
        disabled: props.disabled,
    };
    provide_context(sub_ctx);

    if let Some(lbl) = props.label.get_untracked() {
        if uses_base {
            let t = crate::theme::scoped_theme();
            base_submenu()
                .disabled(props.disabled)
                .trigger(
                    view()
                        .min_h(px(tokens::TOUCH_TARGET))
                        .px(px(tokens::SPACE_3))
                        .py(px(tokens::SPACE_2))
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(tokens::SPACE_3))
                        .text_color(move || t.foreground())
                        .child(body(text(lbl.to_lowercase())))
                        .child(icon(IconName::ChevronRight).size(px(14.0))),
                )
                .child(props.children)
                .into_element()
        } else {
            view()
                .flex_col()
                .child(dropdown_menu_sub_trigger().label(lbl))
                .child(dropdown_menu_sub_content().child(props.children))
                .into_element()
        }
    } else {
        view().flex_col().child(props.children).into_element()
    }
}

/// Props of [`DropdownMenuSubTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSubTriggerProps {
    /// Submenu trigger label.
    pub label: Prop<SharedString>,
    /// Indents label to align with checkable items.
    #[prop(default)]
    pub inset: Prop<bool>,
    /// Optional trailing content.
    pub children: Prop<Children>,
}

/// Trigger row that expands/opens a [`DropdownMenuSub`].
#[component]
pub fn DropdownMenuSubTrigger(props: DropdownMenuSubTriggerProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let sub = use_context::<SubmenuContext>();
    let sub_disabled = sub.as_ref().map(|s| s.disabled);
    let is_disabled = move || sub_disabled.is_some_and(|d| d.get());
    let open = sub.as_ref().map(|s| s.open);
    let mut row = transition_colors(view())
        .role(AccessibilityRole::Menuitem)
        .disabled(is_disabled)
        .min_h(px(tokens::TOUCH_TARGET))
        .px(px(tokens::SPACE_3))
        .py(px(tokens::SPACE_2))
        .style_when(move || props.inset.get(), |s| s.pl(px(36.0)))
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(tokens::SPACE_3))
        .text_color(move || t.foreground())
        .hover(move |s| s.bg(move || t.accent()).text_color(move || t.on_accent()))
        .disabled_style(|s| s.opacity(0.4).cursor(Cursor::Default))
        .on_press(move || {
            if !is_disabled() {
                if let Some(o) = open {
                    o.set(!o.get_untracked());
                }
            }
        });
    if let Some(s) = &sub {
        row = row.element_ref(&s.anchor);
    }
    row.child(body(text(move || props.label.get().to_lowercase())).flex_1())
        .child(props.children)
        .child(icon(IconName::ChevronRight).size(px(14.0)))
}

/// Props of [`DropdownMenuSubContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSubContentProps {
    /// Optional Tailwind classes applied to the submenu popup/list.
    pub class: Prop<Option<SharedString>>,
    /// Submenu items.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Submenu popup/list for [`DropdownMenuSub`].
#[component]
pub fn DropdownMenuSubContent(props: DropdownMenuSubContentProps) -> impl IntoElement {
    let t = crate::theme::scoped_theme();
    let sub = use_context::<SubmenuContext>();
    match sub {
        Some(s) if !s.uses_base_menu => {
            let anchor_target = s.anchor;
            let open_sig = s.open;
            base_popover()
                .open(move || Some(open_sig.get()))
                .anchor(move || Option::<ElementTarget>::from(anchor_target))
                .placement(Placement::Right)
                .align(Align::Start)
                .offset(px(2.0))
                .popup_class(props.class)
                .popup_style(move |s| wp_menu_popup_style(s, t, false))
                .on_open_change(move |e: &nsh_base::PopoverEvent| {
                    if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                        open_sig.set(*next);
                    }
                })
                .child(view().flex_col().child(props.children))
                .into_element()
        }
        _ => view()
            .flex_col()
            .app_class(props.class)
            .child(props.children)
            .into_element(),
    }
}

// ===========================================================================
// TSX Registry
// ===========================================================================

/// Registers all M5 menu components for TSX.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<Menu>()
        .register::<MenuItem>()
        .register::<MenuSeparator>()
        .register::<MenuLabel>()
        .register::<ContextMenu>()
        .register::<ContextMenuTrigger>()
        .register::<ContextMenuContent>()
        .register::<ContextMenuItem>()
        .register::<ContextMenuSeparator>()
        .register::<ContextMenuLabel>()
        .register::<ContextMenuCheckboxItem>()
        .register::<ContextMenuRadioGroup>()
        .register::<ContextMenuRadioItem>()
        .register::<ContextMenuSub>()
        .register::<ContextMenuSubTrigger>()
        .register::<ContextMenuSubContent>()
        .register::<ContextMenuShortcut>()
        .register::<DropdownMenu>()
        .register::<DropdownMenuTrigger>()
        .register::<DropdownMenuContent>()
        .register::<DropdownMenuItem>()
        .register::<DropdownMenuSeparator>()
        .register::<DropdownMenuLabel>()
        .register::<DropdownMenuCheckboxItem>()
        .register::<DropdownMenuRadioGroup>()
        .register::<DropdownMenuRadioItem>()
        .register::<DropdownMenuSub>()
        .register::<DropdownMenuSubTrigger>()
        .register::<DropdownMenuSubContent>()
        .register::<DropdownMenuShortcut>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn ContextMenuCalibrationHarness() -> impl IntoElement {
        crate::init();
        let chosen = signal(SharedString::from("none"));
        let open = signal(true);
        view()
            .w_full()
            .h_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .child(text(move || format!("chosen={}", chosen.get())))
            .child(
                context_menu()
                    .open(move || Some(open.get()))
                    .is_zoom_enabled(false)
                    .on_open_change(move |v: &bool| open.set(*v))
                    .child(context_menu_trigger().child(text("TargetItem")))
                    .child(
                        context_menu_content().child(
                            context_menu_item()
                                .test_id("ctx-pin")
                                .label("Pin to Start")
                                .on_select(move || chosen.set("pinned".into())),
                        ),
                    ),
            )
    }

    #[test]
    fn context_menu_zoom_prop_and_large_item_padding_match_xaml() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(412.0), px(800.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<ContextMenuCalibrationHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        app.wait_for("text:pin to start").unwrap();
        let item_bounds = app.screen().layout("id:ctx-pin").unwrap().unwrap().bounds;
        assert!(
            item_bounds.size.height.0 >= 50.0,
            "ContextMenuItem should have generous vertical height (24pt line + 24px vertical padding), got {}",
            item_bounds.size.height.0
        );

        app.press("id:ctx-pin").unwrap();
        app.wait_for("text:chosen=pinned").unwrap();
    }
}
