//! Category 11: Visual Studio Windows Phone Toolkit (`WPToolkit`),
//! WP8 WinRT XAML (`Windows.UI.Xaml.Controls`), and `Coding4Fun.Toolkit.Controls`.

use nsh_core::prelude::*;
use nsh_wpui::{
    self as wp, AppBarPromptAction, ChatBubbleDirection, CustomMessageBoxResult, GestureDragDelta,
    GestureFlick, GridViewItem, GridViewSelectionMode, HubTileSize, IconName, ImageTileAnimation,
    ImageTileItem, LongListLayoutMode, LongListMultiItem, MetroFlowItemData, PropertyGridChange,
    PropertyGridEntry, SelectItem, TimeSpanValue, ToastTextOrientation, TransferState, WpAccent,
    WpDateTimeFormat, tokens,
};

/// Category 11: Complete Visual Studio WPToolkit, WinRT XAML, and Coding4Fun showcase.
pub fn cat_wp_toolkit_winrt() -> AnyElement {
    let phone_text = signal(SharedString::from("Lumia 930"));
    let phone_status = signal(SharedString::from("Tap trailing icon to submit"));
    let hub_frozen = signal(false);
    let feather_trigger = signal(0_u32);
    let exp_open = signal(false);
    let multi_count = signal(0_usize);
    let multi_mode = signal(false);
    let grid_sel = signal(vec![SharedString::from("g1")]);
    let tx_state = signal(TransferState::Downloading);
    let tx_progress = signal(62.0_f32);
    let shuffle_on = signal(true);
    let repeat_on = signal(false);
    let pin_on = signal(false);
    let mute_on = signal(false);
    let hub_clicks = signal(0_u32);
    let list_flyout_open = signal(false);
    let list_flyout_val = signal(SharedString::from("Seattle"));
    let picker_flyout_open = signal(false);
    let picker_flyout_status = signal(SharedString::from("Not confirmed"));
    let input_prompt_open = signal(false);
    let input_prompt_result = signal(SharedString::from("none"));
    let about_open = signal(false);
    let duration_val = signal(TimeSpanValue::new(0, 15, 30));
    let drum_val = signal(SharedString::from("07"));
    let recur_days = signal(vec![
        SharedString::from("Monday"),
        SharedString::from("Wednesday"),
        SharedString::from("Friday"),
    ]);
    let speech_val = signal(SharedString::from(""));
    let chat_val = signal(SharedString::from(""));
    let hex_color = signal(SharedString::from("#1BA1E2"));
    let flow_idx = signal(0_u32);
    let appbar_prompt_open = signal(false);
    let appbar_prompt_last = signal(SharedString::from("none"));
    let busy_overlay = signal(false);

    // Newly added WPToolkit, Maps, Cimbalino & Coding4Fun showcase states
    let multi_layout = signal(LongListLayoutMode::List);
    let custom_box_open = signal(false);
    let custom_box_checked = signal(true);
    let custom_box_result = signal(SharedString::from("none"));
    let gesture_status = signal(SharedString::from("Tap, double-tap, drag, or flick"));
    let prop_last_change = signal(SharedString::from("none"));
    let pushpin_status = signal(SharedString::from("Tap any Pushpin"));
    let super_val = signal(60.0_f32);
    let hue_val = signal(198.0_f32);
    let spectrum_hex = signal(SharedString::from("#1BA1E2"));
    let image_tile_taps = signal(0_u32);
    let opacity_fav = signal(true);
    let opacity_sync = signal(false);
    let rect_clicks = signal(0_u32);
    let msg_prompt_open = signal(false);
    let msg_prompt_status = signal(SharedString::from("none"));
    let pwd_prompt_open = signal(false);
    let pwd_prompt_status = signal(SharedString::from("none"));
    let toast_prompt_open = signal(false);
    let toast_prompt_status = signal(SharedString::from("idle"));
    let typing_active = signal(true);

    let prop_entries = vec![
        PropertyGridEntry::bool("Appearance", "Live Tiles", true),
        PropertyGridEntry::enum_choice("Appearance", "Theme", "Dark", vec!["Dark".into(), "Light".into()]),
        PropertyGridEntry::text("Device", "Name", "Lumia 930"),
        PropertyGridEntry::number("Device", "TimeoutSec", "60"),
        PropertyGridEntry::read_only("Device", "OS Build", "8.10.14219"),
    ];

    let image_tile_items = vec![
        ImageTileItem::new().icon(IconName::People).accent(WpAccent::Cyan),
        ImageTileItem::new().title("AM").accent(WpAccent::Emerald),
        ImageTileItem::new().icon(IconName::Camera).accent(WpAccent::Cobalt),
        ImageTileItem::new().title("MS").accent(WpAccent::Magenta),
        ImageTileItem::new().icon(IconName::Music).accent(WpAccent::Amber),
        ImageTileItem::new().title("WP").accent(WpAccent::Crimson),
        ImageTileItem::new().icon(IconName::Map).accent(WpAccent::Teal),
        ImageTileItem::new().title("930").accent(WpAccent::Violet),
        ImageTileItem::new().icon(IconName::Star).accent(WpAccent::Lime),
    ];

    // Fixed UTC reference for deterministic WPToolkit DateTimeConverters showcase:
    // 2026-04-17 14:30:00 UTC (Friday)
    let dt_now: i64 = 1_776_436_200;
    let dt_30m: i64 = dt_now - 30 * 60;
    let dt_tue: i64 = dt_now - 3 * 86_400;
    let dt_old: i64 = dt_now - 14 * 86_400;

    let multi_items = vec![
        LongListMultiItem::new("m1", "a", "Alex Morgan")
            .subtitle("Windows Phone Toolkit review")
            .meta("10:24")
            .icon(IconName::Mail),
        LongListMultiItem::new("m2", "a", "Azure Build")
            .subtitle("arm64-v8a artifact ready")
            .meta("09:50")
            .icon(IconName::Cloud),
        LongListMultiItem::new("m3", "m", "Mina Sato")
            .subtitle("Let's test LongListMultiSelector")
            .meta("08:15")
            .icon(IconName::Message),
    ];

    let grid_items = vec![
        GridViewItem::new("g1", "Photos")
            .subtitle("24 items")
            .icon(IconName::Image)
            .accent(WpAccent::Cyan)
            .badge("HD"),
        GridViewItem::new("g2", "Music")
            .subtitle("18 tracks")
            .icon(IconName::Music)
            .accent(WpAccent::Emerald),
        GridViewItem::new("g3", "Videos")
            .subtitle("6 clips")
            .icon(IconName::Video)
            .accent(WpAccent::Cobalt),
        GridViewItem::new("g4", "Docs")
            .subtitle("12 files")
            .icon(IconName::File)
            .accent(WpAccent::Amber),
        GridViewItem::new("g5", "Maps")
            .subtitle("Offline")
            .icon(IconName::Map)
            .accent(WpAccent::Magenta),
        GridViewItem::new("g6", "Store")
            .subtitle("2 updates")
            .icon(IconName::Store)
            .accent(WpAccent::Crimson),
    ];

    let city_items = vec![
        SelectItem::new("Seattle", "Seattle"),
        SelectItem::new("Redmond", "Redmond"),
        SelectItem::new("Espoo", "Espoo (Nokia HQ)"),
        SelectItem::new("Tokyo", "Tokyo"),
        SelectItem::new("London", "London"),
    ];

    let drum_items = vec![
        SelectItem::new("05", "05"),
        SelectItem::new("06", "06"),
        SelectItem::new("07", "07"),
        SelectItem::new("08", "08"),
        SelectItem::new("09", "09"),
        SelectItem::new("10", "10"),
    ];

    let flow_items = vec![
        MetroFlowItemData::new("Lumia 930")
            .subtitle("Windows Phone Flagship")
            .icon(IconName::Phone)
            .accent(WpAccent::Cyan),
        MetroFlowItemData::new("Zune HD")
            .subtitle("Metro Origin")
            .icon(IconName::Music)
            .accent(WpAccent::Magenta),
        MetroFlowItemData::new("HERE Maps")
            .subtitle("Offline Vector")
            .icon(IconName::Map)
            .accent(WpAccent::Emerald),
    ];

    let prompt_actions = vec![
        AppBarPromptAction::new("pin", "pin to start"),
        AppBarPromptAction::new("share", "share via bluetooth"),
        AppBarPromptAction::new("export", "export theme"),
    ];

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(
            wp::metro_section()
                .title("phonetextbox (wptoolkit)")
                .description(
                    "Watermark hint, embedded ActionIcon button, and tabular_nums length counter.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            wp::phone_text_box()
                                .label("status update")
                                .hint("what's happening on your Lumia?")
                                .value(move || Some(phone_text.get()))
                                .action_icon(IconName::Send)
                                .action_label("Post status")
                                .length_indicator_visible(true)
                                .displayed_max_length(140)
                                .on_change(move |v: &SharedString| phone_text.set(v.clone()))
                                .on_action_icon_tap(move |v: &SharedString| {
                                    phone_status.set(format!("Submitted: {v}").into());
                                    wp::toast(format!("Posted: {v}"));
                                }),
                        )
                        .child(wp::caption(move || phone_status.get())),
                ),
        )
        .child(
            wp::metro_section()
                .title("hubtile & turnstilefeather (wptoolkit)")
                .description(
                    "Calibrated Small (99x99), Medium (173x173) & Large (358x173) HubTiles with notification panels and TurnstileFeather.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::hub_tile()
                                        .title("People")
                                        .notification("2 new posts")
                                        .message("Alex & Mina shared Lumia photos.")
                                        .display_notification(true)
                                        .group_tag("social")
                                        .icon(IconName::People)
                                        .accent(WpAccent::Cyan)
                                        .tile_size(HubTileSize::Medium)
                                        .is_frozen(move || hub_frozen.get()),
                                )
                                .child(
                                    wp::hub_tile()
                                        .title("Music")
                                        .notification("Now playing")
                                        .message("Zune Pass · Metro Sessions")
                                        .display_notification(true)
                                        .group_tag("media")
                                        .icon(IconName::Music)
                                        .accent(WpAccent::Magenta)
                                        .tile_size(HubTileSize::Small)
                                        .is_frozen(move || hub_frozen.get()),
                                ),
                        )
                        .child(
                            wp::hub_tile()
                                .title("Weather · Seattle")
                                .notification("62° Partly Cloudy")
                                .message("Calibrated 358x173 Large HubTile preset")
                                .display_notification(true)
                                .group_tag("wide")
                                .icon(IconName::Cloud)
                                .accent(WpAccent::Cobalt)
                                .tile_size(HubTileSize::Large)
                                .is_frozen(move || hub_frozen.get()),
                        )
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button(move || {
                                        if hub_frozen.get() {
                                            SharedString::from("unfreeze tiles")
                                        } else {
                                            SharedString::from("freeze tiles")
                                        }
                                    })
                                    .small()
                                    .on_press(move || hub_frozen.update(|v| *v = !*v)),
                                )
                                .child(wp::button("replay feather").small().on_press(move || {
                                    feather_trigger.update(|n| *n = n.wrapping_add(1));
                                })),
                        )
                        .child(
                            wp::turnstile_feather()
                                .stagger_ms(60)
                                .trigger(move || feather_trigger.get())
                                .child(wp::turnstile_feather_item().child(
                                    wp::list_item().title("Feathered item 1").subtitle("0ms delay"),
                                ))
                                .child(wp::turnstile_feather_item().child(
                                    wp::list_item().title("Feathered item 2").subtitle("60ms delay"),
                                ))
                                .child(wp::turnstile_feather_item().child(
                                    wp::list_item().title("Feathered item 3").subtitle("120ms delay"),
                                )),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("expanderview (wptoolkit)")
                .description(
                    "Outlook Mail conversation expander with left circle toggle, 3px vertical connector line, and NonExpandable state.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::expander_view()
                                .header("Windows Phone SDK Thread")
                                .expander("3 messages · Alex Morgan, Mina Sato")
                                .badge("3")
                                .expanded(move || Some(exp_open.get()))
                                .on_expanded_change(move |v: &bool| exp_open.set(*v))
                                .child(wp::body("Alex: All WPToolkit controls ported to Rust + TSX."))
                                .child(wp::body("Mina: Checked TurnstileFeather & ExpanderView rails."))
                                .child(wp::caption("Today · 10:24")),
                        )
                        .child(
                            wp::expander_view()
                                .header("Archived Notice")
                                .non_expandable(true)
                                .non_expandable_header("Single message (NonExpandableHeader)"),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("longlistmultiselector (wptoolkit)")
                .description(
                    "Switch between List mode (left-edge checkboxes) and Grid mode (top-right accent check badges).",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button(move || {
                                        if multi_layout.get() == LongListLayoutMode::List {
                                            SharedString::from("Switch to Grid mode")
                                        } else {
                                            SharedString::from("Switch to List mode")
                                        }
                                    })
                                    .small()
                                    .on_press(move || {
                                        multi_layout.update(|m| {
                                            *m = if *m == LongListLayoutMode::List {
                                                LongListLayoutMode::Grid
                                            } else {
                                                LongListLayoutMode::List
                                            };
                                        });
                                    }),
                                )
                                .child(wp::caption(move || {
                                    format!(
                                        "Selection mode: {} · Selected: {}",
                                        if multi_mode.get() { "ON" } else { "OFF" },
                                        multi_count.get()
                                    )
                                })),
                        )
                        .child(
                            wp::long_list_multi_selector()
                                .items(multi_items)
                                .layout_mode(move || multi_layout.get())
                                .grid_columns(3)
                                .on_selection_enabled_change(move |e: &bool| multi_mode.set(*e))
                                .on_selection_change(move |ids: &Vec<SharedString>| {
                                    multi_count.set(ids.len());
                                })
                                .on_item_tap(move |id: &SharedString| {
                                    wp::toast(format!("Opened item {id}"));
                                }),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("transfercontrol (wptoolkit)")
                .description("Background download queue row with Pause / Resume / Cancel controls.")
                .child(
                    wp::transfer_control()
                        .title("Halo: Spartan Assault")
                        .icon(IconName::Download)
                        .state(move || tx_state.get())
                        .progress(move || tx_progress.get())
                        .bytes_transferred("312 MB / 504 MB")
                        .on_pause(move || tx_state.set(TransferState::Paused))
                        .on_resume(move || tx_state.set(TransferState::Downloading))
                        .on_retry(move || {
                            tx_progress.set(15.0);
                            tx_state.set(TransferState::Downloading);
                        })
                        .on_cancel(move || {
                            tx_progress.set(0.0);
                            tx_state.set(TransferState::Cancelled);
                        }),
                ),
        )
        .child(
            wp::metro_section()
                .title("gridview (wp8 winrt xaml)")
                .description("Uniform sharp Metro tile grid with multi-selection check badges.")
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            wp::grid_view()
                                .items(grid_items)
                                .columns(3)
                                .selection_mode(GridViewSelectionMode::Multiple)
                                .selected_ids(move || Some(grid_sel.get()))
                                .on_selection_change(move |ids: &Vec<SharedString>| {
                                    grid_sel.set(ids.clone());
                                }),
                        )
                        .child(wp::caption(move || {
                            format!("GridView selected: {} tiles", grid_sel.with(Vec::len))
                        })),
                ),
        )
        .child(
            wp::metro_section()
                .title("commandbar, appbartogglebutton & roundbuttons")
                .description(
                    "WP8 WinRT CommandBar toggle/separator buttons and Coding4Fun standalone circular buttons.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::round_button()
                                        .icon(IconName::Play)
                                        .label("play")
                                        .on_press(|| {
                                            wp::toast("RoundButton pressed");
                                        }),
                                )
                                .child(
                                    wp::round_toggle_button()
                                        .icon(IconName::Pin)
                                        .label("pin")
                                        .checked(move || Some(pin_on.get()))
                                        .on_change(move |v: &bool| pin_on.set(*v)),
                                )
                                .child(
                                    wp::round_toggle_button()
                                        .icon(IconName::Mute)
                                        .label("mute")
                                        .checked(move || Some(mute_on.get()))
                                        .on_change(move |v: &bool| mute_on.set(*v)),
                                ),
                        )
                        .child(wp::caption(move || {
                            format!(
                                "Pin: {} · Mute: {} · Shuffle: {} · Repeat: {}",
                                if pin_on.get() { "On" } else { "Off" },
                                if mute_on.get() { "On" } else { "Off" },
                                if shuffle_on.get() { "On" } else { "Off" },
                                if repeat_on.get() { "On" } else { "Off" },
                            )
                        }))
                        .child(
                            wp::command_bar()
                                .child(
                                    wp::app_bar_toggle_button()
                                        .icon(IconName::Refresh)
                                        .label("shuffle")
                                        .checked(move || Some(shuffle_on.get()))
                                        .on_change(move |v: &bool| shuffle_on.set(*v)),
                                )
                                .child(wp::app_bar_separator())
                                .child(
                                    wp::app_bar_toggle_button()
                                        .icon(IconName::Star)
                                        .label("repeat")
                                        .checked(move || Some(repeat_on.get()))
                                        .on_change(move |v: &bool| repeat_on.set(*v)),
                                )
                                .child(
                                    wp::app_bar_button()
                                        .icon(IconName::Share)
                                        .label("share")
                                        .on_press(|| {
                                            wp::toast("CommandBar Share");
                                        }),
                                ),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("hub & hubsection (wp8 winrt xaml)")
                .description("Interactive HubSection headers with SEE MORE › navigation cues.")
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(wp::caption(move || {
                            format!("Interactive HubSection header clicks: {}", hub_clicks.get())
                        }))
                        .child(
                            view().w_full().h(px(230.0)).child(
                                wp::hub()
                                    .title("hub")
                                    .child(
                                        wp::hub_section()
                                            .header("featured")
                                            .is_header_interactive(true)
                                            .on_header_click(move || {
                                                hub_clicks.update(|n| *n += 1);
                                            })
                                            .child(wp::body(
                                                "Tap the accent 'featured · SEE MORE ›' header above.",
                                            )),
                                    )
                                    .child(
                                        wp::hub_section()
                                            .header("picks")
                                            .child(wp::body("Second peeking WinRT HubSection.")),
                                    ),
                            ),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("flyouts, timespanpicker & coding4fun prompts")
                .description(
                    "ListPickerFlyout, PickerFlyout, TimeSpanPicker (HH:MM:SS), InputPrompt, and AboutPrompt.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::time_span_picker()
                                .label("sleep timer duration")
                                .value(move || Some(duration_val.get()))
                                .on_change(move |v: &TimeSpanValue| duration_val.set(*v)),
                        )
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button("ListPickerFlyout")
                                        .primary()
                                        .on_press(move || list_flyout_open.set(true)),
                                )
                                .child(
                                    wp::button("PickerFlyout")
                                        .on_press(move || picker_flyout_open.set(true)),
                                )
                                .child(
                                    wp::button("InputPrompt")
                                        .on_press(move || input_prompt_open.set(true)),
                                )
                                .child(
                                    wp::button("AboutPrompt")
                                        .on_press(move || about_open.set(true)),
                                ),
                        )
                        .child(wp::caption(move || {
                            format!(
                                "City: {} · Flyout: {} · Input: {}",
                                list_flyout_val.get(),
                                picker_flyout_status.get(),
                                input_prompt_result.get(),
                            )
                        })),
                ),
        )
        .child(
            wp::metro_section()
                .title("loopingselector & recurringdayspicker (wptoolkit)")
                .description(
                    "Infinite vertical looping drum tile wheel and Alarms day-of-week recurrence summarizer.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::looping_selector()
                                        .items(drum_items)
                                        .value(move || Some(drum_val.get()))
                                        .item_size(76.0)
                                        .on_change(move |v: &SharedString| {
                                            drum_val.set(v.clone())
                                        }),
                                )
                                .child(wp::caption(move || {
                                    format!("LoopingSelector hour: {}:00", drum_val.get())
                                })),
                        )
                        .child(
                            wp::recurring_days_picker()
                                .label("alarm repeats")
                                .selected_days(move || Some(recur_days.get()))
                                .on_change(move |days: &Vec<SharedString>| {
                                    recur_days.set(days.clone())
                                }),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("speechtextbox & chatbubbletextbox")
                .description(
                    "WP8 SpeechTextBox dictation bar and Coding4Fun ChatBubbleTextBox with speech tail.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::speech_text_box()
                                .label("voice search")
                                .value(move || Some(speech_val.get()))
                                .on_change(move |v: &SharedString| speech_val.set(v.clone())),
                        )
                        .child(
                            wp::chat_bubble_text_box()
                                .hint("write a WP8 message...")
                                .bubble_direction(ChatBubbleDirection::LowerRight)
                                .value(move || Some(chat_val.get()))
                                .on_change(move |v: &SharedString| chat_val.set(v.clone())),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("colorhexagonpicker & metroflow (coding4fun)")
                .description(
                    "127-cell Coding4Fun hexagonal color palette and 120pt expanding MetroFlow strip.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(wp::caption(move || {
                            format!("Selected hex: {}", hex_color.get())
                        }))
                        .child(
                            wp::color_hexagon_picker()
                                .color_size(16.0)
                                .value(move || Some(hex_color.get()))
                                .on_change(move |hex: &SharedString| hex_color.set(hex.clone())),
                        )
                        .child(
                            wp::metro_flow()
                                .items(flow_items)
                                .selected_index(move || Some(flow_idx.get()))
                                .on_selection_change(move |idx: &u32| flow_idx.set(*idx)),
                        )
                        .child(wp::caption(move || {
                            format!("MetroFlow active index: {}", flow_idx.get())
                        })),
                ),
        )
        .child(
            wp::metro_section()
                .title("appbarprompt, progressoverlay, tilenotification & diagnostics")
                .description(
                    "Bottom command prompt, busy ProgressOverlay, TileNotification, RelativeTimeText, and MemoryCounter.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::tile_notification()
                                        .title("Store")
                                        .icon(IconName::Store)
                                        .count(7)
                                        .message("7 app updates")
                                        .accent(WpAccent::Emerald)
                                        .on_press(|| {
                                            wp::toast("TileNotification tapped");
                                        }),
                                )
                                .child(
                                    view()
                                        .flex_col()
                                        .gap(px(tokens::SPACE_2))
                                        .child(wp::memory_counter().current_mb(44.2).peak_mb(61.8))
                                        .child(
                                            wp::wrap_panel()
                                                .child(wp::relative_time_text().seconds_ago(1380))
                                                .child(
                                                    wp::relative_time_text()
                                                        .seconds_ago(90_000)
                                                        .accent(true),
                                                ),
                                        ),
                                ),
                        )
                        .child(
                            wp::wrap_panel()
                                .child(wp::button("AppBarPrompt").on_press(move || {
                                    appbar_prompt_open.set(true);
                                }))
                                .child(
                                    wp::button(move || {
                                        if busy_overlay.get() {
                                            SharedString::from("hide ProgressOverlay")
                                        } else {
                                            SharedString::from("show ProgressOverlay")
                                        }
                                    })
                                    .on_press(move || busy_overlay.update(|v| *v = !*v)),
                                ),
                        )
                        .child(wp::caption(move || {
                            format!("AppBarPrompt choice: {}", appbar_prompt_last.get())
                        }))
                        .child(
                            view()
                                .relative()
                                .w_full()
                                .h(px(96.0))
                                .p(px(tokens::SPACE_3))
                                .bg(move || tokens::surface())
                                .border_1()
                                .border_color(move || tokens::border())
                                .child(wp::body("Protected content container for ProgressOverlay."))
                                .child(
                                    wp::progress_overlay()
                                        .visible(move || busy_overlay.get())
                                        .label("Syncing OneDrive..."),
                                ),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("custommessagebox & gesturelistener")
                .description(
                    "WPToolkit CustomMessageBox, HeaderedContentControl, HeaderedItemsControl, and declarative GestureListener.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button("CustomMessageBox")
                                        .primary()
                                        .on_press(move || custom_box_open.set(true)),
                                )
                                .child(wp::caption(move || {
                                    format!(
                                        "CustomBox: {} (checked: {})",
                                        custom_box_result.get(),
                                        if custom_box_checked.get() { "yes" } else { "no" }
                                    )
                                })),
                        )
                        .child(
                            wp::headered_content_control()
                                .header("HeaderedContentControl")
                                .child(wp::body(
                                    "Pairs a PhoneTextSubtleStyle header with arbitrary Metro content.",
                                )),
                        )
                        .child(
                            wp::headered_items_control()
                                .header("HeaderedItemsControl")
                                .items(vec![
                                    SharedString::from("Microsoft.Phone.Controls.Toolkit"),
                                    SharedString::from("Coding4Fun.Toolkit.Controls"),
                                    SharedString::from("Cimbalino.Phone.Toolkit.Controls"),
                                ]),
                        )
                        .child(
                            wp::gesture_listener()
                                .on_tap(move || gesture_status.set("Gesture: Tap".into()))
                                .on_double_tap(move || {
                                    gesture_status.set("Gesture: DoubleTap".into())
                                })
                                .on_hold(move || gesture_status.set("Gesture: Hold".into()))
                                .on_drag_started(move || {
                                    gesture_status.set("Gesture: DragStarted".into())
                                })
                                .on_drag_delta(move |d: &GestureDragDelta| {
                                    gesture_status.set(
                                        format!("Drag {:?} ({:.0},{:.0})", d.direction, d.dx, d.dy)
                                            .into(),
                                    );
                                })
                                .on_flick(move |f: &GestureFlick| {
                                    gesture_status.set(
                                        format!(
                                            "Flick {:?} ({:.0}pt/s)",
                                            f.direction,
                                            f.vx.hypot(f.vy)
                                        )
                                        .into(),
                                    );
                                })
                                .child(
                                    view()
                                        .w_full()
                                        .p(px(tokens::SPACE_4))
                                        .bg(move || tokens::chrome())
                                        .border_1()
                                        .border_color(move || tokens::border())
                                        .flex_col()
                                        .gap(px(tokens::SPACE_1))
                                        .child(wp::subtitle("GestureListener Surface"))
                                        .child(wp::caption(move || gesture_status.get())),
                                ),
                        ),
                ),
        )
        .child(
            wp::metro_section()
                .title("propertygrid & maps toolkit")
                .description(
                    "Cimbalino PropertyGrid with Metro accent groups plus WPToolkit Pushpin & UserLocationMarker.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::property_grid()
                                .entries(prop_entries)
                                .on_changed(move |c: &PropertyGridChange| {
                                    prop_last_change
                                        .set(format!("{} = {}", c.name, c.value).into());
                                }),
                        )
                        .child(wp::caption(move || {
                            format!("Last property change: {}", prop_last_change.get())
                        }))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::pushpin()
                                        .label("Space Needle")
                                        .sublabel("Seattle, WA")
                                        .use_accent(true)
                                        .on_clicked(move || {
                                            pushpin_status.set("Tapped: Space Needle".into())
                                        }),
                                )
                                .child(
                                    wp::pushpin()
                                        .label("Microsoft Bldg 92")
                                        .sublabel("Redmond")
                                        .use_accent(false)
                                        .on_clicked(move || {
                                            pushpin_status.set("Tapped: Microsoft Bldg 92".into())
                                        }),
                                )
                                .child(wp::user_location_marker().accuracy_px(26.0).heading(45.0)),
                        )
                        .child(wp::caption(move || pushpin_status.get())),
                ),
        )
        .child(
            wp::metro_section()
                .title("chatbubble, superslider & colors")
                .description(
                    "Coding4Fun ChatBubble tails, SuperSlider with step snapping, ColorSlider, and 2D ColorSpectrumPicker.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::chat_bubble()
                                .bubble_direction(ChatBubbleDirection::UpperLeft)
                                .use_accent(false)
                                .title("Alex Morgan")
                                .text("Check out the 18x12 Coding4Fun ChatBubble tail!"),
                        )
                        .child(
                            wp::chat_bubble()
                                .bubble_direction(ChatBubbleDirection::LowerRight)
                                .use_accent(true)
                                .title("You")
                                .text("Matches ChatBubble.xaml pixel for pixel."),
                        )
                        .child(
                            view()
                                .w_full()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(tokens::SPACE_2))
                                .child(
                                    wp::typing_indicator()
                                        .active(move || typing_active.get())
                                        .label(move || {
                                            SharedString::from(t!("toolkit.typing_label"))
                                        }),
                                )
                                .child(
                                    wp::button(move || {
                                        if typing_active.get() {
                                            t!("toolkit.typing_toggle_on")
                                        } else {
                                            t!("toolkit.typing_toggle_off")
                                        }
                                    })
                                    .small()
                                    .on_press(move || typing_active.update(|v| *v = !*v)),
                                ),
                        )
                        .child(
                            wp::super_slider()
                                .title("Audio boost (step 10)")
                                .value(move || super_val.get())
                                .min(0.0)
                                .max(100.0)
                                .step_frequency(10.0)
                                .unit("%")
                                .on_changed(move |v: &f32| super_val.set(*v)),
                        )
                        .child(
                            wp::color_slider()
                                .hue(move || hue_val.get())
                                .is_color_visible(true)
                                .on_hue_changed(move |h: &f32| hue_val.set(*h)),
                        )
                        .child(
                            wp::color_spectrum_picker()
                                .hue(move || hue_val.get())
                                .saturation(0.85)
                                .brightness(0.90)
                                .height_px(150.0)
                                .on_changed(move |hex: &SharedString| spectrum_hex.set(hex.clone())),
                        )
                        .child(wp::caption(move || {
                            format!("Spectrum color: {}", spectrum_hex.get())
                        })),
                ),
        )
        .child(
            wp::metro_section()
                .title("imagetile & coding4fun buttons")
                .description(
                    "Coding4Fun 3x3 mosaic ImageTile, borderless OpacityToggleButton, and 2px RectangularButton.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::image_tile()
                                .title("People Hub")
                                .items(image_tile_items)
                                .rows(3)
                                .columns(3)
                                .animation(ImageTileAnimation::Fade)
                                .size_px(160.0)
                                .on_clicked(move || {
                                    image_tile_taps.update(|n| *n += 1);
                                }),
                        )
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::opacity_toggle_button()
                                        .icon(IconName::Star)
                                        .label("favorite")
                                        .checked(move || opacity_fav.get())
                                        .on_changed(move |v: &bool| opacity_fav.set(*v)),
                                )
                                .child(
                                    wp::opacity_toggle_button()
                                        .icon(IconName::Refresh)
                                        .label("sync")
                                        .checked(move || opacity_sync.get())
                                        .on_changed(move |v: &bool| opacity_sync.set(*v)),
                                )
                                .child(
                                    wp::rectangular_button()
                                        .icon(IconName::Pin)
                                        .label("pin tile")
                                        .on_clicked(move || {
                                            rect_clicks.update(|n| *n += 1);
                                        }),
                                )
                                .child(
                                    wp::rectangular_button()
                                        .icon(IconName::Share)
                                        .label("share")
                                        .accent(true)
                                        .on_clicked(move || {
                                            rect_clicks.update(|n| *n += 1);
                                        }),
                                ),
                        )
                        .child(wp::caption(move || {
                            format!(
                                "ImageTile taps: {} · Fav: {} · Rect clicks: {}",
                                image_tile_taps.get(),
                                if opacity_fav.get() { "On" } else { "Off" },
                                rect_clicks.get()
                            )
                        })),
                ),
        )
        .child(
            wp::metro_section()
                .title("prompts, lockscreen & datetime")
                .description(
                    "MessagePrompt, PasswordInputPrompt, ToastPrompt, miniature WP8 LockScreenPreview, and all 6 WpDateTimeText formats.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::button("message prompt")
                                        .on_press(move || msg_prompt_open.set(true)),
                                )
                                .child(
                                    wp::button("password prompt")
                                        .on_press(move || pwd_prompt_open.set(true)),
                                )
                                .child(
                                    wp::button("toast prompt")
                                        .primary()
                                        .on_press(move || toast_prompt_open.set(true)),
                                ),
                        )
                        .child(wp::caption(move || {
                            format!(
                                "Message: {} · Password: {} · Toast: {}",
                                msg_prompt_status.get(),
                                pwd_prompt_status.get(),
                                toast_prompt_status.get()
                            )
                        }))
                        .child(
                            wp::wrap_panel()
                                .child(
                                    wp::lock_screen_preview()
                                        .time_text("10:24")
                                        .date_text("Friday, April 17")
                                        .notification_title("WP Toolkit Ship")
                                        .notification_line1("Studio B · Redmond")
                                        .notification_line2("2:00 PM - 3:00 PM")
                                        .phone_count(1)
                                        .message_count(3)
                                        .mail_count(5)
                                        .show_chevron(true)
                                        .width_px(200.0)
                                        .accent(WpAccent::Cyan),
                                )
                                .child(
                                    view()
                                        .flex_col()
                                        .gap(px(tokens::SPACE_1))
                                        .child(wp::caption("WpDateTimeText formats:"))
                                        .child(
                                            wp::wp_date_time_text()
                                                .epoch_secs(dt_30m)
                                                .now_secs(dt_now)
                                                .format(WpDateTimeFormat::Relative),
                                        )
                                        .child(
                                            wp::wp_date_time_text()
                                                .epoch_secs(dt_tue)
                                                .now_secs(dt_now)
                                                .format(WpDateTimeFormat::Hourly)
                                                .accent(true),
                                        )
                                        .child(
                                            wp::wp_date_time_text()
                                                .epoch_secs(dt_tue)
                                                .now_secs(dt_now)
                                                .format(WpDateTimeFormat::Daily),
                                        )
                                        .child(
                                            wp::wp_date_time_text()
                                                .epoch_secs(dt_old)
                                                .now_secs(dt_now)
                                                .format(WpDateTimeFormat::ListView),
                                        )
                                        .child(
                                            wp::wp_date_time_text()
                                                .epoch_secs(dt_tue)
                                                .now_secs(dt_now)
                                                .format(WpDateTimeFormat::Thread),
                                        )
                                        .child(
                                            wp::wp_date_time_text()
                                                .epoch_secs(dt_30m)
                                                .now_secs(dt_now)
                                                .format(WpDateTimeFormat::FullView),
                                        ),
                                ),
                        ),
                ),
        )
        .child(
            wp::custom_message_box()
                .open(move || custom_box_open.get())
                .on_open_changed(move |v: &bool| custom_box_open.set(*v))
                .title("WPTOOLKIT")
                .caption("download offline map?")
                .message("Save Washington vector maps for turn-by-turn navigation without cellular data.")
                .is_check_box_visible(true)
                .check_box_content("Download over Wi-Fi only")
                .is_checked(move || custom_box_checked.get())
                .on_check_changed(move |c: &bool| custom_box_checked.set(*c))
                .left_button_content("download")
                .right_button_content("cancel")
                .on_dismissed(move |r: &CustomMessageBoxResult| {
                    custom_box_result.set(format!("{r:?}").into());
                }),
        )
        .child(
            wp::message_prompt()
                .open(move || msg_prompt_open.get())
                .on_open_changed(move |v: &bool| msg_prompt_open.set(*v))
                .title("message prompt")
                .body("Coding4Fun top-docked chrome dialog with circular check/cancel buttons.")
                .is_cancel_visible(true)
                .on_completed(move || msg_prompt_status.set("Completed".into()))
                .on_cancelled(move || msg_prompt_status.set("Cancelled".into())),
        )
        .child(
            wp::password_input_prompt()
                .open(move || pwd_prompt_open.get())
                .on_open_changed(move |v: &bool| pwd_prompt_open.set(*v))
                .title("enter device pin")
                .message("Authenticate to unlock developer tools.")
                .placeholder("••••")
                .is_cancel_visible(true)
                .on_submitted(move |p: &SharedString| {
                    pwd_prompt_status.set(format!("{} chars", p.len()).into())
                })
                .on_cancelled(move || pwd_prompt_status.set("Cancelled".into())),
        )
        .child(
            wp::toast_prompt()
                .open(move || toast_prompt_open.get())
                .on_open_changed(move |v: &bool| toast_prompt_open.set(*v))
                .title("Coding4Fun")
                .message("ToastPrompt banner ready — tap to dismiss.")
                .icon(IconName::Mail)
                .text_orientation(ToastTextOrientation::Horizontal)
                .on_tapped(move || toast_prompt_status.set("Tapped".into()))
                .on_dismissed(move || toast_prompt_status.set("Dismissed".into())),
        )
        .child(
            wp::app_bar_prompt()
                .open(move || Some(appbar_prompt_open.get()))
                .on_open_change(move |v: &bool| appbar_prompt_open.set(*v))
                .actions(prompt_actions)
                .on_select(move |id: &SharedString| appbar_prompt_last.set(id.clone())),
        )
        .child(
            wp::list_picker_flyout()
                .open(move || Some(list_flyout_open.get()))
                .on_open_change(move |v: &bool| list_flyout_open.set(*v))
                .app_title("WINRT LISTPICKERFLYOUT")
                .title("choose city")
                .items(city_items)
                .value(move || Some(list_flyout_val.get()))
                .on_pick(move |v: &SharedString| list_flyout_val.set(v.clone())),
        )
        .child(
            wp::picker_flyout()
                .open(move || Some(picker_flyout_open.get()))
                .on_open_change(move |v: &bool| picker_flyout_open.set(*v))
                .app_title("WINRT PICKERFLYOUT")
                .title("custom picker")
                .on_confirmed(move || picker_flyout_status.set("Confirmed".into()))
                .on_cancelled(move || picker_flyout_status.set("Cancelled".into()))
                .child(wp::body(
                    "Host any custom Windows Phone controls inside PickerFlyout with bottom confirm/cancel bar.",
                )),
        )
        .child(
            wp::input_prompt()
                .open(move || Some(input_prompt_open.get()))
                .on_open_change(move |v: &bool| input_prompt_open.set(*v))
                .title("rename device")
                .message("Enter the Bluetooth name for your Windows Phone.")
                .placeholder("Lumia 930")
                .default_value("Lumia 930")
                .on_submit(move |v: &SharedString| input_prompt_result.set(v.clone())),
        )
        .child(
            wp::about_prompt()
                .open(move || Some(about_open.get()))
                .on_open_change(move |v: &bool| about_open.set(*v))
                .app_title("NSH-WPUI")
                .version("version 1.0 · Metro UI + WPToolkit")
                .author("Native Rust + TSX Metro UI Kit")
                .description(
                    "Replicates Windows Phone SDK, WPToolkit, WinRT XAML, and Coding4Fun controls.",
                )
                .website("https://github.com/xxnuo/nsh-wpui")
                .footer("Built with NSH"),
        )
        .into_element()
}
