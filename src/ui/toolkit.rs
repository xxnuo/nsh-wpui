//! Visual Studio Windows Phone Toolkit (`Microsoft.Phone.Controls.Toolkit` / `WPToolkit`),
//! WP8 WinRT XAML (`Windows.UI.Xaml.Controls`), and
//! Coding4Fun Toolkit (`Coding4Fun.Toolkit.Controls`) controls for `nsh-wpui`:
//!
//! - **WPToolkit**: [`WrapPanel`], [`HubTile`], [`ExpanderView`], [`PhoneTextBox`],
//!   [`LongListMultiSelector`] (with [`MultiselectList`] alias), [`TransferControl`],
//!   [`CustomMessageBox`], [`HeaderedContentControl`], [`HeaderedItemsControl`],
//!   [`GestureListener`], [`TurnstileFeather`], [`TurnstileFeatherItem`], and
//!   [`AutoCompleteBox`] (alias for `Combobox`).
//! - **Cimbalino Toolkit**: [`PropertyGrid`].
//! - **WP8 WinRT XAML**: [`GridView`], [`PickerFlyout`], [`ListPickerFlyout`].
//! - **Coding4Fun Toolkit**: [`RoundButton`], [`RoundToggleButton`],
//!   [`InputPrompt`], [`AboutPrompt`], [`TimeSpanPicker`].

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::Duration,
};

use nsh_core::{
    MouseEvent, PressEvent, TouchEvent, TouchPhase, TransformKind,
    element::{Painter, canvas, overlay},
    prelude::*,
    time::Instant,
};

use crate::{
    foundation::{
        drag_scroll::wp_scroll,
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        interaction::{
            attach_drum_gestures, ime_bottom_inset, safe_left, safe_right, touch_hit_slop,
        },
        motion::{
            WpPresence, loops_paused, norm_from_point, play_motion, press_tilt, tile_tilt,
            transition_colors, turnstile_back_in, turnstile_forward_in, wp_perspective_stage,
        },
        typography,
    },
    theme::{Theme, ThemeMode, WpAccent, WpThemeHandle, scoped_theme},
    tokens,
    ui::{
        actions::button,
        choices::{checkbox, switch},
        fields::{
            AutoComplete, Combobox, ComboboxElement, ComboboxProps, InputVariant, SelectItem,
            combobox, field, input, password_box, wp_textbox_frame,
        },
        pickers::{SelectValue, select},
        shells::{app_bar_button, application_bar},
    },
};

type CanvasColor = nsh_core::color::Hsla;

fn resolve_canvas_color(t: WpThemeHandle, ac: AdaptiveColor) -> CanvasColor {
    if t.mode() == ThemeMode::Dark {
        ac.dark
    } else {
        ac.light
    }
}

fn resolve_accent_bg(t: WpThemeHandle, accent: Option<WpAccent>) -> AdaptiveColor {
    match accent {
        Some(a) => {
            let h = Theme::dark(a).accent;
            AdaptiveColor::new(h, h)
        }
        None => t.accent(),
    }
}

fn resolve_accent_fg(t: WpThemeHandle, accent: Option<WpAccent>) -> AdaptiveColor {
    match accent {
        Some(a) => {
            let h = Theme::dark(a).on_accent;
            AdaptiveColor::new(h, h)
        }
        None => t.on_accent(),
    }
}

// ============================================================================
// AutoCompleteBox (WPToolkit Rust Alias)
// ============================================================================

/// Rust alias for [`Combobox`] matching `Microsoft.Phone.Controls.AutoCompleteBox`.
pub type AutoCompleteBox = Combobox;
/// Rust alias for [`ComboboxProps`].
pub type AutoCompleteBoxProps = ComboboxProps;
/// Rust alias for [`ComboboxElement`].
pub type AutoCompleteBoxElement = ComboboxElement;

/// Creates an [`AutoCompleteBox`] element (alias for [`combobox`]).
pub fn auto_complete_box() -> AutoCompleteBoxElement {
    combobox()
}

// ============================================================================
// WrapPanel (Microsoft.Phone.Controls.WrapPanel)
// ============================================================================

/// Flow direction of [`WrapPanel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum WrapOrientation {
    /// Arranges children horizontally left-to-right and wraps onto new rows (default).
    #[default]
    Horizontal,
    /// Arranges children vertically top-to-bottom and wraps onto new columns.
    Vertical,
}

/// Props of [`WrapPanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WrapPanelProps {
    /// Flow orientation (`"horizontal"` or `"vertical"`).
    #[prop(default)]
    pub orientation: Prop<WrapOrientation>,
    /// Spacing in points between wrapped items (default `12.0`).
    #[prop(default = 12.0)]
    pub gap: Prop<f32>,
    /// Optional fixed width in points applied to the panel container.
    pub item_width: Prop<Option<f32>>,
    /// Optional fixed height in points applied to the panel container.
    pub item_height: Prop<Option<f32>>,
    /// Child elements laid out sequentially with wrapping.
    pub children: Prop<Children>,
}

/// Windows Phone Toolkit `WrapPanel` (`Microsoft.Phone.Controls.WrapPanel`):
/// sequential wrapping layout panel for buttons, chips, and uniform Metro items.
#[component]
pub fn WrapPanel(props: WrapPanelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let orient = props.orientation;
    let gap = props.gap;
    view()
        .w_full()
        .flex_wrap()
        .gap(move || px(gap.get().max(0.0)))
        .style_when(
            move || matches!(orient.get(), WrapOrientation::Horizontal),
            |s| s.flex_row().items_start(),
        )
        .style_when(
            move || matches!(orient.get(), WrapOrientation::Vertical),
            |s| s.flex_col().items_start(),
        )
        .child(props.children)
}

// ============================================================================
// HubTile (Microsoft.Phone.Controls.HubTile)
// ============================================================================

/// Standard Windows Phone tile size presets for [`HubTile`] (`TileSize` in WPToolkit).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum HubTileSize {
    /// Standard Windows Phone `173x173pt` HubTile (default).
    #[default]
    Default,
    /// Compact `99x99pt` small tile.
    Small,
    /// Standard `173x173pt` medium square tile.
    Medium,
    /// Wide `358x173pt` double-width tile.
    Large,
}

impl HubTileSize {
    /// Returns `(width, height)` in points for this [`HubTileSize`] preset.
    pub const fn dimensions(self) -> (f32, f32) {
        match self {
            Self::Default | Self::Medium => (173.0, 173.0),
            Self::Small => (99.0, 99.0),
            Self::Large => (358.0, 173.0),
        }
    }
}

/// Visual animation state of [`HubTile`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum HubTileState {
    /// Full visual front with large centered icon and bottom title strip (default).
    #[default]
    Expanded,
    /// Split curtain showing top accent `TitlePanel` and bottom visual hero strip.
    Semiexpanded,
    /// Full accent `TitlePanel` displaying large `title` and optional `message`.
    Collapsed,
    /// Flipped full accent `BackPanel` highlighting `notification` or `message` plus bottom `title`.
    Flipped,
}

impl HubTileState {
    fn next(self) -> Self {
        match self {
            Self::Expanded => Self::Semiexpanded,
            Self::Semiexpanded => Self::Collapsed,
            Self::Collapsed => Self::Flipped,
            Self::Flipped => Self::Expanded,
        }
    }
}

/// Props of [`HubTile`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HubTileProps {
    /// Primary title displayed on the tile.
    pub title: Prop<SharedString>,
    /// Detailed body message displayed in the `Collapsed` and `Flipped` states.
    pub message: Prop<Option<SharedString>>,
    /// Short notification callout displayed in the `Semiexpanded` and `Flipped` states.
    pub notification: Prop<Option<SharedString>>,
    /// Emphasizes `notification` over `message` on the back/curtain panels (default `false`).
    #[prop(default)]
    pub display_notification: Prop<bool>,
    /// Optional Windows Phone icon shown in the visual hero area.
    pub icon: Prop<Option<IconName>>,
    /// Optional `GroupTag` string for logical hub tile grouping (matching `HubTileService`).
    pub group_tag: Prop<Option<SharedString>>,
    /// Freezes periodic state cycling when `true` (default `false`).
    #[prop(default)]
    pub is_frozen: Prop<bool>,
    /// Controlled visual state (`"expanded"`, `"semiexpanded"`, `"collapsed"`, `"flipped"`).
    pub state: Prop<Option<HubTileState>>,
    /// Optional Windows Phone accent override for this tile.
    pub accent: Prop<Option<WpAccent>>,
    /// Windows Phone preset tile size (`"default"`/`"medium"` `173x173`, `"small"` `99x99`, `"large"` `358x173`).
    #[prop(default)]
    pub tile_size: Prop<HubTileSize>,
    /// Optional explicit square side length in points (overrides `tile_size` when provided).
    pub size: Prop<Option<f32>>,
}

/// Events emitted by [`HubTile`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HubTileEvent {
    /// User tapped the HubTile.
    Press,
    /// HubTile animation state transitioned.
    #[args(state)]
    StateChange(HubTileState),
}

/// Windows Phone Toolkit `HubTile` (`Microsoft.Phone.Controls.HubTile`):
/// in-app animated 4-state mosaic content tile supporting `Small` (`99x99`),
/// `Default`/`Medium` (`173x173`), and `Large` (`358x173`) presets, curtain
/// transitions, `notification` / `message` back panels, `group_tag`, and tilt press.
#[component]
pub fn HubTile(props: HubTileProps, cx: Scope<HubTileEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_state = signal(HubTileState::Expanded);
    let active_state = computed(move || props.state.get().unwrap_or_else(|| own_state.get()));
    let norm = signal((0.0_f32, 0.0_f32));
    let measured = signal((173.0_f32, 173.0_f32));

    let tick_gen = signal(0u64);
    effect(move || {
        let _ = own_state.get();
        let should_cycle = !props.is_frozen.get()
            && props.state.get().is_none()
            && !loops_paused()
            && !reduce_motion();
        let gen_id = tick_gen.with_untracked(|g| g.wrapping_add(1));
        tick_gen.set(gen_id);
        if should_cycle {
            set_timeout(Duration::from_millis(3200), move || {
                if tick_gen.try_get() == Some(gen_id)
                    && !props.is_frozen.get_untracked()
                    && props.state.get_untracked().is_none()
                    && !loops_paused()
                    && !reduce_motion()
                {
                    let next = own_state.get_untracked().next();
                    own_state.set(next);
                    cx.emit(HubTileEvent::StateChange(next));
                }
            });
        }
    });

    let tile_bg = move || resolve_accent_bg(t, props.accent.get());
    let tile_fg = move || resolve_accent_fg(t, props.accent.get());
    let tile_dims = computed(move || match props.size.get() {
        Some(s) => {
            let s = s.max(64.0);
            (s, s)
        }
        None => props.tile_size.get().dimensions(),
    });
    let is_small = computed(move || {
        let (w, h) = tile_dims.get();
        w <= 112.0 || h <= 112.0
    });

    let responsive_wide = move || {
        props.size.get().is_none() && matches!(props.tile_size.get(), HubTileSize::Large)
    };

    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(move || props.title.get())
            .focusable(true)
            .on_layout(move |b: &Bounds<Points>| {
                measured.set((b.size.width.0, b.size.height.0));
            })
            .on_press_down(move |ev: &PressEvent| {
                let (w, h) = measured.get_untracked();
                norm.set(norm_from_point(ev.position.x.0, ev.position.y.0, w, h));
            })
            .on_press_up(move |_: &PressEvent| norm.set((0.0, 0.0)))
            .on_mouse_leave(move |_: &MouseEvent| norm.set((0.0, 0.0)))
            .style_when(responsive_wide, move |s| {
                s.w_full().max_w(px(tile_dims.get().0))
            })
            .style_when(
                move || !responsive_wide(),
                move |s| s.w(px(tile_dims.get().0)),
            )
            .h(move || px(tile_dims.get().1))
            .overflow_hidden()
            .bg(move || t.surface())
            .active(move |s| tile_tilt(s, move || norm.get(), || false))
            .focus_visible(move |s| s.outline(px(tokens::BORDER)).outline_color(tile_bg))
            .on_press(move || {
                if !props.is_frozen.get_untracked() && props.state.get_untracked().is_none() {
                    let next = own_state.get_untracked().next();
                    own_state.set(next);
                    cx.emit(HubTileEvent::StateChange(next));
                }
                cx.emit(HubTileEvent::Press);
            }),
    )
    .child(dynamic(move || {
        let compact = is_small.get();
        let pad_x = if compact { 8.0 } else { 10.0 };
        let pad_b = if compact { 4.0 } else { 6.0 };
        match active_state.get() {
            HubTileState::Expanded => view()
                .size_full()
                .bg(tile_bg)
                .flex_col()
                .justify_between()
                .px(px(pad_x))
                .pt(px(pad_x))
                .pb(px(pad_b))
                .child(
                    view()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .child(dynamic(move || {
                            let ic_sz = if compact { 32.0 } else { 48.0 };
                            props.icon.get().map(|ic| {
                                icon(ic).size(px(ic_sz)).text_color(tile_fg).into_element()
                            })
                        })),
                )
                .child(
                    typography::body(text(move || props.title.get()))
                        .font_weight(FontWeight::SEMIBOLD)
                        .number_of_lines(1)
                        .text_color(tile_fg),
                )
                .into_element(),
            HubTileState::Semiexpanded => view()
                .size_full()
                .flex_col()
                .child(
                    // Generic.xaml TitlePanel sliding halfway down (~54% curtain)
                    view()
                        .w_full()
                        .h(Length::Definite(relative(0.54)))
                        .bg(tile_bg)
                        .px(px(pad_x))
                        .pt(px(pad_b))
                        .pb(px(pad_b))
                        .flex_col()
                        .justify_between()
                        .child(dynamic(move || {
                            let secondary = if props.display_notification.get() {
                                props.notification.get().or_else(|| props.message.get())
                            } else {
                                props.message.get().or_else(|| props.notification.get())
                            };
                            secondary.map(|s| {
                                typography::caption(text(s))
                                    .number_of_lines(1)
                                    .text_color(tile_fg)
                                    .into_element()
                            })
                        }))
                        .child(
                            view().child(if compact {
                                typography::body(text(move || props.title.get()))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .number_of_lines(1)
                                    .text_color(tile_fg)
                            } else {
                                typography::title(text(move || props.title.get()))
                                    .number_of_lines(1)
                                    .text_color(tile_fg)
                            }),
                        ),
                )
                .child(
                    view()
                        .w_full()
                        .flex_1()
                        .bg(move || t.inset())
                        .items_center()
                        .justify_center()
                        .child(dynamic(move || {
                            let ic_sz = if compact { 22.0 } else { 34.0 };
                            props.icon.get().map(|ic| {
                                icon(ic).size(px(ic_sz)).text_color(tile_bg).into_element()
                            })
                        })),
                )
                .into_element(),
            HubTileState::Collapsed => view()
                .size_full()
                .bg(tile_bg)
                .px(px(pad_x))
                .pt(px(pad_x))
                .pb(px(pad_b))
                .flex_col()
                .justify_between()
                .child(dynamic(move || {
                    let secondary = if props.display_notification.get() {
                        props.notification.get().or_else(|| props.message.get())
                    } else {
                        props.message.get().or_else(|| props.notification.get())
                    };
                    secondary.map(|s| {
                        typography::caption(text(s))
                            .number_of_lines(if compact { 1 } else { 3 })
                            .text_color(tile_fg)
                            .into_element()
                    })
                }))
                .child(if compact {
                    typography::subtitle(text(move || props.title.get()))
                        .number_of_lines(1)
                        .text_color(tile_fg)
                } else {
                    typography::subheader(text(move || props.title.get()))
                        .number_of_lines(1)
                        .text_color(tile_fg)
                })
                .into_element(),
            HubTileState::Flipped => view()
                .size_full()
                .bg(tile_bg)
                .px(px(pad_x))
                .pt(px(pad_x))
                .pb(px(pad_b))
                .flex_col()
                .justify_between()
                .child(dynamic(move || {
                    // Generic.xaml BackPanel: NotificationBlock when display_notification, else MessageBlock
                    if props.display_notification.get() {
                        if let Some(n) = props.notification.get().filter(|s| !s.is_empty()) {
                            return view()
                                .w_full()
                                .flex_col()
                                .gap(px(2.0))
                                .child(if compact {
                                    typography::subtitle(text(n))
                                        .number_of_lines(1)
                                        .text_color(tile_fg)
                                } else {
                                    typography::title(text(n))
                                        .number_of_lines(2)
                                        .text_color(tile_fg)
                                })
                                .child(dynamic(move || {
                                    if compact {
                                        return None;
                                    }
                                    props.message.get().map(|m| {
                                        typography::caption(text(m))
                                            .number_of_lines(2)
                                            .text_color(tile_fg)
                                            .into_element()
                                    })
                                }))
                                .into_element();
                        }
                    }
                    let msg = props
                        .message
                        .get()
                        .or_else(|| props.notification.get())
                        .unwrap_or_else(|| props.title.get());
                    typography::body(text(msg))
                        .number_of_lines(if compact { 2 } else { 4 })
                        .text_color(tile_fg)
                        .into_element()
                }))
                .child(
                    // Generic.xaml BackTitleBlock: SemiBold PhoneFontSizeNormal bottom-left
                    typography::body(text(move || props.title.get()))
                        .font_weight(FontWeight::SEMIBOLD)
                        .number_of_lines(1)
                        .text_color(tile_fg),
                )
                .into_element(),
        }
    }))
}

// ============================================================================
// ExpanderView (Microsoft.Phone.Controls.ExpanderView)
// ============================================================================

/// Props of [`ExpanderView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ExpanderViewProps {
    /// Primary header line (`24pt` Light Metro heading).
    pub header: Prop<SharedString>,
    /// Optional summary / preview line rendered beneath `header`.
    pub expander: Prop<Option<SharedString>>,
    /// Optional trailing metadata / count badge (e.g. `"3"`).
    pub badge: Prop<Option<SharedString>>,
    /// Optional header text displayed in the `NonExpandable` state (defaults to `header`).
    pub non_expandable_header: Prop<Option<SharedString>>,
    /// Controlled expanded state.
    pub expanded: Prop<Option<bool>>,
    /// Initial expanded state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_expanded: Prop<bool>,
    /// Prevents expanding when `true` (renders the flat `NonExpandableHeader` state).
    #[prop(default)]
    pub non_expandable: Prop<bool>,
    /// Nested items revealed beneath the header alongside the left vertical connector line.
    pub children: Prop<Children>,
}

/// Events emitted by [`ExpanderView`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExpanderViewEvent {
    /// Expanded state changed.
    #[args(expanded)]
    ExpandedChange(bool),
}

/// Windows Phone Toolkit `ExpanderView` (`Microsoft.Phone.Controls.ExpanderView`):
/// Outlook Mail style conversation expander calibrated to `WP8/Themes/Generic.xaml`
/// with a left-hand circular toggle, `3px` vertical connector line alongside expanded
/// items, and a flat `NonExpandableHeader` visual state.
#[component]
pub fn ExpanderView(props: ExpanderViewProps, cx: Scope<ExpanderViewEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_expanded = signal(props.default_expanded.get_untracked());
    let is_expanded =
        computed(move || props.expanded.get().unwrap_or_else(|| own_expanded.get()));
    let non_exp = move || props.non_expandable.get();

    view()
        .w_full()
        .flex_col()
        .child(dynamic(move || {
            if non_exp() {
                let text_lbl = props
                    .non_expandable_header
                    .get()
                    .unwrap_or_else(|| props.header.get());
                view()
                    .w_full()
                    .py(px(tokens::SPACE_2))
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        view()
                            .w_full()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                typography::title(text(text_lbl))
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .number_of_lines(1)
                                    .text_color(move || t.foreground()),
                            )
                            .child(dynamic(move || {
                                props.badge.get().map(|b| {
                                    view()
                                        .px(px(6.0))
                                        .py(px(1.0))
                                        .bg(move || t.inset())
                                        .child(
                                            typography::caption(text(b))
                                                .tabular_nums()
                                                .text_color(move || t.subtle()),
                                        )
                                        .into_element()
                                })
                            })),
                    )
                    .child(dynamic(move || {
                        props.expander.get().map(|summary| {
                            typography::body(text(summary))
                                .number_of_lines(1)
                                .text_color(move || t.subtle())
                                .into_element()
                        })
                    }))
                    .into_element()
            } else {
                let toggle_expander = move || {
                    let next = !is_expanded.get_untracked();
                    if props.expanded.get_untracked().is_none() {
                        own_expanded.set(next);
                    }
                    trigger_haptic(WpHaptic::Selection);
                    cx.emit(ExpanderViewEvent::ExpandedChange(next));
                };
                transition_colors(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(move || props.header.get())
                        .focusable(true)
                        .cursor_pointer()
                        .w_full()
                        .min_h(px(tokens::TOUCH_TARGET))
                        .py(px(tokens::SPACE_2))
                        .flex_row()
                        .items_start()
                        .gap(px(tokens::SPACE_2))
                        .hover(|s| s.bg(move || t.foreground().opacity(0.06)))
                        .focus_visible(move |s| {
                            s.outline(px(tokens::BORDER))
                                .outline_color(move || t.accent())
                        })
                        .active(|s| press_tilt(s, || false))
                        .on_key_down(move |e: &KeyEvent| {
                            if matches!(e.key.as_str(), "Enter" | " ") {
                                toggle_expander();
                            }
                        })
                        .on_press(toggle_expander),
                )
                .child(
                    // Generic.xaml 41pt left column holding circular toggle indicator
                    view()
                        .w(px(36.0))
                        .pt(px(4.0))
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .child(
                            view()
                                .size(px(24.0))
                                .rounded_full()
                                .border_2()
                                .border_color(move || {
                                    if is_expanded.get() {
                                        t.accent()
                                    } else {
                                        t.control_border()
                                    }
                                })
                                .bg(move || {
                                    if is_expanded.get() {
                                        t.accent()
                                    } else {
                                        AdaptiveColor::TRANSPARENT
                                    }
                                })
                                .items_center()
                                .justify_center()
                                .child(dynamic(move || {
                                    let expanded = is_expanded.get();
                                    icon(if expanded {
                                        IconName::ChevronUp
                                    } else {
                                        IconName::ChevronDown
                                    })
                                    .size(px(12.0))
                                    .text_color(move || {
                                        if expanded {
                                            t.on_accent()
                                        } else {
                                            t.foreground()
                                        }
                                    })
                                })),
                        ),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            view()
                                .w_full()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(tokens::SPACE_2))
                                .child(
                                    typography::title(text(move || props.header.get()))
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .number_of_lines(1)
                                        .text_color(move || t.foreground()),
                                )
                                .child(dynamic(move || {
                                    props.badge.get().map(|b| {
                                        view()
                                            .px(px(6.0))
                                            .py(px(1.0))
                                            .bg(move || t.accent())
                                            .child(
                                                typography::caption(text(b))
                                                    .tabular_nums()
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(move || t.on_accent()),
                                            )
                                            .into_element()
                                    })
                                })),
                        )
                        .child(dynamic(move || {
                            props.expander.get().map(|summary| {
                                typography::body(text(summary))
                                    .number_of_lines(1)
                                    .text_color(move || t.subtle())
                                    .into_element()
                            })
                        })),
                )
                .into_element()
            }
        }))
        .child(
            view()
                .w_full()
                .flex_row()
                .items_stretch()
                .gap(px(tokens::SPACE_2))
                .style_when(move || !is_expanded.get() || non_exp(), |s| s.hidden())
                .child(
                    // Vertical 3px connector line centered under the 36pt left toggle column
                    view()
                        .w(px(36.0))
                        .flex_shrink_0()
                        .items_center()
                        .child(view().w(px(3.0)).flex_1().bg(move || t.subtle())),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .pl(px(tokens::SPACE_1))
                        .pb(px(tokens::SPACE_2))
                        .child(props.children),
                ),
        )
}

// ============================================================================
// PhoneTextBox (Microsoft.Phone.Controls.PhoneTextBox)
// ============================================================================

/// Props of [`PhoneTextBox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PhoneTextBoxProps {
    /// Controlled text value.
    pub value: Prop<Option<SharedString>>,
    /// Initial text value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Hint / watermark text shown when empty.
    pub hint: Prop<Option<SharedString>>,
    /// Optional top field label above the input box.
    pub label: Prop<Option<SharedString>>,
    /// Optional trailing `ActionIcon` rendered inside the right edge of the text box.
    pub action_icon: Prop<Option<IconName>>,
    /// Accessible label for the trailing `ActionIcon` button (defaults to `"Action"`).
    pub action_label: Prop<Option<SharedString>>,
    /// Shows the right-aligned `"{len}/{max}"` length counter below the input box (default `false`).
    #[prop(default)]
    pub length_indicator_visible: Prop<bool>,
    /// Minimum character count before the length indicator becomes visible (default `0`).
    #[prop(default)]
    pub length_indicator_threshold: Prop<usize>,
    /// Displayed denominator in the length counter (e.g. `140` -> `"12/140"`; `0` falls back to `max_length`).
    #[prop(default)]
    pub displayed_max_length: Prop<usize>,
    /// Hard maximum character count enforced by the underlying input.
    pub max_length: Prop<Option<u32>>,
    /// Software keyboard layout hint.
    #[prop(default)]
    pub keyboard_type: Prop<KeyboardType>,
    /// Return key label hint.
    #[prop(default)]
    pub return_key_type: Prop<ReturnKeyType>,
    /// Behavior when Return is pressed.
    #[prop(default = SubmitBehavior::BlurAndSubmit)]
    pub submit_behavior: Prop<SubmitBehavior>,
    /// Platform autofill hint (`autoComplete`).
    #[prop(default)]
    pub auto_fill: Prop<AutoComplete>,
    /// Automatic capitalization mode for mobile keyboards.
    #[prop(default)]
    pub auto_capitalize: Prop<AutoCapitalize>,
    /// Enables or disables mobile keyboard autocorrection (default `true`).
    #[prop(default = true)]
    pub auto_correct: Prop<bool>,
    /// Software keyboard visual appearance.
    #[prop(default)]
    pub keyboard_appearance: Prop<KeyboardAppearance>,
    /// Focuses the field when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Selects all text on focus.
    #[prop(default)]
    pub select_text_on_focus: Prop<bool>,
    /// Disables editing and the action icon when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`PhoneTextBox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhoneTextBoxEvent {
    /// Text value changed.
    #[args(value)]
    Change(SharedString),
    /// Return key submitted the text value.
    #[args(value)]
    Submit(SharedString),
    /// User tapped the embedded trailing `ActionIcon` button.
    #[args(value)]
    ActionIconTap(SharedString),
}

/// Windows Phone Toolkit `PhoneTextBox` (`Microsoft.Phone.Controls.PhoneTextBox`):
/// Metro text box calibrated to `WP8/Themes/Generic.xaml` with watermark `hint`,
/// crisp `36x36` right `ActionIcon` hit target (`26x26` icon), and right-aligned
/// `"{len}/{max}"` `LengthIndicator` below the input box.
#[component]
pub fn PhoneTextBox(props: PhoneTextBoxProps, cx: Scope<PhoneTextBoxEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_val = signal(props.default_value.get_untracked());
    let cur_val = computed(move || props.value.get().unwrap_or_else(|| own_val.get()));
    let is_disabled = move || props.disabled.get();
    let focused = signal(false);

    let box_row = wp_textbox_frame(
        view()
            .w_full()
            .min_h(px(tokens::TOUCH_TARGET))
            .relative()
            .flex_row()
            .items_center(),
        t,
        move || focused.get(),
        || false,
        is_disabled,
    )
    .child(
        view()
            .flex_1()
            .min_w(px(0.0))
            .px(px(tokens::SPACE_2))
            .child(
                input()
                    .variant(InputVariant::Embedded)
                    .placeholder(move || props.hint.get())
                    .value(move || Some(cur_val.get()))
                    .max_length(move || props.max_length.get())
                    .keyboard_type(props.keyboard_type)
                    .return_key_type(props.return_key_type)
                    .submit_behavior(props.submit_behavior)
                    .auto_fill(props.auto_fill)
                    .auto_capitalize(props.auto_capitalize)
                    .auto_correct(props.auto_correct)
                    .keyboard_appearance(props.keyboard_appearance)
                    .auto_focus(props.auto_focus)
                    .select_text_on_focus(props.select_text_on_focus)
                    .disabled(is_disabled)
                    .on_focus(move || focused.set(true))
                    .on_blur(move || focused.set(false))
                    .on_change(move |v: &SharedString| {
                        if props.value.get_untracked().is_none() {
                            own_val.set(v.clone());
                        }
                        cx.emit(PhoneTextBoxEvent::Change(v.clone()));
                    })
                    .on_submit(move |v: &SharedString| {
                        cx.emit(PhoneTextBoxEvent::Submit(v.clone()));
                    }),
            ),
    )
    .child(dynamic(move || {
        props.action_icon.get().map(|ic| {
            let a11y = props
                .action_label
                .get()
                .unwrap_or_else(|| SharedString::from("Action"));
            transition_colors(
                view()
                    .role(AccessibilityRole::Button)
                    .label(a11y)
                    .focusable(move || !is_disabled())
                    .disabled(is_disabled)
                    .flex_shrink_0()
                    .size(px(38.0))
                    .hit_slop(touch_hit_slop(38.0, 38.0))
                    .bg(AdaptiveColor::TRANSPARENT)
                    .items_center()
                    .justify_center()
                    .hover(|s| s.bg(move || t.input_fg().opacity(0.08)))
                    .active(move |s| {
                        press_tilt(s, is_disabled).bg(move || t.accent().opacity(0.18))
                    })
                    .on_press(move || {
                        if !is_disabled() {
                            cx.emit(PhoneTextBoxEvent::ActionIconTap(cur_val.get_untracked()));
                        }
                    }),
            )
            .child(icon(ic).size(px(22.0)).text_color(move || {
                if is_disabled() {
                    t.disabled()
                } else if focused.get() {
                    t.accent()
                } else {
                    t.input_fg()
                }
            }))
            .into_element()
        })
    }));

    view()
        .w_full()
        .flex_col()
        .gap(px(4.0))
        .child(dynamic(move || match props.label.get() {
            Some(lbl) => field().label(lbl).child(box_row.clone()).into_element(),
            None => box_row.clone().into_element(),
        }))
        .child(when(
            move || {
                props.length_indicator_visible.get()
                    && cur_val.get().chars().count() >= props.length_indicator_threshold.get()
            },
            move || {
                let len = cur_val.get().chars().count();
                let displayed_max = props.displayed_max_length.get();
                let max = if displayed_max > 0 {
                    Some(displayed_max)
                } else {
                    props.max_length.get().map(|m| m as usize)
                };
                let over = max.is_some_and(|m| m > 0 && len > m);
                let label_text: SharedString = match max {
                    Some(m) => format!("{len}/{m}").into(),
                    None => format!("{len}").into(),
                };
                view().w_full().flex_row().justify_end().child(
                    typography::caption(text(label_text))
                        .tabular_nums()
                        .text_color(move || if over { t.danger() } else { t.subtle() }),
                )
            },
        ))
}

// ============================================================================
// LongListMultiSelector (Microsoft.Phone.Controls.LongListMultiSelector)
// ============================================================================

/// Layout mode of [`LongListMultiSelector`] (`LongListSelectorLayoutMode` in WP8).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum LongListLayoutMode {
    /// Vertical grouped list rows with sliding left-edge checkboxes (`LongListMultiSelectorItemListStyle`).
    #[default]
    List,
    /// Square grid tiles with top-right corner accent check badges (`LongListMultiSelectorItemGridStyle`).
    Grid,
}

/// Data item rendered inside [`LongListMultiSelector`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct LongListMultiItem {
    /// Unique item identifier returned in selection and tap events.
    pub id: SharedString,
    /// Group header key (e.g. `"a"`, `"m"`, `"Today"`).
    pub group: SharedString,
    /// Primary `24pt` Light title.
    pub title: SharedString,
    /// Optional secondary subtitle line.
    pub subtitle: Option<SharedString>,
    /// Optional trailing metadata (e.g. timestamp or count).
    pub meta: Option<SharedString>,
    /// Optional leading Windows Phone icon.
    pub icon: Option<IconName>,
}

impl LongListMultiItem {
    /// Creates a new [`LongListMultiItem`] with `id`, `group`, and `title`.
    pub fn new(
        id: impl Into<SharedString>,
        group: impl Into<SharedString>,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            group: group.into(),
            title: title.into(),
            subtitle: None,
            meta: None,
            icon: None,
        }
    }

    /// Sets the secondary subtitle text.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets the trailing metadata string.
    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Sets the leading icon glyph.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Props of [`LongListMultiSelector`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LongListMultiSelectorProps {
    /// Grouped items displayed in the list or grid.
    #[prop(default)]
    pub items: Prop<Vec<LongListMultiItem>>,
    /// Controlled list of currently selected item IDs.
    pub selected_ids: Prop<Option<Vec<SharedString>>>,
    /// Controlled multi-selection mode flag (slides checkboxes / shows grid selection borders).
    pub selection_enabled: Prop<Option<bool>>,
    /// Initial multi-selection mode when uncontrolled (default `false`).
    #[prop(default)]
    pub default_selection_enabled: Prop<bool>,
    /// Keeps selection mode permanently enabled even when selection becomes empty (default `false`).
    #[prop(default)]
    pub enforce_selection_enabled: Prop<bool>,
    /// Presentation mode (`"list"` or `"grid"`).
    #[prop(default)]
    pub layout_mode: Prop<LongListLayoutMode>,
    /// Number of columns per row when `layout_mode` is `"grid"` (default `4`).
    #[prop(default = 4)]
    pub grid_columns: Prop<u32>,
    /// Renders accent-bordered square group headers when `true` (default `true`).
    #[prop(default = true)]
    pub show_group_headers: Prop<bool>,
}

/// Events emitted by [`LongListMultiSelector`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LongListMultiSelectorEvent {
    /// Selected item IDs changed.
    #[args(selected)]
    SelectionChange(Vec<SharedString>),
    /// Multi-selection mode toggled on or off.
    #[args(enabled)]
    SelectionEnabledChange(bool),
    /// User tapped an item while not in multi-selection mode.
    #[args(id)]
    ItemTap(SharedString),
}

/// Windows Phone Toolkit `LongListMultiSelector`
/// (`Microsoft.Phone.Controls.LongListMultiSelector`): grouped Metro list/grid
/// supporting both `LongListMultiSelectorItemListStyle` (left-edge sliding checkboxes)
/// and `LongListMultiSelectorItemGridStyle` (square grid cells with top-right corner
/// accent check badges).
#[component]
pub fn LongListMultiSelector(
    props: LongListMultiSelectorProps,
    cx: Scope<LongListMultiSelectorEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_sel = signal(Vec::<SharedString>::new());
    let own_enabled = signal(props.default_selection_enabled.get_untracked());
    let filter_group = signal(None::<SharedString>);
    let jump_open = signal(false);

    let sel_ids = computed(move || props.selected_ids.get().unwrap_or_else(|| own_sel.get()));
    let is_sel_mode = computed(move || {
        props.enforce_selection_enabled.get()
            || props
                .selection_enabled
                .get()
                .unwrap_or_else(|| own_enabled.get())
    });

    let set_sel_mode = move |next: bool| {
        let effective_next = next || props.enforce_selection_enabled.get_untracked();
        if is_sel_mode.get_untracked() == effective_next {
            return;
        }
        if props.selection_enabled.get_untracked().is_none() {
            own_enabled.set(effective_next);
        }
        cx.emit(LongListMultiSelectorEvent::SelectionEnabledChange(
            effective_next,
        ));
    };

    let toggle_id = move |id: SharedString, enter_mode: bool| {
        trigger_haptic(WpHaptic::Selection);
        let mut list = sel_ids.get_untracked();
        if let Some(pos) = list.iter().position(|x| x == &id) {
            list.remove(pos);
        } else {
            list.push(id);
        }
        let empty = list.is_empty();
        if props.selected_ids.get_untracked().is_none() {
            own_sel.set(list.clone());
        }
        cx.emit(LongListMultiSelectorEvent::SelectionChange(list));
        if enter_mode {
            set_sel_mode(true);
        } else if empty
            && !props.enforce_selection_enabled.get_untracked()
            && props.selection_enabled.get_untracked().is_none()
        {
            set_sel_mode(false);
        }
    };

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_2))
        .on_key_down(move |e: &KeyEvent| {
            if e.key.as_str() == "Escape" {
                if jump_open.get_untracked() {
                    jump_open.set(false);
                } else if is_sel_mode.get_untracked()
                    && !props.enforce_selection_enabled.get_untracked()
                {
                    if props.selected_ids.get_untracked().is_none() {
                        own_sel.set(Vec::new());
                    }
                    cx.emit(LongListMultiSelectorEvent::SelectionChange(Vec::new()));
                    set_sel_mode(false);
                }
            } else if (e.modifiers.ctrl || e.modifiers.cmd) && e.key.eq_ignore_ascii_case("a") {
                let all_ids: Vec<SharedString> = props
                    .items
                    .get_untracked()
                    .into_iter()
                    .map(|it| it.id)
                    .collect();
                let current = sel_ids.get_untracked();
                let next = if current.len() == all_ids.len() && !all_ids.is_empty() {
                    Vec::new()
                } else {
                    all_ids
                };
                let non_empty = !next.is_empty();
                if props.selected_ids.get_untracked().is_none() {
                    own_sel.set(next.clone());
                }
                trigger_haptic(WpHaptic::Selection);
                cx.emit(LongListMultiSelectorEvent::SelectionChange(next));
                if non_empty {
                    set_sel_mode(true);
                } else if !props.enforce_selection_enabled.get_untracked() {
                    set_sel_mode(false);
                }
            }
        })
        .child(when(
            move || jump_open.get(),
            move || {
                let items = props.items.get();
                let mut groups = Vec::<SharedString>::new();
                for it in &items {
                    if !groups.iter().any(|g| g.eq_ignore_ascii_case(&it.group)) {
                        groups.push(it.group.clone());
                    }
                }
                view()
                    .w_full()
                    .p(px(tokens::SPACE_3))
                    .bg(move || t.surface())
                    .border_2()
                    .border_color(move || t.control_border())
                    .flex_col()
                    .gap(px(tokens::SPACE_2))
                    .child(
                        view()
                            .w_full()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                typography::kicker(text("JUMP TO GROUP"))
                                    .text_color(move || t.subtle()),
                            )
                            .child(
                                button("show all").small().on_press(move || {
                                    filter_group.set(None);
                                    jump_open.set(false);
                                }),
                            ),
                    )
                    .child(
                        view()
                            .grid()
                            .grid_cols(4)
                            .w_full()
                            .gap(px(tokens::SPACE_2))
                            .children(groups.into_iter().map(move |g| {
                                let g_press = g.clone();
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label(format!("Filter group {g}"))
                                    .focusable(true)
                                    .cursor_pointer()
                                    .h(px(44.0))
                                    .bg(move || t.accent())
                                    .items_center()
                                    .justify_center()
                                    .on_press(move || {
                                        filter_group.set(Some(g_press.clone()));
                                        jump_open.set(false);
                                    })
                                    .child(
                                        typography::title(text(g))
                                            .text_color(move || t.on_accent()),
                                    )
                            })),
                    )
            },
        ))
        .child(dynamic(move || {
            let items = props.items.get();
            let active_filter = filter_group.get();
            let show_headers = props.show_group_headers.get();
            let mode = props.layout_mode.get();
            let cols = props.grid_columns.get().clamp(1, 8) as u16;

            let mut groups: Vec<(SharedString, Vec<LongListMultiItem>)> = Vec::new();
            for item in items {
                if let Some(ref f) = active_filter
                    && !item.group.eq_ignore_ascii_case(f)
                {
                    continue;
                }
                if let Some((_, bucket)) = groups
                    .iter_mut()
                    .find(|(g, _)| g.eq_ignore_ascii_case(&item.group))
                {
                    bucket.push(item);
                } else {
                    groups.push((item.group.clone(), vec![item]));
                }
            }

            let mut col = view().w_full().flex_col().gap(px(tokens::SPACE_3));
            for (group_key, bucket) in groups {
                let mut g_col = view().w_full().flex_col().gap(px(tokens::SPACE_1));
                if show_headers {
                    let g_lbl = group_key.clone();
                    g_col = g_col.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(format!("Jump group {g_lbl}"))
                            .focusable(true)
                            .cursor_pointer()
                            .size(px(44.0))
                            .bg(move || t.accent())
                            .flex_col()
                            .items_start()
                            .justify_end()
                            .pl(px(6.0))
                            .pb(px(2.0))
                            .on_press(move || jump_open.update(|v| *v = !*v))
                            .child(
                                typography::title(text(g_lbl.to_lowercase()))
                                    .text_size(px(28.0))
                                    .line_height(px(30.0))
                                    .text_color(move || t.on_accent()),
                            ),
                    );
                }

                match mode {
                    LongListLayoutMode::List => {
                        for item in bucket {
                            let id_edge = item.id.clone();
                            let id_row = item.id.clone();
                            let id_chk = item.id.clone();
                            let title_edge = item.title.clone();
                            let title_row = item.title.clone();
                            let is_checked = computed(move || {
                                sel_ids.with(|s| s.iter().any(|x| x == &id_chk))
                            });

                            g_col = g_col.child(
                                view()
                                    .w_full()
                                    .min_h(px(tokens::TOUCH_TARGET))
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_2))
                                    .child(
                                        // Left edge multi-select trigger / sliding 30x30 Metro checkbox
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label(format!("Select {title_edge}"))
                                            .focusable(true)
                                            .cursor_pointer()
                                            .hit_slop(touch_hit_slop(24.0, 36.0))
                                            .focus_visible(move |s| {
                                                s.outline(px(tokens::BORDER))
                                                    .outline_color(move || t.accent())
                                            })
                                            .w(move || {
                                                if is_sel_mode.get() {
                                                    px(34.0)
                                                } else {
                                                    px(24.0)
                                                }
                                            })
                                            .h(px(36.0))
                                            .items_center()
                                            .justify_center()
                                            .on_press(move || {
                                                play_sound(WpSound::Tap);
                                                toggle_id(
                                                    id_edge.clone(),
                                                    !is_sel_mode.get_untracked(),
                                                );
                                            })
                                            .child(dynamic(move || {
                                                if is_sel_mode.get() {
                                                    let checked = is_checked.get();
                                                    view()
                                                        .size(px(26.0))
                                                        .border_2()
                                                        .border_color(move || {
                                                            if checked {
                                                                t.accent()
                                                            } else {
                                                                t.control_border()
                                                            }
                                                        })
                                                        .bg(move || {
                                                            if checked {
                                                                t.accent()
                                                            } else {
                                                                AdaptiveColor::TRANSPARENT
                                                            }
                                                        })
                                                        .items_center()
                                                        .justify_center()
                                                        .child(when(
                                                            move || checked,
                                                            move || {
                                                                icon(IconName::Check)
                                                                    .size(px(15.0))
                                                                    .text_color(move || {
                                                                        t.on_accent()
                                                                    })
                                                            },
                                                        ))
                                                        .into_element()
                                                } else {
                                                    // Subtle left-edge WP8 tap-to-select rail indicator
                                                    view()
                                                        .w(px(3.0))
                                                        .h(px(22.0))
                                                        .bg(move || t.border())
                                                        .into_element()
                                                }
                                            })),
                                    )
                                    .child(
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(title_row)
                                                .focusable(true)
                                                .cursor_pointer()
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .py(px(tokens::SPACE_2))
                                                .px(px(tokens::SPACE_2))
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .bg(move || {
                                                    if is_checked.get() {
                                                        t.accent().opacity(0.18)
                                                    } else {
                                                        AdaptiveColor::TRANSPARENT
                                                    }
                                                })
                                                .hover(|s| {
                                                    s.bg(move || t.foreground().opacity(0.07))
                                                })
                                                .active(|s| press_tilt(s, || false))
                                                .on_press(move || {
                                                    if is_sel_mode.get_untracked() {
                                                        toggle_id(id_row.clone(), false);
                                                    } else {
                                                        cx.emit(
                                                            LongListMultiSelectorEvent::ItemTap(
                                                                id_row.clone(),
                                                            ),
                                                        );
                                                    }
                                                }),
                                        )
                                        .child(item.icon.map(|ic| {
                                            icon(ic)
                                                .size(px(20.0))
                                                .text_color(move || t.foreground())
                                        }))
                                        .child(
                                            view()
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .flex_col()
                                                .gap(px(2.0))
                                                .child(
                                                    typography::title(text(item.title))
                                                        .number_of_lines(1)
                                                        .text_color(move || t.foreground()),
                                                )
                                                .child(item.subtitle.map(|sub| {
                                                    typography::body(text(sub))
                                                        .number_of_lines(1)
                                                        .text_color(move || t.subtle())
                                                })),
                                        )
                                        .child(item.meta.map(|m| {
                                            typography::caption(text(m))
                                                .tabular_nums()
                                                .text_color(move || t.subtle())
                                        })),
                                    ),
                            );
                        }
                    }
                    LongListLayoutMode::Grid => {
                        let grid_el = view()
                            .grid()
                            .grid_cols(cols)
                            .w_full()
                            .gap(px(tokens::SPACE_2))
                            .children(bucket.into_iter().map(move |item| {
                                let id_tap = item.id.clone();
                                let id_chk = item.id.clone();
                                let title_lbl = item.title.clone();
                                let is_checked = computed(move || {
                                    sel_ids.with(|s| s.iter().any(|x| x == &id_chk))
                                });

                                transition_colors(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label(title_lbl)
                                        .focusable(true)
                                        .cursor_pointer()
                                        .relative()
                                        .h(px(96.0))
                                        .p(px(tokens::SPACE_2))
                                        .bg(move || t.surface())
                                        .border_2()
                                        .border_color(move || {
                                            if is_sel_mode.get() {
                                                t.accent()
                                            } else {
                                                t.border()
                                            }
                                        })
                                        .flex_col()
                                        .justify_between()
                                        .active(|s| press_tilt(s, || false))
                                        .on_press(move || {
                                            play_sound(WpSound::Tap);
                                            if is_sel_mode.get_untracked() {
                                                toggle_id(id_tap.clone(), false);
                                            } else {
                                                cx.emit(LongListMultiSelectorEvent::ItemTap(
                                                    id_tap.clone(),
                                                ));
                                            }
                                        }),
                                )
                                .child(
                                    view()
                                        .flex_1()
                                        .items_center()
                                        .justify_center()
                                        .child(item.icon.map(|ic| {
                                            icon(ic)
                                                .size(px(26.0))
                                                .text_color(move || t.foreground())
                                        })),
                                )
                                .child(
                                    view()
                                        .w_full()
                                        .flex_col()
                                        .child(
                                            typography::caption(text(item.title))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .number_of_lines(1)
                                                .text_color(move || t.foreground()),
                                        )
                                        .child(item.subtitle.map(|sub| {
                                            typography::caption(text(sub))
                                                .number_of_lines(1)
                                                .text_color(move || t.subtle())
                                        })),
                                )
                                .child(when(
                                    move || is_checked.get(),
                                    move || {
                                        // Generic.xaml LongListMultiSelectorItemGridStyle top-right corner triangle + check
                                        view()
                                            .absolute()
                                            .top(px(0.0))
                                            .right(px(0.0))
                                            .size(px(30.0))
                                            .child(
                                                canvas(move || {
                                                    let fill =
                                                        resolve_canvas_color(t, t.accent());
                                                    Painter::new()
                                                        .fill_color(fill)
                                                        .begin_path()
                                                        .move_to(px(0.0), px(0.0))
                                                        .line_to(px(30.0), px(0.0))
                                                        .line_to(px(30.0), px(30.0))
                                                        .close_path()
                                                        .fill()
                                                        .finish()
                                                })
                                                .size_full(),
                                            )
                                            .child(
                                                view()
                                                    .absolute()
                                                    .top(px(2.0))
                                                    .right(px(2.0))
                                                    .child(
                                                        icon(IconName::Check)
                                                            .size(px(12.0))
                                                            .text_color(move || t.on_accent()),
                                                    ),
                                            )
                                    },
                                ))
                            }));
                        g_col = g_col.child(grid_el);
                    }
                }
                col = col.child(g_col);
            }
            col
        }))
}

/// Rust alias for [`LongListMultiSelector`] matching WP7 `Microsoft.Phone.Controls.MultiselectList`.
pub type MultiselectList = LongListMultiSelector;
/// Rust alias for [`LongListMultiSelectorProps`].
pub type MultiselectListProps = LongListMultiSelectorProps;
/// Rust alias for [`LongListMultiSelectorEvent`].
pub type MultiselectListEvent = LongListMultiSelectorEvent;
/// Rust alias for [`LongListMultiSelectorElement`].
pub type MultiselectListElement = LongListMultiSelectorElement;

/// Creates a [`MultiselectList`] element (alias for [`long_list_multi_selector`]).
pub fn multiselect_list() -> MultiselectListElement {
    long_list_multi_selector()
}

// ============================================================================
// TransferControl (Microsoft.Phone.Controls.TransferControl)
// ============================================================================

/// Lifecycle state of a background file transfer in [`TransferControl`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum TransferState {
    /// Actively downloading payload (default).
    #[default]
    Downloading,
    /// Actively uploading payload.
    Uploading,
    /// Transfer paused by user.
    Paused,
    /// Queued waiting for Wi-Fi connection.
    WaitingForWifi,
    /// Queued waiting for external power.
    WaitingForPower,
    /// Transfer finished successfully.
    Completed,
    /// Transfer failed with an error.
    Failed,
    /// Transfer was cancelled.
    Cancelled,
}

impl TransferState {
    fn default_label(self) -> &'static str {
        match self {
            Self::Downloading => "Downloading...",
            Self::Uploading => "Uploading...",
            Self::Paused => "Paused",
            Self::WaitingForWifi => "Waiting for Wi-Fi",
            Self::WaitingForPower => "Waiting for external power",
            Self::Completed => "Completed",
            Self::Failed => "Attention required · Tap retry",
            Self::Cancelled => "Cancelled",
        }
    }

    fn shows_progress_bar(self) -> bool {
        matches!(
            self,
            Self::Downloading | Self::Uploading | Self::Paused | Self::WaitingForWifi | Self::WaitingForPower
        )
    }
}

/// Props of [`TransferControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TransferControlProps {
    /// Transfer item display name (e.g. app or podcast title).
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Optional WP8 `Header` text shown above the progress bar (overrides `title` when set).
    pub header: Prop<Option<SharedString>>,
    /// Current transfer lifecycle state.
    #[prop(default)]
    pub state: Prop<TransferState>,
    /// Completion percentage in `0.0..=100.0`.
    #[prop(default)]
    pub progress: Prop<f32>,
    /// Optional byte progress text (e.g. `"18.4 MB / 42.0 MB"`).
    pub bytes_transferred: Prop<Option<SharedString>>,
    /// Optional custom status line overriding the default state message.
    pub status_text: Prop<Option<SharedString>>,
    /// Collapses the control automatically once `Completed` or `Cancelled` (default `false`).
    #[prop(default)]
    pub auto_hide: Prop<bool>,
    /// Optional leading Windows Phone icon inside the `44pt` accent tile.
    pub icon: Prop<Option<IconName>>,
}

/// Events emitted by [`TransferControl`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransferControlEvent {
    /// User pressed Pause on an active transfer.
    Pause,
    /// User pressed Resume on a paused or waiting transfer.
    Resume,
    /// User pressed Cancel on an unfinished transfer.
    Cancel,
    /// User pressed Retry on a failed transfer.
    Retry,
}

/// Windows Phone Toolkit `TransferControl`
/// (`Microsoft.Phone.Controls.TransferControl`): Store & Podcast style
/// background transfer row calibrated to `WP8/Themes/Generic.xaml` with `header`,
/// `4px` progress track, `12pt` semibold `status_text`, `auto_hide`, and action controls.
#[component]
pub fn TransferControl(
    props: TransferControlProps,
    cx: Scope<TransferControlEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let state = props.state;
    let pct = computed(move || props.progress.get().clamp(0.0, 100.0));
    let is_hidden = computed(move || {
        props.auto_hide.get()
            && matches!(state.get(), TransferState::Completed | TransferState::Cancelled)
    });

    let circle_btn = move |ic: IconName, a11y: &'static str| {
        transition_colors(
            view()
                .role(AccessibilityRole::Button)
                .label(a11y)
                .focusable(true)
                .cursor_pointer()
                .size(px(34.0))
                .rounded_full()
                .border_2()
                .border_color(move || t.control_border())
                .items_center()
                .justify_center()
                .hover(|s| s.border_color(move || t.accent()))
                .active(|s| press_tilt(s, || false)),
        )
        .child(icon(ic).size(px(15.0)).text_color(move || t.foreground()))
    };

    view()
        .w_full()
        .p(px(tokens::SPACE_3))
        .bg(move || t.surface())
        .border_1()
        .border_color(move || t.border())
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_3))
        .style_when(move || is_hidden.get(), |s| s.hidden())
        .child(
            view()
                .size(px(44.0))
                .flex_shrink_0()
                .bg(move || match state.get() {
                    TransferState::Failed => t.danger(),
                    TransferState::Cancelled => t.inset(),
                    _ => t.accent(),
                })
                .items_center()
                .justify_center()
                .child(
                    icon(props.icon.get_untracked().unwrap_or(IconName::Download))
                        .size(px(22.0))
                        .text_color(move || t.on_accent()),
                ),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_col()
                .gap(px(4.0))
                .child(
                    typography::title(text(move || {
                        props.header.get().unwrap_or_else(|| props.title.get())
                    }))
                    .number_of_lines(1)
                    .text_color(move || t.foreground()),
                )
                .child(when(
                    move || state.get().shows_progress_bar(),
                    move || {
                        view()
                            .w_full()
                            .h(px(4.0))
                            .bg(move || t.inset())
                            .child(
                                view()
                                    .h_full()
                                    .w(move || pct_val(pct.get()))
                                    .bg(move || match state.get() {
                                        TransferState::Failed => t.danger(),
                                        TransferState::Paused
                                        | TransferState::WaitingForWifi
                                        | TransferState::WaitingForPower => t.subtle(),
                                        _ => t.accent(),
                                    }),
                            )
                    },
                ))
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            typography::caption(text(move || {
                                props.status_text.get().unwrap_or_else(|| {
                                    SharedString::from(state.get().default_label())
                                })
                            }))
                            .font_weight(FontWeight::SEMIBOLD)
                            .number_of_lines(1)
                            .text_color(move || match state.get() {
                                TransferState::Failed => t.danger(),
                                _ => t.subtle(),
                            }),
                        )
                        .child(
                            typography::caption(text(move || {
                                props
                                    .bytes_transferred
                                    .get()
                                    .unwrap_or_else(|| format!("{:.0}%", pct.get()).into())
                            }))
                            .tabular_nums()
                            .text_color(move || t.subtle()),
                        ),
                ),
        )
        .child(dynamic(move || {
            let mut row = view().flex_row().items_center().gap(px(tokens::SPACE_2));
            match state.get() {
                TransferState::Downloading | TransferState::Uploading => {
                    row = row
                        .child(
                            circle_btn(IconName::Pause, "Pause transfer")
                                .on_press(move || cx.emit(TransferControlEvent::Pause)),
                        )
                        .child(
                            circle_btn(IconName::Close, "Cancel transfer")
                                .on_press(move || cx.emit(TransferControlEvent::Cancel)),
                        );
                }
                TransferState::Paused
                | TransferState::WaitingForWifi
                | TransferState::WaitingForPower => {
                    row = row
                        .child(
                            circle_btn(IconName::Play, "Resume transfer")
                                .on_press(move || cx.emit(TransferControlEvent::Resume)),
                        )
                        .child(
                            circle_btn(IconName::Close, "Cancel transfer")
                                .on_press(move || cx.emit(TransferControlEvent::Cancel)),
                        );
                }
                TransferState::Failed => {
                    row = row
                        .child(
                            circle_btn(IconName::Refresh, "Retry transfer")
                                .on_press(move || cx.emit(TransferControlEvent::Retry)),
                        )
                        .child(
                            circle_btn(IconName::Close, "Cancel transfer")
                                .on_press(move || cx.emit(TransferControlEvent::Cancel)),
                        );
                }
                TransferState::Completed | TransferState::Cancelled => {}
            }
            row
        }))
}

fn pct_val(p: f32) -> Length {
    Length::Definite(relative((p / 100.0).clamp(0.0, 1.0)))
}

// ============================================================================
// TurnstileFeather & TurnstileFeatherItem (WPToolkit TurnstileFeatherEffect)
// ============================================================================

#[derive(Clone)]
struct TurnstileFeatherContext {
    next_idx: Rc<Cell<u32>>,
    stagger_ms: Prop<u32>,
    trigger: Prop<u32>,
    backward: Prop<bool>,
}

/// Props of [`TurnstileFeather`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TurnstileFeatherProps {
    /// Delay increment in milliseconds between successive feathered items
    /// (default `40`, matching Microsoft `TurnstileFeatherEffect.ForwardInFeatheringDelay`).
    #[prop(default = 40)]
    pub stagger_ms: Prop<u32>,
    /// Plays the `BackwardIn` feathering storyboard (`+50° -> 0°`, `350ms`) when `true` (default `false`).
    #[prop(default)]
    pub backward: Prop<bool>,
    /// Monotonic counter; incrementing replays the 3D feathering cascade.
    #[prop(default)]
    pub trigger: Prop<u32>,
    /// [`TurnstileFeatherItem`] children.
    pub children: Prop<Children>,
}

/// Windows Phone Toolkit `TurnstileFeatherEffect` container: establishes a 3D
/// left-hinge perspective stage and coordinates staggered turnstile feathering
/// across [`TurnstileFeatherItem`] children calibrated to `TurnstileFeatherEffect.cs`.
#[component]
pub fn TurnstileFeather(props: TurnstileFeatherProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(TurnstileFeatherContext {
        next_idx: Rc::new(Cell::new(0)),
        stagger_ms: props.stagger_ms,
        trigger: props.trigger,
        backward: props.backward,
    });

    wp_perspective_stage(
        view()
            .w_full()
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .child(props.children),
    )
}

/// Props of [`TurnstileFeatherItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TurnstileFeatherItemProps {
    /// Explicit feathering order index (`FeatheringIndex`); auto-assigned sequentially when omitted.
    pub index: Prop<Option<u32>>,
    /// Content animated with staggered left-hinged 3D turnstile feathering.
    pub children: Prop<Children>,
}

/// Individual item inside [`TurnstileFeather`] rotating sequentially around the
/// left viewport hinge (`FeatheringIndex`).
#[component]
pub fn TurnstileFeatherItem(
    props: TurnstileFeatherItemProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let ctx = use_context::<TurnstileFeatherContext>();
    let auto_idx = ctx
        .as_ref()
        .map(|c| {
            let cur = c.next_idx.get();
            c.next_idx.set(cur.saturating_add(1));
            cur
        })
        .unwrap_or(0);

    let item_motion = motion();
    let ctx_eff = ctx.clone();
    effect(move || {
        let _trig = ctx_eff.as_ref().map(|c| c.trigger.get());
        let idx = props.index.get().unwrap_or(auto_idx);
        let is_back = ctx_eff.as_ref().is_some_and(|c| c.backward.get());
        let step = ctx_eff
            .as_ref()
            .map(|c| c.stagger_ms.get())
            .unwrap_or(if is_back { 50 } else { 40 });
        let delay = (idx.saturating_mul(step)).min(550) as f32;
        let base = if is_back {
            turnstile_back_in()
        } else {
            turnstile_forward_in()
        };
        let spec = base.timing(|t| t.delay(delay));
        play_motion(&item_motion, spec);
    });

    view()
        .w_full()
        .origin_left()
        .bind_motion(&item_motion)
        .child(props.children)
}

// ============================================================================
// GridView (Windows.UI.Xaml.Controls.GridView)
// ============================================================================

/// Selection mode of [`GridView`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum GridViewSelectionMode {
    /// Items are clickable but not selectable.
    None,
    /// At most one grid tile can be selected at a time (default).
    #[default]
    Single,
    /// Multiple grid tiles can be toggled simultaneously.
    Multiple,
}

/// Tile item displayed inside [`GridView`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct GridViewItem {
    /// Unique item identifier returned in events.
    pub id: SharedString,
    /// Primary title rendered at the bottom-left of the tile.
    pub title: SharedString,
    /// Optional short subtitle line.
    pub subtitle: Option<SharedString>,
    /// Optional centered Windows Phone icon.
    pub icon: Option<IconName>,
    /// Optional per-item WP8 accent color fill.
    pub accent: Option<WpAccent>,
    /// Optional top-left badge text.
    pub badge: Option<SharedString>,
}

impl GridViewItem {
    /// Creates a new [`GridViewItem`] with `id` and `title`.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            icon: None,
            accent: None,
            badge: None,
        }
    }

    /// Sets the subtitle line.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets the centered icon glyph.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets a custom WP8 accent fill color for this grid cell.
    pub fn accent(mut self, accent: WpAccent) -> Self {
        self.accent = Some(accent);
        self
    }

    /// Sets a short top-left badge string.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

/// Props of [`GridView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GridViewProps {
    /// Items rendered in the uniform Metro grid.
    #[prop(default)]
    pub items: Prop<Vec<GridViewItem>>,
    /// Number of columns in the grid (default `3`).
    #[prop(default = 3)]
    pub columns: Prop<u32>,
    /// Gap in points between grid cells (default `8.0`).
    #[prop(default = 8.0)]
    pub gap: Prop<f32>,
    /// Uniform height in points of each grid cell (default `104.0`).
    #[prop(default = 104.0)]
    pub cell_height: Prop<f32>,
    /// Selection mode (`"none"`, `"single"`, `"multiple"`).
    #[prop(default)]
    pub selection_mode: Prop<GridViewSelectionMode>,
    /// Controlled list of selected item IDs.
    pub selected_ids: Prop<Option<Vec<SharedString>>>,
}

/// Events emitted by [`GridView`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GridViewEvent {
    /// User clicked a grid item.
    #[args(id)]
    ItemClick(SharedString),
    /// Selected item IDs changed.
    #[args(selected)]
    SelectionChange(Vec<SharedString>),
}

/// WP8 WinRT XAML `GridView` (`Windows.UI.Xaml.Controls.GridView`):
/// uniform sharp-edged Metro tile grid supporting `None`/`Single`/`Multiple`
/// selection with top-right accent check badges.
#[component]
pub fn GridView(props: GridViewProps, cx: Scope<GridViewEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_sel = signal(Vec::<SharedString>::new());
    let sel_ids = computed(move || props.selected_ids.get().unwrap_or_else(|| own_sel.get()));

    view()
        .w_full()
        .child(dynamic(move || {
            let cols = props.columns.get().max(1);
            let gap = props.gap.get().max(0.0);
            let cell_h = props.cell_height.get().max(64.0);
            let items = props.items.get();
            view()
                .grid()
                .grid_cols(cols as u16)
                .w_full()
                .gap(px(gap))
                .children(items.into_iter().map(move |item| {
                    let id_press = item.id.clone();
                    let id_cmp = item.id.clone();
                    let is_sel =
                        computed(move || sel_ids.with(|list| list.iter().any(|x| x == &id_cmp)));
                    let has_accent = item.accent.is_some();
                    let bg_col = move || match item.accent {
                        Some(a) => resolve_accent_bg(t, Some(a)),
                        None => t.surface(),
                    };
                    let fg_col = move || {
                        if has_accent {
                            resolve_accent_fg(t, item.accent)
                        } else {
                            t.foreground()
                        }
                    };

                    transition_colors(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(item.title.clone())
                            .focusable(true)
                            .cursor_pointer()
                            .relative()
                            .w_full()
                            .h(px(cell_h))
                            .p(px(tokens::SPACE_2))
                            .bg(bg_col)
                            .border_2()
                            .border_color(move || {
                                if is_sel.get() {
                                    t.accent()
                                } else if has_accent {
                                    AdaptiveColor::TRANSPARENT
                                } else {
                                    t.border()
                                }
                            })
                            .flex_col()
                            .justify_between()
                            .active(|s| press_tilt(s, || false))
                            .on_press(move || {
                                cx.emit(GridViewEvent::ItemClick(id_press.clone()));
                                let mode = props.selection_mode.get_untracked();
                                if mode == GridViewSelectionMode::None {
                                    return;
                                }
                                let mut next = sel_ids.get_untracked();
                                match mode {
                                    GridViewSelectionMode::Single => {
                                        if next.first() == Some(&id_press) {
                                            next.clear();
                                        } else {
                                            next = vec![id_press.clone()];
                                        }
                                    }
                                    GridViewSelectionMode::Multiple => {
                                        if let Some(pos) =
                                            next.iter().position(|x| x == &id_press)
                                        {
                                            next.remove(pos);
                                        } else {
                                            next.push(id_press.clone());
                                        }
                                    }
                                    GridViewSelectionMode::None => {}
                                }
                                if props.selected_ids.get_untracked().is_none() {
                                    own_sel.set(next.clone());
                                }
                                cx.emit(GridViewEvent::SelectionChange(next));
                            }),
                    )
                    .child(when(
                        move || is_sel.get(),
                        move || {
                            view()
                                .absolute()
                                .top_0()
                                .right(px(0.0))
                                .size(px(22.0))
                                .bg(move || t.accent())
                                .items_center()
                                .justify_center()
                                .child(
                                    icon(IconName::Check)
                                        .size(px(13.0))
                                        .text_color(move || t.on_accent()),
                                )
                        },
                    ))
                    .child(
                        view()
                            .w_full()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(item.badge.map(|b| {
                                typography::caption(text(b))
                                    .tabular_nums()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(fg_col)
                            })),
                    )
                    .child(
                        view()
                            .flex_1()
                            .items_center()
                            .justify_center()
                            .child(item.icon.map(|ic| {
                                icon(ic).size(px(26.0)).text_color(fg_col)
                            })),
                    )
                    .child(
                        view()
                            .w_full()
                            .flex_col()
                            .child(
                                typography::caption(text(item.title))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .number_of_lines(1)
                                    .text_color(fg_col),
                            )
                            .child(item.subtitle.map(|sub| {
                                typography::caption(text(sub))
                                    .text_size(px(10.0))
                                    .number_of_lines(1)
                                    .text_color(move || {
                                        if has_accent {
                                            fg_col()
                                        } else {
                                            t.subtle()
                                        }
                                    })
                            })),
                    )
                }))
        }))
}

// ============================================================================
// PickerFlyout & ListPickerFlyout (Windows.UI.Xaml.Controls)
// ============================================================================

/// Props of [`PickerFlyout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PickerFlyoutProps {
    /// Controlled open state of the full-screen phone picker flyout.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Main `34pt` Light Metro flyout heading.
    pub title: Prop<SharedString>,
    /// Optional uppercase kicker rendered above `title`.
    pub app_title: Prop<Option<SharedString>>,
    /// Shows the bottom confirm (`✓`) / cancel (`✕`) ApplicationBar (default `true`).
    #[prop(default = true)]
    pub confirmation_visible: Prop<bool>,
    /// Custom body content hosted inside the picker flyout.
    pub children: Prop<Children>,
}

/// Events emitted by [`PickerFlyout`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PickerFlyoutEvent {
    /// User pressed the confirm (`✓`) button.
    Confirmed,
    /// User pressed the cancel (`✕`) button.
    Cancelled,
    /// Open state changed.
    #[args(open)]
    OpenChange(bool),
}

/// WP8 WinRT XAML `PickerFlyout`
/// (`Windows.UI.Xaml.Controls.PickerFlyout`): full-screen modal phone picker
/// surface hosting arbitrary custom content with a docked bottom confirm/cancel bar.
#[component]
pub fn PickerFlyout(props: PickerFlyoutProps, cx: Scope<PickerFlyoutEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));
    let set_open = move |next: bool| {
        if is_open.get_untracked() == next {
            return;
        }
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(PickerFlyoutEvent::OpenChange(next));
    };

    let presence = WpPresence::new(move || is_open.get(), 260.0, 160.0);
    let rotate_y = presence.progress.interpolate(&[0.0, 1.0], &[-24.0, 0.0]);

    when(
        move || presence.mounted.get(),
        move || {
            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        cx.emit(PickerFlyoutEvent::Cancelled);
                        set_open(false);
                    }
                })
                .child(
                    wp_perspective_stage(
                        view()
                            .w_full()
                            .h_full()
                            .pointer_events(move || presence.pointer_events()),
                    )
                    .child(
                        view()
                            .size_full()
                            .origin_left()
                            .bg(move || t.background())
                            .pt(move || px(safe_area().top.0))
                            .pb(move || ime_bottom_inset(0.0))
                            .pl(move || safe_left(0.0))
                            .pr(move || safe_right(0.0))
                            .flex_col()
                            .bind_opacity(&presence.progress)
                            .bind_transform(TransformKind::RotateY, &rotate_y)
                            .child(
                                view()
                                    .w_full()
                                    .px(px(tokens::SPACE_6))
                                    .pt(px(tokens::SPACE_6))
                                    .pb(px(tokens::SPACE_3))
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(dynamic(move || {
                                        props.app_title.get().map(|k| {
                                            typography::kicker(text(k))
                                                .text_color(move || t.foreground())
                                                .into_element()
                                        })
                                    }))
                                    .child(
                                        typography::subheader(text(move || {
                                            props.title.get().to_lowercase()
                                        }))
                                        .text_color(move || t.foreground()),
                                    ),
                            )
                            .child(
                                wp_scroll()
                                    .flex_1()
                                    .min_h(px(0.0))
                                    .w_full()
                                    .child(
                                        view()
                                            .w_full()
                                            .px(px(tokens::SPACE_6))
                                            .pb(px(tokens::SPACE_6))
                                            .flex_col()
                                            .gap(px(tokens::SPACE_3))
                                            .child(props.children),
                                    ),
                            )
                            .child(when(
                                move || props.confirmation_visible.get(),
                                move || {
                                    application_bar()
                                        .child(
                                            app_bar_button()
                                                .label(move || crate::wp_text("done"))
                                                .icon(IconName::Check)
                                                .on_press(move || {
                                                    cx.emit(PickerFlyoutEvent::Confirmed);
                                                    set_open(false);
                                                }),
                                        )
                                        .child(
                                            app_bar_button()
                                                .label(move || crate::wp_text("cancel"))
                                                .icon(IconName::Close)
                                                .on_press(move || {
                                                    cx.emit(PickerFlyoutEvent::Cancelled);
                                                    set_open(false);
                                                }),
                                        )
                                },
                            )),
                    ),
                )
        },
    )
}

/// Props of [`ListPickerFlyout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListPickerFlyoutProps {
    /// Controlled open state of the full-screen list picker flyout.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Main `34pt` Light Metro flyout heading.
    pub title: Prop<SharedString>,
    /// Optional uppercase kicker above `title`.
    pub app_title: Prop<Option<SharedString>>,
    /// Selectable list items.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// Enables multi-select checkboxes and bottom confirm bar when `true` (default `false`).
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Controlled single selected value.
    pub value: Prop<Option<SharedString>>,
    /// Controlled multi-selected values.
    pub values: Prop<Option<Vec<SharedString>>>,
}

/// Events emitted by [`ListPickerFlyout`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListPickerFlyoutEvent {
    /// Single item picked (emitted when `multiple` is `false`).
    #[args(value)]
    Pick(SharedString),
    /// Multiple items confirmed (emitted when `multiple` is `true`).
    #[args(values)]
    PickMultiple(Vec<SharedString>),
    /// Flyout cancelled without confirming.
    Cancel,
    /// Open state changed.
    #[args(open)]
    OpenChange(bool),
}

/// WP8 WinRT XAML `ListPickerFlyout`
/// (`Windows.UI.Xaml.Controls.ListPickerFlyout`): full-screen single or
/// multi-select list picker overlay triggered from any button or settings row.
#[component]
pub fn ListPickerFlyout(
    props: ListPickerFlyoutProps,
    cx: Scope<ListPickerFlyoutEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let own_val = signal(None::<SharedString>);
    let draft_multi = signal(Vec::<SharedString>::new());

    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));
    let cur_val = computed(move || props.value.get().or_else(|| own_val.get()));

    effect(move || {
        if is_open.get() && props.multiple.get_untracked() {
            if let Some(v) = props.values.get_untracked() {
                draft_multi.set(v);
            }
        }
    });

    let set_open = move |next: bool| {
        if is_open.get_untracked() == next {
            return;
        }
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(ListPickerFlyoutEvent::OpenChange(next));
    };

    let presence = WpPresence::new(move || is_open.get(), 260.0, 160.0);
    let rotate_y = presence.progress.interpolate(&[0.0, 1.0], &[-24.0, 0.0]);

    when(
        move || presence.mounted.get(),
        move || {
            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        cx.emit(ListPickerFlyoutEvent::Cancel);
                        set_open(false);
                    }
                })
                .child(
                    wp_perspective_stage(
                        view()
                            .w_full()
                            .h_full()
                            .pointer_events(move || presence.pointer_events()),
                    )
                    .child(
                        view()
                            .size_full()
                            .origin_left()
                            .bg(move || t.background())
                            .pt(move || px(safe_area().top.0))
                            .pb(move || px(safe_area().bottom.0))
                            .pl(move || safe_left(0.0))
                            .pr(move || safe_right(0.0))
                            .flex_col()
                            .bind_opacity(&presence.progress)
                            .bind_transform(TransformKind::RotateY, &rotate_y)
                    .child(
                        view()
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .pt(px(tokens::SPACE_6))
                            .pb(px(tokens::SPACE_3))
                            .flex_col()
                            .gap(px(2.0))
                            .child(dynamic(move || {
                                props.app_title.get().map(|k| {
                                    typography::kicker(text(k))
                                        .text_color(move || t.foreground())
                                        .into_element()
                                })
                            }))
                            .child(
                                typography::subheader(text(move || {
                                    props.title.get().to_lowercase()
                                }))
                                .text_color(move || t.foreground()),
                            ),
                    )
                    .child(
                        wp_scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .child(dynamic(move || {
                                let is_multi = props.multiple.get();
                                let items = props.items.get();
                                let mut col = view()
                                    .w_full()
                                    .px(px(tokens::SPACE_6))
                                    .pb(px(tokens::SPACE_6))
                                    .flex_col()
                                    .gap(px(tokens::SPACE_1));
                                for item in items {
                                    let val_click = item.value.clone();
                                    let val_cmp = item.value.clone();
                                    let lbl = item.label.clone();
                                    let is_selected = computed(move || {
                                        if is_multi {
                                            draft_multi.with(|v| v.iter().any(|x| x == &val_cmp))
                                        } else {
                                            cur_val.get().as_ref() == Some(&val_cmp)
                                        }
                                    });
                                    col = col.child(
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(lbl.clone())
                                                .focusable(true)
                                                .cursor_pointer()
                                                .w_full()
                                                .min_h(px(tokens::TOUCH_TARGET))
                                                .py(px(tokens::SPACE_2))
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .hover(|s| {
                                                    s.bg(move || t.foreground().opacity(0.07))
                                                })
                                                .active(|s| press_tilt(s, || false))
                                                .on_press(move || {
                                                    play_sound(WpSound::Tap);
                                                    if is_multi {
                                                        draft_multi.update(|list| {
                                                            if let Some(pos) = list
                                                                .iter()
                                                                .position(|x| x == &val_click)
                                                            {
                                                                list.remove(pos);
                                                            } else {
                                                                list.push(val_click.clone());
                                                            }
                                                        });
                                                    } else {
                                                        if props.value.get_untracked().is_none() {
                                                            own_val.set(Some(val_click.clone()));
                                                        }
                                                        cx.emit(ListPickerFlyoutEvent::Pick(
                                                            val_click.clone(),
                                                        ));
                                                        set_open(false);
                                                    }
                                                }),
                                        )
                                        .child(when(
                                            move || is_multi,
                                            move || {
                                                let sel = is_selected.get();
                                                view()
                                                    .size(px(26.0))
                                                    .border_2()
                                                    .border_color(move || {
                                                        if sel {
                                                            t.accent()
                                                        } else {
                                                            t.control_border()
                                                        }
                                                    })
                                                    .bg(move || {
                                                        if sel {
                                                            t.accent()
                                                        } else {
                                                            AdaptiveColor::TRANSPARENT
                                                        }
                                                    })
                                                    .items_center()
                                                    .justify_center()
                                                    .child(when(
                                                        move || sel,
                                                        move || {
                                                            icon(IconName::Check)
                                                                .size(px(14.0))
                                                                .text_color(move || t.on_accent())
                                                        },
                                                    ))
                                            },
                                        ))
                                        .child(
                                            typography::title(text(lbl)).text_color(move || {
                                                if is_selected.get() {
                                                    t.accent()
                                                } else {
                                                    t.foreground()
                                                }
                                            }),
                                        ),
                                    );
                                }
                                col
                            })),
                    )
                    .child(
                        application_bar()
                            .child(when(
                                move || props.multiple.get(),
                                move || {
                                    app_bar_button()
                                        .label(move || crate::wp_text("done"))
                                        .icon(IconName::Check)
                                        .on_press(move || {
                                            cx.emit(ListPickerFlyoutEvent::PickMultiple(
                                                draft_multi.get_untracked(),
                                            ));
                                            set_open(false);
                                        })
                                },
                            ))
                            .child(
                                app_bar_button()
                                    .label(move || crate::wp_text("cancel"))
                                    .icon(IconName::Close)
                                    .on_press(move || {
                                        cx.emit(ListPickerFlyoutEvent::Cancel);
                                        set_open(false);
                                    }),
                            ),
                    ),
                ),
            )
        },
    )
}

// ============================================================================
// RoundButton & RoundToggleButton (Coding4Fun.Toolkit.Controls)
// ============================================================================

/// Props of [`RoundButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RoundButtonProps {
    /// Windows Phone icon centered inside the circular `2px`-bordered ring.
    pub icon: Prop<Option<IconName>>,
    /// Optional short lowercase caption rendered beneath the circular ring.
    pub label: Prop<Option<SharedString>>,
    /// Outer ring diameter in points (default `44.0`).
    #[prop(default = 44.0)]
    pub size: Prop<f32>,
    /// Disables presses when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional accessible label overriding `label`.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`RoundButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RoundButtonEvent {
    /// Circular button was pressed.
    Press,
}

/// Coding4Fun Toolkit `RoundButton` (`Coding4Fun.Toolkit.Controls.RoundButton`):
/// standalone in-page circular `2px`-bordered Metro icon button with optional
/// caption label and reverse-video press inversion.
#[component]
pub fn RoundButton(props: RoundButtonProps, cx: Scope<RoundButtonEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let pressed = signal(false);
    let is_disabled = move || props.disabled.get();
    let diameter = move || props.size.get().max(32.0);

    view()
        .role(AccessibilityRole::Button)
        .label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| props.label.get())
                .unwrap_or_else(|| {
                    props
                        .icon
                        .get()
                        .map(|ic| format!("{ic:?}").into())
                        .unwrap_or_else(|| SharedString::from("Button"))
                })
        })
        .focusable(move || !is_disabled())
        .disabled(is_disabled)
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap(px(4.0))
        .on_press_down(move |_: &PressEvent| {
            if !is_disabled() {
                pressed.set(true);
            }
        })
        .on_press_up(move |_: &PressEvent| pressed.set(false))
        .on_mouse_leave(move |_: &MouseEvent| pressed.set(false))
        .active(move |s| press_tilt(s, is_disabled))
        .on_press(move || {
            if !is_disabled() {
                play_sound(WpSound::Tap);
                cx.emit(RoundButtonEvent::Press);
            }
        })
        .child(
            transition_colors(
                view()
                    .size(move || px(diameter()))
                    .rounded_full()
                    .border_2()
                    .border_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else {
                            t.control_border()
                        }
                    })
                    .bg(move || {
                        if pressed.get() && !is_disabled() {
                            t.contrast_bg()
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .items_center()
                    .justify_center(),
            )
            .child(dynamic(move || {
                props.icon.get().map(|ic| {
                    icon(ic)
                        .size(move || px(diameter() * 0.46))
                        .text_color(move || {
                            if is_disabled() {
                                t.disabled()
                            } else if pressed.get() {
                                t.contrast_fg()
                            } else {
                                t.foreground()
                            }
                        })
                        .into_element()
                })
            })),
        )
        .child(dynamic(move || {
            props.label.get().map(|lbl| {
                typography::caption(text(lbl.to_lowercase()))
                    .text_size(px(11.0))
                    .text_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else {
                            t.subtle()
                        }
                    })
                    .into_element()
            })
        }))
}

/// Props of [`RoundToggleButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RoundToggleButtonProps {
    /// Windows Phone icon centered inside the circular `2px`-bordered ring.
    pub icon: Prop<Option<IconName>>,
    /// Optional short lowercase caption rendered beneath the circular ring.
    pub label: Prop<Option<SharedString>>,
    /// Controlled checked state.
    pub checked: Prop<Option<bool>>,
    /// Initial checked state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// Outer ring diameter in points (default `44.0`).
    #[prop(default = 44.0)]
    pub size: Prop<f32>,
    /// Disables toggling when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional accessible label overriding `label`.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`RoundToggleButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RoundToggleButtonEvent {
    /// Toggle checked state changed.
    #[args(checked)]
    Change(bool),
}

/// Coding4Fun Toolkit `RoundToggleButton`
/// (`Coding4Fun.Toolkit.Controls.RoundToggleButton`): standalone circular
/// `2px`-bordered Metro toggle button filling with `PhoneAccentBrush` when active.
#[component]
pub fn RoundToggleButton(
    props: RoundToggleButtonProps,
    cx: Scope<RoundToggleButtonEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_checked = signal(props.default_checked.get_untracked());
    let is_checked =
        computed(move || props.checked.get().unwrap_or_else(|| own_checked.get()));
    let is_disabled = move || props.disabled.get();
    let diameter = move || props.size.get().max(32.0);

    view()
        .role(AccessibilityRole::Button)
        .label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| props.label.get())
                .unwrap_or_else(|| {
                    props
                        .icon
                        .get()
                        .map(|ic| format!("{ic:?}").into())
                        .unwrap_or_else(|| SharedString::from("Toggle"))
                })
        })
        .focusable(move || !is_disabled())
        .disabled(is_disabled)
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap(px(4.0))
        .active(move |s| press_tilt(s, is_disabled))
        .on_press(move || {
            if !is_disabled() {
                play_sound(WpSound::Tap);
                let next = !is_checked.get_untracked();
                if props.checked.get_untracked().is_none() {
                    own_checked.set(next);
                }
                cx.emit(RoundToggleButtonEvent::Change(next));
            }
        })
        .child(
            transition_colors(
                view()
                    .size(move || px(diameter()))
                    .rounded_full()
                    .border_2()
                    .border_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else if is_checked.get() {
                            t.accent()
                        } else {
                            t.control_border()
                        }
                    })
                    .bg(move || {
                        if is_checked.get() {
                            t.accent()
                        } else {
                            AdaptiveColor::TRANSPARENT
                        }
                    })
                    .items_center()
                    .justify_center(),
            )
            .child(dynamic(move || {
                props.icon.get().map(|ic| {
                    icon(ic)
                        .size(move || px(diameter() * 0.46))
                        .text_color(move || {
                            if is_disabled() {
                                t.disabled()
                            } else if is_checked.get() {
                                t.on_accent()
                            } else {
                                t.foreground()
                            }
                        })
                        .into_element()
                })
            })),
        )
        .child(dynamic(move || {
            props.label.get().map(|lbl| {
                typography::caption(text(lbl.to_lowercase()))
                    .text_size(px(11.0))
                    .text_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else if is_checked.get() {
                            t.accent()
                        } else {
                            t.subtle()
                        }
                    })
                    .into_element()
            })
        }))
}

// ============================================================================
// InputPrompt & AboutPrompt (Coding4Fun.Toolkit.Controls)
// ============================================================================

/// Props of [`InputPrompt`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputPromptProps {
    /// Controlled open state of the prompt dialog.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Prompt heading (e.g. `"rename folder"`).
    pub title: Prop<SharedString>,
    /// Optional descriptive prompt message.
    pub message: Prop<Option<SharedString>>,
    /// Optional placeholder inside the input box.
    pub placeholder: Prop<Option<SharedString>>,
    /// Initial input value when opened.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Masks text entry using [`PasswordBox`](crate::PasswordBox) when `true` (default `false`).
    #[prop(default)]
    pub is_password: Prop<bool>,
    /// Primary submit button label (defaults to `"ok"`).
    pub submit_label: Prop<Option<SharedString>>,
    /// Secondary cancel button label (defaults to `"cancel"`).
    pub cancel_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`InputPrompt`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputPromptEvent {
    /// User submitted the entered text.
    #[args(value)]
    Submit(SharedString),
    /// User cancelled the prompt.
    Cancel,
    /// Prompt open state changed.
    #[args(open)]
    OpenChange(bool),
}

/// Coding4Fun Toolkit `InputPrompt` / `PasswordInputPrompt`: top-docked WP
/// `PhoneChromeBrush` modal band containing an input box and `ok` / `cancel` buttons.
#[component]
pub fn InputPrompt(props: InputPromptProps, cx: Scope<InputPromptEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let draft = signal(props.default_value.get_untracked());
    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));

    effect(move || {
        if is_open.get() {
            draft.set(props.default_value.get_untracked());
        }
    });

    let set_open = move |next: bool| {
        if is_open.get_untracked() == next {
            return;
        }
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(InputPromptEvent::OpenChange(next));
    };

    let presence = WpPresence::with_default(move || is_open.get());

    when(
        move || presence.mounted.get(),
        move || {
            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        cx.emit(InputPromptEvent::Cancel);
                        set_open(false);
                    }
                })
                .child(
                    view()
                        .size_full()
                        .bg(move || t.scrim())
                        .pb(move || ime_bottom_inset(0.0))
                        .flex_col()
                        .justify_start()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .child(
                            view()
                                .w_full()
                                .bg(move || t.chrome())
                                .border_b_1()
                                .border_color(move || t.border())
                                .pt(move || px(tokens::SPACE_6 + safe_area().top.0))
                                .pb(px(tokens::SPACE_6))
                                .pl(move || safe_left(tokens::SPACE_6))
                                .pr(move || safe_right(tokens::SPACE_6))
                                .flex_col()
                                .gap(px(tokens::SPACE_3))
                                .child(
                                    typography::title(text(move || props.title.get().to_lowercase()))
                                        .text_color(move || t.foreground()),
                                )
                                .child(dynamic(move || {
                                    props.message.get().map(|m| {
                                        typography::body(text(m))
                                            .text_color(move || t.subtle())
                                            .into_element()
                                    })
                                }))
                                .child(dynamic(move || {
                                    if props.is_password.get() {
                                        password_box()
                                            .auto_focus(true)
                                            .return_key_type(ReturnKeyType::Done)
                                            .placeholder(move || props.placeholder.get())
                                            .value(move || Some(draft.get()))
                                            .on_change(move |v: &SharedString| draft.set(v.clone()))
                                            .on_submit(move |v: &SharedString| {
                                                cx.emit(InputPromptEvent::Submit(v.clone()));
                                                set_open(false);
                                            })
                                            .into_element()
                                    } else {
                                        input()
                                            .auto_focus(true)
                                            .return_key_type(ReturnKeyType::Done)
                                            .placeholder(move || props.placeholder.get())
                                            .value(move || Some(draft.get()))
                                            .on_change(move |v: &SharedString| draft.set(v.clone()))
                                            .on_submit(move |v: &SharedString| {
                                                cx.emit(InputPromptEvent::Submit(v.clone()));
                                                set_open(false);
                                            })
                                            .into_element()
                                    }
                                }))
                                .child(
                                    view()
                                        .w_full()
                                        .pt(px(tokens::SPACE_2))
                                        .flex_row()
                                        .gap(px(tokens::SPACE_3))
                                        .child(
                                            view().flex_1().child(
                                                button(move || {
                                                    props
                                                        .submit_label
                                                        .get()
                                                        .unwrap_or_else(|| crate::wp_text("ok"))
                                                })
                                                .w_full()
                                                .primary()
                                                .on_press(move || {
                                                    cx.emit(InputPromptEvent::Submit(
                                                        draft.get_untracked(),
                                                    ));
                                                    set_open(false);
                                                }),
                                            ),
                                        )
                                        .child(
                                            view().flex_1().child(
                                                button(move || {
                                                    props
                                                        .cancel_label
                                                        .get()
                                                        .unwrap_or_else(|| crate::wp_text("cancel"))
                                                })
                                                .w_full()
                                                .on_press(move || {
                                                    cx.emit(InputPromptEvent::Cancel);
                                                    set_open(false);
                                                }),
                                            ),
                                        ),
                                ),
                        )
                        .child(
                            view()
                                .flex_1()
                                .w_full()
                                .on_press(move || {
                                    if !presence.closing.get_untracked() {
                                        cx.emit(InputPromptEvent::Cancel);
                                        set_open(false);
                                    }
                                }),
                        ),
                )
        },
    )
}

/// Props of [`AboutPrompt`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AboutPromptProps {
    /// Controlled open state of the about dialog.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Application name displayed in large Metro typography.
    pub app_title: Prop<SharedString>,
    /// Optional version label (e.g. `"version 1.0.0"`).
    pub version: Prop<Option<SharedString>>,
    /// Optional author or publisher line.
    pub author: Prop<Option<SharedString>>,
    /// Optional short app description.
    pub description: Prop<Option<SharedString>>,
    /// Optional website URL displayed in accent color.
    pub website: Prop<Option<SharedString>>,
    /// Optional support email address.
    pub support_email: Prop<Option<SharedString>>,
    /// Optional copyright or legal footer line.
    pub footer: Prop<Option<SharedString>>,
}

/// Events emitted by [`AboutPrompt`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AboutPromptEvent {
    /// User dismissed the about prompt.
    Close,
    /// Open state changed.
    #[args(open)]
    OpenChange(bool),
}

/// Coding4Fun Toolkit `AboutPrompt` (`Coding4Fun.Toolkit.Controls.AboutPrompt`):
/// standardized Windows Phone Metro `"about"` metadata modal band.
#[component]
pub fn AboutPrompt(props: AboutPromptProps, cx: Scope<AboutPromptEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));

    let set_open = move |next: bool| {
        if is_open.get_untracked() == next {
            return;
        }
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(AboutPromptEvent::OpenChange(next));
    };

    let presence = WpPresence::with_default(move || is_open.get());

    when(
        move || presence.mounted.get(),
        move || {
            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        cx.emit(AboutPromptEvent::Close);
                        set_open(false);
                    }
                })
                .child(
                    view()
                        .size_full()
                        .bg(move || t.scrim())
                        .flex_col()
                        .justify_start()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .child(
                            view()
                                .w_full()
                                .bg(move || t.chrome())
                                .border_b_1()
                                .border_color(move || t.border())
                                .pt(move || px(tokens::SPACE_6 + safe_area().top.0))
                                .pb(px(tokens::SPACE_6))
                                .pl(move || safe_left(tokens::SPACE_6))
                                .pr(move || safe_right(tokens::SPACE_6))
                                .flex_col()
                                .gap(px(tokens::SPACE_2))
                                .child(
                                    typography::kicker(text("ABOUT")).text_color(move || t.subtle()),
                                )
                                .child(
                                    typography::subheader(text(move || {
                                        props.app_title.get().to_lowercase()
                                    }))
                                    .text_color(move || t.foreground()),
                                )
                                .child(dynamic(move || {
                                    props.version.get().map(|v| {
                                        typography::body(text(v))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(move || t.accent())
                                            .into_element()
                                    })
                                }))
                                .child(dynamic(move || {
                                    props.author.get().map(|a| {
                                        typography::body(text(a))
                                            .text_color(move || t.foreground())
                                            .into_element()
                                    })
                                }))
                                .child(dynamic(move || {
                                    props.description.get().map(|d| {
                                        typography::body(text(d))
                                            .text_color(move || t.subtle())
                                            .into_element()
                                    })
                                }))
                                .child(dynamic(move || {
                                    props.website.get().map(|w| {
                                        typography::caption(text(w))
                                            .text_color(move || t.accent())
                                            .into_element()
                                    })
                                }))
                                .child(dynamic(move || {
                                    props.support_email.get().map(|e| {
                                        typography::caption(text(e))
                                            .text_color(move || t.accent())
                                            .into_element()
                                    })
                                }))
                                .child(dynamic(move || {
                                    props.footer.get().map(|f| {
                                        typography::caption(text(f))
                                            .text_color(move || t.subtle())
                                            .into_element()
                                    })
                                }))
                                .child(
                                    view().pt(px(tokens::SPACE_3)).child(
                                        button(move || crate::wp_text("ok")).primary().on_press(move || {
                                            cx.emit(AboutPromptEvent::Close);
                                            set_open(false);
                                        }),
                                    ),
                                ),
                        )
                        .child(
                            view()
                                .flex_1()
                                .w_full()
                                .on_press(move || {
                                    if !presence.closing.get_untracked() {
                                        cx.emit(AboutPromptEvent::Close);
                                        set_open(false);
                                    }
                                }),
                        ),
                )
        },
    )
}

// ============================================================================
// TimeSpanPicker (Coding4Fun.Toolkit.Controls.TimeSpanPicker)
// ============================================================================

/// Duration value (`hours`, `minutes`, `seconds`) edited by [`TimeSpanPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, JsObject)]
pub struct TimeSpanValue {
    /// Hours component (`0..=23`).
    #[prop(default)]
    pub hours: u32,
    /// Minutes component (`0..=59`).
    #[prop(default)]
    pub minutes: u32,
    /// Seconds component (`0..=59`).
    #[prop(default)]
    pub seconds: u32,
}

impl TimeSpanValue {
    /// Creates a new [`TimeSpanValue`] clamped to valid ranges.
    pub const fn new(hours: u32, minutes: u32, seconds: u32) -> Self {
        Self {
            hours: hours % 24,
            minutes: minutes % 60,
            seconds: seconds % 60,
        }
    }

    /// Returns the total duration in seconds.
    pub const fn total_seconds(self) -> u32 {
        self.hours * 3600 + self.minutes * 60 + self.seconds
    }

    /// Formats the duration as `HH:MM:SS`.
    pub fn format_hms(self) -> SharedString {
        format!("{:02}:{:02}:{:02}", self.hours, self.minutes, self.seconds).into()
    }
}

/// Props of [`TimeSpanPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimeSpanPickerProps {
    /// Optional subtle label displayed above the duration picker button.
    pub label: Prop<Option<SharedString>>,
    /// Controlled duration value.
    pub value: Prop<Option<TimeSpanValue>>,
    /// Initial duration when uncontrolled (default `00:00:00`).
    #[prop(default)]
    pub default_value: Prop<TimeSpanValue>,
    /// Disables opening the picker when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// Events emitted by [`TimeSpanPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimeSpanPickerEvent {
    /// User confirmed a new duration value.
    #[args(value)]
    Change(TimeSpanValue),
}

/// Coding4Fun Toolkit `TimeSpanPicker` (`Coding4Fun.Toolkit.Controls.TimeSpanPicker`):
/// Windows Phone 3-column `HH:MM:SS` duration picker opening a full-screen Metro
/// selector with bottom confirm (`✓`) / cancel (`✕`) AppBar.
#[component]
pub fn TimeSpanPicker(
    props: TimeSpanPickerProps,
    cx: Scope<TimeSpanPickerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_val = signal(props.default_value.get_untracked());
    let open = signal(false);
    let draft = signal(props.default_value.get_untracked());

    let cur_val = computed(move || props.value.get().unwrap_or_else(|| own_val.get()));
    let is_disabled = move || props.disabled.get();

    let presence = WpPresence::new(move || open.get(), 260.0, 160.0);
    let rotate_y = presence.progress.interpolate(&[0.0, 1.0], &[-24.0, 0.0]);

    let make_col = move |col_label: &'static str,
                         getter: fn(TimeSpanValue) -> u32,
                         updater: fn(&mut TimeSpanValue, i32)| {
        view()
            .flex_1()
            .flex_col()
            .items_center()
            .gap(px(tokens::SPACE_2))
            .child(
                typography::kicker(text(col_label)).text_color(move || t.subtle()),
            )
            .child(
                button("+")
                    .small()
                    .on_press(move || draft.update(|d| updater(d, 1))),
            )
            .child(
                attach_drum_gestures(
                    view()
                        .w_full()
                        .h(px(76.0))
                        .bg(move || t.accent())
                        .focusable(true)
                        .cursor_pointer()
                        .items_center()
                        .justify_center()
                        .child(
                            typography::header(text(move || format!("{:02}", getter(draft.get()))))
                                .tabular_nums()
                                .text_color(move || t.on_accent()),
                        ),
                    44.0,
                    move |delta| draft.update(|d| updater(d, delta)),
                ),
            )
            .child(
                button("−")
                    .small()
                    .on_press(move || draft.update(|d| updater(d, -1))),
            )
    };

    view()
        .w_full()
        .flex_col()
        .gap(px(4.0))
        .child(dynamic(move || {
            props.label.get().map(|lbl| {
                typography::caption(text(lbl))
                    .text_color(move || t.subtle())
                    .into_element()
            })
        }))
        .child(
            transition_colors(
                view()
                    .role(AccessibilityRole::Button)
                    .label(move || {
                        props
                            .label
                            .get()
                            .unwrap_or_else(|| SharedString::from("Time span"))
                    })
                    .focusable(move || !is_disabled())
                    .disabled(is_disabled)
                    .cursor_pointer()
                    .w_full()
                    .min_h(px(tokens::TOUCH_TARGET))
                    .px(px(tokens::SPACE_3))
                    .border_2()
                    .border_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else {
                            t.control_border()
                        }
                    })
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .hover(|s| s.border_color(move || t.accent()))
                    .active(move |s| press_tilt(s, is_disabled))
                    .on_press(move || {
                        if !is_disabled() {
                            draft.set(cur_val.get_untracked());
                            open.set(true);
                        }
                    }),
            )
            .child(
                typography::subtitle(text(move || cur_val.get().format_hms()))
                    .tabular_nums()
                    .text_color(move || {
                        if is_disabled() {
                            t.disabled()
                        } else {
                            t.foreground()
                        }
                    }),
            )
            .child(
                icon(IconName::Clock)
                    .size(px(18.0))
                    .text_color(move || t.subtle()),
            ),
        )
        .child(when(
            move || presence.mounted.get(),
            move || {
                overlay()
                    .absolute()
                    .inset_0()
                    .pointer_events(move || presence.pointer_events())
                    .on_cancel(move || {
                        if !presence.closing.get_untracked() {
                            open.set(false);
                        }
                    })
                    .child(
                        wp_perspective_stage(
                            view()
                                .w_full()
                                .h_full()
                                .pointer_events(move || presence.pointer_events()),
                        )
                        .child(
                            view()
                                .size_full()
                                .origin_left()
                                .bg(move || t.background())
                                .pt(move || px(safe_area().top.0))
                                .pb(move || px(safe_area().bottom.0))
                                .pl(move || safe_left(0.0))
                                .pr(move || safe_right(0.0))
                                .flex_col()
                                .bind_opacity(&presence.progress)
                                .bind_transform(TransformKind::RotateY, &rotate_y)
                        .child(
                            view()
                                .w_full()
                                .px(px(tokens::SPACE_6))
                                .pt(px(tokens::SPACE_6))
                                .pb(px(tokens::SPACE_4))
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    typography::kicker(text("CHOOSE TIME SPAN"))
                                        .text_color(move || t.foreground()),
                                )
                                .child(
                                    typography::subheader(text(move || draft.get().format_hms()))
                                        .tabular_nums()
                                        .text_color(move || t.accent()),
                                ),
                        )
                        .child(
                            view()
                                .flex_1()
                                .w_full()
                                .px(px(tokens::SPACE_6))
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_3))
                                .child(make_col(
                                    "HOURS",
                                    |v| v.hours,
                                    |v, d| v.hours = ((v.hours as i32 + d).rem_euclid(24)) as u32,
                                ))
                                .child(make_col(
                                    "MINUTES",
                                    |v| v.minutes,
                                    |v, d| {
                                        v.minutes = ((v.minutes as i32 + d).rem_euclid(60)) as u32
                                    },
                                ))
                                .child(make_col(
                                    "SECONDS",
                                    |v| v.seconds,
                                    |v, d| {
                                        v.seconds = ((v.seconds as i32 + d).rem_euclid(60)) as u32
                                    },
                                )),
                        )
                        .child(
                            application_bar()
                                .child(
                                    app_bar_button()
                                        .label(move || crate::wp_text("done"))
                                        .icon(IconName::Check)
                                        .on_press(move || {
                                            let next = draft.get_untracked();
                                            if props.value.get_untracked().is_none() {
                                                own_val.set(next);
                                            }
                                            cx.emit(TimeSpanPickerEvent::Change(next));
                                            open.set(false);
                                        }),
                                )
                                .child(
                                    app_bar_button()
                                        .label(move || crate::wp_text("cancel"))
                                        .icon(IconName::Close)
                                        .on_press(move || open.set(false)),
                                ),
                        ),
                        ),
                    )
            },
        ))
}

// ============================================================================
// CustomMessageBox (Microsoft.Phone.Controls.CustomMessageBox)
// ============================================================================

/// Dismissal outcome of [`CustomMessageBox`] (`CustomMessageBoxResult` in WPToolkit).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CustomMessageBoxResult {
    /// User pressed the left action button.
    LeftButton,
    /// User pressed the right action button.
    RightButton,
    /// Dismissed without pressing either button (e.g. backdrop tap or hardware back).
    #[default]
    None,
}

/// Props of [`CustomMessageBox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CustomMessageBoxProps {
    /// Optional small uppercase title rendered above `caption`.
    pub title: Prop<Option<SharedString>>,
    /// Primary bold dialog heading (`CaptionTextBlock`).
    pub caption: Prop<Option<SharedString>>,
    /// Wrapping body message text (`MessageTextBlock`).
    pub message: Prop<Option<SharedString>>,
    /// Optional label for the embedded checkbox (`CheckBox`).
    pub check_box_content: Prop<Option<SharedString>>,
    /// Displays the embedded checkbox row when `true` (default `false`).
    #[prop(default)]
    pub is_check_box_visible: Prop<bool>,
    /// Controlled checked state of the embedded checkbox (default `false`).
    #[prop(default)]
    pub is_checked: Prop<bool>,
    /// Label of the left action button (hidden when omitted).
    pub left_button_content: Prop<Option<SharedString>>,
    /// Label of the right action button (hidden when omitted).
    pub right_button_content: Prop<Option<SharedString>>,
    /// Disables the left action button when `true` (default `false`).
    #[prop(default)]
    pub left_button_disabled: Prop<bool>,
    /// Disables the right action button when `true` (default `false`).
    #[prop(default)]
    pub right_button_disabled: Prop<bool>,
    /// Expands the message box to fill the entire viewport when `true` (default `false`).
    #[prop(default)]
    pub is_full_screen: Prop<bool>,
    /// Controls whether the message box overlay is open (default `false`).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Optional custom body content rendered below `message`.
    pub children: Prop<Children>,
}

/// Events emitted by [`CustomMessageBox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CustomMessageBoxEvent {
    /// Emitted when the user dismisses the message box via a button or backdrop tap.
    #[args(result)]
    Dismissed(CustomMessageBoxResult),
    /// Emitted when the embedded checkbox value changes.
    #[args(checked)]
    CheckChanged(bool),
    /// Emitted when the message box requests to change its `open` state.
    #[args(open)]
    OpenChanged(bool),
}

/// Windows Phone Toolkit `CustomMessageBox`
/// (`Microsoft.Phone.Controls.CustomMessageBox`): top-docked or full-screen
/// `PhoneChromeBrush` dialog supporting `title`, `caption`, `message`, custom
/// `children`, optional embedded checkbox, and left/right action buttons.
#[component]
pub fn CustomMessageBox(
    props: CustomMessageBoxProps,
    cx: Scope<CustomMessageBoxEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let checked_state = signal(props.is_checked.get_untracked());
    effect(move || {
        checked_state.set(props.is_checked.get());
    });

    let presence = WpPresence::with_default(move || props.open.get());
    let children_prop = props.children;

    let dismiss = move |res: CustomMessageBoxResult| {
        cx.emit(CustomMessageBoxEvent::Dismissed(res));
        cx.emit(CustomMessageBoxEvent::OpenChanged(false));
    };

    when(
        move || presence.mounted.get(),
        move || {
            let full_screen = props.is_full_screen;
            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        dismiss(CustomMessageBoxResult::None);
                    }
                })
                .child(
                    view()
                        .size_full()
                        .bg(move || t.scrim())
                        .flex_col()
                        .justify_start()
                        .pointer_events(move || presence.pointer_events())
                        .bind_opacity(&presence.progress)
                        .child(
                            view()
                                .w_full()
                                .bg(move || t.chrome())
                                .border_b_1()
                                .border_color(move || t.border())
                                .px(px(tokens::SPACE_6))
                                .pt(move || px(tokens::SPACE_4 + safe_area().top.0))
                                .pb(px(tokens::SPACE_3))
                                .flex_col()
                                .justify_between()
                                .gap(px(tokens::SPACE_3))
                                .style_when(move || full_screen.get(), |s| {
                                    s.flex_1()
                                        .h_full()
                                        .pb(move || px(tokens::SPACE_3 + safe_area().bottom.0))
                                })
                        .child(
                            view()
                                .w_full()
                                .flex_col()
                                .gap(px(tokens::SPACE_2))
                                .child(dynamic(move || {
                                    props
                                        .title
                                        .get()
                                        .filter(|s| !s.is_empty())
                                        .map(|ttl| {
                                            typography::kicker(text(ttl))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(move || t.foreground())
                                                .into_element()
                                        })
                                }))
                                .child(dynamic(move || {
                                    props
                                        .caption
                                        .get()
                                        .filter(|s| !s.is_empty())
                                        .map(|cap| {
                                            typography::title(text(cap))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(move || t.foreground())
                                                .into_element()
                                        })
                                }))
                                .child(dynamic(move || {
                                    props
                                        .message
                                        .get()
                                        .filter(|s| !s.is_empty())
                                        .map(|msg| {
                                            typography::body(text(msg))
                                                .text_color(move || t.foreground())
                                                .into_element()
                                        })
                                }))
                                .child(when(
                                    move || props.is_check_box_visible.get(),
                                    move || {
                                        view().pt(px(tokens::SPACE_1)).child(
                                            checkbox()
                                                .label(move || {
                                                    props
                                                        .check_box_content
                                                        .get()
                                                        .unwrap_or_default()
                                                })
                                                .checked(move || Some(checked_state.get()))
                                                .on_change(move |next: &bool| {
                                                    checked_state.set(*next);
                                                    cx.emit(CustomMessageBoxEvent::CheckChanged(
                                                        *next,
                                                    ));
                                                }),
                                        )
                                    },
                                ))
                                .child(view().w_full().child(children_prop.clone())),
                        )
                        .child(dynamic(move || {
                            let left = props.left_button_content.get().filter(|s| !s.is_empty());
                            let right = props.right_button_content.get().filter(|s| !s.is_empty());
                            if left.is_none() && right.is_none() {
                                return None;
                            }
                            let mut row = view()
                                .w_full()
                                .pt(px(tokens::SPACE_2))
                                .flex_row()
                                .gap(px(tokens::SPACE_3));
                            if let Some(lbl) = left {
                                row = row.child(
                                    view().flex_1().child(
                                        button(lbl)
                                            .w_full()
                                            .disabled(move || props.left_button_disabled.get())
                                            .on_press(move || {
                                                if !props.left_button_disabled.get_untracked() {
                                                    dismiss(CustomMessageBoxResult::LeftButton);
                                                }
                                            }),
                                    ),
                                );
                            }
                            if let Some(lbl) = right {
                                row = row.child(
                                    view().flex_1().child(
                                        button(lbl)
                                            .w_full()
                                            .disabled(move || props.right_button_disabled.get())
                                            .on_press(move || {
                                                if !props.right_button_disabled.get_untracked() {
                                                    dismiss(CustomMessageBoxResult::RightButton);
                                                }
                                            }),
                                    ),
                                );
                            }
                            Some(row.into_element())
                        })),
                )
                .child(when(
                    move || !full_screen.get(),
                    move || {
                        view()
                            .flex_1()
                            .w_full()
                            .on_press(move || dismiss(CustomMessageBoxResult::None))
                    },
                ))
                )
        },
    )
}

// ============================================================================
// HeaderedContentControl & HeaderedItemsControl (WPToolkit + Cimbalino)
// ============================================================================

/// Props of [`HeaderedContentControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HeaderedContentControlProps {
    /// Text header styled with Metro `PhoneTextSubtleStyle` when `header_slot` is omitted.
    pub header: Prop<Option<SharedString>>,
    /// Optional custom header element rendered instead of the plain text `header`.
    pub header_slot: Prop<Option<Slot>>,
    /// Body content rendered beneath the header.
    pub children: Prop<Children>,
}

/// Windows Phone / Cimbalino `HeaderedContentControl`
/// (`System.Windows.Controls.HeaderedContentControl`): vertical 2-row Metro
/// container pairing a `PhoneTextSubtleStyle` header (or custom `header_slot`)
/// with arbitrary body content.
#[component]
pub fn HeaderedContentControl(
    props: HeaderedContentControlProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_1))
        .child(dynamic(move || {
            if let Some(slot) = props.header_slot.get() {
                Some(view().w_full().slot(Some(slot), |s| s).into_element())
            } else {
                props.header.get().filter(|s| !s.is_empty()).map(|h| {
                    typography::body(text(h))
                        .text_color(move || t.subtle())
                        .into_element()
                })
            }
        }))
        .child(view().w_full().child(props.children))
}

/// Props of [`HeaderedItemsControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HeaderedItemsControlProps {
    /// Text header styled with Metro `PhoneTextSubtleStyle` when `header_slot` is omitted.
    pub header: Prop<Option<SharedString>>,
    /// Optional custom header element rendered instead of the plain text `header`.
    pub header_slot: Prop<Option<Slot>>,
    /// String items rendered vertically beneath the header.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Spacing in points between item rows (default `8.0`).
    #[prop(default = 8.0)]
    pub gap: Prop<f32>,
    /// Optional additional custom item children rendered after `items`.
    pub children: Prop<Children>,
}

/// Windows Phone Toolkit `HeaderedItemsControl`
/// (`System.Windows.Controls.HeaderedItemsControl`): vertical Metro items
/// container pairing a `PhoneTextSubtleStyle` header (or `header_slot`) with
/// stacked `items` and optional child elements.
#[component]
pub fn HeaderedItemsControl(
    props: HeaderedItemsControlProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let gap = props.gap;
    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_2))
        .child(dynamic(move || {
            if let Some(slot) = props.header_slot.get() {
                Some(view().w_full().slot(Some(slot), |s| s).into_element())
            } else {
                props.header.get().filter(|s| !s.is_empty()).map(|h| {
                    typography::body(text(h))
                        .text_color(move || t.subtle())
                        .into_element()
                })
            }
        }))
        .child(
            view()
                .w_full()
                .flex_col()
                .gap(move || px(gap.get().max(0.0)))
                .child(dynamic(move || {
                    let list = props.items.get();
                    if list.is_empty() {
                        return None;
                    }
                    Some(
                        view()
                            .w_full()
                            .flex_col()
                            .gap(move || px(gap.get().max(0.0)))
                            .children(list.into_iter().map(move |item| {
                                typography::body(text(item))
                                    .text_color(move || t.foreground())
                            }))
                            .into_element(),
                    )
                }))
                .child(props.children),
        )
}

// ============================================================================
// GestureListener (Microsoft.Phone.Controls.GestureListener)
// ============================================================================

/// Dominant cardinal direction of a drag or flick gesture in [`GestureListener`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum GestureDirection {
    /// Motion predominantly toward negative X (left).
    #[default]
    Left,
    /// Motion predominantly toward positive X (right).
    Right,
    /// Motion predominantly toward negative Y (up).
    Up,
    /// Motion predominantly toward positive Y (down).
    Down,
}

fn classify_gesture_direction(dx: f32, dy: f32) -> GestureDirection {
    if dx.abs() >= dy.abs() {
        if dx >= 0.0 {
            GestureDirection::Right
        } else {
            GestureDirection::Left
        }
    } else if dy >= 0.0 {
        GestureDirection::Down
    } else {
        GestureDirection::Up
    }
}

fn flick_angle_deg(vx: f32, vy: f32) -> f32 {
    let mut deg = vy.atan2(vx).to_degrees();
    if deg < 0.0 {
        deg += 360.0;
    }
    deg
}

/// Incremental and cumulative pointer displacement emitted with [`GestureListenerEvent::DragDelta`].
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct GestureDragDelta {
    /// Horizontal change in points since the previous drag sample.
    #[prop(default)]
    pub dx: f32,
    /// Vertical change in points since the previous drag sample.
    #[prop(default)]
    pub dy: f32,
    /// Total horizontal displacement in points from the drag origin.
    #[prop(default)]
    pub total_dx: f32,
    /// Total vertical displacement in points from the drag origin.
    #[prop(default)]
    pub total_dy: f32,
    /// Dominant cardinal direction of the drag motion.
    #[prop(default)]
    pub direction: GestureDirection,
}

/// Velocity and direction payload emitted with [`GestureListenerEvent::Flick`].
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct GestureFlick {
    /// Horizontal flick velocity in points per second.
    #[prop(default)]
    pub vx: f32,
    /// Vertical flick velocity in points per second.
    #[prop(default)]
    pub vy: f32,
    /// Flick angle in degrees (`0.0..360.0`, where `0°` is right and `90°` is down).
    #[prop(default)]
    pub angle: f32,
    /// Dominant cardinal direction of the flick.
    #[prop(default)]
    pub direction: GestureDirection,
}

/// Props of [`GestureListener`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GestureListenerProps {
    /// Maximum interval in milliseconds between two taps to emit `DoubleTap` (default `320`).
    #[prop(default = 320)]
    pub double_tap_ms: Prop<u32>,
    /// Hold duration in milliseconds required to emit `Hold` (default `600`).
    #[prop(default = 600)]
    pub hold_ms: Prop<u32>,
    /// Pointer travel distance in points required to start a drag gesture (default `8.0`).
    #[prop(default = 8.0)]
    pub drag_threshold: Prop<f32>,
    /// Minimum release speed in points per second required to emit `Flick` (default `450.0`).
    #[prop(default = 450.0)]
    pub flick_velocity: Prop<f32>,
    /// Disables all gesture detection when `true` (default `false`).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Child elements wrapped inside the interactive gesture region.
    pub children: Prop<Children>,
}

/// Events emitted by [`GestureListener`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GestureListenerEvent {
    /// Single tap (press and release without dragging or holding).
    Tap,
    /// Two consecutive taps within `double_tap_ms`.
    DoubleTap,
    /// Press held stationary for at least `hold_ms`.
    Hold,
    /// Pointer movement exceeded `drag_threshold`.
    DragStarted,
    /// Incremental drag movement after `DragStarted`.
    #[args(delta)]
    DragDelta(GestureDragDelta),
    /// Active drag finished on pointer release or cancellation.
    DragCompleted,
    /// Fast drag release exceeding `flick_velocity`.
    #[args(flick)]
    Flick(GestureFlick),
    /// Multi-touch pinch gesture started.
    PinchStarted,
    /// Incremental or final pinch scale factor (`1.0` = unchanged, `> 1.0` = zoom in).
    #[args(scale)]
    PinchDelta(f32),
    /// Multi-touch pinch gesture completed.
    PinchCompleted,
    /// Multi-touch two-finger rotation gesture started.
    RotationStarted,
    /// Multi-touch two-finger rotation gesture completed with total rotation in degrees.
    #[args(degrees)]
    RotationCompleted(f32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GesturePointerSource {
    Mouse,
    Touch,
}

struct GestureTrackState {
    active: Option<(GesturePointerSource, (f32, f32), (f32, f32), Instant)>,
    dragging: bool,
    held: bool,
    hold_gen: u64,
    last_tap: Option<(Instant, (f32, f32))>,
    pointer_handled_press: bool,
}

impl Default for GestureTrackState {
    fn default() -> Self {
        Self {
            active: None,
            dragging: false,
            held: false,
            hold_gen: 0,
            last_tap: None,
            pointer_handled_press: false,
        }
    }
}

/// Windows Phone Toolkit `GestureListener` (`Microsoft.Phone.Controls.GestureListener`):
/// declarative gesture detector wrapping arbitrary `children` and emitting
/// `Tap`, `DoubleTap`, `Hold`, `DragStarted`, `DragDelta`, `DragCompleted`, and `Flick`.
#[component]
pub fn GestureListener(
    props: GestureListenerProps,
    cx: Scope<GestureListenerEvent>,
) -> impl IntoElement {
    let state = Rc::new(RefCell::new(GestureTrackState::default()));

    let start_gesture = {
        let state = state.clone();
        move |src: GesturePointerSource, x: f32, y: f32| {
            if props.disabled.get_untracked() {
                return;
            }
            let gen_id = {
                let mut st = state.borrow_mut();
                if st.active.is_some() {
                    return;
                }
                st.hold_gen = st.hold_gen.wrapping_add(1);
                st.active = Some((src, (x, y), (x, y), nsh_core::time::now()));
                st.dragging = false;
                st.held = false;
                st.hold_gen
            };
            let hold_ms = props.hold_ms.get_untracked().max(50);
            let st_hold = state.clone();
            set_timeout(Duration::from_millis(hold_ms as u64), move || {
                let should_fire = {
                    let mut st = st_hold.borrow_mut();
                    if st.active.is_some() && !st.dragging && !st.held && st.hold_gen == gen_id {
                        st.held = true;
                        true
                    } else {
                        false
                    }
                };
                if should_fire && !props.disabled.get_untracked() {
                    cx.emit(GestureListenerEvent::Hold);
                }
            });
        }
    };

    let move_gesture = {
        let state = state.clone();
        move |src: GesturePointerSource, x: f32, y: f32| {
            if props.disabled.get_untracked() {
                return;
            }
            let threshold = props.drag_threshold.get_untracked().max(1.0);
            let mut emit_started = false;
            let mut emit_delta = None;
            {
                let mut st = state.borrow_mut();
                let Some((active_src, (sx, sy), (lx, ly), started_at)) = st.active else {
                    return;
                };
                if active_src != src {
                    return;
                }
                let total_dx = x - sx;
                let total_dy = y - sy;
                let dx = x - lx;
                let dy = y - ly;
                if !st.dragging && total_dx.hypot(total_dy) >= threshold {
                    st.dragging = true;
                    st.hold_gen = st.hold_gen.wrapping_add(1);
                    emit_started = true;
                }
                if st.dragging && (dx.abs() > 0.0 || dy.abs() > 0.0) {
                    st.active = Some((active_src, (sx, sy), (x, y), started_at));
                    emit_delta = Some(GestureDragDelta {
                        dx,
                        dy,
                        total_dx,
                        total_dy,
                        direction: classify_gesture_direction(total_dx, total_dy),
                    });
                }
            }
            if emit_started {
                cx.emit(GestureListenerEvent::DragStarted);
            }
            if let Some(delta) = emit_delta {
                cx.emit(GestureListenerEvent::DragDelta(delta));
            }
        }
    };

    let end_gesture = {
        let state = state.clone();
        move |src: GesturePointerSource, x: f32, y: f32, cancelled: bool| {
            let (was_dragging, was_held, total_dx, total_dy, elapsed, is_double) = {
                let mut st = state.borrow_mut();
                let Some((active_src, (sx, sy), _, started_at)) = st.active else {
                    return;
                };
                if active_src != src {
                    return;
                }
                st.active = None;
                st.hold_gen = st.hold_gen.wrapping_add(1);
                let dragging = st.dragging;
                let held = st.held;
                st.dragging = false;
                st.held = false;
                let elapsed = started_at.elapsed().as_secs_f32().max(0.001);
                let total_dx = x - sx;
                let total_dy = y - sy;

                let mut is_double = false;
                if !cancelled && !dragging && !held {
                    st.pointer_handled_press = true;
                    let now = nsh_core::time::now();
                    let dbl_ms = props.double_tap_ms.get_untracked() as u128;
                    if let Some((prev_t, (px_prev, py_prev))) = st.last_tap {
                        if now.duration_since(prev_t).as_millis() <= dbl_ms
                            && (x - px_prev).hypot(y - py_prev) <= 44.0
                        {
                            is_double = true;
                            st.last_tap = None;
                        } else {
                            st.last_tap = Some((now, (x, y)));
                        }
                    } else {
                        st.last_tap = Some((now, (x, y)));
                    }
                }
                (dragging, held, total_dx, total_dy, elapsed, is_double)
            };

            if !cancelled && !was_dragging && !was_held {
                let st_clr = state.clone();
                set_timeout(Duration::ZERO, move || {
                    st_clr.borrow_mut().pointer_handled_press = false;
                });
            }

            if props.disabled.get_untracked() {
                return;
            }

            if was_dragging {
                cx.emit(GestureListenerEvent::DragCompleted);
                if !cancelled {
                    let vx = total_dx / elapsed;
                    let vy = total_dy / elapsed;
                    let speed = vx.hypot(vy);
                    if speed >= props.flick_velocity.get_untracked().max(1.0) {
                        cx.emit(GestureListenerEvent::Flick(GestureFlick {
                            vx,
                            vy,
                            angle: flick_angle_deg(vx, vy),
                            direction: classify_gesture_direction(vx, vy),
                        }));
                    }
                }
            } else if !cancelled && !was_held {
                if is_double {
                    cx.emit(GestureListenerEvent::DoubleTap);
                } else {
                    cx.emit(GestureListenerEvent::Tap);
                }
            }
        }
    };

    let start_mouse = start_gesture.clone();
    let move_mouse = move_gesture.clone();
    let end_mouse = end_gesture.clone();
    let leave_mouse = end_gesture.clone();
    let state_press = state.clone();
    let pinch_val = animated_value(1.0);
    let rot_val = animated_value(0.0);

    view()
        .w_full()
        .pinch_value(&pinch_val)
        .rotation_value(&rot_val)
        .on_pinch(move |ev: &PinchEvent| {
            if props.disabled.get_untracked() {
                return;
            }
            let factor = (1.0 + ev.delta.0).clamp(0.25, 4.0);
            cx.emit(GestureListenerEvent::PinchDelta(factor));
        })
        .on_pinch_start(move |_ev: &GestureEvent| {
            if !props.disabled.get_untracked() {
                cx.emit(GestureListenerEvent::PinchStarted);
            }
        })
        .on_pinch_end(move |ev: &GestureEvent| {
            if !props.disabled.get_untracked() {
                let scale = ev.value.max(0.05);
                cx.emit(GestureListenerEvent::PinchDelta(scale));
                cx.emit(GestureListenerEvent::PinchCompleted);
            }
            pinch_val.set(1.0);
        })
        .on_rotation_start(move |_ev: &GestureEvent<Radians>| {
            if !props.disabled.get_untracked() {
                cx.emit(GestureListenerEvent::RotationStarted);
            }
        })
        .on_rotation_end(move |ev: &GestureEvent<Radians>| {
            if !props.disabled.get_untracked() {
                cx.emit(GestureListenerEvent::RotationCompleted(
                    ev.value.0.to_degrees(),
                ));
            }
            rot_val.set(0.0);
        })
        .on_press(move || {
            if props.disabled.get_untracked() {
                return;
            }
            let is_double = {
                let mut st = state_press.borrow_mut();
                if st.active.is_some() || st.pointer_handled_press {
                    st.pointer_handled_press = false;
                    return;
                }
                let now = nsh_core::time::now();
                let dbl_ms = props.double_tap_ms.get_untracked() as u128;
                if let Some((prev_t, _)) = st.last_tap {
                    if now.duration_since(prev_t).as_millis() <= dbl_ms {
                        st.last_tap = None;
                        true
                    } else {
                        st.last_tap = Some((now, (0.0, 0.0)));
                        false
                    }
                } else {
                    st.last_tap = Some((now, (0.0, 0.0)));
                    false
                }
            };
            if is_double {
                cx.emit(GestureListenerEvent::DoubleTap);
            } else {
                cx.emit(GestureListenerEvent::Tap);
            }
        })
        .on_press_down(move |ev: &PressEvent| {
            start_mouse(
                GesturePointerSource::Mouse,
                f32::from(ev.position.x),
                f32::from(ev.position.y),
            );
        })
        .on_mouse_move(move |ev: &MouseEvent| {
            move_mouse(
                GesturePointerSource::Mouse,
                f32::from(ev.position.x),
                f32::from(ev.position.y),
            );
        })
        .on_press_up(move |ev: &PressEvent| {
            end_mouse(
                GesturePointerSource::Mouse,
                f32::from(ev.position.x),
                f32::from(ev.position.y),
                false,
            );
        })
        .on_mouse_leave(move |ev: &MouseEvent| {
            leave_mouse(
                GesturePointerSource::Mouse,
                f32::from(ev.position.x),
                f32::from(ev.position.y),
                true,
            );
        })
        .on_touch(move |ev: &TouchEvent| {
            if let Some(pt) = ev.points.first() {
                let x = f32::from(pt.location.x);
                let y = f32::from(pt.location.y);
                match ev.phase {
                    TouchPhase::Start => start_gesture(GesturePointerSource::Touch, x, y),
                    TouchPhase::Move => move_gesture(GesturePointerSource::Touch, x, y),
                    TouchPhase::End => end_gesture(GesturePointerSource::Touch, x, y, false),
                    TouchPhase::Cancel => end_gesture(GesturePointerSource::Touch, x, y, true),
                }
            }
        })
        .child(props.children)
}

// ============================================================================
// PropertyGrid (Cimbalino.Phone.Toolkit.Controls.PropertyGrid)
// ============================================================================

/// Inline editor type rendered for a row inside [`PropertyGrid`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum PropertyEditorKind {
    /// Single-line text editor (`Input`, default).
    #[default]
    Text,
    /// Boolean toggle switch (`Switch`).
    Bool,
    /// Option picker (`Select`) populated from `PropertyGridEntry::options`.
    Enum,
    /// Numeric text editor (`Input`).
    Number,
    /// Non-editable disabled value display (`Input` disabled).
    ReadOnly,
}

/// Property row definition displayed inside [`PropertyGrid`].
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct PropertyGridEntry {
    /// Category header name (e.g. `"Appearance"`, `"Behavior"`, `"Misc"`).
    pub group: SharedString,
    /// Property display label rendered above the inline editor.
    pub name: SharedString,
    /// Serialized current value (`"true"`/`"false"` for `Bool`).
    pub value: SharedString,
    /// Inline editor kind (`"text"`, `"bool"`, `"enum"`, `"number"`, `"read-only"`).
    #[prop(default)]
    pub kind: PropertyEditorKind,
    /// Selectable option labels when `kind` is `PropertyEditorKind::Enum`.
    #[prop(default)]
    pub options: Vec<SharedString>,
    /// Enables editing when `true`; disables the editor when `false` (default `true`).
    #[prop(default = true)]
    pub writable: bool,
}

impl Default for PropertyGridEntry {
    fn default() -> Self {
        Self {
            group: SharedString::from("Misc"),
            name: SharedString::default(),
            value: SharedString::default(),
            kind: PropertyEditorKind::Text,
            options: Vec::new(),
            writable: true,
        }
    }
}

impl PropertyGridEntry {
    /// Creates a writable [`PropertyEditorKind::Text`] property entry.
    pub fn text(
        group: impl Into<SharedString>,
        name: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            group: group.into(),
            name: name.into(),
            value: value.into(),
            kind: PropertyEditorKind::Text,
            options: Vec::new(),
            writable: true,
        }
    }

    /// Creates a writable [`PropertyEditorKind::Bool`] property entry.
    pub fn bool(
        group: impl Into<SharedString>,
        name: impl Into<SharedString>,
        value: bool,
    ) -> Self {
        Self {
            group: group.into(),
            name: name.into(),
            value: SharedString::from(if value { "true" } else { "false" }),
            kind: PropertyEditorKind::Bool,
            options: Vec::new(),
            writable: true,
        }
    }

    /// Creates a writable [`PropertyEditorKind::Enum`] property entry with `options`.
    pub fn enum_choice(
        group: impl Into<SharedString>,
        name: impl Into<SharedString>,
        value: impl Into<SharedString>,
        options: Vec<SharedString>,
    ) -> Self {
        Self {
            group: group.into(),
            name: name.into(),
            value: value.into(),
            kind: PropertyEditorKind::Enum,
            options,
            writable: true,
        }
    }

    /// Creates a writable [`PropertyEditorKind::Number`] property entry.
    pub fn number(
        group: impl Into<SharedString>,
        name: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            group: group.into(),
            name: name.into(),
            value: value.into(),
            kind: PropertyEditorKind::Number,
            options: Vec::new(),
            writable: true,
        }
    }

    /// Creates a [`PropertyEditorKind::ReadOnly`] property entry.
    pub fn read_only(
        group: impl Into<SharedString>,
        name: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            group: group.into(),
            name: name.into(),
            value: value.into(),
            kind: PropertyEditorKind::ReadOnly,
            options: Vec::new(),
            writable: false,
        }
    }
}

/// Payload emitted by [`PropertyGridEvent::Changed`] when a property is edited.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct PropertyGridChange {
    /// Name of the modified property.
    pub name: SharedString,
    /// Newly serialized property value.
    pub value: SharedString,
}

/// Props of [`PropertyGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PropertyGridProps {
    /// Typed property entries grouped into Metro Accent category sections.
    #[prop(default)]
    pub entries: Prop<Vec<PropertyGridEntry>>,
    /// Renders `PhoneAccentBrush` category group headers when `true` (default `true`).
    #[prop(default = true)]
    pub show_categories: Prop<bool>,
}

/// Events emitted by [`PropertyGrid`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PropertyGridEvent {
    /// Fired when a user modifies any writable property row.
    #[args(change)]
    Changed(PropertyGridChange),
}

/// Cimbalino Phone Toolkit `PropertyGrid`
/// (`Cimbalino.Phone.Toolkit.Controls.PropertyGrid`): object inspector with
/// Metro `PhoneAccentBrush` category header bars and typed inline `Switch`,
/// `Select`, and `Input` property editors.
#[component]
pub fn PropertyGrid(props: PropertyGridProps, cx: Scope<PropertyGridEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let local_overrides = signal(HashMap::<SharedString, SharedString>::new());

    let commit_change = move |name: SharedString, value: SharedString| {
        local_overrides.update(|m| {
            m.insert(name.clone(), value.clone());
        });
        cx.emit(PropertyGridEvent::Changed(PropertyGridChange {
            name,
            value,
        }));
    };

    view().w_full().flex_col().child(dynamic(move || {
        let entries = props.entries.get();
        let show_cats = props.show_categories.get();

        let mut groups: Vec<(SharedString, Vec<PropertyGridEntry>)> = Vec::new();
        for entry in entries {
            let group_key = if show_cats {
                if entry.group.is_empty() {
                    SharedString::from("Misc")
                } else {
                    entry.group.clone()
                }
            } else {
                SharedString::default()
            };
            if let Some((_, bucket)) = groups
                .iter_mut()
                .find(|(g, _)| g.eq_ignore_ascii_case(&group_key))
            {
                bucket.push(entry);
            } else {
                groups.push((group_key, vec![entry]));
            }
        }

        let mut root = view().w_full().flex_col().gap(px(tokens::SPACE_4));
        for (group_name, bucket) in groups {
            let mut section = view().w_full().flex_col().gap(px(tokens::SPACE_3));
            if show_cats && !group_name.is_empty() {
                // Cimbalino Generic.xaml GroupHeaderTemplate: PhoneAccentBrush header bar
                section = section.child(
                    view()
                        .w_full()
                        .bg(move || t.accent())
                        .px(px(tokens::SPACE_3))
                        .py(px(tokens::SPACE_2))
                        .child(
                            typography::title(text(group_name))
                                .text_color(move || t.on_accent()),
                        ),
                );
            }

            for entry in bucket {
                let prop_name = entry.name.clone();
                let default_val = entry.value.clone();
                let name_for_val = prop_name.clone();
                let current_val = computed(move || {
                    local_overrides.with(|m| {
                        m.get(&name_for_val)
                            .cloned()
                            .unwrap_or_else(|| default_val.clone())
                    })
                });
                let editable = entry.writable && entry.kind != PropertyEditorKind::ReadOnly;

                let editor_el: AnyElement = match entry.kind {
                    PropertyEditorKind::Bool => {
                        let n_cb = prop_name.clone();
                        let a11y = prop_name.clone();
                        switch()
                            .checked(move || {
                                let v = current_val.get();
                                Some(v.eq_ignore_ascii_case("true") || v.as_ref() == "1")
                            })
                            .disabled(!editable)
                            .accessibility_label(a11y)
                            .on_change(move |checked: &bool| {
                                commit_change(
                                    n_cb.clone(),
                                    SharedString::from(if *checked { "true" } else { "false" }),
                                );
                            })
                            .into_element()
                    }
                    PropertyEditorKind::Enum => {
                        let n_cb = prop_name.clone();
                        let a11y = prop_name.clone();
                        let items: Vec<SelectItem> = entry
                            .options
                            .iter()
                            .map(|opt| SelectItem::new(opt.clone(), opt.clone()))
                            .collect();
                        select()
                            .items(items)
                            .value(move || SelectValue::Controlled(Some(current_val.get())))
                            .disabled(!editable)
                            .accessibility_label(a11y)
                            .on_change(move |val: &Option<SharedString>| {
                                if let Some(v) = val {
                                    commit_change(n_cb.clone(), v.clone());
                                }
                            })
                            .into_element()
                    }
                    PropertyEditorKind::Text | PropertyEditorKind::Number => {
                        let n_cb = prop_name.clone();
                        let a11y = prop_name.clone();
                        input()
                            .value(move || Some(current_val.get()))
                            .disabled(!editable)
                            .accessibility_label(a11y)
                            .on_change(move |v: &SharedString| {
                                commit_change(n_cb.clone(), v.clone());
                            })
                            .into_element()
                    }
                    PropertyEditorKind::ReadOnly => input()
                        .value(move || Some(current_val.get()))
                        .disabled(true)
                        .accessibility_label(prop_name.clone())
                        .into_element(),
                };

                section = section.child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_1))
                        .child(
                            typography::caption(text(prop_name))
                                .text_color(move || t.subtle()),
                        )
                        .child(editor_el),
                );
            }
            root = root.child(section);
        }
        root
    }))
}

// ============================================================================
// TSX Registration
// ============================================================================

/// Registers all Visual Studio WPToolkit, WP8 WinRT XAML, Coding4Fun, and
/// Cimbalino controls for TSX (`import { ... } from "nsh-wpui"`).
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<WrapPanel>()
        .register::<HubTile>()
        .register::<ExpanderView>()
        .register::<PhoneTextBox>()
        .register::<LongListMultiSelector>()
        .register::<TransferControl>()
        .register::<CustomMessageBox>()
        .register::<HeaderedContentControl>()
        .register::<HeaderedItemsControl>()
        .register::<GestureListener>()
        .register::<PropertyGrid>()
        .register::<TurnstileFeather>()
        .register::<TurnstileFeatherItem>()
        .register::<GridView>()
        .register::<PickerFlyout>()
        .register::<ListPickerFlyout>()
        .register::<RoundButton>()
        .register::<RoundToggleButton>()
        .register::<InputPrompt>()
        .register::<AboutPrompt>()
        .register::<TimeSpanPicker>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::{DragOptions, Headless};

    fn start_harness<C: Component<Props = ()> + 'static>() -> Headless {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(900.0), px(720.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<C>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app
    }

    #[test]
    fn hub_tile_size_presets_match_wp_spec() {
        assert_eq!(HubTileSize::Default.dimensions(), (173.0, 173.0));
        assert_eq!(HubTileSize::Small.dimensions(), (99.0, 99.0));
        assert_eq!(HubTileSize::Medium.dimensions(), (173.0, 173.0));
        assert_eq!(HubTileSize::Large.dimensions(), (358.0, 173.0));
    }

    #[test]
    fn gesture_geometry_helpers_classify_directions_and_angles() {
        assert_eq!(classify_gesture_direction(30.0, 4.0), GestureDirection::Right);
        assert_eq!(classify_gesture_direction(-30.0, 4.0), GestureDirection::Left);
        assert_eq!(classify_gesture_direction(2.0, 40.0), GestureDirection::Down);
        assert_eq!(classify_gesture_direction(2.0, -40.0), GestureDirection::Up);
        assert!((flick_angle_deg(100.0, 0.0) - 0.0).abs() < 0.01);
        assert!((flick_angle_deg(0.0, 100.0) - 90.0).abs() < 0.01);
        assert!((flick_angle_deg(-100.0, 0.0) - 180.0).abs() < 0.01);
        assert!((flick_angle_deg(0.0, -100.0) - 270.0).abs() < 0.01);
    }

    #[component]
    fn CalibratedToolkitHarness() -> impl IntoElement {
        crate::init();
        let hub_state = signal(SharedString::from("init"));
        let exp_state = signal(false);
        let action_tapped = signal(SharedString::from("none"));
        let multi_sel = signal(SharedString::from(""));
        let multi_taps = signal(0u32);
        let tx_paused = signal(0u32);

        let items = vec![
            LongListMultiItem::new("a", "P", "Alpha"),
            LongListMultiItem::new("b", "P", "Beta"),
        ];

        wp_scroll().size_full().child(
            view()
                .w_full()
                .p(px(12.0))
                .flex_col()
                .gap(px(10.0))
                .child(text(move || format!("hub={}", hub_state.get())))
                .child(
                    hub_tile()
                        .title("Photos")
                        .notification("3 new")
                        .message("Album updated")
                        .display_notification(true)
                        .group_tag("media")
                        .tile_size(HubTileSize::Large)
                        .on_state_change(move |st: &HubTileState| {
                            hub_state.set(format!("{st:?}").into());
                        }),
                )
                .child(text(move || format!("exp={}", exp_state.get())))
                .child(
                    expander_view()
                        .header("Thread One")
                        .expander("2 replies")
                        .on_expanded_change(move |v: &bool| exp_state.set(*v))
                        .child(text("Expanded body visible")),
                )
                .child(
                    expander_view()
                        .header("Ignored Header")
                        .non_expandable(true)
                        .non_expandable_header("Static NonExpandable")
                        .child(text("Hidden child")),
                )
                .child(text(move || format!("act={}", action_tapped.get())))
                .child(
                    phone_text_box()
                        .default_value("Hello")
                        .length_indicator_visible(true)
                        .length_indicator_threshold(3usize)
                        .displayed_max_length(20usize)
                        .action_icon(IconName::Send)
                        .action_label("SendMsg")
                        .on_action_icon_tap(move |v: &SharedString| action_tapped.set(v.clone())),
                )
                .child(text(move || {
                    format!("multi={} taps={}", multi_sel.get(), multi_taps.get())
                }))
                .child(
                    multiselect_list()
                        .items(items)
                        .layout_mode(LongListLayoutMode::Grid)
                        .grid_columns(3)
                        .enforce_selection_enabled(true)
                        .on_selection_change(move |ids: &Vec<SharedString>| {
                            let joined = ids.iter().map(|s| s.as_ref()).collect::<Vec<_>>().join(",");
                            multi_sel.set(joined.into());
                        })
                        .on_item_tap(move |_: &SharedString| multi_taps.update(|n| *n += 1)),
                )
                .child(text(move || format!("tx_paused={}", tx_paused.get())))
                .child(
                    transfer_control()
                        .header("Podcast Ep 42")
                        .status_text("Syncing 45%")
                        .progress(45.0)
                        .auto_hide(true)
                        .on_pause(move || tx_paused.update(|n| *n += 1)),
                ),
        )
    }

    #[test]
    fn calibrated_toolkit_controls_work_end_to_end() {
        let mut app = start_harness::<CalibratedToolkitHarness>();

        // HubTile cycles state on tap
        app.press("role:button[Photos]").unwrap();
        app.wait_for("text:hub=Semiexpanded").unwrap();

        // ExpanderView expands and shows NonExpandableHeader
        app.wait_for("text:Static NonExpandable").unwrap();
        app.press("role:button[Thread One]").unwrap();
        app.wait_for("text:exp=true").unwrap();
        app.wait_for("text:Expanded body visible").unwrap();

        // PhoneTextBox length counter + ActionIcon
        app.wait_for("text:5/20").unwrap();
        app.press("role:button[SendMsg]").unwrap();
        app.wait_for("text:act=Hello").unwrap();

        // MultiselectList grid mode + enforce_selection_enabled
        app.press("role:button[Alpha]").unwrap();
        app.wait_for("text:multi=a taps=0").unwrap();
        app.press("role:button[Alpha]").unwrap();
        app.wait_for("text:multi= taps=0").unwrap();
        app.press("role:button[Beta]").unwrap();
        app.wait_for("text:multi=b taps=0").unwrap();

        // TransferControl header + status_text + pause action
        app.wait_for("text:Podcast Ep 42").unwrap();
        app.wait_for("text:Syncing 45%").unwrap();
        app.press("role:button[Pause transfer]").unwrap();
        app.wait_for("text:tx_paused=1").unwrap();
    }

    #[component]
    fn NewToolkitControlsHarness() -> impl IntoElement {
        crate::init();
        let mb_open = signal(true);
        let mb_checked = signal(false);
        let mb_result = signal(SharedString::from("pending"));
        let pg_last = signal(SharedString::from("none"));

        let entries = vec![
            PropertyGridEntry::bool("Appearance", "DarkEnabled", false),
            PropertyGridEntry::text("Appearance", "AccentTitle", "Metro"),
            PropertyGridEntry::enum_choice(
                "Behavior",
                "Mode",
                "Auto",
                vec!["Auto".into(), "Manual".into()],
            ),
            PropertyGridEntry::number("Behavior", "RetryCount", "3"),
            PropertyGridEntry::read_only("Behavior", "BuildId", "8.10.14219"),
        ];

        view()
            .size_full()
            .p(px(12.0))
            .flex_col()
            .gap(px(10.0))
            .child(text(move || {
                format!(
                    "mb_open={} mb_chk={} mb_res={}",
                    mb_open.get(),
                    mb_checked.get(),
                    mb_result.get()
                )
            }))
            .child(
                headered_content_control()
                    .header("Account Info")
                    .child(text("alex@lumia.local")),
            )
            .child(
                headered_items_control()
                    .header("Recent Devices")
                    .items(vec!["Lumia 920".into(), "Lumia 1520".into()]),
            )
            .child(text(move || format!("pg={}", pg_last.get())))
            .child(property_grid().entries(entries).on_changed(
                move |chg: &PropertyGridChange| {
                    pg_last.set(format!("{}={}", chg.name, chg.value).into());
                },
            ))
            .child(
                custom_message_box()
                    .open(move || mb_open.get())
                    .caption("Confirm Sync")
                    .message("Upload camera roll to OneDrive?")
                    .is_check_box_visible(true)
                    .check_box_content("Remember choice")
                    .is_checked(move || mb_checked.get())
                    .left_button_content("ok")
                    .right_button_content("cancel")
                    .right_button_disabled(true)
                    .on_check_changed(move |c: &bool| mb_checked.set(*c))
                    .on_dismissed(move |r: &CustomMessageBoxResult| {
                        mb_result.set(format!("{r:?}").into());
                    })
                    .on_open_changed(move |o: &bool| mb_open.set(*o))
                    .child(text("Custom child note")),
            )
    }

    #[test]
    fn custom_message_box_headered_and_property_grid_work() {
        let mut app = start_harness::<NewToolkitControlsHarness>();

        // CustomMessageBox visible with caption, message, custom child, and checkbox
        app.wait_for("text:Confirm Sync").unwrap();
        app.wait_for("text:Upload camera roll to OneDrive?").unwrap();
        app.wait_for("text:Custom child note").unwrap();

        // Toggle checkbox
        app.press("role:checkbox[Remember choice]").unwrap();
        app.wait_for("text:mb_open=true mb_chk=true mb_res=pending")
            .unwrap();

        // Right button is disabled so left button dismisses with LeftButton
        app.press("role:button[ok]").unwrap();
        app.wait_for("text:mb_open=false mb_chk=true mb_res=LeftButton")
            .unwrap();

        // HeaderedContentControl & HeaderedItemsControl rendered
        app.wait_for("text:Account Info").unwrap();
        app.wait_for("text:alex@lumia.local").unwrap();
        app.wait_for("text:Recent Devices").unwrap();
        app.wait_for("text:Lumia 920").unwrap();
        app.wait_for("text:Lumia 1520").unwrap();

        // PropertyGrid accent categories and inline Switch editor
        app.wait_for("text:Appearance").unwrap();
        app.wait_for("text:Behavior").unwrap();
        app.press("role:switch[DarkEnabled]").unwrap();
        app.wait_for("text:pg=DarkEnabled=true").unwrap();
    }

    #[component]
    fn GestureHarness() -> impl IntoElement {
        crate::init();
        let taps = signal(0u32);
        let double_taps = signal(0u32);
        let drags_started = signal(0u32);
        let drags_completed = signal(0u32);
        let last_dir = signal(SharedString::from("none"));

        view()
            .size_full()
            .p(px(16.0))
            .flex_col()
            .gap(px(12.0))
            .child(text(move || {
                format!(
                    "tap={} dbl={} ds={} dc={} dir={}",
                    taps.get(),
                    double_taps.get(),
                    drags_started.get(),
                    drags_completed.get(),
                    last_dir.get()
                )
            }))
            .child(
                gesture_listener()
                    .drag_threshold(6.0)
                    .double_tap_ms(400)
                    .on_tap(move || taps.update(|n| *n += 1))
                    .on_double_tap(move || double_taps.update(|n| *n += 1))
                    .on_drag_started(move || drags_started.update(|n| *n += 1))
                    .on_drag_delta(move |d: &GestureDragDelta| {
                        last_dir.set(format!("{:?}", d.direction).into());
                    })
                    .on_drag_completed(move || drags_completed.update(|n| *n += 1))
                    .child(
                        view()
                            .w(px(300.0))
                            .h(px(200.0))
                            .items_center()
                            .justify_center()
                            .child(text("GestureTarget")),
                    ),
            )
    }

    #[test]
    fn gesture_listener_detects_tap_double_tap_and_drag() {
        let mut app = start_harness::<GestureHarness>();

        app.press("text:GestureTarget").unwrap();
        app.wait_for("text:tap=1 dbl=0 ds=0 dc=0 dir=none").unwrap();

        app.press("text:GestureTarget").unwrap();
        app.wait_for("text:tap=1 dbl=1 ds=0 dc=0 dir=none").unwrap();

        app.drag(
            "text:GestureTarget",
            point(px(80.0), px(0.0)),
            DragOptions::default(),
        )
        .unwrap();
        app.wait_for("text:tap=1 dbl=1 ds=1 dc=1 dir=Right")
            .unwrap();
    }

    #[component]
    fn OverlayBoundsHarness() -> impl IntoElement {
        crate::init();
        let active = signal(0_u8);
        let close_all = move || active.set(0);

        view()
            .size_full()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(6.0))
                    .child(button("OpenFlyout").on_press(move || active.set(1)))
                    .child(button("OpenListFlyout").on_press(move || active.set(2)))
                    .child(button("OpenTimeSpan").on_press(move || active.set(3)))
                    .child(button("OpenAbout").on_press(move || active.set(4)))
                    .child(button("OpenInput").on_press(move || active.set(5)))
                    .child(button("OpenCustomBox").on_press(move || active.set(6))),
            )
            // Constrained clipped container to prove overlays escape parent bounds to full viewport.
            .child(
                view()
                    .w(px(240.0))
                    .h(px(160.0))
                    .overflow_hidden()
                    .child(
                        picker_flyout()
                            .open(move || Some(active.get() == 1))
                            .on_open_change(move |o: &bool| if !*o { close_all(); })
                            .title("Picker Flyout")
                            .confirmation_visible(true)
                            .child(text("FlyoutBody")),
                    )
                    .child(
                        list_picker_flyout()
                            .open(move || Some(active.get() == 2))
                            .on_open_change(move |o: &bool| if !*o { close_all(); })
                            .title("Choose Mode")
                            .items(vec![SelectItem::new("a", "Mode A")]),
                    )
                    .child(
                        about_prompt()
                            .open(move || Some(active.get() == 4))
                            .on_open_change(move |o: &bool| if !*o { close_all(); })
                            .app_title("AboutApp"),
                    )
                    .child(
                        input_prompt()
                            .open(move || Some(active.get() == 5))
                            .on_open_change(move |o: &bool| if !*o { close_all(); })
                            .title("Rename Item"),
                    )
                    .child(
                        custom_message_box()
                            .open(move || active.get() == 6)
                            .on_open_changed(move |o: &bool| if !*o { close_all(); })
                            .caption("BoxCaption")
                            .left_button_content("accept"),
                    ),
            )
            .child(when(move || active.get() == 3, move || {
                view().w(px(240.0)).h(px(160.0)).overflow_hidden().child(
                    time_span_picker()
                        .label("Duration")
                        .default_value(TimeSpanValue::new(1, 20, 30)),
                )
            }))
    }

    fn assert_full_viewport_overlay(app: &Headless, marker: &str, name: &str) {
        let leaf = app
            .screen()
            .layout(marker)
            .unwrap()
            .unwrap_or_else(|| panic!("{name}: missing {marker}"));
        assert!(!leaf.clipped, "{name}: {marker} should not be clipped");
        let nodes = app.screen().layout_nodes();
        let by_id: HashMap<_, _> = nodes.iter().map(|n| (n.id, n)).collect();
        let mut cur = nodes
            .iter()
            .find(|n| {
                (n.bounds.origin.x.0 - leaf.bounds.origin.x.0).abs() < 0.5
                    && (n.bounds.origin.y.0 - leaf.bounds.origin.y.0).abs() < 0.5
                    && (n.bounds.size.width.0 - leaf.bounds.size.width.0).abs() < 0.5
                    && (n.bounds.size.height.0 - leaf.bounds.size.height.0).abs() < 0.5
            })
            .unwrap_or_else(|| panic!("{name}: missing layout node for {marker}"));
        let mut top = cur;
        while let Some(&p) = by_id.get(&cur.parent) {
            assert!(
                !p.clips || (p.bounds.size.width.0 - 240.0).abs() > 1.0,
                "{name}: overlay ancestor unexpectedly trapped in 240x160 container: {:?}",
                p.bounds
            );
            top = cur;
            cur = p;
        }
        assert!(
            top.bounds.origin.x.0.abs() < 0.5
                && top.bounds.origin.y.0.abs() < 0.5
                && (top.bounds.size.width.0 - 420.0).abs() < 0.5
                && (top.bounds.size.height.0 - 820.0).abs() < 0.5,
            "{name}: expected (0, 0, 420, 820), got {:?}",
            top.bounds
        );
    }

    #[test]
    fn toolkit_overlays_escape_constrained_parent_and_fill_viewport() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(420.0), px(820.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<OverlayBoundsHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();

        // 1. PickerFlyout fills 420x820 and closes on Escape
        app.press("role:button[OpenFlyout]").unwrap();
        app.wait_for("text:FlyoutBody").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        assert_full_viewport_overlay(&app, "text:FlyoutBody", "PickerFlyout");
        let cancel_btn = app.screen().layout("role:button[cancel]").unwrap().unwrap();
        assert!(!cancel_btn.clipped && cancel_btn.bounds.origin.y.0 > 700.0);
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        assert!(!app.shows("FlyoutBody"));

        // 2. ListPickerFlyout fills 420x820 and closes on Escape
        app.press("role:button[OpenListFlyout]").unwrap();
        app.wait_for("text:Mode A").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        assert_full_viewport_overlay(&app, "text:Mode A", "ListPickerFlyout");
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        assert!(!app.shows("Mode A"));

        // 3. TimeSpanPicker fills 420x820 and closes on Escape
        app.press("role:button[OpenTimeSpan]").unwrap();
        app.press("role:button[Duration]").unwrap();
        app.wait_for("text:CHOOSE TIME SPAN").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        assert_full_viewport_overlay(&app, "text:CHOOSE TIME SPAN", "TimeSpanPicker");
        let done_btn = app.screen().layout("role:button[done]").unwrap().unwrap();
        assert!(!done_btn.clipped && done_btn.bounds.origin.y.0 > 700.0);
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        assert!(!app.shows("CHOOSE TIME SPAN"));

        // 4. AboutPrompt, InputPrompt, CustomMessageBox all fill 420x820 scrim
        for (trigger, marker, name) in [
            ("OpenAbout", "text:ABOUT", "AboutPrompt"),
            ("OpenInput", "text:rename item", "InputPrompt"),
            ("OpenCustomBox", "text:BoxCaption", "CustomMessageBox"),
        ] {
            app.press(&format!("role:button[{trigger}]")).unwrap();
            app.wait_for(marker).unwrap();
            app.run_for(Duration::from_millis(220)).unwrap();
            assert_full_viewport_overlay(&app, marker, name);
            app.press_key("Escape").unwrap();
            app.run_for(Duration::from_millis(220)).unwrap();
            assert!(!app.screen().matches(marker).unwrap());
        }
    }
}
