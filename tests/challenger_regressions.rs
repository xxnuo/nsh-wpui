//! Gate 2 Empirical Challenger regression & boundary probes for `nsh-wpui`.

use std::time::Duration;

use nsh_core::{Checked, Size as Viewport, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::{DragOptions, Headless};
use nsh_wpui::{
    self as wp, SelectItem, SliderValue, Theme, ThemeError, ThemeMode, Wp7Accent, WpAccent,
    contrast_ratio, tokens,
};

fn start<C: Component<Props = ()>>() -> Headless {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(960.0), px(760.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = Os::Linux;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

// ============================================================================
// 1. Slot-mode reopen & check/radio persistence (DropdownMenu & ContextMenu)
// ============================================================================

#[component]
fn SlotMenusPersistenceHarness() -> impl IntoElement {
    wp::init();

    let dd_check_count = signal(0_u32);
    let dd_check_val = signal(false);
    let dd_radio_val = signal(SharedString::from("a"));
    let dd_radio_count = signal(0_u32);

    let ctx_check_count = signal(0_u32);
    let ctx_check_val = signal(false);
    let ctx_radio_val = signal(SharedString::from("x"));
    let ctx_radio_count = signal(0_u32);

    view()
        .size_full()
        .p(px(24.0))
        .gap(px(16.0))
        .bg(move || tokens::background())
        .child(text(move || {
            format!(
                "dd:chk={}:{}:rad={}:{}",
                dd_check_val.get(),
                dd_check_count.get(),
                dd_radio_val.get(),
                dd_radio_count.get()
            )
        }))
        .child(text(move || {
            format!(
                "ctx:chk={}:{}:rad={}:{}",
                ctx_check_val.get(),
                ctx_check_count.get(),
                ctx_radio_val.get(),
                ctx_radio_count.get()
            )
        }))
        .child(
            wp::dropdown_menu()
                .trigger(wp::button("SlotDropdownTrigger"))
                .child(
                    wp::dropdown_menu_checkbox_item()
                        .label("DdSlotCheck")
                        .default_checked(false)
                        .on_checked_change(move |v: &bool| {
                            dd_check_val.set(*v);
                            dd_check_count.update(|n| *n += 1);
                        }),
                )
                .child(
                    wp::dropdown_menu_radio_group()
                        .default_value(Some(SharedString::from("a")))
                        .on_value_change(move |v: &SharedString| {
                            dd_radio_val.set(v.clone());
                            dd_radio_count.update(|n| *n += 1);
                        })
                        .child(wp::dropdown_menu_radio_item().value("a").label("DdRadioA"))
                        .child(wp::dropdown_menu_radio_item().value("b").label("DdRadioB")),
                )
                .child(wp::dropdown_menu_item().label("DdSlotClose")),
        )
        .child(
            wp::context_menu()
                .trigger(wp::button("SlotContextTrigger"))
                .child(
                    wp::context_menu_checkbox_item()
                        .label("CtxSlotCheck")
                        .default_checked(false)
                        .on_checked_change(move |v: &bool| {
                            ctx_check_val.set(*v);
                            ctx_check_count.update(|n| *n += 1);
                        }),
                )
                .child(
                    wp::context_menu_radio_group()
                        .default_value(Some(SharedString::from("x")))
                        .on_value_change(move |v: &SharedString| {
                            ctx_radio_val.set(v.clone());
                            ctx_radio_count.update(|n| *n += 1);
                        })
                        .child(wp::context_menu_radio_item().value("x").label("CtxRadioX"))
                        .child(wp::context_menu_radio_item().value("y").label("CtxRadioY")),
                )
                .child(wp::context_menu_item().label("CtxSlotClose")),
        )
}

#[test]
fn slot_mode_dropdown_menu_reopen_persists_check() {
    let mut app = start::<SlotMenusPersistenceHarness>();

    // Open slot-mode DropdownMenu -> toggle checkbox -> verify checked=true
    app.press("text:slotdropdowntrigger").unwrap();
    app.wait_for("text:ddslotcheck").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("role:menuitemcheckbox[ddslotcheck]"))
            .unwrap()
            .unwrap()
            .checked,
        Some(Checked::False)
    );
    app.press("text:ddslotcheck").unwrap();
    app.wait_for("text:dd:chk=true:1:rad=a:0").unwrap();

    // Close menu via regular item
    app.press("text:ddslotclose").unwrap();
    app.wait_for_gone("text:ddslotcheck", Duration::from_millis(500)).unwrap();

    // Reopen slot-mode DropdownMenu -> verify checkbox persists
    app.press("text:slotdropdowntrigger").unwrap();
    app.wait_for("text:ddslotcheck").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("role:menuitemcheckbox[ddslotcheck]"))
            .unwrap()
            .unwrap()
            .checked,
        Some(Checked::True),
        "DropdownMenu slot-mode checkbox should remain checked after close -> reopen"
    );

    // Toggle checkbox again -> should become false (2nd event)
    app.press("text:ddslotcheck").unwrap();
    app.wait_for("text:dd:chk=false:2:rad=a:0").unwrap();
}

#[test]
fn slot_mode_dropdown_menu_reopen_persists_radio() {
    let mut app = start::<SlotMenusPersistenceHarness>();

    // Open slot-mode DropdownMenu -> select radio B (closes menu)
    app.press("text:slotdropdowntrigger").unwrap();
    app.wait_for("text:ddradiob").unwrap();
    app.press("text:ddradiob").unwrap();
    app.wait_for("text:dd:chk=false:0:rad=b:1").unwrap();
    app.wait_for_gone("text:ddradiob", Duration::from_millis(500)).unwrap();

    // Reopen slot-mode DropdownMenu -> verify radio selection persists
    app.press("text:slotdropdowntrigger").unwrap();
    app.wait_for("text:ddradiob").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("role:menuitemradio[ddradiob]"))
            .unwrap()
            .unwrap()
            .checked,
        Some(Checked::True),
        "DropdownMenu slot-mode radio item B should remain checked after close -> reopen"
    );
    assert_eq!(
        app.screen()
            .accessibility(Some("role:menuitemradio[ddradioa]"))
            .unwrap()
            .unwrap()
            .checked,
        Some(Checked::False),
        "DropdownMenu slot-mode radio item A should be unchecked after reopen"
    );
}

#[test]
fn slot_mode_context_menu_reopen_persists_check() {
    let mut app = start::<SlotMenusPersistenceHarness>();

    // Open slot-mode ContextMenu via right-click -> toggle checkbox -> verify checked=true
    app.right_click("text:slotcontexttrigger").unwrap();
    app.wait_for("text:ctxslotcheck").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("role:menuitemcheckbox[ctxslotcheck]"))
            .unwrap()
            .unwrap()
            .checked,
        Some(Checked::False)
    );
    app.press("text:ctxslotcheck").unwrap();
    app.wait_for("text:ctx:chk=true:1:rad=x:0").unwrap();

    // Close menu via regular item
    app.press("text:ctxslotclose").unwrap();
    app.wait_for_gone("text:ctxslotcheck", Duration::from_millis(500)).unwrap();

    // Reopen slot-mode ContextMenu -> verify checkbox persists
    app.right_click("text:slotcontexttrigger").unwrap();
    app.wait_for("text:ctxslotcheck").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("role:menuitemcheckbox[ctxslotcheck]"))
            .unwrap()
            .unwrap()
            .checked,
        Some(Checked::True),
        "ContextMenu slot-mode checkbox should remain checked after close -> reopen"
    );

    // Toggle checkbox again -> should become false (2nd event)
    app.press("text:ctxslotcheck").unwrap();
    app.wait_for("text:ctx:chk=false:2:rad=x:0").unwrap();
}

#[test]
fn slot_mode_context_menu_reopen_persists_radio() {
    let mut app = start::<SlotMenusPersistenceHarness>();

    // Open slot-mode ContextMenu -> select radio Y (closes menu)
    app.right_click("text:slotcontexttrigger").unwrap();
    app.wait_for("text:ctxradioy").unwrap();
    app.press("text:ctxradioy").unwrap();
    app.wait_for("text:ctx:chk=false:0:rad=y:1").unwrap();
    app.wait_for_gone("text:ctxradioy", Duration::from_millis(500)).unwrap();

    // Reopen slot-mode ContextMenu -> verify radio selection persists
    app.right_click("text:slotcontexttrigger").unwrap();
    app.wait_for("text:ctxradioy").unwrap();
    assert_eq!(
        app.screen()
            .accessibility(Some("role:menuitemradio[ctxradioy]"))
            .unwrap()
            .unwrap()
            .checked,
        Some(Checked::True),
        "ContextMenu slot-mode radio item Y should remain checked after close -> reopen"
    );
    assert_eq!(
        app.screen()
            .accessibility(Some("role:menuitemradio[ctxradiox]"))
            .unwrap()
            .unwrap()
            .checked,
        Some(Checked::False),
        "ContextMenu slot-mode radio item X should be unchecked after reopen"
    );
}

// ============================================================================
// 2. Composable Command Escape while focused inside CommandInput
// ============================================================================

#[component]
fn ComposableCommandEscapeHarness() -> impl IntoElement {
    wp::init();

    let query = signal(SharedString::default());
    let query_events = signal(Vec::<String>::new());
    let cancel_count = signal(0_u32);
    let selected = signal(SharedString::from("none"));

    view()
        .size_full()
        .p(px(24.0))
        .gap(px(12.0))
        .bg(move || tokens::background())
        .child(text(move || {
            format!(
                "state:q=[{}]:cancel={}:sel={}:hist={}",
                query.get(),
                cancel_count.get(),
                selected.get(),
                query_events.with(|v| v.join("|"))
            )
        }))
        .child(
            wp::command()
                .on_query_change(move |q: &SharedString| {
                    query.set(q.clone());
                    query_events.update(|v| v.push(q.to_string()));
                })
                .on_cancel(move || cancel_count.update(|n| *n += 1))
                .on_select(move |id: &SharedString| selected.set(id.clone()))
                .child(wp::command_input().placeholder("FocusedCmdSearch"))
                .child(
                    wp::command_list()
                        .child(wp::command_empty().text("No commands"))
                        .child(wp::command_item().value("sync").label("Sync Now"))
                        .child(wp::command_item().value("lock").label("Lock Screen")),
                ),
        )
}

#[test]
fn composable_command_escape_while_focused_clears_query_then_emits_cancel() {
    let mut app = start::<ComposableCommandEscapeHarness>();

    app.wait_for("text:state:q=[]:cancel=0:sel=none:hist=").unwrap();

    // Focus CommandInput and type query
    app.type_text("text:FocusedCmdSearch", "sync").unwrap();
    app.wait_for("text:state:q=[sync]:cancel=0:sel=none:hist=s|sy|syn|sync")
        .unwrap();

    // First Escape while STILL focused inside CommandInput -> clears query (QueryChange("")), cancel stays 0
    app.press_key("Escape").unwrap();
    app.wait_for("text:state:q=[]:cancel=0:sel=none:hist=s|sy|syn|sync|")
        .unwrap();

    // Second Escape while STILL focused inside CommandInput (empty query) -> emits Cancel
    app.press_key("Escape").unwrap();
    app.wait_for("text:state:q=[]:cancel=1:sel=none:hist=s|sy|syn|sync|")
        .unwrap();
}

// ============================================================================
// 3. Theme hex validation & WCAG contrast across all 20 WP8 + 10 WP7 accents
// ============================================================================

#[test]
fn theme_hex_edge_validation_and_rgb_expansion() {
    // Invalid hex strings
    for bad in ["", "#12", "GGGGGG", "#12345", "#1234567", "1BA1E2", "#", "#xyz"] {
        assert!(
            matches!(
                Theme::with_accent_hex(ThemeMode::Dark, bad),
                Err(ThemeError::InvalidHex(_))
            ),
            "expected InvalidHex for `{bad}`"
        );
    }

    // Valid #RGB and #RRGGBB (including lowercase and surrounding whitespace)
    assert_eq!(
        Theme::with_accent_hex(ThemeMode::Dark, "#0af")
            .unwrap()
            .accent()
            .to_hex(),
        "#00AAFF"
    );
    assert_eq!(
        Theme::with_accent_hex(ThemeMode::Light, " #f0a ")
            .unwrap()
            .accent()
            .to_hex(),
        "#FF00AA"
    );
    assert_eq!(
        Theme::with_accent_hex(ThemeMode::Dark, "#1ba1e2")
            .unwrap()
            .accent()
            .to_hex(),
        "#1BA1E2"
    );
}

#[test]
fn theme_wcag_aa_contrast_all_20_wp8_and_10_wp7_accents() {
    // Authentic Windows Phone luminance split (`src/theme.rs`):
    // - bright accents (`luminance > 0.35`, e.g. Yellow/Lime/Amber/Pink): `#000000` with `>= 4.5:1`
    // - medium/dark accents (`luminance <= 0.35`, including default Cyan `#1BA1E2`): `#FFFFFF`
    //   with `>= 4.5:1` for dark accents (`luminance <= 0.183`) and `>= 2.8:1` for medium brand accents.
    let check = |label: &str, t: Theme| {
        let lum = t.accent().luminance();
        let on = t.on_accent().to_hex();
        let cr = contrast_ratio(t.accent(), t.on_accent());
        if lum > 0.35 {
            assert_eq!(on, "#000000", "{label} (lum={lum:.4}) should use #000000");
            assert!(cr >= 4.5, "{label} contrast {cr:.2} < 4.5");
        } else {
            assert_eq!(on, "#FFFFFF", "{label} (lum={lum:.4}) should use #FFFFFF");
            let min_cr = if lum <= 0.183 { 4.5 } else { 2.8 };
            assert!(
                cr >= min_cr,
                "{label} (lum={lum:.4}) contrast {cr:.2} < {min_cr:.1}"
            );
        }
    };

    for accent in WpAccent::ALL {
        check(&format!("WP8::{accent:?}"), Theme::dark(*accent));
    }
    for wp7 in Wp7Accent::ALL {
        check(
            &format!("WP7::{wp7:?}"),
            Theme::with_wp7_accent(ThemeMode::Dark, *wp7),
        );
    }
}

// ============================================================================
// 4. Slider clamping & boundary (min == max, step rounding) + NumberInput clamping
// ============================================================================

#[component]
fn SliderAndNumberBoundsHarness() -> impl IntoElement {
    wp::init();

    let eq_val = signal(SliderValue::Single(50.0));
    let eq_events = signal(0_u32);
    let step_val = signal(SliderValue::Single(10.0));
    let num_val = signal(Some(15.0_f64));
    let num_events = signal(0_u32);

    view()
        .size_full()
        .p(px(24.0))
        .gap(px(12.0))
        .bg(move || tokens::background())
        .child(text(move || {
            format!("eq={:?}:n={}", eq_val.get(), eq_events.get())
        }))
        .child(text(move || format!("step={:?}", step_val.get())))
        .child(text(move || {
            format!("num={:?}", num_val.get())
        }))
        .child(text(move || {
            format!("num_n={}", num_events.get())
        }))
        .child(
            wp::slider()
                .accessibility_label("EqualBoundsSlider")
                .value(move || Some(eq_val.get()))
                .min(50.0)
                .max(50.0)
                .step(5.0)
                .show_value(true)
                .on_change(move |v: &SliderValue| {
                    eq_val.set(*v);
                    eq_events.update(|n| *n += 1);
                }),
        )
        .child(
            wp::slider()
                .accessibility_label("SteppedSlider")
                .value(move || Some(step_val.get()))
                .min(0.0)
                .max(100.0)
                .step(10.0)
                .show_value(true)
                .on_change(move |v: &SliderValue| step_val.set(*v)),
        )
        .child(
            wp::number_input()
                .accessibility_label("BoundedNumber")
                .value(move || num_val.get())
                .min(Some(10.0))
                .max(Some(20.0))
                .step(5.0)
                .on_change(move |v: &Option<f64>| {
                    num_val.set(*v);
                    num_events.update(|n| *n += 1);
                }),
        )
}

#[test]
fn slider_equal_bounds_step_rounding_and_number_input_clamping() {
    let mut app = start::<SliderAndNumberBoundsHarness>();

    // min == max slider should not panic or produce NaN on drag or keyboard
    app.wait_for("text:50").unwrap();
    app.drag(
        "label:EqualBoundsSlider",
        Point::new(px(100.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.press_key("Tab").unwrap();
    app.press_key("ArrowRight").unwrap();
    app.press_key("End").unwrap();
    app.press_key("Home").unwrap();
    // Value must stay finite and == 50.0
    assert!(
        !app.shows("NaN"),
        "Slider produced NaN when min == max"
    );
    app.wait_for("text:eq=Single(50.0):n=0").unwrap();

    // Stepped slider: Tab to focus SteppedSlider thumb, ArrowRight increments by step (10 -> 20), Home -> 0, End -> 100
    app.press_key("Tab").unwrap();
    app.press_key("ArrowRight").unwrap();
    app.wait_for("text:step=Single(20.0)").unwrap();
    app.press_key("End").unwrap();
    app.wait_for("text:step=Single(100.0)").unwrap();
    app.press_key("ArrowRight").unwrap();
    app.wait_for("text:step=Single(100.0)").unwrap();
    app.press_key("Home").unwrap();
    app.wait_for("text:step=Single(0.0)").unwrap();
    app.press_key("ArrowLeft").unwrap();
    app.wait_for("text:step=Single(0.0)").unwrap();

    // Drag SteppedSlider by arbitrary non-step pixel delta -> must snap to multiple of 10.0
    app.drag(
        "label:SteppedSlider",
        Point::new(px(37.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(30)).unwrap();
    let snapped = match step_val_check(&app) {
        Some(v) => v,
        None => panic!("SteppedSlider value text missing"),
    };
    assert!(
        (snapped % 10.0).abs() < 1e-6 && (0.0..=100.0).contains(&snapped),
        "SteppedSlider value {snapped} is not rounded to step=10 within [0,100]"
    );

    // NumberInput min=10 max=20 step=5 starting at 15:
    // Tab from SteppedSlider to BoundedNumber, increment with ArrowUp -> 20, ArrowUp again -> clamped at 20
    app.wait_for("text:num=Some(15.0)").unwrap();
    app.wait_for("text:num_n=0").unwrap();
    app.press_key("Tab").unwrap();
    app.press_key("ArrowUp").unwrap();
    app.wait_for("text:num=Some(20.0)").unwrap();
    app.wait_for("text:num_n=1").unwrap();
    app.press_key("ArrowUp").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    app.wait_for("text:num=Some(20.0)").unwrap();
    app.wait_for("text:num_n=1").unwrap();

    // Decrement twice with ArrowDown -> 15 -> 10, ArrowDown again -> clamped at 10
    app.press_key("ArrowDown").unwrap();
    app.wait_for("text:num=Some(15.0)").unwrap();
    app.wait_for("text:num_n=2").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.wait_for("text:num=Some(10.0)").unwrap();
    app.wait_for("text:num_n=3").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    app.wait_for("text:num=Some(10.0)").unwrap();
    app.wait_for("text:num_n=3").unwrap();

    // Typing out-of-range values -> clamps to max=20 / min=10 on submit
    app.clear("role:spinbutton[BoundedNumber]").unwrap();
    app.type_text("role:spinbutton[BoundedNumber]", "999").unwrap();
    app.submit("role:spinbutton[BoundedNumber]").unwrap();
    app.wait_for("text:num=Some(20.0)").unwrap();

    app.clear("role:spinbutton[BoundedNumber]").unwrap();
    app.type_text("role:spinbutton[BoundedNumber]", "-50").unwrap();
    app.submit("role:spinbutton[BoundedNumber]").unwrap();
    app.wait_for("text:num=Some(10.0)").unwrap();
}

fn step_val_check(app: &Headless) -> Option<f64> {
    for t in app.screen().texts() {
        if let Some(rest) = t.strip_prefix("step=Single(")
            && let Some(num) = rest.strip_suffix(')')
        {
            return num.parse::<f64>().ok();
        }
    }
    None
}

// ============================================================================
// 5. Select / ListPicker boundary (<=5 inline vs >5 full-screen mode)
// ============================================================================

#[component]
fn SelectBoundaryHarness() -> impl IntoElement {
    wp::init();

    let items_5: Vec<SelectItem> = (1..=5)
        .map(|i| SelectItem::new(format!("v{i}"), format!("Opt5-{i}")))
        .collect();
    let items_6: Vec<SelectItem> = (1..=6)
        .map(|i| SelectItem::new(format!("w{i}"), format!("Opt6-{i}")))
        .collect();

    let val_5 = signal(Some(SharedString::from("v1")));
    let val_6 = signal(Some(SharedString::from("w1")));

    view()
        .size_full()
        .p(px(24.0))
        .gap(px(16.0))
        .bg(move || tokens::background())
        .child(text(move || format!("s5={}", val_5.get().unwrap_or_default())))
        .child(text(move || format!("s6={}", val_6.get().unwrap_or_default())))
        .child(
            wp::list_picker(items_5)
                .label("PickerFive")
                .value(move || val_5.get())
                .on_change(move |v: &Option<SharedString>| val_5.set(v.clone())),
        )
        .child(
            wp::list_picker(items_6)
                .label("PickerSix")
                .value(move || val_6.get())
                .on_change(move |v: &Option<SharedString>| val_6.set(v.clone())),
        )
}

#[test]
fn select_list_picker_boundary_five_inline_vs_six_fullscreen() {
    let mut app = start::<SelectBoundaryHarness>();

    // <=5 items: opens inline dropdown (no full-screen Cancel button)
    app.press("role:combobox[PickerFive]").unwrap();
    app.wait_for("role:option[Opt5-5]").unwrap();
    assert!(
        !app.screen().matches("role:button[Cancel]").unwrap(),
        "5 items should open inline dropdown, not full-screen overlay"
    );
    app.press("role:option[Opt5-5]").unwrap();
    app.wait_for("text:s5=v5").unwrap();
    app.wait_for_gone("role:option[Opt5-5]", Duration::from_millis(500))
        .unwrap();

    // >5 items (6 items): opens full-screen Metro overlay with Cancel AppBar button
    app.press("role:combobox[PickerSix]").unwrap();
    app.wait_for("role:button[Cancel]").unwrap();
    app.wait_for("text:Opt6-6").unwrap();
    // Cancel closes without changing selection
    app.press("role:button[Cancel]").unwrap();
    app.wait_for_gone("role:button[Cancel]", Duration::from_millis(500))
        .unwrap();
    app.wait_for("text:s6=w1").unwrap();

    // Reopen 6-item picker and select Opt6-6
    app.press("role:combobox[PickerSix]").unwrap();
    app.wait_for("role:button[Cancel]").unwrap();
    app.press("text:Opt6-6").unwrap();
    app.wait_for_gone("role:button[Cancel]", Duration::from_millis(500))
        .unwrap();
    app.wait_for("text:s6=w6").unwrap();
}

// ============================================================================
// 6. Rapid Theme switches + nested ThemeScope inside ThemeScope
// ============================================================================

#[derive(Clone, PartialEq, Props)]
struct NestedProbeProps {
    id: SharedString,
}

#[component]
fn NestedProbe(props: NestedProbeProps) -> impl IntoElement {
    view()
        .test_id(&props.id)
        .p(px(6.0))
        .bg(move || tokens::background())
        .child(
            view()
                .test_id(&format!("{}-acc", props.id))
                .w(px(20.0))
                .h(px(12.0))
                .bg(move || tokens::accent()),
        )
        .child(wp::button(format!("btn-{}", props.id)))
}

#[component]
fn NestedThemeScopesHarness() -> impl IntoElement {
    wp::init_with(ThemeMode::Dark, WpAccent::Cyan);

    view()
        .size_full()
        .p(px(16.0))
        .gap(px(10.0))
        .bg(move || tokens::background())
        .child(nested_probe().id("global"))
        .child(
            wp::theme_scope()
                .mode(Some(ThemeMode::Light))
                .accent(Some(WpAccent::Emerald))
                .child(nested_probe().id("outer"))
                .child(
                    // Inner scope overrides accent only -> should inherit Light mode from outer!
                    wp::theme_scope()
                        .accent(Some(WpAccent::Magenta))
                        .child(nested_probe().id("inner-accent")),
                )
                .child(
                    // Inner scope overrides mode only -> should inherit Emerald accent from outer!
                    wp::theme_scope()
                        .mode(Some(ThemeMode::Dark))
                        .child(nested_probe().id("inner-mode")),
                ),
        )
        .child(
            wp::button("StepLightRed")
                .on_press(|| Theme::light(WpAccent::Red).apply()),
        )
        .child(
            wp::button("StepDarkYellow")
                .on_press(|| Theme::dark(WpAccent::Yellow).apply()),
        )
        .child(
            wp::button("StepLightCobalt")
                .on_press(|| Theme::light(WpAccent::Cobalt).apply()),
        )
        .child(
            wp::button("StepDarkViolet")
                .on_press(|| Theme::dark(WpAccent::Violet).apply()),
        )
        .child(
            wp::button("StepCustomHex")
                .on_press(|| {
                    Theme::with_accent_hex(ThemeMode::Light, "#12AB34")
                        .unwrap()
                        .apply()
                }),
        )
}

#[test]
fn rapid_theme_switches_and_nested_theme_scope_inheritance() {
    let mut app = start::<NestedThemeScopesHarness>();

    let bg = |app: &Headless, id: &str| {
        app.screen()
            .view_style(&format!("id:{id}"))
            .unwrap()
            .unwrap()
            .background_color
    };
    let acc = |app: &Headless, id: &str| {
        app.screen()
            .view_style(&format!("id:{id}-acc"))
            .unwrap()
            .unwrap()
            .background_color
    };

    // Initial state:
    // global: Dark (#000000) + Cyan (#1BA1E2)
    // outer: Light (#FFFFFF) + Emerald (#008A00)
    // inner-accent: inherits Light (#FFFFFF) + overrides Magenta (#D80073)
    // inner-mode: overrides Dark (#000000) + inherits Emerald (#008A00)
    assert_eq!(bg(&app, "global"), Some(0x000000ff));
    assert_eq!(acc(&app, "global"), Some(0x1ba1e2ff));
    assert_eq!(bg(&app, "outer"), Some(0xffffffff));
    assert_eq!(acc(&app, "outer"), Some(0x008a00ff));
    assert_eq!(bg(&app, "inner-accent"), Some(0xffffffff));
    assert_eq!(acc(&app, "inner-accent"), Some(0xd80073ff));
    assert_eq!(bg(&app, "inner-mode"), Some(0x000000ff));
    assert_eq!(acc(&app, "inner-mode"), Some(0x008a00ff));

    // Rapid sequence of global theme + accent transitions
    let steps = [
        ("StepLightRed", 0xffffffff_u32, 0xe51400ff_u32),
        ("StepDarkYellow", 0x000000ff_u32, 0xe3c800ff_u32),
        ("StepLightCobalt", 0xffffffff_u32, 0x0050efff_u32),
        ("StepDarkViolet", 0x000000ff_u32, 0xaa00ffff_u32),
        ("StepCustomHex", 0xffffffff_u32, 0x12ab34ff_u32),
    ];

    for (btn, exp_bg, exp_acc) in steps {
        app.press(&format!("role:button[{btn}]")).unwrap();
        app.wait(Duration::from_millis(16)).unwrap();

        assert_eq!(bg(&app, "global"), Some(exp_bg), "global bg mismatch on {btn}");
        assert_eq!(acc(&app, "global"), Some(exp_acc), "global acc mismatch on {btn}");

        // Nested scopes must stay completely isolated across every rapid global switch
        assert_eq!(bg(&app, "outer"), Some(0xffffffff), "outer bg leaked on {btn}");
        assert_eq!(acc(&app, "outer"), Some(0x008a00ff), "outer acc leaked on {btn}");
        assert_eq!(bg(&app, "inner-accent"), Some(0xffffffff), "inner-accent bg leaked on {btn}");
        assert_eq!(acc(&app, "inner-accent"), Some(0xd80073ff), "inner-accent acc leaked on {btn}");
        assert_eq!(bg(&app, "inner-mode"), Some(0x000000ff), "inner-mode bg leaked on {btn}");
        assert_eq!(acc(&app, "inner-mode"), Some(0x008a00ff), "inner-mode acc leaked on {btn}");
    }
}

// ============================================================================
// 7. loops_paused lifecycle toggle with PerformanceProgressBar & ProgressRing
// ============================================================================

#[component]
fn LoopsPausedHarness() -> impl IntoElement {
    wp::init();
    let paused = signal(false);
    wp::set_loops_paused(move || paused.get());

    view()
        .size_full()
        .p(px(24.0))
        .gap(px(12.0))
        .bg(move || tokens::background())
        .child(text(move || {
            format!("paused={}:fn={}", paused.get(), wp::loops_paused())
        }))
        .child(wp::performance_progress_bar().active(true).accessibility_label("PerfBar"))
        .child(wp::progress_ring().active(true).accessibility_label("WaitRing"))
        .child(
            wp::button("TogglePause")
                .on_press(move || paused.update(|p| *p = !*p)),
        )
}

#[test]
fn loops_paused_toggle_while_progress_indicators_mounted() {
    let mut app = start::<LoopsPausedHarness>();

    app.wait_for("text:paused=false:fn=false").unwrap();
    assert!(app.screen().matches("role:progressbar[PerfBar]").unwrap());
    assert!(app.screen().matches("role:progressbar[WaitRing]").unwrap());

    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[TogglePause]").unwrap();
    app.wait_for("text:paused=true:fn=true").unwrap();

    app.wait(Duration::from_millis(80)).unwrap();
    app.press("role:button[TogglePause]").unwrap();
    app.wait_for("text:paused=false:fn=false").unwrap();

    app.wait(Duration::from_millis(80)).unwrap();
    assert!(app.screen().matches("role:progressbar[PerfBar]").unwrap());
    assert!(app.screen().matches("role:progressbar[WaitRing]").unwrap());

    // Restore clean non-paused state for any subsequent process-local checks
    wp::set_loops_paused(|| false);
}
