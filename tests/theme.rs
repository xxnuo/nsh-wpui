//! Theme generation (`themes/wpui.json`), accent derivation, and WCAG contrast tests.

use nsh_core::color::rgb;
use nsh_wpui::{
    ScopeTokens, Theme, ThemeError, ThemeMode, Wp7Accent, WpAccent, WpScope, contrast_ratio,
    derive_accent_dark, derive_accent_light, on_accent_for, parse_hex_color,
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
