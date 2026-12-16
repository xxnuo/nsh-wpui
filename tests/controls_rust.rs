//! Black-box Rust API acceptance tests using `nsh_testing::Headless`.

use std::time::Duration;

use nsh_core::{Size as Viewport, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::{DragOptions, Headless};
use nsh_wpui::{
    self as wp, AppListItem, DataRow, IconName, NotificationItem, PasswordRevealMode,
    QuickActionItem, SelectItem, SliderValue, StartScreenView, StartTileItem, StartTileSize,
    TableColumn, TaskCard, Theme, ThemeMode, TreeItem, WpAccent, tokens, use_wp_nav,
};

fn start<C: Component<Props = ()>>() -> Headless {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(900.0), px(720.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = Os::Linux;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

#[component]
fn ControlledUncontrolledHarness() -> impl IntoElement {
    wp::init();

    let clicks = signal(0_u32);
    let ctrl_toggle = signal(false);
    let ctrl_switch = signal(true);
    let ctrl_check = signal(false);
    let ctrl_radio = signal(SharedString::from("ring"));
    let ctrl_rating = signal(3.0_f64);
    let ctrl_input = signal(SharedString::from("lumia"));

    let unctrl_toggle = signal(false);
    let unctrl_switch = signal(false);
    let unctrl_check = signal(false);

    scroll().size_full().child(
        view()
            .w_full()
            .p(px(16.0))
            .gap(px(10.0))
            .bg(move || tokens::background())
            .child(
                wp::button("tap me")
                    .test_id("btn-tap")
                    .on_press(move || clicks.update(|n| *n += 1)),
            )
            .child(text(move || format!("clicks:{}", clicks.get())))
            .child(text(move || format!("ct={}", ctrl_toggle.get())))
            .child(text(move || format!("ut={}", unctrl_toggle.get())))
            .child(text(move || format!("cs={}", ctrl_switch.get())))
            .child(text(move || format!("us={}", unctrl_switch.get())))
            .child(text(move || format!("cc={}", ctrl_check.get())))
            .child(text(move || format!("uc={}", unctrl_check.get())))
            .child(text(move || format!("r={}", ctrl_radio.get())))
            .child(text(move || format!("rt={:.0}", ctrl_rating.get())))
            .child(text(move || format!("in={}", ctrl_input.get())))
            .child(
                wp::toggle("ctrl-toggle")
                    .test_id("ctrl-toggle")
                    .pressed(move || Some(ctrl_toggle.get()))
                    .on_change(move |v: &bool| ctrl_toggle.set(*v)),
            )
            .child(
                wp::toggle("unctrl-toggle")
                    .test_id("unctrl-toggle")
                    .default_pressed(false)
                    .on_change(move |v: &bool| unctrl_toggle.set(*v)),
            )
            .child(
                wp::toggle_switch("CtrlSwitch")
                    .test_id("ctrl-switch")
                    .checked(move || Some(ctrl_switch.get()))
                    .on_change(move |v: &bool| ctrl_switch.set(*v)),
            )
            .child(
                wp::toggle_switch("UnctrlSwitch")
                    .test_id("unctrl-switch")
                    .default_checked(false)
                    .on_change(move |v: &bool| unctrl_switch.set(*v)),
            )
            .child(
                wp::checkbox()
                    .test_id("ctrl-check")
                    .label("CtrlCheck")
                    .checked(move || Some(ctrl_check.get()))
                    .on_change(move |v: &bool| ctrl_check.set(*v)),
            )
            .child(
                wp::checkbox()
                    .test_id("unctrl-check")
                    .label("UnctrlCheck")
                    .default_checked(false)
                    .on_change(move |v: &bool| unctrl_check.set(*v)),
            )
            .child(
                wp::radio_group()
                    .value(move || Some(ctrl_radio.get()))
                    .on_change(move |v: &SharedString| ctrl_radio.set(v.clone()))
                    .child(wp::radio().value("ring").label("Ring"))
                    .child(wp::radio().value("silent").label("Silent")),
            )
            .child(
                wp::slider()
                    .test_id("slider")
                    .accessibility_label("VolumeSlider")
                    .default_value(40.0)
                    .min(0.0)
                    .max(100.0)
                    .step(10.0)
                    .show_value(true),
            )
            .child(
                wp::rating()
                    .test_id("rating")
                    .accessibility_label("AppRating")
                    .value(move || Some(ctrl_rating.get()))
                    .on_change(move |v: &f64| ctrl_rating.set(*v)),
            )
            .child(
                wp::input()
                    .test_id("input")
                    .accessibility_label("DeviceInput")
                    .value(move || Some(ctrl_input.get()))
                    .on_change(move |v: &SharedString| ctrl_input.set(v.clone())),
            ),
    )
}

#[test]
fn controlled_and_uncontrolled_controls_sync_state() {
    let mut app = start::<ControlledUncontrolledHarness>();

    app.wait_for("text:clicks:0").unwrap();
    app.press("id:btn-tap").unwrap();
    app.wait_for("text:clicks:1").unwrap();

    // Toggle (controlled + uncontrolled)
    app.press("id:ctrl-toggle").unwrap();
    app.press("id:unctrl-toggle").unwrap();
    // Switch (controlled + uncontrolled)
    app.press("role:switch[CtrlSwitch]").unwrap();
    app.press("role:switch[UnctrlSwitch]").unwrap();
    // Checkbox (controlled + uncontrolled)
    app.press("role:checkbox[CtrlCheck]").unwrap();
    app.press("role:checkbox[UnctrlCheck]").unwrap();
    // RadioGroup
    app.press("role:radio[Silent]").unwrap();
    // Rating (5th star)
    app.press("label:5 of 5 stars").unwrap();
    // Input
    app.type_text("label:DeviceInput", "950").unwrap();

    app.wait_for("text:ct=true").unwrap();
    app.wait_for("text:ut=true").unwrap();
    app.wait_for("text:cs=false").unwrap();
    app.wait_for("text:us=true").unwrap();
    app.wait_for("text:cc=true").unwrap();
    app.wait_for("text:uc=true").unwrap();
    app.wait_for("text:r=silent").unwrap();
    app.wait_for("text:rt=5").unwrap();
    app.wait_for("text:in=lumia950").unwrap();

    // Drag Slider thumb to step above 40, then verify keyboard ArrowRight/End/Home
    app.wait_for("text:40").unwrap();
    app.drag(
        "label:VolumeSlider",
        Point::new(px(120.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for_gone("text:40", Duration::from_millis(500)).unwrap();
}

#[component]
fn PickersAndContainersHarness() -> impl IntoElement {
    wp::init();

    let picker_val = signal(Some(SharedString::from("dark")));
    let pivot_tab = signal(SharedString::from("first"));
    let tabs_val = signal(SharedString::from("one"));
    let acc_val = signal(vec![SharedString::from("a1")]);
    let msg_open = signal(false);
    let msg_result = signal(SharedString::from("idle"));
    let err_open = signal(true);
    let appbar_hit = signal(SharedString::from("none"));

    let items = vec![
        SelectItem::new("dark", "Dark Mode"),
        SelectItem::new("light", "Light Mode"),
        SelectItem::new("auto", "Auto Mode"),
    ];

    scroll().size_full().child(
        view()
            .w_full()
            .p(px(16.0))
            .gap(px(12.0))
            .bg(move || tokens::background())
            .child(text(move || format!("pick={}", picker_val.get().unwrap_or_default())))
            .child(text(move || format!("piv={}", pivot_tab.get())))
            .child(text(move || format!("tab={}", tabs_val.get())))
            .child(text(move || format!("acc={}", acc_val.get().join(","))))
            .child(text(move || format!("msg={}", msg_result.get())))
            .child(text(move || format!("err={}", err_open.get())))
            .child(text(move || format!("bar={}", appbar_hit.get())))
            .child(
                wp::error_bar("Sync warning")
                    .open(move || Some(err_open.get()))
                    .on_open_change(move |v: &bool| err_open.set(*v)),
            )
            .child(
                wp::list_picker(items)
                    .label("ThemeModePicker")
                    .value(move || picker_val.get())
                    .on_change(move |v: &Option<SharedString>| picker_val.set(v.clone())),
            )
            .child(
                wp::pivot()
                    .title("MAIL")
                    .active(move || Some(pivot_tab.get()))
                    .on_change(move |v: &SharedString| pivot_tab.set(v.clone()))
                    .child(
                        wp::pivot_item()
                            .header("first")
                            .value("first")
                            .child(wp::body("pivot first panel")),
                    )
                    .child(
                        wp::pivot_item()
                            .header("second")
                            .value("second")
                            .child(wp::body("pivot second panel")),
                    ),
            )
            .child(
                view().h(px(140.0)).child(
                    wp::panorama()
                        .title("hub")
                        .child(
                            wp::panorama_section()
                                .header("feed")
                                .child(wp::body("panorama feed body")),
                        )
                        .child(
                            wp::panorama_section()
                                .header("next")
                                .child(wp::body("panorama next body")),
                        ),
                ),
            )
            .child(
                wp::tabs()
                    .value(move || Some(tabs_val.get()))
                    .on_change(move |v: &SharedString| tabs_val.set(v.clone()))
                    .child(
                        wp::tabs_list()
                            .child(wp::tabs_trigger().value("one").label("TabOne"))
                            .child(wp::tabs_trigger().value("two").label("TabTwo")),
                    )
                    .child(wp::tabs_content().value("one").child(wp::body("tab one body")))
                    .child(wp::tabs_content().value("two").child(wp::body("tab two body"))),
            )
            .child(
                wp::accordion()
                    .value(move || Some(acc_val.get()))
                    .on_change(move |v: &Vec<SharedString>| acc_val.set(v.clone()))
                    .child(
                        wp::accordion_item()
                            .value("a1")
                            .child(wp::accordion_trigger().child(wp::body("Section One")))
                            .child(wp::accordion_panel().child(wp::body("Panel One"))),
                    )
                    .child(
                        wp::accordion_item()
                            .value("a2")
                            .child(wp::accordion_trigger().child(wp::body("Section Two")))
                            .child(wp::accordion_panel().child(wp::body("Panel Two"))),
                    ),
            )
            .child(
                wp::button("OpenMsgBox")
                    .on_press(move || msg_open.set(true)),
            )
            .child(
                wp::message_box()
                    .open(move || Some(msg_open.get()))
                    .on_open_change(move |v: &bool| msg_open.set(*v))
                    .child(
                        wp::alert_dialog_content()
                            .child(
                                wp::alert_dialog_header()
                                    .child(wp::alert_dialog_title().text("Confirm action?"))
                                    .child(wp::alert_dialog_description().text("Proceed?")),
                            )
                            .child(
                                wp::alert_dialog_footer()
                                    .child(
                                        wp::alert_dialog_cancel()
                                            .label("CancelBox")
                                            .on_press(move || msg_result.set("cancelled".into())),
                                    )
                                    .child(
                                        wp::alert_dialog_action()
                                            .label("AcceptBox")
                                            .on_press(move || msg_result.set("accepted".into())),
                                    ),
                            ),
                    ),
            )
            .child(
                wp::application_bar()
                    .child(
                        wp::app_bar_button()
                            .icon(IconName::Save)
                            .label("save")
                            .on_press(move || appbar_hit.set("btn-save".into())),
                    )
                    .child(
                        wp::app_bar_menu_item()
                            .label("advanced item")
                            .on_press(move || appbar_hit.set("menu-adv".into())),
                    ),
            ),
    )
}

#[test]
fn pickers_and_containers_work_interactively() {
    let mut app = start::<PickersAndContainersHarness>();

    app.wait_for("text:Sync warning").unwrap();
    app.wait_for("text:panorama feed body").unwrap();

    // Close ErrorBar
    app.press("role:button[close]").unwrap();
    app.wait_for_gone("text:Sync warning", Duration::from_millis(500)).unwrap();
    app.wait_for("text:err=false").unwrap();

    // Select / ListPicker
    app.press("role:combobox[ThemeModePicker]").unwrap();
    app.wait_for("role:option[Light Mode]").unwrap();
    app.press("role:option[Light Mode]").unwrap();
    app.wait_for("text:pick=light").unwrap();

    // Pivot
    app.press("text:second").unwrap();
    app.wait_for("text:pivot second panel").unwrap();
    app.wait_for("text:piv=second").unwrap();

    // Tabs
    app.press("role:tab[TabTwo]").unwrap();
    app.wait_for("text:tab two body").unwrap();
    app.wait_for("text:tab=two").unwrap();

    // Accordion
    app.press("text:Section Two").unwrap();
    app.wait_for("text:Panel Two").unwrap();
    app.wait_for("text:acc=a2").unwrap();

    // MessageBox (AlertDialog)
    app.press("role:button[OpenMsgBox]").unwrap();
    app.wait_for("text:Confirm action?").unwrap();
    app.press("role:button[AcceptBox]").unwrap();
    app.wait_for("text:msg=accepted").unwrap();

    // ApplicationBar button + drawer menu item
    app.press("role:button[save]").unwrap();
    app.wait_for("text:bar=btn-save").unwrap();
    app.press("label:More options").unwrap();
    app.wait_for("text:advanced item").unwrap();
    app.press("text:advanced item").unwrap();
    app.wait_for("text:bar=menu-adv").unwrap();
}

#[derive(Clone, PartialEq, Props)]
struct ThemeProbeProps {
    box_id: SharedString,
    chip_id: SharedString,
}

#[component]
fn ThemeProbe(props: ThemeProbeProps) -> impl IntoElement {
    view()
        .test_id(&props.box_id)
        .p(px(8.0))
        .bg(move || tokens::background())
        .child(
            view()
                .test_id(&props.chip_id)
                .w(px(40.0))
                .h(px(20.0))
                .bg(move || tokens::accent()),
        )
}

#[component]
fn ThemeAndScopeHarness() -> impl IntoElement {
    wp::init_with(ThemeMode::Dark, WpAccent::Cyan);

    view()
        .size_full()
        .p(px(16.0))
        .gap(px(12.0))
        .bg(move || tokens::background())
        .child(theme_probe().box_id("global-box").chip_id("global-accent-chip"))
        .child(
            wp::theme_scope()
                .mode(Some(ThemeMode::Light))
                .accent(Some(WpAccent::Emerald))
                .child(theme_probe().box_id("scoped-box").chip_id("scoped-accent-chip")),
        )
        .child(
            wp::button("SwitchLightMagenta")
                .on_press(|| Theme::light(WpAccent::Magenta).apply()),
        )
        .child(
            wp::button("SwitchDarkCobalt")
                .on_press(|| {
                    wp::set_mode(ThemeMode::Dark);
                    wp::set_accent(WpAccent::Cobalt);
                }),
        )
}

#[test]
fn runtime_theme_switching_and_theme_scope_isolation() {
    let mut app = start::<ThemeAndScopeHarness>();

    // Initial: global Dark (#000000) + Cyan (#1BA1E2); scoped Light (#FFFFFF) + Emerald (#008A00)
    let global_bg = app.screen().view_style("id:global-box").unwrap().unwrap().background_color;
    let global_acc = app.screen().view_style("id:global-accent-chip").unwrap().unwrap().background_color;
    let scoped_bg = app.screen().view_style("id:scoped-box").unwrap().unwrap().background_color;
    let scoped_acc = app.screen().view_style("id:scoped-accent-chip").unwrap().unwrap().background_color;

    assert_eq!(global_bg, Some(0x000000ff));
    assert_eq!(global_acc, Some(0x1ba1e2ff));
    assert_eq!(scoped_bg, Some(0xffffffff));
    assert_eq!(scoped_acc, Some(0x008a00ff));

    // Switch global theme to Light + Magenta (#D80073) -> scoped Light + Emerald remains isolated
    app.press("role:button[SwitchLightMagenta]").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();

    let global_bg2 = app.screen().view_style("id:global-box").unwrap().unwrap().background_color;
    let global_acc2 = app.screen().view_style("id:global-accent-chip").unwrap().unwrap().background_color;
    let scoped_acc2 = app.screen().view_style("id:scoped-accent-chip").unwrap().unwrap().background_color;

    assert_eq!(global_bg2, Some(0xffffffff));
    assert_eq!(global_acc2, Some(0xd80073ff));
    assert_eq!(scoped_acc2, Some(0x008a00ff));

    // Switch global theme to Dark + Cobalt (#0050EF)
    app.press("role:button[SwitchDarkCobalt]").unwrap();
    app.wait(Duration::from_millis(50)).unwrap();

    let global_bg3 = app.screen().view_style("id:global-box").unwrap().unwrap().background_color;
    let global_acc3 = app.screen().view_style("id:global-accent-chip").unwrap().unwrap().background_color;
    assert_eq!(global_bg3, Some(0x000000ff));
    assert_eq!(global_acc3, Some(0x0050efff));
}

#[component]
fn WholeSystemShellHarness() -> impl IntoElement {
    wp::init();

    let ac_open = signal(false);
    let locked = signal(false);
    let ts_open = signal(false);
    let route = signal(SharedString::from("home"));
    let start_view = signal(StartScreenView::Start);
    let launched = signal(SharedString::from("none"));
    let notifs = signal(vec![
        NotificationItem::new("n1", "MAIL", "Design Spec")
            .body("Updated tokens")
            .icon(IconName::Mail),
    ]);
    let tasks = signal(vec![
        TaskCard::new("home", "Start Hub").active(true).icon(IconName::Home),
        TaskCard::new("settings", "Settings").icon(IconName::Settings),
    ]);
    let tiles = vec![
        StartTileItem::new("mail", "Mail")
            .size(StartTileSize::Medium)
            .icon(IconName::Mail)
            .count(3),
    ];
    let apps = vec![
        AppListItem::new("alarms", "Alarms").icon(IconName::Clock),
        AppListItem::new("mail", "Mail").icon(IconName::Mail).pinned(true),
    ];
    let qas = vec![
        QuickActionItem::new("wifi", "wi-fi", IconName::Wifi).active(true),
    ];

    wp::wp_shell()
        .can_go_back(move || route.get() != "home")
        .action_center_open(move || Some(ac_open.get()))
        .on_action_center_open_change(move |v: &bool| ac_open.set(*v))
        .locked(move || Some(locked.get()))
        .on_locked_change(move |v: &bool| locked.set(*v))
        .task_switcher_open(move || Some(ts_open.get()))
        .on_task_switcher_open_change(move |v: &bool| ts_open.set(*v))
        .on_back(move || route.set("home".into()))
        .on_start(move || route.set("home".into()))
        .on_search(move || route.set("search".into()))
        .action_center(
            wp::action_center()
                .open(move || Some(ac_open.get()))
                .on_open_change(move |v: &bool| ac_open.set(*v))
                .quick_actions(qas)
                .notifications(move || notifs.get())
                .on_clear_all(move || notifs.set(Vec::new())),
        )
        .lock_screen(
            wp::lock_screen()
                .locked(move || Some(locked.get()))
                .on_locked_change(move |v: &bool| locked.set(*v))
                .time("10:42")
                .date("Wednesday, December 16"),
        )
        .task_switcher(
            wp::task_switcher()
                .open(move || Some(ts_open.get()))
                .on_open_change(move |v: &bool| ts_open.set(*v))
                .tasks(move || tasks.get())
                .on_select(move |id: &SharedString| route.set(id.clone()))
                .on_close_task(move |id: &SharedString| {
                    let t = id.clone();
                    tasks.update(|list| list.retain(|c| c.id != t));
                }),
        )
        .child(
            view().flex_1().child(
                wp::navigation_frame()
                    .route(move || Some(route.get()))
                    .on_navigate(move |r: &SharedString| route.set(r.clone()))
                    .child(
                        view()
                            .flex_1()
                            .gap(px(8.0))
                            .p(px(8.0))
                            .child(text(move || format!("route={}", route.get())))
                            .child(text(move || format!("launch={}", launched.get())))
                            .child(text(move || format!("ac={}", ac_open.get())))
                            .child(text(move || format!("lock={}", locked.get())))
                            .child(text(move || format!("ts={}", ts_open.get())))
                            .child(
                                view()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .child(wp::button("OpenAC").on_press(move || ac_open.set(true)))
                                    .child(wp::button("OpenTS").on_press(move || ts_open.set(true)))
                                    .child(wp::button("LockNow").on_press(move || locked.set(true)))
                                    .child(wp::button("PushRoute").on_press(move || route.set("details".into()))),
                            )
                            .child(
                                view().flex_1().child(
                                    wp::start_screen()
                                        .view(move || Some(start_view.get()))
                                        .on_view_change(move |v: &StartScreenView| start_view.set(*v))
                                        .tiles(tiles)
                                        .apps(apps)
                                        .on_launch(move |id: &SharedString| launched.set(id.clone())),
                                ),
                            ),
                    ),
            ),
        )
}

#[test]
fn whole_system_shell_interactions() {
    let mut app = start::<WholeSystemShellHarness>();

    app.wait_for("text:route=home").unwrap();
    app.wait_for("text:launch=none").unwrap();

    // StartScreen: switch to All apps and launch Alarms
    app.press("role:button[All apps]").unwrap();
    app.wait_for("text:Alarms").unwrap();
    app.press("text:Alarms").unwrap();
    app.wait_for("text:launch=alarms").unwrap();

    // NavigationFrame + SystemNavBar Search & Back
    app.press("role:button[Search]").unwrap();
    app.wait_for("text:route=search").unwrap();
    app.press("label:Back (hold for Task Switcher)").unwrap();
    app.wait_for("text:route=home").unwrap();

    // ActionCenter open + Clear all + dismiss via Close Action Center handle
    app.press("role:button[OpenAC]").unwrap();
    app.wait_for("text:Design Spec").unwrap();
    app.press("text:CLEAR ALL").unwrap();
    app.wait_for_gone("text:Design Spec", Duration::from_millis(500)).unwrap();
    app.press("label:Close Action Center").unwrap();
    app.wait_for("text:ac=false").unwrap();

    // TaskSwitcher open + select task card
    app.press("role:button[OpenTS]").unwrap();
    app.wait_for("text:RUNNING APPS").unwrap();
    app.press("role:button[Settings]").unwrap();
    app.wait_for("text:route=settings").unwrap();
    app.wait_for("text:ts=false").unwrap();

    // LockScreen lock + unlock
    app.press("role:button[LockNow]").unwrap();
    app.wait_for("text:10:42").unwrap();
    app.press("role:button[Unlock]").unwrap();
    app.wait_for("text:lock=false").unwrap();
}

// ============================================================================
// Permanent Regression Tests for M1–M6 Repairs
// ============================================================================

#[component]
fn FilterFormPasswordHarness() -> impl IntoElement {
    wp::init();

    let chip_selected = signal(true);
    let chip_events = signal(0_u32);
    let form_submits = signal(0_u32);
    let pw_revealed = signal(true);
    let pw_events = signal(0_u32);
    let slider_val = signal(SliderValue::Single(30.0));

    view()
        .w_full()
        .p(px(16.0))
        .gap(px(10.0))
        .bg(move || tokens::background())
        .child(text(move || format!("chip={}:{}", chip_selected.get(), chip_events.get())))
        .child(text(move || format!("submits={}", form_submits.get())))
        .child(text(move || format!("pw={}:{}", pw_revealed.get(), pw_events.get())))
        .child(
            wp::filter_chip("status")
                .value_text(Some(SharedString::from("active")))
                .default_selected(true)
                .on_change(move |v: &bool| {
                    chip_selected.set(*v);
                    chip_events.update(|n| *n += 1);
                }),
        )
        .child(
            wp::form()
                .on_submit(move || form_submits.update(|n| *n += 1))
                .child(
                    wp::input()
                        .accessibility_label("FormInput")
                        .default_value("hello"),
                ),
        )
        .child(
            wp::password_box()
                .accessibility_label("SecretInput")
                .default_value("lumia")
                .reveal_mode(PasswordRevealMode::Toggle)
                .default_revealed(true)
                .on_revealed_change(move |v: &bool| {
                    pw_revealed.set(*v);
                    pw_events.update(|n| *n += 1);
                }),
        )
        .child(
            wp::slider()
                .accessibility_label("ControlledSlider")
                .value(move || Some(slider_val.get()))
                .min(0.0)
                .max(100.0)
                .step(10.0)
                .show_value(true)
                .on_change(move |v: &SliderValue| slider_val.set(*v)),
        )
}

#[test]
fn filter_chip_form_submit_and_password_box_reveal_regressions() {
    let mut app = start::<FilterFormPasswordHarness>();

    // FilterChip uncontrolled toggle off -> on with value_text = Some(...)
    app.wait_for("text:chip=true:0").unwrap();
    app.press("text:status: active").unwrap();
    app.wait_for("text:chip=false:1").unwrap();
    app.press("text:status: active").unwrap();
    app.wait_for("text:chip=true:2").unwrap();

    // Form Submit event via Input return key
    app.submit("label:FormInput").unwrap();
    app.wait_for("text:submits=1").unwrap();

    // PasswordBox default_revealed = true -> Hide password -> Show password + RevealedChange
    app.wait_for("text:pw=true:0").unwrap();
    app.press("label:Hide password").unwrap();
    app.wait_for("text:pw=false:1").unwrap();
    app.press("label:Show password").unwrap();
    app.wait_for("text:pw=true:2").unwrap();

    // Controlled Slider via root-exported wp::SliderValue
    app.wait_for("text:30").unwrap();
    app.drag(
        "label:ControlledSlider",
        Point::new(px(120.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for_gone("text:30", Duration::from_millis(500)).unwrap();
}

#[derive(Clone, PartialEq, Props)]
struct ScopedWidgetsProps {
    prefix: SharedString,
}

#[component]
fn ScopedWidgets(props: ScopedWidgetsProps) -> impl IntoElement {
    let pfx = props.prefix.clone();
    let tree_items = vec![TreeItem::new("n1", "RootNode").children(vec![TreeItem::new("n2", "ChildNode")])];
    let cols = vec![TableColumn::new("name", "Name")];
    let rows = vec![DataRow::new("r1").cell("name", "Metro")];

    view()
        .w_full()
        .gap(px(8.0))
        .child(
            view()
                .test_id(&format!("{pfx}-bg"))
                .p(px(6.0))
                .bg(move || tokens::background())
                .child(
                    view()
                        .test_id(&format!("{pfx}-accent"))
                        .w(px(24.0))
                        .h(px(12.0))
                        .bg(move || tokens::accent()),
                ),
        )
        .child(
            wp::slider()
                .accessibility_label(format!("{pfx}-slider"))
                .default_value(50.0)
                .show_value(true),
        )
        .child(
            wp::otp_input()
                .accessibility_label(format!("{pfx}-otp"))
                .length(4)
                .default_value("12"),
        )
        .child(
            wp::tree()
                .accessibility_label(format!("{pfx}-tree"))
                .items(tree_items)
                .default_expanded(vec![SharedString::from("n1")]),
        )
        .child(
            wp::data_table()
                .accessibility_label(format!("{pfx}-table"))
                .columns(cols)
                .rows(rows)
                .app_class("h-[140px]"),
        )
}

#[component]
fn ThemeScopeWidgetsHarness() -> impl IntoElement {
    wp::init_with(ThemeMode::Dark, WpAccent::Cyan);

    view()
        .size_full()
        .flex_row()
        .p(px(12.0))
        .gap(px(12.0))
        .bg(move || tokens::background())
        .child(view().flex_1().child(scoped_widgets().prefix("global")))
        .child(
            view().flex_1().child(
                wp::theme_scope()
                    .mode(Some(ThemeMode::Light))
                    .accent(Some(WpAccent::Emerald))
                    .child(scoped_widgets().prefix("scoped")),
            ),
        )
}

#[test]
fn theme_scope_isolates_slider_otp_tree_and_data_table() {
    let mut app = start::<ThemeScopeWidgetsHarness>();

    app.wait_for("text:ChildNode").unwrap();

    let global_bg = app.screen().view_style("id:global-bg").unwrap().unwrap().background_color;
    let global_acc = app.screen().view_style("id:global-accent").unwrap().unwrap().background_color;
    let scoped_bg = app.screen().view_style("id:scoped-bg").unwrap().unwrap().background_color;
    let scoped_acc = app.screen().view_style("id:scoped-accent").unwrap().unwrap().background_color;

    assert_eq!(global_bg, Some(0x000000ff));
    assert_eq!(global_acc, Some(0x1ba1e2ff));
    assert_eq!(scoped_bg, Some(0xffffffff));
    assert_eq!(scoped_acc, Some(0x008a00ff));

    // Verify Slider / OtpInput / Tree / DataTable mounted cleanly in both global and scoped subtrees
    assert!(app.screen().matches("label:global-slider").unwrap());
    assert!(app.screen().matches("label:scoped-slider").unwrap());
    assert!(app.screen().matches("label:global-otp").unwrap());
    assert!(app.screen().matches("label:scoped-otp").unwrap());
    assert!(app.screen().matches("label:global-tree").unwrap());
    assert!(app.screen().matches("label:scoped-tree").unwrap());
    assert!(app.screen().matches("role:grid[global-table]").unwrap());
    assert!(app.screen().matches("role:grid[scoped-table]").unwrap());

    // Verify DataTable background style reflects ThemeScope Light vs global Dark
    let grid_bg = |sel: &str| -> Option<u32> {
        let screen = app.screen();
        let nodes = screen.layout_nodes();
        let mut id = screen.id(sel).unwrap();
        loop {
            if let Some(bg) = screen
                .view_style(&format!("view:{id}"))
                .unwrap()
                .and_then(|s| s.background_color)
            {
                return Some(bg);
            }
            id = nodes.iter().find(|n| n.id == id)?.parent;
        }
    };
    assert_eq!(grid_bg("role:grid[global-table]"), Some(0x000000ff));
    assert_eq!(grid_bg("role:grid[scoped-table]"), Some(0xffffffff));

    // Mutate Tree inside scoped subtree; verify global colors stay untouched
    app.press("text:ChildNode >> nth=1").unwrap();
    app.wait(Duration::from_millis(40)).unwrap();
    assert_eq!(
        app.screen().view_style("id:global-accent").unwrap().unwrap().background_color,
        Some(0x1ba1e2ff)
    );
}

#[component]
fn ControlledNavInner() -> impl IntoElement {
    let nav = use_wp_nav().expect("NavigationFrame provides WpNavController");
    let shell = wp::use_wp_shell().expect("WpShell provides WpShellController");
    let nav_cur = nav.clone();
    let nav_push1 = nav.clone();
    let nav_push2 = nav.clone();
    let nav_push3 = nav.clone();
    let nav_pop = nav.clone();
    let nav_home = nav.clone();
    let shell_lock = shell.clone();
    let shell_dbg = shell.clone();

    view()
        .p(px(12.0))
        .gap(px(8.0))
        .child(text(move || format!("nav={}", nav_cur.current())))
        .child(text(move || format!("depth={}", nav.stack().len())))
        .child(text(move || {
            format!(
                "ws:ac={}:lock={}:ts={}",
                shell_dbg.action_center_open(),
                shell_dbg.is_locked(),
                shell_dbg.task_switcher_open()
            )
        }))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap(px(8.0))
                .child(wp::button("Push1").on_press(move || nav_push1.push("step1")))
                .child(wp::button("Push2").on_press(move || nav_push2.push("step2")))
                .child(wp::button("Push3").on_press(move || nav_push3.push("step3")))
                .child(wp::button("PopOne").on_press(move || {
                    nav_pop.pop();
                }))
                .child(wp::button("GoHome").on_press(move || nav_home.go_home()))
                .child(wp::button("ShellLock").on_press(move || shell_lock.set_locked(true))),
        )
}

#[component]
fn UncontrolledShellControlledNavHarness() -> impl IntoElement {
    wp::init();
    let route = signal(SharedString::from("home"));

    wp::wp_shell()
        .time(Some(SharedString::from("09:30")))
        .action_center(
            wp::action_center()
                .notifications(vec![NotificationItem::new("n1", "SYSTEM", "Uncontrolled AC")]),
        )
        .lock_screen(
            wp::lock_screen()
                .time("09:30")
                .detail("Locked via controller"),
        )
        .task_switcher(
            wp::task_switcher().tasks(vec![TaskCard::new("step1", "Task Step 1").active(true)]),
        )
        .child(
            wp::navigation_frame()
                .route(move || Some(route.get()))
                .on_navigate(move |r: &SharedString| route.set(r.clone()))
                .child(controlled_nav_inner()),
        )
}

#[test]
fn uncontrolled_wp_shell_and_controlled_navigation_frame_backstack() {
    let mut app = start::<UncontrolledShellControlledNavHarness>();

    app.wait_for("text:ws:ac=false:lock=false:ts=false").unwrap();

    // Uncontrolled WpShell StatusBar tap opens ActionCenter; Close Action Center syncs WpShell back to false
    app.press("text:09:30").unwrap();
    app.wait_for("text:Uncontrolled AC").unwrap();
    app.wait_for("text:ws:ac=true:lock=false:ts=false").unwrap();
    app.press("label:Close Action Center").unwrap();
    app.wait_for_gone("text:Uncontrolled AC", Duration::from_millis(500))
        .unwrap();
    app.wait_for("text:ws:ac=false:lock=false:ts=false").unwrap();

    // Uncontrolled WpShell LockScreen sync: ShellLock -> Unlock resets WpShell locked to false
    app.press("role:button[ShellLock]").unwrap();
    app.wait_for("text:Locked via controller").unwrap();
    app.press("role:button[Unlock]").unwrap();
    app.wait_for_gone("text:Locked via controller", Duration::from_millis(500))
        .unwrap();
    app.wait_for("text:ws:ac=false:lock=false:ts=false").unwrap();

    // Controlled NavigationFrame multi-step push -> pop() -> push -> go_home()
    app.wait_for("text:nav=home").unwrap();
    app.wait_for("text:depth=1").unwrap();
    app.press("role:button[Push1]").unwrap();
    app.wait_for("text:nav=step1").unwrap();
    app.wait_for("text:depth=2").unwrap();
    app.press("role:button[Push2]").unwrap();
    app.wait_for("text:nav=step2").unwrap();
    app.wait_for("text:depth=3").unwrap();
    app.press("role:button[PopOne]").unwrap();
    app.wait_for("text:nav=step1").unwrap();
    app.wait_for("text:depth=2").unwrap();
    app.press("role:button[Push3]").unwrap();
    app.wait_for("text:nav=step3").unwrap();
    app.wait_for("text:depth=3").unwrap();
    app.press("role:button[GoHome]").unwrap();
    app.wait_for("text:nav=home").unwrap();
    app.wait_for("text:depth=1").unwrap();

    // Uncontrolled WpShell Back long-press opens TaskSwitcher; selecting card closes and syncs ts=false
    app.long_press("label:Back (hold for Task Switcher)").unwrap();
    app.wait_for("text:RUNNING APPS").unwrap();
    app.wait_for("text:ws:ac=false:lock=false:ts=true").unwrap();
    app.press("role:button[Task Step 1]").unwrap();
    app.wait_for_gone("text:RUNNING APPS", Duration::from_millis(500))
        .unwrap();
    app.wait_for("text:ws:ac=false:lock=false:ts=false").unwrap();
}

#[component]
fn ActionCommandMenusHarness() -> impl IntoElement {
    wp::init();

    let ac_open = signal(true);
    let qa = signal(vec![
        QuickActionItem::new("wifi", "wi-fi", IconName::Wifi).active(true),
        QuickActionItem::new("bt", "bluetooth", IconName::Share).active(false),
    ]);
    let cmd_query = signal(SharedString::default());
    let cmd_cancelled = signal(0_u32);
    let cmd_selected = signal(SharedString::from("none"));
    let ctx_checked = signal(false);
    let ctx_count = signal(0_u32);
    let dd_checked = signal(false);
    let dd_count = signal(0_u32);

    view()
        .size_full()
        .p(px(16.0))
        .gap(px(10.0))
        .bg(move || tokens::background())
        .child(text(move || {
            let wifi_on = qa.get().iter().find(|i| i.id == "wifi").is_some_and(|i| i.active);
            let bt_on = qa.get().iter().find(|i| i.id == "bt").is_some_and(|i| i.active);
            format!("qa:wifi={wifi_on}:bt={bt_on}")
        }))
        .child(text(move || {
            format!(
                "cmd:q={}:cancel={}:sel={}",
                cmd_query.get(),
                cmd_cancelled.get(),
                cmd_selected.get()
            )
        }))
        .child(text(move || {
            format!(
                "checks:ctx={}:{}:dd={}:{}",
                ctx_checked.get(),
                ctx_count.get(),
                dd_checked.get(),
                dd_count.get()
            )
        }))
        .child(
            wp::command()
                .on_query_change(move |q: &SharedString| cmd_query.set(q.clone()))
                .on_cancel(move || cmd_cancelled.update(|n| *n += 1))
                .on_select(move |id: &SharedString| cmd_selected.set(id.clone()))
                .child(wp::command_input().placeholder("Search commands"))
                .child(
                    wp::command_list()
                        .child(wp::command_empty().text("Nothing matched"))
                        .child(wp::command_item().value("sync").label("Sync Now"))
                        .child(wp::command_item().value("lock").label("Lock Device"))
                        .child(wp::button("CmdEscapeTarget")),
                ),
        )
        .child(
            wp::context_menu()
                .child(wp::context_menu_trigger().child(wp::button("OpenCtxMenu")))
                .child(
                    wp::context_menu_content()
                        .child(
                            wp::context_menu_checkbox_item()
                                .label("CtxUncontrolledCheck")
                                .default_checked(false)
                                .on_checked_change(move |v: &bool| {
                                    ctx_checked.set(*v);
                                    ctx_count.update(|n| *n += 1);
                                }),
                        )
                        .child(wp::context_menu_item().label("CloseCtx")),
                ),
        )
        .child(
            wp::dropdown_menu()
                .child(wp::dropdown_menu_trigger().label("OpenDdMenu"))
                .child(
                    wp::dropdown_menu_content().child(
                        wp::dropdown_menu_checkbox_item()
                            .label("DdUncontrolledCheck")
                            .default_checked(false)
                            .on_checked_change(move |v: &bool| {
                                dd_checked.set(*v);
                                dd_count.update(|n| *n += 1);
                            }),
                    ),
                ),
        )
        .child(
            wp::action_center()
                .open(move || Some(ac_open.get()))
                .on_open_change(move |v: &bool| ac_open.set(*v))
                .quick_actions(move || Some(qa.get()))
                .on_quick_action(move |id: &SharedString| {
                    let target = id.clone();
                    qa.update(|list| {
                        for item in list.iter_mut() {
                            if item.id == target {
                                item.active = !item.active;
                            }
                        }
                    });
                }),
        )
}

#[test]
fn controlled_action_center_composable_command_and_uncontrolled_menu_checkboxes() {
    let mut app = start::<ActionCommandMenusHarness>();

    // Controlled ActionCenter quick_actions toggle updates state without internal drift
    app.wait_for("text:qa:wifi=true:bt=false").unwrap();
    app.press("text:bluetooth").unwrap();
    app.wait_for("text:qa:wifi=true:bt=true").unwrap();
    app.press("text:wi-fi").unwrap();
    app.wait_for("text:qa:wifi=false:bt=true").unwrap();
    app.press("label:Close Action Center").unwrap();
    app.wait_for_gone("label:Close Action Center", Duration::from_millis(500))
        .unwrap();

    // Composable Command: typing emits QueryChange, and Escape on empty query emits Cancel
    app.type_text("text:Search commands", "sync").unwrap();
    app.wait_for("text:cmd:q=sync:cancel=0:sel=none").unwrap();
    app.press("text:Sync Now").unwrap();
    app.wait_for("text:cmd:q=sync:cancel=0:sel=sync").unwrap();
    app.clear("text:sync").unwrap();
    app.wait_for("text:cmd:q=:cancel=0:sel=sync").unwrap();
    // Focus non-input child inside composable Command via Tab so Escape bubbles to Command::on_key_down
    app.press_key("Tab").unwrap();
    app.press_key("Escape").unwrap();
    app.wait_for("text:cmd:q=:cancel=1:sel=sync").unwrap();

    // Uncontrolled ContextMenuCheckboxItem toggles false -> true -> false
    app.right_click("text:openctxmenu").unwrap();
    app.wait_for("text:ctxuncontrolledcheck").unwrap();
    app.press("text:ctxuncontrolledcheck").unwrap();
    app.wait_for("text:checks:ctx=true:1:dd=false:0").unwrap();
    app.wait(Duration::from_millis(200)).unwrap();
    if !app.shows("text:ctxuncontrolledcheck") {
        app.right_click("text:openctxmenu").unwrap();
        app.wait_for("text:ctxuncontrolledcheck").unwrap();
    }
    app.press("text:ctxuncontrolledcheck").unwrap();
    app.wait_for("text:checks:ctx=false:2:dd=false:0").unwrap();
    // Dismiss ContextMenu modal via regular ContextMenuItem
    app.press("text:closectx").unwrap();
    app.wait_for_gone("text:ctxuncontrolledcheck", Duration::from_millis(500))
        .unwrap();

    // Uncontrolled DropdownMenuCheckboxItem toggles false -> true -> false (using trigger slot -> base_menu)
    app.press("text:openddmenu").unwrap();
    app.wait_for("text:dduncontrolledcheck").unwrap();
    app.press("text:dduncontrolledcheck").unwrap();
    app.wait_for("text:checks:ctx=false:2:dd=true:1").unwrap();
    app.wait(Duration::from_millis(200)).unwrap();
    if !app.shows("text:dduncontrolledcheck") {
        app.press("text:openddmenu").unwrap();
        app.wait_for("text:dduncontrolledcheck").unwrap();
    }
    app.press("text:dduncontrolledcheck").unwrap();
    app.wait_for("text:checks:ctx=false:2:dd=false:2").unwrap();
}
