//! Subtree [`ThemeScope`] component and TSX runtime [`WpTheme`] module.
//!
//! [`ThemeScope`] provides a local `Memo<Arc<WpScope>>` via context so nested
//! subtrees can override `mode` (`Dark`/`Light`), `accent` (`WpAccent`),
//! `accent_hex`, or custom `tokens` without modifying global app tokens or
//! leaking to sibling subtrees.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use nsh_core::{
    element::{IntoProp, JsError, Reactive},
    prelude::*,
};

use crate::theme::{
    ScopeTokens, Theme, ThemeMode, WpAccent, WpEra, WpScope, WpScopeContext, WpThemeHandle,
    active_theme, parse_hex_color,
};

/// Provides a local Windows Phone theme scope to descendants of the current
/// component without introducing an extra wrapper `view()`.
pub fn provide_theme_scope<M>(tokens: impl IntoProp<ScopeTokens, M>) -> WpThemeHandle {
    provide_theme_scope_with(
        Reactive::Static(None),
        Reactive::Static(None),
        Reactive::Static(None),
        tokens,
    )
}

/// Provides a local Windows Phone theme scope overriding `mode`, `accent`,
/// `accent_hex`, and/or `tokens` for all descendants of the current component.
pub fn provide_theme_scope_with<M1, M2, M3, M4>(
    mode: impl IntoProp<Option<ThemeMode>, M1>,
    accent: impl IntoProp<Option<WpAccent>, M2>,
    accent_hex: impl IntoProp<Option<String>, M3>,
    tokens: impl IntoProp<ScopeTokens, M4>,
) -> WpThemeHandle {
    provide_theme_scope_full(
        mode,
        accent,
        accent_hex,
        Reactive::Static(None),
        Reactive::Static(None),
        tokens,
    )
}

/// Provides a local Windows Phone theme scope overriding `mode`, `accent`,
/// `accent_hex`, `high_contrast`, `era`, and/or `tokens` for all descendants.
pub fn provide_theme_scope_full<M1, M2, M3, M4, M5, M6>(
    mode: impl IntoProp<Option<ThemeMode>, M1>,
    accent: impl IntoProp<Option<WpAccent>, M2>,
    accent_hex: impl IntoProp<Option<String>, M3>,
    high_contrast: impl IntoProp<Option<bool>, M4>,
    era: impl IntoProp<Option<WpEra>, M5>,
    tokens: impl IntoProp<ScopeTokens, M6>,
) -> WpThemeHandle {
    let mode = mode.into_prop();
    let accent = accent.into_prop();
    let accent_hex = accent_hex.into_prop();
    let high_contrast = high_contrast.into_prop();
    let era = era.into_prop();
    let tokens = tokens.into_prop();
    let parent_ctx = use_context::<WpScopeContext>();
    let merged = computed(move || {
        let parent = parent_ctx.and_then(|p| p.0.try_get());
        let parsed_hex = accent_hex.get().and_then(|raw| match parse_hex_color(&raw) {
            Ok(c) => Some(c),
            Err(err) => {
                log::warn!("nsh-wpui: ThemeScope ignoring invalid accentHex `{raw}`: {err}");
                None
            }
        });
        WpScope::over_with(
            parent,
            mode.get(),
            accent.get(),
            parsed_hex,
            high_contrast.get(),
            era.get(),
            &tokens.get(),
        )
    });
    provide_context(WpScopeContext(merged));
    WpThemeHandle::of_scope(merged)
}

/// Props of [`ThemeScope`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThemeScopeProps {
    /// Forces `"dark"` (`#000000`) or `"light"` (`#FFFFFF`) mode for components inside.
    #[prop(default)]
    pub mode: Prop<Option<ThemeMode>>,
    /// Overrides the WP8 accent preset (`"cyan"`, `"emerald"`, `"magenta"`, ...) inside.
    #[prop(default)]
    pub accent: Prop<Option<WpAccent>>,
    /// Overrides the accent with a custom `#RGB` or `#RRGGBB` hex string inside.
    #[prop(default)]
    pub accent_hex: Prop<Option<String>>,
    /// Enables or disables Windows Phone high-contrast accessibility mode inside this subtree.
    #[prop(default)]
    pub high_contrast: Prop<Option<bool>>,
    /// Overrides the Windows Phone era preset (`"wp7"`, `"wp8"`, or `"wp81"`) inside this subtree.
    #[prop(default)]
    pub era: Prop<Option<WpEra>>,
    /// Custom token overrides (`{ "wp-accent": "#008A00", "surface": "#121212" }`).
    #[prop(default)]
    pub tokens: Prop<ScopeTokens>,
    /// Whether the wrapper `view()` paints its own `background` and `foreground`
    /// (`None` paints automatically when `mode` or `high_contrast` is set, or pass `true`/`false` explicitly).
    #[prop(default)]
    pub surface: Prop<Option<bool>>,
    /// Descendant elements inheriting this scope.
    pub children: Prop<Children>,
}

/// Subtree theme container overriding `mode`, `accent`, `accentHex`, `highContrast`,
/// `era`, or `tokens` for all `nsh-wpui` components inside it without mutating global app tokens.
#[component]
pub fn ThemeScope(props: ThemeScopeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let mode_prop = props.mode;
    let hc_prop = props.high_contrast;
    let surface_prop = props.surface;
    let handle = provide_theme_scope_full(
        props.mode,
        props.accent,
        props.accent_hex,
        props.high_contrast,
        props.era,
        props.tokens,
    );
    let paint_surface = move || {
        surface_prop
            .get()
            .unwrap_or_else(|| mode_prop.get().is_some() || hc_prop.get().is_some())
    };
    view()
        .style_when(paint_surface, move |s| {
            s.bg(move || handle.background())
                .text_color(move || handle.foreground())
        })
        .child(props.children)
}

// ---------------------------------------------------------------------------
// Runtime `WpTheme` #[module] & Change Listeners
// ---------------------------------------------------------------------------

/// Snapshot of the active Windows Phone theme exposed to TSX and Rust listeners.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ThemeInfo {
    /// Active theme mode (`"dark"` or `"light"`).
    pub mode: ThemeMode,
    /// Active accent name (preset name or lowercase `#rrggbb`).
    pub accent_name: String,
    /// Active accent hex (`#RRGGBB`).
    pub accent_hex: String,
    /// High-contrast foreground hex (`#FFFFFF` or `#000000`) on the active accent.
    pub on_accent_hex: String,
    /// Whether Windows Phone high-contrast accessibility mode is active.
    pub high_contrast: bool,
    /// Active Windows Phone era preset (`"wp7"`, `"wp8"`, or `"wp81"`).
    pub era: WpEra,
}

impl From<&Theme> for ThemeInfo {
    fn from(theme: &Theme) -> Self {
        Self {
            mode: theme.mode(),
            accent_name: theme.accent_name().to_string(),
            accent_hex: theme.accent().to_hex(),
            on_accent_hex: theme.on_accent().to_hex(),
            high_contrast: theme.is_high_contrast(),
            era: theme.era(),
        }
    }
}

thread_local! {
    static CURRENT_INFO: RefCell<Option<ThemeInfo>> = const { RefCell::new(None) };
    static JS_LISTENERS: RefCell<Vec<(u64, Callback<ThemeInfo>)>> = const { RefCell::new(Vec::new()) };
    static RUST_LISTENERS: RefCell<Vec<(u64, Rc<dyn Fn(&Theme)>)>> = const { RefCell::new(Vec::new()) };
    static NEXT_LISTENER_ID: Cell<u64> = const { Cell::new(0) };
}

fn next_id() -> u64 {
    NEXT_LISTENER_ID.with(|next| {
        let id = next.get();
        next.set(id + 1);
        id
    })
}

/// Subscribes a Rust callback to global theme/accent changes. Returns a [`Stop`] guard.
pub fn on_theme_change(listener: impl Fn(&Theme) + 'static) -> Stop {
    let id = next_id();
    RUST_LISTENERS.with_borrow_mut(|l| l.push((id, Rc::new(listener))));
    Stop::new(move || {
        let _ = RUST_LISTENERS.try_with(|l| l.borrow_mut().retain(|(i, _)| *i != id));
    })
}

pub(crate) fn theme_applied(theme: &Theme) {
    let info = ThemeInfo::from(theme);
    let changed = CURRENT_INFO.with_borrow_mut(|current| {
        let changed = current.as_ref() != Some(&info);
        *current = Some(info.clone());
        changed
    });
    if changed {
        let js: Vec<_> =
            JS_LISTENERS.with_borrow(|l| l.iter().map(|(_, cb)| cb.clone()).collect());
        for cb in js {
            cb.post(info.clone());
        }
        let rust: Vec<_> =
            RUST_LISTENERS.with_borrow(|l| l.iter().map(|(_, f)| f.clone()).collect());
        for f in rust {
            f(theme);
        }
    }
}

/// Runtime Windows Phone theme and accent controller exported to TSX as `WpTheme`.
#[module]
pub struct WpTheme;

#[module]
impl WpTheme {
    /// Applies a Windows Phone `mode` (`"dark"` / `"light"`) and optional WP8 `accent`
    /// preset (defaults to `"cyan"` when omitted).
    pub fn apply_theme(mode: ThemeMode, accent: Option<WpAccent>, _cx: &mut ModuleCx) {
        let preset = accent.unwrap_or(WpAccent::Cyan);
        Theme::new(mode, preset).apply();
    }

    /// Switches between `"dark"` (`#000000`) and `"light"` (`#FFFFFF`) while keeping
    /// the current accent color.
    pub fn set_mode(mode: ThemeMode, _cx: &mut ModuleCx) {
        crate::theme::set_mode(mode);
    }

    /// Switches the active official WP8 accent preset while keeping the current mode.
    pub fn set_accent(accent: WpAccent, _cx: &mut ModuleCx) {
        crate::theme::set_accent(accent);
    }

    /// Applies a custom `#RGB` or `#RRGGBB` hex accent color while keeping the current mode.
    /// Throws a JS `TypeError` if `hex` is invalid instead of panicking.
    pub fn set_custom_accent(hex: String, _cx: &mut ModuleCx) -> Result<(), JsError> {
        crate::theme::set_custom_accent(&hex).map_err(|e| JsError::Type(e.to_string()))
    }

    /// Enables or disables Windows Phone high-contrast accessibility mode while keeping
    /// the current mode, accent, and era preset.
    pub fn set_high_contrast(enabled: bool, _cx: &mut ModuleCx) {
        crate::theme::set_high_contrast(enabled);
    }

    /// Switches the active Windows Phone era preset (`"wp7"`, `"wp8"`, or `"wp81"`)
    /// while keeping the current mode, accent, and high-contrast setting.
    pub fn set_era(era: WpEra, _cx: &mut ModuleCx) {
        crate::theme::set_era(era);
    }

    /// Returns the currently active theme snapshot (`mode`, `accentName`, `accentHex`,
    /// `onAccentHex`, `highContrast`, `era`).
    pub fn current() -> ThemeInfo {
        CURRENT_INFO
            .with_borrow(Clone::clone)
            .unwrap_or_else(|| ThemeInfo::from(&active_theme()))
    }

    /// Registers a listener invoked whenever the global theme mode or accent changes.
    /// Returns a stop function that unsubscribes.
    pub fn on_change(#[args(theme)] listener: Callback<ThemeInfo>) -> Stop {
        let id = next_id();
        JS_LISTENERS.with_borrow_mut(|l| l.push((id, listener)));
        Stop::new(move || {
            let _ = JS_LISTENERS.try_with(|l| l.borrow_mut().retain(|(i, _)| *i != id));
        })
    }
}
