//! Category 11: Visual Studio Windows Phone Toolkit (`WPToolkit`),
//! WP8.1 WinRT XAML (`Windows.UI.Xaml.Controls`), and `Coding4Fun.Toolkit.Controls`.

use nsh_core::prelude::*;
use nsh_wpui::{
    self as wp, GridViewItem, GridViewSelectionMode, IconName, LongListMultiItem, SelectItem,
    TimeSpanValue, TransferState, WpAccent, tokens,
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

    let multi_items = vec![
        LongListMultiItem::new("m1", "a", "Alex Morgan")
            .subtitle("WP8.1 Toolkit review")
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

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_6))
        .child(
            wp::metro_section()
                .title("PhoneTextBox (WPToolkit)")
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
                .title("HubTile & TurnstileFeather (WPToolkit)")
                .description(
                    "In-app 173x173 animated HubTile mosaic and staggered left-hinged TurnstileFeather.",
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
                                        .icon(IconName::People)
                                        .accent(WpAccent::Cyan)
                                        .size(160.0)
                                        .is_frozen(move || hub_frozen.get()),
                                )
                                .child(
                                    wp::hub_tile()
                                        .title("Music")
                                        .notification("Now playing")
                                        .message("Zune Pass · Metro Sessions")
                                        .display_notification(true)
                                        .icon(IconName::Music)
                                        .accent(WpAccent::Magenta)
                                        .size(160.0)
                                        .is_frozen(move || hub_frozen.get()),
                                ),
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
                .title("ExpanderView (WPToolkit)")
                .description(
                    "Outlook Mail style conversation expander with left 2px PhoneAccentBrush rail.",
                )
                .child(
                    wp::expander_view()
                        .header("Windows Phone 8.1 SDK Thread")
                        .expander("3 messages · Alex Morgan, Mina Sato")
                        .badge("3")
                        .expanded(move || Some(exp_open.get()))
                        .on_expanded_change(move |v: &bool| exp_open.set(*v))
                        .child(wp::body("Alex: All WPToolkit controls ported to Rust + TSX."))
                        .child(wp::body("Mina: Checked TurnstileFeather & ExpanderView rails."))
                        .child(wp::caption("Today · 10:24")),
                ),
        )
        .child(
            wp::metro_section()
                .title("LongListMultiSelector (WPToolkit)")
                .description(
                    "Tap the left edge of any row to enter multi-select mode and slide checkboxes in.",
                )
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(wp::caption(move || {
                            format!(
                                "Selection mode: {} · Selected: {}",
                                if multi_mode.get() { "ON" } else { "OFF" },
                                multi_count.get()
                            )
                        }))
                        .child(
                            wp::long_list_multi_selector()
                                .items(multi_items)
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
                .title("TransferControl (WPToolkit)")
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
                .title("GridView (WP8.1 WinRT XAML)")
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
                .title("CommandBar, AppBarToggleButton & RoundButtons")
                .description(
                    "WP8.1 WinRT CommandBar toggle/separator buttons and Coding4Fun standalone circular buttons.",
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
                .title("Hub & HubSection (WP8.1 WinRT XAML)")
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
                .title("Flyouts, TimeSpanPicker & Coding4Fun Prompts")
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
                    "Host any custom WP8.1 controls inside PickerFlyout with bottom confirm/cancel bar.",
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
                .version("version 1.0 · WP8.1 + WPToolkit")
                .author("Native Rust + TSX Metro UI Kit")
                .description(
                    "Replicates Windows Phone SDK, WPToolkit, WinRT XAML, and Coding4Fun controls.",
                )
                .website("https://github.com/xxnuo/nsh-wpui")
                .footer("Built with NSH"),
        )
        .into_element()
}
