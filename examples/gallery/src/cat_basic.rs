//! Categories 1–5 of the pure-Rust NSH-WPUI Gallery:
//! 1. Typography & Icons (type ramp, badges, avatars, 1,263 WindowsIcons search)
//! 2. Buttons & Actions (buttons, icon buttons, toggles, hyperlinks, menus)
//! 3. Inputs & Keyboards (inputs, password, PIN, WordFlow, dialer, haptics)
//! 4. Toggles & Pickers (switches, checkboxes, sliders, ListPicker, date & time)
//! 5. Tiles, Lists & Data (live/flip/cycle tiles, SemanticZoom, reorderable ListView)

use nsh_core::prelude::*;
use nsh_wpui::{
    self as wp, AvatarBadgeStatus, BadgeVariant, DatePickerValue, DateTime, IconName,
    ListViewItem, ListViewReorderEvent, ListViewSelectionMode, PickedDate, SelectItem, SliderValue,
    TileSize, TimeOfDay, WpAccent, WpHaptic, WpSound,
    chrono::{NaiveDate, NaiveTime},
    tokens,
};

/// Category 1: Typography, display primitives, and live 1,263 WindowsIcons search.
pub fn cat_typography_icons() -> AnyElement {
    let filter_unread = signal(true);
    let filter_pinned = signal(false);

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.type_ramp.title")))
                .description(move || Some(SharedString::from(t!("sec.type_ramp.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(wp::heading("heading 46pt"))
                        .child(wp::subheader("subheader 34pt"))
                        .child(wp::title("title 24pt"))
                        .child(wp::subtitle("subtitle 20pt"))
                        .child(wp::body(
                            "Body 15pt — authentic Metro content without chrome bloat.",
                        ))
                        .child(wp::caption("CAPTION 12PT · SUBTLE"))
                        .child(wp::code("nsh_wpui::init()")),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.badges.title")))
                .description(move || Some(SharedString::from(t!("sec.badges.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(wp::badge("live").variant(BadgeVariant::Accent))
                                .child(wp::badge("new"))
                                .child(wp::badge("offline"))
                                .child(
                                    wp::filter_chip("unread")
                                        .selected(move || Some(filter_unread.get()))
                                        .on_change(move |v: &bool| filter_unread.set(*v)),
                                )
                                .child(
                                    wp::filter_chip("pinned")
                                        .selected(move || Some(filter_pinned.get()))
                                        .on_change(move |v: &bool| filter_pinned.set(*v)),
                                ),
                        )
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::avatar("Alex Morgan")
                                        .child(wp::avatar_badge(AvatarBadgeStatus::Online)),
                                )
                                .child(
                                    wp::avatar("Mina Sato")
                                        .child(wp::avatar_badge(AvatarBadgeStatus::Away)),
                                )
                                .child(wp::kbd_group().child(wp::kbd("Win")).child(wp::kbd("S")))
                                .child(wp::shortcut("Alt+Left")),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.icons.title")))
                .description(move || Some(SharedString::from(t!("sec.icons.desc"))))
                .child(wp::icon_catalog()),
        )
        .into_element()
}

/// Category 2: Buttons, icon buttons, toggle groups, hyperlinks, and menus.
pub fn cat_buttons_actions() -> AnyElement {
    let presses = signal(0_u32);
    let fav = signal(false);
    let style_choice = signal(vec![SharedString::from("bold")]);
    let menu_choice = signal(SharedString::from("none"));

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.buttons.title")))
                .description(move || Some(SharedString::from(t!("sec.buttons.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button("default")
                                        .on_press(move || presses.update(|n| *n += 1)),
                                )
                                .child(
                                    wp::button("primary")
                                        .primary()
                                        .on_press(move || presses.update(|n| *n += 1)),
                                )
                                .child(
                                    wp::button("secondary")
                                        .secondary()
                                        .on_press(move || presses.update(|n| *n += 1)),
                                )
                                .child(wp::button("ghost").ghost())
                                .child(wp::button("danger").danger())
                                .child(wp::button("disabled").disabled(true)),
                        )
                        .child(wp::caption(move || {
                            format!("Activations: {}", presses.get())
                        })),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.toggles_hl.title")))
                .description(move || Some(SharedString::from(t!("sec.toggles_hl.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(wp::icon_button(IconName::Add, "Add").on_press(move || {
                                    presses.update(|n| *n += 1);
                                }))
                                .child(wp::icon_button(IconName::Check, "Accept").primary())
                                .child(wp::icon_button(IconName::Share, "Share"))
                                .child(wp::icon_button(IconName::Pin, "Pin to Start")),
                        )
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::toggle("favorite")
                                        .pressed(move || Some(fav.get()))
                                        .on_change(move |v: &bool| fav.set(*v)),
                                )
                                .child(
                                    wp::toggle_group()
                                        .value(move || Some(style_choice.get()))
                                        .on_change(move |v: &Vec<SharedString>| {
                                            style_choice.set(v.clone())
                                        })
                                        .child(wp::toggle_group_item("bold", "B"))
                                        .child(wp::toggle_group_item("italic", "I"))
                                        .child(wp::toggle_group_item("underline", "U")),
                                ),
                        )
                        .child(wp::wrap_panel().child(wp::hyperlink_button(
                            "windows phone design guidelines",
                            "https://learn.microsoft.com",
                        ))),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.menus.title")))
                .description(move || Some(SharedString::from(t!("sec.menus.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            wp::wrap_panel().child(
                                wp::dropdown_menu()
                                    .trigger(wp::button("tile actions"))
                                    .child(
                                        wp::dropdown_menu_item()
                                            .label("pin to start")
                                            .icon(IconName::Pin)
                                            .on_select(move || {
                                                menu_choice.set("pin to start".into());
                                                wp::toast("Pinned to Start");
                                            }),
                                    )
                                    .child(
                                        wp::dropdown_menu_item()
                                            .label("rate and review")
                                            .icon(IconName::Star)
                                            .on_select(move || {
                                                menu_choice.set("rate and review".into());
                                                wp::toast("Opening Store review");
                                            }),
                                    )
                                    .child(wp::dropdown_menu_separator())
                                    .child(
                                        wp::dropdown_menu_item()
                                            .label("uninstall")
                                            .icon(IconName::Delete)
                                            .on_select(move || {
                                                menu_choice.set("uninstall".into());
                                                wp::toast("Uninstall requested");
                                            }),
                                    ),
                            ),
                        )
                        .child(wp::caption(move || {
                            format!("Last menu action: {}", menu_choice.get())
                        })),
                ),
        )
        .into_element()
}

/// Category 3: Text inputs, password/PIN, WordFlow keyboard, phone dialer, and haptics.
pub fn cat_inputs_keyboards() -> AnyElement {
    let name_val = signal(SharedString::from("Alex Morgan"));
    let bio_val = signal(SharedString::from("Building Windows Phone Metro & Modern UI in Rust."));
    let pwd_val = signal(SharedString::from(""));
    let otp_val = signal(SharedString::from(""));
    let wf_text = signal(SharedString::from(""));
    let dial_num = signal(SharedString::from(""));
    let dial_status = signal(SharedString::from("Ready to dial"));
    let pin_status = signal(SharedString::from("Enter 4-digit PIN (try 1234)"));
    let pin_error = signal(None::<SharedString>);
    let sounds_on = signal(true);
    let vibrate_on = signal(true);

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.fields.title")))
                .description(move || Some(SharedString::from(t!("sec.fields.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::field().label("display name").child(
                                wp::input()
                                    .placeholder("enter name")
                                    .value(move || Some(name_val.get()))
                                    .on_change(move |v: &SharedString| name_val.set(v.clone())),
                            ),
                        )
                        .child(
                            wp::field().label("bio").child(
                                wp::textarea()
                                    .rows(2)
                                    .placeholder("about you")
                                    .value(move || Some(bio_val.get()))
                                    .on_change(move |v: &SharedString| bio_val.set(v.clone())),
                            ),
                        )
                        .child(
                            wp::field().label("microsoft account password").child(
                                wp::password_box()
                                    .placeholder("password")
                                    .value(move || Some(pwd_val.get()))
                                    .on_change(move |v: &SharedString| pwd_val.set(v.clone())),
                            ),
                        )
                        .child(
                            wp::otp_input()
                                .length(4)
                                .value(move || Some(otp_val.get()))
                                .on_change(move |v: &SharedString| otp_val.set(v.clone())),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.wordflow.title")))
                .description(move || Some(SharedString::from(t!("sec.wordflow.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(wp::caption(move || {
                            let s = wf_text.get();
                            if s.is_empty() {
                                SharedString::from("Tap keys below to compose text")
                            } else {
                                format!("Composed: {s}").into()
                            }
                        }))
                        .child(
                            wp::word_flow_keyboard()
                                .value(move || Some(wf_text.get()))
                                .on_change(move |v: &SharedString| wf_text.set(v.clone()))
                                .on_submit(move |v: &SharedString| {
                                    wp::toast(format!("Submitted: {v}"));
                                }),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.dialer.title")))
                .description(move || Some(SharedString::from(t!("sec.dialer.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_4))
                        .child(wp::caption(move || dial_status.get()))
                        .child(
                            wp::phone_dialer_pad()
                                .value(move || Some(dial_num.get()))
                                .on_change(move |v: &SharedString| dial_num.set(v.clone()))
                                .on_call(move |num: &SharedString| {
                                    dial_status.set(format!("Dialing {num}...").into());
                                    wp::toast(format!("Calling {num}"));
                                }),
                        )
                        .child(wp::separator())
                        .child(wp::caption(move || pin_status.get()))
                        .child(
                            wp::pin_pad()
                                .min_length(4)
                                .max_length(6)
                                .title("enter device PIN")
                                .error(move || pin_error.get())
                                .on_submit(move |code: &SharedString| {
                                    if code.as_ref() == "1234" {
                                        pin_error.set(None);
                                        pin_status.set("PIN accepted (1234)".into());
                                        wp::toast("PIN accepted");
                                    } else {
                                        pin_error.set(Some("Wrong PIN (try 1234)".into()));
                                        pin_status
                                            .set(format!("Entered {code} (try 1234)").into());
                                    }
                                }),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("WP audio & haptic feedback")
                .description(
                    "System UI clicks, camera shutter, notifications, DTMF tones, and haptics.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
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
                        )
                        .child(
                            wp::wrap_panel()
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
                                })),
                        ),
                ),
        )
        .into_element()
}

/// Category 4: ToggleSwitch, Checkbox, RadioGroup, Slider, ListPicker, Date & Time pickers.
pub fn cat_toggles_pickers() -> AnyElement {
    let wifi_on = signal(true);
    let bt_on = signal(false);
    let chk_sync = signal(true);
    let chk_backup = signal(false);
    let ring_mode = signal(SharedString::from("vibrate"));
    let slider_val = signal(SliderValue::Single(68.0));
    let timeout_val = signal(Some(SharedString::from("1m")));
    let date_val = signal(DatePickerValue::Controlled(DateTime::from(
        NaiveDate::from_ymd_opt(2026, 4, 17).unwrap(),
    )));
    let time_val = signal(TimeOfDay::from(NaiveTime::from_hms_opt(9, 30, 0).unwrap()));

    let timeout_items = vec![
        SelectItem::new("30s", "30 seconds"),
        SelectItem::new("1m", "1 minute"),
        SelectItem::new("3m", "3 minutes"),
        SelectItem::new("5m", "5 minutes"),
        SelectItem::new("never", "never"),
    ];

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(
            wp::metro_section()
                .title(move || SharedString::from(t!("sec.switches.title")))
                .description(move || Some(SharedString::from(t!("sec.switches.desc"))))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::toggle_switch("Wi-Fi networking")
                                .checked(move || Some(wifi_on.get()))
                                .show_state_label(true)
                                .on_change(move |v: &bool| wifi_on.set(*v)),
                        )
                        .child(
                            wp::toggle_switch("Bluetooth")
                                .checked(move || Some(bt_on.get()))
                                .show_state_label(true)
                                .on_change(move |v: &bool| bt_on.set(*v)),
                        )
                        .child(wp::caption(move || {
                            format!(
                                "Wi-Fi: {} · Bluetooth: {}",
                                if wifi_on.get() { "On" } else { "Off" },
                                if bt_on.get() { "On" } else { "Off" }
                            )
                        })),
                ),
        )
        .child(
            wp::metro_section()
                .title("checkboxes, radio & slider")
                .description("Selection controls and continuous Metro range slider.")
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::checkbox()
                                .label("Sync settings over OneDrive")
                                .checked(move || Some(chk_sync.get()))
                                .on_change(move |v: &bool| chk_sync.set(*v)),
                        )
                        .child(
                            wp::checkbox()
                                .label("Back up SMS & app list")
                                .checked(move || Some(chk_backup.get()))
                                .on_change(move |v: &bool| chk_backup.set(*v)),
                        )
                        .child(
                            wp::radio_group()
                                .value(move || Some(ring_mode.get()))
                                .on_change(move |v: &SharedString| ring_mode.set(v.clone()))
                                .child(wp::radio().value("ring").label("ring + vibrate"))
                                .child(wp::radio().value("vibrate").label("vibrate only"))
                                .child(wp::radio().value("silent").label("silent")),
                        )
                        .child(
                            wp::slider()
                                .min(0.0)
                                .max(100.0)
                                .value(move || Some(slider_val.get()))
                                .on_change(move |v: &SliderValue| slider_val.set(*v)),
                        )
                        .child(wp::caption(move || match slider_val.get() {
                            SliderValue::Single(v) => format!("Brightness level: {:.0}%", v),
                            SliderValue::Range(a, b) => format!("Range: {:.0}%–{:.0}%", a, b),
                        })),
                ),
        )
        .child(
            wp::metro_section()
                .title("ListPicker, DatePicker & TimePicker")
                .description(
                    "Full Windows Phone expanding ListPicker and looping wheel date/time pickers.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_4))
                        .child(
                            wp::list_picker(timeout_items)
                                .label("screen times out after")
                                .value(move || timeout_val.get())
                                .on_change(move |v: &Option<SharedString>| {
                                    timeout_val.set(v.clone())
                                }),
                        )
                        .child(wp::caption(move || {
                            format!(
                                "Selected timeout: {}",
                                timeout_val.get().as_deref().unwrap_or("none")
                            )
                        }))
                        .child(
                            wp::date_picker()
                                .label("release date")
                                .value(move || date_val.get())
                                .on_change(move |next: &PickedDate| {
                                    date_val.set(DatePickerValue::Controlled(next.value));
                                }),
                        )
                        .child(
                            wp::time_picker()
                                .label("morning alarm")
                                .value(move || Some(time_val.get()))
                                .on_change(move |next: &TimeOfDay| time_val.set(*next)),
                        ),
                ),
        )
        .into_element()
}

/// Category 5: Live Tiles, SemanticZoom, and ListView with reorder.
pub fn cat_tiles_lists_data() -> AnyElement {
    let last_tile = signal(SharedString::from("tap any tile"));
    let zoomed_out = signal(false);
    let reorder_on = signal(true);
    let list_items = signal(vec![
        ListViewItem::new("p1", "Pinned Contacts")
            .subtitle("Alex, Mina, David")
            .meta("3")
            .icon(IconName::People),
        ListViewItem::new("p2", "Outlook Inbox")
            .subtitle("Unread Metro design notes")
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

    let sem_groups = [
        ("A", "Alarms · Calendar · Camera"),
        ("M", "Maps · Messaging · Music+Video"),
        ("P", "People · Phone · Photos"),
        ("S", "Settings · Storage Sense · Store"),
    ];
    let t = wp::scoped_theme();
    let swipe_status = signal(SharedString::from("—"));
    let ptr_refreshing = signal(false);
    let ptr_count = signal(0_u32);

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(
            wp::metro_section()
                .title("live tiles (standalone showcase)")
                .description(
                    "Standard, Wide, and Flip Live Tiles with crisp 0px corners and accent colors.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::tile_grid()
                                .columns(2)
                                .child(
                                    wp::tile()
                                        .title("Outlook Mail")
                                        .icon(IconName::Mail)
                                        .count(4)
                                        .accent(WpAccent::Cyan)
                                        .on_press(move || last_tile.set("Outlook Mail".into())),
                                )
                                .child(
                                    wp::tile()
                                        .title("People")
                                        .icon(IconName::People)
                                        .accent(WpAccent::Emerald)
                                        .on_press(move || last_tile.set("People".into())),
                                )
                                .child(
                                    wp::live_tile()
                                        .title("Calendar")
                                        .subtitle("Design Review · 14:00")
                                        .back_title("Studio 4")
                                        .back_content("Windows Phone gallery verification")
                                        .icon(IconName::Calendar)
                                        .size(TileSize::Wide)
                                        .accent(WpAccent::Cobalt)
                                        .on_press(move || {
                                            last_tile.set("Calendar LiveTile".into())
                                        }),
                                ),
                        )
                        .child(wp::caption(move || {
                            format!("Last tile pressed: {}", last_tile.get())
                        })),
                ),
        )
        .child(
            wp::metro_section()
                .title("LongListSelector (JumpList)")
                .description(
                    "Built-in Windows Phone grouped list: tap any accent letter square to open the A–Z overlay.",
                )
                .child(
                    view()
                        .w_full()
                        .h(px(260.0))
                        .flex_col()
                        .child(
                            wp::long_list_selector()
                                .child(
                                    wp::long_list_selector_group()
                                        .letter("a")
                                        .title(Some("Apps & Alarms".into()))
                                        .child(
                                            wp::list_item()
                                                .title("Alarms")
                                                .subtitle("07:00 weekdays")
                                                .icon(IconName::Clock),
                                        ),
                                )
                                .child(
                                    wp::long_list_selector_group()
                                        .letter("m")
                                        .title(Some("Media & Maps".into()))
                                        .child(
                                            wp::list_item()
                                                .title("Maps")
                                                .subtitle("HERE vector offline")
                                                .icon(IconName::Map),
                                        ),
                                )
                                .child(
                                    wp::long_list_selector_group()
                                        .letter("p")
                                        .title(Some("People & Photos".into()))
                                        .child(
                                            wp::list_item()
                                                .title("People Hub")
                                                .subtitle("Pinned contacts")
                                                .icon(IconName::People),
                                        ),
                                ),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("SemanticZoom")
                .description("Tap any row to zoom out to the quick group selector buttons.")
                .child(
                    wp::semantic_zoom()
                        .zoomed_out(move || Some(zoomed_out.get()))
                        .on_view_change(move |z: &bool| zoomed_out.set(*z))
                        .zoomed_out_view(wp::wrap_panel().children(sem_groups.iter().map(|(letter, _)| {
                            wp::button(*letter)
                                .primary()
                                .on_press(move || zoomed_out.set(false))
                        })))
                        .child(
                            view()
                                .w_full()
                                .flex_col()
                                .gap(px(tokens::SPACE_1))
                                .children(sem_groups.iter().map(|(letter, desc)| {
                                    wp::list_item()
                                        .title(format!("{letter} · {desc}"))
                                        .on_press(move || zoomed_out.set(true))
                                })),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("ListView with ReorderMode")
                .description("Move items up/down or toggle reorder mode cleanly.")
                .child(
                    wp::list_view()
                        .items(move || list_items.get())
                        .selection_mode(ListViewSelectionMode::Single)
                        .reorder_mode(move || Some(reorder_on.get()))
                        .on_reorder_mode_change(move |m: &bool| reorder_on.set(*m))
                        .show_reorder_toggle(true)
                        .on_reorder(move |ev: &ListViewReorderEvent| {
                            list_items.set(ev.items.clone());
                        }),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || {
                    if wp::is_chinese() {
                        SharedString::from("SwipeItem 滑动操作")
                    } else {
                        SharedString::from("SwipeItem / SwipeActions")
                    }
                })
                .description(move || {
                    if wp::is_chinese() {
                        SharedString::from(
                            "左右滑动列表项（桌面端支持右键或方向键/Delete）展开快捷操作。",
                        )
                    } else {
                        SharedString::from(
                            "Swipe left/right on rows (or right-click / arrow keys / Delete on desktop) to reveal actions.",
                        )
                    }
                })
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(wp::caption(move || {
                            if wp::is_chinese() {
                                format!("最近操作：{}", swipe_status.get())
                            } else {
                                format!("Last action: {}", swipe_status.get())
                            }
                        }))
                        .child(
                            wp::swipe_item()
                                .leading_actions(vec![
                                    wp::SwipeActionItem::new("pin", "pin")
                                        .with_icon(IconName::Pin)
                                        .accent(),
                                ])
                                .trailing_actions(vec![
                                    wp::SwipeActionItem::new("archive", "archive")
                                        .with_icon(IconName::Folder),
                                    wp::SwipeActionItem::new("delete", "delete")
                                        .with_icon(IconName::Delete)
                                        .destructive(),
                                ])
                                .on_action(move |id: &SharedString| swipe_status.set(id.clone()))
                                .child(
                                    wp::list_item()
                                        .title("Outlook Mail · Sync complete")
                                        .subtitle("Swipe right to pin, swipe left to archive or delete")
                                        .meta("10:42"),
                                ),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title(move || {
                    if wp::is_chinese() {
                        SharedString::from("PullToRefresh 下拉刷新")
                    } else {
                        SharedString::from("PullToRefresh")
                    }
                })
                .description(move || {
                    if wp::is_chinese() {
                        SharedString::from("在顶部下拉或按 F5 / Ctrl+R 触发 Metro 刷新条与触感回弹。")
                    } else {
                        SharedString::from(
                            "Pull down at the top or press F5 / Ctrl+R for Metro refresh bar & haptic detent.",
                        )
                    }
                })
                .child(
                    view()
                        .w_full()
                        .h(px(190.0))
                        .border_1()
                        .border_color(move || t.border())
                        .flex_col()
                        .child(
                            wp::pull_to_refresh()
                                .refreshing(move || ptr_refreshing.get())
                                .on_refresh(move || {
                                    ptr_refreshing.set(true);
                                    set_timeout(std::time::Duration::from_millis(650), move || {
                                        ptr_count.update(|c| *c += 1);
                                        ptr_refreshing.set(false);
                                    });
                                })
                                .child(
                                    view()
                                        .w_full()
                                        .p(px(tokens::SPACE_3))
                                        .flex_col()
                                        .gap(px(tokens::SPACE_2))
                                        .child(wp::caption(move || {
                                            if wp::is_chinese() {
                                                format!("已刷新 {} 次", ptr_count.get())
                                            } else {
                                                format!("Refreshed {} times", ptr_count.get())
                                            }
                                        }))
                                        .child(
                                            wp::list_item()
                                                .title("Live Tile Feed")
                                                .subtitle("Weather · Mail · Calendar"),
                                        )
                                        .child(
                                            wp::list_item()
                                                .title("Windows Phone Store")
                                                .subtitle("3 updates ready"),
                                        ),
                                ),
                        ),
                ),
        )
        .into_element()
}
