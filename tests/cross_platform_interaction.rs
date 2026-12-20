//! Cross-platform mobile + desktop interaction regression tests:
//! - Android system back (`app.back()`) & desktop `Alt+ArrowLeft`/`Alt+ArrowRight`
//!   navigation on `NavigationFrame` and `WpShell`
//! - `Switch` horizontal touch/mouse drag & keyboard toggle without double-firing
//! - `ContextMenuTrigger` touch movement cancels long-press activation
//! - `PullToRefresh`, `SwipeItem`, and `ImageViewer` controls & TSX exports

use std::time::Duration;

use nsh_core::{Size as Viewport, geometry::point, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, TouchAction, TouchPointer};
use nsh_wpui::{self as wp, IconName, ImageViewerItem, SwipeActionItem, tokens, use_wp_nav};

fn start<C: Component<Props = ()>>() -> Headless {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(480.0), px(800.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = Os::Linux;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

#[component]
fn NavFrameBody() -> impl IntoElement {
    let nav = use_wp_nav().expect("WpNavController should be provided");
    let nav_route = nav.clone();
    let nav_flags = nav.clone();
    let nav_details = nav.clone();
    let nav_settings = nav.clone();
    view()
        .size_full()
        .flex_col()
        .gap(px(tokens::SPACE_2))
        .p(px(tokens::SPACE_4))
        .child(text(move || format!("route:{}", nav_route.current())))
        .child(text(move || {
            format!(
                "back:{} fwd:{}",
                nav_flags.can_go_back(),
                nav_flags.can_go_forward()
            )
        }))
        .child(
            wp::button("go details")
                .test_id("push-details")
                .on_press(move || nav_details.push("details")),
        )
        .child(
            wp::button("go settings")
                .test_id("push-settings")
                .on_press(move || nav_settings.push("settings")),
        )
}

#[component]
fn NavFrameHarness() -> impl IntoElement {
    wp::init();
    wp::navigation_frame()
        .default_route("home")
        .child(nav_frame_body())
}

#[test]
fn navigation_frame_system_back_and_desktop_shortcuts() {
    let mut app = start::<NavFrameHarness>();
    app.wait_for("text:route:home").unwrap();
    app.wait_for("text:back:false fwd:false").unwrap();

    app.press("id:push-details").unwrap();
    app.press("id:push-settings").unwrap();
    app.wait_for("text:route:settings").unwrap();
    app.wait_for("text:back:true fwd:false").unwrap();

    // Android system back pops settings -> details and records forward history.
    app.back().unwrap();
    app.wait_for("text:route:details").unwrap();
    app.wait_for("text:back:true fwd:true").unwrap();

    // Desktop Alt+ArrowRight restores details -> settings.
    app.press_key("Alt+ArrowRight").unwrap();
    app.wait_for("text:route:settings").unwrap();
    app.wait_for("text:back:true fwd:false").unwrap();

    // Desktop Alt+ArrowLeft pops settings -> details -> home.
    app.press_key("Alt+ArrowLeft").unwrap();
    app.wait_for("text:route:details").unwrap();
    app.press_key("Alt+ArrowLeft").unwrap();
    app.wait_for("text:route:home").unwrap();
    app.wait_for("text:back:false fwd:true").unwrap();
}

#[component]
fn WpShellNavHarness() -> impl IntoElement {
    wp::init();
    let back_count = signal(0_u32);
    let fwd_count = signal(0_u32);
    wp::wp_shell()
        .can_go_back(true)
        .can_go_forward(true)
        .on_back(move || back_count.update(|n| *n += 1))
        .on_forward(move || fwd_count.update(|n| *n += 1))
        .child(
            view()
                .p(px(tokens::SPACE_4))
                .child(text(move || {
                    format!("shell-back:{} shell-fwd:{}", back_count.get(), fwd_count.get())
                })),
        )
}

#[test]
fn wp_shell_handles_system_back_and_desktop_back_forward() {
    let mut app = start::<WpShellNavHarness>();
    app.wait_for("text:shell-back:0 shell-fwd:0").unwrap();

    app.back().unwrap();
    app.wait_for("text:shell-back:1 shell-fwd:0").unwrap();

    app.press_key("Alt+ArrowLeft").unwrap();
    app.wait_for("text:shell-back:2 shell-fwd:0").unwrap();

    app.press_key("Alt+ArrowRight").unwrap();
    app.wait_for("text:shell-back:2 shell-fwd:1").unwrap();
}

#[component]
fn SwitchDragHarness() -> impl IntoElement {
    wp::init();
    let checked = signal(false);
    let changes = signal(0_u32);
    view()
        .size_full()
        .p(px(tokens::SPACE_4))
        .gap(px(tokens::SPACE_3))
        .child(text(move || {
            format!("checked:{} changes:{}", checked.get(), changes.get())
        }))
        .child(
            wp::toggle_switch("Wi-Fi")
                .test_id("drag-switch")
                .checked(move || Some(checked.get()))
                .on_change(move |v: &bool| {
                    checked.set(*v);
                    changes.update(|n| *n += 1);
                }),
        )
}

#[test]
fn switch_horizontal_drag_and_keys_toggle_cleanly_once() {
    let mut app = start::<SwitchDragHarness>();
    app.wait_for("text:checked:false changes:0").unwrap();

    // Touch drag across switch toggles false -> true exactly once (no double toggle).
    app.touch(&[TouchPointer::new(
        1,
        vec![
            TouchAction::Down {
                target: "role:switch[Wi-Fi]".into(),
                position: Some(point(px(6.0), px(12.0))),
            },
            TouchAction::Move {
                position: point(px(54.0), px(12.0)),
            },
            TouchAction::Up,
        ],
    )])
    .unwrap();
    app.wait_for("text:checked:true changes:1").unwrap();

    // Standard tap toggles true -> false.
    app.press("role:switch[Wi-Fi]").unwrap();
    app.wait_for("text:checked:false changes:2").unwrap();

    // Keyboard ArrowRight turns it on cleanly; ArrowLeft turns it off.
    app.press_key("Tab").unwrap();
    app.press_key("ArrowRight").unwrap();
    app.wait_for("text:checked:true changes:3").unwrap();
    app.press_key("ArrowLeft").unwrap();
    app.wait_for("text:checked:false changes:4").unwrap();
}

#[component]
fn ContextMenuMoveHarness() -> impl IntoElement {
    wp::init();
    view().size_full().p(px(tokens::SPACE_4)).child(
        wp::context_menu()
            .child(
                wp::context_menu_trigger().child(
                    view()
                        .test_id("ctx-target")
                        .w(px(240.0))
                        .h(px(64.0))
                        .child(text("Long press target")),
                ),
            )
            .child(
                wp::context_menu_content()
                    .child(wp::context_menu_item().label("Pin to Start")),
            ),
    )
}

#[test]
fn context_menu_touch_move_cancels_long_press() {
    let mut app = start::<ContextMenuMoveHarness>();
    app.touch(&[TouchPointer::new(
        1,
        vec![
            TouchAction::Down {
                target: "id:ctx-target".into(),
                position: Some(point(px(40.0), px(20.0))),
            },
            TouchAction::Move {
                position: point(px(40.0), px(52.0)),
            },
            TouchAction::Pause {
                duration: Some(Duration::from_millis(650)),
            },
            TouchAction::Up,
        ],
    )])
    .unwrap();

    // Menu item should NOT have opened because touch moved > 10pt.
    assert!(app.wait_for("text:Pin to Start").is_err());
}

#[component]
fn NewControlsHarness() -> impl IntoElement {
    wp::init();
    let swipe_act = signal(SharedString::from("none"));
    let refresh_hits = signal(0_u32);
    let viewer_open = signal(false);
    let viewer_idx = signal(0_usize);
    let viewer_zoom = signal(1.0_f32);

    view()
        .size_full()
        .flex_col()
        .gap(px(tokens::SPACE_3))
        .p(px(tokens::SPACE_4))
        .child(text(move || format!("swipe:{}", swipe_act.get())))
        .child(text(move || format!("refresh:{}", refresh_hits.get())))
        .child(text(move || {
            format!(
                "viewer:{} idx:{} zoom:{:.1}",
                viewer_open.get(),
                viewer_idx.get(),
                viewer_zoom.get()
            )
        }))
        .child(
            wp::swipe_item()
                .test_id("swipe-row")
                .leading_actions(vec![
                    SwipeActionItem::new("pin", "pin")
                        .with_icon(IconName::Pin)
                        .accent(),
                ])
                .trailing_actions(vec![
                    SwipeActionItem::new("delete", "delete")
                        .with_icon(IconName::Delete)
                        .destructive(),
                ])
                .on_action(move |id: &SharedString| swipe_act.set(id.clone()))
                .child(view().h(px(52.0)).child(text("Inbox message"))),
        )
        .child(
            view().w_full().h(px(140.0)).child(
                wp::pull_to_refresh()
                    .test_id("ptr-box")
                    .on_refresh(move || refresh_hits.update(|n| *n += 1))
                    .child(
                        wp::button("Feed item 1")
                            .test_id("ptr-inner"),
                    ),
            ),
        )
        .child(
            wp::button("open viewer")
                .test_id("open-viewer")
                .on_press(move || viewer_open.set(true)),
        )
        .child(
            wp::image_viewer()
                .open(move || Some(viewer_open.get()))
                .index(move || Some(viewer_idx.get()))
                .items(vec![
                    ImageViewerItem::new("").title("Photo 1"),
                    ImageViewerItem::new("").title("Photo 2"),
                ])
                .on_open_change(move |o: &bool| viewer_open.set(*o))
                .on_index_change(move |i: &usize| viewer_idx.set(*i))
                .on_zoom_change(move |z: &f32| viewer_zoom.set(*z)),
        )
}

#[test]
fn swipe_item_pull_to_refresh_and_image_viewer_work_cross_platform() {
    let mut app = start::<NewControlsHarness>();
    app.wait_for("text:swipe:none").unwrap();
    app.wait_for("text:refresh:0").unwrap();
    app.wait_for("text:viewer:false idx:0 zoom:1.0").unwrap();

    // SwipeItem: right-click opens trailing actions, pressing delete triggers destructive action.
    app.right_click("id:swipe-row").unwrap();
    app.press("role:button[delete]").unwrap();
    app.wait_for("text:swipe:delete").unwrap();

    // PullToRefresh: F5 triggers refresh on desktop, touch pull-down triggers refresh on mobile.
    app.press_key("F5").unwrap();
    app.wait_for("text:refresh:1").unwrap();

    app.touch(&[TouchPointer::new(
        2,
        vec![
            TouchAction::Down {
                target: "id:ptr-box".into(),
                position: Some(point(px(120.0), px(12.0))),
            },
            TouchAction::Move {
                position: point(px(120.0), px(180.0)),
            },
            TouchAction::Up,
        ],
    )])
    .unwrap();
    app.wait_for("text:refresh:2").unwrap();

    // ImageViewer: open, navigate with ArrowRight, zoom with +, and dismiss via system back.
    app.press("id:open-viewer").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    app.wait_for("text:viewer:true idx:0 zoom:1.0").unwrap();
    app.wait_for("text:Photo 1").unwrap();

    app.press_key("ArrowRight").unwrap();
    app.wait_for("text:viewer:true idx:1 zoom:1.0").unwrap();
    app.wait_for("text:Photo 2").unwrap();

    app.back().unwrap();
    app.run_for(Duration::from_millis(350)).unwrap();
    app.wait_for("text:viewer:false idx:1 zoom:1.0").unwrap();
}

#[test]
fn new_cross_platform_controls_are_exported_in_tsx() {
    let ts = nsh_core::element::declarations(&wp::registry(), &[]);
    for name in ["ImageViewer", "PullToRefresh", "SwipeItem"] {
        assert!(
            ts.contains(name),
            "missing TSX declaration for new control `{name}`"
        );
    }
}
