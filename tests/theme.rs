//! Theme generation (`themes/wpui.json`), accent derivation, and WCAG contrast tests.

use nsh_core::{Size as Viewport, color::rgb, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
use nsh_wpui::{
    ScopeTokens, Theme, ThemeError, ThemeInfo, ThemeMode, Wp7Accent, WpAccent, WpEra, WpScope,
    active_era, contrast_ratio, derive_accent_dark, derive_accent_light, high_contrast,
    on_accent_for, parse_hex_color, scoped_theme, set_era, set_high_contrast, theme_scope,
};

#[test]
fn wpui_theme_json_is_current_and_leniently_clean() {
    let json = Theme::theme_json(&Theme::light(WpAccent::Cyan), &Theme::dark(WpAccent::Cyan));
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/themes/wpui.json");
    if std::env::var_os("UPDATE_THEME_JSON").is_some() {
        std::fs::create_dir_all(std::path::Path::new(path).parent().unwrap()).unwrap();
        std::fs::write(path, &json).unwrap();
    }
    let (parsed, ignored) = nsh_base::Theme::from_json_lenient(&json).unwrap();
    assert!(
        ignored.is_empty(),
        "unexpected ignored keys in wpui.json: {ignored:?}"
    );
    assert_eq!(parsed.number("radius"), Some(0.0));
    assert_eq!(
        parsed.font("font-sans").as_deref(),
        Some(nsh_wpui::foundation::typography::FONT_BODY)
    );
    assert_eq!(
        parsed.font("font-mono").as_deref(),
        Some(nsh_wpui::foundation::typography::FONT_MONO)
    );
    assert!(parsed.color("wp-accent").is_some());
    assert!(parsed.color("chrome").is_some());
    assert!(parsed.color("control-border").is_some());
    assert!(parsed.color("on-accent").is_some());

    let disk = std::fs::read_to_string(path)
        .expect("themes/wpui.json missing; run with UPDATE_THEME_JSON=1 cargo test --test theme");
    assert_eq!(disk, json, "themes/wpui.json is stale; run UPDATE_THEME_JSON=1");
}

#[test]
fn dark_and_light_semantic_canvas_colors() {
    let dark = Theme::dark(WpAccent::Cyan);
    assert_eq!(dark.mode(), ThemeMode::Dark);
    assert_eq!(dark.background().to_hex(), "#000000");
    assert_eq!(dark.foreground().to_hex(), "#FFFFFF");
    assert_eq!(dark.chrome().to_hex(), "#1F1F1F");
    assert_eq!(dark.accent().to_hex(), "#1BA1E2");

    let light = Theme::light(WpAccent::Cyan);
    assert_eq!(light.mode(), ThemeMode::Light);
    assert_eq!(light.background().to_hex(), "#FFFFFF");
    assert_eq!(light.foreground().to_hex(), "#000000");
    assert_eq!(light.chrome().to_hex(), "#E6E6E6");
    assert_eq!(light.accent().to_hex(), "#1BA1E2");
}

#[test]
fn accent_shade_and_tint_derivation() {
    let cyan = WpAccent::Cyan.hsla();
    assert_eq!(derive_accent_dark(cyan).to_hex(), "#1479AA");
    assert_eq!(derive_accent_light(cyan).to_hex(), "#5FBDEB");
}

#[test]
fn custom_hex_validation_and_presets() {
    assert_eq!(WpAccent::ALL.len(), 20);
    assert_eq!(Wp7Accent::ALL.len(), 10);

    for accent in WpAccent::ALL {
        let parsed = parse_hex_color(accent.hex()).unwrap();
        assert_eq!(parsed.to_hex(), accent.hex());
    }

    for wp7 in Wp7Accent::ALL {
        let t = Theme::with_wp7_accent(ThemeMode::Dark, *wp7);
        assert_eq!(t.accent().to_hex(), wp7.hex());
    }

    let short = Theme::with_accent_hex(ThemeMode::Light, "#0af").unwrap();
    assert_eq!(short.accent().to_hex(), "#00AAFF");

    for bad in ["", "1BA1E2", "#12", "#12345", "#1234567", "#GGGGGG", "cyan"] {
        assert!(
            matches!(
                Theme::with_accent_hex(ThemeMode::Dark, bad),
                Err(ThemeError::InvalidHex(_))
            ),
            "expected InvalidHex for `{bad}`"
        );
    }
}

#[test]
fn on_accent_luminance_contrast_rules() {
    let black = rgb(0x000000).to_hsla();
    let white = rgb(0xFFFFFF).to_hsla();

    for bright in [WpAccent::Yellow, WpAccent::Lime, WpAccent::Amber, WpAccent::Pink] {
        let t = Theme::dark(bright);
        assert_eq!(t.on_accent(), black, "{bright:?} should pick black on_accent");
        let cr = contrast_ratio(t.accent(), t.on_accent());
        assert!(cr >= 4.5, "{bright:?} contrast {cr:.2} < 4.5");
    }

    for dark_accent in [
        WpAccent::Cobalt,
        WpAccent::Indigo,
        WpAccent::Violet,
        WpAccent::Magenta,
        WpAccent::Crimson,
        WpAccent::Red,
        WpAccent::Emerald,
        WpAccent::Brown,
        WpAccent::Steel,
        WpAccent::Mauve,
    ] {
        let t = Theme::dark(dark_accent);
        assert_eq!(
            t.on_accent(),
            white,
            "{dark_accent:?} should pick white on_accent"
        );
        let cr = contrast_ratio(t.accent(), t.on_accent());
        assert!(cr >= 4.5, "{dark_accent:?} contrast {cr:.2} < 4.5");
    }

    // Authentic WP8 Cyan defaults to white foreground.
    assert_eq!(Theme::dark(WpAccent::Cyan).on_accent(), white);

    // Custom bright and dark hexes achieve strong WCAG contrast.
    for hex in ["#FFFFFF", "#FFF000", "#80FF80", "#000000", "#112233", "#880022"] {
        let c = parse_hex_color(hex).unwrap();
        let on = on_accent_for(c);
        let cr = contrast_ratio(c, on);
        assert!(cr >= 4.5, "custom {hex} contrast {cr:.2} < 4.5");
    }
}

#[test]
fn nested_wp_scope_resolution_inherits_and_overrides() {
    let base = Theme::dark(WpAccent::Cyan);
    let outer = WpScope::over(
        None,
        Some(ThemeMode::Light),
        Some(WpAccent::Emerald),
        None,
        &ScopeTokens::new(),
    );
    let inner = WpScope::over(
        Some(outer.clone()),
        None,
        Some(WpAccent::Magenta),
        None,
        &ScopeTokens::new(),
    );

    let outer_resolved = outer.resolve_theme(&base);
    assert_eq!(outer_resolved.mode(), ThemeMode::Light);
    assert_eq!(outer_resolved.accent(), WpAccent::Emerald.hsla());

    let inner_resolved = inner.resolve_theme(&base);
    assert_eq!(inner_resolved.mode(), ThemeMode::Light);
    assert_eq!(inner_resolved.accent(), WpAccent::Magenta.hsla());

    // Base global theme remains untouched.
    assert_eq!(base.mode(), ThemeMode::Dark);
    assert_eq!(base.accent(), WpAccent::Cyan.hsla());
}

#[test]
fn wp78_semantic_colors_and_input_contrast_and_cjk_font_order() {
    let dark = Theme::dark(WpAccent::Cyan);
    let light = Theme::light(WpAccent::Cyan);

    // Authentic WP7/WP8 semantic colors in both dark and light modes.
    assert_eq!(dark.danger().to_hex(), "#E51400");
    assert_eq!(dark.warning().to_hex(), "#F09609");
    assert_eq!(dark.success().to_hex(), "#339933");
    assert_eq!(dark.info().to_hex(), "#1BA1E2");
    assert_eq!(light.danger().to_hex(), "#E51400");
    assert_eq!(light.warning().to_hex(), "#F09609");
    assert_eq!(light.success().to_hex(), "#339933");
    assert_eq!(light.info().to_hex(), "#1BA1E2");

    // Authentic WP7/WP8 dark TextBox: light idle block / pure white focus + pure black text.
    assert_eq!(dark.input_bg().to_hex(), "#FFFFFF");
    assert_eq!(dark.input_fg().to_hex(), "#000000");
    let fg_on_idle = contrast_ratio(dark.input_fg(), dark.input_idle());
    assert!(
        fg_on_idle >= 4.5,
        "dark input_fg on input_idle contrast {fg_on_idle:.2} < 4.5"
    );
    let fg_on_bg = contrast_ratio(dark.input_fg(), dark.input_bg());
    assert!(
        fg_on_bg >= 4.5,
        "dark input_fg on input_bg contrast {fg_on_bg:.2} < 4.5"
    );

    let body = nsh_wpui::foundation::typography::FONT_BODY;
    let wp_idx = body.find("Segoe WP").expect("FONT_BODY must contain Segoe WP");
    let open_idx = body.find("Open Sans").expect("FONT_BODY must contain Open Sans");
    assert!(
        wp_idx < open_idx,
        "Segoe WP ({wp_idx}) must precede Open Sans ({open_idx}) in FONT_BODY"
    );
    let sys_idx = body.find("system-ui").expect("FONT_BODY must contain system-ui");
    let noto_idx = body
        .find("Noto Sans CJK SC")
        .expect("FONT_BODY must contain Noto Sans CJK SC");
    assert!(
        sys_idx < noto_idx,
        "system-ui ({sys_idx}) must precede Noto Sans CJK SC ({noto_idx}) in FONT_BODY"
    );
}

#[test]
fn high_contrast_black_and_white_palettes_and_wcag_aaa() {
    let hc_black = Theme::high_contrast_black();
    assert_eq!(hc_black.mode(), ThemeMode::Dark);
    assert!(hc_black.is_high_contrast());
    assert_eq!(hc_black.background().to_hex(), "#000000");
    assert_eq!(hc_black.surface().to_hex(), "#000000");
    assert_eq!(hc_black.inset().to_hex(), "#000000");
    assert_eq!(hc_black.chrome().to_hex(), "#000000");
    assert_eq!(hc_black.foreground().to_hex(), "#FFFFFF");
    assert_eq!(hc_black.subtle().to_hex(), "#FFFFFF");
    assert_eq!(hc_black.dim().to_hex(), "#3FF23F");
    assert_eq!(hc_black.disabled().to_hex(), "#3FF23F");
    assert_eq!(hc_black.contrast_bg().to_hex(), "#FFFFFF");
    assert_eq!(hc_black.contrast_fg().to_hex(), "#000000");
    assert_eq!(hc_black.accent().to_hex(), "#FFFF00");
    assert_eq!(hc_black.on_accent().to_hex(), "#000000");
    assert_eq!(hc_black.border().to_hex(), "#FFFFFF");
    assert_eq!(hc_black.control_border().to_hex(), "#FFFFFF");
    assert_eq!(hc_black.input_bg().to_hex(), "#000000");
    assert_eq!(hc_black.input_idle().to_hex(), "#000000");
    assert_eq!(hc_black.input_idle_border().to_hex(), "#FFFFFF");
    assert_eq!(hc_black.input_fg().to_hex(), "#FFFFFF");
    assert_eq!(hc_black.danger().to_hex(), "#FF4040");
    assert_eq!(hc_black.warning().to_hex(), "#FFFF00");
    assert_eq!(hc_black.success().to_hex(), "#3FF23F");
    assert_eq!(hc_black.info().to_hex(), "#1AEBFF");
    assert!((hc_black.scrim().a - 0.92).abs() < 0.01);

    let hc_white = Theme::high_contrast_white();
    assert_eq!(hc_white.mode(), ThemeMode::Light);
    assert!(hc_white.is_high_contrast());
    assert_eq!(hc_white.background().to_hex(), "#FFFFFF");
    assert_eq!(hc_white.surface().to_hex(), "#FFFFFF");
    assert_eq!(hc_white.inset().to_hex(), "#FFFFFF");
    assert_eq!(hc_white.chrome().to_hex(), "#FFFFFF");
    assert_eq!(hc_white.foreground().to_hex(), "#000000");
    assert_eq!(hc_white.subtle().to_hex(), "#000000");
    assert_eq!(hc_white.dim().to_hex(), "#600000");
    assert_eq!(hc_white.disabled().to_hex(), "#600000");
    assert_eq!(hc_white.contrast_bg().to_hex(), "#000000");
    assert_eq!(hc_white.contrast_fg().to_hex(), "#FFFFFF");
    assert_eq!(hc_white.accent().to_hex(), "#00009F");
    assert_eq!(hc_white.on_accent().to_hex(), "#FFFFFF");
    assert_eq!(hc_white.border().to_hex(), "#000000");
    assert_eq!(hc_white.control_border().to_hex(), "#000000");
    assert_eq!(hc_white.input_bg().to_hex(), "#FFFFFF");
    assert_eq!(hc_white.input_idle().to_hex(), "#FFFFFF");
    assert_eq!(hc_white.input_idle_border().to_hex(), "#000000");
    assert_eq!(hc_white.input_fg().to_hex(), "#000000");
    assert_eq!(hc_white.danger().to_hex(), "#A00000");
    assert_eq!(hc_white.warning().to_hex(), "#604000");
    assert_eq!(hc_white.success().to_hex(), "#006000");
    assert_eq!(hc_white.info().to_hex(), "#00009F");
    assert!((hc_white.scrim().a - 0.92).abs() < 0.01);

    // Every Theme::new(mode, accent).with_high_contrast(true) meets WCAG AAA (>= 7:1)
    // and cleanly restores the original accent when toggled back to false.
    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        for &accent in WpAccent::ALL {
            let base = Theme::new(mode, accent);
            let hc = base.with_high_contrast(true);
            assert!(hc.is_high_contrast());
            for (label, a, b) in [
                ("fg/bg", hc.foreground(), hc.background()),
                ("subtle/bg", hc.subtle(), hc.background()),
                ("dim/bg", hc.dim(), hc.background()),
                ("disabled/bg", hc.disabled(), hc.background()),
                ("contrast", hc.contrast_fg(), hc.contrast_bg()),
                ("accent/bg", hc.accent(), hc.background()),
                ("on_accent/accent", hc.on_accent(), hc.accent()),
                ("border/bg", hc.border(), hc.background()),
                ("control_border/bg", hc.control_border(), hc.background()),
                ("input_fg/input_bg", hc.input_fg(), hc.input_bg()),
                ("input_fg/input_idle", hc.input_fg(), hc.input_idle()),
                ("warning/bg", hc.warning(), hc.background()),
                ("success/bg", hc.success(), hc.background()),
                ("info/bg", hc.info(), hc.background()),
            ] {
                let cr = contrast_ratio(a, b);
                assert!(
                    cr >= 7.0,
                    "{mode:?}/{accent:?} high-contrast `{label}` ratio {cr:.2} < 7.0"
                );
            }
            let restored = hc.with_high_contrast(false);
            assert!(!restored.is_high_contrast());
            assert_eq!(restored.accent(), base.accent());
            assert_eq!(restored.accent_preset(), Some(accent));
        }
    }

    // Light HC danger also exceeds 7:1.
    assert!(contrast_ratio(hc_white.danger(), hc_white.background()) >= 7.0);
}

#[test]
fn wp_era_presets_and_theme_builder() {
    assert_eq!(WpEra::default(), WpEra::Wp81);

    assert_eq!(WpEra::Wp7.start_columns(), 2);
    assert!(!WpEra::Wp7.supports_transparent_tiles());
    assert!(!WpEra::Wp7.supports_small_tiles());
    assert!(!WpEra::Wp7.supports_large_tiles());
    assert!(!WpEra::Wp7.supports_live_folders());
    assert_eq!(WpEra::Wp7.panorama_title_size(), 72.0);
    assert_eq!(WpEra::Wp7.default_accent(), WpAccent::Cyan);

    assert_eq!(WpEra::Wp8.start_columns(), 4);
    assert!(!WpEra::Wp8.supports_transparent_tiles());
    assert!(WpEra::Wp8.supports_small_tiles());
    assert!(!WpEra::Wp8.supports_large_tiles());
    assert!(!WpEra::Wp8.supports_live_folders());
    assert_eq!(WpEra::Wp8.panorama_title_size(), 96.0);
    assert_eq!(WpEra::Wp8.default_accent(), WpAccent::Cyan);

    assert_eq!(WpEra::Wp81.start_columns(), 6);
    assert!(WpEra::Wp81.supports_transparent_tiles());
    assert!(WpEra::Wp81.supports_small_tiles());
    assert!(WpEra::Wp81.supports_large_tiles());
    assert!(WpEra::Wp81.supports_live_folders());
    assert_eq!(WpEra::Wp81.panorama_title_size(), 96.0);
    assert_eq!(WpEra::Wp81.default_accent(), WpAccent::Cyan);

    let themed = Theme::dark(WpAccent::Emerald)
        .with_era(WpEra::Wp7)
        .with_high_contrast(true)
        .with_mode(ThemeMode::Light);
    assert_eq!(themed.mode(), ThemeMode::Light);
    assert_eq!(themed.era(), WpEra::Wp7);
    assert!(themed.is_high_contrast());

    let info = ThemeInfo::from(&themed);
    assert_eq!(info.mode, ThemeMode::Light);
    assert!(info.high_contrast);
    assert_eq!(info.era, WpEra::Wp7);
    assert_eq!(info.accent_hex, "#00009F");
}

#[test]
fn wp_scope_inherits_and_overrides_high_contrast_and_era() {
    let base = Theme::dark(WpAccent::Cyan);
    let outer = WpScope::over_with(
        None,
        Some(ThemeMode::Light),
        None,
        None,
        Some(true),
        Some(WpEra::Wp7),
        &ScopeTokens::new(),
    );
    let inner = WpScope::over_with(
        Some(outer.clone()),
        None,
        Some(WpAccent::Orange),
        None,
        None,
        Some(WpEra::Wp8),
        &ScopeTokens::new(),
    );

    let outer_theme = outer.resolve_theme(&base);
    assert_eq!(outer_theme.mode(), ThemeMode::Light);
    assert!(outer_theme.is_high_contrast());
    assert_eq!(outer_theme.era(), WpEra::Wp7);
    assert_eq!(outer_theme.accent().to_hex(), "#00009F");

    let inner_theme = inner.resolve_theme(&base);
    assert_eq!(inner_theme.mode(), ThemeMode::Light);
    assert!(inner_theme.is_high_contrast());
    assert_eq!(inner_theme.era(), WpEra::Wp8);

    // Explicitly turning off high contrast inside a high-contrast outer scope works.
    let reset_hc = WpScope::over_with(
        Some(outer),
        None,
        Some(WpAccent::Orange),
        None,
        Some(false),
        None,
        &ScopeTokens::new(),
    );
    let reset_theme = reset_hc.resolve_theme(&base);
    assert!(!reset_theme.is_high_contrast());
    assert_eq!(reset_theme.era(), WpEra::Wp7);
    assert_eq!(reset_theme.accent(), WpAccent::Orange.hsla());
}

#[derive(Debug, Clone, PartialEq, Props)]
struct ScopeProbeProps {
    label: Prop<SharedString>,
}

#[component]
fn ScopeProbe(props: ScopeProbeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view().child(text(move || {
        format!(
            "{}:hc={} era={:?} accent={}",
            props.label.get(),
            t.is_high_contrast(),
            t.era(),
            t.accent().dark.to_hex()
        )
    }))
}

#[component]
fn HighContrastEraScopeHarness() -> impl IntoElement {
    nsh_wpui::init();
    view()
        .size_full()
        .child(scope_probe().label("global"))
        .child(
            theme_scope()
                .high_contrast(Some(true))
                .era(Some(WpEra::Wp7))
                .child(scope_probe().label("scoped")),
        )
        .child(nsh_wpui::button("EnableGlobalHc").on_press(|| {
            set_high_contrast(true);
            set_era(WpEra::Wp8);
        }))
        .child(view().child(text(|| {
            format!("fn_hc={} fn_era={:?}", high_contrast(), active_era())
        })))
}

#[test]
fn theme_scope_and_global_high_contrast_era_are_reactive() {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(400.0), px(300.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<HighContrastEraScopeHarness>())
    };
    config.environment.os = nsh_core::platform::Os::Linux;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();

    app.wait_for("text:global:hc=false era=Wp81 accent=#1BA1E2")
        .unwrap();
    app.wait_for("text:scoped:hc=true era=Wp7 accent=#FFFF00")
        .unwrap();
    app.wait_for("text:fn_hc=false fn_era=Wp81").unwrap();

    app.press("role:button[EnableGlobalHc]").unwrap();
    app.wait_for("text:global:hc=true era=Wp8 accent=#FFFF00")
        .unwrap();
    app.wait_for("text:scoped:hc=true era=Wp7 accent=#FFFF00")
        .unwrap();
    app.wait_for("text:fn_hc=true fn_era=Wp8").unwrap();
}
