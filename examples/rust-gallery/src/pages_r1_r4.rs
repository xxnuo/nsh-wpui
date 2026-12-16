//! Dedicated R1–R4 showcase sections for the Rust Gallery:
//! - R1 Controls (`MediaPlayer`, `InkPresenter`, `Map`, `CameraViewfinder`, `Lens`,
//!   `SemanticZoom`, `ListView` with `ReorderMode`, `IconName::search` browser,
//!   `SlideInAnimationGroup`, full `StatusBar` glyphs)
//! - R2 Soft Keyboards & Feedback (`WordFlowKeyboard`, `PhoneDialerPad`, `PinPad`, `WpFeedback`)
//! - R2/R3 Overlays & 9 System Contract Pickers.

use nsh_core::prelude::*;
use nsh_wpui::{
    self as wp, CameraCaptureResult, CameraGridMode, CameraLensFilter, CameraLensItem, IconName,
    InkColorRole, ListViewItem, ListViewReorderEvent, ListViewSelectionMode, MapCoord, MapLayer,
    MapPushpin, MapRoute, NetworkType, PickerPhoneChoice, SharePayload, SlideDirection, WpAccent,
    WpHaptic, WpSound, tokens,
};

pub(crate) fn row() -> View {
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(tokens::SPACE_3))
}

pub(crate) fn section(
    label: &'static str,
    description: &'static str,
    content: impl IntoElement,
) -> AnyElement {
    view()
        .w_full()
        .gap(px(tokens::SPACE_2))
        .child(wp::title(label))
        .child(wp::caption(description))
        .child(
            view()
                .w_full()
                .p(px(tokens::SPACE_4))
                .gap(px(tokens::SPACE_3))
                .bg(move || tokens::surface())
                .border_2()
                .border_color(move || tokens::border())
                .child(content),
        )
        .into_element()
}

/// Interactive launchers for R2 global HUD overlays, passed down from `Gallery`
/// so overlays dock cleanly over the full shell viewport.
#[derive(Clone)]
pub struct HudLaunchers {
    pub open_volume: std::rc::Rc<dyn Fn()>,
    pub open_oobe: std::rc::Rc<dyn Fn()>,
    pub open_power: std::rc::Rc<dyn Fn()>,
    pub open_cortana: std::rc::Rc<dyn Fn()>,
    pub open_incoming_call: std::rc::Rc<dyn Fn()>,
    pub open_phone_call: std::rc::Rc<dyn Fn()>,
    pub last_hud_result: ReadSignal<SharedString>,
}

/// Dedicated `"media"` Pivot page showcasing all new R1 controls:
/// `MediaPlayer`, `InkPresenter`, `Map`, `CameraViewfinder` + `Lens`,
/// `SemanticZoom`, and `ListView` with `ReorderMode`.
pub fn media_and_controls_page() -> AnyElement {
    let compact_player = signal(false);
    let media_status = signal(SharedString::from("Paused · 00:00"));
    let ink_count = signal(0_usize);

    let map_layer = signal(MapLayer::Road);
    let map_zoom = signal(12.0_f32);
    let map_status = signal(SharedString::from("Seattle · Road"));

    let selected_lens = signal(Some(SharedString::from("pro")));
    let cam_grid = signal(CameraGridMode::Thirds);
    let cam_status = signal(SharedString::from("Ready · Lumia Pro"));

    let zoomed_out = signal(false);

    let list_items = signal(vec![
        ListViewItem::new("p1", "Pinned Contacts")
            .subtitle("Alex, Mina, David")
            .meta("3")
            .icon(IconName::People),
        ListViewItem::new("p2", "Outlook Inbox")
            .subtitle("Unread Metro specs")
            .meta("5")
            .icon(IconName::Mail),
        ListViewItem::new("p3", "Zune Playlist")
            .subtitle("Lumia Horizon · 18 tracks")
            .meta("42m")
            .icon(IconName::Music),
        ListViewItem::new("p4", "Camera Roll")
            .subtitle("DNG + JPEG captures")
            .meta("24")
            .icon(IconName::Camera),
    ]);
    let list_reorder = signal(true);
    let list_status = signal(SharedString::from("Order: Pinned Contacts, Outlook Inbox, Zune Playlist, Camera Roll"));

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
        MapPushpin {
            id: "redmond".into(),
            label: "Redmond".into(),
            lat: 47.6740,
            lon: -122.1215,
            accent: Some(WpAccent::Magenta),
            icon: Some(IconName::Home),
            selected: false,
        },
    ];
    let routes = vec![MapRoute {
        points: vec![
            MapCoord::new(47.6097, -122.3422),
            MapCoord::new(47.6205, -122.3493),
            MapCoord::new(47.6400, -122.2500),
            MapCoord::new(47.6740, -122.1215),
        ],
        label: Some("SR-520 Express".into()),
    }];

    let custom_lenses = vec![
        CameraLensItem::new("pro", "Lumia Pro", IconName::Camera, CameraLensFilter::None),
        CameraLensItem::new("mono", "Noir Mono", IconName::Eye, CameraLensFilter::Mono),
        CameraLensItem::new("vivid", "Vivid", IconName::Sparkles, CameraLensFilter::Vivid),
        CameraLensItem::new("sepia", "Classic", IconName::Image, CameraLensFilter::Sepia),
        CameraLensItem::new("vision", "Bing Vision", IconName::Search, CameraLensFilter::BingVision),
    ];

    let sem_groups = [
        ("A", "Alarms · Camera · Calendar"),
        ("M", "Maps · Messaging · Music+Video"),
        ("P", "People · Phone · Photos"),
        ("S", "Settings · Storage · Store"),
    ];

    view()
        .w_full()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(section(
            "MediaPlayer (Zune Transport)",
            "Zune-styled audio/video player with scrubber timeline, repeat/shuffle, equalizer visualizer, and compact mini bar.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_3))
                .child(
                    row()
                        .child(
                            wp::button(move || {
                                if compact_player.get() {
                                    SharedString::from("full player")
                                } else {
                                    SharedString::from("compact bar")
                                }
                            })
                            .small()
                            .on_press(move || compact_player.update(|c| *c = !*c)),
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
                                if *p { "Playing" } else { "Paused" }.into(),
                            );
                        })
                        .on_next(move || {
                            media_status.set("Skipped to next track".into());
                            wp::toast("Next track");
                        })
                        .on_prev(move || {
                            media_status.set("Returned to previous track".into());
                            wp::toast("Previous track");
                        }),
                ),
        ))
        .child(section(
            "InkPresenter (Handwriting Canvas)",
            "Hardware-accelerated Metro ink canvas with semantic color swatches, width selector, eraser, undo, and clear.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_2))
                .child(wp::caption(move || {
                    format!("Ink strokes: {}", ink_count.get())
                }))
                .child(
                    wp::ink_presenter()
                        .height(220.0)
                        .color(InkColorRole::Accent)
                        .stroke_width(4.0)
                        .show_toolbar(true)
                        .on_strokes_change(move |strokes: &Vec<wp::InkStroke>| {
                            ink_count.set(strokes.len());
                        })
                        .on_clear(move || ink_count.set(0)),
                ),
        ))
        .child(section(
            "Map (wp_map)",
            "Vector Metro map supporting Road, Transit, Aerial, and Dark layers, pushpins, routes, panning, and zoom.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_3))
                .child(
                    row()
                        .child(wp::button("road").small().on_press(move || {
                            map_layer.set(MapLayer::Road);
                            map_status.set("Layer: Road".into());
                        }))
                        .child(wp::button("transit").small().on_press(move || {
                            map_layer.set(MapLayer::Transit);
                            map_status.set("Layer: Transit".into());
                        }))
                        .child(wp::button("aerial").small().on_press(move || {
                            map_layer.set(MapLayer::Aerial);
                            map_status.set("Layer: Aerial".into());
                        }))
                        .child(wp::button("dark").small().on_press(move || {
                            map_layer.set(MapLayer::Dark);
                            map_status.set("Layer: Dark".into());
                        }))
                        .child(wp::caption(move || map_status.get())),
                )
                .child(
                    wp::wp_map()
                        .default_center(MapCoord::new(47.6205, -122.3493))
                        .zoom(move || Some(map_zoom.get()))
                        .on_zoom_change(move |z: &f32| map_zoom.set(*z))
                        .layer(move || Some(map_layer.get()))
                        .on_layer_change(move |l: &MapLayer| {
                            map_layer.set(*l);
                            map_status.set(format!("Layer: {l:?}").into());
                        })
                        .pushpins(pushpins)
                        .routes(routes)
                        .height(280.0)
                        .on_pushpin_press(move |id: &SharedString| {
                            map_status.set(format!("Pushpin: {id}").into());
                            wp::toast(format!("Pin: {id}"));
                        }),
                ),
        ))
        .child(section(
            "CameraViewfinder & Lens (Lumia Pro Arc Dials)",
            "PureView viewfinder with tap-to-focus reticle, composition grids, Pro arc dials (WB/Focus/ISO/Shutter/EV), and Lens strip.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_3))
                .child(
                    row()
                        .child(wp::button("thirds grid").small().on_press(move || {
                            cam_grid.set(CameraGridMode::Thirds);
                        }))
                        .child(wp::button("golden grid").small().on_press(move || {
                            cam_grid.set(CameraGridMode::Golden);
                        }))
                        .child(wp::button("crosshair").small().on_press(move || {
                            cam_grid.set(CameraGridMode::Crosshair);
                        }))
                        .child(wp::caption(move || cam_status.get())),
                )
                .child(
                    wp::lens()
                        .items(custom_lenses.clone())
                        .selected(move || selected_lens.get())
                        .on_select(move |item: &CameraLensItem| {
                            selected_lens.set(Some(item.id.clone()));
                            cam_status.set(format!("Lens: {}", item.name).into());
                        }),
                )
                .child(
                    wp::camera_viewfinder()
                        .lenses(custom_lenses)
                        .grid(move || Some(cam_grid.get()))
                        .default_pro_mode(true)
                        .height(420.0)
                        .on_capture(move |res: &CameraCaptureResult| {
                            cam_status.set(
                                format!(
                                    "Captured ISO {} · {} · EV {:+.1}",
                                    res.iso, res.shutter_label, res.ev
                                )
                                .into(),
                            );
                            wp::toast("Photo saved to Camera Roll");
                        })
                        .on_open_roll(move || {
                            cam_status.set("Opened Camera Roll".into());
                        }),
                ),
        ))
        .child(section(
            "SemanticZoom (Two-State Continuum Zoom)",
            "Switch or pinch between detailed section items and a JumpList-style zoomed-out tile overview.",
            wp::semantic_zoom()
                .zoomed_out(move || Some(zoomed_out.get()))
                .on_view_change(move |out: &bool| zoomed_out.set(*out))
                .zoomed_out_view(
                    view()
                        .w_full()
                        .grid()
                        .grid_cols(2)
                        .gap(px(tokens::SPACE_2))
                        .children(sem_groups.into_iter().map(move |(letter, desc)| {
                            view()
                                .role(AccessibilityRole::Button)
                                .label(format!("Zoom to {letter}"))
                                .cursor_pointer()
                                .p(px(tokens::SPACE_3))
                                .min_h(px(72.0))
                                .bg(move || tokens::accent())
                                .flex_col()
                                .justify_between()
                                .on_press(move || zoomed_out.set(false))
                                .child(
                                    wp::title(letter)
                                        .text_color(move || tokens::on_accent()),
                                )
                                .child(
                                    wp::caption(desc)
                                        .text_color(move || tokens::on_accent()),
                                )
                        })),
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .children(sem_groups.into_iter().map(move |(letter, desc)| {
                            view()
                                .w_full()
                                .p(px(tokens::SPACE_3))
                                .border_1()
                                .border_color(move || tokens::border())
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_3))
                                .child(
                                    view()
                                        .size(px(34.0))
                                        .bg(move || tokens::accent())
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            wp::subtitle(letter)
                                                .text_color(move || tokens::on_accent()),
                                        ),
                                )
                                .child(wp::body(desc))
                        })),
                ),
        ))
        .child(section(
            "ListView with ReorderMode & Drag-to-Reorder",
            "Toggle reorder mode, use accessible Move Up/Down buttons, or drag rows vertically via grip handles.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_2))
                .child(wp::caption(move || list_status.get()))
                .child(
                    wp::list_view()
                        .items(move || list_items.get())
                        .reorder_mode(move || Some(list_reorder.get()))
                        .on_reorder_mode_change(move |m: &bool| list_reorder.set(*m))
                        .show_reorder_toggle(true)
                        .selection_mode(ListViewSelectionMode::Single)
                        .on_reorder(move |ev: &ListViewReorderEvent| {
                            list_items.set(ev.items.clone());
                            let names: Vec<&str> =
                                ev.items.iter().map(|i| i.title.as_ref()).collect();
                            list_status.set(
                                format!("Order ({}->{}): {}", ev.from, ev.to, names.join(", "))
                                    .into(),
                            );
                        })
                        .on_press(move |id: &SharedString| {
                            list_status.set(format!("Selected row: {id}").into());
                        }),
                ),
        ))
        .into_element()
}

/// Live `IconName::search` browser across all 1,263 `WindowsIcons`.
pub fn icons_browser_section() -> AnyElement {
    let query = signal(SharedString::from("camera"));
    let selected_icon = signal(SharedString::from("camera"));
    let total_count = IconName::ALL.len();

    section(
        "WindowsIcons Catalog & IconName::search",
        "Search across all 1,263 normalized Windows Phone appbar SVGs rendered in currentColor.",
        view()
            .w_full()
            .gap(px(tokens::SPACE_3))
            .child(
                view()
                    .w_full()
                    .max_w(px(460.0))
                    .child(
                        wp::input()
                            .accessibility_label("Search WindowsIcons")
                            .placeholder("Search 1,263 icons (e.g. battery, camera, mail)...")
                            .value(move || Some(query.get()))
                            .on_change(move |v: &SharedString| query.set(v.clone())),
                    ),
            )
            .child(wp::caption(move || {
                let q = query.get();
                let matches = if q.trim().is_empty() {
                    IconName::ALL.to_vec()
                } else {
                    IconName::search(&q)
                };
                format!(
                    "{} matching / {} total icons · selected: {}",
                    matches.len(),
                    total_count,
                    selected_icon.get()
                )
            }))
            .child(dynamic(move || {
                let q = query.get();
                let matches: Vec<IconName> = if q.trim().is_empty() {
                    IconName::ALL.iter().copied().take(36).collect()
                } else {
                    IconName::search(&q).into_iter().take(36).collect()
                };
                if matches.is_empty() {
                    return wp::empty_state("no matching icons")
                        .description("try 'battery', 'arrow', or 'phone'")
                        .into_element();
                }
                view()
                    .w_full()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(tokens::SPACE_2))
                    .children(matches.into_iter().map(move |ic| {
                        let name = ic.name();
                        let is_sel = selected_icon.get().as_ref() == name;
                        view()
                            .role(AccessibilityRole::Button)
                            .label(format!("Icon {name}"))
                            .focusable(true)
                            .cursor_pointer()
                            .w(px(96.0))
                            .min_h(px(68.0))
                            .p(px(tokens::SPACE_2))
                            .border_1()
                            .border_color(move || {
                                if is_sel {
                                    tokens::accent()
                                } else {
                                    tokens::border()
                                }
                            })
                            .bg(move || {
                                if is_sel {
                                    tokens::accent().opacity(0.16)
                                } else {
                                    tokens::background()
                                }
                            })
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(tokens::SPACE_1))
                            .on_press(move || {
                                wp::play_sound(WpSound::Tap);
                                selected_icon.set(name.into());
                            })
                            .child(wp::wp_icon(ic))
                            .child(
                                wp::caption(name)
                                    .number_of_lines(1)
                                    .text_color(move || tokens::subtle()),
                            )
                    }))
                    .into_element()
            })),
    )
}

/// R2 Soft Keyboards (`WordFlowKeyboard`, `PhoneDialerPad`, `PinPad`) + `WpFeedback`.
pub fn soft_input_and_feedback_section() -> AnyElement {
    let wf_text = signal(SharedString::from("Hello Lumia"));
    let dial_num = signal(SharedString::from("206555"));
    let pin_status = signal(SharedString::from("Enter 4-6 digit PIN (try 1234)"));
    let pin_error = signal(None::<SharedString>);
    let sounds_on = signal(true);
    let vibrate_on = signal(true);

    section(
        "Soft Keyboards & WpFeedback (WordFlow, Dialer, PinPad)",
        "WordFlowKeyboard with swipe-trail + suggestions, T9 PhoneDialerPad, masked PinPad, and Metro PCM audio/haptics.",
        view()
            .w_full()
            .gap(px(tokens::SPACE_4))
            .child(
                view()
                    .w_full()
                    .gap(px(tokens::SPACE_2))
                    .child(wp::subtitle("WordFlowKeyboard"))
                    .child(wp::caption(move || format!("Composed: {}", wf_text.get())))
                    .child(
                        wp::word_flow_keyboard()
                            .value(move || Some(wf_text.get()))
                            .on_change(move |v: &SharedString| wf_text.set(v.clone()))
                            .on_submit(move |v: &SharedString| {
                                wp::toast(format!("WordFlow submitted: {v}"));
                            }),
                    ),
            )
            .child(wp::separator())
            .child(
                view()
                    .w_full()
                    .max_w(px(360.0))
                    .gap(px(tokens::SPACE_2))
                    .child(wp::subtitle("PhoneDialerPad (T9 + DTMF)"))
                    .child(
                        wp::phone_dialer_pad()
                            .value(move || Some(dial_num.get()))
                            .on_change(move |v: &SharedString| dial_num.set(v.clone()))
                            .on_call(move |num: &SharedString| {
                                wp::toast(format!("Dialing {num}..."));
                            }),
                    ),
            )
            .child(wp::separator())
            .child(
                view()
                    .w_full()
                    .max_w(px(360.0))
                    .gap(px(tokens::SPACE_2))
                    .child(wp::subtitle("PinPad"))
                    .child(wp::caption(move || pin_status.get()))
                    .child(
                        wp::pin_pad()
                            .min_length(4)
                            .max_length(6)
                            .title("enter device PIN")
                            .error(move || pin_error.get())
                            .on_submit(move |pin: &SharedString| {
                                if pin.as_ref() == "1234" {
                                    pin_error.set(None);
                                    pin_status.set("PIN accepted (1234)".into());
                                    wp::toast("PIN accepted");
                                } else {
                                    pin_error.set(Some("Wrong PIN (hint: 1234)".into()));
                                    pin_status.set(format!("Rejected PIN: {pin}").into());
                                }
                            })
                            .on_cancel(move || {
                                pin_error.set(None);
                                pin_status.set("PIN entry cancelled".into());
                            }),
                    ),
            )
            .child(wp::separator())
            .child(
                view()
                    .w_full()
                    .gap(px(tokens::SPACE_2))
                    .child(wp::subtitle("WpFeedback (Sounds & Haptics)"))
                    .child(
                        row()
                            .child(
                                wp::toggle_switch("UI Sounds")
                                    .checked(move || Some(sounds_on.get()))
                                    .on_change(move |s: &bool| {
                                        sounds_on.set(*s);
                                        wp::set_feedback_prefs(*s, vibrate_on.get_untracked());
                                    }),
                            )
                            .child(
                                wp::toggle_switch("Haptics")
                                    .checked(move || Some(vibrate_on.get()))
                                    .on_change(move |v: &bool| {
                                        vibrate_on.set(*v);
                                        wp::set_feedback_prefs(sounds_on.get_untracked(), *v);
                                    }),
                            ),
                    )
                    .child(
                        row()
                            .child(wp::button("tap").small().on_press(|| {
                                wp::play_sound(WpSound::Tap);
                                wp::trigger_haptic(WpHaptic::Light);
                            }))
                            .child(wp::button("shutter").small().on_press(|| {
                                wp::play_sound(WpSound::Shutter);
                                wp::trigger_haptic(WpHaptic::Medium);
                            }))
                            .child(wp::button("notify").small().on_press(|| {
                                wp::play_sound(WpSound::Notify);
                                wp::trigger_haptic(WpHaptic::Success);
                            }))
                            .child(wp::button("dtmf 5").small().on_press(|| {
                                wp::play_dtmf('5');
                                wp::trigger_haptic(WpHaptic::Selection);
                            }))
                            .child(wp::button("ringtone").small().on_press(|| {
                                wp::play_sound(WpSound::Ringtone);
                            })),
                    ),
            ),
    )
}

/// Interactive StatusBar with ALL WP8.1 glyphs + SlideInAnimationGroup demo.
pub fn status_bar_and_slide_in_sections() -> AnyElement {
    let net_idx = signal(0_usize);
    let nets = [
        NetworkType::Lte,
        NetworkType::HspaPlus,
        NetworkType::ThreeG,
        NetworkType::Edge,
        NetworkType::None,
    ];
    let sig_bars = signal(4_u32);
    let airplane = signal(false);
    let roaming = signal(true);
    let bluetooth = signal(true);
    let battery_saver = signal(true);
    let vibrate = signal(true);
    let silent = signal(false);
    let quiet_hours = signal(true);
    let driving_mode = signal(false);
    let location_active = signal(true);
    let media_playing = signal(true);
    let charging = signal(true);
    let busy = signal(false);

    let slide_trigger = signal(1_u64);
    let slide_dir = signal(SlideDirection::Right);

    view()
        .w_full()
        .gap(px(tokens::SPACE_6))
        .child(section(
            "Full StatusBar Glyph Set (SystemTray)",
            "Toggle cellular network types, signal bars, airplane, roaming, bluetooth, battery saver, vibrate, silent, quiet hours, driving mode, GPS, and media glyphs.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_3))
                .child(
                    wp::status_bar()
                        .network_type(move || nets[net_idx.get() % nets.len()])
                        .signal(move || sig_bars.get())
                        .airplane(move || airplane.get())
                        .roaming(move || roaming.get())
                        .bluetooth(move || bluetooth.get())
                        .battery_saver(move || battery_saver.get())
                        .vibrate(move || vibrate.get())
                        .silent(move || silent.get())
                        .quiet_hours(move || quiet_hours.get())
                        .driving_mode(move || driving_mode.get())
                        .location_active(move || location_active.get())
                        .media_playing(move || media_playing.get())
                        .battery(84)
                        .charging(move || charging.get())
                        .indeterminate_progress(move || busy.get())
                        .progress_text(move || {
                            if busy.get() {
                                Some("Syncing...".into())
                            } else {
                                None
                            }
                        }),
                )
                .child(
                    row()
                        .child(wp::button("cycle net").small().on_press(move || {
                            net_idx.update(|i| *i = (*i + 1) % 5);
                        }))
                        .child(wp::button("signal +").small().on_press(move || {
                            sig_bars.update(|s| *s = (*s + 1) % 6);
                        }))
                        .child(wp::button("airplane").small().on_press(move || {
                            airplane.update(|v| *v = !*v);
                        }))
                        .child(wp::button("roaming").small().on_press(move || {
                            roaming.update(|v| *v = !*v);
                        }))
                        .child(wp::button("bluetooth").small().on_press(move || {
                            bluetooth.update(|v| *v = !*v);
                        }))
                        .child(wp::button("saver").small().on_press(move || {
                            battery_saver.update(|v| *v = !*v);
                        }))
                        .child(wp::button("quiet").small().on_press(move || {
                            quiet_hours.update(|v| *v = !*v);
                        }))
                        .child(wp::button("driving").small().on_press(move || {
                            driving_mode.update(|v| *v = !*v);
                        }))
                        .child(wp::button("gps").small().on_press(move || {
                            location_active.update(|v| *v = !*v);
                        }))
                        .child(wp::button("silent").small().on_press(move || {
                            silent.update(|v| *v = !*v);
                        }))
                        .child(wp::button("tray busy").small().on_press(move || {
                            busy.update(|v| *v = !*v);
                        })),
                ),
        ))
        .child(section(
            "SlideInAnimationGroup (Staggered Entrance)",
            "WP8 staggered MotionSpec entrance group coordinating directional slide-in delays across children.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_3))
                .child(
                    row()
                        .child(wp::button("replay slide-in").primary().on_press(move || {
                            slide_trigger.update(|n| *n = n.wrapping_add(1));
                        }))
                        .child(wp::button("from left").small().on_press(move || {
                            slide_dir.set(SlideDirection::Left);
                            slide_trigger.update(|n| *n = n.wrapping_add(1));
                        }))
                        .child(wp::button("from right").small().on_press(move || {
                            slide_dir.set(SlideDirection::Right);
                            slide_trigger.update(|n| *n = n.wrapping_add(1));
                        })),
                )
                .child(
                    wp::slide_in_animation_group()
                        .trigger(move || slide_trigger.get())
                        .direction(move || slide_dir.get())
                        .delay_ms(45.0)
                        .distance(36.0)
                        .child(
                            view()
                                .w_full()
                                .gap(px(tokens::SPACE_2))
                                .child(wp::list_item().title("1. Mail Sync").subtitle("0ms base delay").icon(IconName::Mail))
                                .child(wp::list_item().title("2. People Live").subtitle("45ms stagger").icon(IconName::People))
                                .child(wp::list_item().title("3. Store Updates").subtitle("90ms stagger").icon(IconName::Download)),
                        ),
                ),
        ))
        .into_element()
}

/// R2 Global HUD launchers + all 9 R3 full-screen System Contract Pickers.
pub fn hud_and_contract_pickers_sections(hud: HudLaunchers) -> AnyElement {
    let file_open_open = signal(false);
    let file_save_open = signal(false);
    let folder_open = signal(false);
    let share_open = signal(false);
    let open_with_open = signal(false);
    let photo_open = signal(false);
    let contact_open = signal(false);
    let phone_num_open = signal(false);
    let ringtone_open = signal(false);
    let last_picker_result = signal(SharedString::from("none"));

    let open_vol = hud.open_volume.clone();
    let open_oobe = hud.open_oobe.clone();
    let open_pwr = hud.open_power.clone();
    let open_cortana = hud.open_cortana.clone();
    let open_inc = hud.open_incoming_call.clone();
    let open_call = hud.open_phone_call.clone();
    let hud_res = hud.last_hud_result;

    view()
        .w_full()
        .gap(px(tokens::SPACE_6))
        .child(section(
            "Global HUD Overlays (R2)",
            "Interactive launchers for VolumeOverlay (UVC 0-30), OobeWizard, PowerOffCurtain, CortanaOverlay, IncomingCallBanner, and PhoneCallScreen.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_3))
                .child(
                    row()
                        .child(wp::button("VolumeOverlay").primary().on_press(move || open_vol()))
                        .child(wp::button("OobeWizard").on_press(move || open_oobe()))
                        .child(wp::button("PowerOffCurtain").danger().on_press(move || open_pwr()))
                        .child(wp::button("CortanaOverlay").on_press(move || open_cortana()))
                        .child(wp::button("IncomingCallBanner").on_press(move || open_inc()))
                        .child(wp::button("PhoneCallScreen").on_press(move || open_call())),
                )
                .child(wp::caption(move || {
                    format!("Last HUD result: {}", hud_res.get())
                })),
        ))
        .child(section(
            "System Contract Pickers (R3 · All 9 Pickers)",
            "Full-screen WP8.1 Turnstile contract pickers with ApplicationBar confirm/cancel.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_3))
                .child(
                    row()
                        .child(wp::button("FileOpenPicker").on_press(move || file_open_open.set(true)))
                        .child(wp::button("FileSavePicker").on_press(move || file_save_open.set(true)))
                        .child(wp::button("FolderPicker").on_press(move || folder_open.set(true)))
                        .child(wp::button("SharePicker").on_press(move || share_open.set(true)))
                        .child(wp::button("OpenWithPicker").on_press(move || open_with_open.set(true)))
                        .child(wp::button("PhotoChooser").on_press(move || photo_open.set(true)))
                        .child(wp::button("ContactPicker").on_press(move || contact_open.set(true)))
                        .child(wp::button("PhoneNumberChooser").on_press(move || phone_num_open.set(true)))
                        .child(wp::button("RingtoneChooser").on_press(move || ringtone_open.set(true))),
                )
                .child(wp::caption(move || {
                    format!("Last picker result: {}", last_picker_result.get())
                }))
                .child(
                    wp::file_open_picker()
                        .open(move || Some(file_open_open.get()))
                        .on_open_change(move |o: &bool| file_open_open.set(*o))
                        .on_pick(move |files: &Vec<wp::PickerFileEntry>| {
                            let names: Vec<&str> = files.iter().map(|f| f.name.as_ref()).collect();
                            last_picker_result.set(format!("FileOpen: {}", names.join(", ")).into());
                        })
                        .on_cancel(move || last_picker_result.set("FileOpen cancelled".into())),
                )
                .child(
                    wp::file_save_picker()
                        .open(move || Some(file_save_open.get()))
                        .on_open_change(move |o: &bool| file_save_open.set(*o))
                        .default_name(Some("GalleryReport.wdoc".into()))
                        .on_save(move |path: &SharedString| {
                            last_picker_result.set(format!("FileSave: {path}").into());
                        })
                        .on_cancel(move || last_picker_result.set("FileSave cancelled".into())),
                )
                .child(
                    wp::folder_picker()
                        .open(move || Some(folder_open.get()))
                        .on_open_change(move |o: &bool| folder_open.set(*o))
                        .on_pick(move |path: &SharedString| {
                            last_picker_result.set(format!("Folder: {path}").into());
                        })
                        .on_cancel(move || last_picker_result.set("Folder cancelled".into())),
                )
                .child({
                    let mut share_payload = SharePayload::default();
                    share_payload.title = "Lumia 1020 PureView Shot".into();
                    share_payload.text = Some("Captured with nsh-wpui CameraViewfinder".into());
                    share_payload.url = Some("https://windowsphone.example/lumia".into());
                    share_payload.mime = Some("image/jpeg".into());
                    wp::share_picker()
                        .open(move || Some(share_open.get()))
                        .on_open_change(move |o: &bool| share_open.set(*o))
                        .payload(share_payload)
                        .on_share_app(move |app_id: &SharedString| {
                            last_picker_result.set(format!("Shared via {app_id}").into());
                        })
                        .on_copy_text(move || last_picker_result.set("Share: Copied text".into()))
                        .on_save_to_device(move || {
                            last_picker_result.set("Share: Saved to device".into());
                        })
                        .on_cancel(move || last_picker_result.set("Share cancelled".into()))
                })
                .child(
                    wp::open_with_picker()
                        .open(move || Some(open_with_open.get()))
                        .on_open_change(move |o: &bool| open_with_open.set(*o))
                        .file_path("/Documents/Quarterly Review.wdoc")
                        .mime(Some("application/vnd.wp.word".into()))
                        .on_select_app(move |app_id: &SharedString| {
                            last_picker_result.set(format!("OpenWith: {app_id}").into());
                        })
                        .on_search_store(move || {
                            last_picker_result.set("OpenWith: Search Store".into());
                        })
                        .on_cancel(move || last_picker_result.set("OpenWith cancelled".into())),
                )
                .child(
                    wp::photo_chooser()
                        .open(move || Some(photo_open.get()))
                        .on_open_change(move |o: &bool| photo_open.set(*o))
                        .multiple(true)
                        .on_pick(move |photos: &Vec<wp::PickerPhotoItem>| {
                            let names: Vec<&str> = photos.iter().map(|p| p.title.as_ref()).collect();
                            last_picker_result.set(format!("Photos: {}", names.join(", ")).into());
                        })
                        .on_open_camera(move || last_picker_result.set("PhotoChooser: Camera".into()))
                        .on_cancel(move || last_picker_result.set("PhotoChooser cancelled".into())),
                )
                .child(
                    wp::contact_picker()
                        .open(move || Some(contact_open.get()))
                        .on_open_change(move |o: &bool| contact_open.set(*o))
                        .on_pick(move |contacts: &Vec<wp::PickerContactItem>| {
                            let names: Vec<&str> = contacts.iter().map(|c| c.name.as_ref()).collect();
                            last_picker_result.set(format!("Contact: {}", names.join(", ")).into());
                        })
                        .on_cancel(move || last_picker_result.set("ContactPicker cancelled".into())),
                )
                .child(
                    wp::phone_number_chooser()
                        .open(move || Some(phone_num_open.get()))
                        .on_open_change(move |o: &bool| phone_num_open.set(*o))
                        .on_pick(move |choice: &PickerPhoneChoice| {
                            last_picker_result
                                .set(format!("Number: {} ({})", choice.name, choice.phone).into());
                        })
                        .on_cancel(move || {
                            last_picker_result.set("PhoneNumberChooser cancelled".into());
                        }),
                )
                .child(
                    wp::ringtone_chooser()
                        .open(move || Some(ringtone_open.get()))
                        .on_open_change(move |o: &bool| ringtone_open.set(*o))
                        .on_pick(move |id: &SharedString| {
                            last_picker_result.set(format!("Ringtone: {id}").into());
                        })
                        .on_cancel(move || last_picker_result.set("RingtoneChooser cancelled".into())),
                ),
        ))
        .into_element()
}
