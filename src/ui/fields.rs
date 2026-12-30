//! Windows Phone (Metro UI) form, field, label, and text input controls:
//! [`Label`], [`Field`], [`FieldGroup`], [`FieldSet`], [`FieldLegend`],
//! [`FieldLabel`], [`FieldTitle`], [`FieldDescription`], [`FieldError`],
//! [`FieldSeparator`], [`FieldContent`], [`Form`], [`FormField`], [`FormItem`],
//! [`FormLabel`], [`FormControl`], [`FormDescription`], [`FormMessage`],
//! [`Input`], [`Textarea`], [`PasswordBox`], [`InputGroup`], [`InputGroupAddon`],
//! [`InputGroupButton`], [`InputGroupText`], [`InputGroupInput`],
//! [`InputGroupTextarea`], [`InputGroupPasswordToggle`], [`NumberInput`],
//! [`OtpInput`] ([`InputOtp`]), and [`Combobox`] ([`AutoSuggestBox`]).

use std::{collections::HashMap, rc::Rc};

use nsh_base::{
    ComboboxEvent as BaseComboboxEvent, NumberInput as BaseNumberInput, NumberInputApi as BaseNumberInputApi,
    OtpInputCompleteEvent, combobox as base_combobox, number_input as base_number_input,
    otp_input as base_otp_input,
};
use nsh_core::{
    LiveRegion,
    element::{
        AutoFill, ElementTarget, InputPartStyle, IntoProp, JsHost, JsIn, JsObject, JsOwned,
        JsValue, PropError, Style, StyleRefinement, TextPartStyle, TsTypes, input as host_input,
    },
    js::host::HostValue,
    prelude::*,
};

use crate::{
    foundation::{
        icons::{IconName, icon},
        interaction::touch_hit_slop,
        motion,
        shorthand::{ButtonVariant, ControlSize},
    },
    theme::{ThemeMode, WpThemeHandle, scoped_theme},
    tokens,
};

fn resolve_color(t: WpThemeHandle, color: AdaptiveColor) -> Hsla
{
    match t.mode() {
        ThemeMode::Dark => color.dark,
        ThemeMode::Light => color.light,
    }
}

fn resolve_keyboard_appearance(
    t: WpThemeHandle,
    appearance: KeyboardAppearance,
) -> KeyboardAppearance {
    match appearance {
        KeyboardAppearance::Default => match t.mode() {
            ThemeMode::Dark => KeyboardAppearance::Dark,
            ThemeMode::Light => KeyboardAppearance::Light,
        },
        other => other,
    }
}

/// Optional target control reference for [`Label`], [`FieldLabel`], and [`FormLabel`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WpFieldRef(Option<ElementRef>);

impl WpFieldRef {
    /// No target control.
    pub const NONE: Self = Self(None);

    /// Focuses the referenced element if present.
    pub fn focus(&self) {
        if let Some(el) = self.0 {
            el.focus();
        }
    }
}

impl From<ElementRef> for WpFieldRef {
    fn from(el: ElementRef) -> Self {
        Self(Some(el))
    }
}

nsh_core::static_reactive!(WpFieldRef: WpFieldRef, ElementRef);

impl JsValue for WpFieldRef {
    fn ts_type(_types: &mut TsTypes) -> String {
        "ViewRef".into()
    }

    fn from_js(_value: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self(None))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Option::<String>::None.to_js(host)
    }
}

/// Platform autofill / `autoComplete` hint wrapping NSH's [`AutoFill`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AutoComplete(pub AutoFill);

impl From<AutoFill> for AutoComplete {
    fn from(fill: AutoFill) -> Self {
        Self(fill)
    }
}

nsh_core::static_reactive!(AutoComplete: AutoComplete, AutoFill);

impl JsValue for AutoComplete {
    fn ts_type(types: &mut TsTypes) -> String {
        <AutoFill as HostValue>::ts_type(types)
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.is_nullish() {
            return Ok(Self::default());
        }
        value
            .as_string()
            .and_then(|name| AutoFill::parse(&name))
            .map(Self)
            .ok_or_else(|| value.expected("an autoComplete value"))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Option::<String>::None.to_js(host)
    }
}

// ===========================================================================
// Shared Controlled/Uncontrolled & Field Context Helpers
// ===========================================================================

/// A reactive state wrapper that uses `controlled` when `Some`, otherwise
/// manages an internal `Signal` initialized from `default`.
pub(crate) struct Controllable<T: 'static> {
    controlled: Prop<Option<T>>,
    own: Signal<T>,
}

impl<T: 'static> Clone for Controllable<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for Controllable<T> {}

impl<T: Clone + PartialEq + 'static> Controllable<T> {
    /// Creates a controllable wrapper over `controlled` with `default` initial value.
    pub(crate) fn new(controlled: Prop<Option<T>>, default: T) -> Self {
        Self {
            controlled,
            own: signal(default),
        }
    }

    /// Reads the current effective value (subscribing reactively).
    pub(crate) fn get(self) -> T {
        self.controlled.get().unwrap_or_else(|| self.own.get())
    }

    /// Reads the current effective value without subscribing.
    pub(crate) fn get_untracked(self) -> T {
        self.controlled
            .get_untracked()
            .unwrap_or_else(|| self.own.get_untracked())
    }

    /// Updates internal state when uncontrolled.
    pub(crate) fn set(self, value: T) {
        if self.controlled.get_untracked().is_none() {
            self.own.set(value);
        }
    }
}

/// Shared reactive state propagated from [`Field`], [`FieldSet`], [`FormField`],
/// and [`FormControl`] to nested input, choice, and picker controls.
#[derive(Clone, Copy)]
pub(crate) struct WpFieldState {
    pub(crate) invalid: Memo<bool>,
    pub(crate) disabled: Memo<bool>,
    pub(crate) described_by: Signal<Option<ElementTarget>>,
    pub(crate) control_node: Signal<Option<ElementRef>>,
    pub(crate) control_activate: Stored<Option<Rc<dyn Fn()>>>,
}

impl WpFieldState {
    pub(crate) fn register_focus(self, node: ElementRef) {
        self.control_node.set(Some(node));
        cleanup(move || {
            if untracked(|| self.control_node.try_get()).flatten() == Some(node) {
                self.control_node.try_set(None);
            }
        });
    }

    pub(crate) fn register_activate(self, act: impl Fn() + 'static) {
        self.control_activate.replace(Some(Rc::new(act)));
        cleanup(move || {
            self.control_activate.try_with(|slot| *slot = None);
        });
    }

    pub(crate) fn activate(self) {
        let act = self.control_activate.with(|slot| slot.clone());
        if let Some(act) = act {
            act();
        } else if let Some(node) = self.control_node.get_untracked() {
            node.focus();
        }
    }
}

/// Captures the enclosing [`Field`], [`FieldSet`], or [`FormControl`] context.
pub(crate) fn current_field() -> Option<WpFieldState> {
    use_context::<Option<WpFieldState>>().flatten()
}

/// Enclosing `FieldSet` disabled flag.
#[derive(Clone, Copy)]
struct FieldSetDisabled(Memo<bool>);

fn current_fieldset_disabled() -> bool {
    use_context::<Option<FieldSetDisabled>>()
        .flatten()
        .is_some_and(|s| s.0.get())
}

/// Label text provided by an enclosing [`Field`] or [`FormItem`].
#[derive(Clone, Copy)]
struct FieldLabelText(Signal<Option<SharedString>>);

pub(crate) fn spoken_label(
    explicit: Prop<Option<SharedString>>,
) -> impl Fn() -> Option<SharedString> + Copy + 'static {
    let field_label = use_context::<Option<FieldLabelText>>().flatten();
    move || {
        explicit
            .get()
            .or_else(|| field_label.and_then(|l| l.0.get()))
    }
}

/// Clears field/input-group contexts inside floating overlays.
pub(crate) fn clear_field_context() {
    provide_context(None::<WpFieldState>);
    provide_context(None::<InputGroupCx>);
}

/// Shared WP text box frame styling: `input_idle` -> `input_bg` on focus,
/// `2px` `input_idle_border` at rest, `3px` `accent` border on focus, and a
/// `3px` `danger` error bar when `invalid` is `true`.
pub(crate) fn wp_textbox_frame<E: Styled>(
    el: E,
    t: WpThemeHandle,
    focused: impl Fn() -> bool + Copy + 'static,
    invalid: impl Fn() -> bool + Copy + 'static,
    disabled: impl Fn() -> bool + Copy + 'static,
) -> E {
    let el = el
        .rounded(px(tokens::RADIUS))
        .border(move || {
            if focused() {
                px(tokens::ACCENT_BAR)
            } else {
                px(tokens::BORDER)
            }
        })
        .border_l(move || {
            if invalid() || focused() {
                px(tokens::ACCENT_BAR)
            } else {
                px(tokens::BORDER)
            }
        })
        .border_color(move || {
            if invalid() {
                t.danger()
            } else if disabled() {
                t.border()
            } else if focused() {
                t.accent()
            } else {
                t.input_idle_border()
            }
        })
        .bg(move || {
            if disabled() {
                t.inset()
            } else if focused() {
                t.input_bg()
            } else {
                t.input_idle()
            }
        })
        .text_color(move || {
            if disabled() {
                t.disabled()
            } else {
                t.input_fg()
            }
        });
    motion::transition_colors(el)
}

fn input_height(size: ControlSize) -> f32 {
    match size {
        ControlSize::Small => 32.0,
        ControlSize::Medium => 40.0,
        ControlSize::Large => 48.0,
    }
}

fn input_padding_x(size: ControlSize) -> f32 {
    match size {
        ControlSize::Small => tokens::SPACE_2,
        ControlSize::Medium => tokens::SPACE_3,
        ControlSize::Large => tokens::SPACE_4,
    }
}

fn input_font_size(size: ControlSize) -> f32 {
    match size {
        ControlSize::Small => 13.0,
        ControlSize::Medium => tokens::TYPE_BODY,
        ControlSize::Large => 17.0,
    }
}

// ===========================================================================
// SelectItem (shared with pickers.rs)
// ===========================================================================

/// An item inside a [`Combobox`], [`Select`](crate::ui::pickers::Select), or
/// [`NativeSelect`](crate::ui::pickers::NativeSelect) list.
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct SelectItem {
    /// Unique value reported by `onChange` when this item is selected.
    pub value: SharedString,
    /// Human-readable label shown in the list and trigger.
    pub label: SharedString,
    /// Optional section group header for adjacent items sharing the same group.
    #[prop(skip_none)]
    pub group: Option<SharedString>,
    /// Whether this item is disabled and cannot be chosen.
    #[prop(default)]
    pub disabled: bool,
}

impl SelectItem {
    /// Creates an enabled item with `value` and display `label`.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            group: None,
            disabled: false,
        }
    }

    /// Assigns an optional section `group` name.
    pub fn group(mut self, name: impl Into<SharedString>) -> Self {
        self.group = Some(name.into());
        self
    }

    /// Marks whether this item is disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Converts to `nsh_base::SelectItem`.
    pub(crate) fn to_base(&self) -> nsh_base::SelectItem {
        let mut item = nsh_base::SelectItem::new(self.value.clone(), self.label.clone())
            .disabled(self.disabled);
        if let Some(group) = &self.group {
            item = item.group(group.clone());
        }
        item
    }
}

// ===========================================================================
// Label
// ===========================================================================

/// Props for [`Label`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LabelProps {
    /// Optional target control reference focused or activated when the label is pressed.
    #[prop(default)]
    pub html_for: Prop<WpFieldRef>,
    /// Whether the label is dimmed and ignores presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Label text or inline children.
    pub children: Prop<Children>,
}

/// A Metro field label (`13pt`–`15pt` subtle/foreground label). Pressing it
/// focuses the target control when `htmlFor` is set.
#[component]
pub fn Label(props: LabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field = current_field();
    let disabled = move || props.disabled.get() || field.is_some_and(|f| f.disabled.get());
    let invalid = move || field.is_some_and(|f| f.invalid.get());
    view()
        .disabled(disabled)
        .focusable(false)
        .role(AccessibilityRole::Text)
        .on_press(move || {
            if !untracked(disabled) {
                let target = props.html_for.get_untracked();
                if target != WpFieldRef::NONE {
                    target.focus();
                } else if let Some(f) = field {
                    f.activate();
                }
            }
        })
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .font_family(tokens::font_body())
        .text_size(px(tokens::TYPE_BODY))
        .line_height(px(20.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(move || {
            if disabled() {
                t.disabled()
            } else if invalid() {
                t.danger()
            } else {
                t.foreground()
            }
        })
        .select_none()
        .cursor(Cursor::Default)
        .child(props.children)
}

// ===========================================================================
// Field Family (Field, FieldGroup, FieldSet, FieldLegend, FieldLabel, ...)
// ===========================================================================

/// Layout orientation for a [`Field`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum FieldOrientation {
    /// Label stacked above the control (Windows Phone default).
    #[default]
    Vertical,
    /// Label placed beside the control in a row.
    Horizontal,
    /// Vertical on narrow containers, horizontal when width `>= 448pt`.
    Responsive,
}

/// Visual size variant for a [`FieldLegend`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum FieldLegendVariant {
    /// Standard section legend (`20pt` Subtitle).
    #[default]
    Legend,
    /// Compact label-sized legend (`15pt` Body).
    Label,
}

/// One validation error entry `{ message }` compatible with TSX validation libraries.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct FieldErrorMessage {
    /// Validation error message text.
    pub message: Option<SharedString>,
}

/// Collection of validation messages passed to [`FieldError::errors`].
///
/// Accepts `{ message?: string }[]` or `string[]` from TSX, or `FromIterator` in Rust.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FieldErrors(Vec<SharedString>);

impl FieldErrors {
    /// Returns non-empty unique error messages in order.
    pub fn messages(&self) -> Vec<SharedString> {
        let mut out = Vec::new();
        for msg in &self.0 {
            if !msg.trim().is_empty() && !out.contains(msg) {
                out.push(msg.clone());
            }
        }
        out
    }
}

impl<S: Into<SharedString>> FromIterator<S> for FieldErrors {
    fn from_iter<I: IntoIterator<Item = S>>(iter: I) -> Self {
        Self(iter.into_iter().map(Into::into).collect())
    }
}

impl JsValue for FieldErrors {
    fn ts_type(_types: &mut TsTypes) -> String {
        "({ message?: string | null } | string | null | undefined)[]".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.is_nullish() {
            return Ok(Self::default());
        }
        let Some(len) = value.array_len()? else {
            return Err(value.expected("a list of `{ message }` objects or strings"));
        };
        let mut messages = Vec::with_capacity(len);
        for i in 0..len {
            let item = value.index(i)?;
            let item = item.get();
            if item.is_nullish() {
                continue;
            }
            if let Some(text) = item.as_string() {
                messages.push(SharedString::from(text));
                continue;
            }
            let message = item.field("message")?;
            if let Some(text) = message.get().as_string() {
                messages.push(SharedString::from(text));
            }
        }
        Ok(Self(messages))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0
            .iter()
            .map(|m| FieldErrorMessage {
                message: Some(m.clone()),
            })
            .collect::<Vec<_>>()
            .to_js(host)
    }
}

nsh_core::static_reactive!(FieldErrors: FieldErrors);

#[derive(Clone, Copy)]
struct FieldGroupWidth(Signal<Option<Points>>);

#[derive(Clone, Copy)]
struct FieldLayoutCx {
    horizontal: Memo<bool>,
}

/// Props for [`Field`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldProps {
    /// Optional shorthand label rendered above the control.
    pub label: Prop<Option<SharedString>>,
    /// Optional shorthand helper description rendered below the control.
    pub description: Prop<Option<SharedString>>,
    /// Optional shorthand validation error shown in `danger` color.
    pub error: Prop<Option<SharedString>>,
    /// Marks shorthand label with a required `*` indicator.
    #[prop(default)]
    pub required: Prop<bool>,
    /// Layout orientation (`vertical`, `horizontal`, `responsive`).
    #[prop(default)]
    pub orientation: Prop<FieldOrientation>,
    /// Marks this field invalid, propagating red error styling to label and control.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Disables the field and nested controls (OR'ed with any enclosing [`FieldSet`]).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Field children (`FieldLabel`, control, `FieldDescription`, `FieldError`, ...).
    pub children: Prop<Children>,
}

/// A Windows Phone form field container supporting both shorthand props
/// (`label`, `description`, `error`) and composable parts (`FieldLabel`,
/// `FieldDescription`, `FieldError`, `FieldContent`).
#[component]
pub fn Field(props: FieldProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let set_disabled = current_fieldset_disabled();
    let group_width = use_context::<Option<FieldGroupWidth>>().flatten();
    let invalid = computed(move || props.invalid.get() || props.error.with(Option::is_some));
    let disabled = computed(move || props.disabled.get() || set_disabled);
    let described_by = signal(None::<ElementTarget>);
    let control_node = signal(None::<ElementRef>);
    let control_activate = stored(None::<Rc<dyn Fn()>>);
    let label_sig = signal(props.label.get_untracked());
    effect(move || {
        label_sig.set(props.label.get());
    });

    let state = WpFieldState {
        invalid,
        disabled,
        described_by,
        control_node,
        control_activate,
    };
    provide_context(Some(state));
    provide_context(Some(FieldLabelText(label_sig)));

    let horizontal = computed(move || match props.orientation.get() {
        FieldOrientation::Vertical => false,
        FieldOrientation::Horizontal => true,
        FieldOrientation::Responsive => group_width
            .and_then(|g| g.0.get())
            .is_some_and(|w| f32::from(w) >= 448.0),
    });
    provide_context(Some(FieldLayoutCx { horizontal }));

    let has_shorthand_label = move || props.label.with(Option::is_some);
    let shorthand_note = move || props.error.get().or_else(|| props.description.get());

    view()
        .role(AccessibilityRole::Group)
        .w_full()
        .gap(px(tokens::SPACE_1))
        .style_with(move |s| {
            if horizontal.get() {
                s.flex_row().items_start().gap(px(tokens::SPACE_3))
            } else {
                s.flex_col()
            }
        })
        .child(when(has_shorthand_label, move || {
            view()
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_1))
                .on_press(move || {
                    if !untracked(|| disabled.get()) {
                        state.activate();
                    }
                })
                .child(
                    text(move || props.label.get().unwrap_or_default())
                        .font_family(tokens::font_body())
                        .text_size(px(tokens::TYPE_BODY))
                        .line_height(px(20.0))
                        .text_color(move || {
                            if disabled.get() {
                                t.disabled()
                            } else if invalid.get() {
                                t.danger()
                            } else {
                                t.subtle()
                            }
                        }),
                )
                .child(when(props.required, move || {
                    text("*")
                        .text_size(px(tokens::TYPE_BODY))
                        .text_color(move || t.danger())
                        .accessibility_elements_hidden(true)
                }))
        }))
        .child(props.children)
        .child(dynamic(move || {
            shorthand_note().map(|note| {
                let is_err = props.error.with(Option::is_some);
                text(note)
                    .font_family(tokens::font_body())
                    .text_size(px(tokens::TYPE_CAPTION))
                    .line_height(px(16.0))
                    .text_color(move || if is_err { t.danger() } else { t.subtle() })
                    .into_element()
            })
        }))
}

/// Props for [`FieldGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldGroupProps {
    /// Grouped fields and separators.
    pub children: Prop<Children>,
}

/// Vertical column of [`Field`]s spaced by `16pt` (`12pt` when nested).
#[component]
pub fn FieldGroup(props: FieldGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let nested = use_context::<Option<FieldGroupWidth>>().flatten().is_some();
    let width = signal(None::<Points>);
    provide_context(Some(FieldGroupWidth(width)));
    view()
        .flex_col()
        .w_full()
        .gap(px(if nested {
            tokens::SPACE_3
        } else {
            tokens::SPACE_4
        }))
        .on_layout(move |bounds: &Bounds<Points>| {
            let next = Some(bounds.size.width);
            if width.get_untracked() != next {
                width.set(next);
            }
        })
        .child(props.children)
}

/// Props for [`FieldSet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldSetProps {
    /// Disables every control inside this set.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible name for the field set.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Set legend, description, and field groups.
    pub children: Prop<Children>,
}

/// Logical group of related fields with shared `disabled` propagation.
#[component]
pub fn FieldSet(props: FieldSetProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let parent_disabled = current_fieldset_disabled();
    let disabled = computed(move || props.disabled.get() || parent_disabled);
    provide_context(Some(FieldSetDisabled(disabled)));
    view()
        .role(AccessibilityRole::Group)
        .optional_label(props.accessibility_label)
        .flex_col()
        .w_full()
        .gap(px(tokens::SPACE_4))
        .child(props.children)
}

/// Props for [`FieldLegend`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldLegendProps {
    /// Display tier (`legend` or `label`).
    #[prop(default)]
    pub variant: Prop<FieldLegendVariant>,
    /// Legend text content.
    pub children: Prop<Children>,
}

/// Title heading for a [`FieldSet`].
#[component]
pub fn FieldLegend(props: FieldLegendProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let is_label = move || props.variant.get() == FieldLegendVariant::Label;
    view()
        .flex_row()
        .items_center()
        .font_family(move || {
            if is_label() {
                tokens::font_body()
            } else {
                tokens::font_display()
            }
        })
        .text_size(move || {
            px(if is_label() {
                tokens::TYPE_BODY
            } else {
                tokens::TYPE_SUBTITLE
            })
        })
        .line_height(move || {
            px(if is_label() {
                20.0
            } else {
                24.0
            })
        })
        .font_weight(FontWeight::NORMAL)
        .style_when(is_label, |s| s.font_weight(FontWeight::SEMIBOLD))
        .text_color(move || t.foreground())
        .child(props.children)
}

/// Props for [`FieldLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldLabelProps {
    /// Explicit control reference focused on press (defaults to enclosing [`Field`]'s control).
    #[prop(default)]
    pub html_for: Prop<WpFieldRef>,
    /// Disables press activation and dims the label.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Label text or inline children.
    pub children: Prop<Children>,
}

/// Subtle top-aligned Windows Phone label tied to its enclosing [`Field`].
#[component]
pub fn FieldLabel(props: FieldLabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field = current_field();
    let layout = use_context::<Option<FieldLayoutCx>>().flatten();
    let disabled = move || props.disabled.get() || field.is_some_and(|f| f.disabled.get());
    let invalid = move || field.is_some_and(|f| f.invalid.get());
    let horizontal = move || layout.is_some_and(|l| l.horizontal.get());
    view()
        .disabled(disabled)
        .focusable(false)
        .role(AccessibilityRole::Text)
        .on_press(move || {
            if !untracked(disabled) {
                let target = props.html_for.get_untracked();
                if target != WpFieldRef::NONE {
                    target.focus();
                } else if let Some(f) = field {
                    f.activate();
                }
            }
        })
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_1))
        .style_when(horizontal, |s| s.min_w(px(140.0)).pt(px(tokens::SPACE_2)))
        .font_family(tokens::font_body())
        .text_size(px(tokens::TYPE_BODY))
        .line_height(px(20.0))
        .text_color(move || {
            if disabled() {
                t.disabled()
            } else if invalid() {
                t.danger()
            } else {
                t.subtle()
            }
        })
        .select_none()
        .cursor(Cursor::Default)
        .child(props.children)
}

/// Props for [`FieldTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldTitleProps {
    /// Title content.
    pub children: Prop<Children>,
}

/// Non-interactive title element styled consistently with [`FieldLabel`].
#[component]
pub fn FieldTitle(props: FieldTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field = current_field();
    view()
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_1))
        .font_family(tokens::font_body())
        .text_size(px(tokens::TYPE_BODY))
        .line_height(px(20.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(move || {
            if field.is_some_and(|f| f.disabled.get()) {
                t.disabled()
            } else if field.is_some_and(|f| f.invalid.get()) {
                t.danger()
            } else {
                t.foreground()
            }
        })
        .child(props.children)
}

/// Props for [`FieldDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldDescriptionProps {
    /// Description text or inline children.
    pub children: Prop<Children>,
}

/// Subtle helper description text (`12pt` Caption) below a field control.
#[component]
pub fn FieldDescription(props: FieldDescriptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let el_ref = element_ref();
    if let Some(f) = current_field()
        && let Some(target) = Option::<ElementTarget>::from(el_ref)
        && untracked(|| f.described_by.get()).is_none()
    {
        f.described_by.set(Some(target));
    }
    text("")
        .element_ref(&el_ref)
        .font_family(tokens::font_body())
        .text_size(px(tokens::TYPE_CAPTION))
        .line_height(px(16.0))
        .text_color(move || t.subtle())
        .child(props.children)
}

/// Props for [`FieldError`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldErrorProps {
    /// Explicit error text children.
    pub children: Prop<Children>,
    /// Validation errors list (`{ message }[]` or `string[]`).
    #[prop(default)]
    pub errors: Prop<FieldErrors>,
    /// Accessibility role (`alert` by default).
    pub role: Prop<Option<AccessibilityRole>>,
}

/// Inline Metro validation error block (`danger` red text, `alert` live region).
#[component]
pub fn FieldError(props: FieldErrorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field = current_field();
    let el_ref = element_ref();
    let own = move || !props.children.with(|c| c.is_empty());
    let messages = computed(move || props.errors.with(FieldErrors::messages));
    let shown = move || own() || messages.with(|m| !m.is_empty());

    effect(move || {
        if let Some(f) = field
            && shown()
        {
            f.described_by.set(Option::<ElementTarget>::from(el_ref));
        }
    });

    view()
        .element_ref(&el_ref)
        .style_when(move || !shown(), |s| s.hidden())
        .role(move || props.role.get().unwrap_or(AccessibilityRole::Alert))
        .accessibility_live_region(move || {
            match props.role.get().unwrap_or(AccessibilityRole::Alert) {
                AccessibilityRole::Alert => LiveRegion::Assertive,
                AccessibilityRole::Summary => LiveRegion::Polite,
                _ => LiveRegion::None,
            }
        })
        .font_family(tokens::font_body())
        .text_size(px(tokens::TYPE_CAPTION))
        .line_height(px(16.0))
        .text_color(move || t.danger())
        .child(dynamic(move || {
            shown().then(|| {
                if untracked(own) {
                    text("").child(props.children).into_element()
                } else {
                    dynamic(move || {
                        let list = messages.get();
                        if list.len() == 1 {
                            text(list[0].clone()).into_element()
                        } else {
                            view()
                                .flex_col()
                                .gap(px(tokens::SPACE_1))
                                .children(list.into_iter().map(|m| text(m)))
                                .into_element()
                        }
                    })
                }
            })
        }))
}

/// Props for [`FieldSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldSeparatorProps {
    /// Optional centered text on the hairline divider.
    pub children: Prop<Children>,
    /// Extra Tailwind classes for the optional label pill.
    pub content_class: Prop<Option<SharedString>>,
    /// Inline style for the optional label pill.
    #[prop(default)]
    pub content_style: Prop<Style>,
}

/// Sharp `1px` hairline separator between [`FieldGroup`] sections.
#[component]
pub fn FieldSeparator(props: FieldSeparatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let has_text = !props.children.get_untracked().is_empty();
    view()
        .w_full()
        .h(px(20.0))
        .items_center()
        .justify_center()
        .child(
            view()
                .absolute()
                .left(px(0.0))
                .right(px(0.0))
                .top(px(9.5))
                .h(px(tokens::HAIRLINE))
                .bg(move || t.border()),
        )
        .when(has_text, move |v| {
            v.child(
                text("")
                    .px(px(tokens::SPACE_2))
                    .text_size(px(tokens::TYPE_CAPTION))
                    .line_height(px(16.0))
                    .text_color(move || t.subtle())
                    .bg(move || t.background())
                    .app_class(props.content_class)
                    .inline_style(move || props.content_style.get())
                    .child(props.children),
            )
        })
}

/// Props for [`FieldContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldContentProps {
    /// Stacked title and description content.
    pub children: Prop<Children>,
}

/// Column wrapper for a label/title and description inside a horizontal [`Field`].
#[component]
pub fn FieldContent(props: FieldContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .gap(px(tokens::SPACE_1))
        .child(props.children)
}

// ===========================================================================
// Form Family (Form, FormField, FormItem, FormLabel, FormControl, ...)
// ===========================================================================

/// Shared reactive form error store for [`Form`] and [`FormField`].
#[derive(Clone, Copy)]
pub struct FormState {
    errors: Signal<HashMap<SharedString, SharedString>>,
    submitted: Signal<bool>,
    submit_count: Signal<u64>,
}

impl Default for FormState {
    fn default() -> Self {
        Self::new()
    }
}

impl FormState {
    /// Creates an empty reactive form state.
    pub fn new() -> Self {
        Self {
            errors: signal(HashMap::new()),
            submitted: signal(false),
            submit_count: signal(0),
        }
    }

    /// Sets an error message for field `name`.
    pub fn set_error(&self, name: impl Into<SharedString>, message: impl Into<SharedString>) {
        let name = name.into();
        let message = message.into();
        self.errors.update(|map| {
            map.insert(name, message);
        });
    }

    /// Clears the error message for `name`, or all errors when `name` is `None`.
    pub fn clear_error(&self, name: Option<&str>) {
        self.errors.update(|map| match name {
            Some(k) => {
                map.remove(k);
            }
            None => map.clear(),
        });
    }

    /// Reads the current error message for `name`, if any.
    pub fn error(&self, name: &str) -> Option<SharedString> {
        self.errors.with(|map| map.get(name).cloned())
    }

    /// Returns `true` when there are no active errors.
    pub fn is_valid(&self) -> bool {
        self.errors.with(HashMap::is_empty)
    }

    /// Marks the form as submitted.
    pub fn mark_submitted(&self) {
        self.submitted.set(true);
    }

    /// Marks the form as submitted and emits [`FormEvent::Submit`] on the enclosing [`Form`].
    pub fn submit(&self) {
        self.submitted.set(true);
        self.submit_count.update(|n| *n = n.wrapping_add(1));
    }

    /// Whether the form has been submitted.
    pub fn is_submitted(&self) -> bool {
        self.submitted.get()
    }
}

#[derive(Clone, Copy)]
struct FormCx {
    state: FormState,
}

#[derive(Clone, Copy)]
struct FormFieldCx {
    error: Memo<Option<SharedString>>,
    invalid: Memo<bool>,
    disabled: Memo<bool>,
}

#[derive(Clone, Copy)]
struct FormItemCx {
    invalid: Memo<bool>,
    described_by: Signal<Option<ElementTarget>>,
    description_target: Signal<Option<ElementTarget>>,
    error_target: Signal<Option<ElementTarget>>,
}

impl FormItemCx {
    fn update_described_by(self) {
        let err = self.error_target.get_untracked();
        let desc = self.description_target.get_untracked();
        self.described_by.set(err.or(desc));
    }
}

/// Provides an external [`FormState`] to a nested [`Form`] and its [`FormField`]s.
pub fn provide_form_state(state: FormState) {
    provide_context(Some(state));
}

/// Returns the nearest enclosing [`FormState`], if inside a [`Form`] or [`provide_form_state`] scope.
pub fn use_form_state() -> Option<FormState> {
    use_context::<Option<FormCx>>()
        .flatten()
        .map(|c| c.state)
        .or_else(|| use_context::<Option<FormState>>().flatten())
}

/// Submits the nearest enclosing [`Form`], marking its [`FormState`] submitted
/// and triggering [`FormEvent::Submit`].
pub fn submit_form() {
    if let Some(state) = use_form_state() {
        state.submit();
    }
}

/// Imperative API exposed by [`Form`].
#[derive(Clone)]
pub struct FormApi {
    state: FormState,
}

#[methods]
impl FormApi {
    /// Marks the form submitted and emits [`FormEvent::Submit`].
    pub fn submit(&self) {
        self.state.submit();
    }
}

/// Props for [`Form`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormProps {
    /// Form fields and submit controls.
    pub children: Prop<Children>,
}

/// Events emitted by [`Form`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormEvent {
    /// Emitted when the form is submitted programmatically or via a submit action.
    Submit,
}

/// Metro form container providing [`FormState`] context to nested [`FormField`]s.
#[component(methods = FormApi)]
pub fn Form(props: FormProps, cx: Scope<FormEvent>) -> impl IntoElement {
    let state = use_context::<Option<FormState>>()
        .flatten()
        .unwrap_or_else(FormState::new);
    let last_submit = signal(state.submit_count.get_untracked());
    effect(move || {
        let count = state.submit_count.get();
        if count != last_submit.get_untracked() {
            last_submit.set(count);
            cx.emit(FormEvent::Submit);
        }
    });
    cx.methods(FormApi { state });
    provide_context(Some(FormCx { state }));
    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_4))
        .child(props.children)
}

/// Props for [`FormField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormFieldProps {
    /// Field name key used to resolve errors from an enclosing [`Form`].
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Explicit field validation error message.
    pub error: Prop<Option<SharedString>>,
    /// Marks this field invalid even without a visible error message.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Disables nested controls in this form field.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Nested [`FormItem`], [`FormLabel`], [`FormControl`], and [`FormMessage`].
    pub children: Prop<Children>,
}

/// Connects a named field to [`Form`] error state and propagates `error`,
/// `invalid`, and `disabled` to nested [`FormItem`], [`FormLabel`],
/// [`FormControl`], and [`FormMessage`].
#[component]
pub fn FormField(props: FormFieldProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let form_cx = use_context::<Option<FormCx>>().flatten();
    let set_disabled = current_fieldset_disabled();
    let name = computed(move || props.name.get());
    let error = computed(move || {
        props
            .error
            .get()
            .or_else(|| form_cx.and_then(|f| f.state.error(&name.get())))
    });
    let invalid = computed(move || props.invalid.get() || error.with(Option::is_some));
    let disabled = computed(move || props.disabled.get() || set_disabled);

    provide_context(Some(FormFieldCx {
        error,
        invalid,
        disabled,
    }));

    view().w_full().flex_col().child(props.children)
}

/// Props for [`FormItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormItemProps {
    /// Optional invalid override.
    pub invalid: Prop<Option<bool>>,
    /// Item children (`FormLabel`, `FormControl`, `FormDescription`, `FormMessage`).
    pub children: Prop<Children>,
}

/// Layout item inside [`FormField`] managing `invalid` state and switching
/// `accessibilityDescribedBy` between [`FormDescription`] and [`FormMessage`].
#[component]
pub fn FormItem(props: FormItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let field_cx = use_context::<Option<FormFieldCx>>().flatten();
    let invalid = computed(move || {
        props
            .invalid
            .get()
            .unwrap_or_else(|| field_cx.is_some_and(|f| f.invalid.get()))
    });
    let described_by = signal(None::<ElementTarget>);
    let description_target = signal(None::<ElementTarget>);
    let error_target = signal(None::<ElementTarget>);

    let item = FormItemCx {
        invalid,
        described_by,
        description_target,
        error_target,
    };
    provide_context(Some(item));

    view()
        .role(AccessibilityRole::Group)
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_1))
        .accessibility_state(move || AccessibilityState {
            invalid: invalid.get(),
            ..AccessibilityState::default()
        })
        .accessibility_described_by_target(move || described_by.get())
        .child(props.children)
}

/// Props for [`FormLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormLabelProps {
    /// Optional invalid color override.
    pub invalid: Prop<Option<bool>>,
    /// Optional target control reference focused when pressed.
    #[prop(default)]
    pub html_for: Prop<WpFieldRef>,
    /// Label text or inline children.
    pub children: Prop<Children>,
}

/// Label for a [`FormItem`] that turns `danger` red when the field is invalid.
#[component]
pub fn FormLabel(props: FormLabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let item_cx = use_context::<Option<FormItemCx>>().flatten();
    let field_cx = use_context::<Option<FormFieldCx>>().flatten();
    let field = current_field();
    let invalid = move || {
        props.invalid.get().unwrap_or_else(|| {
            item_cx
                .map(|i| i.invalid.get())
                .or_else(|| field_cx.map(|f| f.invalid.get()))
                .unwrap_or(false)
        })
    };
    let disabled = move || field_cx.is_some_and(|f| f.disabled.get());
    view()
        .disabled(disabled)
        .focusable(false)
        .role(AccessibilityRole::Text)
        .on_press(move || {
            if !untracked(disabled) {
                let target = props.html_for.get_untracked();
                if target != WpFieldRef::NONE {
                    target.focus();
                } else if let Some(f) = field {
                    f.activate();
                }
            }
        })
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_1))
        .font_family(tokens::font_body())
        .text_size(px(tokens::TYPE_BODY))
        .line_height(px(20.0))
        .text_color(move || {
            if disabled() {
                t.disabled()
            } else if invalid() {
                t.danger()
            } else {
                t.subtle()
            }
        })
        .select_none()
        .cursor(Cursor::Default)
        .child(props.children)
}

/// Props for [`FormControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormControlProps {
    /// Control element wrapped by this [`FormControl`].
    pub children: Prop<Children>,
}

/// Context bridge providing `invalid`, `disabled`, and `describedBy` from an
/// enclosing [`FormItem`] / [`FormField`] to any nested input, choice, or picker.
#[component]
pub fn FormControl(props: FormControlProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let item_cx = use_context::<Option<FormItemCx>>().flatten();
    let field_cx = use_context::<Option<FormFieldCx>>().flatten();
    let set_disabled = current_fieldset_disabled();

    let invalid = computed(move || {
        item_cx
            .map(|i| i.invalid.get())
            .or_else(|| field_cx.map(|f| f.invalid.get()))
            .unwrap_or(false)
    });
    let disabled = computed(move || field_cx.is_some_and(|f| f.disabled.get()) || set_disabled);
    let described_by = signal(None::<ElementTarget>);
    effect(move || {
        let next = item_cx.and_then(|i| i.described_by.get());
        described_by.set(next);
    });

    provide_context(Some(WpFieldState {
        invalid,
        disabled,
        described_by,
        control_node: signal(None),
        control_activate: stored(None),
    }));

    view().w_full().child(props.children)
}

/// Props for [`FormDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormDescriptionProps {
    /// Helper description children.
    pub children: Prop<Children>,
}

/// Helper text inside a [`FormItem`] registered as the control's description.
#[component]
pub fn FormDescription(props: FormDescriptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let item_cx = use_context::<Option<FormItemCx>>().flatten();
    let el_ref = element_ref();
    if let Some(item) = item_cx {
        item.description_target.set(Option::<ElementTarget>::from(el_ref));
        item.update_described_by();
        cleanup(move || {
            item.description_target.try_set(None);
            item.update_described_by();
        });
    }
    text("")
        .element_ref(&el_ref)
        .font_family(tokens::font_body())
        .text_size(px(tokens::TYPE_CAPTION))
        .line_height(px(16.0))
        .text_color(move || t.subtle())
        .child(props.children)
}

/// Props for [`FormMessage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormMessageProps {
    /// Optional explicit validation message children (falls back to enclosing [`FormField`] error).
    pub children: Prop<Children>,
}

/// Validation message (`danger` red, `role="alert"`) displaying explicit children
/// or the enclosing [`FormField`]'s error message.
#[component]
pub fn FormMessage(props: FormMessageProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let item_cx = use_context::<Option<FormItemCx>>().flatten();
    let field_cx = use_context::<Option<FormFieldCx>>().flatten();
    let el_ref = element_ref();

    let own = move || !props.children.with(|c| c.is_empty());
    let field_err = move || field_cx.and_then(|f| f.error.get());
    let has_content = move || own() || field_err().is_some();

    effect(move || {
        if let Some(item) = item_cx {
            if has_content() {
                item.error_target.set(Option::<ElementTarget>::from(el_ref));
            } else {
                item.error_target.set(None);
            }
            item.update_described_by();
        }
    });

    view()
        .element_ref(&el_ref)
        .style_when(move || !has_content(), |s| s.hidden())
        .role(AccessibilityRole::Alert)
        .accessibility_live_region(|| LiveRegion::Polite)
        .font_family(tokens::font_body())
        .text_size(px(tokens::TYPE_CAPTION))
        .line_height(px(16.0))
        .text_color(move || t.danger())
        .child(dynamic(move || {
            if own() {
                text("").child(props.children).into_element()
            } else if let Some(msg) = field_err() {
                text(msg).into_element()
            } else {
                view().into_element()
            }
        }))
}

// ===========================================================================
// InputGroup Context & Input / Textarea / PasswordBox
// ===========================================================================

/// Frame style variant for [`Input`] and [`Textarea`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum InputVariant {
    /// Standard Windows Phone `2px` bordered box with `input_idle` -> `input_bg` focus.
    #[default]
    Default,
    /// Unstyled inner text field leaving frame drawing to an enclosing [`InputGroup`].
    Unstyled,
    /// Borderless inner text field using `input_fg` ink inside a custom `wp_textbox_frame` container.
    Embedded,
}

/// Edge placement of an [`InputGroupAddon`] within an [`InputGroup`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum InputGroupAlign {
    /// Before the input in the same horizontal row.
    #[default]
    InlineStart,
    /// After the input in the same horizontal row.
    InlineEnd,
    /// Above the input as a block header row.
    BlockStart,
    /// Below the input as a block footer row.
    BlockEnd,
}

impl InputGroupAlign {
    fn is_block(self) -> bool {
        matches!(self, Self::BlockStart | Self::BlockEnd)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct InputGroupCx {
    size: Memo<ControlSize>,
    blocks: Signal<u32>,
    control: Signal<Option<ElementRef>>,
    focused: Signal<bool>,
    invalid: Signal<bool>,
    disabled: Signal<bool>,
    shown: Signal<bool>,
}

impl InputGroupCx {
    fn join(
        self,
        node: ElementRef,
        invalid: impl Fn() -> bool + 'static,
        disabled: impl Fn() -> bool + 'static,
    ) -> bool {
        if self.control.get_untracked().is_some() {
            return false;
        }
        self.control.set(Some(node));
        effect(move || {
            let v = invalid();
            if self.invalid.get_untracked() != v {
                self.invalid.set(v);
            }
        });
        effect(move || {
            let v = disabled();
            if self.disabled.get_untracked() != v {
                self.disabled.set(v);
            }
        });
        cleanup(move || {
            if untracked(|| self.control.try_get()) == Some(Some(node)) {
                self.control.try_set(None);
                self.focused.try_set(false);
                self.invalid.try_set(false);
                self.disabled.try_set(false);
            }
        });
        true
    }
}

/// Imperative methods exposed on [`Input`], [`Textarea`], [`PasswordBox`],
/// [`InputGroupInput`], and [`InputGroupTextarea`] refs.
pub struct InputApi {
    field: ElementRef,
    disabled: Memo<bool>,
}

#[methods]
impl InputApi {
    /// Gives keyboard focus to the text field (no-op when disabled).
    pub fn focus(&self) {
        if !self.disabled.get_untracked() {
            self.field.focus();
        }
    }

    /// Removes keyboard focus from the text field.
    pub fn blur(&self) {
        self.field.blur();
    }

    /// Selects UTF-16 code units in `start..end`.
    pub fn set_selection(&self, start: u32, end: u32) {
        self.field.set_selection(start, end);
    }

    /// Inserts `text` over the current selection.
    pub fn insert_text(&self, text: String) {
        self.field.insert_text(text);
    }
}

/// Props for [`Input`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputProps {
    /// Controlled text value. When omitted, internal state starts from `defaultValue`.
    pub value: Prop<Option<SharedString>>,
    /// Initial value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder text shown when empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Size tier (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<ControlSize>,
    /// Visual frame variant (`default` or `unstyled`).
    #[prop(default)]
    pub variant: Prop<InputVariant>,
    /// Disables editing and focus.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Allows focus and selection without editing.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Draws the `3px` red WP validation error bar and invalid border.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Masks entered characters for password entry.
    #[prop(default)]
    pub masked: Prop<bool>,
    /// Software keyboard layout hint.
    #[prop(default)]
    pub keyboard_type: Prop<KeyboardType>,
    /// Return key label hint.
    #[prop(default)]
    pub return_key_type: Prop<ReturnKeyType>,
    /// Behavior when Return is pressed (`blurAndSubmit`, `submit`, `newline`).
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
    /// Software keyboard visual appearance (defaults to matching the active WP theme).
    #[prop(default)]
    pub keyboard_appearance: Prop<KeyboardAppearance>,
    /// Maximum allowed character count.
    pub max_length: Prop<Option<u32>>,
    /// Focuses the field when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Selects all text on focus.
    #[prop(default)]
    pub select_text_on_focus: Prop<bool>,
    /// Shows a clear `X` button when non-empty.
    #[prop(default)]
    pub cleanable: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Input`] and [`PasswordBox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputEvent {
    /// Fired on every text edit with the updated text.
    #[args(value)]
    Change(SharedString),
    /// Fired when Return submits the field.
    #[args(value)]
    Submit(SharedString),
    /// Fired when the field receives focus.
    Focus,
    /// Fired when the field loses focus.
    Blur,
    /// Fired when [`PasswordBox`] plaintext visibility changes.
    #[args(revealed)]
    RevealedChange(bool),
}

/// Windows Phone single-line `TextBox`: `input_idle` -> `input_bg` on focus,
/// `2px` `control_border`, and `3px` red error bar when invalid.
#[component(methods = InputApi)]
pub fn Input(props: InputProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let group = use_context::<Option<InputGroupCx>>().flatten();
    let field_cx = current_field();
    let field_ref = element_ref();

    let size = move || group.map_or_else(|| props.size.get(), |g| g.size.get());
    let disabled = computed(move || {
        props.disabled.get()
            || field_cx.is_some_and(|f| f.disabled.get())
            || current_fieldset_disabled()
    });
    let invalid = computed(move || props.invalid.get() || field_cx.is_some_and(|f| f.invalid.get()));
    let main_in_group = group.is_some_and(|g| g.join(field_ref, move || invalid.get(), move || disabled.get()));

    if let Some(f) = field_cx {
        f.register_focus(field_ref);
    }

    cx.methods(InputApi {
        field: field_ref,
        disabled,
    });

    let controlled = props.value.get_untracked().is_some();
    let own = signal(props.default_value.get_untracked());
    let current_text = computed(move || {
        if controlled {
            props.value.get().unwrap_or_default()
        } else {
            own.get()
        }
    });
    let focused = signal(false);
    let masked = move || props.masked.get() && !(main_in_group && group.is_some_and(|g| g.shown.get()));
    let label = spoken_label(props.accessibility_label);

    let el = host_input()
        .element_ref(&field_ref)
        .when(controlled, |el| {
            el.value(move || props.value.get().unwrap_or_default().to_string())
        })
        .when(!controlled && props.cleanable.get_untracked(), |el| {
            el.value(move || own.get().to_string())
        })
        .when(!controlled && !props.cleanable.get_untracked(), |el| {
            el.default_value(move || props.default_value.get().to_string())
        })
        .placeholder(move || {
            props
                .placeholder
                .get()
                .map(|s| s.to_string())
                .unwrap_or_default()
        })
        .masked(masked)
        .keyboard_type(props.keyboard_type)
        .return_key_type(props.return_key_type)
        .submit_behavior(props.submit_behavior)
        .auto_fill(move || props.auto_fill.get().0)
        .auto_capitalize(props.auto_capitalize)
        .auto_correct(props.auto_correct)
        .keyboard_appearance(move || {
            resolve_keyboard_appearance(t, props.keyboard_appearance.get())
        })
        .when(props.max_length.get_untracked().is_some(), |el| {
            el.max_length(move || props.max_length.get().unwrap_or(u32::MAX))
        })
        .auto_focus(move || props.auto_focus.get() && !disabled.get())
        .select_text_on_focus(props.select_text_on_focus)
        .readonly(move || props.readonly.get() || disabled.get())
        .disabled(move || disabled.get())
        .optional_label(label)
        .accessibility_state(move || AccessibilityState {
            invalid: invalid.get(),
            ..AccessibilityState::default()
        })
        .accessibility_described_by_target(move || field_cx.and_then(|f| f.described_by.get()))
        .on_change(move |txt: &str| {
            let shared = SharedString::from(txt.to_owned());
            if !controlled {
                own.set(shared.clone());
            }
            cx.emit(InputEvent::Change(shared));
        })
        .on_submit(move |txt: &str| {
            cx.emit(InputEvent::Submit(SharedString::from(txt.to_owned())));
            if let Some(form) = use_form_state() {
                form.submit();
            }
        })
        .on_focus(move || {
            focused.set(true);
            if main_in_group && let Some(g) = group {
                g.focused.set(true);
            }
            cx.emit(InputEvent::Focus);
        })
        .on_blur(move || {
            focused.set(false);
            if main_in_group && let Some(g) = group {
                g.focused.set(false);
            }
            cx.emit(InputEvent::Blur);
        })
        .min_w(px(0.0))
        .font_family(tokens::font_body())
        .text_size(move || px(input_font_size(size())))
        .caret_color(move || resolve_color(t, t.accent()))
        .selection_color(move || resolve_color(t, t.accent().opacity(0.32)))
        .placeholder_color(move || resolve_color(t, t.input_fg().opacity(0.55)));

    if let Some(g) = group {
        return el
            .style_when(move || g.blocks.get() == 0, |s| s.flex_1())
            .w_full()
            .h(move || px(input_height(size()) - tokens::BORDER * 2.0))
            .px(move || px(input_padding_x(size())))
            .bg(AdaptiveColor::TRANSPARENT)
            .text_color(move || {
                if disabled.get() {
                    t.disabled()
                } else {
                    t.input_fg()
                }
            })
            .into_element();
    }

    let variant = props.variant.get_untracked();
    if variant == InputVariant::Embedded {
        return el
            .w_full()
            .h(move || px(input_height(size()) - tokens::BORDER * 2.0))
            .bg(AdaptiveColor::TRANSPARENT)
            .text_color(move || {
                if disabled.get() {
                    t.disabled()
                } else {
                    t.input_fg()
                }
            })
            .into_element();
    }

    if variant == InputVariant::Unstyled {
        return el
            .w_full()
            .h(move || px(input_height(size())))
            .bg(AdaptiveColor::TRANSPARENT)
            .text_color(move || t.foreground())
            .into_element();
    }

    if props.cleanable.get_untracked() {
        let show_clear =
            move || !current_text.get().is_empty() && !disabled.get() && !props.readonly.get();
        let frame = wp_textbox_frame(
            view()
                .flex_row()
                .items_center()
                .w_full()
                .min_w(px(0.0))
                .h(move || px(input_height(size()))),
            t,
            move || focused.get(),
            move || invalid.get(),
            move || disabled.get(),
        );
        return frame
            .child(
                el.flex_1()
                    .h_full()
                    .ps(move || px(input_padding_x(size())))
                    .bg(AdaptiveColor::TRANSPARENT)
                    .text_color(move || {
                        if disabled.get() {
                            t.disabled()
                        } else {
                            t.input_fg()
                        }
                    }),
            )
            .child(
                view()
                    .role(AccessibilityRole::Button)
                    .label(move || crate::wp_text("clear"))
                    .focusable(false)
                    .flex_shrink_0()
                    .w(px(32.0))
                    .h_full()
                    .hit_slop(touch_hit_slop(32.0, 40.0))
                    .items_center()
                    .justify_center()
                    .style_when(move || !show_clear(), |s| s.hidden())
                    .on_press(move || {
                        if !controlled {
                            own.set(SharedString::default());
                        }
                        cx.emit(InputEvent::Change(SharedString::default()));
                    })
                    .child(
                        icon(IconName::Close)
                            .size(px(14.0))
                            .text_color(move || t.input_fg()),
                    ),
            )
            .into_element();
    }

    wp_textbox_frame(
        el.w_full()
            .h(move || px(input_height(size())))
            .px(move || px(input_padding_x(size()))),
        t,
        move || focused.get(),
        move || invalid.get(),
        move || disabled.get(),
    )
    .into_element()
}

crate::wp_sizable!(InputElement);

// ===========================================================================
// Textarea
// ===========================================================================

/// Props for [`Textarea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextareaProps {
    /// Controlled text value. When omitted, internal state starts from `defaultValue`.
    pub value: Prop<Option<SharedString>>,
    /// Initial value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder text shown when empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Minimum visible line rows (default `4`).
    #[prop(default = 4)]
    pub rows: Prop<u32>,
    /// Size tier (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<ControlSize>,
    /// Visual frame variant (`default` or `unstyled`).
    #[prop(default)]
    pub variant: Prop<InputVariant>,
    /// Disables editing and focus.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Allows focus and selection without editing.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Draws the `3px` red WP validation error bar.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Software keyboard layout hint.
    #[prop(default)]
    pub keyboard_type: Prop<KeyboardType>,
    /// Return key label hint.
    #[prop(default)]
    pub return_key_type: Prop<ReturnKeyType>,
    /// Return key behavior (`newline` by default).
    #[prop(default = SubmitBehavior::Newline)]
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
    /// Software keyboard visual appearance (defaults to matching the active WP theme).
    #[prop(default)]
    pub keyboard_appearance: Prop<KeyboardAppearance>,
    /// Maximum allowed character count.
    pub max_length: Prop<Option<u32>>,
    /// Focuses the field when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Selects all text on focus.
    #[prop(default)]
    pub select_text_on_focus: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Textarea`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextareaEvent {
    /// Fired on every text edit with the updated text.
    #[args(value)]
    Change(SharedString),
    /// Fired when Return submits the field.
    #[args(value)]
    Submit(SharedString),
    /// Fired when the textarea receives focus.
    Focus,
    /// Fired when the textarea loses focus.
    Blur,
}

/// Multi-line Windows Phone text box with `input_idle` -> `input_bg` focus
/// transition, `2px` border, and `3px` red error bar when invalid.
#[component(methods = InputApi)]
pub fn Textarea(props: TextareaProps, cx: Scope<TextareaEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let group = use_context::<Option<InputGroupCx>>().flatten();
    let field_cx = current_field();
    let field_ref = element_ref();

    let size = move || group.map_or_else(|| props.size.get(), |g| g.size.get());
    let disabled = computed(move || {
        props.disabled.get()
            || field_cx.is_some_and(|f| f.disabled.get())
            || current_fieldset_disabled()
    });
    let invalid = computed(move || props.invalid.get() || field_cx.is_some_and(|f| f.invalid.get()));
    let main_in_group = group.is_some_and(|g| g.join(field_ref, move || invalid.get(), move || disabled.get()));

    if let Some(f) = field_cx {
        f.register_focus(field_ref);
    }

    cx.methods(InputApi {
        field: field_ref,
        disabled,
    });

    let controlled = props.value.get_untracked().is_some();
    let own = signal(props.default_value.get_untracked());
    let focused = signal(false);
    let label = spoken_label(props.accessibility_label);

    let el = host_input()
        .multiline(true)
        .element_ref(&field_ref)
        .when(controlled, |el| {
            el.value(move || props.value.get().unwrap_or_default().to_string())
        })
        .when(!controlled, |el| {
            el.default_value(move || props.default_value.get().to_string())
        })
        .placeholder(move || {
            props
                .placeholder
                .get()
                .map(|s| s.to_string())
                .unwrap_or_default()
        })
        .keyboard_type(props.keyboard_type)
        .return_key_type(props.return_key_type)
        .submit_behavior(props.submit_behavior)
        .auto_fill(move || props.auto_fill.get().0)
        .auto_capitalize(props.auto_capitalize)
        .auto_correct(props.auto_correct)
        .keyboard_appearance(move || {
            resolve_keyboard_appearance(t, props.keyboard_appearance.get())
        })
        .when(props.max_length.get_untracked().is_some(), |el| {
            el.max_length(move || props.max_length.get().unwrap_or(u32::MAX))
        })
        .auto_focus(move || props.auto_focus.get() && !disabled.get())
        .select_text_on_focus(props.select_text_on_focus)
        .readonly(move || props.readonly.get() || disabled.get())
        .disabled(move || disabled.get())
        .optional_label(label)
        .accessibility_state(move || AccessibilityState {
            invalid: invalid.get(),
            ..AccessibilityState::default()
        })
        .accessibility_described_by_target(move || field_cx.and_then(|f| f.described_by.get()))
        .on_change(move |txt: &str| {
            let shared = SharedString::from(txt.to_owned());
            if !controlled {
                own.set(shared.clone());
            }
            cx.emit(TextareaEvent::Change(shared));
        })
        .on_submit(move |txt: &str| {
            cx.emit(TextareaEvent::Submit(SharedString::from(txt.to_owned())));
        })
        .on_focus(move || {
            focused.set(true);
            if main_in_group && let Some(g) = group {
                g.focused.set(true);
            }
            cx.emit(TextareaEvent::Focus);
        })
        .on_blur(move || {
            focused.set(false);
            if main_in_group && let Some(g) = group {
                g.focused.set(false);
            }
            cx.emit(TextareaEvent::Blur);
        })
        .w_full()
        .min_w(px(0.0))
        .min_h(move || px(16.0 + 20.0 * props.rows.get().max(1) as f32))
        .py(px(tokens::SPACE_2))
        .px(move || px(input_padding_x(size())))
        .font_family(tokens::font_body())
        .text_size(move || px(input_font_size(size())))
        .line_height(px(20.0))
        .caret_color(move || resolve_color(t, t.accent()))
        .selection_color(move || resolve_color(t, t.accent().opacity(0.32)))
        .placeholder_color(move || resolve_color(t, t.input_fg().opacity(0.55)));

    let variant = props.variant.get_untracked();
    if group.is_some() || matches!(variant, InputVariant::Unstyled | InputVariant::Embedded) {
        return el
            .bg(AdaptiveColor::TRANSPARENT)
            .text_color(move || {
                if disabled.get() {
                    t.disabled()
                } else if group.is_some() || variant == InputVariant::Embedded {
                    t.input_fg()
                } else {
                    t.foreground()
                }
            })
            .into_element();
    }

    wp_textbox_frame(
        el,
        t,
        move || focused.get(),
        move || invalid.get(),
        move || disabled.get(),
    )
    .into_element()
}

crate::wp_sizable!(TextareaElement);

// ===========================================================================
// PasswordBox
// ===========================================================================

/// How the [`PasswordBox`] reveal eye button behaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum PasswordRevealMode {
    /// Toggles visibility on press (accessible click/Enter/Space).
    #[default]
    Toggle,
    /// Authentic Windows Phone hold-to-reveal while pressed, hiding again on release.
    Hold,
}

/// Props for [`PasswordBox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PasswordBoxProps {
    /// Controlled password text value.
    pub value: Prop<Option<SharedString>>,
    /// Initial password value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder text shown when empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Size tier (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<ControlSize>,
    /// Disables editing and reveal button.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Allows selection without editing.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Draws the `3px` red WP validation error bar.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Reveal eye interaction mode (`toggle` or `hold`).
    #[prop(default)]
    pub reveal_mode: Prop<PasswordRevealMode>,
    /// Optional controlled visibility of the plaintext password.
    pub revealed: Prop<Option<bool>>,
    /// Initial plaintext visibility when `revealed` is uncontrolled.
    #[prop(default)]
    pub default_revealed: Prop<bool>,
    /// Software keyboard layout hint.
    #[prop(default)]
    pub keyboard_type: Prop<KeyboardType>,
    /// Return key label hint.
    #[prop(default)]
    pub return_key_type: Prop<ReturnKeyType>,
    /// Behavior when Return is pressed (`blurAndSubmit`, `submit`, `newline`).
    #[prop(default = SubmitBehavior::BlurAndSubmit)]
    pub submit_behavior: Prop<SubmitBehavior>,
    /// Automatic capitalization mode (defaults to `none` for passwords).
    #[prop(default = AutoCapitalize::None)]
    pub auto_capitalize: Prop<AutoCapitalize>,
    /// Enables or disables autocorrection (defaults to `false` for passwords).
    #[prop(default = false)]
    pub auto_correct: Prop<bool>,
    /// Software keyboard visual appearance (defaults to matching the active WP theme).
    #[prop(default)]
    pub keyboard_appearance: Prop<KeyboardAppearance>,
    /// Maximum allowed character count.
    pub max_length: Prop<Option<u32>>,
    /// Focuses the password field when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Selects all text on focus.
    #[prop(default)]
    pub select_text_on_focus: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Authentic Windows Phone `PasswordBox` with masked entry and eye reveal
/// button (`IconName::Eye` / `IconName::EyeOff`).
#[component(methods = InputApi)]
pub fn PasswordBox(props: PasswordBoxProps, cx: Scope<InputEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let field_ref = element_ref();
    let disabled = computed(move || {
        props.disabled.get()
            || field_cx.is_some_and(|f| f.disabled.get())
            || current_fieldset_disabled()
    });
    let invalid = computed(move || props.invalid.get() || field_cx.is_some_and(|f| f.invalid.get()));

    if let Some(f) = field_cx {
        f.register_focus(field_ref);
    }

    cx.methods(InputApi {
        field: field_ref,
        disabled,
    });

    let controlled = props.value.get_untracked().is_some();
    let own = signal(props.default_value.get_untracked());
    let focused = signal(false);
    let own_revealed = signal(props.default_revealed.get_untracked());
    let is_revealed = move || props.revealed.get().unwrap_or_else(|| own_revealed.get());
    let set_revealed = move |next: bool| {
        let cur = props
            .revealed
            .get_untracked()
            .unwrap_or_else(|| own_revealed.get_untracked());
        if props.revealed.get_untracked().is_none() {
            own_revealed.set(next);
        }
        if cur != next {
            cx.emit(InputEvent::RevealedChange(next));
        }
    };
    let label = spoken_label(props.accessibility_label);

    let el = host_input()
        .element_ref(&field_ref)
        .when(controlled, |el| {
            el.value(move || props.value.get().unwrap_or_default().to_string())
        })
        .when(!controlled, |el| {
            el.default_value(move || props.default_value.get().to_string())
        })
        .placeholder(move || {
            props
                .placeholder
                .get()
                .map(|s| s.to_string())
                .unwrap_or_default()
        })
        .masked(move || !is_revealed())
        .keyboard_type(props.keyboard_type)
        .return_key_type(props.return_key_type)
        .submit_behavior(props.submit_behavior)
        .auto_fill(AutoFill::Password)
        .auto_capitalize(props.auto_capitalize)
        .auto_correct(props.auto_correct)
        .keyboard_appearance(move || {
            resolve_keyboard_appearance(t, props.keyboard_appearance.get())
        })
        .when(props.max_length.get_untracked().is_some(), |el| {
            el.max_length(move || props.max_length.get().unwrap_or(u32::MAX))
        })
        .auto_focus(move || props.auto_focus.get() && !disabled.get())
        .select_text_on_focus(props.select_text_on_focus)
        .readonly(move || props.readonly.get() || disabled.get())
        .disabled(move || disabled.get())
        .optional_label(label)
        .accessibility_state(move || AccessibilityState {
            invalid: invalid.get(),
            ..AccessibilityState::default()
        })
        .accessibility_described_by_target(move || field_cx.and_then(|f| f.described_by.get()))
        .on_change(move |txt: &str| {
            let shared = SharedString::from(txt.to_owned());
            if !controlled {
                own.set(shared.clone());
            }
            cx.emit(InputEvent::Change(shared));
        })
        .on_submit(move |txt: &str| {
            cx.emit(InputEvent::Submit(SharedString::from(txt.to_owned())));
            if let Some(form) = use_form_state() {
                form.submit();
            }
        })
        .on_focus(move || {
            focused.set(true);
            cx.emit(InputEvent::Focus);
        })
        .on_blur(move || {
            focused.set(false);
            if props.reveal_mode.get_untracked() == PasswordRevealMode::Hold {
                set_revealed(false);
            }
            cx.emit(InputEvent::Blur);
        })
        .flex_1()
        .h_full()
        .min_w(px(0.0))
        .ps(move || px(input_padding_x(props.size.get())))
        .bg(AdaptiveColor::TRANSPARENT)
        .font_family(tokens::font_body())
        .text_size(move || px(input_font_size(props.size.get())))
        .caret_color(move || resolve_color(t, t.accent()))
        .selection_color(move || resolve_color(t, t.accent().opacity(0.32)))
        .text_color(move || {
            if disabled.get() {
                t.disabled()
            } else {
                t.input_fg()
            }
        })
        .placeholder_color(move || resolve_color(t, t.input_fg().opacity(0.55)));

    let eye_btn = view()
        .role(AccessibilityRole::Button)
        .label(move || {
            if is_revealed() {
                SharedString::from("Hide password")
            } else {
                SharedString::from("Show password")
            }
        })
        .disabled(move || disabled.get())
        .flex_shrink_0()
        .w(px(40.0))
        .h_full()
        .hit_slop(touch_hit_slop(40.0, 40.0))
        .items_center()
        .justify_center()
        .cursor(Cursor::Pointer)
        .on_press_down(move |_: &PressEvent| {
            if !disabled.get_untracked() && props.reveal_mode.get_untracked() == PasswordRevealMode::Hold {
                set_revealed(true);
            }
        })
        .on_press_up(move |_: &PressEvent| {
            if props.reveal_mode.get_untracked() == PasswordRevealMode::Hold {
                set_revealed(false);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            if props.reveal_mode.get_untracked() == PasswordRevealMode::Hold {
                set_revealed(false);
            }
        })
        .on_press(move || {
            if !disabled.get_untracked() && props.reveal_mode.get_untracked() == PasswordRevealMode::Toggle {
                let cur = props
                    .revealed
                    .get_untracked()
                    .unwrap_or_else(|| own_revealed.get_untracked());
                set_revealed(!cur);
            }
        })
        .child(
            icon(IconName::Eye)
                .size(px(18.0))
                .text_color(move || t.input_fg())
                .style_when(is_revealed, |s| s.hidden()),
        )
        .child(
            icon(IconName::EyeOff)
                .size(px(18.0))
                .text_color(move || t.input_fg())
                .style_when(move || !is_revealed(), |s| s.hidden()),
        );

    wp_textbox_frame(
        view()
            .flex_row()
            .items_center()
            .w_full()
            .min_w(px(0.0))
            .h(move || px(input_height(props.size.get()))),
        t,
        move || focused.get(),
        move || invalid.get(),
        move || disabled.get(),
    )
    .child(el)
    .child(eye_btn)
}

crate::wp_sizable!(PasswordBoxElement);

// ===========================================================================
// InputGroup Family
// ===========================================================================

/// Props for [`InputGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupProps {
    /// Size tier applied to all addons, buttons, and inputs inside the group.
    #[prop(default)]
    pub size: Prop<ControlSize>,
    /// Children (`InputGroupAddon`, `InputGroupInput`, `InputGroupTextarea`, `Input`, ...).
    pub children: Prop<Children>,
}

/// Sharp `0px` Windows Phone composite input frame grouping addons, buttons,
/// text labels, and a primary [`Input`] / [`Textarea`].
#[component]
pub fn InputGroup(props: InputGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let cx_group = InputGroupCx {
        size: computed(move || props.size.get()),
        blocks: signal(0),
        control: signal(None),
        focused: signal(false),
        invalid: signal(false),
        disabled: signal(false),
        shown: signal(false),
    };
    provide_context(Some(cx_group));
    let column = move || cx_group.blocks.get() > 0;

    wp_textbox_frame(
        view()
            .w_full()
            .min_w(px(0.0))
            .min_h(move || px(input_height(cx_group.size.get())))
            .flex_row()
            .items_center()
            .style_when(column, |s| s.flex_col().items_stretch()),
        t,
        move || cx_group.focused.get(),
        move || cx_group.invalid.get(),
        move || cx_group.disabled.get(),
    )
    .child(props.children)
}

crate::wp_sizable!(InputGroupElement);

/// Props for [`InputGroupAddon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupAddonProps {
    /// Edge alignment inside the [`InputGroup`].
    #[prop(default)]
    pub align: Prop<InputGroupAlign>,
    /// Addon content (`InputGroupText`, `InputGroupButton`, `Icon`, ...).
    pub children: Prop<Children>,
}

/// Addon slot attached to an edge of an [`InputGroup`].
#[component]
pub fn InputGroupAddon(props: InputGroupAddonProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let group = use_context::<Option<InputGroupCx>>().flatten();
    let align = props.align.get_untracked();
    if align.is_block()
        && let Some(g) = group
    {
        g.blocks.update(|n| *n += 1);
        cleanup(move || {
            if let Some(n) = untracked(|| g.blocks.try_get()) {
                g.blocks.try_set(n.saturating_sub(1));
            }
        });
    }
    view()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .gap(px(tokens::SPACE_1))
        .px(px(tokens::SPACE_2))
        .style_when(move || align.is_block(), |s| s.w_full().py(px(tokens::SPACE_1)))
        .text_color(move || t.input_fg())
        .on_press(move || {
            if let Some(g) = group
                && !g.disabled.get_untracked()
                && let Some(ctrl) = g.control.get_untracked()
            {
                ctrl.focus();
            }
        })
        .child(props.children)
}

/// Props for [`InputGroupButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupButtonProps {
    /// Button visual variant (`ghost` by default).
    #[prop(default = ButtonVariant::Ghost)]
    pub variant: Prop<ButtonVariant>,
    /// Optional Windows Phone icon shown inside the button.
    pub icon: Prop<Option<IconName>>,
    /// Disables presses on this button.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible label for icon-only buttons.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Button label or children.
    pub children: Prop<Children>,
}

/// Events emitted by [`InputGroupButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputGroupButtonEvent {
    /// Fired when the addon button is pressed.
    Press,
}

/// Sharp Metro action button inside an [`InputGroupAddon`].
#[component]
pub fn InputGroupButton(
    props: InputGroupButtonProps,
    cx: Scope<InputGroupButtonEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let group = use_context::<Option<InputGroupCx>>().flatten();
    let disabled = move || props.disabled.get() || group.is_some_and(|g| g.disabled.get());
    let variant = move || props.variant.get();

    motion::transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .disabled(disabled)
            .optional_label(props.accessibility_label)
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(tokens::SPACE_1))
            .h(px(28.0))
            .min_w(px(28.0))
            .hit_slop(touch_hit_slop(28.0, 28.0))
            .px(px(tokens::SPACE_2))
            .rounded(px(tokens::RADIUS))
            .cursor(Cursor::Pointer)
            .bg(move || match variant() {
                ButtonVariant::Primary => t.accent(),
                ButtonVariant::Danger => t.danger(),
                ButtonVariant::Secondary => t.surface(),
                _ => AdaptiveColor::TRANSPARENT,
            })
            .text_color(move || match variant() {
                ButtonVariant::Primary | ButtonVariant::Danger => t.on_accent(),
                ButtonVariant::Secondary => t.foreground(),
                _ => t.input_fg(),
            })
            .text_size(px(13.0))
            .hover(move |s| {
                s.bg(move || {
                    if disabled() {
                        AdaptiveColor::TRANSPARENT
                    } else if variant() == ButtonVariant::Primary {
                        t.accent_dark()
                    } else {
                        t.accent()
                    }
                })
                .text_color(move || if disabled() { t.disabled() } else { t.on_accent() })
            })
            .on_press(move || {
                if !untracked(disabled) {
                    cx.emit(InputGroupButtonEvent::Press);
                }
            }),
    )
    .child(dynamic(move || {
        props
            .icon
            .get()
            .map(|name| icon(name).size(px(16.0)).into_element())
    }))
    .child(props.children)
}

/// Props for [`InputGroupText`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupTextProps {
    /// Static text, prefix, or unit label inside an [`InputGroupAddon`].
    pub children: Prop<Children>,
}

/// Subtle text/unit span inside an [`InputGroupAddon`].
#[component]
pub fn InputGroupText(props: InputGroupTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .flex_row()
        .items_center()
        .font_family(tokens::font_body())
        .text_size(px(tokens::TYPE_BODY))
        .text_color(move || t.input_fg().opacity(0.55))
        .child(props.children)
}

/// Props for [`InputGroupInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupInputProps {
    /// Controlled text value.
    pub value: Prop<Option<SharedString>>,
    /// Initial value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder text shown when empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Disables editing and focus.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Allows selection without editing.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Marks the enclosing [`InputGroup`] invalid.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Masks characters for password entry.
    #[prop(default)]
    pub masked: Prop<bool>,
    /// Software keyboard layout hint.
    #[prop(default)]
    pub keyboard_type: Prop<KeyboardType>,
    /// Return key label hint.
    #[prop(default)]
    pub return_key_type: Prop<ReturnKeyType>,
    /// Behavior when Return is pressed (`blurAndSubmit`, `submit`, `newline`).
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
    /// Software keyboard visual appearance (defaults to matching the active WP theme).
    #[prop(default)]
    pub keyboard_appearance: Prop<KeyboardAppearance>,
    /// Maximum allowed character count.
    pub max_length: Prop<Option<u32>>,
    /// Focuses the field when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Selects all text on focus.
    #[prop(default)]
    pub select_text_on_focus: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Primary single-line [`Input`] tailored for placement inside an [`InputGroup`].
#[component]
pub fn InputGroupInput(props: InputGroupInputProps, cx: Scope<InputEvent>) -> impl IntoElement {
    input()
        .value(props.value)
        .default_value(props.default_value)
        .placeholder(props.placeholder)
        .disabled(props.disabled)
        .readonly(props.readonly)
        .invalid(props.invalid)
        .masked(props.masked)
        .keyboard_type(props.keyboard_type)
        .return_key_type(props.return_key_type)
        .submit_behavior(props.submit_behavior)
        .auto_fill(props.auto_fill)
        .auto_capitalize(props.auto_capitalize)
        .auto_correct(props.auto_correct)
        .keyboard_appearance(props.keyboard_appearance)
        .max_length(props.max_length)
        .auto_focus(props.auto_focus)
        .select_text_on_focus(props.select_text_on_focus)
        .accessibility_label(props.accessibility_label)
        .on_change(move |v: &SharedString| cx.emit(InputEvent::Change(v.clone())))
        .on_submit(move |v: &SharedString| cx.emit(InputEvent::Submit(v.clone())))
        .on_focus(move || cx.emit(InputEvent::Focus))
        .on_blur(move || cx.emit(InputEvent::Blur))
}

/// Props for [`InputGroupTextarea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupTextareaProps {
    /// Controlled text value.
    pub value: Prop<Option<SharedString>>,
    /// Initial value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder text shown when empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Minimum visible line rows.
    #[prop(default = 3)]
    pub rows: Prop<u32>,
    /// Disables editing and focus.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Allows selection without editing.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Marks the enclosing [`InputGroup`] invalid.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Software keyboard layout hint.
    #[prop(default)]
    pub keyboard_type: Prop<KeyboardType>,
    /// Return key label hint.
    #[prop(default)]
    pub return_key_type: Prop<ReturnKeyType>,
    /// Return key behavior (`newline` by default).
    #[prop(default = SubmitBehavior::Newline)]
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
    /// Software keyboard visual appearance (defaults to matching the active WP theme).
    #[prop(default)]
    pub keyboard_appearance: Prop<KeyboardAppearance>,
    /// Maximum allowed character count.
    pub max_length: Prop<Option<u32>>,
    /// Focuses the field when mounted.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Selects all text on focus.
    #[prop(default)]
    pub select_text_on_focus: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Multi-line [`Textarea`] tailored for placement inside an [`InputGroup`].
#[component]
pub fn InputGroupTextarea(
    props: InputGroupTextareaProps,
    cx: Scope<TextareaEvent>,
) -> impl IntoElement {
    textarea()
        .value(props.value)
        .default_value(props.default_value)
        .placeholder(props.placeholder)
        .rows(props.rows)
        .disabled(props.disabled)
        .readonly(props.readonly)
        .invalid(props.invalid)
        .keyboard_type(props.keyboard_type)
        .return_key_type(props.return_key_type)
        .submit_behavior(props.submit_behavior)
        .auto_fill(props.auto_fill)
        .auto_capitalize(props.auto_capitalize)
        .auto_correct(props.auto_correct)
        .keyboard_appearance(props.keyboard_appearance)
        .max_length(props.max_length)
        .auto_focus(props.auto_focus)
        .select_text_on_focus(props.select_text_on_focus)
        .accessibility_label(props.accessibility_label)
        .on_change(move |v: &SharedString| cx.emit(TextareaEvent::Change(v.clone())))
        .on_submit(move |v: &SharedString| cx.emit(TextareaEvent::Submit(v.clone())))
        .on_focus(move || cx.emit(TextareaEvent::Focus))
        .on_blur(move || cx.emit(TextareaEvent::Blur))
}

/// Props for [`InputGroupPasswordToggle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupPasswordToggleProps {
    /// Optional controlled visibility of the group's masked input.
    pub shown: Prop<Option<bool>>,
    /// Disables toggling.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible label for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`InputGroupPasswordToggle`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputGroupPasswordToggleEvent {
    /// Fired when the user toggles password visibility.
    #[args(shown)]
    Change(bool),
}

/// Eye toggle button inside an [`InputGroupAddon`] controlling an adjacent
/// masked [`Input`] or [`InputGroupInput`].
#[component]
pub fn InputGroupPasswordToggle(
    props: InputGroupPasswordToggleProps,
    cx: Scope<InputGroupPasswordToggleEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let group = use_context::<Option<InputGroupCx>>().flatten();
    let disabled = move || props.disabled.get() || group.is_some_and(|g| g.disabled.get());
    let own = signal(false);
    let shown = move || props.shown.get().unwrap_or_else(|| own.get());

    if let Some(g) = group {
        effect(move || {
            g.shown.set(shown());
        });
        cleanup(move || {
            g.shown.try_set(false);
        });
    }

    view()
        .role(AccessibilityRole::Button)
        .disabled(disabled)
        .label(move || {
            props.accessibility_label.get().unwrap_or_else(|| {
                if shown() {
                    SharedString::from("Hide password")
                } else {
                    SharedString::from("Show password")
                }
            })
        })
        .w(px(28.0))
        .h(px(28.0))
        .hit_slop(touch_hit_slop(28.0, 28.0))
        .items_center()
        .justify_center()
        .cursor(Cursor::Pointer)
        .on_press(move || {
            if !untracked(disabled) {
                let next = !untracked(shown);
                if props.shown.get_untracked().is_none() {
                    own.set(next);
                }
                cx.emit(InputGroupPasswordToggleEvent::Change(next));
            }
        })
        .child(
            icon(IconName::Eye)
                .size(px(16.0))
                .text_color(move || t.input_fg())
                .style_when(shown, |s| s.hidden()),
        )
        .child(
            icon(IconName::EyeOff)
                .size(px(16.0))
                .text_color(move || t.input_fg())
                .style_when(move || !shown(), |s| s.hidden()),
        )
}

// ===========================================================================
// NumberInput
// ===========================================================================

/// Props for [`NumberInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberInputProps {
    /// Controlled numeric value (`null` when empty).
    pub value: Prop<Option<f64>>,
    /// Initial numeric value when uncontrolled.
    pub default_value: Prop<Option<f64>>,
    /// Minimum allowed value.
    pub min: Prop<Option<f64>>,
    /// Maximum allowed value.
    pub max: Prop<Option<f64>>,
    /// Step increment/decrement amount (default `1.0`).
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// Size tier (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<ControlSize>,
    /// Disables stepping and editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Allows selection without editing or stepping.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Draws the `3px` red WP validation error bar.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Placeholder text shown when empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Optional prefix string before the number.
    pub prefix: Prop<Option<SharedString>>,
    /// Optional unit suffix string after the number.
    pub suffix: Prop<Option<SharedString>>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`NumberInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NumberInputEvent {
    /// Fired when the numeric value changes.
    #[args(value)]
    Change(Option<f64>),
    /// Fired when Return submits the field.
    #[args(value)]
    Submit(Option<f64>),
    /// Fired when the field receives focus.
    Focus,
    /// Fired when the field loses focus.
    Blur,
    /// Fired when [`PasswordBox`] plaintext visibility changes.
    #[args(revealed)]
    RevealedChange(bool),
}

/// Imperative methods exposed on a [`NumberInput`] ref.
pub struct NumberInputApi {
    inner: ComponentRef<BaseNumberInput>,
    disabled: Memo<bool>,
}

#[methods]
impl NumberInputApi {
    /// Gives keyboard focus to the number field.
    pub fn focus(&self) {
        if !self.disabled.get_untracked()
            && let Some(api) = self.inner.api::<BaseNumberInputApi>()
        {
            api.focus();
        }
    }
}

/// Metro numeric stepper built on `nsh_base::NumberInput` with sharp `-`/`+`
/// buttons, `tabular_nums`, and WP `2px` border / `3px` error bar styling.
#[component(methods = NumberInputApi)]
pub fn NumberInput(props: NumberInputProps, cx: Scope<NumberInputEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let inner = component_ref::<BaseNumberInput>();
    let disabled = computed(move || {
        props.disabled.get()
            || field_cx.is_some_and(|f| f.disabled.get())
            || current_fieldset_disabled()
    });
    let invalid = computed(move || props.invalid.get() || field_cx.is_some_and(|f| f.invalid.get()));

    if let Some(f) = field_cx {
        f.register_activate(move || {
            if let Some(api) = inner.api::<BaseNumberInputApi>() {
                api.focus();
            }
        });
    }

    cx.methods(NumberInputApi { inner, disabled });

    let focused = signal(false);
    let label = spoken_label(props.accessibility_label);
    let has_prefix = move || props.prefix.with(Option::is_some);
    let has_suffix = move || props.suffix.with(Option::is_some);
    let size = props.size;

    let mut root = base_number_input()
        .component_ref(&inner)
        .value(props.value)
        .default_value(props.default_value)
        .min(props.min)
        .max(props.max)
        .step(props.step)
        .disabled(move || disabled.get())
        .readonly(props.readonly)
        .placeholder(props.placeholder)
        .accessibility_label(label)
        .accessibility_described_by(move || field_cx.and_then(|f| f.described_by.get()))
        .on_change(move |v: &Option<f64>| cx.emit(NumberInputEvent::Change(*v)))
        .on_submit(move |v: &Option<f64>| cx.emit(NumberInputEvent::Submit(*v)))
        .on_focus(move || {
            focused.set(true);
            cx.emit(NumberInputEvent::Focus);
        })
        .on_blur(move || {
            focused.set(false);
            cx.emit(NumberInputEvent::Blur);
        })
        .prefix(when(has_prefix, move || {
            text(move || props.prefix.get().unwrap_or_default())
                .px(px(tokens::SPACE_2))
                .text_size(px(tokens::TYPE_BODY))
                .text_color(move || t.input_fg().opacity(0.55))
        }))
        .suffix(when(has_suffix, move || {
            text(move || props.suffix.get().unwrap_or_default())
                .px(px(tokens::SPACE_2))
                .text_size(px(tokens::TYPE_BODY))
                .text_color(move || t.input_fg().opacity(0.55))
        }))
        .decrement_button(
            icon(IconName::Minus)
                .size(px(16.0))
                .text_color(move || if disabled.get() { t.disabled() } else { t.foreground() }),
        )
        .increment_button(
            icon(IconName::Plus)
                .size(px(16.0))
                .text_color(move || if disabled.get() { t.disabled() } else { t.foreground() }),
        )
        .flex_row()
        .items_center()
        .w(px(196.0))
        .max_w(relative(1.0))
        .h(move || px(input_height(size.get())));

    root = wp_textbox_frame(
        root,
        t,
        move || focused.get(),
        move || invalid.get(),
        move || disabled.get(),
    );

    let input_style = move || {
        Style::from(
            StyleRefinement::default()
                .flex_1()
                .self_stretch()
                .min_w(px(0.0))
                .px(px(tokens::SPACE_2))
                .bg(AdaptiveColor::TRANSPARENT)
                .text_size(px(input_font_size(size.get())))
                .text_color(if disabled.get() {
                    t.disabled()
                } else {
                    t.input_fg()
                })
                .caret_color(t.accent())
                .selection_color(t.accent().opacity(0.32))
                .placeholder_color(t.input_fg().opacity(0.55)),
        )
    };
    let stepper_style = move |is_inc: bool| {
        move || {
            let h = input_height(size.get()) - tokens::BORDER * 2.0;
            let s = StyleRefinement::default()
                .w(px(40.0))
                .h(px(h))
                .items_center()
                .justify_center()
                .rounded(px(tokens::RADIUS))
                .bg(t.chrome())
                .border_color(t.border());
            let s = if is_inc {
                s.border_l(px(tokens::HAIRLINE))
            } else {
                s.border_r(px(tokens::HAIRLINE))
            };
            Style::from(s)
        }
    };

    {
        let parts = root.__element().__props_mut();
        parts.input_class = Prop::from(Some(SharedString::from("text-center tabular-nums")));
        parts.input_style = Prop::from(IntoReactive::<InputPartStyle>::into_reactive(move || {
            InputPartStyle::from(input_style())
        }));
        parts.decrement_button_style =
            Prop::from(IntoReactive::<Style>::into_reactive(stepper_style(false)));
        parts.increment_button_style =
            Prop::from(IntoReactive::<Style>::into_reactive(stepper_style(true)));
        parts.decrement_button_class =
            Prop::from(Some(SharedString::from("hover:bg-wp-accent disabled:opacity-40")));
        parts.increment_button_class =
            Prop::from(Some(SharedString::from("hover:bg-wp-accent disabled:opacity-40")));
    }

    root
}

crate::wp_sizable!(NumberInputElement);

// ===========================================================================
// OtpInput (plus Rust alias InputOtp)
// ===========================================================================

pub use nsh_base::OtpInputValidationType;

/// Props for [`OtpInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OtpInputProps {
    /// Number of segmented digit/character cells (default `6`).
    #[prop(default = 6)]
    pub length: Prop<u32>,
    /// Allowed character set (`numeric` or `alphanumeric`).
    #[prop(default)]
    pub validation_type: Prop<OtpInputValidationType>,
    /// Controlled code string.
    pub value: Prop<Option<SharedString>>,
    /// Initial code string when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Number of equal cell groups (default `1`; e.g. `2` splits 6 into 3+3).
    #[prop(default = 1)]
    pub groups: Prop<u32>,
    /// Masks filled cells with bullets.
    #[prop(default)]
    pub masked: Prop<bool>,
    /// Disables typing and focus.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Draws `danger` borders on all cells.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`OtpInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OtpInputEvent {
    /// Fired whenever the OTP value changes.
    #[args(value)]
    Change(SharedString),
    /// Fired when the final cell is filled.
    #[args(value)]
    Complete(SharedString),
    /// Fired when the OTP input receives focus.
    Focus,
    /// Fired when the OTP input loses focus.
    Blur,
}

/// Segmented `0px` Windows Phone PIN / OTP entry boxes built on `nsh_base::OtpInput`.
#[component]
pub fn OtpInput(props: OtpInputProps, cx: Scope<OtpInputEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let disabled = computed(move || {
        props.disabled.get()
            || field_cx.is_some_and(|f| f.disabled.get())
            || current_fieldset_disabled()
    });
    let invalid = computed(move || props.invalid.get() || field_cx.is_some_and(|f| f.invalid.get()));
    let focused = signal(false);
    let label = spoken_label(props.accessibility_label);

    let cell_style = move || {
        let s = StyleRefinement::default()
            .w(px(40.0))
            .h(px(44.0))
            .items_center()
            .justify_center()
            .rounded(px(tokens::RADIUS))
            .border(px(if focused.get() {
                tokens::ACCENT_BAR
            } else {
                tokens::BORDER
            }))
            .border_color(if invalid.get() {
                t.danger()
            } else if disabled.get() {
                t.border()
            } else if focused.get() {
                t.accent()
            } else {
                t.input_idle_border()
            })
            .bg(if disabled.get() {
                t.inset()
            } else if focused.get() {
                t.input_bg()
            } else {
                t.input_idle()
            })
            .text_size(px(tokens::TYPE_TITLE))
            .text_color(if disabled.get() {
                t.disabled()
            } else {
                t.input_fg()
            })
            .opacity(if disabled.get() { 0.4_f32 } else { 1.0_f32 });
        TextPartStyle::from(Style::from(s))
    };

    let caret_style = move || {
        Style::from(
            StyleRefinement::default()
                .w(px(2.0))
                .h(px(24.0))
                .bg(t.accent()),
        )
    };

    let mut el = base_otp_input()
        .length(props.length)
        .validation_type(props.validation_type)
        .value(props.value)
        .default_value(props.default_value)
        .groups(props.groups)
        .masked(props.masked)
        .disabled(move || disabled.get())
        .accessibility_label(label)
        .accessibility_described_by(move || field_cx.and_then(|f| f.described_by.get()))
        .on_change(move |code: &SharedString| cx.emit(OtpInputEvent::Change(code.clone())))
        .on_complete(move |done: &OtpInputCompleteEvent| {
            cx.emit(OtpInputEvent::Complete(done.value.clone()));
        })
        .on_focus(move || {
            focused.set(true);
            cx.emit(OtpInputEvent::Focus);
        })
        .on_blur(move || {
            focused.set(false);
            cx.emit(OtpInputEvent::Blur);
        })
        .gap(px(tokens::SPACE_3))
        .group_class(Some(SharedString::from("flex-row gap-1.5")))
        .cell_class(Some(SharedString::from("tabular-nums")))
        .caret_class(None::<SharedString>);

    {
        let parts = el.__element().__props_mut();
        parts.cell_style = Prop::from(IntoReactive::<TextPartStyle>::into_reactive(cell_style));
        parts.caret_style = Prop::from(IntoReactive::<Style>::into_reactive(caret_style));
    }
    el
}

/// Rust alias for [`OtpInput`].
pub type InputOtp = OtpInput;
/// Rust alias for [`OtpInputElement`].
pub type InputOtpElement = OtpInputElement;

/// Rust alias constructor for [`otp_input`] (`InputOtp`).
pub fn input_otp(length: impl IntoReactive<u32>) -> OtpInputElement {
    otp_input().length(length)
}

// ===========================================================================
// Combobox / AutoSuggestBox
// ===========================================================================

/// Filtering strategy for [`Combobox`] (`AutoCompleteBox` `AutoCompleteFilterMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum ComboboxFilterMode {
    /// Matches items whose label contains the query text case-insensitively (default).
    #[default]
    Contains,
    /// Matches items whose label starts with the query text case-insensitively (WPToolkit `AutoCompleteFilterMode.StartsWith`).
    StartsWith,
    /// Matches items whose label contains the query text case-sensitively.
    ContainsCaseSensitive,
    /// Matches items whose label starts with the query text case-sensitively.
    StartsWithCaseSensitive,
    /// Disables built-in text filtering and shows all items.
    None,
}

/// Filters `items` using WPToolkit `AutoCompleteBox` `minimum_prefix_length`
/// and `filter_mode` semantics, capped at `max_suggestions` (`0` = unlimited).
fn filter_combobox_items(
    items: &[SelectItem],
    query: &str,
    min_prefix: usize,
    mode: ComboboxFilterMode,
    max_suggestions: usize,
) -> Vec<SelectItem> {
    let trimmed = query.trim();
    if min_prefix > 0 && trimmed.chars().count() < min_prefix {
        return Vec::new();
    }
    let lower_q = trimmed.to_lowercase();
    let iter = items
        .iter()
        .filter(|item| {
            if trimmed.is_empty() {
                return true;
            }
            match mode {
                ComboboxFilterMode::None => true,
                ComboboxFilterMode::Contains => item.label.to_lowercase().contains(&lower_q),
                ComboboxFilterMode::StartsWith => item.label.to_lowercase().starts_with(&lower_q),
                ComboboxFilterMode::ContainsCaseSensitive => item.label.contains(trimmed),
                ComboboxFilterMode::StartsWithCaseSensitive => item.label.starts_with(trimmed),
            }
        })
        .cloned();
    if max_suggestions > 0 {
        iter.take(max_suggestions).collect()
    } else {
        iter.collect()
    }
}

/// Props for [`Combobox`] (`AutoSuggestBox`).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxProps {
    /// Available suggestion items.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// Controlled selected values (`string[]`).
    pub value: Prop<Option<Vec<SharedString>>>,
    /// Initial selected values when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<Vec<SharedString>>,
    /// Allow selecting multiple items.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Controlled filter query string.
    pub query: Prop<Option<SharedString>>,
    /// Initial query string when uncontrolled.
    pub default_query: Prop<Option<SharedString>>,
    /// Controlled open state of the suggestion popup.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Placeholder text shown when empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Size tier (`sm`, `md`, `lg`).
    #[prop(default)]
    pub size: Prop<ControlSize>,
    /// Disables typing and opening suggestions.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Draws the `3px` red WP validation error bar.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Minimum number of typed characters before suggestions appear (WPToolkit `MinimumPrefixLength`, default `0`).
    #[prop(default)]
    pub minimum_prefix_length: Prop<usize>,
    /// How typed query text filters suggestion items (WPToolkit `FilterMode`, default `contains`).
    #[prop(default)]
    pub filter_mode: Prop<ComboboxFilterMode>,
    /// Caps visible suggestions (WP `AutoSuggestBox` defaults to `5`; `0` = unlimited).
    #[prop(default = 5)]
    pub max_suggestions: Prop<u32>,
    /// Message shown when no suggestion matches the query.
    pub empty_text: Prop<Option<SharedString>>,
    /// Accessible name read by screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Combobox`] (`AutoSuggestBox`).
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComboboxEvent {
    /// Fired when selected item values change.
    #[args(value)]
    Change(Vec<SharedString>),
    /// Fired when the query text changes.
    #[args(query)]
    QueryChange(SharedString),
    /// Fired when the suggestion list opens or closes.
    #[args(open)]
    OpenChange(bool),
}

/// Highlights the matched portion of `query` inside `title` using
/// Windows Phone `accent` color and `BOLD` weight according to `mode`.
fn highlighted_suggestion_title(
    t: WpThemeHandle,
    title_str: SharedString,
    query_str: SharedString,
    mode: ComboboxFilterMode,
) -> View {
    let q = query_str.trim().to_string();
    if q.is_empty() || mode == ComboboxFilterMode::None {
        return view().child(
            text(title_str)
                .text_size(px(tokens::TYPE_BODY))
                .text_color(move || t.foreground())
                .number_of_lines(1),
        );
    }
    let match_range = match mode {
        ComboboxFilterMode::None => None,
        ComboboxFilterMode::Contains => {
            let lower_title = title_str.to_lowercase();
            let lower_q = q.to_lowercase();
            lower_title
                .find(&lower_q)
                .map(|b| (b, (b + lower_q.len()).min(title_str.len())))
        }
        ComboboxFilterMode::StartsWith => {
            let lower_title = title_str.to_lowercase();
            let lower_q = q.to_lowercase();
            lower_title
                .starts_with(&lower_q)
                .then(|| (0, lower_q.len().min(title_str.len())))
        }
        ComboboxFilterMode::ContainsCaseSensitive => title_str
            .find(&q)
            .map(|b| (b, (b + q.len()).min(title_str.len()))),
        ComboboxFilterMode::StartsWithCaseSensitive => title_str
            .starts_with(&q)
            .then(|| (0, q.len().min(title_str.len()))),
    };
    if let Some((byte_idx, end_idx)) = match_range {
        if title_str.is_char_boundary(byte_idx) && title_str.is_char_boundary(end_idx) {
            let before = title_str[..byte_idx].to_owned();
            let matched = title_str[byte_idx..end_idx].to_owned();
            let after = title_str[end_idx..].to_owned();
            return view().flex_row().items_center().child(
                text("")
                    .text_size(px(tokens::TYPE_BODY))
                    .number_of_lines(1)
                    .child(text(before).text_color(move || t.foreground()))
                    .child(
                        text(matched)
                            .font_weight(FontWeight::BOLD)
                            .text_color(move || t.accent()),
                    )
                    .child(text(after).text_color(move || t.foreground())),
            );
        }
    }
    view().child(
        text(title_str)
            .text_size(px(tokens::TYPE_BODY))
            .text_color(move || t.foreground())
            .number_of_lines(1),
    )
}

/// Windows Phone `AutoCompleteBox` / `AutoSuggestBox` (`Combobox`): supports
/// `minimum_prefix_length`, `filter_mode` (`contains` / `starts-with`),
/// 5-suggestion cap, attached `PhoneChromeBrush` dropdown, and accent
/// highlight on active/selected rows.
#[component]
pub fn Combobox(props: ComboboxProps, cx: Scope<ComboboxEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let field_cx = current_field();
    let disabled = computed(move || {
        props.disabled.get()
            || field_cx.is_some_and(|f| f.disabled.get())
            || current_fieldset_disabled()
    });
    let invalid = computed(move || props.invalid.get() || field_cx.is_some_and(|f| f.invalid.get()));
    let label = spoken_label(props.accessibility_label);

    let own_value = signal(props.default_value.get_untracked());
    let current_value = computed(move || props.value.get().unwrap_or_else(|| own_value.get()));

    let own_query = signal(props.default_query.get_untracked().unwrap_or_default());
    let current_query = computed(move || props.query.get().unwrap_or_else(|| own_query.get()));

    let own_open = signal(props.default_open.get_untracked());
    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));
    let meets_prefix = computed(move || {
        let min_len = props.minimum_prefix_length.get();
        min_len == 0 || current_query.get().trim().chars().count() >= min_len
    });
    let effective_open = computed(move || is_open.get() && meets_prefix.get());

    let visible_items = computed(move || {
        let q = current_query.get();
        let min_prefix = props.minimum_prefix_length.get();
        let mode = props.filter_mode.get();
        let cap = props.max_suggestions.get() as usize;
        props.items.with(|all| {
            filter_combobox_items(all, &q, min_prefix, mode, cap)
                .iter()
                .map(SelectItem::to_base)
                .collect::<Vec<_>>()
        })
    });

    let size = props.size;
    let empty_msg = move || {
        props
            .empty_text
            .get()
            .unwrap_or_else(|| SharedString::from("No suggestions"))
    };

    let mut root = base_combobox()
        .items(Prop::from(visible_items))
        .multiple(props.multiple)
        .value(move || Some(current_value.get()))
        .query(move || Some(current_query.get()))
        .open(move || Some(effective_open.get()))
        .placeholder(props.placeholder)
        .disabled(move || disabled.get())
        .accessibility_label(label)
        .accessibility_described_by(move || field_cx.and_then(|f| f.described_by.get()))
        .offset(px(0.0))
        .margin(px(tokens::SPACE_2))
        .on_change(move |next: &Vec<SharedString>| {
            if props.value.get_untracked().is_none() {
                own_value.set(next.clone());
            }
            cx.emit(ComboboxEvent::Change(next.clone()));
        })
        .on_query_change(move |q: &SharedString| {
            if props.query.get_untracked().is_none() {
                own_query.set(q.clone());
            }
            cx.emit(ComboboxEvent::QueryChange(q.clone()));
        })
        .on_open_change(move |e: &BaseComboboxEvent| {
            if let BaseComboboxEvent::OpenChange(open, _) = e {
                if props.open.get_untracked().is_none() {
                    own_open.set(*open);
                }
                cx.emit(ComboboxEvent::OpenChange(*open));
            }
        })
        .trigger_button(
            view()
                .w(px(36.0))
                .h_full()
                .hit_slop(touch_hit_slop(36.0, 40.0))
                .items_center()
                .justify_center()
                .cursor(Cursor::Pointer)
                .child(
                    icon(IconName::Search)
                        .size(px(16.0))
                        .text_color(move || t.input_fg()),
                ),
        )
        .empty(
            text(empty_msg)
                .px(px(tokens::SPACE_3))
                .py(px(tokens::SPACE_2))
                .text_size(px(tokens::TYPE_BODY))
                .text_color(move || t.subtle()),
        )
        .render_item(move |entry: &nsh_base::SelectEntry| {
            let q = current_query.get();
            let mode = props.filter_mode.get();
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .child(highlighted_suggestion_title(t, entry.title.clone(), q, mode))
        })
        .flex_row()
        .items_center()
        .w_full()
        .h_full();

    let input_style = move || {
        Style::from(
            StyleRefinement::default()
                .flex_1()
                .self_stretch()
                .min_w(px(0.0))
                .px(px(input_padding_x(size.get())))
                .bg(AdaptiveColor::TRANSPARENT)
                .text_size(px(input_font_size(size.get())))
                .text_color(if disabled.get() {
                    t.disabled()
                } else {
                    t.input_fg()
                })
                .caret_color(t.accent())
                .selection_color(t.accent().opacity(0.32))
                .placeholder_color(t.input_fg().opacity(0.55)),
        )
    };
    let popup_style = move || {
        Style::from(
            StyleRefinement::default()
                .rounded(px(tokens::RADIUS))
                .border(px(tokens::BORDER))
                .border_color(t.accent())
                .py(px(tokens::SPACE_1))
                .bg(t.chrome())
                .text_color(t.foreground()),
        )
    };
    let item_style = move || {
        Style::from(
            StyleRefinement::default()
                .flex_row()
                .items_center()
                .min_h(px(tokens::TOUCH_TARGET))
                .px(px(tokens::SPACE_3))
                .text_size(px(tokens::TYPE_BODY))
                .text_color(t.foreground())
                .selected(|s| s.bg(t.accent()).text_color(t.on_accent())),
        )
    };

    {
        let parts = root.__element().__props_mut();
        parts.input_style = Prop::from(IntoReactive::<InputPartStyle>::into_reactive(move || {
            InputPartStyle::from(input_style())
        }));
        parts.popup_style = Prop::from(IntoReactive::<Style>::into_reactive(popup_style));
        parts.item_class = Prop::from(Some(SharedString::from(
            "focus:bg-wp-accent focus:text-on-accent disabled:opacity-40",
        )));
        parts.item_style = Prop::from(IntoReactive::<TextPartStyle>::into_reactive(move || {
            TextPartStyle::from(item_style())
        }));
        parts.list_style = Prop::from(Style::from(StyleRefinement::default().max_h(px(260.0))));
    }

    wp_textbox_frame(
        view()
            .w_full()
            .min_w(px(0.0))
            .h(move || px(input_height(size.get()))),
        t,
        move || effective_open.get(),
        move || invalid.get(),
        move || disabled.get(),
    )
    .focus_within(move |s| {
        s.border(px(tokens::ACCENT_BAR))
            .border_color(move || {
                if invalid.get() {
                    t.danger()
                } else if disabled.get() {
                    t.border()
                } else {
                    t.accent()
                }
            })
            .bg(move || {
                if disabled.get() {
                    t.inset()
                } else {
                    t.input_bg()
                }
            })
    })
    .child(root)
}

/// Rust alias for [`Combobox`].
pub type AutoSuggestBox = Combobox;
/// Rust alias for [`ComboboxElement`].
pub type AutoSuggestBoxElement = ComboboxElement;

/// Rust alias constructor for [`combobox`] (`AutoSuggestBox`).
pub fn auto_suggest_box<M>(items: impl IntoProp<Vec<SelectItem>, M>) -> ComboboxElement {
    combobox().items(items)
}

crate::wp_sizable!(ComboboxElement);

// ===========================================================================
// TSX Registration
// ===========================================================================

/// Registers all field, form, and text input components for TSX.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<Label>()
        .register::<Field>()
        .register::<FieldGroup>()
        .register::<FieldSet>()
        .register::<FieldLegend>()
        .register::<FieldLabel>()
        .register::<FieldTitle>()
        .register::<FieldDescription>()
        .register::<FieldError>()
        .register::<FieldSeparator>()
        .register::<FieldContent>()
        .register::<Form>()
        .register::<FormField>()
        .register::<FormItem>()
        .register::<FormLabel>()
        .register::<FormControl>()
        .register::<FormDescription>()
        .register::<FormMessage>()
        .register::<Input>()
        .register::<Textarea>()
        .register::<PasswordBox>()
        .register::<InputGroup>()
        .register::<InputGroupAddon>()
        .register::<InputGroupButton>()
        .register::<InputGroupText>()
        .register::<InputGroupInput>()
        .register::<InputGroupTextarea>()
        .register::<InputGroupPasswordToggle>()
        .register::<NumberInput>()
        .register::<OtpInput>()
        .register::<Combobox>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combobox_filter_modes_and_minimum_prefix_length_match_autocompletebox() {
        let items = vec![
            SelectItem::new("lumia", "Lumia 950"),
            SelectItem::new("surface", "Surface Phone"),
            SelectItem::new("alumni", "Alumni Network"),
            SelectItem::new("lumia_xl", "lumia 950 xl"),
        ];

        // minimum_prefix_length = 2 suppresses matches for 0-1 char queries
        assert!(filter_combobox_items(&items, "", 2, ComboboxFilterMode::Contains, 5).is_empty());
        assert!(filter_combobox_items(&items, "l", 2, ComboboxFilterMode::Contains, 5).is_empty());

        // Contains (case-insensitive default) matches "Lumia 950", "Alumni Network", "lumia 950 xl"
        let contains = filter_combobox_items(&items, "lu", 2, ComboboxFilterMode::Contains, 5);
        assert_eq!(contains.len(), 3);

        // StartsWith (case-insensitive) matches only "Lumia 950" and "lumia 950 xl"
        let starts = filter_combobox_items(&items, "lu", 2, ComboboxFilterMode::StartsWith, 5);
        assert_eq!(starts.len(), 2);
        assert_eq!(starts[0].value.as_ref(), "lumia");
        assert_eq!(starts[1].value.as_ref(), "lumia_xl");

        // StartsWithCaseSensitive matches only "Lumia 950"
        let starts_cs =
            filter_combobox_items(&items, "Lu", 1, ComboboxFilterMode::StartsWithCaseSensitive, 5);
        assert_eq!(starts_cs.len(), 1);
        assert_eq!(starts_cs[0].value.as_ref(), "lumia");

        // None returns all items once prefix threshold is met
        let none_mode = filter_combobox_items(&items, "zzz", 1, ComboboxFilterMode::None, 5);
        assert_eq!(none_mode.len(), 4);

        // minimum_prefix_length = 0 returns all items on empty query
        let default_zero = filter_combobox_items(&items, "", 0, ComboboxFilterMode::Contains, 2);
        assert_eq!(default_zero.len(), 2);
    }
}
