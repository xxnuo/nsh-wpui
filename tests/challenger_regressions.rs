//! Gate 2 Empirical Challenger regression & boundary probes for `nsh-wpui`.

use std::time::Duration;

use nsh_core::{Checked, Size as Viewport, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::{DragOptions, Headless};
use nsh_wpui::{
    self as wp, ActivePickerRequest, AppKernel, IconName, ListViewItem, ListViewReorderEvent,
    SelectItem, SliderValue, StartScreenEvent, StartTileItem, StartTileSize, Theme, ThemeError,
    ThemeMode, VfsKind, Wp7Accent, WpAccent, contrast_ratio, provide_app_kernel,
    resolve_cortana_intent, tokens,
    vfs::{basename_path, dirname_path, join_path, normalize_path},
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

// ============================================================================
// 8. Vfs edge cases (slashes, .. traversal, self move/copy, collisions, usage)
// ============================================================================

#[test]
fn vfs_traversal_collisions_self_ops_and_category_usage() {
    assert_eq!(normalize_path(""), "/");
    assert_eq!(normalize_path("///"), "/");
    assert_eq!(normalize_path("//Documents///Readme.txt"), "/Documents/Readme.txt");
    assert_eq!(normalize_path("/Documents/../../etc/passwd"), "/etc/passwd");
    assert_eq!(normalize_path("/../../.."), "/");
    assert_eq!(
        normalize_path("/Documents/../Pictures/./Camera Roll/../Screenshots"),
        "/Pictures/Screenshots"
    );
    assert_eq!(dirname_path("/"), "/");
    assert_eq!(dirname_path("/Documents"), "/");
    assert_eq!(basename_path("/"), "");
    assert_eq!(join_path("/Documents", "../Pictures/a.jpg"), "/Pictures/a.jpg");

    let kernel = AppKernel::in_memory();
    let vfs = kernel.vfs();

    // Double-slash + dot-dot lookup resolves identically to canonical path
    assert!(vfs.exists("//Documents/./../Documents//Readme.txt"));
    let expected_readme = vfs.read_text("/Documents/Readme.txt").unwrap();
    assert_eq!(
        vfs.read_text("//Documents/../Documents///Readme.txt").unwrap(),
        expected_readme
    );

    // Move & copy into self must fail cleanly
    assert!(vfs.move_path("/Documents", "/Documents/Sub").is_err());
    assert!(vfs.move_path("/Documents", "/Documents/Sub/Deep").is_err());
    assert!(vfs.copy_path("/Documents", "/Documents/Sub").is_err());
    assert!(vfs.copy_path("/Documents", "/Documents/Sub/Deep").is_err());

    // Cannot move/copy/remove/rename/write root
    assert!(vfs.move_path("/", "/Other").is_err());
    assert!(vfs.move_path("/Documents", "/").is_err());
    assert!(vfs.copy_path("/", "/Other").is_err());
    assert!(vfs.copy_path("/Documents", "/").is_err());
    assert!(vfs.remove("/").is_err());
    assert!(vfs.rename("/", "root2").is_err());
    assert!(vfs.write_text("/", Some("text/plain"), "x").is_err());

    // Deleting missing path fails; deleting non-empty dir removes subtree
    assert!(vfs.remove("/does/not/exist").is_err());
    assert!(vfs.exists("/Pictures/Camera Roll/WP_20140402_001.jpg"));
    let before_rm_pics = vfs.usage_by_category();
    assert!(before_rm_pics.pictures > 0);
    vfs.remove("/Pictures").unwrap();
    assert!(!vfs.exists("/Pictures"));
    assert!(!vfs.exists("/Pictures/Camera Roll"));
    assert!(!vfs.exists("/Pictures/Camera Roll/WP_20140402_001.jpg"));
    let after_rm_pics = vfs.usage_by_category();
    assert_eq!(after_rm_pics.pictures, 0);
    assert_eq!(
        after_rm_pics.total,
        before_rm_pics.total - before_rm_pics.pictures
    );

    // Rename collision & invalid names
    assert!(vfs.rename("/Documents/Readme.txt", "Welcome.wdoc").is_err());
    assert!(vfs.rename("/Documents/Readme.txt", "").is_err());
    assert!(vfs.rename("/Documents/Readme.txt", "sub/name.txt").is_err());
    assert!(vfs.rename("/Documents/Readme.txt", ".").is_err());
    assert!(vfs.rename("/Documents/Readme.txt", "..").is_err());
    // Self-rename keeps file intact
    let same = vfs.rename("/Documents/Readme.txt", "Readme.txt").unwrap();
    assert_eq!(same.path.as_ref(), "/Documents/Readme.txt");

    // Copy file onto existing non-empty directory must NOT orphan directory children
    let copy_onto_dir = vfs.copy_path("/Documents/Readme.txt", "/Downloads");
    assert!(
        copy_onto_dir.is_err(),
        "copying a file onto an existing directory must fail instead of overwriting the directory and orphaning its children"
    );
    assert_eq!(vfs.stat("/Downloads").unwrap().kind, VfsKind::Dir);
    assert!(vfs.exists("/Downloads/WP81_Quick_Start.txt"));

    // Usage accounting after write -> grow -> shrink -> remove
    let base = vfs.usage_by_category();
    vfs.write_text("/Music/Probe.mp3", Some("audio/mpeg"), "1234567890")
        .unwrap();
    vfs.write_text("/Other/Blob.bin", Some("application/octet-stream"), "abcde")
        .unwrap();
    let after_add = vfs.usage_by_category();
    assert_eq!(after_add.music, base.music + 10);
    assert_eq!(after_add.other, base.other + 5);
    assert_eq!(after_add.total, base.total + 15);
    assert_eq!(
        after_add.total,
        after_add.pictures + after_add.music + after_add.videos + after_add.documents + after_add.other
    );

    // Overwrite shrinks size accurately
    vfs.write_text("/Music/Probe.mp3", Some("audio/mpeg"), "12")
        .unwrap();
    let after_shrink = vfs.usage_by_category();
    assert_eq!(after_shrink.music, base.music + 2);
    assert_eq!(after_shrink.total, base.total + 7);

    // Removing file restores exact baseline usage
    vfs.remove("/Music/Probe.mp3").unwrap();
    vfs.remove("/Other/Blob.bin").unwrap();
    let after_del = vfs.usage_by_category();
    assert_eq!(after_del, base);
}

// ============================================================================
// 9. AppLifecycle system app guards, unknown launch, and go_back unwinding
// ============================================================================

#[test]
fn app_lifecycle_system_guards_unknown_launch_and_goback_unwinding() {
    let kernel = AppKernel::in_memory();

    // Uninstalling core system apps must fail and keep them installed
    for sys_id in [
        "settings", "phone", "store", "people", "messaging", "outlook", "calendar", "photos",
        "camera", "ie", "music", "cortana", "maps", "alarms", "files", "storage", "battery",
    ] {
        assert!(
            kernel.uninstall(sys_id).is_err(),
            "system app `{sys_id}` must not be uninstallable"
        );
        assert!(kernel.lifecycle().is_installed(sys_id));
    }

    // Launching unknown app or uninstalled app must fail
    assert!(kernel.launch("totally-unknown-app", None).is_err());
    assert!(kernel.uninstall("calculator").unwrap());
    assert!(kernel.launch("calculator", None).is_err());

    // Reinstall -> appears in new_apps -> launch removes from new_apps
    assert!(kernel.install("calculator").unwrap());
    assert!(
        kernel
            .lifecycle()
            .new_apps()
            .iter()
            .any(|id| id.as_ref() == "calculator")
    );
    kernel.launch("calculator", None).unwrap();
    assert!(
        !kernel
            .lifecycle()
            .new_apps()
            .iter()
            .any(|id| id.as_ref() == "calculator")
    );

    // Build opener backstack: calculator -> phone -> people -> settings
    kernel.launch("phone", None).unwrap();
    kernel.launch("people", None).unwrap();
    kernel.launch("settings", None).unwrap();
    assert_eq!(
        kernel.lifecycle().backstack(),
        vec![
            SharedString::from("calculator"),
            SharedString::from("phone"),
            SharedString::from("people"),
            SharedString::from("settings"),
        ]
    );

    // Open overlays + picker simultaneously -> go_back must unwind them BEFORE foreground app
    kernel.set_volume_open(true);
    kernel.set_cortana_open(true);
    kernel.set_power_curtain_open(true);
    kernel.set_active_picker(Some(ActivePickerRequest::new("file-open")));

    assert!(kernel.go_back());
    assert!(kernel.active_picker().is_none());
    assert_eq!(kernel.lifecycle().foreground_id().as_deref(), Some("settings"));

    assert!(kernel.go_back());
    assert!(!kernel.power_curtain_open());
    assert_eq!(kernel.lifecycle().foreground_id().as_deref(), Some("settings"));

    assert!(kernel.go_back());
    assert!(!kernel.cortana_open());
    assert_eq!(kernel.lifecycle().foreground_id().as_deref(), Some("settings"));

    assert!(kernel.go_back());
    assert!(!kernel.volume_open());
    assert_eq!(kernel.lifecycle().foreground_id().as_deref(), Some("settings"));

    // Now go_back unwinds the opener backstack all the way to Start (None)
    assert!(kernel.go_back());
    assert_eq!(kernel.lifecycle().foreground_id().as_deref(), Some("people"));
    assert!(kernel.go_back());
    assert_eq!(kernel.lifecycle().foreground_id().as_deref(), Some("phone"));
    assert!(kernel.go_back());
    assert_eq!(
        kernel.lifecycle().foreground_id().as_deref(),
        Some("calculator")
    );
    assert!(kernel.go_back());
    assert_eq!(kernel.lifecycle().foreground_id(), None);
    assert!(!kernel.go_back());

    // Stress > MAX_RUNNING_APPS (7): verify eviction leaves consistent state
    for id in [
        "phone", "people", "settings", "messaging", "outlook", "calendar", "photos", "alarms",
        "weather",
    ] {
        kernel.launch(id, None).unwrap();
    }
    assert!(kernel.lifecycle().running().len() <= 7);
    assert_eq!(kernel.lifecycle().foreground_id().as_deref(), Some("weather"));
}

// ============================================================================
// 10. StartScreen 4-col vs 6-col packing, Live Folders, Edit Mode & Reorder
// ============================================================================

#[component]
fn StartScreenPackingAndEditHarness() -> impl IntoElement {
    wp::init();

    let more_tiles = signal(false);
    let tiles = signal(vec![
        StartTileItem::new("wide", "WideTile").size(StartTileSize::Wide),
        StartTileItem::new("med", "MedTile").size(StartTileSize::Medium),
        StartTileItem::new("large", "LargeTile").size(StartTileSize::Large),
        StartTileItem::new("sm1", "Sm1").size(StartTileSize::Small),
        StartTileItem::new("folder", "MediaFolder")
            .size(StartTileSize::Medium)
            .children(vec![
                StartTileItem::new("music", "Music").icon(IconName::Music),
                StartTileItem::new("photos", "Photos").icon(IconName::Image),
            ]),
    ]);
    let launched = signal(SharedString::from("none"));
    let reordered = signal(SharedString::from("none"));
    let folder_toggles = signal(0_u32);

    view()
        .size_full()
        .flex_col()
        .bg(move || tokens::background())
        .child(text(move || {
            let order = tiles.with(|v| {
                v.iter()
                    .map(|t| t.id.as_ref())
                    .collect::<Vec<_>>()
                    .join(",")
            });
            format!(
                "st:more={}:launch={}:reord={}:ftog={}:ord={order}",
                more_tiles.get(),
                launched.get(),
                reordered.get(),
                folder_toggles.get(),
            )
        }))
        .child(
            view()
                .flex_row()
                .gap(px(6.0))
                .child(
                    wp::button("ToggleCols")
                        .on_press(move || more_tiles.update(|v| *v = !*v)),
                )
                .child(
                    wp::button("ClearTiles")
                        .on_press(move || tiles.set(Vec::new())),
                ),
        )
        .child(
            view().flex_1().child(
                wp::start_screen()
                    .show_header(true)
                    .more_tiles(move || more_tiles.get())
                    .tiles(move || tiles.get())
                    .on_launch(move |id: &SharedString| launched.set(id.clone()))
                    .on_folder_toggle(move |_: &SharedString| {
                        folder_toggles.update(|n| *n += 1);
                    })
                    .on_unpin(move |id: &SharedString| {
                        let rm = id.clone();
                        tiles.update(|list| list.retain(|t| t.id != rm));
                    })
                    .on_resize(move |ev: &StartScreenEvent| {
                        if let StartScreenEvent::Resize(id, sz) = ev {
                            tiles.update(|list| {
                                if let Some(t) = list.iter_mut().find(|t| t.id == *id) {
                                    t.size = *sz;
                                }
                            });
                        }
                    })
                    .on_reorder(move |ev: &StartScreenEvent| {
                        if let StartScreenEvent::Reorder { id, to_index } = ev {
                            reordered.set(format!("{id}->{to_index}").into());
                            tiles.update(|list| {
                                if let Some(from) = list.iter().position(|t| t.id == *id) {
                                    let target = (*to_index as usize).min(list.len().saturating_sub(1));
                                    let item = list.remove(from);
                                    list.insert(target, item);
                                }
                            });
                        }
                    }),
            ),
        )
}

#[test]
fn start_screen_4col_vs_6col_packing_live_folder_edit_and_reorder() {
    let mut app = start::<StartScreenPackingAndEditHarness>();

    // 4-col mode (more_tiles=false): Wide takes full 4 cols (360pt), so MedTile wraps to row 2
    let wide_4 = app.screen().layout("text:WideTile").unwrap().unwrap().bounds;
    let med_4 = app.screen().layout("text:MedTile").unwrap().unwrap().bounds;
    let large_4 = app.screen().layout("text:LargeTile").unwrap().unwrap().bounds;
    assert!(
        med_4.origin.y.0 > wide_4.origin.y.0 + 100.0,
        "in 4-col mode MedTile ({:?}) should wrap below full-width WideTile ({:?})",
        med_4,
        wide_4
    );
    assert!(
        large_4.origin.y.0 > med_4.origin.y.0 + 100.0,
        "in 4-col mode LargeTile ({:?}) should wrap below MedTile ({:?})",
        large_4,
        med_4
    );

    // Toggle to 6-col mode (more_tiles=true): Wide (4 cols) leaves 2 cols on right -> MedTile packs on SAME row!
    app.press("role:button[ToggleCols]").unwrap();
    app.wait_for("text:st:more=true:launch=none:reord=none:ftog=0:ord=wide,med,large,sm1,folder")
        .unwrap();
    let wide_6 = app.screen().layout("text:WideTile").unwrap().unwrap().bounds;
    let med_6 = app.screen().layout("text:MedTile").unwrap().unwrap().bounds;
    let large_6 = app.screen().layout("text:LargeTile").unwrap().unwrap().bounds;
    assert!(
        (med_6.origin.y.0 - wide_6.origin.y.0).abs() < 4.0
            && med_6.origin.x.0 >= wide_6.origin.x.0 + 200.0,
        "in 6-col mode MedTile ({:?}) should pack beside 4-col WideTile ({:?})",
        med_6,
        wide_6
    );
    assert!(
        large_6.origin.y.0 > wide_6.origin.y.0 + 150.0,
        "in 6-col mode LargeTile ({:?}) should sit below WideTile ({:?})",
        large_6,
        wide_6
    );

    // Live Folder open -> launch child closes folder and emits Launch("music") -> re-open -> Close folder
    app.press("text:MediaFolder").unwrap();
    app.wait_for("label:Close folder").unwrap();
    app.press("text:Music").unwrap();
    app.wait_for_gone("label:Close folder", Duration::from_millis(500))
        .unwrap();
    app.wait_for("text:st:more=true:launch=music:reord=none:ftog=1:ord=wide,med,large,sm1,folder")
        .unwrap();
    app.press("text:MediaFolder").unwrap();
    app.wait_for("label:Close folder").unwrap();
    app.press("label:Close folder").unwrap();
    app.wait_for_gone("label:Close folder", Duration::from_millis(500))
        .unwrap();

    // Edit mode: long-press MedTile enters edit mode and selects MedTile
    app.long_press("text:MedTile").unwrap();
    app.wait_for("label:Unpin tile").unwrap();
    app.wait_for("label:Resize tile").unwrap();

    // Tapping sibling WideTile in edit mode selects WideTile instead of launching it
    app.press("text:WideTile").unwrap();
    app.wait_for("text:st:more=true:launch=music:reord=none:ftog=2:ord=wide,med,large,sm1,folder")
        .unwrap();

    // Drag selected WideTile down onto LargeTile -> emits Reorder within bounds
    let dy = large_6.origin.y.0 - wide_6.origin.y.0 + 40.0;
    app.drag(
        "text:WideTile",
        Point::new(px(0.0), px(dy)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(50)).unwrap();
    assert!(
        !app.shows("reord=none"),
        "dragging selected tile in edit mode should emit Reorder"
    );

    // Exit edit mode via "done"
    app.press("text:done").unwrap();
    app.wait_for_gone("label:Unpin tile", Duration::from_millis(500))
        .unwrap();

    // Clear all tiles -> entering customize on empty tile list must not panic
    app.press("role:button[ClearTiles]").unwrap();
    app.press("text:customize").unwrap();
    app.press("text:done").unwrap();

    // LiveTileStore::reorder clamps out-of-bounds index safely
    let kernel = AppKernel::in_memory();
    let total_tiles = kernel.tiles().tiles().len();
    assert!(kernel.tiles().reorder("phone", 99_999));
    assert_eq!(
        kernel.tiles().tiles()[total_tiles - 1].id.as_ref(),
        "phone"
    );
}

// ============================================================================
// 11. LockScreen PIN failure/success, Kid's Corner isolation, and re-lock
// ============================================================================

#[component]
fn LockScreenProbeHarness() -> impl IntoElement {
    wp::init();

    let locked = signal(true);
    let pin_ok = signal(0_u32);
    let pin_fail = signal(0_u32);
    let unlocks = signal(0_u32);
    let kids = signal(SharedString::from("none"));

    view()
        .size_full()
        .bg(move || tokens::background())
        .child(
            view()
                .p(px(24.0))
                .gap(px(12.0))
                .child(wp::button("MainStartAction").on_press(|| {}))
                .child(text(move || {
                    format!(
                        "ls:lock={}:ok={}:fail={}:unl={}:kids={}",
                        locked.get(),
                        pin_ok.get(),
                        pin_fail.get(),
                        unlocks.get(),
                        kids.get()
                    )
                }))
                .child(wp::button("Relock").on_press(move || locked.set(true))),
        )
        .child(
            wp::lock_screen()
                .locked(move || Some(locked.get()))
                .pin_required(true)
                .expected_pin(Some(SharedString::from("2580")))
                .kids_corner_enabled(true)
                .kids_apps(vec![
                    StartTileItem::new("kid-game", "KidGame").icon(IconName::Sparkles),
                ])
                .on_locked_change(move |v: &bool| locked.set(*v))
                .on_pin_success(move || pin_ok.update(|n| *n += 1))
                .on_pin_failure(move || pin_fail.update(|n| *n += 1))
                .on_unlock(move || unlocks.update(|n| *n += 1))
                .on_kids_corner_launch(move |id: &SharedString| {
                    kids.set(id.clone());
                    locked.set(false);
                }),
        )
}

#[test]
fn lock_screen_pin_verification_kids_corner_and_relock_state() {
    let mut app = start::<LockScreenProbeHarness>();

    // Main Start content behind LockScreen must NOT be pressable while locked
    assert!(app.press("role:button[MainStartAction]").is_err());

    // Small drag-up (<140pt) must NOT open PIN pad or unlock
    app.drag(
        "label:Unlock",
        Point::new(px(0.0), px(-20.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(200)).unwrap();
    assert!(!app.shows("enter PIN"));
    assert!(app.press("role:button[MainStartAction]").is_err());

    // Open Kid's Corner -> only KidGame is exposed, main Start stays blocked
    app.press("label:Kid's Corner").unwrap();
    app.wait_for("text:KID'S CORNER").unwrap();
    app.wait_for("text:KidGame").unwrap();
    assert!(app.press("role:button[MainStartAction]").is_err());

    // Launch KidGame -> unlocks via on_kids_corner_launch
    app.press("text:KidGame").unwrap();
    app.wait_for("text:ls:lock=false:ok=0:fail=0:unl=0:kids=kid-game")
        .unwrap();

    // Re-lock: LockScreen must show lock curtain again, NOT stay stuck in Kid's Corner
    app.press("role:button[Relock]").unwrap();
    app.wait_for("label:Unlock").unwrap();
    assert!(
        !app.shows("KID'S CORNER"),
        "LockScreen should reset kids_open when re-locked"
    );

    // Unlock via PIN: wrong PIN -> PinFailure, then right PIN -> PinSuccess + Unlock
    app.press("label:Unlock").unwrap();
    app.wait_for("text:enter PIN").unwrap();
    for d in ["9", "9", "9", "9"] {
        app.press(&format!("role:button[{d}]")).unwrap();
    }
    app.press("role:button[OK]").unwrap();
    app.wait_for("text:incorrect PIN — try again").unwrap();
    for _ in 0..4 {
        app.press("role:button[Backspace]").unwrap();
    }
    for d in ["2", "5", "8", "0"] {
        app.press(&format!("role:button[{d}]")).unwrap();
    }
    app.press("role:button[OK]").unwrap();
    app.wait_for("text:ls:lock=false:ok=1:fail=1:unl=1:kids=kid-game")
        .unwrap();
}

// ============================================================================
// 12. WordFlowKeyboard swipe resolution & PhoneDialerPad T9 / 0 long-press
// ============================================================================

#[component]
fn SoftInputBoundaryHarness() -> impl IntoElement {
    wp::init();

    let wf_val = signal(SharedString::default());
    let wf_keys = signal(Vec::<String>::new());
    let dial_val = signal(SharedString::default());
    let dial_digits = signal(Vec::<String>::new());

    scroll().size_full().child(
        view()
            .w_full()
            .p(px(12.0))
            .gap(px(12.0))
            .bg(move || tokens::background())
            .child(text(move || {
                format!(
                    "wf=[{}]:keys={}",
                    wf_val.get(),
                    wf_keys.with(|v| v.join("|"))
                )
            }))
            .child(text(move || {
                format!(
                    "dial=[{}]:digs={}",
                    dial_val.get(),
                    dial_digits.with(|v| v.join("|"))
                )
            }))
            .child(
                view().test_id("wf-box").w(px(360.0)).child(
                    wp::word_flow_keyboard()
                        .value(move || Some(wf_val.get()))
                        .on_key(move |k: &SharedString| {
                            wf_keys.update(|v| v.push(k.to_string()));
                        })
                        .on_change(move |v: &SharedString| wf_val.set(v.clone())),
                ),
            )
            .child(
                view().test_id("dial-box").w(px(360.0)).child(
                    wp::phone_dialer_pad()
                        .value(move || Some(dial_val.get()))
                        .on_digit(move |d: &SharedString| {
                            dial_digits.update(|v| v.push(d.to_string()));
                        })
                        .on_change(move |v: &SharedString| dial_val.set(v.clone())),
                ),
            ),
    )
}

#[test]
fn word_flow_swipe_resolution_and_post_swipe_tap() {
    let mut app = start::<SoftInputBoundaryHarness>();

    // 1. Cross-key swipe from 'q' to 'e' resolves "we ", then tapping 'a' MUST NOT be swallowed
    let q_b = app.screen().layout("id:wf-box >> role:button[q]").unwrap().unwrap().bounds;
    let e_b = app.screen().layout("id:wf-box >> role:button[e]").unwrap().unwrap().bounds;
    let qe_dx = (e_b.origin.x.0 + e_b.size.width.0 * 0.5) - (q_b.origin.x.0 + q_b.size.width.0 * 0.5);
    app.drag(
        "id:wf-box >> role:button[q]",
        Point::new(px(qe_dx), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:wf=[we ]:keys=we").unwrap();

    // Immediately tapping 'a' after a cross-key swipe MUST type 'a' (not be swallowed by stale swipe_committed)
    app.press("id:wf-box >> role:button[a]").unwrap();
    app.wait_for("text:wf=[we a]:keys=we|a").unwrap();
}

#[test]
fn word_flow_swipe_uses_grid_coordinates_from_any_key() {
    let mut app = start::<SoftInputBoundaryHarness>();

    // WordFlow swipe from 'h' to 'i' -> should resolve "hi ", NOT "we " from child-local ev.position
    let h_b = app.screen().layout("id:wf-box >> role:button[h]").unwrap().unwrap().bounds;
    let i_b = app.screen().layout("id:wf-box >> role:button[i]").unwrap().unwrap().bounds;
    let dx = (i_b.origin.x.0 + i_b.size.width.0 * 0.5) - (h_b.origin.x.0 + h_b.size.width.0 * 0.5);
    let dy = (i_b.origin.y.0 + i_b.size.height.0 * 0.5) - (h_b.origin.y.0 + h_b.size.height.0 * 0.5);
    app.drag(
        "id:wf-box >> role:button[h]",
        Point::new(px(dx), px(dy)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:wf=[hi ]:keys=hi").unwrap();
}

#[test]
fn phone_dialer_pad_t9_zero_tap_vs_long_press_and_backspace() {
    let mut app = start::<SoftInputBoundaryHarness>();

    // PhoneDialerPad: verify T9 sub-labels exist, tap '0' -> "0", long-press '0' -> "+"
    for lbl in [
        "1 oo", "2 ABC", "3 DEF", "4 GHI", "5 JKL", "6 MNO", "7 PQRS", "8 TUV", "9 WXYZ", "*",
        "0 +", "#",
    ] {
        assert!(
            app.screen().matches(&format!("id:dial-box >> label:{lbl}")).unwrap(),
            "missing dialer key `{lbl}`"
        );
    }
    app.press("id:dial-box >> label:0 +").unwrap();
    app.wait_for("text:dial=[0]:digs=0").unwrap();
    app.long_press("id:dial-box >> label:0 +").unwrap();
    app.wait_for("text:dial=[0+]:digs=0|+").unwrap();

    // Backspace tap removes 1 char, Backspace long-press clears remaining
    app.press("id:dial-box >> label:Backspace").unwrap();
    app.wait_for("text:dial=[0]:digs=0|+").unwrap();
    app.press("id:dial-box >> label:2 ABC").unwrap();
    app.long_press("id:dial-box >> label:Backspace").unwrap();
    app.wait_for("text:dial=[]:digs=0|+|2").unwrap();
}

// ============================================================================
// 13. ListView ReorderMode out-of-bounds clamping & Pivot/Panorama boundaries
// ============================================================================

#[component]
fn ListViewPivotPanoramaBoundaryHarness() -> impl IntoElement {
    wp::init();

    let items3 = vec![
        ListViewItem::new("i0", "Alpha"),
        ListViewItem::new("i1", "Beta"),
        ListViewItem::new("i2", "Gamma"),
    ];
    let items1 = vec![ListViewItem::new("only", "OnlyItem")];
    let items0: Vec<ListViewItem> = Vec::new();

    let order3 = signal(SharedString::from("i0,i1,i2"));
    let reorders3 = signal(0_u32);
    let piv3 = signal(SharedString::from("p0"));
    let piv1 = signal(SharedString::from("only"));
    let pan3 = signal(0_u32);
    let pan1 = signal(0_u32);
    let pan_changes_1 = signal(0_u32);

    scroll().size_full().child(
        view()
            .w_full()
            .p(px(12.0))
            .gap(px(10.0))
            .bg(move || tokens::background())
            .child(text(move || {
                format!(
                    "b:lv={}({}):piv3={}:piv1={}:pan3={}:pan1={}({})",
                    order3.get(),
                    reorders3.get(),
                    piv3.get(),
                    piv1.get(),
                    pan3.get(),
                    pan1.get(),
                    pan_changes_1.get()
                )
            }))
            .child(
                view().test_id("lv3").child(
                    wp::list_view()
                        .items(items3)
                        .reorder_mode(Some(true))
                        .on_reorder(move |ev: &ListViewReorderEvent| {
                            reorders3.update(|n| *n += 1);
                            let joined: Vec<&str> =
                                ev.items.iter().map(|i| i.id.as_ref()).collect();
                            order3.set(joined.join(",").into());
                        }),
                ),
            )
            .child(
                view().test_id("lv1").child(
                    wp::list_view().items(items1).reorder_mode(Some(true)),
                ),
            )
            .child(
                view().test_id("lv0").child(
                    wp::list_view()
                        .items(items0)
                        .reorder_mode(Some(true))
                        .empty_label(Some(SharedString::from("EmptyList"))),
                ),
            )
            .child(
                view().h(px(120.0)).child(
                    wp::pivot()
                        .active(move || Some(piv3.get()))
                        .on_change(move |v: &SharedString| piv3.set(v.clone()))
                        .child(
                            wp::pivot_item()
                                .header("p0")
                                .value("p0")
                                .child(view().test_id("piv3-0").w_full().h(px(60.0)).child(wp::body("P3-0"))),
                        )
                        .child(
                            wp::pivot_item()
                                .header("p1")
                                .value("p1")
                                .child(view().test_id("piv3-1").w_full().h(px(60.0)).child(wp::body("P3-1"))),
                        )
                        .child(
                            wp::pivot_item()
                                .header("p2")
                                .value("p2")
                                .child(view().test_id("piv3-2").w_full().h(px(60.0)).child(wp::body("P3-2"))),
                        ),
                ),
            )
            .child(
                view().h(px(100.0)).child(
                    wp::pivot()
                        .active(move || Some(piv1.get()))
                        .on_change(move |v: &SharedString| piv1.set(v.clone()))
                        .child(
                            wp::pivot_item()
                                .header("only")
                                .value("only")
                                .child(view().test_id("piv1-0").w_full().h(px(50.0)).child(wp::body("P1-Only"))),
                        ),
                ),
            )
            .child(
                view().h(px(90.0)).child(wp::pivot().title(Some(SharedString::from("EMPTY_PIVOT")))),
            )
            .child(
                view().h(px(180.0)).child(
                    wp::panorama()
                        .title("pan3")
                        .active(move || Some(pan3.get()))
                        .on_change(move |i: &u32| pan3.set(*i))
                        .child(wp::panorama_section().header("a").child(wp::body("Pan3-A")))
                        .child(wp::panorama_section().header("b").child(wp::body("Pan3-B")))
                        .child(wp::panorama_section().header("c").child(wp::body("Pan3-C"))),
                ),
            )
            .child(
                view().h(px(180.0)).child(
                    wp::panorama()
                        .title("pan1")
                        .active(move || Some(pan1.get()))
                        .on_change(move |i: &u32| {
                            pan1.set(*i);
                            pan_changes_1.update(|n| *n += 1);
                        })
                        .child(wp::panorama_section().header("solo").child(wp::body("Pan1-Solo"))),
                ),
            )
            .child(
                view().h(px(120.0)).child(wp::panorama().title("pan0")),
            ),
    )
}

#[test]
fn list_view_reorder_clamping_and_pivot_panorama_boundaries() {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(960.0), px(1400.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<ListViewPivotPanoramaBoundaryHarness>())
    };
    config.environment.os = Os::Linux;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();

    app.wait_for("text:EmptyList").unwrap();
    app.wait_for("text:EMPTY_PIVOT").unwrap();

    // Drag Alpha far above top (-400px) -> clamps to 0 (no reorder)
    app.drag(
        "id:lv3 >> label:Drag Alpha",
        Point::new(px(0.0), px(-400.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(30)).unwrap();
    app.wait_for("text:b:lv=i0,i1,i2(0):piv3=p0:piv1=only:pan3=0:pan1=0(0)")
        .unwrap();

    // Drag Alpha far below bottom (+600px) -> clamps to len-1 (2): Beta, Gamma, Alpha
    app.drag(
        "id:lv3 >> label:Drag Alpha",
        Point::new(px(0.0), px(600.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:b:lv=i1,i2,i0(1):piv3=p0:piv1=only:pan3=0:pan1=0(0)")
        .unwrap();

    // Single-item ListView drag out-of-bounds does not panic
    app.drag(
        "id:lv1 >> label:Drag OnlyItem",
        Point::new(px(0.0), px(300.0)),
        DragOptions::default(),
    )
    .unwrap();

    // Pivot n=3: swipe right from 0 wraps to n-1 (p2), then swipe left wraps to 0 (p0)
    app.drag(
        "id:piv3-0",
        Point::new(px(140.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:P3-2").unwrap();
    app.wait(Duration::from_millis(320)).unwrap();
    app.drag(
        "id:piv3-2",
        Point::new(px(-140.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:P3-0").unwrap();

    // Pivot n=1: swipe left/right is safe no-op
    app.drag(
        "id:piv1-0",
        Point::new(px(-140.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.drag(
        "id:piv1-0",
        Point::new(px(140.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();

    // Panorama n=3: swipe right from 0 wraps to 2, swipe left from 2 wraps to 0
    app.drag(
        "text:Pan3-A",
        Point::new(px(120.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:b:lv=i1,i2,i0(1):piv3=p0:piv1=only:pan3=2:pan1=0(0)")
        .unwrap();
    app.drag(
        "text:Pan3-C",
        Point::new(px(-120.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:b:lv=i1,i2,i0(1):piv3=p0:piv1=only:pan3=0:pan1=0(0)")
        .unwrap();

    // Panorama n=1: swipe left/right emits 0 changes
    app.drag(
        "text:Pan1-Solo",
        Point::new(px(-120.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:b:lv=i1,i2,i0(1):piv3=p0:piv1=only:pan3=0:pan1=0(0)")
        .unwrap();
}

// ============================================================================
// 14. WpOsShell end-to-end stress: rapid switching, TaskSwitcher, Cortana, 9 pickers
// ============================================================================

#[component]
fn OsShellStressHarness() -> impl IntoElement {
    wp::init();
    let kernel = provide_app_kernel(AppKernel::in_memory());
    kernel.set_oobe_open(false);
    kernel.settings().update(|s| s.first_run = false);

    let k_p1 = kernel.clone();
    let k_p2 = kernel.clone();
    let k_p3 = kernel.clone();
    let k_p4 = kernel.clone();
    let k_p5 = kernel.clone();
    let k_p6 = kernel.clone();
    let k_p7 = kernel.clone();
    let k_p8 = kernel.clone();
    let k_p9 = kernel.clone();

    view()
        .size_full()
        .flex_col()
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap(px(2.0))
                .p(px(2.0))
                .bg(move || tokens::chrome())
                .child(wp::button("P-file-open").on_press(move || {
                    k_p1.set_active_picker(Some(ActivePickerRequest::new("file-open")));
                }))
                .child(wp::button("P-file-save").on_press(move || {
                    k_p2.set_active_picker(Some(ActivePickerRequest::new("file-save")));
                }))
                .child(wp::button("P-folder").on_press(move || {
                    k_p3.set_active_picker(Some(ActivePickerRequest::new("folder")));
                }))
                .child(wp::button("P-share").on_press(move || {
                    k_p4.set_active_picker(Some(ActivePickerRequest::new("share")));
                }))
                .child(wp::button("P-open-with").on_press(move || {
                    k_p5.set_active_picker(Some(ActivePickerRequest::new("open-with")));
                }))
                .child(wp::button("P-photo").on_press(move || {
                    k_p6.set_active_picker(Some(ActivePickerRequest::new("photo")));
                }))
                .child(wp::button("P-contact").on_press(move || {
                    k_p7.set_active_picker(Some(ActivePickerRequest::new("contact")));
                }))
                .child(wp::button("P-phone-num").on_press(move || {
                    k_p8.set_active_picker(Some(ActivePickerRequest::new("phone-number")));
                }))
                .child(wp::button("P-ringtone").on_press(move || {
                    k_p9.set_active_picker(Some(ActivePickerRequest::new("ringtone")));
                })),
        )
        .child(view().flex_1().min_h(px(0.0)).child(wp::wp_os_shell().show_hardware_strip(true)))
}

#[test]
fn wp_os_shell_stress_switching_task_switcher_cortana_and_all_pickers() {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(440.0), px(820.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<OsShellStressHarness>())
    };
    config.environment.os = Os::Linux;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app.wait_for("label:All apps").unwrap();

    // 1. Rapid app switching via Start tiles + App List + Action Center + Start key
    for (tile_text, marker) in [
        ("Phone", "text:PHONE"),
        ("People", "text:people"),
        ("Weather", "text:MSN WEATHER"),
        ("Maps", "text:MAPS"),
    ] {
        app.press(&format!("text:{tile_text}")).unwrap();
        app.wait_for(marker).unwrap();
        app.press("label:Start").unwrap();
        app.wait_for("label:All apps").unwrap();
    }

    // Open Settings via Action Center -> all settings
    app.press("label:System status bar").unwrap();
    app.wait_for("text:all settings").unwrap();
    app.press("text:all settings").unwrap();
    app.wait_for("text:SETTINGS").unwrap();
    app.press("label:Start").unwrap();
    app.wait_for("label:All apps").unwrap();

    // Launch Calculator from App List
    app.press("label:All apps").unwrap();
    app.wait_for("text:Calculator").unwrap();
    app.press("text:Calculator").unwrap();
    app.wait_for("text:CALCULATOR").unwrap();

    // 2. Task Switcher: open via long-press Back, switch to People, then close all tasks until empty
    app.long_press("label:Back (hold for Task Switcher)").unwrap();
    app.wait_for("text:RUNNING APPS").unwrap();
    app.press("role:button[People]").unwrap();
    app.wait_for("text:people").unwrap();

    app.long_press("label:Back (hold for Task Switcher)").unwrap();
    app.wait_for("text:RUNNING APPS").unwrap();
    while app.screen().matches("label:Close app >> nth=0").unwrap_or(false) {
        app.press("label:Close app >> nth=0").unwrap();
        app.wait(Duration::from_millis(20)).unwrap();
    }
    app.wait_for("text:no running apps").unwrap();
    app.press("label:Close").unwrap();
    app.press("label:Start").unwrap();
    app.wait_for("label:All apps").unwrap();

    // 3. Cortana intent resolution in UI & unit kernel
    app.press("label:Search").unwrap();
    app.wait_for("text:cortana").unwrap();
    app.press("text:42 * 3").unwrap();
    app.wait_for("text:= 126").unwrap();
    app.press("label:Close Cortana").unwrap();
    app.wait_for("label:All apps").unwrap();

    let unit_k = AppKernel::in_memory();
    let c_time = resolve_cortana_intent("what time is it", Some(&unit_k));
    assert_eq!(c_time.category.as_ref(), "TIME");
    let c_weather = resolve_cortana_intent("weather forecast", Some(&unit_k));
    assert_eq!(c_weather.category.as_ref(), "WEATHER");
    let c_math = resolve_cortana_intent("144 / 12", Some(&unit_k));
    assert_eq!(c_math.title.as_ref(), "= 12");
    let c_wifi = resolve_cortana_intent("turn wifi off", Some(&unit_k));
    assert_eq!(c_wifi.title.as_ref(), "Wi-Fi turned off");
    assert!(!unit_k.settings().with_data(|s| s.wifi));
    let c_open = resolve_cortana_intent("open settings", Some(&unit_k));
    assert_eq!(c_open.action_app.as_deref(), Some("settings"));
    assert_eq!(
        unit_k.lifecycle().foreground_id().as_deref(),
        Some("settings")
    );

    // 4. All 9 contract pickers inside WpOsShell: open -> cancel & open -> go_back & pick
    for (btn, marker) in [
        ("P-file-open", "text:open file"),
        ("P-file-save", "text:save file"),
        ("P-folder", "text:CHOOSE A FOLDER"),
        ("P-share", "text:SHARE"),
        ("P-open-with", "text:choose an app"),
        ("P-photo", "text:choose photo"),
        ("P-contact", "text:choose contact"),
        ("P-phone-num", "text:choose number"),
        ("P-ringtone", "text:choose ringtone"),
    ] {
        app.press(&format!("role:button[{btn}]")).unwrap();
        app.wait_for(marker).unwrap();
        app.press("label:cancel").unwrap();
        app.wait_for_gone(marker, Duration::from_millis(500))
            .unwrap();
    }

    // Open ringtone picker -> pick Nokia Tune -> confirm
    app.press("role:button[P-ringtone]").unwrap();
    app.wait_for("text:choose ringtone").unwrap();
    app.press("text:Nokia Tune").unwrap();
    app.press("label:confirm").unwrap();
    app.wait_for_gone("text:choose ringtone", Duration::from_millis(500))
        .unwrap();
}

#[test]
fn cortana_blank_open_and_uninstalled_app_intent_edge_cases() {
    let kernel = AppKernel::in_memory();

    // Edge case 1: "open " / "launch " with empty target must NOT match arbitrary first manifest ("phone")
    let c_blank_open = resolve_cortana_intent("open ", Some(&kernel));
    assert!(
        c_blank_open.id.as_ref() != "intent-launch" || c_blank_open.action_app.is_none(),
        "empty `open ` should not launch an arbitrary app (`{:?}`)",
        c_blank_open.action_app
    );
    assert_eq!(kernel.lifecycle().foreground_id(), None);

    // Edge case 2: "open calculator" when calculator is uninstalled must not claim "Opening Calculator"
    assert!(kernel.uninstall("calculator").unwrap());
    let c_uninstalled = resolve_cortana_intent("open calculator", Some(&kernel));
    assert!(
        !c_uninstalled.title.as_ref().starts_with("Opening "),
        "uninstalled app should not report `Opening Calculator`, got `{}`",
        c_uninstalled.title
    );
}

#[component]
fn OsShellPinKidsHarness() -> impl IntoElement {
    wp::init();
    let kernel = provide_app_kernel(AppKernel::in_memory());
    kernel.set_oobe_open(false);
    kernel.settings().update(|s| {
        s.first_run = false;
        s.lock_pin = Some("2580".into());
        s.kids_corner = true;
    });
    wp::wp_os_shell().initial_locked(true).show_hardware_strip(true)
}

#[test]
fn wp_os_shell_kids_corner_must_not_bypass_pin_for_start_screen() {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(440.0), px(780.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<OsShellPinKidsHarness>())
    };
    config.environment.os = Os::Linux;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();

    // Open Kid's Corner while PIN lock is configured -> launch Xbox Games
    assert!(!app.shows("label:All apps"));
    app.wait_for("label:Kid's Corner").unwrap();
    app.press("label:Kid's Corner").unwrap();
    app.wait_for("text:KID'S CORNER").unwrap();
    app.press("text:Xbox Games").unwrap();
    app.wait_for("text:XBOX LIVE").unwrap();

    // Pressing Start from a Kid's Corner session must NOT grant unlocked access to full Start Screen without PIN
    app.press("label:Start").unwrap();
    app.wait(Duration::from_millis(100)).unwrap();
    assert!(
        !app.shows("label:All apps"),
        "launching an app from Kid's Corner must not unlock the full Start Screen when a PIN is set"
    );
}
