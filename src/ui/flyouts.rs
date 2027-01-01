//! Windows 8 / Windows Phone 8.1 WinRT XAML flyout and dialog controls:
//! [`ContentDialog`], [`Flyout`], [`MenuFlyout`] family ([`MenuFlyoutItem`],
//! [`ToggleMenuFlyoutItem`], [`MenuFlyoutSeparator`], [`MenuFlyoutSubItem`]),
//! [`DatePickerFlyout`], [`TimePickerFlyout`], and [`TeachingTip`].

use std::rc::Rc;

use chrono::{Datelike, NaiveDate};
use nsh_core::{Checked, element::overlay, prelude::*};

use crate::{
    foundation::{
        drag_scroll::wp_scroll,
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        interaction::{ime_bottom_inset, safe_bottom, safe_left, safe_right, safe_top},
        motion::{
            WpPresence, escalator_in, escalator_out, play_motion, popup_in, popup_out, press_tilt,
            swivel_in, swivel_out, transition_all, transition_colors, wp_perspective_stage,
        },
        shorthand::ButtonVariant,
        typography::{body, caption, kicker, reset_inherited, title},
    },
    theme::{WpThemeHandle, scoped_theme},
    tokens,
    ui::pickers::{days_in_month, metro_appbar_circle_button, metro_loop_column},
};

// ===========================================================================
// Shared Internal Helpers
// ===========================================================================

/// Metro rectangular `2px`-bordered button (`44pt` minimum touch height)
/// preserving caller-supplied casing for WinRT dialog and teaching-tip actions.
fn wp_flyout_action_button(
    t: WpThemeHandle,
    label_text: impl Fn() -> SharedString + Copy + 'static,
    variant: ButtonVariant,
    disabled: impl Fn() -> bool + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> View {
    transition_all(view())
        .role(AccessibilityRole::Button)
        .cursor(move || {
            if disabled() {
                Cursor::Default
            } else {
                Cursor::Pointer
            }
        })
        .focusable(move || !disabled())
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
        .bg(move || match variant {
            ButtonVariant::Primary => t.accent(),
            ButtonVariant::Secondary => t.surface(),
            ButtonVariant::Danger => t.danger(),
            ButtonVariant::Ghost | ButtonVariant::Link | ButtonVariant::Default => {
                AdaptiveColor::TRANSPARENT
            }
        })
        .border_color(move || match variant {
            ButtonVariant::Primary => t.accent(),
            ButtonVariant::Danger => t.danger(),
            ButtonVariant::Ghost | ButtonVariant::Link => AdaptiveColor::TRANSPARENT,
            ButtonVariant::Secondary | ButtonVariant::Default => t.control_border(),
        })
        .text_color(move || match variant {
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
            s.bg(move || {
                if disabled() {
                    match variant {
                        ButtonVariant::Primary => t.accent(),
                        ButtonVariant::Secondary => t.surface(),
                        _ => AdaptiveColor::TRANSPARENT,
                    }
                } else {
                    match variant {
                        ButtonVariant::Primary => t.accent_light(),
                        ButtonVariant::Danger => t.danger().opacity(0.85),
                        _ => t.foreground().opacity(0.10),
                    }
                }
            })
        })
        .active(move |s| {
            press_tilt(s, disabled)
                .bg(move || {
                    if disabled() {
                        match variant {
                            ButtonVariant::Primary => t.accent(),
                            _ => AdaptiveColor::TRANSPARENT,
                        }
                    } else {
                        match variant {
                            ButtonVariant::Primary => t.accent_dark(),
                            ButtonVariant::Default => t.accent(),
                            _ => t.contrast_bg(),
                        }
                    }
                })
                .border_color(move || {
                    if disabled() {
                        t.control_border()
                    } else {
                        match variant {
                            ButtonVariant::Primary => t.accent_dark(),
                            ButtonVariant::Default => t.accent(),
                            _ => t.contrast_bg(),
                        }
                    }
                })
                .text_color(move || {
                    if disabled() {
                        t.foreground()
                    } else {
                        match variant {
                            ButtonVariant::Primary | ButtonVariant::Default => t.on_accent(),
                            _ => t.contrast_fg(),
                        }
                    }
                })
        })
        .disabled_style(|s| s.opacity(0.4))
        .on_press(move || {
            if !disabled() {
                on_press();
            }
        })
        .child(body(text(label_text)).font_weight(FontWeight::SEMIBOLD))
}

/// Sharp `2px`-bordered Metro close icon button.
fn wp_flyout_close_button(
    t: WpThemeHandle,
    accessible_label: &'static str,
    on_press: impl Fn() + 'static,
) -> View {
    transition_colors(view())
        .role(AccessibilityRole::Button)
        .label(accessible_label)
        .focusable(true)
        .cursor_pointer()
        .size(px(36.0))
        .rounded(px(tokens::RADIUS))
        .border(px(tokens::BORDER))
        .border_color(move || t.control_border())
        .flex_row()
        .items_center()
        .justify_center()
        .text_color(move || t.foreground())
        .hover(move |s| s.bg(move || t.foreground().opacity(0.10)))
        .active(move |s| {
            s.bg(move || t.contrast_bg())
                .border_color(move || t.contrast_bg())
                .text_color(move || t.contrast_fg())
        })
        .on_press(on_press)
        .child(icon(IconName::Close).size(px(16.0)))
}

/// Plays `enter` immediately and triggers `exit` when `presence.closing` flips
/// to `true`, re-playing `enter` if reopened mid-exit.
fn drive_presence_motion(
    presence: WpPresence,
    enter: impl Fn() -> MotionSpec + 'static,
    exit: impl Fn() -> MotionSpec + 'static,
) -> Motion {
    let handle = motion();
    play_motion(&handle, enter());
    let exit_played = stored(false);
    effect(move || {
        if presence.closing.get() && !exit_played.get() {
            exit_played.replace(true);
            play_motion(&handle, exit());
        } else if !presence.closing.get() && exit_played.get() {
            exit_played.replace(false);
            play_motion(&handle, enter());
        }
    });
    handle
}

/// Returns `PointerEvents::None` while closing, otherwise `PointerEvents::BoxNone`
/// so wrapper containers never steal backdrop taps.
fn passthrough_pointer_events(presence: WpPresence) -> PointerEvents {
    if presence.closing.get() {
        PointerEvents::None
    } else {
        PointerEvents::BoxNone
    }
}

// ===========================================================================
// 1. ContentDialog (Windows.UI.Xaml.Controls.ContentDialog)
// ===========================================================================

/// Dismissal result returned when a [`ContentDialog`] closes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ContentDialogResult {
    /// Dialog closed without invoking either action button (e.g. Escape or backdrop).
    #[default]
    None,
    /// User clicked the primary action button.
    Primary,
    /// User clicked the secondary action button.
    Secondary,
}

/// Props of [`ContentDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContentDialogProps {
    /// Controls whether the dialog is open (`false` by default).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Optional `24pt` Metro heading displayed at the top of the dialog.
    pub title: Prop<Option<SharedString>>,
    /// Optional label for the primary action button (omitted when `None`).
    pub primary_button_text: Prop<Option<SharedString>>,
    /// Optional label for the secondary action button (omitted when `None`).
    pub secondary_button_text: Prop<Option<SharedString>>,
    /// Enables the primary action button when `true` (default `true`).
    #[prop(default = true)]
    pub is_primary_button_enabled: Prop<bool>,
    /// Enables the secondary action button when `true` (default `true`).
    #[prop(default = true)]
    pub is_secondary_button_enabled: Prop<bool>,
    /// Expands the dialog to occupy the full viewport safe area (WP8.1 `FullSizeDesired`, default `false`).
    #[prop(default)]
    pub full_size_desired: Prop<bool>,
    /// Allows dismissing the dialog by tapping the dimmed scrim backdrop (default `false`, strong WinRT modal).
    #[prop(default)]
    pub dismiss_on_backdrop: Prop<bool>,
    /// Body content rendered inside the dialog surface.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`ContentDialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContentDialogEvent {
    /// Emitted when the primary action button is clicked.
    PrimaryButtonClick,
    /// Emitted when the secondary action button is clicked.
    SecondaryButtonClick,
    /// Emitted when the dialog closes with its [`ContentDialogResult`].
    #[args(result)]
    Close(ContentDialogResult),
    /// Emitted when the dialog requests to update its `open` state.
    #[args(open)]
    OpenChange(bool),
}

/// Windows Phone 8.1 / WinRT `ContentDialog`
/// (`Windows.UI.Xaml.Controls.ContentDialog`): strong-modal `PhoneChromeBrush`
/// panel with `2px` high-contrast border, `24pt` Metro title, optional
/// `FullSizeDesired` expansion, equal-width `44pt` primary/secondary buttons,
/// and `Swivel` entrance/exit motion.
#[component]
pub fn ContentDialog(
    props: ContentDialogProps,
    cx: Scope<ContentDialogEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let presence = WpPresence::new(move || props.open.get(), 350.0, 250.0);

    let close_with = move |res: ContentDialogResult| {
        if presence.closing.get_untracked() {
            return;
        }
        cx.emit(ContentDialogEvent::Close(res));
        cx.emit(ContentDialogEvent::OpenChange(false));
    };

    when(
        move || presence.mounted.get(),
        move || {
            let panel_motion = drive_presence_motion(presence, swivel_in, swivel_out);
            let full_size = props.full_size_desired;
            overlay()
                .absolute()
                .inset_0()
                .role(AccessibilityRole::Dialog)
                .label(move || {
                    props
                        .title
                        .get()
                        .unwrap_or_else(|| SharedString::from("Content dialog"))
                })
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    close_with(ContentDialogResult::None);
                })
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .label("Content dialog backdrop")
                        .bg(move || t.scrim())
                        .bind_opacity(&presence.progress)
                        .pointer_events(move || presence.pointer_events())
                        .focusable(false)
                        .on_press(move || {
                            if props.dismiss_on_backdrop.get_untracked() {
                                close_with(ContentDialogResult::None);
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
                            .pb(move || ime_bottom_inset(0.0))
                            .pointer_events(move || passthrough_pointer_events(presence)),
                    )
                    .child(
                        reset_inherited(view())
                            .origin_top()
                            .bind_motion(&panel_motion)
                            .pointer_events(move || presence.pointer_events())
                            .w_full()
                            .bg(move || t.chrome())
                            .text_color(move || t.foreground())
                            .rounded(px(tokens::RADIUS))
                            .border(px(tokens::BORDER))
                            .border_color(move || t.control_border())
                            .pl(move || safe_left(tokens::SPACE_6))
                            .pr(move || safe_right(tokens::SPACE_6))
                            .pt(move || safe_top(tokens::SPACE_6))
                            .pb(move || {
                                if full_size.get() {
                                    safe_bottom(tokens::SPACE_6)
                                } else {
                                    px(tokens::SPACE_6)
                                }
                            })
                            .flex_col()
                            .gap(px(tokens::SPACE_4))
                            .style_when(move || full_size.get(), |s| s.flex_1().h_full())
                            .child(dynamic(move || {
                                props
                                    .title
                                    .get()
                                    .filter(|s| !s.is_empty())
                                    .map(|heading| {
                                        title(text(heading))
                                            .text_color(move || t.foreground())
                                            .into_element()
                                    })
                            }))
                            .child(
                                wp_scroll()
                                    .w_full()
                                    .style_when(move || full_size.get(), |s| s.flex_1().min_h(px(0.0)))
                                    .style_when(move || !full_size.get(), |s| s.max_h(px(420.0)))
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_3))
                                            .child(props.children),
                                    ),
                            )
                            .child(dynamic(move || {
                                let has_primary = props
                                    .primary_button_text
                                    .with(|v| v.as_ref().is_some_and(|s| !s.is_empty()));
                                let has_secondary = props
                                    .secondary_button_text
                                    .with(|v| v.as_ref().is_some_and(|s| !s.is_empty()));
                                (has_primary || has_secondary).then(move || {
                                    view()
                                        .w_full()
                                        .pt(px(tokens::SPACE_2))
                                        .flex_row()
                                        .items_center()
                                        .gap(px(tokens::SPACE_3))
                                        .child(has_primary.then(move || {
                                            wp_flyout_action_button(
                                                t,
                                                move || {
                                                    props
                                                        .primary_button_text
                                                        .get()
                                                        .unwrap_or_default()
                                                },
                                                ButtonVariant::Primary,
                                                move || !props.is_primary_button_enabled.get(),
                                                move || {
                                                    if !props.is_primary_button_enabled.get_untracked()
                                                        || presence.closing.get_untracked()
                                                    {
                                                        return;
                                                    }
                                                    play_sound(WpSound::Tap);
                                                    cx.emit(ContentDialogEvent::PrimaryButtonClick);
                                                    close_with(ContentDialogResult::Primary);
                                                },
                                            )
                                            .flex_1()
                                        }))
                                        .child(has_secondary.then(move || {
                                            wp_flyout_action_button(
                                                t,
                                                move || {
                                                    props
                                                        .secondary_button_text
                                                        .get()
                                                        .unwrap_or_default()
                                                },
                                                ButtonVariant::Default,
                                                move || !props.is_secondary_button_enabled.get(),
                                                move || {
                                                    if !props
                                                        .is_secondary_button_enabled
                                                        .get_untracked()
                                                        || presence.closing.get_untracked()
                                                    {
                                                        return;
                                                    }
                                                    play_sound(WpSound::Tap);
                                                    cx.emit(
                                                        ContentDialogEvent::SecondaryButtonClick,
                                                    );
                                                    close_with(ContentDialogResult::Secondary);
                                                },
                                            )
                                            .flex_1()
                                        }))
                                        .into_element()
                                })
                            })),
                    ),
                )
        },
    )
}

// ===========================================================================
// 2. Flyout (Windows.UI.Xaml.Controls.Flyout)
// ===========================================================================

/// Viewport edge or full-screen placement for [`Flyout`] and [`MenuFlyout`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum FlyoutPlacement {
    /// Docked along the top edge of the viewport.
    Top,
    /// Docked along the bottom edge of the viewport (default).
    #[default]
    Bottom,
    /// Docked along the left edge of the viewport.
    Left,
    /// Docked along the right edge of the viewport.
    Right,
    /// Covers the entire viewport safe area.
    Full,
}

fn flyout_enter_motion(placement: FlyoutPlacement) -> MotionSpec {
    match placement {
        FlyoutPlacement::Top => escalator_in(false),
        FlyoutPlacement::Bottom | FlyoutPlacement::Left | FlyoutPlacement::Right => {
            escalator_in(true)
        }
        FlyoutPlacement::Full => popup_in(),
    }
}

fn flyout_exit_motion(placement: FlyoutPlacement) -> MotionSpec {
    match placement {
        FlyoutPlacement::Top => escalator_out(false),
        FlyoutPlacement::Bottom | FlyoutPlacement::Left | FlyoutPlacement::Right => {
            escalator_out(true)
        }
        FlyoutPlacement::Full => popup_out(),
    }
}

/// Props of [`Flyout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FlyoutProps {
    /// Controls whether the flyout is open (`false` by default).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Viewport placement edge (`top`, `bottom`, `left`, `right`, `full`; default `bottom`).
    #[prop(default)]
    pub placement: Prop<FlyoutPlacement>,
    /// Optional header title displayed inside the flyout surface.
    pub title: Prop<Option<SharedString>>,
    /// Dismisses the flyout on backdrop tap or Escape key when `true` (default `true`).
    #[prop(default = true)]
    pub light_dismiss: Prop<bool>,
    /// Renders a sharp `2px`-bordered close button in the flyout header (default `false`).
    #[prop(default)]
    pub show_close_button: Prop<bool>,
    /// Custom flyout content.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Flyout`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FlyoutEvent {
    /// Emitted when the flyout requests to change its `open` state.
    #[args(open)]
    OpenChange(bool),
    /// Emitted when the flyout is dismissed.
    Close,
}

/// Windows 8.1 / WP8.1 `Flyout` (`Windows.UI.Xaml.Controls.Flyout`): light-dismiss
/// `PhoneChromeBrush` surface docked to any viewport edge or filling the safe area,
/// styled with `2px` `control_border`, `0px` corners, and escalator motion.
#[component]
pub fn Flyout(props: FlyoutProps, cx: Scope<FlyoutEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let presence = WpPresence::new(move || props.open.get(), 180.0, tokens::DURATION_FAST);

    let dismiss = move || {
        if presence.closing.get_untracked() {
            return;
        }
        cx.emit(FlyoutEvent::Close);
        cx.emit(FlyoutEvent::OpenChange(false));
    };

    when(
        move || presence.mounted.get(),
        move || {
            let placement_prop = props.placement;
            let panel_motion = drive_presence_motion(
                presence,
                move || flyout_enter_motion(placement_prop.get_untracked()),
                move || flyout_exit_motion(placement_prop.get_untracked()),
            );

            overlay()
                .absolute()
                .inset_0()
                .role(AccessibilityRole::Dialog)
                .label(move || {
                    props
                        .title
                        .get()
                        .unwrap_or_else(|| SharedString::from("Flyout"))
                })
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if props.light_dismiss.get_untracked() {
                        dismiss();
                    }
                })
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .label("Dismiss flyout")
                        .bg(move || t.scrim())
                        .bind_opacity(&presence.progress)
                        .pointer_events(move || presence.pointer_events())
                        .focusable(false)
                        .on_press(move || {
                            if props.light_dismiss.get_untracked() {
                                dismiss();
                            }
                        }),
                )
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .pointer_events(move || passthrough_pointer_events(presence))
                        .style_when(
                            move || matches!(placement_prop.get(), FlyoutPlacement::Top),
                            |s| s.flex_col().justify_start().items_stretch(),
                        )
                        .style_when(
                            move || matches!(placement_prop.get(), FlyoutPlacement::Bottom),
                            |s| {
                                s.flex_col()
                                    .justify_end()
                                    .items_stretch()
                                    .pb(move || ime_bottom_inset(0.0))
                            },
                        )
                        .style_when(
                            move || matches!(placement_prop.get(), FlyoutPlacement::Left),
                            |s| s.flex_row().justify_start().items_stretch(),
                        )
                        .style_when(
                            move || matches!(placement_prop.get(), FlyoutPlacement::Right),
                            |s| s.flex_row().justify_end().items_stretch(),
                        )
                        .style_when(
                            move || matches!(placement_prop.get(), FlyoutPlacement::Full),
                            |s| s.flex_col().justify_start().items_stretch(),
                        )
                        .child(
                            reset_inherited(view())
                                .bind_motion(&panel_motion)
                                .pointer_events(move || presence.pointer_events())
                                .bg(move || t.chrome())
                                .text_color(move || t.foreground())
                                .rounded(px(tokens::RADIUS))
                                .border(px(tokens::BORDER))
                                .border_color(move || t.control_border())
                                .flex_col()
                                .gap(px(tokens::SPACE_3))
                                .style_when(
                                    move || matches!(placement_prop.get(), FlyoutPlacement::Top),
                                    |s| {
                                        s.w_full()
                                            .pt(move || safe_top(tokens::SPACE_4))
                                            .pb(px(tokens::SPACE_4))
                                            .pl(move || safe_left(tokens::SPACE_4))
                                            .pr(move || safe_right(tokens::SPACE_4))
                                    },
                                )
                                .style_when(
                                    move || matches!(placement_prop.get(), FlyoutPlacement::Bottom),
                                    |s| {
                                        s.w_full()
                                            .pt(px(tokens::SPACE_4))
                                            .pb(move || safe_bottom(tokens::SPACE_4))
                                            .pl(move || safe_left(tokens::SPACE_4))
                                            .pr(move || safe_right(tokens::SPACE_4))
                                    },
                                )
                                .style_when(
                                    move || {
                                        matches!(
                                            placement_prop.get(),
                                            FlyoutPlacement::Left | FlyoutPlacement::Right
                                        )
                                    },
                                    |s| {
                                        s.h_full()
                                            .w(px(300.0))
                                            .max_w(relative(0.86))
                                            .pt(move || safe_top(tokens::SPACE_4))
                                            .pb(move || safe_bottom(tokens::SPACE_4))
                                            .pl(move || safe_left(tokens::SPACE_4))
                                            .pr(move || safe_right(tokens::SPACE_4))
                                    },
                                )
                                .style_when(
                                    move || matches!(placement_prop.get(), FlyoutPlacement::Full),
                                    |s| {
                                        s.size_full()
                                            .pt(move || safe_top(tokens::SPACE_6))
                                            .pb(move || safe_bottom(tokens::SPACE_6))
                                            .pl(move || safe_left(tokens::SPACE_6))
                                            .pr(move || safe_right(tokens::SPACE_6))
                                    },
                                )
                                .child(dynamic(move || {
                                    let has_title = props
                                        .title
                                        .with(|v| v.as_ref().is_some_and(|s| !s.is_empty()));
                                    let has_close = props.show_close_button.get();
                                    (has_title || has_close).then(move || {
                                        view()
                                            .w_full()
                                            .flex_row()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(tokens::SPACE_3))
                                            .child(
                                                view().flex_1().min_w(px(0.0)).child(
                                                    has_title.then(move || {
                                                        title(text(move || {
                                                            props.title.get().unwrap_or_default()
                                                        }))
                                                        .text_color(move || t.foreground())
                                                    }),
                                                ),
                                            )
                                            .child(has_close.then(move || {
                                                wp_flyout_close_button(t, "Close", dismiss)
                                            }))
                                            .into_element()
                                    })
                                }))
                                .child(
                                    wp_scroll()
                                        .w_full()
                                        .style_when(
                                            move || {
                                                matches!(
                                                    placement_prop.get(),
                                                    FlyoutPlacement::Full
                                                        | FlyoutPlacement::Left
                                                        | FlyoutPlacement::Right
                                                )
                                            },
                                            |s| s.flex_1().min_h(px(0.0)),
                                        )
                                        .style_when(
                                            move || {
                                                matches!(
                                                    placement_prop.get(),
                                                    FlyoutPlacement::Top | FlyoutPlacement::Bottom
                                                )
                                            },
                                            |s| s.max_h(px(460.0)),
                                        )
                                        .child(
                                            view()
                                                .w_full()
                                                .flex_col()
                                                .gap(px(tokens::SPACE_2))
                                                .child(props.children),
                                        ),
                                ),
                        ),
                )
        },
    )
}

// ===========================================================================
// 3. MenuFlyout Family (Windows.UI.Xaml.Controls.MenuFlyout)
// ===========================================================================

#[derive(Clone)]
struct MenuFlyoutContext {
    dismiss: Rc<dyn Fn()>,
}

/// Props of [`MenuFlyout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuFlyoutProps {
    /// Controls whether the menu flyout is open (`false` by default).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Viewport edge placement (`top`, `bottom`, `left`, `right`, `full`; default `bottom`).
    #[prop(default)]
    pub placement: Prop<FlyoutPlacement>,
    /// Optional uppercase Metro header label at the top of the menu.
    pub title: Prop<Option<SharedString>>,
    /// Dismisses on outside tap or Escape when `true` (default `true`).
    #[prop(default = true)]
    pub light_dismiss: Prop<bool>,
    /// Menu children ([`MenuFlyoutItem`], [`ToggleMenuFlyoutItem`], [`MenuFlyoutSeparator`], [`MenuFlyoutSubItem`]).
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`MenuFlyout`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuFlyoutEvent {
    /// Emitted when the menu flyout requests to change its `open` state.
    #[args(open)]
    OpenChange(bool),
    /// Emitted when the menu flyout closes.
    Close,
}

/// Windows 8.1 / WP8.1 `MenuFlyout` (`Windows.UI.Xaml.Controls.MenuFlyout`):
/// light-dismiss Metro menu surface that propagates an auto-close callback to
/// [`MenuFlyoutItem`], [`ToggleMenuFlyoutItem`], and nested [`MenuFlyoutSubItem`]
/// children via context.
#[component]
pub fn MenuFlyout(props: MenuFlyoutProps, cx: Scope<MenuFlyoutEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let presence = WpPresence::new(move || props.open.get(), 180.0, tokens::DURATION_FAST);

    let dismiss: Rc<dyn Fn()> = Rc::new(move || {
        if presence.closing.get_untracked() {
            return;
        }
        cx.emit(MenuFlyoutEvent::Close);
        cx.emit(MenuFlyoutEvent::OpenChange(false));
    });

    provide_context(MenuFlyoutContext {
        dismiss: dismiss.clone(),
    });

    when(
        move || presence.mounted.get(),
        move || {
            let placement_prop = props.placement;
            let panel_motion = drive_presence_motion(
                presence,
                move || flyout_enter_motion(placement_prop.get_untracked()),
                move || flyout_exit_motion(placement_prop.get_untracked()),
            );
            let cancel_dismiss = dismiss.clone();
            let scrim_dismiss = dismiss.clone();

            overlay()
                .absolute()
                .inset_0()
                .role(AccessibilityRole::Menu)
                .label(move || {
                    props
                        .title
                        .get()
                        .unwrap_or_else(|| SharedString::from("Menu flyout"))
                })
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if props.light_dismiss.get_untracked() {
                        cancel_dismiss();
                    }
                })
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .label("Dismiss menu flyout")
                        .bg(move || t.scrim())
                        .bind_opacity(&presence.progress)
                        .pointer_events(move || presence.pointer_events())
                        .focusable(false)
                        .on_press(move || {
                            if props.light_dismiss.get_untracked() {
                                scrim_dismiss();
                            }
                        }),
                )
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .pointer_events(move || passthrough_pointer_events(presence))
                        .style_when(
                            move || matches!(placement_prop.get(), FlyoutPlacement::Top),
                            |s| s.flex_col().justify_start().items_stretch(),
                        )
                        .style_when(
                            move || matches!(placement_prop.get(), FlyoutPlacement::Bottom),
                            |s| s.flex_col().justify_end().items_stretch(),
                        )
                        .style_when(
                            move || matches!(placement_prop.get(), FlyoutPlacement::Left),
                            |s| s.flex_row().justify_start().items_stretch(),
                        )
                        .style_when(
                            move || matches!(placement_prop.get(), FlyoutPlacement::Right),
                            |s| s.flex_row().justify_end().items_stretch(),
                        )
                        .style_when(
                            move || matches!(placement_prop.get(), FlyoutPlacement::Full),
                            |s| s.flex_col().justify_start().items_stretch(),
                        )
                        .child(
                            reset_inherited(view())
                                .bind_motion(&panel_motion)
                                .pointer_events(move || presence.pointer_events())
                                .bg(move || t.chrome())
                                .text_color(move || t.foreground())
                                .rounded(px(tokens::RADIUS))
                                .border(px(tokens::BORDER))
                                .border_color(move || t.control_border())
                                .flex_col()
                                .style_when(
                                    move || matches!(placement_prop.get(), FlyoutPlacement::Top),
                                    |s| {
                                        s.w_full()
                                            .pt(move || safe_top(tokens::SPACE_2))
                                            .pb(px(tokens::SPACE_2))
                                    },
                                )
                                .style_when(
                                    move || matches!(placement_prop.get(), FlyoutPlacement::Bottom),
                                    |s| {
                                        s.w_full()
                                            .pt(px(tokens::SPACE_2))
                                            .pb(move || safe_bottom(tokens::SPACE_2))
                                    },
                                )
                                .style_when(
                                    move || {
                                        matches!(
                                            placement_prop.get(),
                                            FlyoutPlacement::Left | FlyoutPlacement::Right
                                        )
                                    },
                                    |s| {
                                        s.h_full()
                                            .w(px(280.0))
                                            .max_w(relative(0.84))
                                            .pt(move || safe_top(tokens::SPACE_2))
                                            .pb(move || safe_bottom(tokens::SPACE_2))
                                    },
                                )
                                .style_when(
                                    move || matches!(placement_prop.get(), FlyoutPlacement::Full),
                                    |s| {
                                        s.size_full()
                                            .pt(move || safe_top(tokens::SPACE_4))
                                            .pb(move || safe_bottom(tokens::SPACE_4))
                                    },
                                )
                                .child(dynamic(move || {
                                    props
                                        .title
                                        .get()
                                        .filter(|s| !s.is_empty())
                                        .map(|hdr| {
                                            kicker(text(hdr))
                                                .px(px(tokens::SPACE_4))
                                                .py(px(tokens::SPACE_2))
                                                .text_color(move || t.subtle())
                                                .into_element()
                                        })
                                }))
                                .child(
                                    wp_scroll()
                                        .w_full()
                                        .style_when(
                                            move || {
                                                matches!(
                                                    placement_prop.get(),
                                                    FlyoutPlacement::Full
                                                        | FlyoutPlacement::Left
                                                        | FlyoutPlacement::Right
                                                )
                                            },
                                            |s| s.flex_1().min_h(px(0.0)),
                                        )
                                        .style_when(
                                            move || {
                                                matches!(
                                                    placement_prop.get(),
                                                    FlyoutPlacement::Top | FlyoutPlacement::Bottom
                                                )
                                            },
                                            |s| s.max_h(px(420.0)),
                                        )
                                        .child(view().w_full().flex_col().child(props.children)),
                                ),
                        ),
                )
        },
    )
}

/// Props of [`MenuFlyoutItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuFlyoutItemProps {
    /// Visible item label text.
    pub label: Prop<SharedString>,
    /// Optional leading Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Optional trailing keyboard shortcut hint (e.g. `"Ctrl+C"`).
    pub shortcut: Prop<Option<SharedString>>,
    /// Disables clicking this menu item when `true` (default `false`).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Highlights this item with the `danger` semantic brush (default `false`).
    #[prop(default)]
    pub destructive: Prop<bool>,
}

/// Events emitted by [`MenuFlyoutItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuFlyoutItemEvent {
    /// Emitted when the item is clicked.
    Click,
}

/// Actionable command item inside a [`MenuFlyout`]; clicking emits [`MenuFlyoutItemEvent::Click`]
/// and automatically closes the enclosing [`MenuFlyout`].
#[component]
pub fn MenuFlyoutItem(
    props: MenuFlyoutItemProps,
    cx: Scope<MenuFlyoutItemEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let flyout_ctx = use_context::<MenuFlyoutContext>();
    let disabled = props.disabled;
    let destructive = props.destructive;

    transition_colors(view())
        .role(AccessibilityRole::Menuitem)
        .label(props.label)
        .focusable(move || !disabled.get())
        .disabled(disabled)
        .cursor(move || {
            if disabled.get() {
                Cursor::Default
            } else {
                Cursor::Pointer
            }
        })
        .w_full()
        .min_h(px(tokens::TOUCH_TARGET))
        .px(px(tokens::SPACE_4))
        .py(px(tokens::SPACE_2))
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_3))
        .text_color(move || {
            if destructive.get() {
                t.danger()
            } else {
                t.foreground()
            }
        })
        .hover(move |s| {
            s.bg(move || {
                if disabled.get() {
                    AdaptiveColor::TRANSPARENT
                } else if destructive.get() {
                    t.danger().opacity(0.14)
                } else {
                    t.accent()
                }
            })
            .text_color(move || {
                if disabled.get() {
                    t.foreground()
                } else if destructive.get() {
                    t.danger()
                } else {
                    t.on_accent()
                }
            })
        })
        .active(move |s| {
            press_tilt(s, move || disabled.get())
                .bg(move || {
                    if disabled.get() {
                        AdaptiveColor::TRANSPARENT
                    } else if destructive.get() {
                        t.danger()
                    } else {
                        t.accent_dark()
                    }
                })
                .text_color(move || {
                    if disabled.get() {
                        t.foreground()
                    } else {
                        t.on_accent()
                    }
                })
        })
        .disabled_style(|s| s.opacity(0.4))
        .on_press(move || {
            if disabled.get_untracked() {
                return;
            }
            trigger_haptic(WpHaptic::Selection);
            cx.emit(MenuFlyoutItemEvent::Click);
            if let Some(ctx) = &flyout_ctx {
                (ctx.dismiss)();
            }
        })
        .child(dynamic(move || {
            props
                .icon
                .get()
                .map(|ic| icon(ic).size(px(16.0)).into_element())
        }))
        .child(body(text(props.label)).flex_1().min_w(px(0.0)).number_of_lines(1))
        .child(dynamic(move || {
            props.shortcut.get().map(|sc| {
                caption(text(sc))
                    .font_family(tokens::font_mono())
                    .text_color(move || t.subtle())
                    .into_element()
            })
        }))
}

/// Props of [`ToggleMenuFlyoutItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleMenuFlyoutItemProps {
    /// Visible item label text.
    pub label: Prop<SharedString>,
    /// Controlled checked state (`false` by default).
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Optional icon rendered alongside the checkmark indicator.
    pub icon: Prop<Option<IconName>>,
    /// Disables toggling when `true` (default `false`).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Automatically closes the parent [`MenuFlyout`] when toggled (default `true`).
    #[prop(default = true)]
    pub close_on_select: Prop<bool>,
}

/// Events emitted by [`ToggleMenuFlyoutItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleMenuFlyoutItemEvent {
    /// Emitted with the newly toggled boolean checked state.
    #[args(checked)]
    Change(bool),
}

/// Checkable toggle item inside a [`MenuFlyout`] rendering a leading Metro
/// checkmark indicator and emitting [`ToggleMenuFlyoutItemEvent::Change`].
#[component]
pub fn ToggleMenuFlyoutItem(
    props: ToggleMenuFlyoutItemProps,
    cx: Scope<ToggleMenuFlyoutItemEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let flyout_ctx = use_context::<MenuFlyoutContext>();
    let disabled = props.disabled;
    let checked = props.checked;

    transition_colors(view())
        .role(AccessibilityRole::MenuItemCheckbox)
        .label(props.label)
        .focusable(move || !disabled.get())
        .disabled(disabled)
        .accessibility_state(move || AccessibilityState {
            checked: Some(if checked.get() {
                Checked::True
            } else {
                Checked::False
            }),
            disabled: disabled.get(),
            ..AccessibilityState::default()
        })
        .cursor(move || {
            if disabled.get() {
                Cursor::Default
            } else {
                Cursor::Pointer
            }
        })
        .w_full()
        .min_h(px(tokens::TOUCH_TARGET))
        .px(px(tokens::SPACE_4))
        .py(px(tokens::SPACE_2))
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_3))
        .text_color(move || t.foreground())
        .hover(move |s| {
            s.bg(move || {
                if disabled.get() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    t.accent()
                }
            })
            .text_color(move || {
                if disabled.get() {
                    t.foreground()
                } else {
                    t.on_accent()
                }
            })
        })
        .active(move |s| {
            press_tilt(s, move || disabled.get())
                .bg(move || {
                    if disabled.get() {
                        AdaptiveColor::TRANSPARENT
                    } else {
                        t.accent_dark()
                    }
                })
                .text_color(move || {
                    if disabled.get() {
                        t.foreground()
                    } else {
                        t.on_accent()
                    }
                })
        })
        .disabled_style(|s| s.opacity(0.4))
        .on_press(move || {
            if disabled.get_untracked() {
                return;
            }
            let next = !checked.get_untracked();
            trigger_haptic(WpHaptic::Selection);
            cx.emit(ToggleMenuFlyoutItemEvent::Change(next));
            if props.close_on_select.get_untracked()
                && let Some(ctx) = &flyout_ctx
            {
                (ctx.dismiss)();
            }
        })
        .child(
            view()
                .size(px(18.0))
                .border(px(tokens::BORDER))
                .border_color(move || {
                    if checked.get() {
                        t.accent()
                    } else {
                        t.control_border()
                    }
                })
                .bg(move || {
                    if checked.get() {
                        t.accent()
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                })
                .text_color(move || t.on_accent())
                .items_center()
                .justify_center()
                .child(dynamic(move || {
                    checked
                        .get()
                        .then(|| icon(IconName::Check).size(px(12.0)))
                })),
        )
        .child(dynamic(move || {
            props
                .icon
                .get()
                .map(|ic| icon(ic).size(px(16.0)).into_element())
        }))
        .child(body(text(props.label)).flex_1().min_w(px(0.0)).number_of_lines(1))
}

/// Hairline `1px` horizontal divider inside a [`MenuFlyout`].
#[component]
pub fn MenuFlyoutSeparator() -> impl IntoElement {
    let t = scoped_theme();
    view()
        .w_full()
        .h(px(tokens::HAIRLINE))
        .my(px(tokens::SPACE_1))
        .bg(move || t.border())
}

/// Props of [`MenuFlyoutSubItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuFlyoutSubItemProps {
    /// Submenu header label.
    pub label: Prop<SharedString>,
    /// Optional leading Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Disables expanding the submenu when `true` (default `false`).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Whether the submenu starts expanded (`false` by default).
    #[prop(default)]
    pub default_expanded: Prop<bool>,
    /// Nested menu items revealed when expanded.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Expandable nested submenu row inside a [`MenuFlyout`] with directional
/// chevron indicator and indented Metro accent cascade.
#[component]
pub fn MenuFlyoutSubItem(props: MenuFlyoutSubItemProps) -> impl IntoElement {
    let t = scoped_theme();
    let expanded = signal(props.default_expanded.get_untracked());
    let disabled = props.disabled;

    view()
        .w_full()
        .flex_col()
        .child(
            transition_colors(view())
                .role(AccessibilityRole::Menuitem)
                .label(props.label)
                .focusable(move || !disabled.get())
                .disabled(disabled)
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(expanded.get()),
                    has_popup: true,
                    disabled: disabled.get(),
                    ..AccessibilityState::default()
                })
                .cursor(move || {
                    if disabled.get() {
                        Cursor::Default
                    } else {
                        Cursor::Pointer
                    }
                })
                .w_full()
                .min_h(px(tokens::TOUCH_TARGET))
                .px(px(tokens::SPACE_4))
                .py(px(tokens::SPACE_2))
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_3))
                .text_color(move || t.foreground())
                .hover(move |s| {
                    s.bg(move || {
                        if disabled.get() {
                            AdaptiveColor::TRANSPARENT
                        } else {
                            t.foreground().opacity(0.08)
                        }
                    })
                })
                .active(move |s| press_tilt(s, move || disabled.get()))
                .disabled_style(|s| s.opacity(0.4))
                .on_press(move || {
                    if disabled.get_untracked() {
                        return;
                    }
                    trigger_haptic(WpHaptic::Selection);
                    expanded.set(!expanded.get_untracked());
                })
                .child(dynamic(move || {
                    props
                        .icon
                        .get()
                        .map(|ic| icon(ic).size(px(16.0)).into_element())
                }))
                .child(body(text(props.label)).flex_1().min_w(px(0.0)).number_of_lines(1))
                .child(dynamic(move || {
                    icon(if expanded.get() {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    })
                    .size(px(14.0))
                    .text_color(move || t.subtle())
                })),
        )
        .child(when(
            move || expanded.get(),
            move || {
                view()
                    .w_full()
                    .pl(px(tokens::SPACE_4))
                    .bg(move || t.surface())
                    .border_l(px(tokens::ACCENT_BAR))
                    .border_color(move || t.accent())
                    .flex_col()
                    .child(props.children)
            },
        ))
}

// ===========================================================================
// 4. DatePickerFlyout & TimePickerFlyout (WP8.1 / WinRT Standalone Flyouts)
// ===========================================================================

fn clamp_flyout_date(year: i32, month: u32, day: u32, min_year: i32, max_year: i32) -> (i32, u32, u32) {
    let hi = max_year.max(min_year);
    let y = year.clamp(min_year, hi);
    let m = month.clamp(1, 12);
    let max_d = days_in_month(y, m);
    let d = day.clamp(1, max_d);
    (y, m, d)
}

/// Props of [`DatePickerFlyout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerFlyoutProps {
    /// Controls whether the date picker flyout is open (`false` by default).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Optional header title (defaults to `"CHOOSE DATE"` uppercase kicker).
    pub title: Prop<Option<SharedString>>,
    /// Initial year loaded when the flyout opens (default `2025`).
    #[prop(default = 2025)]
    pub year: Prop<i32>,
    /// Initial month (`1..=12`) loaded when the flyout opens (default `1`).
    #[prop(default = 1)]
    pub month: Prop<u32>,
    /// Initial day (`1..=31`) loaded when the flyout opens (default `1`).
    #[prop(default = 1)]
    pub day: Prop<u32>,
    /// Earliest selectable year (default `1900`).
    #[prop(default = 1900)]
    pub min_year: Prop<i32>,
    /// Latest selectable year (default `2100`).
    #[prop(default = 2100)]
    pub max_year: Prop<i32>,
}

/// Events emitted by [`DatePickerFlyout`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DatePickerFlyoutEvent {
    /// Emitted when the user confirms a date, formatted as ISO `"YYYY-MM-DD"`.
    #[args(date)]
    Confirm(SharedString),
    /// Emitted when the user cancels without confirming.
    Cancel,
    /// Emitted when the flyout requests to update its `open` state.
    #[args(open)]
    OpenChange(bool),
}

/// Windows Phone 8.1 / WinRT standalone `DatePickerFlyout`: trigger-free full-screen
/// 3-column Metro drum selector (Month / Day / Year with leap-year handling) and
/// bottom WP AppBar confirm/cancel circular actions.
#[component]
pub fn DatePickerFlyout(
    props: DatePickerFlyoutProps,
    cx: Scope<DatePickerFlyoutEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let (init_y, init_m, init_d) = clamp_flyout_date(
        props.year.get_untracked(),
        props.month.get_untracked(),
        props.day.get_untracked(),
        props.min_year.get_untracked(),
        props.max_year.get_untracked(),
    );
    let draft_year = signal(init_y);
    let draft_month = signal(init_m);
    let draft_day = signal(init_d);
    let prev_open = signal(false);

    effect(move || {
        let cur_open = props.open.get();
        if cur_open && !prev_open.get_untracked() {
            let (y, m, d) = clamp_flyout_date(
                props.year.get_untracked(),
                props.month.get_untracked(),
                props.day.get_untracked(),
                props.min_year.get_untracked(),
                props.max_year.get_untracked(),
            );
            draft_year.set(y);
            draft_month.set(m);
            draft_day.set(d);
        }
        prev_open.set(cur_open);
    });

    let presence = WpPresence::new(move || props.open.get(), 180.0, tokens::DURATION_FAST);

    let cancel_pick = move || {
        if presence.closing.get_untracked() {
            return;
        }
        cx.emit(DatePickerFlyoutEvent::Cancel);
        cx.emit(DatePickerFlyoutEvent::OpenChange(false));
    };

    let confirm_pick = move || {
        if presence.closing.get_untracked() {
            return;
        }
        let (y, m, d) = clamp_flyout_date(
            draft_year.get_untracked(),
            draft_month.get_untracked(),
            draft_day.get_untracked(),
            props.min_year.get_untracked(),
            props.max_year.get_untracked(),
        );
        let iso: SharedString = format!("{y:04}-{m:02}-{d:02}").into();
        cx.emit(DatePickerFlyoutEvent::Confirm(iso));
        cx.emit(DatePickerFlyoutEvent::OpenChange(false));
    };

    let step_month = move |delta: i32| {
        let cur = draft_month.get_untracked() as i32 - 1;
        let next = (cur + delta).rem_euclid(12) as u32 + 1;
        draft_month.set(next);
        let max_d = days_in_month(draft_year.get_untracked(), next);
        if draft_day.get_untracked() > max_d {
            draft_day.set(max_d);
        }
    };

    let step_day = move |delta: i32| {
        let max_d = days_in_month(draft_year.get_untracked(), draft_month.get_untracked()) as i32;
        let cur = draft_day.get_untracked() as i32 - 1;
        let next = (cur + delta).rem_euclid(max_d) as u32 + 1;
        draft_day.set(next);
    };

    let step_year = move |delta: i32| {
        let lo = props.min_year.get_untracked();
        let hi = props.max_year.get_untracked().max(lo);
        let span = (hi - lo + 1).max(1);
        let cur = draft_year.get_untracked() - lo;
        let next = lo + (cur + delta).rem_euclid(span);
        draft_year.set(next);
        let max_d = days_in_month(next, draft_month.get_untracked());
        if draft_day.get_untracked() > max_d {
            draft_day.set(max_d);
        }
    };

    when(
        move || presence.mounted.get(),
        move || {
            let panel_motion = drive_presence_motion(
                presence,
                || escalator_in(true),
                || escalator_out(true),
            );
            overlay()
                .absolute()
                .inset_0()
                .role(AccessibilityRole::Dialog)
                .label(move || {
                    props
                        .title
                        .get()
                        .unwrap_or_else(|| SharedString::from("CHOOSE DATE"))
                })
                .pointer_events(move || presence.pointer_events())
                .on_cancel(cancel_pick)
                .child(
                    reset_inherited(view())
                        .size_full()
                        .bind_motion(&panel_motion)
                        .pointer_events(move || presence.pointer_events())
                        .pt(move || px(safe_area().top.0))
                        .pb(move || px(safe_area().bottom.0))
                        .pl(move || safe_left(0.0))
                        .pr(move || safe_right(0.0))
                        .flex_col()
                        .bg(move || t.background())
                        .text_color(move || t.foreground())
                        .child(
                            view()
                                .flex_1()
                                .flex_col()
                                .p(px(tokens::SPACE_6))
                                .gap(px(tokens::SPACE_4))
                                .child(
                                    kicker(text(move || {
                                        props
                                            .title
                                            .get()
                                            .filter(|s| !s.is_empty())
                                            .unwrap_or_else(|| SharedString::from("CHOOSE DATE"))
                                    }))
                                    .text_color(move || t.foreground()),
                                )
                                .child(
                                    title(text(move || {
                                        let (y, m, d) = clamp_flyout_date(
                                            draft_year.get(),
                                            draft_month.get(),
                                            draft_day.get(),
                                            props.min_year.get(),
                                            props.max_year.get(),
                                        );
                                        NaiveDate::from_ymd_opt(y, m, d)
                                            .map(|nd| {
                                                SharedString::from(
                                                    nd.format("%A, %b %-d, %Y").to_string(),
                                                )
                                            })
                                            .unwrap_or_else(|| {
                                                SharedString::from(format!("{y:04}-{m:02}-{d:02}"))
                                            })
                                    }))
                                    .tabular_nums()
                                    .text_color(move || t.accent()),
                                )
                                .child(
                                    view()
                                        .flex_1()
                                        .flex_row()
                                        .items_center()
                                        .justify_center()
                                        .gap(px(tokens::SPACE_3))
                                        .child(metro_loop_column(
                                            t,
                                            move || {
                                                let m = ((draft_month.get() as i32 - 2)
                                                    .rem_euclid(12)
                                                    + 1)
                                                    as u32;
                                                crate::format_month_short(m).into()
                                            },
                                            move || format!("{:02}", draft_month.get()).into(),
                                            move || {
                                                crate::format_month_full(draft_month.get()).into()
                                            },
                                            move || {
                                                let m = ((draft_month.get() as i32).rem_euclid(12)
                                                    + 1)
                                                    as u32;
                                                crate::format_month_short(m).into()
                                            },
                                            move || step_month(-1),
                                            move || step_month(1),
                                            "month",
                                        ))
                                        .child(metro_loop_column(
                                            t,
                                            move || {
                                                let max_d = days_in_month(
                                                    draft_year.get(),
                                                    draft_month.get(),
                                                )
                                                    as i32;
                                                let prev =
                                                    (draft_day.get() as i32 - 2).rem_euclid(max_d)
                                                        + 1;
                                                format!("{prev:02}").into()
                                            },
                                            move || format!("{:02}", draft_day.get()).into(),
                                            move || {
                                                let (y, m, d) = clamp_flyout_date(
                                                    draft_year.get(),
                                                    draft_month.get(),
                                                    draft_day.get(),
                                                    props.min_year.get(),
                                                    props.max_year.get(),
                                                );
                                                NaiveDate::from_ymd_opt(y, m, d)
                                                    .map(|nd| {
                                                        SharedString::from(
                                                            crate::format_weekday_full(
                                                                nd.weekday().num_days_from_sunday()
                                                                    as usize,
                                                            ),
                                                        )
                                                    })
                                                    .unwrap_or_default()
                                            },
                                            move || {
                                                let max_d = days_in_month(
                                                    draft_year.get(),
                                                    draft_month.get(),
                                                )
                                                    as i32;
                                                let next =
                                                    (draft_day.get() as i32).rem_euclid(max_d) + 1;
                                                format!("{next:02}").into()
                                            },
                                            move || step_day(-1),
                                            move || step_day(1),
                                            "day",
                                        ))
                                        .child(metro_loop_column(
                                            t,
                                            move || {
                                                let lo = props.min_year.get();
                                                let hi = props.max_year.get().max(lo);
                                                let span = (hi - lo + 1).max(1);
                                                let prev = lo
                                                    + (draft_year.get() - lo - 1).rem_euclid(span);
                                                prev.to_string().into()
                                            },
                                            move || draft_year.get().to_string().into(),
                                            move || SharedString::from("year"),
                                            move || {
                                                let lo = props.min_year.get();
                                                let hi = props.max_year.get().max(lo);
                                                let span = (hi - lo + 1).max(1);
                                                let next = lo
                                                    + (draft_year.get() - lo + 1).rem_euclid(span);
                                                next.to_string().into()
                                            },
                                            move || step_year(-1),
                                            move || step_year(1),
                                            "year",
                                        )),
                                ),
                        )
                        .child(
                            view()
                                .w_full()
                                .h(px(tokens::APPBAR_H))
                                .border_t(px(tokens::HAIRLINE))
                                .border_color(move || t.border())
                                .bg(move || t.chrome())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .gap(px(tokens::SPACE_6))
                                .child(metro_appbar_circle_button(
                                    t,
                                    IconName::Check,
                                    || crate::wp_text("done"),
                                    confirm_pick,
                                ))
                                .child(metro_appbar_circle_button(
                                    t,
                                    IconName::Close,
                                    || crate::wp_text("cancel"),
                                    cancel_pick,
                                )),
                        ),
                )
        },
    )
}

/// Props of [`TimePickerFlyout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimePickerFlyoutProps {
    /// Controls whether the time picker flyout is open (`false` by default).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Optional header title (defaults to `"CHOOSE TIME"` uppercase kicker).
    pub title: Prop<Option<SharedString>>,
    /// Initial 24-hour clock hour (`0..=23`) loaded when opening (default `9`).
    #[prop(default = 9)]
    pub hour: Prop<u32>,
    /// Initial minute (`0..=59`) loaded when opening (default `0`).
    #[prop(default)]
    pub minute: Prop<u32>,
    /// Uses 24-hour clock without an AM/PM column when `true` (default `false`).
    #[prop(default)]
    pub use_24_hour: Prop<bool>,
    /// Minute stepping increment (`1..=30`, default `1`).
    #[prop(default = 1)]
    pub minute_increment: Prop<u32>,
}

/// Events emitted by [`TimePickerFlyout`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimePickerFlyoutEvent {
    /// Emitted when the user confirms a time, formatted as 24-hour `"HH:MM"`.
    #[args(time)]
    Confirm(SharedString),
    /// Emitted when the user cancels without confirming.
    Cancel,
    /// Emitted when the flyout requests to update its `open` state.
    #[args(open)]
    OpenChange(bool),
}

/// Windows Phone 8.1 / WinRT standalone `TimePickerFlyout`: trigger-free
/// full-screen Metro Hour / Minute / optional AM-PM drum selector with bottom
/// WP AppBar confirm/cancel circular actions.
#[component]
pub fn TimePickerFlyout(
    props: TimePickerFlyoutProps,
    cx: Scope<TimePickerFlyoutEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let draft_hour24 = signal(props.hour.get_untracked() % 24);
    let draft_minute = signal(props.minute.get_untracked() % 60);
    let prev_open = signal(false);

    effect(move || {
        let cur_open = props.open.get();
        if cur_open && !prev_open.get_untracked() {
            draft_hour24.set(props.hour.get_untracked() % 24);
            draft_minute.set(props.minute.get_untracked() % 60);
        }
        prev_open.set(cur_open);
    });

    let presence = WpPresence::new(move || props.open.get(), 180.0, tokens::DURATION_FAST);

    let cancel_pick = move || {
        if presence.closing.get_untracked() {
            return;
        }
        cx.emit(TimePickerFlyoutEvent::Cancel);
        cx.emit(TimePickerFlyoutEvent::OpenChange(false));
    };

    let confirm_pick = move || {
        if presence.closing.get_untracked() {
            return;
        }
        let h = draft_hour24.get_untracked() % 24;
        let m = draft_minute.get_untracked() % 60;
        let formatted: SharedString = format!("{h:02}:{m:02}").into();
        cx.emit(TimePickerFlyoutEvent::Confirm(formatted));
        cx.emit(TimePickerFlyoutEvent::OpenChange(false));
    };

    let step_hour = move |delta: i32| {
        if props.use_24_hour.get_untracked() {
            let cur = draft_hour24.get_untracked() as i32;
            draft_hour24.set((cur + delta).rem_euclid(24) as u32);
        } else {
            let h24 = draft_hour24.get_untracked();
            let pm = h24 >= 12;
            let h12 = (h24 % 12) as i32;
            let next_h12 = (h12 + delta).rem_euclid(12) as u32;
            draft_hour24.set(next_h12 + if pm { 12 } else { 0 });
        }
    };

    let step_minute = move |delta: i32| {
        let inc = props.minute_increment.get_untracked().clamp(1, 30) as i32;
        let cur = draft_minute.get_untracked() as i32;
        draft_minute.set((cur + delta * inc).rem_euclid(60) as u32);
    };

    let toggle_ampm = move || {
        let h24 = draft_hour24.get_untracked();
        draft_hour24.set(if h24 >= 12 { h24 - 12 } else { h24 + 12 });
    };

    when(
        move || presence.mounted.get(),
        move || {
            let panel_motion = drive_presence_motion(
                presence,
                || escalator_in(true),
                || escalator_out(true),
            );
            let is_12h = move || !props.use_24_hour.get();

            overlay()
                .absolute()
                .inset_0()
                .role(AccessibilityRole::Dialog)
                .label(move || {
                    props
                        .title
                        .get()
                        .unwrap_or_else(|| SharedString::from("CHOOSE TIME"))
                })
                .pointer_events(move || presence.pointer_events())
                .on_cancel(cancel_pick)
                .child(
                    reset_inherited(view())
                        .size_full()
                        .bind_motion(&panel_motion)
                        .pointer_events(move || presence.pointer_events())
                        .pt(move || px(safe_area().top.0))
                        .pb(move || px(safe_area().bottom.0))
                        .pl(move || safe_left(0.0))
                        .pr(move || safe_right(0.0))
                        .flex_col()
                        .bg(move || t.background())
                        .text_color(move || t.foreground())
                        .child(
                            view()
                                .flex_1()
                                .flex_col()
                                .p(px(tokens::SPACE_6))
                                .gap(px(tokens::SPACE_4))
                                .child(
                                    kicker(text(move || {
                                        props
                                            .title
                                            .get()
                                            .filter(|s| !s.is_empty())
                                            .unwrap_or_else(|| SharedString::from("CHOOSE TIME"))
                                    }))
                                    .text_color(move || t.foreground()),
                                )
                                .child(
                                    title(text(move || {
                                        let h = draft_hour24.get() % 24;
                                        let m = draft_minute.get() % 60;
                                        if props.use_24_hour.get() {
                                            SharedString::from(format!("{h:02}:{m:02}"))
                                        } else {
                                            let h12 = (h + 11) % 12 + 1;
                                            let mer = crate::format_meridiem(h >= 12, false);
                                            SharedString::from(format!("{h12:02}:{m:02} {mer}"))
                                        }
                                    }))
                                    .tabular_nums()
                                    .text_color(move || t.accent()),
                                )
                                .child(
                                    view()
                                        .flex_1()
                                        .flex_row()
                                        .items_center()
                                        .justify_center()
                                        .gap(px(tokens::SPACE_3))
                                        .child(metro_loop_column(
                                            t,
                                            move || {
                                                let h = draft_hour24.get() as i32;
                                                if is_12h() {
                                                    let p = ((h % 12 - 1).rem_euclid(12) + 11)
                                                        % 12
                                                        + 1;
                                                    format!("{p:02}").into()
                                                } else {
                                                    format!("{:02}", (h - 1).rem_euclid(24)).into()
                                                }
                                            },
                                            move || {
                                                let h = draft_hour24.get();
                                                if is_12h() {
                                                    let h12 = (h + 11) % 12 + 1;
                                                    format!("{h12:02}").into()
                                                } else {
                                                    format!("{h:02}").into()
                                                }
                                            },
                                            move || SharedString::from("hour"),
                                            move || {
                                                let h = draft_hour24.get() as i32;
                                                if is_12h() {
                                                    let n = ((h % 12 + 1).rem_euclid(12) + 11)
                                                        % 12
                                                        + 1;
                                                    format!("{n:02}").into()
                                                } else {
                                                    format!("{:02}", (h + 1).rem_euclid(24)).into()
                                                }
                                            },
                                            move || step_hour(-1),
                                            move || step_hour(1),
                                            "hour",
                                        ))
                                        .child(metro_loop_column(
                                            t,
                                            move || {
                                                let inc =
                                                    props.minute_increment.get().clamp(1, 30)
                                                        as i32;
                                                let p =
                                                    (draft_minute.get() as i32 - inc).rem_euclid(60);
                                                format!("{p:02}").into()
                                            },
                                            move || format!("{:02}", draft_minute.get()).into(),
                                            move || SharedString::from("minute"),
                                            move || {
                                                let inc =
                                                    props.minute_increment.get().clamp(1, 30)
                                                        as i32;
                                                let n =
                                                    (draft_minute.get() as i32 + inc).rem_euclid(60);
                                                format!("{n:02}").into()
                                            },
                                            move || step_minute(-1),
                                            move || step_minute(1),
                                            "minute",
                                        ))
                                        .child(when(is_12h, move || {
                                            let is_pm = move || draft_hour24.get() >= 12;
                                            metro_loop_column(
                                                t,
                                                move || {
                                                    crate::format_meridiem(!is_pm(), false).into()
                                                },
                                                move || {
                                                    crate::format_meridiem(is_pm(), false).into()
                                                },
                                                move || SharedString::default(),
                                                move || {
                                                    crate::format_meridiem(!is_pm(), false).into()
                                                },
                                                toggle_ampm,
                                                toggle_ampm,
                                                "period",
                                            )
                                        })),
                                ),
                        )
                        .child(
                            view()
                                .w_full()
                                .h(px(tokens::APPBAR_H))
                                .border_t(px(tokens::HAIRLINE))
                                .border_color(move || t.border())
                                .bg(move || t.chrome())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .gap(px(tokens::SPACE_6))
                                .child(metro_appbar_circle_button(
                                    t,
                                    IconName::Check,
                                    || crate::wp_text("done"),
                                    confirm_pick,
                                ))
                                .child(metro_appbar_circle_button(
                                    t,
                                    IconName::Close,
                                    || crate::wp_text("cancel"),
                                    cancel_pick,
                                )),
                        ),
                )
        },
    )
}

// ===========================================================================
// 5. TeachingTip (WinRT Contextual Onboarding Callout)
// ===========================================================================

/// Viewport placement of a [`TeachingTip`] contextual callout card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum TeachingTipPlacement {
    /// Positioned near the top of the viewport.
    Top,
    /// Positioned near the bottom of the viewport (default).
    #[default]
    Bottom,
    /// Positioned near the left edge of the viewport.
    Left,
    /// Positioned near the right edge of the viewport.
    Right,
    /// Centered in the viewport.
    Center,
}

/// Props of [`TeachingTip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TeachingTipProps {
    /// Controls whether the teaching tip is open (`false` by default).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Primary Metro heading of the teaching tip.
    pub title: Prop<SharedString>,
    /// Optional descriptive subtitle text.
    pub subtitle: Prop<Option<SharedString>>,
    /// Optional leading Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Optional primary action button label.
    pub action_label: Prop<Option<SharedString>>,
    /// Optional close button label rendered in the action row.
    pub close_label: Prop<Option<SharedString>>,
    /// Viewport placement (`top`, `bottom`, `left`, `right`, `center`; default `bottom`).
    #[prop(default)]
    pub placement: Prop<TeachingTipPlacement>,
    /// Enables dismissing by tapping outside the card or pressing Escape (default `false`).
    #[prop(default)]
    pub is_light_dismiss_enabled: Prop<bool>,
    /// Draws the classic `3px` Metro accent bar along the card's leading edge (default `true`).
    #[prop(default = true)]
    pub accent_border: Prop<bool>,
    /// Optional extra content rendered inside the teaching tip card.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`TeachingTip`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TeachingTipEvent {
    /// Emitted when the primary action button is clicked.
    ActionClick,
    /// Emitted when the teaching tip is dismissed.
    Close,
    /// Emitted when the teaching tip requests to update its `open` state.
    #[args(open)]
    OpenChange(bool),
}

/// Metro / WinRT `TeachingTip`: contextual non-modal (or optional light-dismiss)
/// onboarding card with sharp `2px` borders, `3px` `PhoneAccentBrush` accent bar,
/// optional icon/subtitle/custom body, and action/close buttons.
#[component]
pub fn TeachingTip(props: TeachingTipProps, cx: Scope<TeachingTipEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let presence = WpPresence::new(move || props.open.get(), 180.0, tokens::DURATION_FAST);

    let dismiss = move || {
        if presence.closing.get_untracked() {
            return;
        }
        cx.emit(TeachingTipEvent::Close);
        cx.emit(TeachingTipEvent::OpenChange(false));
    };

    when(
        move || presence.mounted.get(),
        move || {
            let panel_motion = drive_presence_motion(presence, popup_in, popup_out);
            let placement_prop = props.placement;
            let light_dismiss = props.is_light_dismiss_enabled;
            let is_top_accent = move || {
                matches!(
                    placement_prop.get(),
                    TeachingTipPlacement::Top | TeachingTipPlacement::Center
                )
            };

            overlay()
                .absolute()
                .inset_0()
                .role(AccessibilityRole::Dialog)
                .label(props.title)
                .pointer_events(move || {
                    if presence.closing.get() {
                        PointerEvents::None
                    } else if light_dismiss.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::BoxNone
                    }
                })
                .on_cancel(move || {
                    if light_dismiss.get_untracked() {
                        dismiss();
                    }
                })
                .child(when(light_dismiss, move || {
                    view()
                        .absolute()
                        .inset_0()
                        .label("Dismiss teaching tip")
                        .bg(move || t.scrim())
                        .bind_opacity(&presence.progress)
                        .pointer_events(move || presence.pointer_events())
                        .focusable(false)
                        .on_press(dismiss)
                }))
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .pt(move || safe_top(tokens::SPACE_4))
                        .pb(move || safe_bottom(tokens::SPACE_4))
                        .pl(move || safe_left(tokens::SPACE_4))
                        .pr(move || safe_right(tokens::SPACE_4))
                        .pointer_events(move || passthrough_pointer_events(presence))
                        .flex_col()
                        .style_when(
                            move || matches!(placement_prop.get(), TeachingTipPlacement::Top),
                            |s| s.justify_start().items_center(),
                        )
                        .style_when(
                            move || matches!(placement_prop.get(), TeachingTipPlacement::Bottom),
                            |s| s.justify_end().items_center(),
                        )
                        .style_when(
                            move || matches!(placement_prop.get(), TeachingTipPlacement::Left),
                            |s| s.justify_center().items_start(),
                        )
                        .style_when(
                            move || matches!(placement_prop.get(), TeachingTipPlacement::Right),
                            |s| s.justify_center().items_end(),
                        )
                        .style_when(
                            move || matches!(placement_prop.get(), TeachingTipPlacement::Center),
                            |s| s.justify_center().items_center(),
                        )
                        .child(
                            reset_inherited(view())
                                .bind_motion(&panel_motion)
                                .pointer_events(move || presence.pointer_events())
                                .w_full()
                                .max_w(px(360.0))
                                .bg(move || t.chrome())
                                .text_color(move || t.foreground())
                                .rounded(px(tokens::RADIUS))
                                .border(px(tokens::BORDER))
                                .border_color(move || t.control_border())
                                .overflow_hidden()
                                .style_when(is_top_accent, |s| s.flex_col())
                                .style_when(move || !is_top_accent(), |s| s.flex_row().items_stretch())
                                .child(when(props.accent_border, move || {
                                    view()
                                        .bg(move || t.accent())
                                        .flex_shrink_0()
                                        .style_when(is_top_accent, |s| {
                                            s.w_full().h(px(tokens::ACCENT_BAR))
                                        })
                                        .style_when(move || !is_top_accent(), |s| {
                                            s.w(px(tokens::ACCENT_BAR))
                                        })
                                }))
                                .child(
                                    view()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .p(px(tokens::SPACE_4))
                                        .flex_col()
                                        .gap(px(tokens::SPACE_3))
                                        .child(
                                            view()
                                                .w_full()
                                                .flex_row()
                                                .items_start()
                                                .justify_between()
                                                .gap(px(tokens::SPACE_3))
                                                .child(
                                                    view()
                                                        .flex_1()
                                                        .min_w(px(0.0))
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(tokens::SPACE_2))
                                                        .child(dynamic(move || {
                                                            props.icon.get().map(|ic| {
                                                                icon(ic)
                                                                    .size(px(20.0))
                                                                    .text_color(move || t.accent())
                                                                    .into_element()
                                                            })
                                                        }))
                                                        .child(
                                                            title(text(props.title))
                                                                .flex_1()
                                                                .min_w(px(0.0))
                                                                .text_color(move || t.foreground()),
                                                        ),
                                                )
                                                .child(dynamic(move || {
                                                    let has_footer_close = props
                                                        .close_label
                                                        .with(|v| {
                                                            v.as_ref().is_some_and(|s| !s.is_empty())
                                                        });
                                                    wp_flyout_close_button(
                                                        t,
                                                        if has_footer_close {
                                                            "Dismiss"
                                                        } else {
                                                            "Close"
                                                        },
                                                        dismiss,
                                                    )
                                                })),
                                        )
                                        .child(dynamic(move || {
                                            props
                                                .subtitle
                                                .get()
                                                .filter(|s| !s.is_empty())
                                                .map(|sub| {
                                                    body(text(sub))
                                                        .text_color(move || t.subtle())
                                                        .into_element()
                                                })
                                        }))
                                        .child(props.children)
                                        .child(dynamic(move || {
                                            let has_action = props.action_label.with(|v| {
                                                v.as_ref().is_some_and(|s| !s.is_empty())
                                            });
                                            let has_close = props.close_label.with(|v| {
                                                v.as_ref().is_some_and(|s| !s.is_empty())
                                            });
                                            (has_action || has_close).then(move || {
                                                view()
                                                    .w_full()
                                                    .pt(px(tokens::SPACE_1))
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(tokens::SPACE_2))
                                                    .child(has_action.then(move || {
                                                        wp_flyout_action_button(
                                                            t,
                                                            move || {
                                                                props
                                                                    .action_label
                                                                    .get()
                                                                    .unwrap_or_default()
                                                            },
                                                            ButtonVariant::Primary,
                                                            || false,
                                                            move || {
                                                                if presence.closing.get_untracked() {
                                                                    return;
                                                                }
                                                                play_sound(WpSound::Tap);
                                                                cx.emit(TeachingTipEvent::ActionClick);
                                                            },
                                                        )
                                                        .flex_1()
                                                    }))
                                                    .child(has_close.then(move || {
                                                        wp_flyout_action_button(
                                                            t,
                                                            move || {
                                                                props
                                                                    .close_label
                                                                    .get()
                                                                    .unwrap_or_default()
                                                            },
                                                            ButtonVariant::Default,
                                                            || false,
                                                            move || {
                                                                play_sound(WpSound::Tap);
                                                                dismiss();
                                                            },
                                                        )
                                                        .flex_1()
                                                    }))
                                                    .into_element()
                                            })
                                        })),
                                ),
                        ),
                )
        },
    )
}

// ===========================================================================
// TSX Registration
// ===========================================================================

/// Registers all Win8 / WP8.1 flyout and dialog components for TSX.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<ContentDialog>()
        .register::<Flyout>()
        .register::<MenuFlyout>()
        .register::<MenuFlyoutItem>()
        .register::<ToggleMenuFlyoutItem>()
        .register::<MenuFlyoutSeparator>()
        .register::<MenuFlyoutSubItem>()
        .register::<DatePickerFlyout>()
        .register::<TimePickerFlyout>()
        .register::<TeachingTip>();
}

// ===========================================================================
// Headless Unit Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    fn start_harness<C: Component<Props = (), Event = NoEvent>>() -> Headless {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(412.0), px(800.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<C>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();
        app
    }

    // -----------------------------------------------------------------------
    // 1. ContentDialog tests
    // -----------------------------------------------------------------------

    #[component]
    fn ContentDialogHarness() -> impl IntoElement {
        crate::init();
        let open = signal(false);
        let primary_enabled = signal(true);
        let primary_clicks = signal(0_u32);
        let secondary_clicks = signal(0_u32);
        let last_result = signal(SharedString::from("none"));
        let bg_clicks = signal(0_u32);

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .child(text(move || {
                format!(
                    "open={} p={} s={} res={} bg={}",
                    open.get(),
                    primary_clicks.get(),
                    secondary_clicks.get(),
                    last_result.get(),
                    bg_clicks.get()
                )
            }))
            .child(crate::button("OpenDialog").on_press(move || open.set(true)))
            .child(
                crate::button("DisablePrimary")
                    .on_press(move || primary_enabled.set(false)),
            )
            .child(
                crate::button("EnablePrimary")
                    .on_press(move || primary_enabled.set(true)),
            )
            .child(
                crate::button("UnderlyingAction")
                    .on_press(move || bg_clicks.update(|n| *n += 1)),
            )
            .child(
                content_dialog()
                    .open(move || open.get())
                    .title(Some("Delete item?".into()))
                    .primary_button_text(Some("Delete".into()))
                    .secondary_button_text(Some("Cancel".into()))
                    .is_primary_button_enabled(move || primary_enabled.get())
                    .on_primary_button_click(move || primary_clicks.update(|n| *n += 1))
                    .on_secondary_button_click(move || secondary_clicks.update(|n| *n += 1))
                    .on_close(move |res: &ContentDialogResult| {
                        let s = match res {
                            ContentDialogResult::None => "none",
                            ContentDialogResult::Primary => "primary",
                            ContentDialogResult::Secondary => "secondary",
                        };
                        last_result.set(s.into());
                    })
                    .on_open_change(move |v: &bool| open.set(*v))
                    .child(text("This action cannot be undone.")),
            )
    }

    #[test]
    fn content_dialog_primary_secondary_disabled_and_underlying_clicks() {
        let mut app = start_harness::<ContentDialogHarness>();

        // Open and click Primary
        app.press("role:button[OpenDialog]").unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
        app.wait_for("text:Delete item?").unwrap();
        app.press("role:button[Delete]").unwrap();
        app.run_for(Duration::from_millis(320)).unwrap();
        app.wait_for("text:open=false p=1 s=0 res=primary bg=0")
            .unwrap();
        app.wait_for_gone("text:Delete item?", Duration::from_millis(400))
            .unwrap();

        // Underlying button is clickable after dialog closes
        app.press("role:button[UnderlyingAction]").unwrap();
        app.wait_for("text:open=false p=1 s=0 res=primary bg=1")
            .unwrap();

        // Disable primary, reopen, pressing Primary does not fire or close
        app.press("role:button[DisablePrimary]").unwrap();
        app.press("role:button[OpenDialog]").unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
        app.wait_for("text:Delete item?").unwrap();
        let _ = app.press("role:button[Delete]");
        app.run_for(Duration::from_millis(100)).unwrap();
        assert!(app.shows("open=true p=1 s=0 res=primary bg=1"));

        // Click Secondary closes with Secondary result
        app.press("role:button[Cancel]").unwrap();
        app.run_for(Duration::from_millis(320)).unwrap();
        app.wait_for("text:open=false p=1 s=1 res=secondary bg=1")
            .unwrap();

        // Underlying button still works cleanly
        app.press("role:button[UnderlyingAction]").unwrap();
        app.wait_for("text:open=false p=1 s=1 res=secondary bg=2")
            .unwrap();
    }

    // -----------------------------------------------------------------------
    // 2. Flyout tests
    // -----------------------------------------------------------------------

    #[component]
    fn FlyoutHarness() -> impl IntoElement {
        crate::init();
        let open = signal(false);
        let show_close = signal(false);
        let close_count = signal(0_u32);

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .child(text(move || {
                format!("flyout_open={} closes={}", open.get(), close_count.get())
            }))
            .child(crate::button("OpenFlyout").on_press(move || open.set(true)))
            .child(
                crate::button("EnableCloseBtn").on_press(move || show_close.set(true)),
            )
            .child(
                flyout()
                    .open(move || open.get())
                    .placement(FlyoutPlacement::Bottom)
                    .title(Some("Filter options".into()))
                    .light_dismiss(true)
                    .show_close_button(move || show_close.get())
                    .on_open_change(move |v: &bool| open.set(*v))
                    .on_close(move || close_count.update(|n| *n += 1))
                    .child(text("Flyout body content")),
            )
    }

    #[test]
    fn flyout_light_dismiss_and_close_button() {
        let mut app = start_harness::<FlyoutHarness>();

        // Open and light-dismiss by tapping backdrop
        app.press("role:button[OpenFlyout]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:Flyout body content").unwrap();
        app.press("label:Dismiss flyout").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:flyout_open=false closes=1").unwrap();
        app.wait_for_gone("text:Flyout body content", Duration::from_millis(300))
            .unwrap();

        // Enable show_close_button, reopen, and close via Close button
        app.press("role:button[EnableCloseBtn]").unwrap();
        app.press("role:button[OpenFlyout]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("role:button[Close]").unwrap();
        app.press("role:button[Close]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:flyout_open=false closes=2").unwrap();
        app.wait_for_gone("text:Flyout body content", Duration::from_millis(300))
            .unwrap();
    }

    // -----------------------------------------------------------------------
    // 3. MenuFlyout family tests
    // -----------------------------------------------------------------------

    #[component]
    fn MenuFlyoutHarness() -> impl IntoElement {
        crate::init();
        let open = signal(false);
        let pinned = signal(false);
        let action_log = signal(SharedString::from("none"));

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .child(text(move || {
                format!(
                    "menu_open={} pinned={} last={}",
                    open.get(),
                    pinned.get(),
                    action_log.get()
                )
            }))
            .child(crate::button("OpenMenu").on_press(move || open.set(true)))
            .child(
                menu_flyout()
                    .open(move || open.get())
                    .title(Some("ACTIONS".into()))
                    .on_open_change(move |v: &bool| open.set(*v))
                    .child(
                        menu_flyout_item()
                            .label("Rename")
                            .icon(Some(IconName::Edit))
                            .shortcut(Some("F2".into()))
                            .on_click(move || action_log.set("rename".into())),
                    )
                    .child(
                        toggle_menu_flyout_item()
                            .label("Pin to Start")
                            .checked(move || pinned.get())
                            .on_change(move |v: &bool| pinned.set(*v)),
                    )
                    .child(menu_flyout_separator())
                    .child(
                        menu_flyout_sub_item()
                            .label("Share via")
                            .icon(Some(IconName::Share))
                            .child(
                                menu_flyout_item()
                                    .label("Email")
                                    .on_click(move || action_log.set("email".into())),
                            ),
                    ),
            )
    }

    #[test]
    fn menu_flyout_item_toggle_and_subitem() {
        let mut app = start_harness::<MenuFlyoutHarness>();

        // Click MenuFlyoutItem -> fires click & auto-closes MenuFlyout
        app.press("role:button[OpenMenu]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:Rename").unwrap();
        app.press("label:Rename").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:menu_open=false pinned=false last=rename")
            .unwrap();

        // Click ToggleMenuFlyoutItem -> toggles bool & auto-closes
        app.press("role:button[OpenMenu]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.press("label:Pin to Start").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:menu_open=false pinned=true last=rename")
            .unwrap();

        // Expand MenuFlyoutSubItem & click nested item -> fires click & auto-closes
        app.press("role:button[OpenMenu]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        assert!(!app.shows("Email"));
        app.press("label:Share via").unwrap();
        app.wait_for("label:Email").unwrap();
        app.press("label:Email").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:menu_open=false pinned=true last=email")
            .unwrap();
    }

    // -----------------------------------------------------------------------
    // 4. DatePickerFlyout & TimePickerFlyout tests
    // -----------------------------------------------------------------------

    #[component]
    fn DateTimeFlyoutHarness() -> impl IntoElement {
        crate::init();
        let date_open = signal(false);
        let time_open = signal(false);
        let picked_date = signal(SharedString::from("unset"));
        let picked_time = signal(SharedString::from("unset"));
        let cancels = signal(0_u32);

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .child(text(move || {
                format!(
                    "date={} time={} cancels={}",
                    picked_date.get(),
                    picked_time.get(),
                    cancels.get()
                )
            }))
            .child(crate::button("PickDate").on_press(move || date_open.set(true)))
            .child(crate::button("PickTime").on_press(move || time_open.set(true)))
            .child(
                date_picker_flyout()
                    .open(move || date_open.get())
                    .year(2024)
                    .month(2)
                    .day(28)
                    .on_confirm(move |d: &SharedString| picked_date.set(d.clone()))
                    .on_cancel(move || cancels.update(|n| *n += 1))
                    .on_open_change(move |v: &bool| date_open.set(*v)),
            )
            .child(
                time_picker_flyout()
                    .open(move || time_open.get())
                    .hour(9)
                    .minute(30)
                    .use_24_hour(false)
                    .minute_increment(15)
                    .on_confirm(move |tm: &SharedString| picked_time.set(tm.clone()))
                    .on_cancel(move || cancels.update(|n| *n += 1))
                    .on_open_change(move |v: &bool| time_open.set(*v)),
            )
    }

    #[test]
    fn date_and_time_picker_flyouts_confirm_and_cancel() {
        let mut app = start_harness::<DateTimeFlyoutHarness>();

        // DatePickerFlyout: leap year 2024-02-28 -> Next day -> 2024-02-29 -> confirm
        app.press("role:button[PickDate]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("role:button[Next day]").unwrap();
        app.press("role:button[Next day]").unwrap();
        app.press("role:button[done]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:date=2024-02-29 time=unset cancels=0")
            .unwrap();

        // DatePickerFlyout cancel does not overwrite confirmed date
        app.press("role:button[PickDate]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.press("role:button[Next month]").unwrap();
        app.press("role:button[cancel]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:date=2024-02-29 time=unset cancels=1")
            .unwrap();

        // TimePickerFlyout: 09:30 AM, increment minute (+15 -> 45), toggle period (PM -> 21:45), confirm
        app.press("role:button[PickTime]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("role:button[Next minute]").unwrap();
        app.press("role:button[Next minute]").unwrap();
        app.press("role:button[Next period]").unwrap();
        app.press("role:button[done]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:date=2024-02-29 time=21:45 cancels=1")
            .unwrap();

        // TimePickerFlyout cancel does not overwrite confirmed time
        app.press("role:button[PickTime]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.press("role:button[Next hour]").unwrap();
        app.press("role:button[cancel]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:date=2024-02-29 time=21:45 cancels=2")
            .unwrap();
    }

    // -----------------------------------------------------------------------
    // 5. TeachingTip tests
    // -----------------------------------------------------------------------

    #[component]
    fn TeachingTipHarness() -> impl IntoElement {
        crate::init();
        let open = signal(true);
        let actions = signal(0_u32);
        let closes = signal(0_u32);

        view()
            .size_full()
            .p(px(tokens::SPACE_4))
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .child(text(move || {
                format!(
                    "tip_open={} actions={} closes={}",
                    open.get(),
                    actions.get(),
                    closes.get()
                )
            }))
            .child(
                teaching_tip()
                    .open(move || open.get())
                    .title("Pin Live Tiles")
                    .subtitle(Some("Press and hold any app to pin it to Start.".into()))
                    .icon(Some(IconName::Pin))
                    .action_label(Some("Try now".into()))
                    .close_label(Some("Got it".into()))
                    .placement(TeachingTipPlacement::Bottom)
                    .on_action_click(move || actions.update(|n| *n += 1))
                    .on_close(move || closes.update(|n| *n += 1))
                    .on_open_change(move |v: &bool| open.set(*v)),
            )
    }

    #[test]
    fn teaching_tip_action_and_close_events() {
        let mut app = start_harness::<TeachingTipHarness>();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:Pin Live Tiles").unwrap();

        // Click Action -> fires ActionClick without closing
        app.press("role:button[Try now]").unwrap();
        app.wait_for("text:tip_open=true actions=1 closes=0")
            .unwrap();

        // Click Close -> fires Close and OpenChange(false)
        app.press("role:button[Got it]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.wait_for("text:tip_open=false actions=1 closes=1")
            .unwrap();
        app.wait_for_gone("text:Pin Live Tiles", Duration::from_millis(300))
            .unwrap();
    }
}
