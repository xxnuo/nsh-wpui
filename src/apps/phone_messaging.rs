//! Windows Phone 8.1 **Phone** (`PhoneApp`) and **Messaging** (`MessagingApp`)
//! system applications integrated with [`AppKernel`](crate::kernel::AppKernel).

use nsh_core::prelude::*;

use crate::{
    foundation::{
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        motion::{press_tilt, transition_colors},
        shorthand::ButtonVariant,
        typography,
    },
    kernel::{
        ActiveCallInfo, IncomingCallInfo, LiveTileUpdate, NotificationItem, active_kernel,
        use_app_kernel,
    },
    theme::{WpThemeHandle, scoped_theme},
    tokens,
    ui::{
        actions::button,
        contract_pickers::{PickerPhotoItem, photo_chooser},
        fields::input,
        shells::{app_bar_button, application_bar, pivot, pivot_item},
        soft_input::{phone_dialer_pad, word_flow_keyboard},
        tiles_data::{
            MessageAlign, bubble, bubble_content, bubble_group, message, message_avatar,
            message_content, message_footer, message_group, message_header,
        },
    },
};

// ============================================================================
// PhoneApp
// ============================================================================

/// Props of [`PhoneApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PhoneAppProps {
    /// Optional initial Pivot tab (`"history"`, `"speed dial"`, `"keypad"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`PhoneApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhoneAppEvent {
    /// Emitted when the user requests to close Phone.
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CallDirection {
    Incoming,
    Outgoing,
    Missed,
}

#[derive(Clone, Debug, PartialEq)]
struct CallHistoryEntry {
    id: SharedString,
    name: SharedString,
    number: SharedString,
    direction: CallDirection,
    time_label: SharedString,
    duration_label: SharedString,
}

#[derive(Clone, Debug)]
struct PhoneContact {
    name: &'static str,
    number: &'static str,
    label: &'static str,
}

const PHONE_DIRECTORY: &[PhoneContact] = &[
    PhoneContact {
        name: "Alex Rivera",
        number: "2065550148",
        label: "mobile",
    },
    PhoneContact {
        name: "Elena Vance",
        number: "2065550175",
        label: "work",
    },
    PhoneContact {
        name: "Chloe Zhang",
        number: "2065550117",
        label: "mobile",
    },
    PhoneContact {
        name: "Ben Carter",
        number: "4255550192",
        label: "mobile",
    },
    PhoneContact {
        name: "Maya Patel",
        number: "2065550159",
        label: "mobile",
    },
    PhoneContact {
        name: "Voicemail",
        number: "123",
        label: "carrier",
    },
];

fn initial_call_history() -> Vec<CallHistoryEntry> {
    vec![
        CallHistoryEntry {
            id: "call-1".into(),
            name: "Alex Rivera".into(),
            number: "+1 206 555 0148".into(),
            direction: CallDirection::Missed,
            time_label: "10:42 AM".into(),
            duration_label: "Missed".into(),
        },
        CallHistoryEntry {
            id: "call-2".into(),
            name: "Elena Vance".into(),
            number: "+1 206 555 0175".into(),
            direction: CallDirection::Incoming,
            time_label: "Yesterday".into(),
            duration_label: "6m 18s".into(),
        },
        CallHistoryEntry {
            id: "call-3".into(),
            name: "Chloe Zhang".into(),
            number: "+1 206 555 0117".into(),
            direction: CallDirection::Outgoing,
            time_label: "Yesterday".into(),
            duration_label: "2m 04s".into(),
        },
        CallHistoryEntry {
            id: "call-4".into(),
            name: "Maya Patel".into(),
            number: "+1 206 555 0159".into(),
            direction: CallDirection::Outgoing,
            time_label: "Mon".into(),
            duration_label: "11m 45s".into(),
        },
    ]
}

fn char_to_t9(c: char) -> Option<char> {
    match c.to_ascii_lowercase() {
        'a' | 'b' | 'c' => Some('2'),
        'd' | 'e' | 'f' => Some('3'),
        'g' | 'h' | 'i' => Some('4'),
        'j' | 'k' | 'l' => Some('5'),
        'm' | 'n' | 'o' => Some('6'),
        'p' | 'q' | 'r' | 's' => Some('7'),
        't' | 'u' | 'v' => Some('8'),
        'w' | 'x' | 'y' | 'z' => Some('9'),
        '0'..='9' => Some(c),
        _ => None,
    }
}

fn to_t9_digits(text: &str) -> String {
    text.chars().filter_map(char_to_t9).collect()
}

fn match_t9_contacts(query: &str) -> Vec<&'static PhoneContact> {
    let digits: String = query.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return Vec::new();
    }
    PHONE_DIRECTORY
        .iter()
        .filter(|c| c.number.contains(&digits) || to_t9_digits(c.name).contains(&digits))
        .collect()
}

fn current_short_time() -> SharedString {
    #[cfg(not(target_arch = "wasm32"))]
    {
        return chrono::Local::now().format("%H:%M").to_string().into();
    }
    #[cfg(target_arch = "wasm32")]
    {
        "now".into()
    }
}

/// Windows Phone 8.1 **Phone** application (`history`, `speed dial`, `keypad`
/// with live T9 contact matching, `PhoneCallScreen` trigger, and `IncomingCallBanner` demo).
#[component]
pub fn PhoneApp(props: PhoneAppProps, cx: Scope<PhoneAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let _ver = kernel.use_version();
    let t = scoped_theme();

    let init_tab = props
        .initial_tab
        .get_untracked()
        .unwrap_or_else(|| SharedString::from("history"));

    let history = signal(initial_call_history());
    let dialed = signal(SharedString::default());
    let next_call_seq = signal(10u32);

    let sync_missed_tile = {
        let k = kernel.clone();
        move |list: &[CallHistoryEntry]| {
            let missed = list
                .iter()
                .filter(|c| c.direction == CallDirection::Missed)
                .count() as u32;
            let mut upd = LiveTileUpdate::new();
            if missed == 0 {
                upd.clear_count = true;
                upd.subtitle = Some("No missed calls".into());
            } else {
                upd.count = Some(missed);
                if let Some(last) = list.iter().find(|c| c.direction == CallDirection::Missed) {
                    upd.subtitle = Some(format!("Missed: {}", last.name).into());
                }
            }
            k.push_tile_update("phone", upd);
        }
    };

    // Sync initial missed count once
    history.with_untracked(|h| sync_missed_tile(h));

    let start_call = {
        let k = kernel.clone();
        let sync = sync_missed_tile.clone();
        move |name: SharedString, number: SharedString| {
            let num_clean = if number.trim().is_empty() {
                SharedString::from("Voicemail")
            } else {
                number
            };
            let disp_name = if name.trim().is_empty() {
                PHONE_DIRECTORY
                    .iter()
                    .find(|c| {
                        let d: String =
                            num_clean.chars().filter(|ch| ch.is_ascii_digit()).collect();
                        !d.is_empty() && c.number.ends_with(&d)
                    })
                    .map(|c| SharedString::from(c.name))
                    .unwrap_or_else(|| num_clean.clone())
            } else {
                name
            };
            play_sound(WpSound::Tap);
            trigger_haptic(WpHaptic::Medium);
            k.set_active_call(Some(ActiveCallInfo {
                caller_name: disp_name.clone(),
                caller_number: num_clean.clone(),
                status: "dialing".into(),
                duration_seconds: 0,
                muted: false,
                speaker: false,
                on_hold: false,
                bluetooth: false,
            }));
            let seq = next_call_seq.get_untracked();
            next_call_seq.set(seq + 1);
            history.update(|list| {
                list.insert(
                    0,
                    CallHistoryEntry {
                        id: format!("call-{seq}").into(),
                        name: disp_name,
                        number: num_clean,
                        direction: CallDirection::Outgoing,
                        time_label: current_short_time(),
                        duration_label: "Dialing".into(),
                    },
                );
                sync(list);
            });
        }
    };

    let sc_hist = start_call.clone();
    let sc_speed = start_call.clone();
    let sc_t9 = start_call.clone();
    let sc_pad = start_call;

    let k_sim = kernel.clone();
    let sync_sim = sync_missed_tile.clone();
    let sync_clr = sync_missed_tile;

    view()
        .w_full()
        .h_full()
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(
            pivot()
                .title(Some(SharedString::from("PHONE")))
                .default_active(Some(init_tab))
                .child(
                    pivot_item()
                        .header("history")
                        .value(Some("history".into()))
                        .child(
                            scroll()
                                .flex_1()
                                .min_h(px(0.0))
                                .w_full()
                                .child(dynamic(move || {
                                    let items = history.get();
                                    let sc = sc_hist.clone();
                                    view()
                                        .w_full()
                                        .flex_col()
                                        .gap(px(tokens::SPACE_2))
                                        .pb(px(tokens::SPACE_6))
                                        .children(items.into_iter().map(move |entry| {
                                            let sc = sc.clone();
                                            let is_missed =
                                                entry.direction == CallDirection::Missed;
                                            let dir_icon = match entry.direction {
                                                CallDirection::Incoming => IconName::ArrowDown,
                                                CallDirection::Outgoing => IconName::ArrowUp,
                                                CallDirection::Missed => IconName::Alert,
                                            };
                                            let n = entry.name.clone();
                                            let num = entry.number.clone();
                                            transition_colors(
                                                view()
                                                    .role(AccessibilityRole::Button)
                                                    .label(format!("Call {}", entry.name))
                                                    .cursor_pointer()
                                                    .w_full()
                                                    .p(px(tokens::SPACE_3))
                                                    .bg(move || t.surface())
                                                    .border_l(px(tokens::ACCENT_BAR))
                                                    .border_color(move || {
                                                        if is_missed {
                                                            t.danger()
                                                        } else {
                                                            t.accent()
                                                        }
                                                    })
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(tokens::SPACE_3))
                                                    .hover(move |s| s.bg(move || t.inset()))
                                                    .active(|s| press_tilt(s, || false))
                                                    .on_press(move || sc(n.clone(), num.clone())),
                                            )
                                            .child(
                                                icon(dir_icon)
                                                    .size(px(18.0))
                                                    .text_color(move || {
                                                        if is_missed {
                                                            t.danger()
                                                        } else {
                                                            t.accent()
                                                        }
                                                    }),
                                            )
                                            .child(
                                                view()
                                                    .flex_1()
                                                    .min_w(px(0.0))
                                                    .flex_col()
                                                    .child(
                                                        typography::title(text(entry.name))
                                                            .text_color(move || {
                                                                if is_missed {
                                                                    t.danger()
                                                                } else {
                                                                    t.foreground()
                                                                }
                                                            })
                                                            .number_of_lines(1),
                                                    )
                                                    .child(
                                                        typography::caption(text(format!(
                                                            "{}  •  {}  •  {}",
                                                            entry.number,
                                                            entry.time_label,
                                                            entry.duration_label
                                                        )))
                                                        .tabular_nums()
                                                        .text_color(move || t.subtle()),
                                                    ),
                                            )
                                            .child(
                                                icon(IconName::Phone)
                                                    .size(px(18.0))
                                                    .text_color(move || t.foreground()),
                                            )
                                        }))
                                        .into_element()
                                })),
                        ),
                )
                .child(
                    pivot_item()
                        .header("speed dial")
                        .value(Some("speed dial".into()))
                        .child(
                            scroll()
                                .flex_1()
                                .min_h(px(0.0))
                                .w_full()
                                .child(
                                    view()
                                        .w_full()
                                        .grid()
                                        .grid_cols(2)
                                        .gap(px(tokens::SPACE_2))
                                        .pb(px(tokens::SPACE_6))
                                        .children(PHONE_DIRECTORY.iter().enumerate().map(
                                            move |(idx, c)| {
                                                let sc = sc_speed.clone();
                                                let cname = SharedString::from(c.name);
                                                let cnum = SharedString::from(c.number);
                                                transition_colors(
                                                    view()
                                                        .role(AccessibilityRole::Button)
                                                        .label(format!("Speed dial {}", c.name))
                                                        .cursor_pointer()
                                                        .h(px(108.0))
                                                        .p(px(tokens::SPACE_3))
                                                        .bg(move || t.accent())
                                                        .flex_col()
                                                        .justify_between()
                                                        .active(|s| press_tilt(s, || false))
                                                        .on_press(move || {
                                                            sc(cname.clone(), cnum.clone());
                                                        }),
                                                )
                                                .child(
                                                    view()
                                                        .flex_row()
                                                        .items_center()
                                                        .justify_between()
                                                        .child(
                                                            typography::subtitle(text(format!(
                                                                "{}",
                                                                idx + 1
                                                            )))
                                                            .tabular_nums()
                                                            .text_color(move || t.on_accent()),
                                                        )
                                                        .child(
                                                            icon(IconName::Phone)
                                                                .size(px(18.0))
                                                                .text_color(move || t.on_accent()),
                                                        ),
                                                )
                                                .child(
                                                    view()
                                                        .flex_col()
                                                        .child(
                                                            typography::subtitle(text(c.name))
                                                                .text_color(move || t.on_accent())
                                                                .number_of_lines(1),
                                                        )
                                                        .child(
                                                            typography::caption(text(c.label))
                                                                .text_color(move || t.on_accent()),
                                                        ),
                                                )
                                            },
                                        )),
                                ),
                        ),
                )
                .child(
                    pivot_item()
                        .header("keypad")
                        .value(Some("keypad".into()))
                        .child(
                            scroll()
                                .flex_1()
                                .min_h(px(0.0))
                                .w_full()
                                .child(
                                    view()
                                        .w_full()
                                        .flex_col()
                                        .gap(px(tokens::SPACE_2))
                                        .pb(px(tokens::SPACE_4))
                                        .child(dynamic(move || {
                                            let matches = match_t9_contacts(&dialed.get());
                                            if matches.is_empty() {
                                                return view()
                                                    .w_full()
                                                    .py(px(tokens::SPACE_1))
                                                    .child(
                                                        typography::caption(text(
                                                            "T9 smart dial: enter digits or name letters (e.g. 2539 for Alex)",
                                                        ))
                                                        .text_color(move || t.subtle()),
                                                    )
                                                    .into_element();
                                            }
                                            let sc = sc_t9.clone();
                                            view()
                                                .flex_row()
                                                .flex_wrap()
                                                .gap(px(tokens::SPACE_2))
                                                .children(matches.into_iter().take(3).map(move |c| {
                                                    let sc = sc.clone();
                                                    let cname = SharedString::from(c.name);
                                                    let cnum = SharedString::from(c.number);
                                                    button(format!("{} ({})", c.name, c.number))
                                                        .variant(ButtonVariant::Secondary)
                                                        .on_press(move || {
                                                            dialed.set(cnum.clone());
                                                            sc(cname.clone(), cnum.clone());
                                                        })
                                                }))
                                                .into_element()
                                        }))
                                        .child(
                                            phone_dialer_pad()
                                                .value(move || Some(dialed.get()))
                                                .on_change(move |v: &SharedString| {
                                                    dialed.set(v.clone());
                                                })
                                                .on_call(move |num: &SharedString| {
                                                    sc_pad(SharedString::default(), num.clone());
                                                }),
                                        ),
                                ),
                        ),
                ),
        )
        .child(
            application_bar()
                .child(
                    app_bar_button()
                        .icon(Some(IconName::Bell))
                        .label("sim call")
                        .on_press(move || {
                            play_sound(WpSound::Ringtone);
                            k_sim.set_incoming_call(Some(IncomingCallInfo {
                                caller_name: "Alex Rivera".into(),
                                caller_number: "+1 206 555 0148".into(),
                                caller_label: Some("mobile".into()),
                            }));
                            let seq = next_call_seq.get_untracked();
                            next_call_seq.set(seq + 1);
                            history.update(|list| {
                                list.insert(
                                    0,
                                    CallHistoryEntry {
                                        id: format!("call-{seq}").into(),
                                        name: "Alex Rivera".into(),
                                        number: "+1 206 555 0148".into(),
                                        direction: CallDirection::Missed,
                                        time_label: current_short_time(),
                                        duration_label: "Ringing".into(),
                                    },
                                );
                                sync_sim(list);
                            });
                        }),
                )
                .child(
                    app_bar_button()
                        .icon(Some(IconName::Check))
                        .label("clear missed")
                        .on_press(move || {
                            history.update(|list| {
                                for c in list.iter_mut() {
                                    if c.direction == CallDirection::Missed {
                                        c.direction = CallDirection::Incoming;
                                        c.duration_label = "Seen".into();
                                    }
                                }
                                sync_clr(list);
                            });
                        }),
                )
                .child(
                    app_bar_button()
                        .icon(Some(IconName::Close))
                        .label("close")
                        .on_press(move || cx.emit(PhoneAppEvent::Close)),
                ),
        )
}

// ============================================================================
// MessagingApp
// ============================================================================

/// Props of [`MessagingApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessagingAppProps {
    /// Optional initial Pivot tab (`"threads"` or `"unread"`), or thread contact name.
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`MessagingApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessagingAppEvent {
    /// Emitted when the user requests to close Messaging.
    Close,
}

#[derive(Clone, Debug, PartialEq)]
struct ChatBubbleEntry {
    id: SharedString,
    outgoing: bool,
    sender: SharedString,
    body: SharedString,
    time: SharedString,
    attachment: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq)]
struct MessageThread {
    id: SharedString,
    contact: SharedString,
    unread: u32,
    messages: Vec<ChatBubbleEntry>,
}

fn default_threads() -> Vec<MessageThread> {
    vec![
        MessageThread {
            id: "t-alex".into(),
            contact: "Alex Rivera".into(),
            unread: 1,
            messages: vec![
                ChatBubbleEntry {
                    id: "m-1".into(),
                    outgoing: true,
                    sender: "Me".into(),
                    body: "Hey Alex, are we still on for the design sync?".into(),
                    time: "10:14 AM".into(),
                    attachment: None,
                },
                ChatBubbleEntry {
                    id: "m-2".into(),
                    outgoing: false,
                    sender: "Alex Rivera".into(),
                    body: "Coffee near Pike Place?".into(),
                    time: "10:16 AM".into(),
                    attachment: None,
                },
            ],
        },
        MessageThread {
            id: "t-elena".into(),
            contact: "Elena Vance".into(),
            unread: 0,
            messages: vec![ChatBubbleEntry {
                id: "m-3".into(),
                outgoing: false,
                sender: "Elena Vance".into(),
                body: "Updated deck is in /Documents/Quarterly Review.wdoc".into(),
                time: "Yesterday".into(),
                attachment: None,
            }],
        },
        MessageThread {
            id: "t-metro".into(),
            contact: "Project Metro".into(),
            unread: 0,
            messages: vec![ChatBubbleEntry {
                id: "m-4".into(),
                outgoing: false,
                sender: "Chloe Zhang".into(),
                body: "Live Tiles and Action Center animations look super sharp!".into(),
                time: "Mon".into(),
                attachment: None,
            }],
        },
    ]
}

fn thread_row(
    t: WpThemeHandle,
    thread: MessageThread,
    on_open: impl Fn(SharedString) + 'static,
) -> View {
    let tid = thread.id.clone();
    let last_body = thread
        .messages
        .last()
        .map(|m| m.body.clone())
        .unwrap_or_default();
    let last_time = thread
        .messages
        .last()
        .map(|m| m.time.clone())
        .unwrap_or_default();
    let unread = thread.unread;

    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(thread.contact.clone())
            .cursor_pointer()
            .w_full()
            .p(px(tokens::SPACE_3))
            .bg(move || t.surface())
            .border_l(px(tokens::ACCENT_BAR))
            .border_color(move || if unread > 0 { t.accent() } else { t.border() })
            .flex_row()
            .items_center()
            .gap(px(tokens::SPACE_3))
            .hover(move |s| s.bg(move || t.inset()))
            .active(|s| press_tilt(s, || false))
            .on_press(move || {
                play_sound(WpSound::Tap);
                on_open(tid.clone());
            }),
    )
    .child(
        view()
            .flex_1()
            .min_w(px(0.0))
            .flex_col()
            .gap(px(2.0))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        typography::title(text(thread.contact))
                            .text_color(move || {
                                if unread > 0 {
                                    t.accent()
                                } else {
                                    t.foreground()
                                }
                            })
                            .number_of_lines(1),
                    )
                    .child(
                        typography::caption(text(last_time))
                            .tabular_nums()
                            .text_color(move || t.subtle()),
                    ),
            )
            .child(
                typography::body(text(last_body))
                    .text_color(move || t.subtle())
                    .number_of_lines(1),
            ),
    )
    .child(when(
        move || unread > 0,
        move || {
            view()
                .min_w(px(26.0))
                .h(px(26.0))
                .px(px(tokens::SPACE_1))
                .bg(move || t.accent())
                .flex_row()
                .items_center()
                .justify_center()
                .child(
                    typography::caption(text(format!("{unread}")))
                        .tabular_nums()
                        .font_weight(FontWeight::BOLD)
                        .text_color(move || t.on_accent()),
                )
        },
    ))
}

/// Windows Phone 8.1 **Messaging** application (`threads`, `unread`,
/// `MessageGroup` / `Bubble` conversation thread, `WordFlowKeyboard`, `PhotoChooser`,
/// simulated reply with `ActionCenterBus` notification and `LiveTile` unread sync).
#[component]
pub fn MessagingApp(props: MessagingAppProps, cx: Scope<MessagingAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let _ver = kernel.use_version();
    let t = scoped_theme();

    let init_arg = props.initial_tab.get_untracked();
    let initial_pivot = match init_arg.as_deref() {
        Some("unread") => SharedString::from("unread"),
        _ => SharedString::from("threads"),
    };

    let threads = signal(default_threads());
    let initial_open_thread = init_arg.as_ref().and_then(|arg| {
        threads.with_untracked(|list| {
            list.iter()
                .find(|th| th.contact.eq_ignore_ascii_case(arg) || th.id.eq_ignore_ascii_case(arg))
                .map(|th| th.id.clone())
        })
    });

    let active_thread_id = signal(initial_open_thread);
    let draft = signal(SharedString::default());
    let attached_photo = signal(None::<SharedString>);
    let keyboard_open = signal(false);
    let photo_picker_open = signal(false);
    let next_msg_seq = signal(20u32);

    let sync_messaging_tile = {
        let k = kernel.clone();
        move |list: &[MessageThread]| {
            let unread: u32 = list.iter().map(|th| th.unread).sum();
            let mut upd = LiveTileUpdate::new();
            if unread == 0 {
                upd.clear_count = true;
                upd.back_title = Some("Messaging".into());
                upd.back_content = Some("All caught up".into());
            } else {
                upd.count = Some(unread);
                if let Some(th) = list.iter().find(|th| th.unread > 0)
                    && let Some(last) = th.messages.last()
                {
                    upd.back_title = Some(th.contact.clone());
                    upd.back_content = Some(last.body.clone());
                }
            }
            k.push_tile_update("messaging", upd);
        }
    };

    let open_thread = {
        let sync = sync_messaging_tile.clone();
        move |tid: SharedString| {
            threads.update(|list| {
                if let Some(th) = list.iter_mut().find(|x| x.id == tid) {
                    th.unread = 0;
                }
                sync(list);
            });
            active_thread_id.set(Some(tid));
        }
    };

    let send_message = {
        let k = kernel.clone();
        let sync = sync_messaging_tile.clone();
        move |tid: SharedString, text_body: SharedString| {
            let trimmed = text_body.trim().to_string();
            let att = attached_photo.get_untracked();
            if trimmed.is_empty() && att.is_none() {
                return;
            }
            let body_out = if trimmed.is_empty() {
                SharedString::from("Sent a photo")
            } else {
                SharedString::from(trimmed)
            };
            let seq = next_msg_seq.get_untracked();
            next_msg_seq.set(seq + 1);
            let now_lbl = current_short_time();

            play_sound(WpSound::Notify);
            trigger_haptic(WpHaptic::Light);

            let mut contact_name = SharedString::from("Alex Rivera");
            threads.update(|list| {
                if let Some(th) = list.iter_mut().find(|x| x.id == tid) {
                    contact_name = th.contact.clone();
                    th.messages.push(ChatBubbleEntry {
                        id: format!("m-{seq}").into(),
                        outgoing: true,
                        sender: "Me".into(),
                        body: body_out.clone(),
                        time: now_lbl.clone(),
                        attachment: att.clone(),
                    });
                }
            });
            draft.set(SharedString::default());
            attached_photo.set(None);

            // Push simulated reply & ActionCenter notification
            let reply_seq = seq + 1;
            next_msg_seq.set(reply_seq + 1);
            let reply_body: SharedString = format!("Got it: \"{body_out}\" — see you soon!").into();
            threads.update(|list| {
                if let Some(th) = list.iter_mut().find(|x| x.id == tid) {
                    th.messages.push(ChatBubbleEntry {
                        id: format!("m-{reply_seq}").into(),
                        outgoing: false,
                        sender: th.contact.clone(),
                        body: reply_body.clone(),
                        time: current_short_time(),
                        attachment: None,
                    });
                    th.unread = th.unread.saturating_add(1);
                }
                sync(list);
            });
            k.notify(
                NotificationItem::new("", "messaging", contact_name)
                    .body(reply_body)
                    .icon(IconName::Message),
            );
        }
    };

    let open_threads_all = open_thread.clone();
    let open_threads_unread = open_thread;

    view()
        .relative()
        .w_full()
        .h_full()
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(dynamic(move || {
            if let Some(tid) = active_thread_id.get()
                && let Some(thread) = threads.with(|l| l.iter().find(|x| x.id == tid).cloned())
            {
                let send_btn = send_message.clone();
                let send_kb = send_message.clone();
                let tid_send = thread.id.clone();
                let tid_kb = thread.id.clone();

                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .child(
                        view()
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .pt(px(tokens::SPACE_6))
                            .pb(px(tokens::SPACE_2))
                            .border_b_1()
                            .border_color(move || t.border())
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                view()
                                    .flex_col()
                                    .child(
                                        typography::kicker(text("MESSAGING"))
                                            .text_color(move || t.accent()),
                                    )
                                    .child(typography::header(text(thread.contact.clone()))),
                            )
                            .child(button("threads").icon(Some(IconName::ArrowLeft)).on_press(
                                move || {
                                    keyboard_open.set(false);
                                    active_thread_id.set(None);
                                },
                            )),
                    )
                    .child(
                        scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .child(
                                view()
                                    .w_full()
                                    .py(px(tokens::SPACE_3))
                                    .child(message_group().children(
                                        thread.messages.into_iter().map(move |msg| {
                                            let align = if msg.outgoing {
                                                MessageAlign::End
                                            } else {
                                                MessageAlign::Start
                                            };
                                            let body_text = match msg.attachment {
                                                Some(att) => {
                                                    format!("{} [Photo: {}]", msg.body, att).into()
                                                }
                                                None => msg.body,
                                            };
                                            let initial = msg
                                                .sender
                                                .chars()
                                                .next()
                                                .unwrap_or('M')
                                                .to_string();
                                            message()
                                                .align(align)
                                                .child(
                                                    message_avatar().child(
                                                        typography::caption(text(initial))
                                                            .font_weight(FontWeight::BOLD),
                                                    ),
                                                )
                                                .child(
                                                    message_content()
                                                        .child(
                                                            message_header().text(Some(msg.sender)),
                                                        )
                                                        .child(
                                                            bubble_group().child(
                                                                bubble().child(
                                                                    bubble_content()
                                                                        .text(Some(body_text)),
                                                                ),
                                                            ),
                                                        )
                                                        .child(
                                                            message_footer().text(Some(msg.time)),
                                                        ),
                                                )
                                        }),
                                    )),
                            ),
                    )
                    .child(when(
                        move || attached_photo.with(Option::is_some),
                        move || {
                            view()
                                .px(px(tokens::SPACE_6))
                                .py(px(tokens::SPACE_1))
                                .bg(move || t.surface())
                                .border_t_1()
                                .border_color(move || t.border())
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    typography::caption(text(move || {
                                        format!(
                                            "Attached photo: {}",
                                            attached_photo.get().unwrap_or_default()
                                        )
                                    }))
                                    .text_color(move || t.accent()),
                                )
                                .child(button("remove").on_press(move || attached_photo.set(None)))
                        },
                    ))
                    .child(
                        view()
                            .w_full()
                            .p(px(tokens::SPACE_3))
                            .bg(move || t.chrome())
                            .border_t_1()
                            .border_color(move || t.border())
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_2))
                            .child(button("photo").icon(Some(IconName::Attach)).on_press(
                                move || {
                                    photo_picker_open.set(true);
                                },
                            ))
                            .child(button("keys").icon(Some(IconName::InputKeyboard)).on_press(
                                move || {
                                    keyboard_open.set(!keyboard_open.get_untracked());
                                },
                            ))
                            .child(
                                view().flex_1().min_w(px(0.0)).child(
                                    input()
                                        .value(move || Some(draft.get()))
                                        .placeholder(Some("type a text message".into()))
                                        .on_change(move |v: &SharedString| draft.set(v.clone())),
                                ),
                            )
                            .child(
                                button("send")
                                    .variant(ButtonVariant::Primary)
                                    .icon(Some(IconName::Send))
                                    .on_press(move || {
                                        send_btn(tid_send.clone(), draft.get_untracked());
                                    }),
                            ),
                    )
                    .child(
                        word_flow_keyboard()
                            .open(move || keyboard_open.get())
                            .value(move || Some(draft.get()))
                            .enter_label("send")
                            .on_change(move |v: &SharedString| draft.set(v.clone()))
                            .on_submit(move |v: &SharedString| {
                                send_kb(tid_kb.clone(), v.clone());
                            }),
                    )
                    .into_element()
            } else {
                let open_all = open_threads_all.clone();
                let open_unr = open_threads_unread.clone();
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .child(
                        pivot()
                            .title(Some(SharedString::from("MESSAGING")))
                            .default_active(Some(initial_pivot.clone()))
                            .child(
                                pivot_item()
                                    .header("threads")
                                    .value(Some("threads".into()))
                                    .child(
                                        scroll()
                                            .flex_1()
                                            .min_h(px(0.0))
                                            .w_full()
                                            .child(dynamic(move || {
                                                let open_fn = open_all.clone();
                                                view()
                                                    .w_full()
                                                    .flex_col()
                                                    .gap(px(tokens::SPACE_2))
                                                    .pb(px(tokens::SPACE_6))
                                                    .children(threads.get().into_iter().map(
                                                        move |th| {
                                                            let open_fn = open_fn.clone();
                                                            thread_row(t, th, move |id| open_fn(id))
                                                        },
                                                    ))
                                                    .into_element()
                                            })),
                                    ),
                            )
                            .child(
                                pivot_item()
                                    .header("unread")
                                    .value(Some("unread".into()))
                                    .child(
                                        scroll()
                                            .flex_1()
                                            .min_h(px(0.0))
                                            .w_full()
                                            .child(dynamic(move || {
                                                let open_fn = open_unr.clone();
                                                let unread_list: Vec<MessageThread> = threads
                                                    .get()
                                                    .into_iter()
                                                    .filter(|th| th.unread > 0)
                                                    .collect();
                                                if unread_list.is_empty() {
                                                    return view()
                                                        .w_full()
                                                        .py(px(tokens::SPACE_6))
                                                        .child(
                                                            typography::body(text(
                                                                "no unread messages",
                                                            ))
                                                            .text_color(move || t.subtle()),
                                                        )
                                                        .into_element();
                                                }
                                                view()
                                                    .w_full()
                                                    .flex_col()
                                                    .gap(px(tokens::SPACE_2))
                                                    .pb(px(tokens::SPACE_6))
                                                    .children(unread_list.into_iter().map(
                                                        move |th| {
                                                            let open_fn = open_fn.clone();
                                                            thread_row(t, th, move |id| open_fn(id))
                                                        },
                                                    ))
                                                    .into_element()
                                            })),
                                    ),
                            ),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Add))
                                    .label("new")
                                    .on_press(move || {
                                        if let Some(first_id) = threads
                                            .with_untracked(|l| l.first().map(|x| x.id.clone()))
                                        {
                                            active_thread_id.set(Some(first_id));
                                            keyboard_open.set(true);
                                        }
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("close")
                                    .on_press(move || cx.emit(MessagingAppEvent::Close)),
                            ),
                    )
                    .into_element()
            }
        }))
        .child(
            photo_chooser()
                .open(move || Some(photo_picker_open.get()))
                .on_open_change(move |o: &bool| photo_picker_open.set(*o))
                .on_pick(move |photos: &Vec<PickerPhotoItem>| {
                    if let Some(first) = photos.first() {
                        attached_photo.set(Some(first.title.clone()));
                    }
                    photo_picker_open.set(false);
                })
                .on_cancel(move || photo_picker_open.set(false)),
        )
}

/// Registers [`PhoneApp`] and [`MessagingApp`] in the `nsh-wpui` component registry.
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<PhoneApp>().register::<MessagingApp>();
}
