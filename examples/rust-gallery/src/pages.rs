//! Expanded Rust Gallery pages covering all 53 control families in `CONTROLS.md`.

use nsh_core::{geometry::Axis, prelude::*};
use nsh_wpui::{
    self as wp, AppListItem, BadgeVariant, ButtonVariant, ChartPoint, CommandOption, DataRow,
    DatePickerValue, DateTime, Direction, ErrorBarTone, IconName, MenuItemVariant, MessageAlign,
    PickedDate, SelectItem, SeriesData, SheetFlyoutSize, SheetSide, SliderValue, StartScreenView,
    StartTileItem, StartTileSize, TableColumn, TabsVariant, ThemeMode, TileMode, TileSize,
    TimeOfDay, TreeItem, WpAccent, WpTransition, WpWallpaperPreset,
    chrono::{NaiveDate, NaiveTime},
    tokens,
};

use crate::pages_r1_r4::{
    HudLaunchers, hud_and_contract_pickers_sections, icons_browser_section,
    soft_input_and_feedback_section, status_bar_and_slide_in_sections,
};

fn row() -> View {
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(tokens::SPACE_3))
}

fn section(label: &'static str, description: &'static str, content: impl IntoElement) -> AnyElement {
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

/// 1. Whole-System OS Launch, StartScreen (4/6-col, Live Folders, Parallax), Live Tiles, NavigationFrame, Panorama, ThemeScope.
pub fn start_and_tiles_page(
    on_launch_os: impl Fn() + Clone + 'static,
    on_toggle_grid: impl Fn() + Clone + 'static,
    grid_active: impl Fn() -> bool + Copy + 'static,
) -> AnyElement {
    let flipped = signal(false);
    let start_view = signal(StartScreenView::Start);
    let more_tiles = signal(true);
    let parallax_bg = signal(true);
    let pano_active = signal(0_u32);
    let nav_transition = signal(WpTransition::Turnstile);
    let last_launch = signal(SharedString::from("none"));

    let tiles = signal(vec![
        StartTileItem::new("people", "People")
            .size(StartTileSize::Wide)
            .icon(IconName::People)
            .count(14)
            .subtitle("Alex · Mina · David")
            .back("Recent", "3 contacts online"),
        StartTileItem::new("mail", "Outlook Mail")
            .size(StartTileSize::Medium)
            .icon(IconName::Mail)
            .count(3),
        StartTileItem::new("phone", "Phone")
            .size(StartTileSize::Small)
            .icon(IconName::Phone)
            .count(1),
        StartTileItem::new("social-folder", "Social")
            .size(StartTileSize::Medium)
            .accent(WpAccent::Emerald)
            .children(vec![
                StartTileItem::new("messages", "Messaging")
                    .size(StartTileSize::Medium)
                    .icon(IconName::Message)
                    .count(2),
                StartTileItem::new("photos", "Photos")
                    .size(StartTileSize::Medium)
                    .icon(IconName::Image),
            ]),
        StartTileItem::new("weather", "Weather")
            .size(StartTileSize::Large)
            .icon(IconName::Sun)
            .count(22)
            .subtitle("Seattle · Clear · High 24C")
            .accent(WpAccent::Cobalt),
    ]);

    let apps = vec![
        AppListItem::new("alarms", "Alarms").icon(IconName::Clock),
        AppListItem::new("cortana", "Cortana").icon(IconName::Mic).is_new(true),
        AppListItem::new("mail", "Outlook Mail").icon(IconName::Mail).pinned(true),
        AppListItem::new("messages", "Messaging").icon(IconName::Message).pinned(true),
        AppListItem::new("people", "People").icon(IconName::People).pinned(true),
        AppListItem::new("settings", "Settings").icon(IconName::Settings),
    ];

    view()
        .w_full()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(section(
            "Windows Phone 8.1 OS & Metro Grid",
            "Mount the full 21-app WpOsShell with hardware strip, or overlay the 25x25+12 MetroGridHelper across the gallery.",
            row()
                .child(
                    wp::button("launch wp 8.1 os")
                        .primary()
                        .on_press(move || on_launch_os()),
                )
                .child(
                    wp::button(move || {
                        if grid_active() {
                            SharedString::from("metro grid: on")
                        } else {
                            SharedString::from("metro grid: off")
                        }
                    })
                    .on_press(move || on_toggle_grid()),
                ),
        ))
        .child(section(
            "StartScreen & AppList",
            "WP8.1 Start Screen with 4/6-col density, Large tiles, Live Folders, parallax wallpaper, and A-Z AppList.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_3))
                .child(
                    row()
                        .child(wp::button("start grid").primary().on_press(move || {
                            start_view.set(StartScreenView::Start);
                        }))
                        .child(wp::button("all apps").on_press(move || {
                            start_view.set(StartScreenView::AppList);
                        }))
                        .child(
                            wp::button(move || {
                                if more_tiles.get() {
                                    SharedString::from("6-col tiles")
                                } else {
                                    SharedString::from("4-col tiles")
                                }
                            })
                            .small()
                            .on_press(move || more_tiles.update(|v| *v = !*v)),
                        )
                        .child(
                            wp::button(move || {
                                if parallax_bg.get() {
                                    SharedString::from("parallax: on")
                                } else {
                                    SharedString::from("parallax: off")
                                }
                            })
                            .small()
                            .on_press(move || parallax_bg.update(|v| *v = !*v)),
                        )
                        .child(wp::caption(move || format!("Launched: {}", last_launch.get()))),
                )
                .child(
                    view()
                        .h(px(360.0))
                        .w_full()
                        .overflow_hidden()
                        .child(
                            wp::start_screen()
                                .view(move || Some(start_view.get()))
                                .on_view_change(move |v: &StartScreenView| start_view.set(*v))
                                .more_tiles(move || more_tiles.get())
                                .transparent_tiles(move || parallax_bg.get())
                                .wallpaper_preset(move || {
                                    if parallax_bg.get() {
                                        Some(WpWallpaperPreset::LumiaPrism)
                                    } else {
                                        None
                                    }
                                })
                                .tiles(move || tiles.get())
                                .apps(apps.clone())
                                .on_launch(move |id: &SharedString| {
                                    last_launch.set(id.clone());
                                    wp::toast(format!("Launched {id}"));
                                }),
                        ),
                )
                .child(
                    view()
                        .h(px(200.0))
                        .w_full()
                        .overflow_hidden()
                        .border_1()
                        .border_color(move || tokens::border())
                        .child(wp::app_list().apps(apps).on_launch(|id: &SharedString| {
                            wp::toast(format!("AppList launch: {id}"));
                        })),
                ),
        ))
        .child(section(
            "Live Tiles & TileGrid",
            "Small 1x1, Medium 2x2, and Wide 4x2 Windows Phone Live Tiles with Flip/Peek/Cycle/Iconic modes.",
            view()
                .gap(px(tokens::SPACE_3))
                .child(
                    wp::button(move || {
                        if flipped.get() {
                            SharedString::from("show front face")
                        } else {
                            SharedString::from("flip live tile")
                        }
                    })
                    .on_press(move || flipped.update(|v| *v = !*v)),
                )
                .child(
                    wp::tile_grid()
                        .columns(4)
                        .child(
                            wp::live_tile()
                                .title("People")
                                .size(TileSize::Medium)
                                .mode(TileMode::Flip)
                                .icon(IconName::People)
                                .count(14)
                                .flipped(move || Some(flipped.get()))
                                .back_title("Recent")
                                .back_content("3 contacts online")
                                .accent(WpAccent::Cobalt)
                                .on_press(|| {
                                    wp::toast("People Hub");
                                }),
                        )
                        .child(
                            wp::live_tile()
                                .title("Weather")
                                .size(TileSize::Wide)
                                .mode(TileMode::Peek)
                                .icon(IconName::Sun)
                                .count(22)
                                .subtitle("Seattle · Clear")
                                .back_title("Forecast")
                                .back_content("High 24C · Low 14C")
                                .accent(WpAccent::Cyan)
                                .auto_cycle(true),
                        )
                        .child(
                            wp::live_tile()
                                .title("Mail")
                                .size(TileSize::Small)
                                .mode(TileMode::Iconic)
                                .icon(IconName::Mail)
                                .count(3)
                                .accent(WpAccent::Emerald),
                        ),
                ),
        ))
        .child(section(
            "NavigationFrame Backstack",
            "Push/pop route router with Turnstile, Continuum, Swivel, and Slide choreography.",
            view()
                .gap(px(tokens::SPACE_3))
                .child(
                    row()
                        .child(wp::button("turnstile").small().on_press(move || {
                            nav_transition.set(WpTransition::Turnstile);
                        }))
                        .child(wp::button("continuum").small().on_press(move || {
                            nav_transition.set(WpTransition::Continuum);
                        }))
                        .child(wp::button("swivel").small().on_press(move || {
                            nav_transition.set(WpTransition::Swivel);
                        }))
                        .child(wp::button("slide").small().on_press(move || {
                            nav_transition.set(WpTransition::Slide);
                        })),
                )
                .child(
                    view()
                        .h(px(160.0))
                        .border_1()
                        .border_color(move || tokens::border())
                        .p(px(tokens::SPACE_4))
                        .child(
                            wp::navigation_frame()
                                .default_route("hub")
                                .transition(move || nav_transition.get())
                                .child(dynamic(|| {
                                    let nav = wp::use_wp_nav();
                                    let cur = nav
                                        .as_ref()
                                        .map(|n| n.current())
                                        .unwrap_or_else(|| "hub".into());
                                    let nav_push = nav.clone();
                                    let nav_pop = nav.clone();
                                    view()
                                        .gap(px(tokens::SPACE_3))
                                        .child(wp::title(move || format!("route: {cur}")))
                                        .child(
                                            row()
                                                .child(wp::button("push details").primary().on_press(
                                                    move || {
                                                        if let Some(n) = &nav_push {
                                                            n.push("details");
                                                        }
                                                    },
                                                ))
                                                .child(wp::button("pop back").on_press(move || {
                                                    if let Some(n) = &nav_pop {
                                                        n.pop();
                                                    }
                                                })),
                                        )
                                        .into_element()
                                })),
                        ),
                ),
        ))
        .child(section(
            "Panorama Hub (3-Layer Parallax Wrap) & ThemeScope",
            "Oversized 72pt Light Panorama with 3-layer differential parallax (backdrop 0.18x, title 0.42x, sections 1.0x) and Light + Emerald ThemeScope.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_4))
                .child(
                    row()
                        .child(wp::button("prev section").small().on_press(move || {
                            pano_active.update(|i| *i = (*i + 2) % 3);
                        }))
                        .child(wp::button("next section").small().on_press(move || {
                            pano_active.update(|i| *i = (*i + 1) % 3);
                        }))
                        .child(wp::caption(move || {
                            format!("Section {}/3", pano_active.get() + 1)
                        })),
                )
                .child(
                    view()
                        .h(px(220.0))
                        .w_full()
                        .border_1()
                        .border_color(move || tokens::border())
                        .child(
                            wp::panorama()
                                .title("people")
                                .active(move || Some(pano_active.get()))
                                .on_change(move |idx: &u32| pano_active.set(*idx))
                                .backdrop(
                                    view()
                                        .size_full()
                                        .bg(move || tokens::accent().opacity(0.24))
                                        .border_b(px(2.0))
                                        .border_color(move || tokens::accent()),
                                )
                                .child(
                                    wp::panorama_section()
                                        .header("recent")
                                        .child(wp::body("Alex Mercer — Seattle, WA"))
                                        .child(wp::caption("Online · Lumia 1020")),
                                )
                                .child(
                                    wp::panorama_section()
                                        .header("favorites")
                                        .child(wp::body("Mina Sato — Design Lead"))
                                        .child(wp::caption("Available · Redmond")),
                                )
                                .child(
                                    wp::panorama_section()
                                        .header("rooms")
                                        .child(wp::body("Design · Platform · Mobile")),
                                ),
                        ),
                )
                .child(
                    wp::theme_scope()
                        .mode(Some(ThemeMode::Light))
                        .accent(Some(WpAccent::Emerald))
                        .child(
                            view()
                                .p(px(tokens::SPACE_4))
                                .gap(px(tokens::SPACE_2))
                                .border_2()
                                .border_color(move || tokens::control_border())
                                .child(wp::title("scoped light emerald"))
                                .child(
                                    row()
                                        .child(wp::button("scoped primary").primary())
                                        .child(wp::badge("emerald").variant(BadgeVariant::Accent)),
                                ),
                        ),
                ),
        ))
        .into_element()
}

/// 2. Actions, Display, Typography, and Feedback controls.
pub fn actions_and_display_page() -> AnyElement {
    let presses = signal(0_u32);
    let bold = signal(false);
    let marks = signal(vec![SharedString::from("bold")]);
    let chip_selected = signal(true);
    let err_open = signal(true);

    view()
        .w_full()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(section(
            "Buttons, IconButton, ButtonGroup, Link, Toggle & ToggleGroup",
            "Reverse-video Metro actions, joined button strips, hyperlinks, and toggles.",
            view()
                .gap(px(tokens::SPACE_3))
                .child(
                    row()
                        .child(wp::button("default").on_press(move || presses.update(|n| *n += 1)))
                        .child(wp::button("primary").primary().on_press(move || presses.update(|n| *n += 1)))
                        .child(wp::button("secondary").secondary())
                        .child(wp::button("ghost").ghost())
                        .child(wp::button("danger").danger())
                        .child(wp::icon_button(IconName::Add, "Add"))
                        .child(wp::icon_button(IconName::Check, "Accept").primary()),
                )
                .child(
                    row()
                        .child(
                            wp::button_group()
                                .child(wp::button("tile"))
                                .child(wp::button_group_separator())
                                .child(wp::button("list"))
                                .child(wp::button_group_text("mode")),
                        )
                        .child(
                            wp::toggle("star")
                                .icon(IconName::Star)
                                .pressed(move || Some(bold.get()))
                                .on_change(move |p: &bool| bold.set(*p)),
                        )
                        .child(
                            wp::toggle_group()
                                .value(move || Some(marks.get()))
                                .on_change(move |v: &Vec<SharedString>| marks.set(v.clone()))
                                .child(wp::toggle_group_item("bold", "B"))
                                .child(wp::toggle_group_item("italic", "I")),
                        )
                        .child(wp::hyperlink_button("wp guidelines", "https://learn.microsoft.com")),
                )
                .child(wp::caption(move || format!("Activations: {}", presses.get()))),
        ))
        .child(section(
            "Type Ramp, Icon, Badge, FilterChip, Kbd, Avatar, Card, Empty & Feedback",
            "46pt..12pt Type Ramp, Markdown, Cards/Panels, Progress/Ring, Skeleton/Shimmer, Alert & ErrorBar.",
            view()
                .gap(px(tokens::SPACE_3))
                .child(wp::heading("heading 46pt"))
                .child(wp::subheader("subheader 34pt"))
                .child(wp::title("title 24pt"))
                .child(wp::subtitle("subtitle 20pt"))
                .child(wp::body("body 15pt Metro copy"))
                .child(wp::caption("CAPTION 12PT"))
                .child(wp::code("WpTheme::apply()"))
                .child(wp::markdown("**Metro** *typography* with `0px` geometry."))
                .child(
                    row()
                        .child(wp::wp_icon(IconName::Home))
                        .child(wp::wp_icon(IconName::Mail))
                        .child(wp::wp_icon(IconName::Settings))
                        .child(wp::badge("live").variant(BadgeVariant::Accent))
                        .child(
                            wp::filter_chip("unread")
                                .selected(move || Some(chip_selected.get()))
                                .on_change(move |s: &bool| chip_selected.set(*s)),
                        )
                        .child(wp::kbd_group().child(wp::kbd("Win")).child(wp::kbd("Space")))
                        .child(wp::shortcut("Ctrl+K"))
                        .child(
                            wp::avatar("Alex Mercer")
                                .child(wp::avatar_badge(wp::AvatarBadgeStatus::Online)),
                        ),
                )
                .child(
                    row()
                        .child(
                            wp::card()
                                .accent_bar(true)
                                .child(wp::card_header().child(wp::card_title("people hub")))
                                .child(wp::card_content().child(wp::body("Borderless card"))),
                        )
                        .child(
                            wp::panel("metro panel")
                                .accent_bar(true)
                                .child(wp::surface().child(wp::body("Nested Surface"))),
                        )
                        .child(wp::image_card().caption("Seattle").subtitle("16:9").accent_bar(true)),
                )
                .child(wp::aspect_ratio(16.0 / 9.0).max_w(px(220.0)).child(wp::caption("16:9 ratio")))
                .child(wp::marquee(vec!["WINDOWS PHONE 8.1".into(), "OLED BLACK".into()]))
                .child(wp::separator())
                .child(wp::empty_state("no items").description("pull to refresh"))
                .child(wp::progress(64.0))
                .child(wp::performance_progress_bar().active(true))
                .child(row().child(wp::spinner().active(true)).child(wp::skeleton()).child(wp::shimmer()))
                .child(
                    wp::alert()
                        .child(wp::alert_title("Update ready"))
                        .child(wp::alert_description("Windows Phone 8.10.15148")),
                )
                .child(
                    wp::error_bar("Sync paused while offline")
                        .open(move || Some(err_open.get()))
                        .tone(ErrorBarTone::Error)
                        .on_open_change(move |o: &bool| err_open.set(*o)),
                ),
        ))
        .child(icons_browser_section())
        .into_element()
}

/// 3. Forms, Inputs, Choices, Pickers & Runtime Theme/Accent switching.
pub fn inputs_and_theme_page() -> AnyElement {
    let checked = signal(true);
    let wifi = signal(true);
    let ring = signal(SharedString::from("vibrate"));
    let vol = signal(SliderValue::Single(68.0));
    let stars = signal(4.0_f64);
    let username = signal(SharedString::from("cortana"));
    let password = signal(SharedString::from("lumia1020"));
    let port = signal(Some(8080_f64));
    let otp = signal(SharedString::from("1942"));
    let picker_val = signal(Some(SharedString::from("cyan")));
    let combo_val = signal(vec![SharedString::from("cyan")]);
    let date_val = signal(DatePickerValue::Controlled(DateTime::from(
        NaiveDate::from_ymd_opt(2026, 12, 16).unwrap(),
    )));
    let time_val = signal(TimeOfDay::from(NaiveTime::from_hms_opt(14, 30, 0).unwrap()));

    let items: Vec<SelectItem> = vec![
        SelectItem::new("cyan", "Cyan (WP8 Default)"),
        SelectItem::new("emerald", "Emerald"),
        SelectItem::new("cobalt", "Cobalt"),
        SelectItem::new("magenta", "Magenta"),
        SelectItem::new("amber", "Amber"),
        SelectItem::new("crimson", "Crimson"),
    ];

    view()
        .w_full()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(section(
            "Runtime Theme::dark / Theme::light & WpAccent",
            "Switch OLED Dark, Light, and 20 WP8 Accents dynamically with ColorPicker.",
            view()
                .gap(px(tokens::SPACE_3))
                .child(
                    row()
                        .child(
                            wp::button("dark oled")
                                .primary()
                                .on_press(|| wp::set_mode(ThemeMode::Dark)),
                        )
                        .child(
                            wp::button("light white")
                                .on_press(|| wp::set_mode(ThemeMode::Light)),
                        ),
                )
                .child(wp::color_picker().apply_theme(true).show_hex_input(true)),
        ))
        .child(section(
            "Choices: Checkbox, ToggleSwitch, RadioGroup, Slider & Rating",
            "30x30 Checkbox, 76x30 TapSlideToggle, circular Radio dots, Slider, and 5-star Rating.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_3))
                .child(
                    view()
                        .w_full()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::checkbox()
                                .label("Sync settings")
                                .checked(move || Some(checked.get()))
                                .on_change(move |c: &bool| checked.set(*c)),
                        )
                        .child(
                            wp::toggle_switch("Wi-Fi networking")
                                .checked(move || Some(wifi.get()))
                                .show_state_label(true)
                                .on_change(move |next: &bool| wifi.set(*next)),
                        ),
                )
                .child(
                    wp::radio_group()
                        .value(move || Some(ring.get()))
                        .on_change(move |v: &SharedString| ring.set(v.clone()))
                        .child(wp::radio().value("ring").label("Ring + Vibrate"))
                        .child(wp::radio().value("vibrate").label("Vibrate only")),
                )
                .child(
                    wp::slider()
                        .label("Media volume")
                        .value(move || Some(vol.get()))
                        .min(0.0)
                        .max(100.0)
                        .show_value(true)
                        .on_change(move |v: &SliderValue| vol.set(*v)),
                )
                .child(
                    wp::rating()
                        .value(move || Some(stars.get()))
                        .show_value(true)
                        .on_change(move |v: &f64| stars.set(*v)),
                ),
        ))
        .child(section(
            "Inputs, Field, Form, NumberInput, OtpInput & Pickers",
            "Input, Textarea, PasswordBox, InputGroup, NumberInput, OtpInput, Select/ListPicker, Combobox, Calendar, DatePicker & TimePicker.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_3))
                .child(
                    wp::form()
                        .child(
                            wp::field_set().child(
                                wp::field_group()
                                    .child(
                                        wp::field()
                                            .label("Account")
                                            .child(
                                                wp::input()
                                                    .value(move || Some(username.get()))
                                                    .on_change(move |v: &SharedString| username.set(v.clone())),
                                            ),
                                    )
                                    .child(
                                        wp::field().label("Passphrase").child(
                                            wp::password_box()
                                                .value(move || Some(password.get()))
                                                .on_change(move |v: &SharedString| password.set(v.clone())),
                                        ),
                                    )
                                    .child(
                                        wp::input_group()
                                            .child(wp::input_group_text().child(text("https://")))
                                            .child(wp::input_group_input().default_value("wp.dev")),
                                    )
                                    .child(wp::textarea().rows(2).default_value("Metro notes")),
                            ),
                        ),
                )
                .child(
                    row()
                        .child(
                            wp::number_input()
                                .value(move || port.get())
                                .min(1.0)
                                .max(65535.0)
                                .on_change(move |v: &Option<f64>| port.set(*v)),
                        )
                        .child(
                            wp::otp_input()
                                .length(4)
                                .value(move || Some(otp.get()))
                                .on_change(move |v: &SharedString| otp.set(v.clone())),
                        ),
                )
                .child(
                    wp::list_picker(items.clone())
                        .label("WP8 Accent ListPicker")
                        .value(move || picker_val.get())
                        .on_change(move |next: &Option<SharedString>| picker_val.set(next.clone())),
                )
                .child(
                    wp::native_select()
                        .options(items.clone())
                        .default_value("cyan"),
                )
                .child(
                    wp::combobox()
                        .items(items)
                        .multiple(true)
                        .value(move || Some(combo_val.get()))
                        .on_change(move |v: &Vec<SharedString>| combo_val.set(v.clone())),
                )
                .child(
                    row()
                        .child(
                            wp::date_picker()
                                .label("Release Date")
                                .value(move || date_val.get())
                                .on_change(move |next: &PickedDate| {
                                    date_val.set(DatePickerValue::Controlled(next.value));
                                }),
                        )
                        .child(
                            wp::time_picker()
                                .label("Alarm")
                                .value(move || Some(time_val.get()))
                                .on_change(move |next: &TimeOfDay| time_val.set(*next)),
                        ),
                )
                .child(wp::calendar()),
        ))
        .child(soft_input_and_feedback_section())
        .into_element()
}

/// 4. Navigation & Shell chrome: StatusBar, Page, Tabs, Sidebar, MasterDetails, Breadcrumb, Pagination, Stepper, Menubar, NavigationMenu.
pub fn navigation_and_shells_page() -> AnyElement {
    let tab = signal(SharedString::from("overview"));
    let side_val = signal(SharedString::from("general"));
    let page_num = signal(2_u32);
    let step = signal(2_u32);

    view()
        .w_full()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(section(
            "StatusBar, Page, PageHeader, TitleBar & SystemNavBar",
            "Top SystemTray, TitlePanel, desktop TitleBar, and hardware SystemNavBar.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_3))
                .child(wp::title_bar().title("Windows Phone Workspace").icon(IconName::Grid))
                .child(wp::status_bar().battery(92).charging(true))
                .child(
                    wp::page()
                        .app_title("WINDOWS PHONE")
                        .title("settings"),
                )
                .child(wp::system_nav_bar()),
        ))
        .child(status_bar_and_slide_in_sections())
        .child(section(
            "Tabs, Sidebar (SplitView) & MasterDetails",
            "Underline/Segmented Tabs, collapsible SplitView Sidebar, and responsive MasterDetails.",
            view()
                .gap(px(tokens::SPACE_4))
                .child(
                    wp::tabs()
                        .variant(TabsVariant::Segmented)
                        .value(move || Some(tab.get()))
                        .on_change(move |v: &SharedString| tab.set(v.clone()))
                        .child(wp::tab().value("overview").label("overview"))
                        .child(wp::tab().value("specs").label("specs")),
                )
                .child(
                    view()
                        .h(px(180.0))
                        .flex_row()
                        .border_1()
                        .border_color(move || tokens::border())
                        .child(
                            wp::sidebar()
                                .value(move || Some(side_val.get()))
                                .on_change(move |v: &SharedString| side_val.set(v.clone()))
                                .header(wp::sidebar_trigger())
                                .child(
                                    wp::sidebar_section()
                                        .title("system")
                                        .child(
                                            wp::sidebar_item()
                                                .value("general")
                                                .label("General")
                                                .icon(IconName::Settings),
                                        )
                                        .child(
                                            wp::sidebar_item()
                                                .value("wifi")
                                                .label("Wi-Fi")
                                                .icon(IconName::Wifi),
                                        ),
                                ),
                        )
                        .child(
                            view()
                                .flex_1()
                                .p(px(tokens::SPACE_4))
                                .child(wp::title(move || side_val.get())),
                        ),
                )
                .child(
                    view()
                        .h(px(150.0))
                        .border_1()
                        .border_color(move || tokens::border())
                        .child(
                            wp::master_details()
                                .default_detail_open(true)
                                .detail_title("Alex Mercer")
                                .master(wp::list_item().title("Alex Mercer").subtitle("Active"))
                                .detail(wp::body("MasterDetails split pane.")),
                        ),
                ),
        ))
        .child(section(
            "Breadcrumb, Pagination, Stepper, Menubar & NavigationMenu",
            "Sharp Metro breadcrumbs, paginator, 1-based step wizard, and top menus.",
            view()
                .gap(px(tokens::SPACE_3))
                .child(
                    wp::breadcrumb().child(
                        wp::breadcrumb_list()
                            .child(wp::breadcrumb_item().child(wp::breadcrumb_link().label("Start")))
                            .child(wp::breadcrumb_separator())
                            .child(wp::breadcrumb_item().child(wp::breadcrumb_page().label("Accent"))),
                    ),
                )
                .child(
                    wp::pagination()
                        .page(move || Some(page_num.get()))
                        .total_pages(5)
                        .on_change(move |p: &u32| page_num.set(*p))
                        .child(
                            wp::pagination_content()
                                .child(wp::pagination_item().child(wp::pagination_previous()))
                                .child(wp::pagination_item().child(wp::pagination_link().page(1)))
                                .child(wp::pagination_item().child(wp::pagination_link().page(2)))
                                .child(wp::pagination_item().child(wp::pagination_next())),
                        ),
                )
                .child(
                    wp::stepper()
                        .step(move || Some(step.get()))
                        .selectable(true)
                        .on_change(move |s: &u32| step.set(*s))
                        .child(wp::stepper_item().step(1).description("Sign in").child(wp::body("Account")))
                        .child(wp::stepper_item().step(2).description("Theme").child(wp::body("Accent")))
                        .child(wp::stepper_item().step(3).description("Sync").child(wp::body("OneDrive"))),
                )
                .child(
                    row()
                        .child(
                            wp::menubar().child(
                                wp::menubar_menu()
                                    .child(wp::menubar_trigger().child(text("File")))
                                    .child(
                                        wp::menubar_content()
                                            .child(wp::menubar_item().label("New Tile").icon(IconName::Add))
                                            .child(
                                                wp::menubar_item()
                                                    .label("Exit")
                                                    .variant(wp::MenubarItemVariant::Destructive),
                                            ),
                                    ),
                            ),
                        )
                        .child(
                            wp::navigation_menu().child(
                                wp::navigation_menu_list().child(
                                    wp::navigation_menu_item()
                                        .label("Controls")
                                        .child(wp::navigation_menu_trigger().child(text("Controls")))
                                        .child(
                                            wp::navigation_menu_content().child(
                                                wp::navigation_menu_link()
                                                    .active(true)
                                                    .child(wp::body("WpShell")),
                                            ),
                                        ),
                                ),
                            ),
                        ),
                ),
        ))
        .into_element()
}

/// 5. System Overlays & MessageBox, JumpList, DataTable, Tree, Accordion, Collapsible, Carousel, Resizable, Messaging & Charts.
pub fn data_and_messaging_page(
    on_open_ac: impl Fn() + Clone + 'static,
    on_open_ts: impl Fn() + Clone + 'static,
    on_lock: impl Fn() + Clone + 'static,
) -> AnyElement {
    let msg_open = signal(false);
    let last_msg = signal(SharedString::from("none"));
    let months = vec![
        ChartPoint::new("Jan", 186.0),
        ChartPoint::new("Feb", 305.0),
        ChartPoint::new("Mar", 237.0),
        ChartPoint::new("Apr", 148.0),
        ChartPoint::new("May", 264.0),
        ChartPoint::new("Jun", 312.0),
    ];
    let mobile = vec![SeriesData::new("Mobile", [92.0, 210.0, 145.0, 198.0, 174.0, 240.0])];

    let cols = vec![
        TableColumn::new("app", "App").sortable(),
        TableColumn::new("size", "MB").numeric(),
        TableColumn::new("status", "Status"),
    ];
    let rows = vec![
        DataRow::new("1").cell("app", "Outlook Mail").cell("size", 42).cell("status", "Pinned"),
        DataRow::new("2").cell("app", "People Hub").cell("size", 28).cell("status", "Pinned"),
    ];
    let tree_items = vec![
        TreeItem::new("root", "WindowsPhone")
            .icon(IconName::Folder)
            .children(vec![TreeItem::new("shell", "WpShell.rs").icon(IconName::File)]),
    ];

    view()
        .w_full()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(section(
            "System Overlays & MessageBox",
            "ActionCenter, TaskSwitcher, LockScreen, Toasts, and top-docked MessageBox.",
            view()
                .gap(px(tokens::SPACE_3))
                .child(
                    row()
                        .child(wp::button("action center").on_press(move || on_open_ac()))
                        .child(wp::button("task switcher").on_press(move || on_open_ts()))
                        .child(wp::button("lock screen").on_press(move || on_lock()))
                        .child(wp::button("open messagebox").danger().on_press(move || msg_open.set(true)))
                        .child(wp::button("show toast").primary().on_press(|| {
                            wp::toast("Saved to Windows Phone");
                        })),
                )
                .child(wp::caption(move || format!("MessageBox result: {}", last_msg.get())))
                .child(
                    wp::message_box()
                        .open(move || Some(msg_open.get()))
                        .on_open_change(move |open: &bool| msg_open.set(*open))
                        .child(
                            wp::alert_dialog_content()
                                .child(
                                    wp::alert_dialog_header()
                                        .child(wp::alert_dialog_title().text("Delete backup?"))
                                        .child(
                                            wp::alert_dialog_description()
                                                .text("This removes the local device snapshot."),
                                        ),
                                )
                                .child(
                                    wp::alert_dialog_footer()
                                        .child(
                                            wp::alert_dialog_cancel()
                                                .label("cancel")
                                                .on_press(move || last_msg.set("cancelled".into())),
                                        )
                                        .child(
                                            wp::alert_dialog_action()
                                                .label("delete")
                                                .variant(ButtonVariant::Danger)
                                                .on_press(move || last_msg.set("deleted".into())),
                                        ),
                                ),
                        ),
                ),
        ))
        .child(section(
            "JumpList, Item*, DescriptionList, Table, DataTable & Tree",
            "LongListSelector A-Z JumpList, structured Items, DataTable, and Tree.",
            view()
                .gap(px(tokens::SPACE_3))
                .child(
                    view()
                        .h(px(190.0))
                        .w_full()
                        .overflow_hidden()
                        .border_1()
                        .border_color(move || tokens::border())
                        .child(
                            wp::jump_list()
                                .on_jump(|key: &SharedString| {
                                    wp::toast(format!("Jumped to {key}"));
                                })
                                .child(
                                    wp::jump_list_group()
                                        .letter("a")
                                        .title("A")
                                        .child(wp::list_item().title("Alarms & Clock").subtitle("07:00 daily")),
                                )
                                .child(
                                    wp::jump_list_group()
                                        .letter("m")
                                        .title("M")
                                        .child(wp::list_item().title("Messaging").subtitle("2 unread")),
                                ),
                        ),
                )
                .child(
                    wp::item_group().child(
                        wp::item()
                            .child(
                                wp::item_content()
                                    .child(wp::item_title().title("Backup & Sync"))
                                    .child(wp::item_description().description("Synced 4m ago")),
                            )
                            .child(wp::item_actions().child(wp::button("sync").small())),
                    ),
                )
                .child(
                    wp::description_list().child(
                        wp::description_item()
                            .child(wp::description_term().child(text("OS Build")))
                            .child(wp::description_details().child(text("8.10.15148"))),
                    ),
                )
                .child(wp::data_table().columns(cols).rows(rows))
                .child(wp::tree().items(tree_items).default_expanded(vec!["root".into()])),
        ))
        .child(section(
            "Accordion, Collapsible, Carousel (FlipView), Resizable & ScrollArea",
            "Metro expanders, FlipView carousel, resizable split pane, and scroll area.",
            view()
                .gap(px(tokens::SPACE_3))
                .child(
                    wp::accordion().default_value(vec!["a1".into()]).child(
                        wp::accordion_item()
                            .value("a1")
                            .child(wp::accordion_trigger().child(wp::body("Why 0px radius?")))
                            .child(wp::accordion_panel().child(wp::body("Pure Metro content-first chrome."))),
                    ),
                )
                .child(
                    wp::collapsible()
                        .child(wp::collapsible_trigger().label("Toggle details"))
                        .child(wp::collapsible_content().child(wp::body("Logarithmic ease-out."))),
                )
                .child(
                    wp::carousel()
                        .w_full()
                        .child(
                            wp::carousel_content()
                                .child(wp::carousel_item().child(wp::panel("FlipView 1")))
                                .child(wp::carousel_item().child(wp::panel("FlipView 2"))),
                        )
                        .child(row().child(wp::carousel_previous()).child(wp::carousel_next())),
                )
                .child(
                    view().h(px(100.0)).border_1().border_color(move || tokens::border()).child(
                        wp::resizable_panel_group()
                            .layout(Axis::Horizontal)
                            .child(wp::resizable_panel().size(40.0).child(wp::body("Left")))
                            .child(
                                wp::resizable_panel()
                                    .size(60.0)
                                    .child(wp::scroll_area().child(wp::body("Right ScrollArea"))),
                            ),
                    ),
                ),
        ))
        .child(section(
            "WP8 Messaging (Message*, Bubble*, Attachment*, Marker*, DirectionProvider)",
            "Sharp corner-tailed accent/chrome speech bubbles, timeline markers, and attachments.",
            wp::direction_provider().direction(Direction::Ltr).child(
                view()
                    .gap(px(tokens::SPACE_2))
                    .child(
                        wp::marker()
                            .child(wp::marker_icon().icon(IconName::Clock))
                            .child(wp::marker_content().child(wp::caption("TODAY · 10:15"))),
                    )
                    .child(
                        wp::message_group().child(
                            wp::message()
                                .align(MessageAlign::Start)
                                .child(wp::message_avatar().child(wp::badge("MS").variant(BadgeVariant::Accent)))
                                .child(
                                    wp::message_content()
                                        .child(wp::message_header().text("Mina Sato"))
                                        .child(
                                            wp::bubble()
                                                .align(wp::BubbleAlign::Start)
                                                .variant(wp::BubbleVariant::Secondary)
                                                .child(wp::bubble_content().text("Shipping WP8.1 shell today?")),
                                        ),
                                ),
                        ),
                    )
                    .child(
                        wp::message().align(MessageAlign::End).child(
                            wp::message_content()
                                .child(
                                    wp::bubble()
                                        .align(wp::BubbleAlign::End)
                                        .child(wp::bubble_content().text("Yes, all 53 families live.")),
                                )
                                .child(
                                    wp::attachment()
                                        .child(wp::attachment_media().icon(IconName::File))
                                        .child(
                                            wp::attachment_content()
                                                .child(wp::attachment_title().text("wpui-spec.md"))
                                                .child(wp::attachment_description().text("48 KB")),
                                        ),
                                ),
                        ),
                    ),
            ),
        ))
        .child(section(
            "Metro Charts (LineChart, AreaChart, BarChart, PieChart)",
            "Accent-first 5-color series charts powered by nsh-base/plot.",
            view()
                .w_full()
                .gap(px(tokens::SPACE_4))
                .child(wp::line_chart().data(months.clone()).name("Desktop").series(mobile.clone()).height(140.0))
                .child(wp::area_chart().data(months.clone()).name("Desktop").height(130.0))
                .child(wp::bar_chart().data(months).name("Desktop").series(mobile).stacked(true).height(130.0))
                .child(
                    wp::pie_chart()
                        .data(vec![
                            ChartPoint::new("WP8.1", 42.0),
                            ChartPoint::new("Desktop", 31.0),
                            ChartPoint::new("Tablet", 17.0),
                            ChartPoint::new("Other", 10.0),
                        ])
                        .donut(0.55)
                        .size(140.0),
                ),
        ))
        .into_element()
}

/// 6. Overlays, Menus, Command, SelectionBar, Global HUD Overlays & 9 Contract Pickers.
pub fn overlays_and_menus_page(
    on_open_ac: impl Fn() + Clone + 'static,
    on_open_ts: impl Fn() + Clone + 'static,
    on_lock: impl Fn() + Clone + 'static,
    hud: HudLaunchers,
) -> AnyElement {
    let msg_open = signal(false);
    let dlg_open = signal(false);
    let sheet_open = signal(false);
    let drawer_open = signal(false);
    let sel_count = signal(3_u32);
    let last_msg = signal(SharedString::from("none"));

    let cmds = vec![
        CommandOption::new("theme", "Switch Dark / Light").icon(IconName::Moon).shortcut("Ctrl+T"),
        CommandOption::new("lock", "Lock Screen").icon(IconName::Lock).shortcut("Ctrl+L"),
    ];

    view()
        .w_full()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(section(
            "System Overlays, MessageBox, Dialog, Sheet (SettingsFlyout) & Drawer",
            "ActionCenter, TaskSwitcher, LockScreen, top-docked MessageBox/Dialog, and SettingsFlyout.",
            view()
                .gap(px(tokens::SPACE_3))
                .child(
                    row()
                        .child(wp::button("action center").on_press(move || on_open_ac()))
                        .child(wp::button("task switcher").on_press(move || on_open_ts()))
                        .child(wp::button("lock screen").on_press(move || on_lock()))
                        .child(wp::button("messagebox").danger().on_press(move || msg_open.set(true)))
                        .child(wp::button("dialog").on_press(move || dlg_open.set(true)))
                        .child(wp::button("settings flyout").on_press(move || sheet_open.set(true)))
                        .child(wp::button("drawer").on_press(move || drawer_open.set(true)))
                        .child(wp::button("toast").primary().on_press(|| {
                            wp::toast("Saved to Windows Phone");
                        })),
                )
                .child(wp::caption(move || format!("Last overlay result: {}", last_msg.get())))
                .child(
                    wp::message_box()
                        .open(move || Some(msg_open.get()))
                        .on_open_change(move |open: &bool| msg_open.set(*open))
                        .child(
                            wp::alert_dialog_content()
                                .child(
                                    wp::alert_dialog_header()
                                        .child(wp::alert_dialog_title().text("Delete backup?"))
                                        .child(wp::alert_dialog_description().text("Removes local device snapshot.")),
                                )
                                .child(
                                    wp::alert_dialog_footer()
                                        .child(wp::alert_dialog_cancel().label("cancel").on_press(move || {
                                            last_msg.set("cancelled".into());
                                        }))
                                        .child(
                                            wp::alert_dialog_action()
                                                .label("delete")
                                                .variant(ButtonVariant::Danger)
                                                .on_press(move || last_msg.set("deleted".into())),
                                        ),
                                ),
                        ),
                )
                .child(
                    wp::dialog()
                        .open(move || Some(dlg_open.get()))
                        .on_open_change(move |open: &bool| dlg_open.set(*open))
                        .child(
                            wp::dialog_content()
                                .child(wp::dialog_header().child(wp::dialog_title().text("Rename Start Group")))
                                .child(wp::dialog_footer().child(wp::dialog_close().child(wp::button("done").primary()))),
                        ),
                )
                .child(
                    wp::settings_flyout()
                        .open(move || Some(sheet_open.get()))
                        .on_open_change(move |open: &bool| sheet_open.set(*open))
                        .child(
                            wp::sheet_content()
                                .side(SheetSide::Right)
                                .flyout_size(SheetFlyoutSize::Narrow)
                                .child(wp::sheet_header().child(wp::sheet_title().text("quick settings")))
                                .child(wp::sheet_footer().child(wp::sheet_close().child(wp::button("close").primary()))),
                        ),
                )
                .child(
                    wp::drawer()
                        .open(move || Some(drawer_open.get()))
                        .on_open_change(move |open: &bool| drawer_open.set(*open))
                        .child(
                            wp::drawer_content()
                                .child(wp::drawer_header().child(wp::drawer_title().text("Share via")))
                                .child(wp::drawer_footer().child(wp::drawer_close().child(wp::button("cancel")))),
                        ),
                ),
        ))
        .child(section(
            "Menus, Command, Popover, HoverCard, Tooltip & SelectionBar",
            "WP ContextMenu (0.94 dimmed scale), DropdownMenu, Menu, Command, Popover, HoverCard, Tooltip, and SelectionBar.",
            view()
                .gap(px(tokens::SPACE_3))
                .child(
                    row()
                        .child(
                            wp::context_menu()
                                .trigger(wp::button("context menu"))
                                .menu(
                                    wp::context_menu_content()
                                        .child(wp::context_menu_label().label("Tile"))
                                        .child(wp::context_menu_item().label("Pin to Start").icon(IconName::Pin))
                                        .child(wp::context_menu_separator())
                                        .child(
                                            wp::context_menu_item()
                                                .label("Unpin")
                                                .variant(MenuItemVariant::Destructive),
                                        ),
                                ),
                        )
                        .child(
                            wp::dropdown_menu()
                                .trigger(wp::button("dropdown menu"))
                                .child(
                                    wp::dropdown_menu_content()
                                        .child(wp::dropdown_menu_label().label("Actions"))
                                        .child(wp::dropdown_menu_item().label("Refresh").icon(IconName::Refresh)),
                                ),
                        )
                        .child(
                            wp::menu()
                                .trigger(wp::button("menu"))
                                .child(wp::menu_label().label("Quick"))
                                .child(wp::menu_item().label("Share").icon(IconName::Share)),
                        )
                        .child(wp::popover().trigger(wp::button("popover")).child(wp::body("Battery 88%")))
                        .child(wp::hover_card().trigger(wp::button("hover card").ghost()).child(wp::body("Lumia 1020")))
                        .child(
                            wp::tooltip()
                                .label("Pin tile to Start")
                                .shortcut("Ctrl+P")
                                .child(wp::button("tooltip").ghost()),
                        )
                        .child(wp::action_center_toggle().label("wi-fi").icon(IconName::Wifi).default_active(true)),
                )
                .child(wp::command().items(cmds).on_select(move |id: &SharedString| {
                    last_msg.set(format!("cmd:{id}").into());
                }))
                .child(
                    wp::selection_bar()
                        .open(move || Some(sel_count.get() > 0))
                        .count(move || sel_count.get())
                        .label("selected")
                        .on_clear(move || sel_count.set(0))
                        .child(wp::selection_bar_action().label("pin").icon(IconName::Pin)),
                ),
        ))
        .child(hud_and_contract_pickers_sections(hud))
        .into_element()
}
