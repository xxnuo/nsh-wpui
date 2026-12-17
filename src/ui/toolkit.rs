//! Visual Studio Windows Phone Toolkit (`Microsoft.Phone.Controls.Toolkit` / `WPToolkit`),
//! Windows Phone 8.1 WinRT XAML (`Windows.UI.Xaml.Controls`), and
//! Coding4Fun Toolkit (`Coding4Fun.Toolkit.Controls`) controls for `nsh-wpui`:
//!
//! - **WPToolkit**: [`WrapPanel`], [`HubTile`], [`ExpanderView`], [`PhoneTextBox`],
//!   [`LongListMultiSelector`], [`TransferControl`], [`TurnstileFeather`],
//!   [`TurnstileFeatherItem`], and [`AutoCompleteBox`] (alias for `Combobox`).
//! - **WP8.1 WinRT XAML**: [`GridView`], [`PickerFlyout`], [`ListPickerFlyout`].
//! - **Coding4Fun Toolkit**: [`RoundButton`], [`RoundToggleButton`],
//!   [`InputPrompt`], [`AboutPrompt`], [`TimeSpanPicker`].

use std::{cell::Cell, rc::Rc, time::Duration};

use nsh_core::{MouseEvent, PressEvent, TransformKind, element::overlay, prelude::*};

use crate::{
    foundation::{
        drag_scroll::wp_scroll,
        feedback::{WpSound, play_sound},
        icons::{IconName, icon},
        motion::{
            WpPresence, loops_paused, play_motion, press_tilt, transition_colors,
            turnstile_back_in, turnstile_forward_in, wp_perspective_stage,
        },
        typography,
    },
    theme::{Theme, WpAccent, WpThemeHandle, scoped_theme},
    tokens,
    ui::{
        actions::button,
        fields::{
            Combobox, ComboboxElement, ComboboxProps, SelectItem, combobox, field, input,
            password_box,
        },
        shells::{app_bar_button, application_bar},
    },
};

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
            |s| s.flex_row().items_center(),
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

/// Visual animation state of [`HubTile`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum HubTileState {
    /// Full visual front with large centered icon and bottom title strip (default).
    #[default]
    Expanded,
    /// Split curtain showing top visual strip and bottom accent title/notification band.
    Semiexpanded,
    /// Full accent curtain displaying `message` body and bottom `title`.
    Collapsed,
    /// Flipped full accent message card highlighting `notification` and `message`.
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
    /// Emphasizes `notification` over `title` in the `Semiexpanded` curtain (default `false`).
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
    /// Tile width and height in points (default `173.0`, matching WP `173x173` HubTile).
    #[prop(default = 173.0)]
    pub size: Prop<f32>,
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
/// in-app `173x173pt` animated 4-state mosaic content tile with curtain
/// transitions, `notification` / `message` faces, `is_frozen` lock, and tilt press.
#[component]
pub fn HubTile(props: HubTileProps, cx: Scope<HubTileEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_state = signal(HubTileState::Expanded);
    let active_state = computed(move || props.state.get().unwrap_or_else(|| own_state.get()));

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
    let side = move || px(props.size.get().max(96.0));

    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(move || props.title.get())
            .focusable(true)
            .cursor_pointer()
            .w(side)
            .h(side)
            .overflow_hidden()
            .bg(move || t.surface())
            .active(|s| press_tilt(s, || false))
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
    .child(dynamic(move || match active_state.get() {
        HubTileState::Expanded => view()
            .size_full()
            .bg(tile_bg)
            .flex_col()
            .justify_between()
            .p(px(tokens::SPACE_3))
            .child(
                view()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .child(dynamic(move || {
                        props.icon.get().map(|ic| {
                            icon(ic).size(px(48.0)).text_color(tile_fg).into_element()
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
                view()
                    .w_full()
                    .flex_1()
                    .bg(move || t.inset())
                    .items_center()
                    .justify_center()
                    .child(dynamic(move || {
                        props.icon.get().map(|ic| {
                            icon(ic).size(px(34.0)).text_color(tile_bg).into_element()
                        })
                    })),
            )
            .child(
                view()
                    .w_full()
                    .flex_1()
                    .bg(tile_bg)
                    .p(px(tokens::SPACE_3))
                    .flex_col()
                    .justify_between()
                    .child(
                        typography::caption(text(move || {
                            if props.display_notification.get() {
                                props
                                    .notification
                                    .get()
                                    .or_else(|| props.message.get())
                                    .unwrap_or_else(|| props.title.get())
                            } else {
                                props
                                    .message
                                    .get()
                                    .or_else(|| props.notification.get())
                                    .unwrap_or_default()
                            }
                        }))
                        .number_of_lines(2)
                        .text_color(tile_fg),
                    )
                    .child(
                        typography::body(text(move || props.title.get()))
                            .font_weight(FontWeight::SEMIBOLD)
                            .number_of_lines(1)
                            .text_color(tile_fg),
                    ),
            )
            .into_element(),
        HubTileState::Collapsed | HubTileState::Flipped => view()
            .size_full()
            .bg(tile_bg)
            .p(px(tokens::SPACE_3))
            .flex_col()
            .justify_between()
            .child(
                view()
                    .w_full()
                    .flex_col()
                    .gap(px(4.0))
                    .child(dynamic(move || {
                        props.notification.get().map(|n| {
                            typography::caption(text(n))
                                .font_weight(FontWeight::BOLD)
                                .number_of_lines(1)
                                .text_color(tile_fg)
                                .into_element()
                        })
                    }))
                    .child(
                        typography::body(text(move || {
                            props
                                .message
                                .get()
                                .unwrap_or_else(|| props.title.get())
                        }))
                        .number_of_lines(4)
                        .text_color(tile_fg),
                    ),
            )
            .child(
                typography::caption(text(move || props.title.get()))
                    .font_weight(FontWeight::SEMIBOLD)
                    .number_of_lines(1)
                    .text_color(tile_fg),
            )
            .into_element(),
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
    /// Controlled expanded state.
    pub expanded: Prop<Option<bool>>,
    /// Initial expanded state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_expanded: Prop<bool>,
    /// Prevents expanding when `true` (renders as a flat non-expandable item).
    #[prop(default)]
    pub non_expandable: Prop<bool>,
    /// Nested items revealed beneath the header alongside the `2px` accent thread rail.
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
/// Outlook Mail style conversation expander with header, summary preview, and
/// an authentic `2px` `PhoneAccentBrush` vertical thread connector rail when open.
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
        .gap(px(tokens::SPACE_2))
        .child(
            transition_colors(
                view()
                    .role(AccessibilityRole::Button)
                    .label(move || props.header.get())
                    .focusable(move || !non_exp())
                    .cursor_pointer()
                    .w_full()
                    .py(px(tokens::SPACE_2))
                    .flex_col()
                    .gap(px(2.0))
                    .hover(|s| s.bg(move || t.foreground().opacity(0.06)))
                    .active(move |s| press_tilt(s, non_exp))
                    .on_press(move || {
                        if non_exp() {
                            return;
                        }
                        let next = !is_expanded.get_untracked();
                        if props.expanded.get_untracked().is_none() {
                            own_expanded.set(next);
                        }
                        cx.emit(ExpanderViewEvent::ExpandedChange(next));
                    }),
            )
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
                    }))
                    .child(when(
                        move || !non_exp(),
                        move || {
                            icon(if is_expanded.get() {
                                IconName::ChevronUp
                            } else {
                                IconName::ChevronDown
                            })
                            .size(px(16.0))
                            .text_color(move || t.accent())
                        },
                    )),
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
        .child(
            view()
                .w_full()
                .pl(px(tokens::SPACE_2))
                .flex_row()
                .items_stretch()
                .gap(px(tokens::SPACE_3))
                .style_when(move || !is_expanded.get() || non_exp(), |s| s.hidden())
                .child(
                    view()
                        .flex_col()
                        .items_center()
                        .pt(px(4.0))
                        .child(view().size(px(8.0)).bg(move || t.accent()))
                        .child(view().w(px(2.0)).flex_1().bg(move || t.accent())),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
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
    /// Shows the `tabular_nums` length counter below the input box (default `false`).
    #[prop(default)]
    pub length_indicator_visible: Prop<bool>,
    /// Minimum character count before the length indicator appears (default `0`).
    #[prop(default)]
    pub length_indicator_threshold: Prop<u32>,
    /// Displayed denominator in the length counter (e.g. `140` -> `"12/140"`).
    pub displayed_max_length: Prop<Option<u32>>,
    /// Hard maximum character count enforced by the underlying input.
    pub max_length: Prop<Option<u32>>,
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
    /// User tapped the embedded trailing `ActionIcon` button.
    #[args(value)]
    ActionIconTap(SharedString),
}

/// Windows Phone Toolkit `PhoneTextBox` (`Microsoft.Phone.Controls.PhoneTextBox`):
/// Metro text box with watermark `hint`, embedded trailing `ActionIcon` button,
/// and optional `tabular_nums` character `length_indicator`.
#[component]
pub fn PhoneTextBox(props: PhoneTextBoxProps, cx: Scope<PhoneTextBoxEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_val = signal(props.default_value.get_untracked());
    let cur_val = computed(move || props.value.get().unwrap_or_else(|| own_val.get()));
    let is_disabled = move || props.disabled.get();

    let box_row = view()
        .w_full()
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .child(
            view().flex_1().min_w(px(0.0)).child(
                input()
                    .placeholder(move || props.hint.get())
                    .value(move || Some(cur_val.get()))
                    .max_length(move || props.max_length.get())
                    .disabled(is_disabled)
                    .on_change(move |v: &SharedString| {
                        if props.value.get_untracked().is_none() {
                            own_val.set(v.clone());
                        }
                        cx.emit(PhoneTextBoxEvent::Change(v.clone()));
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
                        .cursor_pointer()
                        .size(px(tokens::TOUCH_TARGET))
                        .border_2()
                        .border_color(move || t.control_border())
                        .bg(move || t.surface())
                        .items_center()
                        .justify_center()
                        .hover(|s| s.border_color(move || t.accent()))
                        .active(move |s| press_tilt(s, is_disabled))
                        .on_press(move || {
                            if !is_disabled() {
                                cx.emit(PhoneTextBoxEvent::ActionIconTap(cur_val.get_untracked()));
                            }
                        }),
                )
                .child(
                    icon(ic)
                        .size(px(20.0))
                        .text_color(move || {
                            if is_disabled() {
                                t.disabled()
                            } else {
                                t.foreground()
                            }
                        }),
                )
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
                    && (cur_val.get().chars().count() as u32)
                        >= props.length_indicator_threshold.get()
            },
            move || {
                let len = cur_val.get().chars().count() as u32;
                let max = props.displayed_max_length.get().or_else(|| props.max_length.get());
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
    /// Grouped items displayed in the list.
    #[prop(default)]
    pub items: Prop<Vec<LongListMultiItem>>,
    /// Controlled list of currently selected item IDs.
    pub selected_ids: Prop<Option<Vec<SharedString>>>,
    /// Controlled multi-selection mode flag (slides `30x30` checkboxes into view).
    pub selection_enabled: Prop<Option<bool>>,
    /// Initial multi-selection mode when uncontrolled (default `false`).
    #[prop(default)]
    pub default_selection_enabled: Prop<bool>,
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
    /// User tapped a row body while not in multi-selection mode.
    #[args(id)]
    ItemTap(SharedString),
}

/// Windows Phone Toolkit `LongListMultiSelector`
/// (`Microsoft.Phone.Controls.LongListMultiSelector`): grouped Metro list where
/// tapping the left edge of any row enters multi-select mode and slides
/// `30x30pt` square checkboxes onto every row.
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
        props
            .selection_enabled
            .get()
            .unwrap_or_else(|| own_enabled.get())
    });

    let set_sel_mode = move |next: bool| {
        if is_sel_mode.get_untracked() == next {
            return;
        }
        if props.selection_enabled.get_untracked().is_none() {
            own_enabled.set(next);
        }
        cx.emit(LongListMultiSelectorEvent::SelectionEnabledChange(next));
    };

    let toggle_id = move |id: SharedString, enter_mode: bool| {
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
        } else if empty && props.selection_enabled.get_untracked().is_none() {
            set_sel_mode(false);
        }
    };

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_2))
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
                            .size(px(42.0))
                            .border_2()
                            .border_color(move || t.accent())
                            .items_end()
                            .justify_start()
                            .pl(px(5.0))
                            .pb(px(2.0))
                            .on_press(move || jump_open.update(|v| *v = !*v))
                            .child(
                                typography::title(text(g_lbl.to_lowercase()))
                                    .text_color(move || t.foreground()),
                            ),
                    );
                }

                for item in bucket {
                    let id_edge = item.id.clone();
                    let id_row = item.id.clone();
                    let id_chk = item.id.clone();
                    let title_edge = item.title.clone();
                    let title_row = item.title.clone();
                    let is_checked =
                        computed(move || sel_ids.with(|s| s.iter().any(|x| x == &id_chk)));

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
                                    .w(move || if is_sel_mode.get() { px(34.0) } else { px(24.0) })
                                    .h(px(36.0))
                                    .items_center()
                                    .justify_center()
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        toggle_id(id_edge.clone(), !is_sel_mode.get_untracked());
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
                                                            .text_color(move || t.on_accent())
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
                                        .hover(|s| s.bg(move || t.foreground().opacity(0.07)))
                                        .active(|s| press_tilt(s, || false))
                                        .on_press(move || {
                                            if is_sel_mode.get_untracked() {
                                                toggle_id(id_row.clone(), false);
                                            } else {
                                                cx.emit(LongListMultiSelectorEvent::ItemTap(
                                                    id_row.clone(),
                                                ));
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
                col = col.child(g_col);
            }
            col
        }))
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
}

/// Props of [`TransferControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TransferControlProps {
    /// Transfer item display name (e.g. app or podcast title).
    pub title: Prop<SharedString>,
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
/// background transfer row with determinate progress track and action controls.
#[component]
pub fn TransferControl(
    props: TransferControlProps,
    cx: Scope<TransferControlEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let state = props.state;
    let pct = computed(move || props.progress.get().clamp(0.0, 100.0));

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
                    typography::subtitle(text(move || props.title.get()))
                        .number_of_lines(1)
                        .text_color(move || t.foreground()),
                )
                .child(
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
                        ),
                )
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

/// Windows Phone 8.1 WinRT XAML `GridView` (`Windows.UI.Xaml.Controls.GridView`):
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

/// Windows Phone 8.1 WinRT XAML `PickerFlyout`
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

    overlay().child(when(
        move || presence.mounted.get(),
        move || {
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
                                        .label("done")
                                        .icon(IconName::Check)
                                        .on_press(move || {
                                            cx.emit(PickerFlyoutEvent::Confirmed);
                                            set_open(false);
                                        }),
                                )
                                .child(
                                    app_bar_button()
                                        .label("cancel")
                                        .icon(IconName::Close)
                                        .on_press(move || {
                                            cx.emit(PickerFlyoutEvent::Cancelled);
                                            set_open(false);
                                        }),
                                )
                        },
                    )),
            )
        },
    ))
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

/// Windows Phone 8.1 WinRT XAML `ListPickerFlyout`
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

    overlay().child(when(
        move || presence.mounted.get(),
        move || {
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
                                        .label("done")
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
                                    .label("cancel")
                                    .icon(IconName::Close)
                                    .on_press(move || {
                                        cx.emit(ListPickerFlyoutEvent::Cancel);
                                        set_open(false);
                                    }),
                            ),
                    ),
            )
        },
    ))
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

    overlay().child(when(
        move || presence.mounted.get(),
        move || {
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
                        .py(px(tokens::SPACE_6))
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
                                    .placeholder(move || props.placeholder.get())
                                    .value(move || Some(draft.get()))
                                    .on_change(move |v: &SharedString| draft.set(v.clone()))
                                    .into_element()
                            } else {
                                input()
                                    .placeholder(move || props.placeholder.get())
                                    .value(move || Some(draft.get()))
                                    .on_change(move |v: &SharedString| draft.set(v.clone()))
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
                                                .unwrap_or_else(|| SharedString::from("ok"))
                                        })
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
                                                .unwrap_or_else(|| SharedString::from("cancel"))
                                        })
                                        .on_press(move || {
                                            cx.emit(InputPromptEvent::Cancel);
                                            set_open(false);
                                        }),
                                    ),
                                ),
                        ),
                )
        },
    ))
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

    overlay().child(when(
        move || presence.mounted.get(),
        move || {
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
                        .py(px(tokens::SPACE_6))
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
                                button("ok").primary().on_press(move || {
                                    cx.emit(AboutPromptEvent::Close);
                                    set_open(false);
                                }),
                            ),
                        ),
                )
        },
    ))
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
                view()
                    .w_full()
                    .h(px(76.0))
                    .bg(move || t.accent())
                    .items_center()
                    .justify_center()
                    .child(
                        typography::header(text(move || format!("{:02}", getter(draft.get()))))
                            .tabular_nums()
                            .text_color(move || t.on_accent()),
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
        .child(overlay().child(when(
            move || presence.mounted.get(),
            move || {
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
                                        .label("done")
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
                                        .label("cancel")
                                        .icon(IconName::Close)
                                        .on_press(move || open.set(false)),
                                ),
                        ),
                )
            },
        )))
}

// ============================================================================
// TSX Registration
// ============================================================================

/// Registers all Visual Studio WPToolkit, WP8.1 WinRT XAML, and Coding4Fun
/// controls for TSX (`import { ... } from "nsh-wpui"`).
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<WrapPanel>()
        .register::<HubTile>()
        .register::<ExpanderView>()
        .register::<PhoneTextBox>()
        .register::<LongListMultiSelector>()
        .register::<TransferControl>()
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
