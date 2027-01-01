//! Categories 6–10 of the pure-Rust NSH-WPUI Gallery:
//! 6. Navigation & Bars (live root StatusBar & ApplicationBar controls, Theme + Accent, ThemeScope, Pivot)
//! 7. Dialogs & Progress (MessageBox, Dialog, Progress, PerformanceProgressBar, ProgressRing, Alert, ErrorBar, Toast)
//! 8. Contract Pickers (all 9 Windows Phone system contract pickers)
//! 9. Media, Maps & Charts (3-tab Pivot: MediaPlayer + InkPresenter, Map + Camera/Lens, Charts)
//! 10. System Overlays & HUD (root-level ActionCenter, LockScreen, TaskSwitcher, Volume, Power, Cortana, Call, OOBE, MetroGridHelper)

use std::rc::Rc;

use nsh_core::prelude::*;
use nsh_wpui::{
    self as wp, AppBarMode, BadgeVariant, BarcodeScanStatus, ButtonVariant, CameraCaptureResult,
    CameraGridMode, CameraLensFilter, CameraLensItem, ChartPoint, ContentDialogResult,
    CropAspectRatio, CropRect, FlyoutPlacement, GlanceNightColor, IconName, InkColorRole,
    MapCoord, MapLayer, MapPushpin, MapRoute, NetworkType, PickerContactItem, PickerFileEntry,
    PickerPhoneChoice, PickerPhotoItem, RecordingState, ResetGearState, SegmentedBarItem,
    SegmentedBarTone, SeriesData, SharePayload, SnapMode, SparklineTrend, TeachingTipPlacement,
    ThemeMode, WpAccent, tokens,
};

/// Live controls for the single root `ApplicationBar` and Panorama launcher (zero fake top/bottom chrome).
#[derive(Clone)]
pub struct RootBarsState {
    pub appbar_mode: Signal<AppBarMode>,
    pub appbar_open: Signal<bool>,
    pub open_panorama: Rc<dyn Fn()>,
}

/// Root-level overlay & HUD launchers wired directly to the single root `WpShell`.
#[derive(Clone)]
pub struct RootOverlayLaunchers {
    pub open_action_center: Rc<dyn Fn()>,
    pub open_lock_screen: Rc<dyn Fn()>,
    pub open_task_switcher: Rc<dyn Fn()>,
    pub open_volume: Rc<dyn Fn()>,
    pub open_power: Rc<dyn Fn()>,
    pub open_cortana: Rc<dyn Fn()>,
    pub open_incoming_call: Rc<dyn Fn()>,
    pub open_phone_call: Rc<dyn Fn()>,
    pub open_oobe: Rc<dyn Fn()>,
    pub open_charms: Rc<dyn Fn()>,
    pub open_glance: Rc<dyn Fn()>,
    pub open_splash: Rc<dyn Fn()>,
    pub open_alarm_curtain: Rc<dyn Fn()>,
    pub open_reset_gear: Rc<dyn Fn()>,
    pub reset_gear_state: Signal<ResetGearState>,
    pub reset_gear_progress: Signal<Option<f32>>,
    pub alarm_last_action: ReadSignal<SharedString>,
    pub glance_color: Signal<GlanceNightColor>,
    pub open_os_shell: Rc<dyn Fn()>,
    pub toggle_grid: Rc<dyn Fn()>,
    pub grid_active: ReadSignal<bool>,
    pub last_event: ReadSignal<SharedString>,
}

const ACCENT_SWATCHES: [(&str, WpAccent); 8] = [
    ("cyan", WpAccent::Cyan),
    ("emerald", WpAccent::Emerald),
    ("cobalt", WpAccent::Cobalt),
    ("magenta", WpAccent::Magenta),
    ("amber", WpAccent::Amber),
    ("crimson", WpAccent::Crimson),
    ("violet", WpAccent::Violet),
    ("teal", WpAccent::Teal),
];

/// Category 6: ApplicationBar, Panorama, Theme/Accent switching, ThemeScope, Pivot, and StatusBar/SystemNavBar previews.
pub fn cat_navigation_bars(bars: RootBarsState) -> AnyElement {
    let cur_mode_label = signal(SharedString::from("Dark"));
    let preview_network = signal(NetworkType::Lte);
    let preview_signal = signal(4_u32);
    let preview_battery = signal(88_u32);
    let preview_airplane = signal(false);
    let preview_roaming = signal(false);
    let preview_vibrate = signal(false);
    let preview_quiet = signal(true);
    let preview_charging = signal(true);
    let preview_can_back = signal(true);
    let nav_event = signal(SharedString::from("none"));
    let pip_idx = signal(0_u32);
    let parallax_x = signal(0.0_f32);
    let snap_mode = signal(SnapMode::SnappedLeft);
    let open_panorama = bars.open_panorama.clone();
    let t = wp::scoped_theme();

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.appbar.title")))
                .description(move || Some(SharedString::from(t!("sec.appbar.desc"))))
                .child(
                    wp::wrap_panel()
                        .child(wp::button("default bar").small().on_press(move || {
                            bars.appbar_mode.set(AppBarMode::Default);
                        }))
                        .child(wp::button("mini bar").small().on_press(move || {
                            bars.appbar_mode.set(AppBarMode::Mini);
                        }))
                        .child(
                            wp::button(move || {
                                if bars.appbar_open.get() {
                                    SharedString::from("collapse drawer")
                                } else {
                                    SharedString::from("expand drawer")
                                }
                            })
                            .small()
                            .primary()
                            .on_press(move || bars.appbar_open.update(|v| *v = !*v)),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("panorama (full-bleed layout)")
                .description(
                    "Launch the full-bleed horizontal parallax Panorama hub showcase without simulator chrome.",
                )
                .child(
                    wp::wrap_panel().child(
                        wp::button("launch Panorama demo")
                            .primary()
                            .on_press(move || open_panorama()),
                    ),
                ),
        )
        .child(
            wp::metro_section()
                .title("theme & windows phone accent")
                .description("Live global Dark/Light theme and official Windows Phone accent palette.")
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(wp::button("dark (OLED)").small().on_press(move || {
                                    wp::set_mode(ThemeMode::Dark);
                                    cur_mode_label.set("Dark".into());
                                }))
                                .child(wp::button("light").small().on_press(move || {
                                    wp::set_mode(ThemeMode::Light);
                                    cur_mode_label.set("Light".into());
                                }))
                                .child(wp::caption(move || {
                                    format!("Mode: {}", cur_mode_label.get())
                                })),
                        )
                        .child(wp::wrap_panel().children(ACCENT_SWATCHES.iter().map(|(label, accent)| {
                            let a = *accent;
                            let lbl = *label;
                            wp::button(lbl).small().on_press(move || {
                                wp::set_accent(a);
                                wp::toast(format!("Accent: {lbl}"));
                            })
                        }))),
                ),
        )
        .child(
            wp::metro_section()
                .title("themescope (local override)")
                .description(
                    "Scoped subtree using Light + Emerald without altering the global Dark shell.",
                )
                .child(
                    wp::theme_scope()
                        .mode(Some(ThemeMode::Light))
                        .accent(Some(WpAccent::Emerald))
                        .child(
                            view()
                                .w_full()
                                .p(px(tokens::SPACE_4))
                                .gap(px(tokens::SPACE_2))
                                .bg(move || tokens::background())
                                .border_1()
                                .border_color(move || tokens::border())
                                .child(wp::subtitle("scoped light + emerald"))
                                .child(
                                    wp::wrap_panel()
                                        .child(wp::button("scoped primary").primary())
                                        .child(
                                            wp::badge("emerald").variant(BadgeVariant::Accent),
                                        ),
                                ),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("pivot")
                .description(
                    "Standalone Windows Phone Pivot with light typography headers and swipeable content.",
                )
                .child(
                    wp::pivot()
                        .default_active("all")
                        .child(
                            wp::pivot_item()
                                .value("all")
                                .header("all")
                                .child(wp::body(
                                    "All recent items across Mail, People, and OneDrive.",
                                )),
                        )
                        .child(
                            wp::pivot_item()
                                .value("unread")
                                .header("unread")
                                .child(wp::body("4 unread conversations awaiting reply.")),
                        )
                        .child(
                            wp::pivot_item()
                                .value("flagged")
                                .header("flagged")
                                .child(wp::body("2 flagged specifications for Windows Phone.")),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || {
                    if wp::is_chinese() {
                        SharedString::from("导航分层：wp7/8 原生与桌面扩展")
                    } else {
                        SharedString::from("navigation tiers: wp7/8 native vs desktop extensions")
                    }
                })
                .description(move || {
                    Some(SharedString::from(if wp::is_chinese() {
                        "区分移动原生 Metro 导航体系与跨端桌面扩展组件，均采用无阴影平直角 Metro 视觉。"
                    } else {
                        "Clear separation between native Windows Phone 7/8 navigation chrome and cross-platform desktop extensions."
                    }))
                })
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            wp::caption(move || {
                                if wp::is_chinese() {
                                    SharedString::from("WP7/8 原生导航（PIVOT / PANORAMA / APPLICATIONBAR）")
                                } else {
                                    SharedString::from("WP7/8 NATIVE NAVIGATION (PIVOT / PANORAMA / APPLICATIONBAR)")
                                }
                            })
                            .font_weight(FontWeight::BOLD)
                            .text_color(move || tokens::accent()),
                        )
                        .child(wp::body(move || {
                            if wp::is_chinese() {
                                SharedString::from(
                                    "移动端默认优先使用 Pivot 横向分页、Panorama 全幅视差枢纽与底部 ApplicationBar（72pt）。",
                                )
                            } else {
                                SharedString::from(
                                    "Primary mobile navigation uses Pivot tabs, full-bleed Panorama hubs, and the bottom 72pt ApplicationBar.",
                                )
                            }
                        }))
                        .child(
                            wp::caption(move || {
                                if wp::is_chinese() {
                                    SharedString::from("跨端桌面扩展（SIDEBAR / TABS / MENUBAR / MASTERDETAILS）")
                                } else {
                                    SharedString::from("DESKTOP EXTENSIONS (SIDEBAR / TABS / MENUBAR / MASTERDETAILS)")
                                }
                            })
                            .font_weight(FontWeight::BOLD)
                            .text_color(move || tokens::subtle()),
                        )
                        .child(wp::body(move || {
                            if wp::is_chinese() {
                                SharedString::from(
                                    "面向桌面与平板宽屏提供 Sidebar、Tabs、Menubar 与 MasterDetails，保留公开 API 并统一 Metro 排版风格。",
                                )
                            } else {
                                SharedString::from(
                                    "Desktop and tablet layouts add Sidebar, Tabs, Menubar, and MasterDetails while preserving Metro visual discipline.",
                                )
                            }
                        })),
                ),
        )
        .child(
            wp::metro_section()
                .title("statusbar (component preview)")
                .description(
                    "Interactive StatusBar component preview (keeps real app chrome clean).",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::status_bar()
                                .time("10:24")
                                .network_type(move || preview_network.get())
                                .signal(move || preview_signal.get())
                                .airplane(move || preview_airplane.get())
                                .roaming(move || preview_roaming.get())
                                .vibrate(move || preview_vibrate.get())
                                .quiet_hours(move || preview_quiet.get())
                                .battery(move || preview_battery.get())
                                .charging(move || preview_charging.get()),
                        )
                        .child(
                            wp::wrap_panel()
                                .child(wp::button("cycle network").small().on_press(move || {
                                    preview_network.update(|n| {
                                        *n = match *n {
                                            NetworkType::Lte => NetworkType::HspaPlus,
                                            NetworkType::HspaPlus => NetworkType::ThreeG,
                                            NetworkType::ThreeG => NetworkType::Edge,
                                            NetworkType::Edge => NetworkType::None,
                                            NetworkType::None => NetworkType::Lte,
                                            _ => NetworkType::Lte,
                                        };
                                    });
                                }))
                                .child(wp::button("signal +").small().on_press(move || {
                                    preview_signal.update(|s| *s = (*s + 1) % 6);
                                }))
                                .child(wp::button("battery -10%").small().on_press(move || {
                                    preview_battery.update(|b| {
                                        *b = if *b <= 15 { 100 } else { *b - 10 };
                                    });
                                }))
                                .child(
                                    wp::button(move || {
                                        if preview_airplane.get() {
                                            SharedString::from("airplane: on")
                                        } else {
                                            SharedString::from("airplane: off")
                                        }
                                    })
                                    .small()
                                    .on_press(move || preview_airplane.update(|v| *v = !*v)),
                                )
                                .child(
                                    wp::button(move || {
                                        if preview_roaming.get() {
                                            SharedString::from("roaming: on")
                                        } else {
                                            SharedString::from("roaming: off")
                                        }
                                    })
                                    .small()
                                    .on_press(move || preview_roaming.update(|v| *v = !*v)),
                                )
                                .child(
                                    wp::button(move || {
                                        if preview_vibrate.get() {
                                            SharedString::from("vibrate: on")
                                        } else {
                                            SharedString::from("vibrate: off")
                                        }
                                    })
                                    .small()
                                    .on_press(move || preview_vibrate.update(|v| *v = !*v)),
                                )
                                .child(
                                    wp::button(move || {
                                        if preview_quiet.get() {
                                            SharedString::from("quiet: on")
                                        } else {
                                            SharedString::from("quiet: off")
                                        }
                                    })
                                    .small()
                                    .on_press(move || preview_quiet.update(|v| *v = !*v)),
                                )
                                .child(
                                    wp::button(move || {
                                        if preview_charging.get() {
                                            SharedString::from("charging: on")
                                        } else {
                                            SharedString::from("charging: off")
                                        }
                                    })
                                    .small()
                                    .on_press(move || preview_charging.update(|v| *v = !*v)),
                                ),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("systemnavbar (component preview)")
                .description("Sandboxed Windows Phone Back / Start / Search navigation bar preview.")
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::system_nav_bar()
                                .can_go_back(move || preview_can_back.get())
                                .on_back(move || nav_event.set("Back".into()))
                                .on_task_switcher(move || {
                                    nav_event.set("TaskSwitcher".into())
                                })
                                .on_start(move || nav_event.set("Start".into()))
                                .on_search(move || nav_event.set("Search".into())),
                        )
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button(move || {
                                        if preview_can_back.get() {
                                            SharedString::from("can_go_back: on")
                                        } else {
                                            SharedString::from("can_go_back: off")
                                        }
                                    })
                                    .small()
                                    .on_press(move || preview_can_back.update(|v| *v = !*v)),
                                )
                                .child(wp::caption(move || {
                                    format!("Last nav key: {}", nav_event.get())
                                })),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.pips_pager.title")))
                .description(move || Some(SharedString::from(t!("sec.pips_pager.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            view()
                                .w_full()
                                .p(px(tokens::SPACE_4))
                                .bg(move || t.surface())
                                .border_1()
                                .border_color(move || t.border())
                                .flex_col()
                                .gap(px(tokens::SPACE_1))
                                .child(wp::subtitle(move || {
                                    format!("Slide {} / 7", pip_idx.get() + 1)
                                }))
                                .child(wp::caption(
                                    "Tap any pip or arrow button to navigate pages.",
                                )),
                        )
                        .child(
                            wp::pips_pager()
                                .number_of_pages(7)
                                .max_visible_pips(5)
                                .selected_page_index(move || Some(pip_idx.get()))
                                .on_selected_index_changed(move |idx: &u32| pip_idx.set(*idx)),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.parallax_view.title")))
                .description(move || Some(SharedString::from(t!("sec.parallax_view.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(wp::button("scroll -60").small().on_press(move || {
                                    parallax_x.update(|v| *v = (*v - 60.0).max(-180.0));
                                }))
                                .child(wp::button("reset").small().on_press(move || {
                                    parallax_x.set(0.0);
                                }))
                                .child(wp::button("scroll +60").small().on_press(move || {
                                    parallax_x.update(|v| *v = (*v + 60.0).min(180.0));
                                }))
                                .child(wp::caption(move || {
                                    format!("Offset: {:.0}pt", parallax_x.get())
                                })),
                        )
                        .child(
                            view()
                                .w_full()
                                .h(px(140.0))
                                .border_1()
                                .border_color(move || t.border())
                                .child(
                                    wp::parallax_view()
                                        .ratio(0.35)
                                        .scroll_x(move || parallax_x.get())
                                        .max_shift(72.0)
                                        .backdrop(
                                            view()
                                                .size_full()
                                                .bg(move || t.surface())
                                                .flex_row()
                                                .items_stretch()
                                                .gap(px(tokens::SPACE_4))
                                                .p(px(tokens::SPACE_4))
                                                .child(
                                                    view()
                                                        .w(px(72.0))
                                                        .h_full()
                                                        .bg(move || t.accent().opacity(0.24)),
                                                )
                                                .child(
                                                    view()
                                                        .w(px(96.0))
                                                        .h_full()
                                                        .bg(move || t.accent().opacity(0.14)),
                                                )
                                                .child(
                                                    view()
                                                        .w(px(80.0))
                                                        .h_full()
                                                        .bg(move || t.accent().opacity(0.20)),
                                                )
                                                .child(
                                                    view()
                                                        .w(px(90.0))
                                                        .h_full()
                                                        .bg(move || t.accent().opacity(0.12)),
                                                ),
                                        )
                                        .child(
                                            view()
                                                .w_full()
                                                .h(px(140.0))
                                                .p(px(tokens::SPACE_4))
                                                .flex_col()
                                                .justify_end()
                                                .gap(px(tokens::SPACE_1))
                                                .child(wp::subtitle("metro panorama layer"))
                                                .child(wp::caption(
                                                    "Backdrop translates at 0.35× scroll speed.",
                                                )),
                                        ),
                                ),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.snap_view.title")))
                .description(move || Some(SharedString::from(t!("sec.snap_view.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button("SnappedLeft")
                                        .small()
                                        .variant(move || {
                                            if snap_mode.get() == SnapMode::SnappedLeft {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Default
                                            }
                                        })
                                        .on_press(move || snap_mode.set(SnapMode::SnappedLeft)),
                                )
                                .child(
                                    wp::button("Split50")
                                        .small()
                                        .variant(move || {
                                            if snap_mode.get() == SnapMode::Split50 {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Default
                                            }
                                        })
                                        .on_press(move || snap_mode.set(SnapMode::Split50)),
                                )
                                .child(
                                    wp::button("SnappedRight")
                                        .small()
                                        .variant(move || {
                                            if snap_mode.get() == SnapMode::SnappedRight {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Default
                                            }
                                        })
                                        .on_press(move || snap_mode.set(SnapMode::SnappedRight)),
                                )
                                .child(
                                    wp::button("Full")
                                        .small()
                                        .variant(move || {
                                            if snap_mode.get() == SnapMode::Full {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Default
                                            }
                                        })
                                        .on_press(move || snap_mode.set(SnapMode::Full)),
                                ),
                        )
                        .child(
                            view()
                                .w_full()
                                .h(px(200.0))
                                .border_1()
                                .border_color(move || t.border())
                                .flex_col()
                                .child(
                                    wp::snap_view()
                                        .mode(move || Some(snap_mode.get()))
                                        .snapped_width(160.0)
                                        .snapped_title(Some("Messages".into()))
                                        .primary_title(Some("Browser".into()))
                                        .on_mode_change(move |m: &SnapMode| snap_mode.set(*m))
                                        .snapped(
                                            view()
                                                .w_full()
                                                .p(px(tokens::SPACE_3))
                                                .flex_col()
                                                .gap(px(tokens::SPACE_1))
                                                .child(wp::body("Mina Sato"))
                                                .child(wp::caption("Docked Win8 chat pane")),
                                        )
                                        .child(
                                            view()
                                                .w_full()
                                                .p(px(tokens::SPACE_3))
                                                .flex_col()
                                                .gap(px(tokens::SPACE_1))
                                                .child(wp::body("Internet Explorer"))
                                                .child(wp::caption(move || {
                                                    format!("Mode: {:?}", snap_mode.get())
                                                })),
                                        ),
                                ),
                        ),
                ),
        )
        .into_element()
}

/// Category 7: MessageBox, Dialog, Progress, PerformanceProgressBar, ProgressRing, Alerts & Toasts.
pub fn cat_dialogs_progress() -> AnyElement {
    let msg_open = signal(false);
    let dialog_open = signal(false);
    let msg_result = signal(SharedString::from("none"));
    let progress_val = signal(64.0_f32);
    let show_error = signal(true);
    let cd_open = signal(false);
    let flyout_open = signal(false);
    let menu_flyout_open = signal(false);
    let menu_flyout_pinned = signal(true);
    let date_flyout_open = signal(false);
    let time_flyout_open = signal(false);
    let tip_open = signal(false);
    let winrt_status = signal(SharedString::from("Tap any WinRT dialog or flyout"));
    let bat_preset = signal(0_u8);

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.msgbox.title")))
                .description(move || Some(SharedString::from(t!("sec.msgbox.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button("open MessageBox")
                                        .primary()
                                        .on_press(move || msg_open.set(true)),
                                )
                                .child(
                                    wp::button("open Dialog")
                                        .on_press(move || dialog_open.set(true)),
                                )
                                .child(wp::button("show Toast").on_press(|| {
                                    wp::toast("Outlook Mail · 2 new messages");
                                })),
                        )
                        .child(wp::caption(move || {
                            format!("Dialog result: {}", msg_result.get())
                        }))
                        .child(
                            wp::message_box()
                                .open(move || Some(msg_open.get()))
                                .on_open_change(move |v: &bool| msg_open.set(*v))
                                .child(
                                    wp::alert_dialog_content()
                                        .child(
                                            wp::alert_dialog_header()
                                                .child(wp::alert_dialog_title().text("delete draft?"))
                                                .child(wp::alert_dialog_description().text(
                                                    "This action removes the unsaved message from your Lumia.",
                                                )),
                                        )
                                        .child(
                                            wp::alert_dialog_footer()
                                                .child(
                                                    wp::alert_dialog_cancel()
                                                        .label("cancel")
                                                        .on_press(move || {
                                                            msg_result.set("Cancelled".into());
                                                        }),
                                                )
                                                .child(
                                                    wp::alert_dialog_action()
                                                        .label("delete")
                                                        .variant(ButtonVariant::Danger)
                                                        .on_press(move || {
                                                            msg_result.set(
                                                                "Confirmed delete".into(),
                                                            );
                                                            wp::toast("Draft deleted");
                                                        }),
                                                ),
                                        ),
                                ),
                        )
                        .child(
                            wp::dialog()
                                .open(move || Some(dialog_open.get()))
                                .on_open_change(move |v: &bool| dialog_open.set(*v))
                                .child(
                                    wp::dialog_content()
                                        .child(
                                            wp::dialog_header()
                                                .child(wp::dialog_title().text("sync account"))
                                                .child(wp::dialog_description().text(
                                                    "Connect your Microsoft account to sync Start tiles and settings.",
                                                )),
                                        )
                                        .child(
                                            wp::dialog_footer()
                                                .child(wp::button("sync now").primary().on_press(
                                                    move || {
                                                        msg_result.set("Sync started".into());
                                                        dialog_open.set(false);
                                                    },
                                                ))
                                                .child(wp::button("later").on_press(move || {
                                                    msg_result.set("Deferred".into());
                                                    dialog_open.set(false);
                                                })),
                                        ),
                                ),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("progress indicators")
                .description(
                    "Determinate Progress, Windows Phone flying-dot PerformanceProgressBar, and ProgressRing.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(wp::progress(64.0).value(move || progress_val.get()))
                        .child(
                            wp::wrap_panel()
                                .child(wp::button("-20%").small().on_press(move || {
                                    progress_val.update(|v| *v = (*v - 20.0).max(0.0));
                                }))
                                .child(wp::button("+20%").small().on_press(move || {
                                    progress_val.update(|v| *v = (*v + 20.0).min(100.0));
                                }))
                                .child(wp::caption(move || format!("{:.0}%", progress_val.get()))),
                        )
                        .child(wp::performance_progress_bar().active(true))
                        .child(
                            wp::wrap_panel()
                                .child(wp::spinner().active(true))
                                .child(wp::caption("Indeterminate ProgressRing")),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("alerts & errorbar")
                .description("Inline Metro alert banners and dismissible ErrorBar.")
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::alert()
                                .info()
                                .child(wp::alert_title("Software update ready"))
                                .child(wp::alert_description(
                                    "Windows Phone System Update is ready to install.",
                                )),
                        )
                        .child(
                            wp::error_bar("No cellular data connection.")
                                .open(move || Some(show_error.get()))
                                .on_open_change(move |v: &bool| show_error.set(*v)),
                        )
                        .child(when(
                            move || !show_error.get(),
                            move || {
                                wp::button("restore ErrorBar")
                                    .small()
                                    .on_press(move || show_error.set(true))
                            },
                        )),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.winrt_flyouts.title")))
                .description(move || Some(SharedString::from(t!("sec.winrt_flyouts.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button("ContentDialog")
                                        .primary()
                                        .on_press(move || cd_open.set(true)),
                                )
                                .child(wp::button("Flyout").on_press(move || flyout_open.set(true)))
                                .child(
                                    wp::button("MenuFlyout")
                                        .on_press(move || menu_flyout_open.set(true)),
                                )
                                .child(
                                    wp::button("DatePickerFlyout")
                                        .on_press(move || date_flyout_open.set(true)),
                                )
                                .child(
                                    wp::button("TimePickerFlyout")
                                        .on_press(move || time_flyout_open.set(true)),
                                )
                                .child(
                                    wp::button("TeachingTip")
                                        .on_press(move || tip_open.set(true)),
                                ),
                        )
                        .child(wp::caption(move || {
                            format!("WinRT result: {}", winrt_status.get())
                        }))
                        .child(
                            wp::content_dialog()
                                .open(move || cd_open.get())
                                .title(Some("Install Lumia update?".into()))
                                .primary_button_text(Some("Install".into()))
                                .secondary_button_text(Some("Later".into()))
                                .on_close(move |res: &ContentDialogResult| {
                                    winrt_status
                                        .set(format!("ContentDialog: {res:?}").into());
                                })
                                .on_open_change(move |v: &bool| cd_open.set(*v))
                                .child(wp::body(
                                    "Windows Phone 8.1 Update 1 is ready to install on your device.",
                                )),
                        )
                        .child(
                            wp::flyout()
                                .open(move || flyout_open.get())
                                .placement(FlyoutPlacement::Bottom)
                                .title(Some("Display filter".into()))
                                .light_dismiss(true)
                                .show_close_button(true)
                                .on_open_change(move |v: &bool| flyout_open.set(*v))
                                .on_close(move || {
                                    winrt_status.set("Flyout closed".into());
                                })
                                .child(wp::body(
                                    "Light-dismiss Metro flyout docked to the bottom edge.",
                                ))
                                .child(
                                    wp::button("Apply filter").primary().on_press(move || {
                                        winrt_status.set("Flyout filter applied".into());
                                        flyout_open.set(false);
                                    }),
                                ),
                        )
                        .child(
                            wp::menu_flyout()
                                .open(move || menu_flyout_open.get())
                                .title(Some("TILE ACTIONS".into()))
                                .on_open_change(move |v: &bool| menu_flyout_open.set(*v))
                                .child(
                                    wp::menu_flyout_item()
                                        .label("Rename tile")
                                        .icon(Some(IconName::Edit))
                                        .shortcut(Some("F2".into()))
                                        .on_click(move || {
                                            winrt_status.set("MenuFlyout: Rename".into());
                                        }),
                                )
                                .child(
                                    wp::toggle_menu_flyout_item()
                                        .label("Pin to Start")
                                        .checked(move || menu_flyout_pinned.get())
                                        .on_change(move |v: &bool| {
                                            menu_flyout_pinned.set(*v);
                                            winrt_status.set(
                                                format!(
                                                    "MenuFlyout pinned: {}",
                                                    if *v { "On" } else { "Off" }
                                                )
                                                .into(),
                                            );
                                        }),
                                )
                                .child(wp::menu_flyout_separator())
                                .child(
                                    wp::menu_flyout_sub_item()
                                        .label("Share via")
                                        .icon(Some(IconName::Share))
                                        .child(
                                            wp::menu_flyout_item()
                                                .label("Outlook Mail")
                                                .icon(Some(IconName::Mail))
                                                .on_click(move || {
                                                    winrt_status
                                                        .set("MenuFlyout: Outlook Mail".into());
                                                }),
                                        )
                                        .child(
                                            wp::menu_flyout_item()
                                                .label("Bluetooth")
                                                .on_click(move || {
                                                    winrt_status
                                                        .set("MenuFlyout: Bluetooth".into());
                                                }),
                                        ),
                                ),
                        )
                        .child(
                            wp::date_picker_flyout()
                                .open(move || date_flyout_open.get())
                                .year(2026)
                                .month(4)
                                .day(17)
                                .on_confirm(move |iso: &SharedString| {
                                    winrt_status.set(format!("DateFlyout: {iso}").into());
                                })
                                .on_cancel(move || {
                                    winrt_status.set("DateFlyout cancelled".into());
                                })
                                .on_open_change(move |v: &bool| date_flyout_open.set(*v)),
                        )
                        .child(
                            wp::time_picker_flyout()
                                .open(move || time_flyout_open.get())
                                .hour(10)
                                .minute(30)
                                .minute_increment(5)
                                .on_confirm(move |tm: &SharedString| {
                                    winrt_status.set(format!("TimeFlyout: {tm}").into());
                                })
                                .on_cancel(move || {
                                    winrt_status.set("TimeFlyout cancelled".into());
                                })
                                .on_open_change(move |v: &bool| time_flyout_open.set(*v)),
                        )
                        .child(
                            wp::teaching_tip()
                                .open(move || tip_open.get())
                                .title("Pin Live Tiles")
                                .subtitle(Some(
                                    "Press and hold any app in the catalog to pin it to Start."
                                        .into(),
                                ))
                                .icon(Some(IconName::Pin))
                                .action_label(Some("Try now".into()))
                                .close_label(Some("Got it".into()))
                                .placement(TeachingTipPlacement::Bottom)
                                .is_light_dismiss_enabled(true)
                                .on_action_click(move || {
                                    winrt_status.set("TeachingTip action clicked".into());
                                    tip_open.set(false);
                                })
                                .on_close(move || {
                                    winrt_status.set("TeachingTip dismissed".into());
                                })
                                .on_open_change(move |v: &bool| tip_open.set(*v)),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.battery_gauge.title")))
                .description(move || Some(SharedString::from(t!("sec.battery_gauge.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button(move || t!("gadgets.bat_normal"))
                                        .small()
                                        .variant(move || {
                                            if bat_preset.get() == 0 {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Default
                                            }
                                        })
                                        .on_press(move || bat_preset.set(0)),
                                )
                                .child(
                                    wp::button(move || t!("gadgets.bat_low"))
                                        .small()
                                        .variant(move || {
                                            if bat_preset.get() == 1 {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Default
                                            }
                                        })
                                        .on_press(move || bat_preset.set(1)),
                                )
                                .child(
                                    wp::button(move || t!("gadgets.bat_charging"))
                                        .small()
                                        .variant(move || {
                                            if bat_preset.get() == 2 {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Default
                                            }
                                        })
                                        .on_press(move || bat_preset.set(2)),
                                )
                                .child(
                                    wp::button(move || t!("gadgets.bat_saver"))
                                        .small()
                                        .variant(move || {
                                            if bat_preset.get() == 3 {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Default
                                            }
                                        })
                                        .on_press(move || bat_preset.set(3)),
                                ),
                        )
                        .child(
                            wp::battery_gauge()
                                .level(move || match bat_preset.get() {
                                    1 => 14.0_f32,
                                    2 => 64.0_f32,
                                    3 => 28.0_f32,
                                    _ => 82.0_f32,
                                })
                                .charging(move || bat_preset.get() == 2)
                                .battery_saver(move || bat_preset.get() == 3)
                                .low_threshold(20.0)
                                .estimated_time(move || {
                                    SharedString::from(match bat_preset.get() {
                                        1 => t!("gadgets.bat_est_low"),
                                        2 => t!("gadgets.bat_est_charging"),
                                        3 => t!("gadgets.bat_est_saver"),
                                        _ => t!("gadgets.bat_est_normal"),
                                    })
                                }),
                        ),
                ),
        )
        .into_element()
}

/// Category 8: All 9 Windows Phone system contract pickers.
pub fn cat_contract_pickers() -> AnyElement {
    let open_file = signal(false);
    let save_file = signal(false);
    let folder_open = signal(false);
    let share_open = signal(false);
    let open_with = signal(false);
    let photo_open = signal(false);
    let contact_open = signal(false);
    let phone_open = signal(false);
    let ringtone_open = signal(false);

    let last_result = signal(SharedString::from("Select any contract picker below"));
    let selected_ringtone = signal(Some(SharedString::from("Lumia Bells")));

    let mut share_payload = SharePayload::default();
    share_payload.title = "NSH-WPUI 1.0".into();
    share_payload.text = Some("Windows Phone 7/8 Metro UI kit for Rust & TSX".into());
    share_payload.url = Some("https://github.com/xxnuo/nsh-wpui".into());
    share_payload.mime = Some("text/plain".into());

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.contracts.title")))
                .description(move || Some(SharedString::from(t!("sec.contracts.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(wp::caption(move || format!("Result: {}", last_result.get())))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button("FileOpenPicker")
                                        .on_press(move || open_file.set(true)),
                                )
                                .child(
                                    wp::button("FileSavePicker")
                                        .on_press(move || save_file.set(true)),
                                )
                                .child(
                                    wp::button("FolderPicker")
                                        .on_press(move || folder_open.set(true)),
                                )
                                .child(
                                    wp::button("SharePicker")
                                        .on_press(move || share_open.set(true)),
                                )
                                .child(
                                    wp::button("OpenWithPicker")
                                        .on_press(move || open_with.set(true)),
                                )
                                .child(
                                    wp::button("PhotoChooser")
                                        .on_press(move || photo_open.set(true)),
                                )
                                .child(
                                    wp::button("ContactPicker")
                                        .on_press(move || contact_open.set(true)),
                                )
                                .child(
                                    wp::button("PhoneNumberChooser")
                                        .on_press(move || phone_open.set(true)),
                                )
                                .child(
                                    wp::button("RingtoneChooser")
                                        .primary()
                                        .on_press(move || ringtone_open.set(true)),
                                ),
                        ),
                ),
        )
        .child(
            wp::file_open_picker()
                .open(move || Some(open_file.get()))
                .on_open_change(move |v: &bool| open_file.set(*v))
                .on_pick(move |files: &Vec<PickerFileEntry>| {
                    let names: Vec<&str> = files.iter().map(|f| f.name.as_ref()).collect();
                    last_result.set(format!("Opened: {}", names.join(", ")).into());
                }),
        )
        .child(
            wp::file_save_picker()
                .open(move || Some(save_file.get()))
                .on_open_change(move |v: &bool| save_file.set(*v))
                .default_name(Some("notes.wdoc".into()))
                .on_save(move |path: &SharedString| {
                    last_result.set(format!("Saved: {path}").into());
                }),
        )
        .child(
            wp::folder_picker()
                .open(move || Some(folder_open.get()))
                .on_open_change(move |v: &bool| folder_open.set(*v))
                .on_pick(move |dir: &SharedString| {
                    last_result.set(format!("Folder: {dir}").into());
                }),
        )
        .child(
            wp::share_picker()
                .open(move || Some(share_open.get()))
                .on_open_change(move |v: &bool| share_open.set(*v))
                .payload(share_payload)
                .on_share_app(move |target: &SharedString| {
                    last_result.set(format!("Shared to: {target}").into());
                }),
        )
        .child(
            wp::open_with_picker()
                .open(move || Some(open_with.get()))
                .on_open_change(move |v: &bool| open_with.set(*v))
                .file_path("/Documents/Spec.wdoc")
                .on_select_app(move |app: &SharedString| {
                    last_result.set(format!("Open with: {app}").into());
                }),
        )
        .child(
            wp::photo_chooser()
                .open(move || Some(photo_open.get()))
                .on_open_change(move |v: &bool| photo_open.set(*v))
                .on_pick(move |photos: &Vec<PickerPhotoItem>| {
                    let names: Vec<&str> = photos.iter().map(|p| p.title.as_ref()).collect();
                    last_result.set(format!("Photos: {}", names.join(", ")).into());
                }),
        )
        .child(
            wp::contact_picker()
                .open(move || Some(contact_open.get()))
                .on_open_change(move |v: &bool| contact_open.set(*v))
                .on_pick(move |contacts: &Vec<PickerContactItem>| {
                    let names: Vec<&str> = contacts.iter().map(|c| c.name.as_ref()).collect();
                    last_result.set(format!("Contacts: {}", names.join(", ")).into());
                }),
        )
        .child(
            wp::phone_number_chooser()
                .open(move || Some(phone_open.get()))
                .on_open_change(move |v: &bool| phone_open.set(*v))
                .on_pick(move |choice: &PickerPhoneChoice| {
                    last_result.set(format!("Number: {} ({})", choice.phone, choice.name).into());
                }),
        )
        .child(
            wp::ringtone_chooser()
                .open(move || Some(ringtone_open.get()))
                .on_open_change(move |v: &bool| ringtone_open.set(*v))
                .selected(move || selected_ringtone.get())
                .on_pick(move |tone: &SharedString| {
                    selected_ringtone.set(Some(tone.clone()));
                    last_result.set(format!("Ringtone: {tone}").into());
                }),
        )
        .into_element()
}

/// Category 9: Clean 3-tab Pivot for heavy visual controls (Media & Ink, Map & Camera, Charts).
pub fn cat_media_maps_charts() -> AnyElement {
    let compact_player = signal(false);
    let media_status = signal(SharedString::from("Paused · 00:00"));
    let ink_count = signal(0_usize);

    let map_layer = signal(MapLayer::Road);
    let map_zoom = signal(12.0_f32);
    let map_status = signal(SharedString::from("Seattle · Road"));

    let selected_lens = signal(Some(SharedString::from("pro")));
    let cam_grid = signal(CameraGridMode::Thirds);
    let cam_status = signal(SharedString::from("Ready · Lumia Pro"));

    let pushpins = vec![
        MapPushpin {
            id: "space-needle".into(),
            label: "Space Needle".into(),
            lat: 47.6205,
            lon: -122.3493,
            accent: Some(WpAccent::Cyan),
            icon: Some(IconName::Star),
            selected: true,
        },
        MapPushpin {
            id: "pike-place".into(),
            label: "Pike Place".into(),
            lat: 47.6097,
            lon: -122.3422,
            accent: Some(WpAccent::Emerald),
            icon: Some(IconName::Pin),
            selected: false,
        },
    ];
    let routes = vec![MapRoute {
        points: vec![
            MapCoord::new(47.6097, -122.3422),
            MapCoord::new(47.6205, -122.3493),
            MapCoord::new(47.6740, -122.1215),
        ],
        label: Some("SR-520 Express".into()),
    }];

    let lenses = vec![
        CameraLensItem::new("pro", "Lumia Pro", IconName::Camera, CameraLensFilter::None),
        CameraLensItem::new("mono", "Noir Mono", IconName::Eye, CameraLensFilter::Mono),
        CameraLensItem::new("vivid", "Vivid", IconName::Sparkles, CameraLensFilter::Vivid),
        CameraLensItem::new("sepia", "Classic", IconName::Image, CameraLensFilter::Sepia),
    ];

    let bar_data = vec![
        ChartPoint::new("Mon", 42.0),
        ChartPoint::new("Tue", 68.0),
        ChartPoint::new("Wed", 54.0),
        ChartPoint::new("Thu", 81.0),
        ChartPoint::new("Fri", 73.0),
    ];
    let area_data = vec![
        ChartPoint::new("08:00", 100.0),
        ChartPoint::new("11:00", 86.0),
        ChartPoint::new("14:00", 72.0),
        ChartPoint::new("17:00", 58.0),
        ChartPoint::new("20:00", 41.0),
    ];
    let pie_data = vec![
        ChartPoint::new("Apps", 44.0),
        ChartPoint::new("Photos", 28.0),
        ChartPoint::new("Music", 16.0),
        ChartPoint::new("Free", 12.0),
    ];
    let viewer_open = signal(false);
    let viewer_idx = signal(0_usize);
    let crop_aspect = signal(CropAspectRatio::Square);
    let crop_result = signal(SharedString::from("x=0.10 y=0.10 w=0.80 h=0.80"));
    let rec_state = signal(RecordingState::Idle);
    let rec_elapsed = signal(0_u32);
    let wave_progress = signal(0.62_f32);
    let voice_levels = vec![
        0.22, 0.45, 0.68, 0.52, 0.85, 0.72, 0.40, 0.90, 0.66, 0.35, 0.78, 0.92, 0.60, 0.48, 0.82,
        0.55, 0.30, 0.74, 0.88, 0.62, 0.44, 0.70, 0.50, 0.28,
    ];
    let scan_status = signal(BarcodeScanStatus::Scanning);
    let scan_result = signal(SharedString::default());
    let scan_torch = signal(false);
    let scan_event = signal(SharedString::from("Scanning"));
    let t = wp::scoped_theme();
    let viewer_items = vec![
        wp::ImageViewerItem::new("")
            .title("Seattle Waterfront")
            .caption("Lumia 1020 · PureView 41MP · ISO 100"),
        wp::ImageViewerItem::new("")
            .title("Redmond Campus")
            .caption("Wide lens · 1/640s · f/2.2"),
        wp::ImageViewerItem::new("")
            .title("Metro Night Skyline")
            .caption("Rich Capture · HDR"),
    ];

    wp::pivot()
        .default_active("media")
        .child(
            wp::pivot_item()
                .value("media")
                .header("media & ink")
                .child(
                    wp::wp_scroll().flex_1().child(
                        view()
                            .w_full()
                            .flex_col()
                            .gap(px(tokens::SPACE_6))
                            .pb(px(tokens::SPACE_6))
                            .child(
                                wp::metro_section()
                                    .title("mediaplayer (zune)")
                                    .description(
                                        "Zune audio/video transport with timeline scrubber, visualizer, and compact bar.",
                                    )
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_3))
                                            .child(
                                                wp::wrap_panel()
                                                    .child(
                                                        wp::button(move || {
                                                            if compact_player.get() {
                                                                SharedString::from("full player")
                                                            } else {
                                                                SharedString::from("compact bar")
                                                            }
                                                        })
                                                        .small()
                                                        .on_press(move || {
                                                            compact_player.update(|c| *c = !*c)
                                                        }),
                                                    )
                                                    .child(wp::caption(move || media_status.get())),
                                            )
                                            .child(
                                                wp::media_player()
                                                    .title(Some("Lumia Horizon".into()))
                                                    .artist(Some("Zune Pass".into()))
                                                    .album(Some("Metro Sessions".into()))
                                                    .duration(215.0)
                                                    .compact(move || compact_player.get())
                                                    .show_visualizer(true)
                                                    .on_play_change(move |p: &bool| {
                                                        media_status.set(
                                                            if *p { "Playing" } else { "Paused" }
                                                                .into(),
                                                        );
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                wp::metro_section()
                                    .title("inkpresenter")
                                    .description(
                                        "Freehand Metro ink canvas with color roles, stroke width, undo, and clear.",
                                    )
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_2))
                                            .child(wp::caption(move || {
                                                format!("Ink strokes: {}", ink_count.get())
                                            }))
                                            .child(
                                                wp::ink_presenter()
                                                    .height(210.0)
                                                    .color(InkColorRole::Accent)
                                                    .on_strokes_change(
                                                        move |strokes: &Vec<wp::InkStroke>| {
                                                            ink_count.set(strokes.len());
                                                        },
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                wp::metro_section()
                                    .title(move || {
                                        if wp::is_chinese() {
                                            SharedString::from("ImageViewer 全屏图片查看器")
                                        } else {
                                            SharedString::from("imageviewer lightbox")
                                        }
                                    })
                                    .description(move || {
                                        if wp::is_chinese() {
                                            SharedString::from(
                                                "支持双指缩放、滚轮缩放、双击放大、左右滑动切图与下滑关闭。",
                                            )
                                        } else {
                                            SharedString::from(
                                                "Supports pinch/wheel/double-tap zoom, pan, swipe between photos, and swipe-down to dismiss.",
                                            )
                                        }
                                    })
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(tokens::SPACE_3))
                                            .child(
                                                wp::button(move || {
                                                    if wp::is_chinese() {
                                                        SharedString::from("打开图片查看器")
                                                    } else {
                                                        SharedString::from("open image viewer")
                                                    }
                                                })
                                                .primary()
                                                .on_press(move || viewer_open.set(true)),
                                            )
                                            .child(wp::caption(move || {
                                                format!("#{} / 3", viewer_idx.get() + 1)
                                            }))
                                            .child(
                                                wp::image_viewer()
                                                    .open(move || Some(viewer_open.get()))
                                                    .index(move || Some(viewer_idx.get()))
                                                    .items(viewer_items.clone())
                                                    .on_open_change(move |o: &bool| {
                                                        viewer_open.set(*o)
                                                    })
                                                    .on_index_change(move |i: &usize| {
                                                        viewer_idx.set(*i)
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                wp::metro_section()
                                    .title(move || {
                                        SharedString::from(t!("sec.super_image_cropper.title"))
                                    })
                                    .description(move || {
                                        Some(SharedString::from(t!("sec.super_image_cropper.desc")))
                                    })
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_3))
                                            .child(
                                                wp::wrap_panel()
                                                    .child(
                                                        wp::super_image()
                                                            .width(164.0)
                                                            .height(104.0)
                                                            .placeholder_icon(Some(
                                                                IconName::Camera,
                                                            ))
                                                            .placeholder_label(Some(
                                                                "Lumia PureView".into(),
                                                            )),
                                                    )
                                                    .child(
                                                        wp::super_image()
                                                            .width(164.0)
                                                            .height(104.0)
                                                            .placeholder_icon(Some(
                                                                IconName::People,
                                                            ))
                                                            .placeholder_label(Some(
                                                                "Contact Avatar".into(),
                                                            )),
                                                    ),
                                            )
                                            .child(
                                                wp::image_cropper()
                                                    .width(340.0)
                                                    .height(190.0)
                                                    .aspect_ratio(move || crop_aspect.get())
                                                    .show_grid(true)
                                                    .show_controls(true)
                                                    .on_change(move |r: &CropRect| {
                                                        crop_result.set(
                                                            format!(
                                                                "x={:.2} y={:.2} w={:.2} h={:.2}",
                                                                r.x, r.y, r.width, r.height
                                                            )
                                                            .into(),
                                                        );
                                                    })
                                                    .on_confirm(move |r: &CropRect| {
                                                        crop_result.set(
                                                            format!(
                                                                "Confirmed: x={:.2} y={:.2} w={:.2} h={:.2}",
                                                                r.x, r.y, r.width, r.height
                                                            )
                                                            .into(),
                                                        );
                                                        wp::toast("Crop confirmed");
                                                    })
                                                    .on_cancel(move || {
                                                        crop_aspect.set(CropAspectRatio::Square);
                                                        crop_result.set("Crop cancelled".into());
                                                    }),
                                            )
                                            .child(wp::caption(move || {
                                                format!("Crop rect: {}", crop_result.get())
                                            })),
                                    ),
                            )
                            .child(
                                wp::metro_section()
                                    .title(move || {
                                        SharedString::from(t!("sec.voice_recorder.title"))
                                    })
                                    .description(move || {
                                        Some(SharedString::from(t!("sec.voice_recorder.desc")))
                                    })
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_3))
                                            .child(
                                                wp::wrap_panel()
                                                    .child(
                                                        wp::button(move || t!("voice.state_idle"))
                                                            .small()
                                                            .variant(move || {
                                                                if rec_state.get()
                                                                    == RecordingState::Idle
                                                                {
                                                                    ButtonVariant::Primary
                                                                } else {
                                                                    ButtonVariant::Default
                                                                }
                                                            })
                                                            .on_press(move || {
                                                                rec_state.set(RecordingState::Idle);
                                                                rec_elapsed.set(0);
                                                            }),
                                                    )
                                                    .child(
                                                        wp::button(move || {
                                                            t!("voice.state_recording")
                                                        })
                                                        .small()
                                                        .variant(move || {
                                                            if rec_state.get()
                                                                == RecordingState::Recording
                                                            {
                                                                ButtonVariant::Primary
                                                            } else {
                                                                ButtonVariant::Default
                                                            }
                                                        })
                                                        .on_press(move || {
                                                            rec_state
                                                                .set(RecordingState::Recording);
                                                            rec_elapsed.set(12_400);
                                                        }),
                                                    )
                                                    .child(
                                                        wp::button(move || t!("voice.state_paused"))
                                                            .small()
                                                            .variant(move || {
                                                                if rec_state.get()
                                                                    == RecordingState::Paused
                                                                {
                                                                    ButtonVariant::Primary
                                                                } else {
                                                                    ButtonVariant::Default
                                                                }
                                                            })
                                                            .on_press(move || {
                                                                rec_state
                                                                    .set(RecordingState::Paused);
                                                                rec_elapsed.set(12_400);
                                                            }),
                                                    )
                                                    .child(
                                                        wp::button(move || {
                                                            t!("voice.state_playback")
                                                        })
                                                        .small()
                                                        .variant(move || {
                                                            if rec_state.get()
                                                                == RecordingState::Playback
                                                            {
                                                                ButtonVariant::Primary
                                                            } else {
                                                                ButtonVariant::Default
                                                            }
                                                        })
                                                        .on_press(move || {
                                                            rec_state.set(RecordingState::Playback);
                                                            rec_elapsed.set(18_500);
                                                        }),
                                                    ),
                                            )
                                            .child(
                                                wp::voice_recorder_hud()
                                                    .state(move || Some(rec_state.get()))
                                                    .elapsed_ms(move || rec_elapsed.get())
                                                    .duration_ms(Some(30_000))
                                                    .levels(voice_levels.clone())
                                                    .on_state_change(move |st: &RecordingState| {
                                                        rec_state.set(*st);
                                                        match *st {
                                                            RecordingState::Idle => {
                                                                rec_elapsed.set(0);
                                                            }
                                                            RecordingState::Recording => {
                                                                if rec_elapsed.get_untracked() == 0
                                                                {
                                                                    rec_elapsed.set(12_400);
                                                                }
                                                            }
                                                            RecordingState::Playback => {
                                                                rec_elapsed.set(18_500);
                                                            }
                                                            RecordingState::Paused => {}
                                                            _ => {}
                                                        }
                                                    }),
                                            )
                                            .child(wp::caption(move || {
                                                let st = format!("{:?}", rec_state.get());
                                                t!("voice.status", state = st)
                                            }))
                                            .child(wp::separator())
                                            .child(wp::caption(move || {
                                                t!("voice.standalone_waveform")
                                            }))
                                            .child(
                                                wp::audio_waveform()
                                                    .levels(voice_levels)
                                                    .bar_count(24)
                                                    .progress(move || Some(wave_progress.get()))
                                                    .height(48.0),
                                            )
                                            .child(
                                                wp::wrap_panel()
                                                    .child(
                                                        wp::button("-20%").small().on_press(
                                                            move || {
                                                                wave_progress.update(|p| {
                                                                    *p = (*p - 0.2).max(0.0);
                                                                });
                                                            },
                                                        ),
                                                    )
                                                    .child(
                                                        wp::button("+20%").small().on_press(
                                                            move || {
                                                                wave_progress.update(|p| {
                                                                    *p = (*p + 0.2).min(1.0);
                                                                });
                                                            },
                                                        ),
                                                    )
                                                    .child(wp::caption(move || {
                                                        let pct = (wave_progress.get() * 100.0)
                                                            .round()
                                                            as i32;
                                                        t!(
                                                            "voice.progress_label",
                                                            pct = pct.to_string()
                                                        )
                                                    })),
                                            ),
                                    ),
                            ),
                    ),
                ),
        )
        .child(
            wp::pivot_item()
                .value("map")
                .header("map & camera")
                .child(
                    wp::wp_scroll().flex_1().child(
                        view()
                            .w_full()
                            .flex_col()
                            .gap(px(tokens::SPACE_6))
                            .pb(px(tokens::SPACE_6))
                            .child(
                                wp::metro_section()
                                    .title("here maps control")
                                    .description(
                                        "Interactive map canvas with Road/Transit/Aerial/Dark layers, pushpins, and route.",
                                    )
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_3))
                                            .child(
                                                wp::wrap_panel()
                                                    .child(wp::button("road").small().on_press(
                                                        move || {
                                                            map_layer.set(MapLayer::Road);
                                                            map_status
                                                                .set("Seattle · Road".into());
                                                        },
                                                    ))
                                                    .child(
                                                        wp::button("transit").small().on_press(
                                                            move || {
                                                                map_layer.set(MapLayer::Transit);
                                                                map_status.set(
                                                                    "Seattle · Transit".into(),
                                                                );
                                                            },
                                                        ),
                                                    )
                                                    .child(wp::button("aerial").small().on_press(
                                                        move || {
                                                            map_layer.set(MapLayer::Aerial);
                                                            map_status
                                                                .set("Seattle · Aerial".into());
                                                        },
                                                    ))
                                                    .child(wp::button("dark").small().on_press(
                                                        move || {
                                                            map_layer.set(MapLayer::Dark);
                                                            map_status
                                                                .set("Seattle · Dark".into());
                                                        },
                                                    )),
                                            )
                                            .child(wp::caption(move || map_status.get()))
                                            .child(
                                                wp::wp_map()
                                                    .center(MapCoord::new(47.6205, -122.3493))
                                                    .zoom(move || map_zoom.get())
                                                    .layer(move || map_layer.get())
                                                    .pushpins(pushpins)
                                                    .routes(routes)
                                                    .height(230.0)
                                                    .on_zoom_change(move |z: &f32| {
                                                        map_zoom.set(*z)
                                                    })
                                                    .on_pushpin_press(
                                                        move |id: &SharedString| {
                                                            map_status.set(
                                                                format!("Selected pin: {id}")
                                                                    .into(),
                                                            );
                                                        },
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                wp::metro_section()
                                    .title("cameraviewfinder & lens")
                                    .description(
                                        "Lumia Pro viewfinder with grid overlays, lens selector, and shutter capture.",
                                    )
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_3))
                                            .child(
                                                wp::wrap_panel()
                                                    .child(wp::button("thirds").small().on_press(
                                                        move || {
                                                            cam_grid.set(CameraGridMode::Thirds);
                                                        },
                                                    ))
                                                    .child(wp::button("golden").small().on_press(
                                                        move || {
                                                            cam_grid.set(CameraGridMode::Golden);
                                                        },
                                                    ))
                                                    .child(
                                                        wp::button("crosshair").small().on_press(
                                                            move || {
                                                                cam_grid
                                                                    .set(CameraGridMode::Crosshair);
                                                            },
                                                        ),
                                                    ),
                                            )
                                            .child(wp::caption(move || cam_status.get()))
                                            .child(
                                                wp::lens()
                                                    .items(lenses.clone())
                                                    .selected(move || selected_lens.get())
                                                    .on_select(move |item: &CameraLensItem| {
                                                        selected_lens.set(Some(item.id.clone()));
                                                        cam_status
                                                            .set(format!("Lens: {}", item.name).into());
                                                    }),
                                            )
                                            .child(
                                                wp::camera_viewfinder()
                                                    .lenses(lenses)
                                                    .grid(move || Some(cam_grid.get()))
                                                    .height(230.0)
                                                    .on_capture(
                                                        move |res: &CameraCaptureResult| {
                                                            cam_status.set(
                                                                format!(
                                                                    "Captured ISO {} · {}",
                                                                    res.iso, res.shutter_label
                                                                )
                                                                .into(),
                                                            );
                                                            wp::toast("Photo saved to Camera Roll");
                                                        },
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                wp::metro_section()
                                    .title(move || {
                                        SharedString::from(t!("sec.barcode_scanner.title"))
                                    })
                                    .description(move || {
                                        Some(SharedString::from(t!("sec.barcode_scanner.desc")))
                                    })
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_3))
                                            .child(
                                                wp::wrap_panel()
                                                    .child(
                                                        wp::button(move || {
                                                            t!("barcode.btn_scanning")
                                                        })
                                                        .small()
                                                        .variant(move || {
                                                            if scan_status.get()
                                                                == BarcodeScanStatus::Scanning
                                                            {
                                                                ButtonVariant::Primary
                                                            } else {
                                                                ButtonVariant::Default
                                                            }
                                                        })
                                                        .on_press(move || {
                                                            scan_status
                                                                .set(BarcodeScanStatus::Scanning);
                                                            scan_result
                                                                .set(SharedString::default());
                                                            scan_event.set("Scanning".into());
                                                        }),
                                                    )
                                                    .child(
                                                        wp::button(move || {
                                                            t!("barcode.btn_detect")
                                                        })
                                                        .small()
                                                        .variant(move || {
                                                            if scan_status.get()
                                                                == BarcodeScanStatus::Detected
                                                            {
                                                                ButtonVariant::Primary
                                                            } else {
                                                                ButtonVariant::Default
                                                            }
                                                        })
                                                        .on_press(move || {
                                                            scan_status
                                                                .set(BarcodeScanStatus::Detected);
                                                            scan_result.set(
                                                                "https://windowsphone.example/lumia930"
                                                                    .into(),
                                                            );
                                                            scan_event.set("Detected QR".into());
                                                        }),
                                                    )
                                                    .child(
                                                        wp::button(move || {
                                                            t!("barcode.btn_paused")
                                                        })
                                                        .small()
                                                        .variant(move || {
                                                            if scan_status.get()
                                                                == BarcodeScanStatus::Paused
                                                            {
                                                                ButtonVariant::Primary
                                                            } else {
                                                                ButtonVariant::Default
                                                            }
                                                        })
                                                        .on_press(move || {
                                                            scan_status
                                                                .set(BarcodeScanStatus::Paused);
                                                            scan_result
                                                                .set(SharedString::default());
                                                            scan_event.set("Paused".into());
                                                        }),
                                                    )
                                                    .child(
                                                        wp::button(move || t!("barcode.btn_error"))
                                                            .small()
                                                            .variant(move || {
                                                                if scan_status.get()
                                                                    == BarcodeScanStatus::Error
                                                                {
                                                                    ButtonVariant::Primary
                                                                } else {
                                                                    ButtonVariant::Default
                                                                }
                                                            })
                                                            .on_press(move || {
                                                                scan_status
                                                                    .set(BarcodeScanStatus::Error);
                                                                scan_result
                                                                    .set(SharedString::default());
                                                                scan_event.set("Error".into());
                                                            }),
                                                    ),
                                            )
                                            .child(
                                                wp::barcode_scanner_viewfinder()
                                                    .status(move || scan_status.get())
                                                    .result_title("QR code")
                                                    .result_value(move || scan_result.get())
                                                    .torch_on(move || Some(scan_torch.get()))
                                                    .height(300.0)
                                                    .on_torch_change(move |on: &bool| {
                                                        scan_torch.set(*on);
                                                    })
                                                    .on_result_action(move |val: &SharedString| {
                                                        scan_event
                                                            .set(format!("Opened {val}").into());
                                                        wp::toast(format!("Opened {val}"));
                                                    })
                                                    .on_rescan(move || {
                                                        scan_status
                                                            .set(BarcodeScanStatus::Scanning);
                                                        scan_result.set(SharedString::default());
                                                        scan_event.set("Rescan".into());
                                                    })
                                                    .on_dismiss_result(move || {
                                                        scan_status
                                                            .set(BarcodeScanStatus::Scanning);
                                                        scan_result.set(SharedString::default());
                                                        scan_event.set("Dismissed result".into());
                                                    }),
                                            )
                                            .child(wp::caption(move || {
                                                t!(
                                                    "barcode.status_line",
                                                    status = scan_event.get(),
                                                    torch = if scan_torch.get() { "ON" } else { "OFF" }
                                                )
                                            })),
                                    ),
                            ),
                    ),
                ),
        )
        .child(
            wp::pivot_item()
                .value("charts")
                .header("charts")
                .child(
                    wp::wp_scroll().flex_1().child(
                        view()
                            .w_full()
                            .flex_col()
                            .gap(px(tokens::SPACE_6))
                            .pb(px(tokens::SPACE_6))
                            .child(
                                wp::metro_section()
                                    .title("barchart")
                                    .description(
                                        "Sharp 0px Metro bar chart using the active 5-color series palette.",
                                    )
                                    .child(
                                        wp::bar_chart()
                                            .data(bar_data)
                                            .name(Some("Active minutes".into()))
                                            .series(vec![SeriesData::new(
                                                "Goal",
                                                vec![60.0, 60.0, 60.0, 60.0, 60.0],
                                            )])
                                            .height(190.0),
                                    ),
                            )
                            .child(
                                wp::metro_section()
                                    .title("areachart")
                                    .description(
                                        "Battery discharge curve with Metro accent area fill.",
                                    )
                                    .child(
                                        wp::area_chart()
                                            .data(area_data)
                                            .name(Some("Battery %".into()))
                                            .unit(Some("%".into()))
                                            .height(180.0),
                                    ),
                            )
                            .child(
                                wp::metro_section()
                                    .title("piechart (storage sense)")
                                    .description("Storage breakdown donut chart.")
                                    .child(
                                        wp::pie_chart()
                                            .data(pie_data)
                                            .donut(0.52)
                                            .unit(Some("%".into()))
                                            .size(170.0),
                                    ),
                            )
                            .child(
                                wp::metro_section()
                                    .title(move || {
                                        SharedString::from(t!("sec.segmented_bar.title"))
                                    })
                                    .description(move || {
                                        Some(SharedString::from(t!("sec.segmented_bar.desc")))
                                    })
                                    .child(
                                        wp::segmented_bar()
                                            .title(move || {
                                                SharedString::from(t!("storage.phone_title"))
                                            })
                                            .summary("19.4 GB / 32.0 GB")
                                            .total(Some(32.0))
                                            .items(move || {
                                                vec![
                                                    SegmentedBarItem::new(
                                                        t!("storage.apps"),
                                                        8.2,
                                                    )
                                                    .detail("8.2 GB")
                                                    .tone(SegmentedBarTone::Accent),
                                                    SegmentedBarItem::new(
                                                        t!("storage.photos"),
                                                        5.4,
                                                    )
                                                    .detail("5.4 GB")
                                                    .tone(SegmentedBarTone::Success),
                                                    SegmentedBarItem::new(
                                                        t!("storage.media"),
                                                        3.6,
                                                    )
                                                    .detail("3.6 GB")
                                                    .tone(SegmentedBarTone::Warning),
                                                    SegmentedBarItem::new(
                                                        t!("storage.system"),
                                                        2.2,
                                                    )
                                                    .detail("2.2 GB")
                                                    .tone(SegmentedBarTone::Muted),
                                                ]
                                            }),
                                    ),
                            )
                            .child(
                                wp::metro_section()
                                    .title(move || SharedString::from(t!("sec.sparkline.title")))
                                    .description(move || {
                                        Some(SharedString::from(t!("sec.sparkline.desc")))
                                    })
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_2))
                                            .child(
                                                view()
                                                    .w_full()
                                                    .p(px(tokens::SPACE_3))
                                                    .bg(move || t.surface())
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(wp::body(move || t!("spark.rising")))
                                                    .child(
                                                        wp::sparkline()
                                                            .values(vec![
                                                                38.0, 39.2, 38.8, 40.5, 41.9, 43.2,
                                                            ])
                                                            .trend(SparklineTrend::Auto)
                                                            .width(96.0)
                                                            .height(30.0),
                                                    ),
                                            )
                                            .child(
                                                view()
                                                    .w_full()
                                                    .p(px(tokens::SPACE_3))
                                                    .bg(move || t.surface())
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(wp::body(move || t!("spark.falling")))
                                                    .child(
                                                        wp::sparkline()
                                                            .values(vec![
                                                                22.0, 21.5, 21.8, 20.1, 19.4, 18.6,
                                                            ])
                                                            .trend(SparklineTrend::Auto)
                                                            .width(96.0)
                                                            .height(30.0),
                                                    ),
                                            )
                                            .child(
                                                view()
                                                    .w_full()
                                                    .p(px(tokens::SPACE_3))
                                                    .bg(move || t.surface())
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(wp::body(move || t!("spark.flat")))
                                                    .child(
                                                        wp::sparkline()
                                                            .values(vec![
                                                                1.08, 1.08, 1.08, 1.08, 1.08,
                                                            ])
                                                            .trend(SparklineTrend::Auto)
                                                            .width(96.0)
                                                            .height(30.0),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                wp::metro_section()
                                    .title(move || SharedString::from(t!("sec.range_bar.title")))
                                    .description(move || {
                                        Some(SharedString::from(t!("sec.range_bar.desc")))
                                    })
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_3))
                                            .child(
                                                view()
                                                    .w_full()
                                                    .flex_col()
                                                    .gap(px(tokens::SPACE_1))
                                                    .child(wp::caption(move || t!("weather.today")))
                                                    .child(
                                                        wp::range_indicator_bar()
                                                            .domain_min(8.0)
                                                            .domain_max(32.0)
                                                            .min(14.0)
                                                            .max(27.0)
                                                            .current(Some(23.0))
                                                            .min_label("14°")
                                                            .max_label("27°"),
                                                    ),
                                            )
                                            .child(
                                                view()
                                                    .w_full()
                                                    .flex_col()
                                                    .gap(px(tokens::SPACE_1))
                                                    .child(wp::caption(move || {
                                                        t!("weather.tomorrow")
                                                    }))
                                                    .child(
                                                        wp::range_indicator_bar()
                                                            .domain_min(8.0)
                                                            .domain_max(32.0)
                                                            .min(12.0)
                                                            .max(24.0)
                                                            .min_label("12°")
                                                            .max_label("24°"),
                                                    ),
                                            )
                                            .child(
                                                view()
                                                    .w_full()
                                                    .flex_col()
                                                    .gap(px(tokens::SPACE_1))
                                                    .child(wp::caption(move || t!("weather.day3")))
                                                    .child(
                                                        wp::range_indicator_bar()
                                                            .domain_min(8.0)
                                                            .domain_max(32.0)
                                                            .min(16.0)
                                                            .max(30.0)
                                                            .min_label("16°")
                                                            .max_label("30°"),
                                                    ),
                                            ),
                                    ),
                            ),
                    ),
                ),
        )
        .into_element()
}

/// Category 11: On-demand Windows Phone shell overlays, HUDs & optional WpOsShell preview.
pub fn cat_system_overlays_hud(hud: RootOverlayLaunchers) -> AnyElement {
    let ac = hud.open_action_center.clone();
    let ls = hud.open_lock_screen.clone();
    let ts = hud.open_task_switcher.clone();
    let vol = hud.open_volume.clone();
    let pwr = hud.open_power.clone();
    let cor = hud.open_cortana.clone();
    let inc = hud.open_incoming_call.clone();
    let cal = hud.open_phone_call.clone();
    let oob = hud.open_oobe.clone();
    let chm = hud.open_charms.clone();
    let glc = hud.open_glance.clone();
    let spl = hud.open_splash.clone();
    let alm = hud.open_alarm_curtain.clone();
    let rst = hud.open_reset_gear.clone();
    let reset_gear_state = hud.reset_gear_state;
    let reset_gear_progress = hud.reset_gear_progress;
    let alarm_last_action = hud.alarm_last_action;
    let glance_color = hud.glance_color;
    let os_shell = hud.open_os_shell.clone();
    let grd = hud.toggle_grid.clone();
    let grid_active = hud.grid_active;
    let last_event = hud.last_event;

    let glance_colors = [
        (GlanceNightColor::Default, "Default"),
        (GlanceNightColor::Red, "Red"),
        (GlanceNightColor::Green, "Green"),
        (GlanceNightColor::Blue, "Blue"),
        (GlanceNightColor::Accent, "Accent"),
    ];

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.curtains.title")))
                .description(move || Some(SharedString::from(t!("sec.curtains.desc"))))
                .child(
                    wp::wrap_panel()
                        .child(
                            wp::button("ActionCenter")
                                .primary()
                                .on_press(move || ac()),
                        )
                        .child(wp::button("LockScreen").on_press(move || ls()))
                        .child(wp::button("TaskSwitcher").on_press(move || ts())),
                ),
        )
        .child(
            wp::metro_section()
                .title("system hud overlays")
                .description("Global Windows Phone hardware & assistant HUDs.")
                .child(
                    wp::wrap_panel()
                        .child(wp::button("VolumeOverlay").on_press(move || vol()))
                        .child(wp::button("CortanaOverlay").on_press(move || cor()))
                        .child(wp::button("PowerOffCurtain").on_press(move || pwr()))
                        .child(wp::button("IncomingCallBanner").on_press(move || inc()))
                        .child(wp::button("PhoneCallScreen").on_press(move || cal()))
                        .child(wp::button("OobeWizard").on_press(move || oob())),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.win8_lumia_overlays.title")))
                .description(move || Some(SharedString::from(t!("sec.win8_lumia_overlays.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button("CharmsBar")
                                        .primary()
                                        .on_press(move || chm()),
                                )
                                .child(wp::button("GlanceScreen").on_press(move || glc()))
                                .child(wp::button("SplashScreen").on_press(move || spl())),
                        )
                        .child(
                            view()
                                .w_full()
                                .flex_col()
                                .gap(px(tokens::SPACE_1))
                                .child(wp::caption("Glance night color"))
                                .child(wp::wrap_panel().children(glance_colors.into_iter().map(
                                    move |(color, label)| {
                                        wp::button(label)
                                            .small()
                                            .variant(move || {
                                                if glance_color.get() == color {
                                                    ButtonVariant::Primary
                                                } else {
                                                    ButtonVariant::Default
                                                }
                                            })
                                            .on_press(move || glance_color.set(color))
                                    },
                                ))),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("metrogridhelper (25×25+12)")
                .description(
                    "Toggle the official Windows Phone 25px alignment grid overlay across the viewport.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            wp::wrap_panel().child(
                                wp::button(move || {
                                    if grid_active.get() {
                                        SharedString::from("metro grid: on")
                                    } else {
                                        SharedString::from("metro grid: off")
                                    }
                                })
                                .on_press(move || grd()),
                            ),
                        )
                        .child(wp::caption(move || {
                            format!("Last overlay event: {}", last_event.get())
                        })),
                ),
        )
        .child(
            wp::metro_section()
                .title("wposshell (optional full shell demo)")
                .description("Preview the library's full 21-app WpOsShell container on demand.")
                .child(
                    wp::wrap_panel().child(
                        wp::button("preview WpOsShell")
                            .primary()
                            .on_press(move || os_shell()),
                    ),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.alarm_reset.title")))
                .description(move || Some(SharedString::from(t!("sec.alarm_reset.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button(move || t!("overlay.alarm_open_btn"))
                                        .primary()
                                        .on_press(move || alm()),
                                )
                                .child(
                                    wp::button(move || t!("overlay.reset_open_btn"))
                                        .on_press(move || rst()),
                                ),
                        )
                        .child(wp::caption(move || {
                            t!("overlay.alarm_feedback", action = alarm_last_action.get())
                        }))
                        .child(
                            view()
                                .w_full()
                                .flex_col()
                                .gap(px(tokens::SPACE_1))
                                .child(wp::caption(move || t!("overlay.reset_state_label")))
                                .child(
                                    wp::wrap_panel()
                                        .child(
                                            wp::button(move || t!("overlay.reset_spinning"))
                                                .small()
                                                .variant(move || {
                                                    if reset_gear_state.get()
                                                        == ResetGearState::Spinning
                                                    {
                                                        ButtonVariant::Primary
                                                    } else {
                                                        ButtonVariant::Default
                                                    }
                                                })
                                                .on_press(move || {
                                                    reset_gear_state.set(ResetGearState::Spinning);
                                                }),
                                        )
                                        .child(
                                            wp::button(move || t!("overlay.reset_completed"))
                                                .small()
                                                .variant(move || {
                                                    if reset_gear_state.get()
                                                        == ResetGearState::Completed
                                                    {
                                                        ButtonVariant::Primary
                                                    } else {
                                                        ButtonVariant::Default
                                                    }
                                                })
                                                .on_press(move || {
                                                    reset_gear_state.set(ResetGearState::Completed);
                                                    reset_gear_progress.set(Some(100.0));
                                                }),
                                        )
                                        .child(
                                            wp::button(move || t!("overlay.reset_error"))
                                                .small()
                                                .variant(move || {
                                                    if reset_gear_state.get()
                                                        == ResetGearState::Error
                                                    {
                                                        ButtonVariant::Primary
                                                    } else {
                                                        ButtonVariant::Default
                                                    }
                                                })
                                                .on_press(move || {
                                                    reset_gear_state.set(ResetGearState::Error);
                                                    reset_gear_progress.set(Some(42.0));
                                                }),
                                        )
                                        .child(
                                            wp::button(move || {
                                                if reset_gear_progress.get().is_some() {
                                                    t!("overlay.reset_progress_det")
                                                } else {
                                                    t!("overlay.reset_progress_indet")
                                                }
                                            })
                                            .small()
                                            .on_press(move || {
                                                reset_gear_progress.update(|p| {
                                                    *p = if p.is_some() { None } else { Some(68.0) };
                                                });
                                            }),
                                        ),
                                ),
                        ),
                ),
        )
        .into_element()
}
