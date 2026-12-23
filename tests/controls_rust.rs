//! Black-box Rust API acceptance tests using `nsh_testing::Headless`.

use std::time::Duration;

use nsh_core::{Size as Viewport, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::{DragOptions, Headless};
use nsh_wpui::{
    self as wp, AppListItem, CameraCaptureResult, CameraLensFilter, CameraLensItem,
    CortanaCard, DataRow, IconName, InkColorRole, InkPoint, InkStroke, ListViewItem,
    ListViewReorderEvent, ListViewSelectionMode, LockWallpaperMode, MapCoord, MapLayer,
    MapPushpin, MapRoute, MediaRepeatMode, NetworkType, NotificationItem, OobeWizardEvent,
    PasswordRevealMode, PhoneCallState, PickerContactItem, PickerFileEntry, PickerPhoneChoice,
    PickerPhotoItem, PickerRingtoneItem, QuickActionItem, SelectItem, SharePayload,
    ShareTargetApp, SliderValue, StartScreenEvent, StartScreenView, StartTileItem, StartTileSize,
    TableColumn, TaskCard, Theme, ThemeMode, TreeItem, WpAccent, WpWallpaperPreset, tokens,
    use_wp_nav,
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
    app.press("text:clear all").unwrap();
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
    app.right_click("text:OpenCtxMenu").unwrap();
    app.wait_for("text:ctxuncontrolledcheck").unwrap();
    app.press("text:ctxuncontrolledcheck").unwrap();
    app.wait_for("text:checks:ctx=true:1:dd=false:0").unwrap();
    app.wait(Duration::from_millis(200)).unwrap();
    if !app.shows("text:ctxuncontrolledcheck") {
        app.right_click("text:OpenCtxMenu").unwrap();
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


// ============================================================================
// R1–R3 Acceptance & Regression Tests
// ============================================================================

#[component]
fn MediaInkMapHarness() -> impl IntoElement {
    wp::init();

    let mp_playing = signal(false);
    let mp_repeat = signal(MediaRepeatMode::Off);
    let mp_shuffle = signal(false);
    let mp_muted = signal(false);
    let mp_next = signal(0_u32);
    let mp_prev = signal(0_u32);

    let initial_strokes = vec![InkStroke {
        id: "seed-1".into(),
        color: InkColorRole::Accent,
        width: 3.0,
        points: vec![InkPoint::new(20.0, 20.0, 0.5), InkPoint::new(80.0, 40.0, 0.5)],
    }];
    let ink_count = signal(1_usize);
    let ink_cleared = signal(0_u32);

    let map_layer = signal(MapLayer::Road);
    let map_zoom = signal(12.0_f32);
    let map_pin = signal(SharedString::from("none"));
    let pins = vec![MapPushpin::new("needle", "Space Needle", 47.6070, -122.3330)];
    let routes = vec![MapRoute {
        points: vec![
            MapCoord::new(47.6062, -122.3321),
            MapCoord::new(47.6205, -122.3493),
        ],
        label: Some("Downtown".into()),
    }];

    scroll().size_full().child(
        view()
            .w_full()
            .p(px(12.0))
            .gap(px(12.0))
            .bg(move || tokens::background())
            .child(text(move || {
                format!(
                    "mp:play={}:rep={:?}:shuf={}:mute={}:n={}:p={}",
                    mp_playing.get(),
                    mp_repeat.get(),
                    mp_shuffle.get(),
                    mp_muted.get(),
                    mp_next.get(),
                    mp_prev.get()
                )
            }))
            .child(text(move || {
                format!("ink:cnt={}:clr={}", ink_count.get(), ink_cleared.get())
            }))
            .child(text(move || {
                format!(
                    "map:layer={:?}:zoom={:.0}:pin={}",
                    map_layer.get(),
                    map_zoom.get(),
                    map_pin.get()
                )
            }))
            .child(
                wp::media_player()
                    .title(Some(SharedString::from("Lumia Anthem")))
                    .artist(Some(SharedString::from("Zune Studio")))
                    .duration(120.0)
                    .on_play_change(move |v: &bool| mp_playing.set(*v))
                    .on_repeat_change(move |r: &MediaRepeatMode| mp_repeat.set(*r))
                    .on_shuffle_change(move |s: &bool| mp_shuffle.set(*s))
                    .on_muted_change(move |m: &bool| mp_muted.set(*m))
                    .on_next(move || mp_next.update(|n| *n += 1))
                    .on_prev(move || mp_prev.update(|n| *n += 1)),
            )
            .child(
                wp::ink_presenter()
                    .default_strokes(initial_strokes)
                    .height(140.0)
                    .on_strokes_change(move |list: &Vec<InkStroke>| ink_count.set(list.len()))
                    .on_clear(move || ink_cleared.update(|n| *n += 1)),
            )
            .child(
                wp::wp_map()
                    .height(200.0)
                    .pushpins(pins)
                    .routes(routes)
                    .on_layer_change(move |l: &MapLayer| map_layer.set(*l))
                    .on_zoom_change(move |z: &f32| map_zoom.set(*z))
                    .on_pushpin_press(move |id: &SharedString| map_pin.set(id.clone())),
            ),
    )
}

#[test]
fn r1_media_player_ink_presenter_and_map_work_interactively() {
    let mut app = start::<MediaInkMapHarness>();

    // MediaPlayer: play -> next -> prev -> shuffle -> mute
    app.wait_for("text:mp:play=false:rep=Off:shuf=false:mute=false:n=0:p=0")
        .unwrap();
    app.press("role:button[Play]").unwrap();
    app.wait_for("role:button[Pause]").unwrap();
    app.press("role:button[Next track]").unwrap();
    app.press("role:button[Previous track]").unwrap();
    app.press("text:shuffle").unwrap();
    app.press("role:button[Mute]").unwrap();
    app.wait_for("text:mp:play=true:rep=Off:shuf=true:mute=true:n=1:p=1")
        .unwrap();

    // InkPresenter: draw a stroke via drag -> undo -> clear
    app.wait_for("text:ink:cnt=1:clr=0").unwrap();
    app.drag(
        "label:Ink canvas",
        Point::new(px(60.0), px(30.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:ink:cnt=2:clr=0").unwrap();
    app.press("label:Undo ink stroke").unwrap();
    app.wait_for("text:ink:cnt=1:clr=0").unwrap();
    app.press("label:Clear ink").unwrap();
    app.wait_for("text:ink:cnt=0:clr=1").unwrap();

    // Map: zoom in, switch layer, tap pushpin
    app.wait_for("text:map:layer=Road:zoom=12:pin=none").unwrap();
    app.press("label:Zoom in").unwrap();
    app.press("label:Switch map layer").unwrap();
    app.press("label:Space Needle").unwrap();
    app.wait_for("text:map:layer=Transit:zoom=13:pin=needle").unwrap();
}

#[component]
fn CameraZoomListGridHarness() -> impl IntoElement {
    wp::init();

    let cam_cap = signal(SharedString::from("none"));
    let cam_lens = signal(CameraLensFilter::None);
    let lens_sel = signal(SharedString::from("none"));
    let zoom_out = signal(false);
    let list_reorders = signal(0_u32);
    let list_order = signal(SharedString::from("a,b,c"));
    let list_sel = signal(SharedString::default());
    let behind_clicks = signal(0_u32);

    let list_items = vec![
        ListViewItem::new("a", "Alpha").subtitle("First"),
        ListViewItem::new("b", "Beta").subtitle("Second"),
        ListViewItem::new("c", "Gamma").subtitle("Third"),
    ];

    view()
        .relative()
        .size_full()
        .child(
            scroll().size_full().child(
                view()
                    .w_full()
                    .p(px(12.0))
                    .gap(px(10.0))
                    .bg(move || tokens::background())
                    .child(text(move || {
                        format!(
                            "cam:cap={}:lens={:?}:standalone_lens={}",
                            cam_cap.get(),
                            cam_lens.get(),
                            lens_sel.get()
                        )
                    }))
                    .child(text(move || format!("sz={}", zoom_out.get())))
                    .child(text(move || {
                        format!(
                            "lv:r={}:ord={}:sel={}",
                            list_reorders.get(),
                            list_order.get(),
                            list_sel.get()
                        )
                    }))
                    .child(text(move || format!("grid_behind={}", behind_clicks.get())))
                    .child(
                        wp::button("ClickThroughGrid")
                            .on_press(move || behind_clicks.update(|n| *n += 1)),
                    )
                    .child(
                        wp::camera_viewfinder()
                            .height(340.0)
                            .on_capture(move |res: &CameraCaptureResult| {
                                cam_cap.set(format!("iso{}:{}", res.iso, res.shutter_label).into());
                            })
                            .on_lens_change(move |f: &CameraLensFilter| cam_lens.set(*f)),
                    )
                    .child(
                        wp::lens()
                            .on_select(move |item: &CameraLensItem| lens_sel.set(item.id.clone())),
                    )
                    .child(
                        wp::semantic_zoom()
                            .zoomed_out(move || Some(zoom_out.get()))
                            .on_view_change(move |v: &bool| zoom_out.set(*v))
                            .zoomed_out_view(wp::body("ZoomedOutOverview"))
                            .child(wp::body("ZoomedInDetail")),
                    )
                    .child(
                        wp::list_view()
                            .items(list_items)
                            .selection_mode(ListViewSelectionMode::Single)
                            .show_reorder_toggle(true)
                            .on_selection_change(move |ids: &Vec<SharedString>| {
                                list_sel.set(ids.join(",").into());
                            })
                            .on_reorder(move |ev: &ListViewReorderEvent| {
                                list_reorders.update(|n| *n += 1);
                                let joined: Vec<&str> =
                                    ev.items.iter().map(|i| i.id.as_ref()).collect();
                                list_order.set(joined.join(",").into());
                            }),
                    ),
            ),
        )
        .child(wp::metro_grid_helper().visible(true))
}

#[test]
fn r1_camera_lens_semantic_zoom_listview_and_metro_grid_helper() {
    let mut app = start::<CameraZoomListGridHarness>();

    // MetroGridHelper has pointer_events(None) so buttons beneath remain clickable
    app.press("role:button[ClickThroughGrid]").unwrap();
    app.wait_for("text:grid_behind=1").unwrap();

    // CameraViewfinder: open ISO arc dial, increase ISO (200 -> 400), open Lenses, pick Noir Mono, capture
    app.press("label:Adjust ISO").unwrap();
    app.wait_for("label:Increase parameter").unwrap();
    app.press("label:Increase parameter").unwrap();
    app.press("label:Close arc dial").unwrap();
    app.press("label:Lenses").unwrap();
    app.press("label:Noir Mono >> nth=0").unwrap();
    app.press("label:Capture photo").unwrap();
    app.wait_for("text:cam:cap=iso400:1/125:lens=Mono:standalone_lens=none")
        .unwrap();

    // Standalone Lens
    app.press("label:Vivid >> nth=1").unwrap();
    app.wait_for("text:cam:cap=iso400:1/125:lens=Mono:standalone_lens=vivid")
        .unwrap();

    // SemanticZoom toggle
    app.wait_for("text:ZoomedInDetail").unwrap();
    app.press("label:Zoom out").unwrap();
    app.wait_for("text:sz=true").unwrap();
    app.wait_for("text:ZoomedOutOverview").unwrap();
    app.press("label:Zoom in").unwrap();
    app.wait_for("text:sz=false").unwrap();

    // ListView selection + reorder mode Move Up/Down
    app.press("role:button[Beta]").unwrap();
    app.wait_for("text:lv:r=0:ord=a,b,c:sel=b").unwrap();
    app.press("label:Reorder items").unwrap();
    app.press("label:Move Beta up").unwrap();
    app.wait_for("text:lv:r=1:ord=b,a,c:sel=b").unwrap();
}

#[component]
fn PivotPanoramaSlideGroupStatusHarness() -> impl IntoElement {
    wp::init();

    let piv = signal(SharedString::from("one"));
    let pan = signal(0_u32);
    let trig = signal(0_u64);
    let airplane = signal(false);

    view()
        .size_full()
        .p(px(12.0))
        .gap(px(10.0))
        .bg(move || tokens::background())
        .child(
            wp::status_bar()
                .time(Some(SharedString::from("11:45")))
                .network_type(NetworkType::HspaPlus)
                .signal(5)
                .roaming(true)
                .bluetooth(true)
                .battery_saver(true)
                .vibrate(true)
                .quiet_hours(true)
                .driving_mode(true)
                .location_active(true)
                .media_playing(true)
                .airplane(move || airplane.get()),
        )
        .child(
            view()
                .flex_row()
                .gap(px(8.0))
                .child(wp::button("ToggleAirplane").on_press(move || airplane.update(|v| *v = !*v)))
                .child(wp::button("RetriggerSlide").on_press(move || trig.update(|n| *n += 1))),
        )
        .child(text(move || {
            format!("piv={}:pan={}:air={}", piv.get(), pan.get(), airplane.get())
        }))
        .child(
            wp::slide_in_animation_group()
                .trigger(move || trig.get())
                .delay_ms(20.0)
                .child(
                    wp::pivot()
                        .active(move || Some(piv.get()))
                        .on_change(move |v: &SharedString| piv.set(v.clone()))
                        .child(
                            wp::pivot_item()
                                .header("one")
                                .value("one")
                                .child(view().test_id("piv-p1").w_full().h(px(80.0)).child(wp::body("Panel1"))),
                        )
                        .child(
                            wp::pivot_item()
                                .header("two")
                                .value("two")
                                .child(view().test_id("piv-p2").w_full().h(px(80.0)).child(wp::body("Panel2"))),
                        )
                        .child(
                            wp::pivot_item()
                                .header("three")
                                .value("three")
                                .child(view().test_id("piv-p3").w_full().h(px(80.0)).child(wp::body("Panel3"))),
                        ),
                ),
        )
        .child(
            view().h(px(180.0)).child(
                wp::panorama()
                    .title("hub")
                    .active(move || Some(pan.get()))
                    .on_change(move |i: &u32| pan.set(*i))
                    .child(wp::panorama_section().header("s0").child(wp::body("Sec0")))
                    .child(wp::panorama_section().header("s1").child(wp::body("Sec1")))
                    .child(wp::panorama_section().header("s2").child(wp::body("Sec2"))),
            ),
        )
}

#[test]
fn r1_pivot_panorama_wrap_slide_group_and_full_statusbar() {
    let mut app = start::<PivotPanoramaSlideGroupStatusHarness>();

    app.wait_for("text:H+").unwrap();
    app.wait_for("text:11:45").unwrap();
    app.press("role:button[ToggleAirplane]").unwrap();
    app.wait_for_gone("text:H+", Duration::from_millis(500)).unwrap();

    // Pivot swipe left from "one" -> "two" -> "three" -> wraps to "one"
    app.drag(
        "id:piv-p1",
        Point::new(px(-140.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:Panel2").unwrap();
    app.wait(Duration::from_millis(320)).unwrap();
    app.drag(
        "id:piv-p2",
        Point::new(px(-140.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:Panel3").unwrap();
    app.wait(Duration::from_millis(320)).unwrap();
    app.drag(
        "id:piv-p3",
        Point::new(px(-140.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:Panel1").unwrap();

    // Swipe right from "one" wraps backwards to "three"
    app.wait(Duration::from_millis(320)).unwrap();
    app.drag(
        "id:piv-p1",
        Point::new(px(140.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:Panel3").unwrap();

    // Panorama swipe right from 0 wraps to 2
    app.drag(
        "text:Sec0",
        Point::new(px(120.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:piv=three:pan=2:air=true").unwrap();
    app.press("role:button[RetriggerSlide]").unwrap();
}

#[component]
fn SoftInputHarness() -> impl IntoElement {
    wp::init();

    let wf_val = signal(SharedString::default());
    let wf_sub = signal(SharedString::from("none"));
    let dial_val = signal(SharedString::default());
    let dial_call = signal(SharedString::from("none"));
    let pin_sub = signal(SharedString::from("none"));
    let pin_cancel = signal(0_u32);

    scroll().size_full().child(
        view()
            .w_full()
            .p(px(12.0))
            .gap(px(10.0))
            .bg(move || tokens::background())
            .child(text(move || {
                format!("wf={}:sub={}", wf_val.get(), wf_sub.get())
            }))
            .child(text(move || {
                format!("dial={}:call={}", dial_val.get(), dial_call.get())
            }))
            .child(text(move || {
                format!("pin={}:can={}", pin_sub.get(), pin_cancel.get())
            }))
            .child(
                view().test_id("wf-box").child(
                    wp::word_flow_keyboard()
                        .value(move || Some(wf_val.get()))
                        .on_change(move |v: &SharedString| wf_val.set(v.clone()))
                        .on_submit(move |v: &SharedString| wf_sub.set(v.clone())),
                ),
            )
            .child(
                view().test_id("dial-box").child(
                    wp::phone_dialer_pad()
                        .value(move || Some(dial_val.get()))
                        .on_change(move |v: &SharedString| dial_val.set(v.clone()))
                        .on_call(move |v: &SharedString| dial_call.set(v.clone())),
                ),
            )
            .child(
                view().test_id("pin-box").child(
                    wp::pin_pad()
                        .min_length(4)
                        .max_length(6)
                        .on_submit(move |p: &SharedString| pin_sub.set(p.clone()))
                        .on_cancel(move || pin_cancel.update(|n| *n += 1)),
                ),
            ),
    )
}

#[test]
fn r2_word_flow_dialer_pad_and_pin_pad() {
    let mut app = start::<SoftInputHarness>();

    // WordFlowKeyboard: type "hi", switch to 123& symbols, type "1", switch back, submit
    app.press("id:wf-box >> role:button[h]").unwrap();
    app.press("id:wf-box >> role:button[i]").unwrap();
    app.wait_for("text:wf=hi:sub=none").unwrap();
    app.press("id:wf-box >> role:button[123&]").unwrap();
    app.press("id:wf-box >> role:button[1]").unwrap();
    app.press("id:wf-box >> role:button[Backspace]").unwrap();
    app.press("id:wf-box >> role:button[abc]").unwrap();
    app.press("id:wf-box >> role:button[enter]").unwrap();
    app.wait_for("text:wf=hi:sub=hi").unwrap();

    // PhoneDialerPad: long-press 0 for '+', tap 2, 0, call
    app.long_press("id:dial-box >> label:0 +").unwrap();
    app.press("id:dial-box >> label:2 ABC").unwrap();
    app.press("id:dial-box >> label:0 +").unwrap();
    app.press("id:dial-box >> role:button[call]").unwrap();
    app.wait_for("text:dial=+20:call=+20").unwrap();

    // PinPad: enter 4 digits (1,2,3,4), submit via OK, then cancel
    app.press("id:pin-box >> role:button[1]").unwrap();
    app.press("id:pin-box >> role:button[2]").unwrap();
    app.press("id:pin-box >> role:button[3]").unwrap();
    app.press("id:pin-box >> role:button[4]").unwrap();
    app.press("id:pin-box >> role:button[OK]").unwrap();
    app.wait_for("text:pin=1234:can=0").unwrap();
    app.press("id:pin-box >> role:button[cancel]").unwrap();
    app.wait_for("text:pin=1234:can=1").unwrap();
}

#[component]
fn AllNinePickersHarness() -> impl IntoElement {
    wp::init();

    let open_idx = signal(0_u32); // 1..=9 selects which picker is open
    let log = signal(SharedString::from("idle"));

    let mut f_dir = PickerFileEntry::default();
    f_dir.path = "/Documents".into();
    f_dir.name = "Documents".into();
    f_dir.is_dir = true;

    let mut f_note = PickerFileEntry::default();
    f_note.path = "/Documents/Note.wdoc".into();
    f_note.name = "Note.wdoc".into();
    f_note.mime = Some("text/plain".into());
    f_note.size_label = Some("4 KB".into());
    let files = vec![f_dir, f_note];

    let mut photo = PickerPhotoItem::default();
    photo.id = "p1".into();
    photo.title = "Sunset".into();
    let photos = vec![photo];

    let mut contact = PickerContactItem::default();
    contact.id = "c1".into();
    contact.name = "Alice".into();
    contact.phone = Some("555-0100".into());
    let contacts = vec![contact];

    let mut ringtone = PickerRingtoneItem::default();
    ringtone.id = "rt1".into();
    ringtone.name = "Lumia Chime".into();
    let ringtones = vec![ringtone];

    let mut share_payload = SharePayload::default();
    share_payload.title = "Hello".into();

    let mut share_target = ShareTargetApp::default();
    share_target.id = "msg".into();
    share_target.name = "ShareMsg".into();

    view()
        .size_full()
        .p(px(12.0))
        .gap(px(6.0))
        .bg(move || tokens::background())
        .child(text(move || format!("picker_log={}", log.get())))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap(px(4.0))
                .children((1..=9_u32).map(move |i| {
                    wp::button(format!("OpenP{i}")).on_press(move || open_idx.set(i))
                })),
        )
        .child(
            wp::file_open_picker()
                .open(move || Some(open_idx.get() == 1))
                .entries(files.clone())
                .on_open_change(move |o: &bool| {
                    if !*o {
                        open_idx.set(0);
                    }
                })
                .on_pick(move |picked: &Vec<PickerFileEntry>| {
                    log.set(format!("fopen:{}", picked[0].name).into());
                }),
        )
        .child(
            wp::file_save_picker()
                .open(move || Some(open_idx.get() == 2))
                .default_name(Some(SharedString::from("Report.wdoc")))
                .entries(files.clone())
                .on_open_change(move |o: &bool| {
                    if !*o {
                        open_idx.set(0);
                    }
                })
                .on_save(move |p: &SharedString| log.set(format!("fsave:{p}").into())),
        )
        .child(
            wp::folder_picker()
                .open(move || Some(open_idx.get() == 3))
                .entries(files)
                .on_open_change(move |o: &bool| {
                    if !*o {
                        open_idx.set(0);
                    }
                })
                .on_pick(move |p: &SharedString| log.set(format!("folder:{p}").into())),
        )
        .child(
            wp::share_picker()
                .open(move || Some(open_idx.get() == 4))
                .payload(share_payload)
                .targets(vec![share_target])
                .on_open_change(move |o: &bool| {
                    if !*o {
                        open_idx.set(0);
                    }
                })
                .on_share_app(move |id: &SharedString| log.set(format!("share:{id}").into())),
        )
        .child(
            wp::open_with_picker()
                .open(move || Some(open_idx.get() == 5))
                .file_path("/Documents/Note.wdoc")
                .on_open_change(move |o: &bool| {
                    if !*o {
                        open_idx.set(0);
                    }
                })
                .on_select_app(move |id: &SharedString| log.set(format!("openwith:{id}").into())),
        )
        .child(
            wp::photo_chooser()
                .open(move || Some(open_idx.get() == 6))
                .photos(photos)
                .on_open_change(move |o: &bool| {
                    if !*o {
                        open_idx.set(0);
                    }
                })
                .on_pick(move |ps: &Vec<PickerPhotoItem>| {
                    log.set(format!("photo:{}", ps[0].id).into());
                }),
        )
        .child(
            wp::contact_picker()
                .open(move || Some(open_idx.get() == 7))
                .contacts(contacts.clone())
                .on_open_change(move |o: &bool| {
                    if !*o {
                        open_idx.set(0);
                    }
                })
                .on_pick(move |cs: &Vec<PickerContactItem>| {
                    log.set(format!("contact:{}", cs[0].name).into());
                }),
        )
        .child(
            wp::phone_number_chooser()
                .open(move || Some(open_idx.get() == 8))
                .contacts(contacts)
                .on_open_change(move |o: &bool| {
                    if !*o {
                        open_idx.set(0);
                    }
                })
                .on_pick(move |ch: &PickerPhoneChoice| {
                    log.set(format!("num:{}", ch.phone).into());
                }),
        )
        .child(
            wp::ringtone_chooser()
                .open(move || Some(open_idx.get() == 9))
                .ringtones(ringtones)
                .on_open_change(move |o: &bool| {
                    if !*o {
                        open_idx.set(0);
                    }
                })
                .on_pick(move |id: &SharedString| log.set(format!("ring:{id}").into())),
        )
}

#[test]
fn r3_all_nine_contract_pickers_open_select_and_confirm() {
    let mut app = start::<AllNinePickersHarness>();

    // 1. FileOpenPicker
    app.press("role:button[OpenP1]").unwrap();
    app.press("label:Documents").unwrap();
    app.press("label:Note.wdoc").unwrap();
    app.press("label:confirm").unwrap();
    app.wait_for("text:picker_log=fopen:Note.wdoc").unwrap();

    // 2. FileSavePicker
    app.press("role:button[OpenP2]").unwrap();
    app.press("label:confirm").unwrap();
    app.wait_for("text:picker_log=fsave:/Documents/Report.wdoc")
        .unwrap();

    // 3. FolderPicker
    app.press("role:button[OpenP3]").unwrap();
    app.press("label:Documents").unwrap();
    app.press("label:confirm").unwrap();
    app.wait_for("text:picker_log=folder:/Documents").unwrap();

    // 4. SharePicker
    app.press("role:button[OpenP4]").unwrap();
    app.press("label:ShareMsg").unwrap();
    app.wait_for("text:picker_log=share:msg").unwrap();

    // 5. OpenWithPicker
    app.press("role:button[OpenP5]").unwrap();
    app.press("label:confirm").unwrap();
    app.wait_for("text:picker_log=openwith:office").unwrap();

    // 6. PhotoChooser
    app.press("role:button[OpenP6]").unwrap();
    app.press("label:Sunset").unwrap();
    app.press("label:confirm").unwrap();
    app.wait_for("text:picker_log=photo:p1").unwrap();

    // 7. ContactPicker
    app.press("role:button[OpenP7]").unwrap();
    app.press("label:Alice").unwrap();
    app.press("label:confirm").unwrap();
    app.wait_for("text:picker_log=contact:Alice").unwrap();

    // 8. PhoneNumberChooser
    app.press("role:button[OpenP8]").unwrap();
    app.press("label:Alice 555-0100").unwrap();
    app.press("label:confirm").unwrap();
    app.wait_for("text:picker_log=num:555-0100").unwrap();

    // 9. RingtoneChooser
    app.press("role:button[OpenP9]").unwrap();
    app.press("label:Preview Lumia Chime").unwrap();
    app.press("label:confirm").unwrap();
    app.wait_for("text:picker_log=ring:rt1").unwrap();
}

#[component]
fn HudOverlaysHarness() -> impl IntoElement {
    wp::init();

    let vol_open = signal(false);
    let ringer = signal(18_u32);
    let oobe_open = signal(false);
    let oobe_done = signal(SharedString::from("pending"));
    let pwr_open = signal(false);
    let pwr_off = signal(false);
    let cort_open = signal(false);
    let cort_last = signal(SharedString::from("none"));
    let inc_open = signal(false);
    let call_open = signal(false);
    let call_muted = signal(false);
    let call_dtmf = signal(SharedString::default());

    view()
        .relative()
        .size_full()
        .p(px(12.0))
        .gap(px(8.0))
        .bg(move || tokens::background())
        .child(text(move || {
            format!(
                "hud:ring={}:oobe={}:pwr={}:cort={}:call={}:mute={}:dtmf={}",
                ringer.get(),
                oobe_done.get(),
                pwr_off.get(),
                cort_last.get(),
                call_open.get(),
                call_muted.get(),
                call_dtmf.get()
            )
        }))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap(px(6.0))
                .child(wp::button("ShowVol").on_press(move || vol_open.set(true)))
                .child(wp::button("ShowOobe").on_press(move || oobe_open.set(true)))
                .child(wp::button("ShowPwr").on_press(move || pwr_open.set(true)))
                .child(wp::button("ShowCortana").on_press(move || cort_open.set(true)))
                .child(wp::button("ShowCall").on_press(move || inc_open.set(true))),
        )
        .child(
            wp::volume_overlay()
                .open(move || Some(vol_open.get()))
                .auto_hide_ms(0)
                .ringer_volume(move || Some(ringer.get()))
                .media_title(Some(SharedString::from("Song")))
                .on_open_change(move |v: &bool| vol_open.set(*v))
                .on_ringer_change(move |v: &u32| ringer.set(*v)),
        )
        .child(
            wp::oobe_wizard()
                .open(move || Some(oobe_open.get()))
                .on_complete(move |ev: &OobeWizardEvent| {
                    if let OobeWizardEvent::Complete { owner_name, .. } = ev {
                        oobe_done.set(owner_name.clone());
                        oobe_open.set(false);
                    }
                }),
        )
        .child(
            wp::power_off_curtain()
                .open(move || Some(pwr_open.get()))
                .threshold(100.0)
                .on_open_change(move |v: &bool| pwr_open.set(*v))
                .on_power_off(move || pwr_off.set(true)),
        )
        .child(
            wp::cortana_overlay()
                .open(move || Some(cort_open.get()))
                .cards(vec![CortanaCard::new("c1", "BRIEFING", "Morning")])
                .on_open_change(move |v: &bool| cort_open.set(*v))
                .on_submit(move |q: &SharedString| cort_last.set(q.clone())),
        )
        .child(
            wp::incoming_call_banner()
                .open(move || Some(inc_open.get()))
                .caller_name("Claire")
                .caller_number("555-0198")
                .on_open_change(move |v: &bool| inc_open.set(*v))
                .on_answer(move || call_open.set(true)),
        )
        .child(
            wp::phone_call_screen()
                .open(move || Some(call_open.get()))
                .caller_name("Claire")
                .caller_number("555-0198")
                .call_state(PhoneCallState::Connected)
                .muted(move || call_muted.get())
                .on_mute_toggle(move |m: &bool| call_muted.set(*m))
                .on_dtmf(move |d: &SharedString| call_dtmf.set(d.clone()))
                .on_end_call(move || call_open.set(false)),
        )
}

#[test]
fn r2_global_hud_overlays_volume_oobe_power_cortana_and_calls() {
    let mut app = start::<HudOverlaysHarness>();

    // VolumeOverlay: expand + increase ringer + dismiss
    app.press("role:button[ShowVol]").unwrap();
    app.press("label:Expand volume controls").unwrap();
    app.wait_for("text:MEDIA + APPS").unwrap();
    app.press("label:Increase ringer + notifications").unwrap();
    app.press("label:Dismiss volume overlay").unwrap();
    app.wait_for("text:hud:ring=19:oobe=pending:pwr=false:cort=none:call=false:mute=false:dtmf=")
        .unwrap();

    // OobeWizard: 4 steps -> finish
    app.press("role:button[ShowOobe]").unwrap();
    app.wait_for("text:hi there").unwrap();
    app.press("role:button[next]").unwrap();
    app.wait_for("text:who are you?").unwrap();
    app.press("role:button[next]").unwrap();
    app.wait_for("text:pick a color").unwrap();
    app.press("role:button[next]").unwrap();
    app.wait_for("text:a few settings").unwrap();
    app.press("role:button[finish]").unwrap();
    app.wait_for("text:hud:ring=19:oobe=Lumia owner:pwr=false:cort=none:call=false:mute=false:dtmf=")
        .unwrap();

    // CortanaOverlay: tap chip "42 * 3" -> close
    app.press("role:button[ShowCortana]").unwrap();
    app.press("text:42 * 3").unwrap();
    app.wait_for("text:= 126").unwrap();
    app.press("label:Close Cortana").unwrap();

    // IncomingCallBanner -> Answer -> PhoneCallScreen (mute + keypad DTMF + end call)
    app.press("role:button[ShowCall]").unwrap();
    app.press("role:button[answer]").unwrap();
    app.press("role:button[mute]").unwrap();
    app.press("role:button[keypad]").unwrap();
    app.press("label:5 JKL").unwrap();
    app.wait_for("text:hud:ring=19:oobe=Lumia owner:pwr=false:cort=42 * 3:call=true:mute=true:dtmf=5")
        .unwrap();
    app.press("role:button[end call]").unwrap();
    app.wait_for("text:hud:ring=19:oobe=Lumia owner:pwr=false:cort=42 * 3:call=false:mute=true:dtmf=5")
        .unwrap();

    // PowerOffCurtain: drag down past threshold -> Goodbye + PowerOff
    app.press("role:button[ShowPwr]").unwrap();
    app.drag(
        "text:slide down to power off",
        Point::new(px(0.0), px(150.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:Goodbye").unwrap();
    app.wait_for("text:hud:ring=19:oobe=Lumia owner:pwr=true:cort=42 * 3:call=false:mute=true:dtmf=5")
        .unwrap();
}

#[component]
fn DeepLockAndStartScreenHarness() -> impl IntoElement {
    wp::init();

    let locked = signal(true);
    let kids_launched = signal(SharedString::from("none"));
    let more_tiles = signal(true);
    let folder_toggles = signal(0_u32);
    let resized_to = signal(SharedString::from("none"));
    let unpinned = signal(SharedString::from("none"));

    let tiles = signal(vec![
        StartTileItem::new("mail", "Mail")
            .size(StartTileSize::Large)
            .icon(IconName::Mail)
            .count(2),
        StartTileItem::new("media-folder", "Media")
            .size(StartTileSize::Medium)
            .children(vec![
                StartTileItem::new("music", "Music").icon(IconName::Music),
                StartTileItem::new("photos", "Photos").icon(IconName::Image),
            ]),
    ]);

    let kids_apps = vec![
        StartTileItem::new("games", "Xbox Games").icon(IconName::Sparkles),
    ];

    view()
        .relative()
        .size_full()
        .bg(move || tokens::background())
        .child(
            view()
                .size_full()
                .flex_col()
                .child(text(move || {
                    format!(
                        "deep:lock={}:kids={}:more={}:ftog={}:res={}:unpin={}",
                        locked.get(),
                        kids_launched.get(),
                        more_tiles.get(),
                        folder_toggles.get(),
                        resized_to.get(),
                        unpinned.get()
                    )
                }))
                .child(
                    wp::button("ToggleDensity")
                        .on_press(move || more_tiles.update(|v| *v = !*v)),
                )
                .child(
                    view().flex_1().child(
                        wp::start_screen()
                            .show_header(true)
                            .more_tiles(move || more_tiles.get())
                            .wallpaper_preset(Some(WpWallpaperPreset::LumiaPrism))
                            .transparent_tiles(true)
                            .tiles(move || tiles.get())
                            .on_folder_toggle(move |_: &SharedString| {
                                folder_toggles.update(|n| *n += 1);
                            })
                            .on_resize(move |ev: &StartScreenEvent| {
                                if let StartScreenEvent::Resize(id, sz) = ev {
                                    resized_to.set(format!("{id}:{sz:?}").into());
                                }
                            })
                            .on_unpin(move |id: &SharedString| unpinned.set(id.clone())),
                    ),
                ),
        )
        .child(
            wp::lock_screen()
                .locked(move || Some(locked.get()))
                .wallpaper_mode(LockWallpaperMode::BingDaily)
                .calendar_title(Some(SharedString::from("Standup")))
                .pin_required(true)
                .expected_pin(Some(SharedString::from("2580")))
                .kids_corner_enabled(true)
                .kids_apps(kids_apps)
                .on_locked_change(move |v: &bool| locked.set(*v))
                .on_kids_corner_launch(move |id: &SharedString| {
                    kids_launched.set(id.clone());
                    locked.set(false);
                }),
        )
}

#[test]
fn r2_deep_lock_screen_pin_kids_corner_and_start_screen_features() {
    let mut app = start::<DeepLockAndStartScreenHarness>();

    // LockScreen: open Kid's Corner, return, then unlock with wrong PIN -> right PIN
    app.wait_for("text:Standup").unwrap();
    app.press("label:Kid's Corner").unwrap();
    app.wait_for("text:KID'S CORNER").unwrap();
    app.press("label:Exit Kid's Corner").unwrap();

    app.press("role:button[Unlock]").unwrap();
    app.wait_for("text:enter PIN").unwrap();
    for d in ["1", "1", "1", "1"] {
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
    app.wait_for("text:deep:lock=false:kids=none:more=true:ftog=0:res=none:unpin=none")
        .unwrap();

    // StartScreen: toggle density, open Live Folder, close folder, enter edit mode -> resize & unpin
    app.press("role:button[ToggleDensity]").unwrap();
    app.press("text:Media").unwrap();
    app.wait_for("label:Close folder").unwrap();
    app.press("label:Close folder").unwrap();
    app.press("text:customize").unwrap();
    app.press("label:Resize tile").unwrap();
    app.press("label:Unpin tile").unwrap();
    app.wait_for("text:deep:lock=false:kids=none:more=false:ftog=1:res=mail:Small:unpin=mail")
        .unwrap();
}

#[component]
fn CompactSwitchAndBadgeCaseHarness() -> impl IntoElement {
    wp::init();
    let enabled = signal(false);
    view()
        .p(px(16.0))
        .gap(px(12.0))
        .child(
            wp::switch()
                .small()
                .label("Hotplug")
                .on_label("已开启")
                .off_label("已关闭")
                .checked(move || Some(enabled.get()))
                .on_change(move |v: &bool| enabled.set(*v)),
        )
        .child(text(move || format!("sw={}", enabled.get())))
        .child(wp::badge("exFAT"))
        .child(wp::badge("exFAT").preserve_case(false))
        .child(wp::button("MacDisk2"))
        .child(wp::button("MacDisk2").preserve_case(false))
        .child(
            wp::title_bar()
                .test_id("tb-custom")
                .h(px(48.0))
                .child(text("CustomBrand"))
                .child(wp::button("Action")),
        )
        .child(
            wp::title_bar()
                .test_id("tb-header")
                .title("MixedCaseTitle")
                .preserve_case(false),
        )
}

#[test]
fn compact_switch_and_badge_preserve_case() {
    let mut app = start::<CompactSwitchAndBadgeCaseHarness>();
    app.wait_for("text:Hotplug").unwrap();
    app.wait_for("text:已关闭").unwrap();
    app.wait_for("text:sw=false").unwrap();
    app.wait_for("text:exFAT").unwrap();
    app.wait_for("text:EXFAT").unwrap();
    app.wait_for("text:MacDisk2").unwrap();
    app.wait_for("text:macdisk2").unwrap();
    app.wait_for("text:CustomBrand").unwrap();
    app.wait_for("text:Action").unwrap();
    app.wait_for("text:MIXEDCASETITLE").unwrap();

    app.press("role:switch[Hotplug]").unwrap();
    app.wait_for("text:已开启").unwrap();
    app.wait_for("text:sw=true").unwrap();
}

#[component]
fn InlineAlignmentHarness() -> impl IntoElement {
    wp::init();
    view()
        .test_id("aligned-row")
        .flex_row()
        .items_center()
        .h(px(48.0))
        .gap(px(12.0))
        .child(text("AnyMacFS").text_size(px(16.0)))
        .child(wp::badge("处理中...").test_id("aligned-badge"))
        .child(wp::button("刷新").small().test_id("aligned-btn"))
}

#[test]
fn inline_controls_respect_parent_items_center() {
    let mut app = start::<InlineAlignmentHarness>();
    app.wait_for("text:AnyMacFS").unwrap();
    let row = app.screen().layout("id:aligned-row").unwrap().unwrap();
    let row_mid = row.bounds.origin.y.0 + row.bounds.size.height.0 / 2.0;
    for sel in ["id:aligned-badge", "id:aligned-btn"] {
        let node = app.screen().layout(sel).unwrap().unwrap();
        let node_mid = node.bounds.origin.y.0 + node.bounds.size.height.0 / 2.0;
        assert!(
            (node_mid - row_mid).abs() <= 1.0,
            "{sel} vertical center {node_mid} != row center {row_mid}"
        );
    }
}

#[component]
fn InlineListPickerSmallHarness() -> impl IntoElement {
    wp::init();
    let val = signal(Some(SharedString::from("300")));
    let items = vec![
        wp::SelectItem::new("60", "1 分钟"),
        wp::SelectItem::new("300", "5 分钟 (默认)"),
        wp::SelectItem::new("900", "15 分钟"),
        wp::SelectItem::new("1800", "30 分钟"),
        wp::SelectItem::new("0", "不自动释放"),
    ];
    view()
        .w(px(320.0))
        .p(px(16.0))
        .child(
            wp::list_picker(items)
                .small()
                .accessibility_label("自动释放内存超时时间")
                .value(move || val.get())
                .on_change(move |v: &Option<SharedString>| val.set(v.clone())),
        )
        .child(text(move || {
            format!("val={}", val.get().unwrap_or_default())
        }))
}

#[test]
fn list_picker_small_five_items_expands_inline_and_updates() {
    let mut app = start::<InlineListPickerSmallHarness>();
    app.wait_for("text:5 分钟 (默认)").unwrap();
    app.wait_for("text:val=300").unwrap();
    app.press("role:combobox[自动释放内存超时时间]").unwrap();
    app.wait_for("text:15 分钟").unwrap();
    assert!(
        app.wait_for_gone("role:button[cancel]", Duration::from_millis(50))
            .is_ok(),
        "5 items should expand inline rather than full-screen"
    );
    app.press("text:15 分钟").unwrap();
    app.wait_for("text:val=900").unwrap();
    app.wait_for_gone("text:30 分钟", Duration::from_millis(50))
        .unwrap();
}

#[component]
fn JoinedToggleGroupAlignmentHarness() -> impl IntoElement {
    wp::init();
    let selected = signal(vec![SharedString::from("b")]);
    view()
        .test_id("tg-row")
        .flex_row()
        .items_center()
        .h(px(48.0))
        .gap(px(12.0))
        .child(text("Align").text_size(px(14.0)))
        .child(
            wp::toggle_group()
                .test_id("tg-strip")
                .small()
                .horizontal()
                .value(move || Some(selected.get()))
                .on_change(move |v: &Vec<SharedString>| selected.set(v.clone()))
                .child(wp::toggle_group_item("a", "Left"))
                .child(wp::toggle_group_item("b", "Center"))
                .child(wp::toggle_group_item("c", "Right")),
        )
        .child(text(move || format!("sel={}", selected.get().join(","))))
}

#[test]
fn joined_toggle_group_respects_parent_items_center_and_toggles() {
    let mut app = start::<JoinedToggleGroupAlignmentHarness>();
    app.wait_for("text:sel=b").unwrap();
    let row = app.screen().layout("id:tg-row").unwrap().unwrap();
    let strip = app.screen().layout("id:tg-strip").unwrap().unwrap();
    let row_mid = row.bounds.origin.y.0 + row.bounds.size.height.0 / 2.0;
    let strip_mid = strip.bounds.origin.y.0 + strip.bounds.size.height.0 / 2.0;
    assert!(
        (strip_mid - row_mid).abs() <= 1.0,
        "joined ToggleGroup vertical center {strip_mid} != row center {row_mid}"
    );
    app.press("text:Right").unwrap();
    app.wait_for("text:sel=c").unwrap();
}

#[component]
fn ToasterOutletRecoveryHarness() -> impl IntoElement {
    wp::init();
    view()
        .size_full()
        .flex_col()
        .child(view().w_full().flex_shrink_0().child(wp::toaster_outlet()))
        .child(wp::button("TriggerDelayed").on_press(|| {
            wp::toast("FirstToast");
            spawn(async move {
                timer(Duration::from_millis(6500)).await;
                wp::toast("SecondToast");
            });
        }))
        .child(wp::button("TriggerErr").on_press(|| {
            wp::toast_with(wp::Toast::new("ErrToast").error());
        }))
}

#[test]
fn toaster_outlet_auto_dismisses_and_recovers_after_hovered_close() {
    wp::dismiss_all_toasts();
    let mut app = start::<ToasterOutletRecoveryHarness>();
    app.press("text:TriggerDelayed").unwrap();
    app.wait_for("text:FirstToast").unwrap();

    // Hovering pauses auto-dismiss past the default 4.5s lifetime.
    app.hover("text:FirstToast").unwrap();
    assert!(
        app.wait_for_gone("text:FirstToast", Duration::from_secs(6))
            .is_err(),
        "hovered toast must stay visible while hovered"
    );

    // Dismissing while hovered without moving the pointer must not freeze subsequent toasts.
    app.press("role:button[Dismiss notification]").unwrap();
    app.wait_for_gone("text:FirstToast", Duration::from_millis(500))
        .unwrap();
    app.wait_for("text:SecondToast").unwrap();
    app.wait_for_gone("text:SecondToast", Duration::from_secs(6))
        .unwrap();

    // Error toasts stay persistent until manually dismissed.
    app.press("text:TriggerErr").unwrap();
    app.wait_for("text:ErrToast").unwrap();
    assert!(
        app.wait_for_gone("text:ErrToast", Duration::from_secs(6))
            .is_err(),
        "error toast must stay visible until dismissed"
    );
    wp::dismiss_all_toasts();
}

#[component]
fn ToasterOutletNoHoverPauseHarness() -> impl IntoElement {
    wp::init();
    view()
        .size_full()
        .flex_col()
        .child(
            view()
                .w_full()
                .flex_shrink_0()
                .child(wp::toaster_outlet().pause_on_hover(false)),
        )
        .child(wp::button("TriggerNoPause").on_press(|| {
            wp::toast("NoPauseToast");
        }))
}

#[test]
fn toaster_outlet_pause_on_hover_false_still_auto_dismisses() {
    wp::dismiss_all_toasts();
    let mut app = start::<ToasterOutletNoHoverPauseHarness>();
    app.press("text:TriggerNoPause").unwrap();
    app.wait_for("text:NoPauseToast").unwrap();
    app.hover("text:NoPauseToast").unwrap();
    app.wait_for_gone("text:NoPauseToast", Duration::from_secs(6))
        .unwrap();
    wp::dismiss_all_toasts();
}
