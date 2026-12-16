//! Windows Phone 8.1 **Outlook Mail** (`OutlookMailApp`) and **Calendar**
//! (`CalendarApp`) system applications wired to [`AppKernel`](crate::kernel::AppKernel).

use nsh_core::prelude::*;

use crate::{
    foundation::{
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        motion::{press_tilt, transition_colors},
        shorthand::ButtonVariant,
        typography,
    },
    kernel::{LiveTileUpdate, NotificationItem, active_kernel, use_app_kernel},
    theme::{WpThemeHandle, scoped_theme},
    tokens,
    ui::{
        actions::button,
        contract_pickers::{PickerFileEntry, SharePayload, file_open_picker, share_picker},
        fields::input,
        shells::{app_bar_button, application_bar, pivot, pivot_item},
    },
};

// ============================================================================
// OutlookMailApp
// ============================================================================

/// Props of [`OutlookMailApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OutlookMailAppProps {
    /// Optional initial Pivot tab (`"all"`, `"unread"`, `"flagged"`, `"sent"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`OutlookMailApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OutlookMailAppEvent {
    /// Emitted when the user requests to close Outlook Mail.
    Close,
}

#[derive(Clone, Debug, PartialEq)]
struct MailMessage {
    id: SharedString,
    from: SharedString,
    to: SharedString,
    subject: SharedString,
    preview: SharedString,
    body: SharedString,
    time: SharedString,
    unread: bool,
    flagged: bool,
    archived: bool,
    sent: bool,
    attachments: Vec<SharedString>,
}

fn default_emails() -> Vec<MailMessage> {
    vec![
        MailMessage {
            id: "mail-1".into(),
            from: "Elena Vance".into(),
            to: "Me".into(),
            subject: "Project Metro design review".into(),
            preview: "Design review starts at 2:00 PM in Studio B".into(),
            body: "Hi team,\n\nDesign review starts at 2:00 PM in Studio B / Redmond. Please review the updated Live Tile and Action Center transition cadence beforehand.".into(),
            time: "11:20 AM".into(),
            unread: true,
            flagged: true,
            archived: false,
            sent: false,
            attachments: vec!["Quarterly Review.wdoc".into()],
        },
        MailMessage {
            id: "mail-2".into(),
            from: "Alex Rivera".into(),
            to: "Me".into(),
            subject: "Lumia 930 Camera Roll samples".into(),
            preview: "Uploaded the raw DNG frames from Pike Place".into(),
            body: "Hey,\n\nUploaded the new sunset frames from Pike Place Market to /Pictures/Camera Roll/. Let me know which crop works best for the Lock Screen.".into(),
            time: "09:45 AM".into(),
            unread: true,
            flagged: false,
            archived: false,
            sent: false,
            attachments: Vec::new(),
        },
        MailMessage {
            id: "mail-3".into(),
            from: "Windows Phone Store".into(),
            to: "Me".into(),
            subject: "Windows Phone 8.1 Update 1 ready".into(),
            preview: "Live Folders, Cortana improvements, and One-Handed mode".into(),
            body: "Your device is running Windows Phone 8.1 Update 1 (OS 8.10.14219). Explore Live Folders on Start and Cortana voice reminders.".into(),
            time: "Yesterday".into(),
            unread: true,
            flagged: false,
            archived: false,
            sent: false,
            attachments: Vec::new(),
        },
        MailMessage {
            id: "mail-4".into(),
            from: "Chloe Zhang".into(),
            to: "Me".into(),
            subject: "Typography ramp notes".into(),
            preview: "72pt Panorama, 46pt Pivot, 24pt Title confirmed".into(),
            body: "Confirmed the final Metro type ramp across all built-in system apps with 24pt page margins and sharp 0px geometry.".into(),
            time: "Mon".into(),
            unread: false,
            flagged: true,
            archived: false,
            sent: false,
            attachments: Vec::new(),
        },
        MailMessage {
            id: "mail-5".into(),
            from: "Me".into(),
            to: "David Kim".into(),
            subject: "Re: Kernel lifecycle backstack".into(),
            preview: "AppKernel opener chain verified across all hubs".into(),
            body: "Verified that launching Phone -> People -> Messaging preserves the full WP8.1 opener backstack cleanly.".into(),
            time: "Sun".into(),
            unread: false,
            flagged: false,
            archived: false,
            sent: true,
            attachments: Vec::new(),
        },
    ]
}

fn mail_row(t: WpThemeHandle, msg: MailMessage, on_open: impl Fn(SharedString) + 'static) -> View {
    let mid = msg.id.clone();
    let is_unread = msg.unread;
    let is_flagged = msg.flagged;
    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(msg.subject.clone())
            .cursor_pointer()
            .w_full()
            .p(px(tokens::SPACE_3))
            .bg(move || t.surface())
            .border_l(px(tokens::ACCENT_BAR))
            .border_color(move || if is_unread { t.accent() } else { t.border() })
            .flex_row()
            .items_start()
            .gap(px(tokens::SPACE_3))
            .hover(move |s| s.bg(move || t.inset()))
            .active(|s| press_tilt(s, || false))
            .on_press(move || {
                play_sound(WpSound::Tap);
                on_open(mid.clone());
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
                        typography::subtitle(text(if msg.sent {
                            format!("To: {}", msg.to).into()
                        } else {
                            msg.from
                        }))
                        .font_weight(if is_unread {
                            FontWeight::BOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(move || {
                            if is_unread {
                                t.accent()
                            } else {
                                t.foreground()
                            }
                        })
                        .number_of_lines(1),
                    )
                    .child(
                        typography::caption(text(msg.time))
                            .tabular_nums()
                            .text_color(move || t.subtle()),
                    ),
            )
            .child(
                typography::body(text(msg.subject))
                    .font_weight(if is_unread {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .number_of_lines(1),
            )
            .child(
                typography::caption(text(msg.preview))
                    .text_color(move || t.subtle())
                    .number_of_lines(1),
            ),
    )
    .child(when(
        move || is_flagged,
        move || {
            icon(IconName::Flag)
                .size(px(14.0))
                .text_color(move || t.accent())
        },
    ))
}

/// Windows Phone 8.1 **Outlook Mail** application (`all`, `unread`, `flagged`, `sent`,
/// message reader, compose with `FileOpenPicker` & `SharePicker`, and `LiveTile` sync).
#[component]
pub fn OutlookMailApp(
    props: OutlookMailAppProps,
    cx: Scope<OutlookMailAppEvent>,
) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let _ver = kernel.use_version();
    let t = scoped_theme();

    let init_tab = props
        .initial_tab
        .get_untracked()
        .unwrap_or_else(|| SharedString::from("all"));
    let initial_pivot = match init_tab.as_ref() {
        "unread" | "flagged" | "sent" => init_tab.clone(),
        _ => SharedString::from("all"),
    };

    let emails = signal(default_emails());
    let selected_id = signal(None::<SharedString>);
    let compose_open = signal(false);
    let draft_to = signal(if init_tab.contains('@') {
        init_tab
    } else {
        SharedString::default()
    });
    let draft_subject = signal(SharedString::default());
    let draft_body = signal(SharedString::default());
    let draft_attachments = signal(Vec::<SharedString>::new());
    let file_picker_open = signal(false);
    let share_picker_open = signal(false);
    let share_payload = signal(SharePayload::default());
    let next_mail_seq = signal(50u32);

    let sync_outlook_tile = {
        let k = kernel.clone();
        move |list: &[MailMessage]| {
            let unread_msgs: Vec<&MailMessage> = list
                .iter()
                .filter(|m| !m.archived && !m.sent && m.unread)
                .collect();
            let count = unread_msgs.len() as u32;
            let mut upd = LiveTileUpdate::new();
            if count == 0 {
                upd.clear_count = true;
                upd.back_title = Some("Outlook Mail".into());
                upd.back_content = Some("No unread mail".into());
            } else {
                upd.count = Some(count);
                if let Some(first) = unread_msgs.first() {
                    upd.back_title = Some(first.from.clone());
                    upd.back_content = Some(first.subject.clone());
                }
            }
            k.push_tile_update("outlook", upd);
        }
    };

    let open_mail = {
        let sync = sync_outlook_tile.clone();
        move |mid: SharedString| {
            emails.update(|list| {
                if let Some(m) = list.iter_mut().find(|x| x.id == mid) {
                    m.unread = false;
                }
                sync(list);
            });
            selected_id.set(Some(mid));
        }
    };

    let k_send = kernel.clone();
    let k_share_ev = kernel.clone();

    let sync_flag = sync_outlook_tile.clone();
    let sync_read = sync_outlook_tile.clone();
    let sync_arch = sync_outlook_tile.clone();
    let sync_del = sync_outlook_tile.clone();
    let sync_send = sync_outlook_tile;

    view()
        .relative()
        .w_full()
        .h_full()
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(dynamic(move || {
            if compose_open.get() {
                let k_snd = k_send.clone();
                let sync_s = sync_send.clone();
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
                            .flex_col()
                            .gap(px(tokens::SPACE_1))
                            .child(
                                typography::kicker(text("OUTLOOK MAIL"))
                                    .text_color(move || t.accent()),
                            )
                            .child(typography::header(text("new email"))),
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
                                    .flex_col()
                                    .gap(px(tokens::SPACE_3))
                                    .py(px(tokens::SPACE_2))
                                    .child(typography::kicker(text("TO")))
                                    .child(
                                        input()
                                            .value(move || Some(draft_to.get()))
                                            .placeholder(Some("recipient@contoso.com".into()))
                                            .on_change(move |v: &SharedString| {
                                                draft_to.set(v.clone());
                                            }),
                                    )
                                    .child(typography::kicker(text("SUBJECT")))
                                    .child(
                                        input()
                                            .value(move || Some(draft_subject.get()))
                                            .placeholder(Some("Subject".into()))
                                            .on_change(move |v: &SharedString| {
                                                draft_subject.set(v.clone());
                                            }),
                                    )
                                    .child(typography::kicker(text("MESSAGE")))
                                    .child(
                                        input()
                                            .value(move || Some(draft_body.get()))
                                            .placeholder(Some("Write your email...".into()))
                                            .on_change(move |v: &SharedString| {
                                                draft_body.set(v.clone());
                                            }),
                                    )
                                    .child(when(
                                        move || draft_attachments.with(|a| !a.is_empty()),
                                        move || {
                                            view()
                                                .flex_row()
                                                .flex_wrap()
                                                .gap(px(tokens::SPACE_2))
                                                .children(draft_attachments.get().into_iter().map(
                                                    move |att| {
                                                        view()
                                                            .px(px(tokens::SPACE_2))
                                                            .py(px(tokens::SPACE_1))
                                                            .bg(move || t.surface())
                                                            .border_1()
                                                            .border_color(move || t.accent())
                                                            .flex_row()
                                                            .items_center()
                                                            .gap(px(tokens::SPACE_1))
                                                            .child(
                                                                icon(IconName::Attach)
                                                                    .size(px(12.0)),
                                                            )
                                                            .child(typography::caption(text(att)))
                                                    },
                                                ))
                                        },
                                    )),
                            ),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Send))
                                    .label("send")
                                    .on_press(move || {
                                        let to = draft_to.get_untracked();
                                        let subj = draft_subject.get_untracked();
                                        let body_txt = draft_body.get_untracked();
                                        let atts = draft_attachments.get_untracked();
                                        let seq = next_mail_seq.get_untracked();
                                        next_mail_seq.set(seq + 1);

                                        let final_subj: SharedString = if subj.trim().is_empty() {
                                            "(no subject)".into()
                                        } else {
                                            subj
                                        };
                                        let final_to: SharedString = if to.trim().is_empty() {
                                            "team@contoso.com".into()
                                        } else {
                                            to
                                        };

                                        emails.update(|list| {
                                            list.insert(
                                                0,
                                                MailMessage {
                                                    id: format!("mail-{seq}").into(),
                                                    from: "Me".into(),
                                                    to: final_to.clone(),
                                                    subject: final_subj.clone(),
                                                    preview: body_txt.clone(),
                                                    body: body_txt,
                                                    time: "Just now".into(),
                                                    unread: false,
                                                    flagged: false,
                                                    archived: false,
                                                    sent: true,
                                                    attachments: atts,
                                                },
                                            );
                                            sync_s(list);
                                        });
                                        play_sound(WpSound::Notify);
                                        trigger_haptic(WpHaptic::Success);
                                        k_snd.notify(
                                            NotificationItem::new(
                                                "",
                                                "outlook",
                                                format!("Sent to {final_to}"),
                                            )
                                            .body(final_subj)
                                            .icon(IconName::Mail),
                                        );
                                        draft_to.set(SharedString::default());
                                        draft_subject.set(SharedString::default());
                                        draft_body.set(SharedString::default());
                                        draft_attachments.set(Vec::new());
                                        compose_open.set(false);
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Attach))
                                    .label("attach")
                                    .on_press(move || {
                                        file_picker_open.set(true);
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("cancel")
                                    .on_press(move || compose_open.set(false)),
                            ),
                    )
                    .into_element()
            } else if let Some(mid) = selected_id.get()
                && let Some(mail) = emails.with(|l| l.iter().find(|x| x.id == mid).cloned())
            {
                let m_flag = mail.id.clone();
                let m_read = mail.id.clone();
                let m_arch = mail.id.clone();
                let m_del = mail.id.clone();
                let sf = sync_flag.clone();
                let sr = sync_read.clone();
                let sa = sync_arch.clone();
                let sd = sync_del.clone();

                let reply_to = mail.from.clone();
                let reply_subj = SharedString::from(format!("Re: {}", mail.subject));
                let share_title = mail.subject.clone();
                let share_body = mail.body.clone();

                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .child(
                        scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .px(px(tokens::SPACE_6))
                            .child(
                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_3))
                                    .py(px(tokens::SPACE_6))
                                    .child(
                                        typography::kicker(text("OUTLOOK MAIL"))
                                            .text_color(move || t.accent()),
                                    )
                                    .child(typography::title(text(mail.subject.clone())))
                                    .child(
                                        view()
                                            .p(px(tokens::SPACE_3))
                                            .bg(move || t.surface())
                                            .border_l(px(tokens::ACCENT_BAR))
                                            .border_color(move || t.accent())
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(typography::subtitle(text(format!(
                                                "From: {}",
                                                mail.from
                                            ))))
                                            .child(
                                                typography::caption(text(format!(
                                                    "To: {}  •  {}",
                                                    mail.to, mail.time
                                                )))
                                                .text_color(move || t.subtle()),
                                            ),
                                    )
                                    .child({
                                        let has_att = !mail.attachments.is_empty();
                                        let atts = mail.attachments.clone();
                                        when(
                                            move || has_att,
                                            move || {
                                                view()
                                                    .flex_row()
                                                    .flex_wrap()
                                                    .gap(px(tokens::SPACE_2))
                                                    .children(atts.clone().into_iter().map(
                                                        move |att| {
                                                            view()
                                                                .px(px(tokens::SPACE_2))
                                                                .py(px(tokens::SPACE_1))
                                                                .bg(move || t.surface())
                                                                .border_1()
                                                                .border_color(move || t.border())
                                                                .flex_row()
                                                                .items_center()
                                                                .gap(px(tokens::SPACE_1))
                                                                .child(
                                                                    icon(IconName::Attach)
                                                                        .size(px(12.0)),
                                                                )
                                                                .child(typography::caption(text(
                                                                    att,
                                                                )))
                                                        },
                                                    ))
                                            },
                                        )
                                    })
                                    .child(
                                        typography::body(text(mail.body.clone()))
                                            .text_color(move || t.foreground()),
                                    )
                                    .child(
                                        view()
                                            .pt(px(tokens::SPACE_3))
                                            .flex_row()
                                            .flex_wrap()
                                            .gap(px(tokens::SPACE_2))
                                            .child(
                                                button("reply")
                                                    .variant(ButtonVariant::Primary)
                                                    .icon(Some(IconName::Reply))
                                                    .on_press(move || {
                                                        draft_to.set(reply_to.clone());
                                                        draft_subject.set(reply_subj.clone());
                                                        draft_body.set(SharedString::default());
                                                        compose_open.set(true);
                                                    }),
                                            )
                                            .child(
                                                button(if mail.flagged {
                                                    "unflag"
                                                } else {
                                                    "flag"
                                                })
                                                .icon(Some(IconName::Flag))
                                                .on_press(move || {
                                                    emails.update(|l| {
                                                        if let Some(x) =
                                                            l.iter_mut().find(|x| x.id == m_flag)
                                                        {
                                                            x.flagged = !x.flagged;
                                                        }
                                                        sf(l);
                                                    });
                                                }),
                                            )
                                            .child(
                                                button("mark unread")
                                                    .icon(Some(IconName::Mail))
                                                    .on_press(move || {
                                                        emails.update(|l| {
                                                            if let Some(x) = l
                                                                .iter_mut()
                                                                .find(|x| x.id == m_read)
                                                            {
                                                                x.unread = true;
                                                            }
                                                            sr(l);
                                                        });
                                                        selected_id.set(None);
                                                    }),
                                            )
                                            .child(
                                                button("share")
                                                    .icon(Some(IconName::Share))
                                                    .on_press(move || {
                                                        let mut payload = SharePayload::default();
                                                        payload.title = share_title.clone();
                                                        payload.text = Some(share_body.clone());
                                                        payload.mime = Some("text/plain".into());
                                                        share_payload.set(payload);

                                                        share_picker_open.set(true);
                                                    }),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::ArrowLeft))
                                    .label("back")
                                    .on_press(move || selected_id.set(None)),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Archive))
                                    .label("archive")
                                    .on_press(move || {
                                        emails.update(|l| {
                                            if let Some(x) = l.iter_mut().find(|x| x.id == m_arch) {
                                                x.archived = true;
                                                x.unread = false;
                                            }
                                            sa(l);
                                        });
                                        selected_id.set(None);
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Delete))
                                    .label("delete")
                                    .on_press(move || {
                                        emails.update(|l| {
                                            l.retain(|x| x.id != m_del);
                                            sd(l);
                                        });
                                        selected_id.set(None);
                                    }),
                            ),
                    )
                    .into_element()
            } else {
                let oa = open_mail.clone();
                let ou = open_mail.clone();
                let of = open_mail.clone();
                let os = open_mail.clone();

                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .child(
                        pivot()
                            .title(Some(SharedString::from("OUTLOOK MAIL")))
                            .default_active(Some(initial_pivot.clone()))
                            .child(
                                pivot_item().header("all").value(Some("all".into())).child(
                                    scroll()
                                        .flex_1()
                                        .min_h(px(0.0))
                                        .w_full()
                                        .child(dynamic(move || {
                                            let oa = oa.clone();
                                            let items: Vec<MailMessage> = emails
                                                .get()
                                                .into_iter()
                                                .filter(|m| !m.archived && !m.sent)
                                                .collect();
                                            view()
                                                .w_full()
                                                .flex_col()
                                                .gap(px(tokens::SPACE_2))
                                                .pb(px(tokens::SPACE_6))
                                                .children(
                                                    items
                                                        .into_iter()
                                                        .map(move |m| mail_row(t, m, oa.clone())),
                                                )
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
                                                let ou = ou.clone();
                                                let items: Vec<MailMessage> = emails
                                                    .get()
                                                    .into_iter()
                                                    .filter(|m| !m.archived && !m.sent && m.unread)
                                                    .collect();
                                                if items.is_empty() {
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
                                                    .children(
                                                        items.into_iter().map(move |m| {
                                                            mail_row(t, m, ou.clone())
                                                        }),
                                                    )
                                                    .into_element()
                                            })),
                                    ),
                            )
                            .child(
                                pivot_item()
                                    .header("flagged")
                                    .value(Some("flagged".into()))
                                    .child(
                                        scroll()
                                            .flex_1()
                                            .min_h(px(0.0))
                                            .w_full()
                                            .child(dynamic(move || {
                                                let of = of.clone();
                                                let items: Vec<MailMessage> = emails
                                                    .get()
                                                    .into_iter()
                                                    .filter(|m| !m.archived && m.flagged)
                                                    .collect();
                                                view()
                                                    .w_full()
                                                    .flex_col()
                                                    .gap(px(tokens::SPACE_2))
                                                    .pb(px(tokens::SPACE_6))
                                                    .children(
                                                        items.into_iter().map(move |m| {
                                                            mail_row(t, m, of.clone())
                                                        }),
                                                    )
                                                    .into_element()
                                            })),
                                    ),
                            )
                            .child(
                                pivot_item()
                                    .header("sent")
                                    .value(Some("sent".into()))
                                    .child(
                                        scroll()
                                            .flex_1()
                                            .min_h(px(0.0))
                                            .w_full()
                                            .child(dynamic(move || {
                                                let os = os.clone();
                                                let items: Vec<MailMessage> = emails
                                                    .get()
                                                    .into_iter()
                                                    .filter(|m| m.sent)
                                                    .collect();
                                                view()
                                                    .w_full()
                                                    .flex_col()
                                                    .gap(px(tokens::SPACE_2))
                                                    .pb(px(tokens::SPACE_6))
                                                    .children(
                                                        items.into_iter().map(move |m| {
                                                            mail_row(t, m, os.clone())
                                                        }),
                                                    )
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
                                    .on_press(move || compose_open.set(true)),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("close")
                                    .on_press(move || cx.emit(OutlookMailAppEvent::Close)),
                            ),
                    )
                    .into_element()
            }
        }))
        .child(
            file_open_picker()
                .open(move || Some(file_picker_open.get()))
                .on_open_change(move |o: &bool| file_picker_open.set(*o))
                .on_pick(move |files: &Vec<PickerFileEntry>| {
                    draft_attachments.update(|list| {
                        for f in files {
                            if !list.contains(&f.name) {
                                list.push(f.name.clone());
                            }
                        }
                    });
                    file_picker_open.set(false);
                })
                .on_cancel(move || file_picker_open.set(false)),
        )
        .child(
            share_picker()
                .open(move || Some(share_picker_open.get()))
                .payload(move || share_payload.get())
                .on_open_change(move |o: &bool| share_picker_open.set(*o))
                .on_share_app(move |target_app: &SharedString| {
                    let p = share_payload.get_untracked();
                    k_share_ev.notify(
                        NotificationItem::new(
                            "",
                            target_app.clone(),
                            format!("Shared via {}", target_app),
                        )
                        .body(p.title)
                        .icon(IconName::Share),
                    );
                    share_picker_open.set(false);
                })
                .on_copy_text(move || share_picker_open.set(false))
                .on_save_to_device(move || share_picker_open.set(false))
                .on_cancel(move || share_picker_open.set(false)),
        )
}

// ============================================================================
// CalendarApp
// ============================================================================

/// Props of [`CalendarApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalendarAppProps {
    /// Optional initial Pivot tab (`"agenda"`, `"day"`, `"week"`, `"month"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`CalendarApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CalendarAppEvent {
    /// Emitted when the user requests to close Calendar.
    Close,
}

#[derive(Clone, Debug, PartialEq)]
struct CalendarEventEntry {
    id: SharedString,
    day: u32,
    hour: u32,
    title: SharedString,
    time_range: SharedString,
    location: SharedString,
    done: bool,
}

fn default_calendar_events() -> Vec<CalendarEventEntry> {
    vec![
        CalendarEventEntry {
            id: "ev-1".into(),
            day: 16,
            hour: 14,
            title: "Team Sync".into(),
            time_range: "2:00 PM - 3:00 PM".into(),
            location: "Studio B / Redmond".into(),
            done: false,
        },
        CalendarEventEntry {
            id: "ev-2".into(),
            day: 16,
            hour: 16,
            title: "Design Critique".into(),
            time_range: "4:30 PM - 5:15 PM".into(),
            location: "Building 92".into(),
            done: false,
        },
        CalendarEventEntry {
            id: "ev-3".into(),
            day: 17,
            hour: 9,
            title: "Coffee with Alex".into(),
            time_range: "9:30 AM - 10:15 AM".into(),
            location: "Pike Place Market".into(),
            done: false,
        },
        CalendarEventEntry {
            id: "ev-4".into(),
            day: 19,
            hour: 11,
            title: "WP8.1 Release Signoff".into(),
            time_range: "11:00 AM - 12:00 PM".into(),
            location: "Main Campus".into(),
            done: false,
        },
    ]
}

fn escape_json_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Windows Phone 8.1 **Calendar** application (`agenda`, `day`, `week`, `month`),
/// supporting appointment creation/toggling and publishing the next upcoming
/// event to the `"calendar"` [`LiveTileStore`](crate::kernel::LiveTileStore) and
/// VFS for [`LockScreen`](crate::ui::overlays::LockScreen).
#[component]
pub fn CalendarApp(props: CalendarAppProps, cx: Scope<CalendarAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let _ver = kernel.use_version();
    let t = scoped_theme();

    let init_tab = props
        .initial_tab
        .get_untracked()
        .unwrap_or_else(|| SharedString::from("agenda"));
    let initial_pivot = match init_tab.as_ref() {
        "day" | "week" | "month" => init_tab,
        _ => SharedString::from("agenda"),
    };

    let events = signal(default_calendar_events());
    let selected_day = signal(16u32);
    let add_open = signal(false);
    let draft_title = signal(SharedString::default());
    let draft_time = signal(SharedString::from("3:30 PM - 4:00 PM"));
    let draft_location = signal(SharedString::from("Redmond"));
    let next_ev_seq = signal(20u32);

    let publish_next_event = {
        let k = kernel.clone();
        move |list: &[CalendarEventEntry]| {
            let upcoming: Vec<&CalendarEventEntry> = list.iter().filter(|e| !e.done).collect();
            let count = upcoming.len() as u32;
            let mut upd = LiveTileUpdate::new();
            if let Some(next) = upcoming.first() {
                upd.subtitle = Some(format!("{} {}", next.title, next.time_range).into());
                upd.back_title = Some(next.time_range.clone());
                upd.back_content = Some(next.location.clone());
                upd.count = Some(count);
                let json = format!(
                    "{{\"calendar_title\":\"{}\",\"calendar_time\":\"{}\",\"calendar_location\":\"{}\"}}",
                    escape_json_str(&next.title),
                    escape_json_str(&next.time_range),
                    escape_json_str(&next.location)
                );
                let _ = k.vfs().write_text(
                    "/Documents/CalendarNext.json",
                    Some("application/json"),
                    &json,
                );
            } else {
                upd.clear_count = true;
                upd.subtitle = Some("No upcoming events".into());
                upd.back_title = Some("Calendar".into());
                upd.back_content = Some("Free for the rest of the day".into());
                let _ = k.vfs().write_text(
                    "/Documents/CalendarNext.json",
                    Some("application/json"),
                    "{}",
                );
            }
            k.push_tile_update("calendar", upd);
        }
    };

    events.with_untracked(|list| publish_next_event(list));
    let pub_toggle = publish_next_event.clone();
    let pub_add = publish_next_event;

    view()
        .relative()
        .w_full()
        .h_full()
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(dynamic(move || {
            if add_open.get() {
                let pa = pub_add.clone();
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
                            .flex_col()
                            .gap(px(tokens::SPACE_1))
                            .child(
                                typography::kicker(text("CALENDAR")).text_color(move || t.accent()),
                            )
                            .child(typography::header(text("new appointment"))),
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
                                    .flex_col()
                                    .gap(px(tokens::SPACE_3))
                                    .py(px(tokens::SPACE_2))
                                    .child(typography::kicker(text("SUBJECT")))
                                    .child(
                                        input()
                                            .value(move || Some(draft_title.get()))
                                            .placeholder(Some("Meeting or reminder".into()))
                                            .on_change(move |v: &SharedString| {
                                                draft_title.set(v.clone());
                                            }),
                                    )
                                    .child(typography::kicker(text("TIME")))
                                    .child(
                                        input()
                                            .value(move || Some(draft_time.get()))
                                            .placeholder(Some("3:30 PM - 4:00 PM".into()))
                                            .on_change(move |v: &SharedString| {
                                                draft_time.set(v.clone());
                                            }),
                                    )
                                    .child(typography::kicker(text("LOCATION")))
                                    .child(
                                        input()
                                            .value(move || Some(draft_location.get()))
                                            .placeholder(Some("Studio B / Redmond".into()))
                                            .on_change(move |v: &SharedString| {
                                                draft_location.set(v.clone());
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Save))
                                    .label("save")
                                    .on_press(move || {
                                        let title = draft_title.get_untracked().trim().to_string();
                                        if title.is_empty() {
                                            return;
                                        }
                                        let time_range = draft_time.get_untracked();
                                        let location = draft_location.get_untracked();
                                        let seq = next_ev_seq.get_untracked();
                                        next_ev_seq.set(seq + 1);
                                        let day = selected_day.get_untracked();
                                        events.update(|list| {
                                            list.insert(
                                                0,
                                                CalendarEventEntry {
                                                    id: format!("ev-{seq}").into(),
                                                    day,
                                                    hour: 15,
                                                    title: SharedString::from(title),
                                                    time_range,
                                                    location,
                                                    done: false,
                                                },
                                            );
                                            pa(list);
                                        });
                                        play_sound(WpSound::Tap);
                                        trigger_haptic(WpHaptic::Success);
                                        draft_title.set(SharedString::default());
                                        add_open.set(false);
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("cancel")
                                    .on_press(move || add_open.set(false)),
                            ),
                    )
                    .into_element()
            } else {
                let pt = pub_toggle.clone();
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .child(
                        pivot()
                            .title(Some(SharedString::from("CALENDAR")))
                            .default_active(Some(initial_pivot.clone()))
                            .child(
                                pivot_item()
                                    .header("agenda")
                                    .value(Some("agenda".into()))
                                    .child(
                                        scroll()
                                            .flex_1()
                                            .min_h(px(0.0))
                                            .w_full()
                                            .child(dynamic(move || {
                                                let list = events.get();
                                                let pt = pt.clone();
                                                view()
                                                    .w_full()
                                                    .flex_col()
                                                    .gap(px(tokens::SPACE_2))
                                                    .pb(px(tokens::SPACE_6))
                                                    .children(list.into_iter().map(move |ev| {
                                                        let eid = ev.id.clone();
                                                        let pt = pt.clone();
                                                        let done = ev.done;
                                                        transition_colors(
                                                            view()
                                                                .role(AccessibilityRole::Button)
                                                                .label(ev.title.clone())
                                                                .cursor_pointer()
                                                                .w_full()
                                                                .p(px(tokens::SPACE_3))
                                                                .bg(move || t.surface())
                                                                .border_l(px(tokens::ACCENT_BAR))
                                                                .border_color(move || {
                                                                    if done {
                                                                        t.border()
                                                                    } else {
                                                                        t.accent()
                                                                    }
                                                                })
                                                                .flex_row()
                                                                .items_center()
                                                                .gap(px(tokens::SPACE_3))
                                                                .hover(move |s| {
                                                                    s.bg(move || t.inset())
                                                                })
                                                                .on_press(move || {
                                                                    play_sound(WpSound::Tap);
                                                                    events.update(|l| {
                                                                        if let Some(x) = l
                                                                            .iter_mut()
                                                                            .find(|x| x.id == eid)
                                                                        {
                                                                            x.done = !x.done;
                                                                        }
                                                                        pt(l);
                                                                    });
                                                                }),
                                                        )
                                                        .child(
                                                            view()
                                                                .size(px(40.0))
                                                                .bg(move || {
                                                                    if done {
                                                                        t.inset()
                                                                    } else {
                                                                        t.accent()
                                                                    }
                                                                })
                                                                .flex_col()
                                                                .items_center()
                                                                .justify_center()
                                                                .child(
                                                                    typography::subtitle(text(
                                                                        format!("{}", ev.day),
                                                                    ))
                                                                    .tabular_nums()
                                                                    .text_color(move || {
                                                                        if done {
                                                                            t.subtle()
                                                                        } else {
                                                                            t.on_accent()
                                                                        }
                                                                    }),
                                                                ),
                                                        )
                                                        .child(
                                                            view()
                                                                .flex_1()
                                                                .min_w(px(0.0))
                                                                .flex_col()
                                                                .gap(px(2.0))
                                                                .child(
                                                                    typography::title(text(
                                                                        ev.title,
                                                                    ))
                                                                    .text_color(move || {
                                                                        if done {
                                                                            t.subtle()
                                                                        } else {
                                                                            t.foreground()
                                                                        }
                                                                    })
                                                                    .number_of_lines(1),
                                                                )
                                                                .child(
                                                                    typography::caption(text(
                                                                        format!(
                                                                            "{}  •  {}",
                                                                            ev.time_range,
                                                                            ev.location
                                                                        ),
                                                                    ))
                                                                    .text_color(move || t.subtle()),
                                                                ),
                                                        )
                                                        .child(when(
                                                            move || done,
                                                            move || {
                                                                icon(IconName::Check)
                                                                    .size(px(16.0))
                                                                    .text_color(move || t.accent())
                                                            },
                                                        ))
                                                    }))
                                                    .into_element()
                                            })),
                                    ),
                            )
                            .child(
                                pivot_item().header("day").value(Some("day".into())).child(
                                    scroll()
                                        .flex_1()
                                        .min_h(px(0.0))
                                        .w_full()
                                        .child(dynamic(move || {
                                            let day = selected_day.get();
                                            let day_events: Vec<CalendarEventEntry> = events
                                                .get()
                                                .into_iter()
                                                .filter(|e| e.day == day)
                                                .collect();
                                            view()
                                                .w_full()
                                                .flex_col()
                                                .gap(px(tokens::SPACE_1))
                                                .pb(px(tokens::SPACE_6))
                                                .child(
                                                    typography::kicker(text(format!(
                                                        "DEC {day} SCHEDULE"
                                                    )))
                                                    .text_color(move || t.accent()),
                                                )
                                                .children((8u32..=19u32).map(move |hr| {
                                                    let matched = day_events
                                                        .iter()
                                                        .find(|e| e.hour == hr)
                                                        .cloned();
                                                    view()
                                                        .w_full()
                                                        .min_h(px(42.0))
                                                        .border_b_1()
                                                        .border_color(move || t.border())
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(tokens::SPACE_3))
                                                        .child(
                                                            typography::caption(text(format!(
                                                                "{hr:02}:00"
                                                            )))
                                                            .w(px(46.0))
                                                            .tabular_nums()
                                                            .text_color(move || t.subtle()),
                                                        )
                                                        .child(match matched {
                                                            Some(ev) => view()
                                                                .flex_1()
                                                                .p(px(tokens::SPACE_2))
                                                                .bg(move || t.accent())
                                                                .child(
                                                                    typography::body(text(
                                                                        format!(
                                                                            "{} ({})",
                                                                            ev.title, ev.location
                                                                        ),
                                                                    ))
                                                                    .text_color(move || {
                                                                        t.on_accent()
                                                                    }),
                                                                )
                                                                .into_element(),
                                                            None => view().flex_1().into_element(),
                                                        })
                                                }))
                                                .into_element()
                                        })),
                                ),
                            )
                            .child(
                                pivot_item()
                                    .header("week")
                                    .value(Some("week".into()))
                                    .child(
                                        scroll()
                                            .flex_1()
                                            .min_h(px(0.0))
                                            .w_full()
                                            .child(dynamic(move || {
                                                let evs = events.get();
                                                view()
                                                    .w_full()
                                                    .flex_col()
                                                    .gap(px(tokens::SPACE_2))
                                                    .pb(px(tokens::SPACE_6))
                                                    .children(
                                                        [
                                                            ("Mon 15", 15u32),
                                                            ("Tue 16", 16),
                                                            ("Wed 17", 17),
                                                            ("Thu 18", 18),
                                                            ("Fri 19", 19),
                                                            ("Sat 20", 20),
                                                            ("Sun 21", 21),
                                                        ]
                                                        .into_iter()
                                                        .map(move |(label, d)| {
                                                            let count = evs
                                                                .iter()
                                                                .filter(|e| e.day == d && !e.done)
                                                                .count();
                                                            let is_sel =
                                                                move || selected_day.get() == d;
                                                            view()
                                                                .role(AccessibilityRole::Button)
                                                                .label(label)
                                                                .cursor_pointer()
                                                                .p(px(tokens::SPACE_3))
                                                                .bg(move || {
                                                                    if is_sel() {
                                                                        t.accent().opacity(0.18)
                                                                    } else {
                                                                        t.surface()
                                                                    }
                                                                })
                                                                .border_2()
                                                                .border_color(move || {
                                                                    if is_sel() {
                                                                        t.accent()
                                                                    } else {
                                                                        t.border()
                                                                    }
                                                                })
                                                                .flex_row()
                                                                .items_center()
                                                                .justify_between()
                                                                .on_press(move || {
                                                                    selected_day.set(d);
                                                                })
                                                                .child(typography::subtitle(text(
                                                                    label,
                                                                )))
                                                                .child(
                                                                    typography::caption(text(
                                                                        format!(
                                                                            "{count} appointments"
                                                                        ),
                                                                    ))
                                                                    .tabular_nums()
                                                                    .text_color(move || t.accent()),
                                                                )
                                                        }),
                                                    )
                                                    .into_element()
                                            })),
                                    ),
                            )
                            .child(
                                pivot_item()
                                    .header("month")
                                    .value(Some("month".into()))
                                    .child(
                                        scroll()
                                            .flex_1()
                                            .min_h(px(0.0))
                                            .w_full()
                                            .child(dynamic(move || {
                                                let evs = events.get();
                                                view()
                                                    .w_full()
                                                    .flex_col()
                                                    .gap(px(tokens::SPACE_3))
                                                    .pb(px(tokens::SPACE_6))
                                                    .child(
                                                        typography::kicker(text("DECEMBER 2026"))
                                                            .text_color(move || t.accent()),
                                                    )
                                                    .child(
                                                        view()
                                                            .grid()
                                                            .grid_cols(7)
                                                            .gap(px(tokens::SPACE_1))
                                                            .children((1u32..=31u32).map(
                                                                move |day| {
                                                                    let has_ev =
                                                                        evs.iter().any(|e| {
                                                                            e.day == day && !e.done
                                                                        });
                                                                    let is_sel = move || {
                                                                        selected_day.get() == day
                                                                    };
                                                                    view()
                                                                    .role(AccessibilityRole::Button)
                                                                    .label(format!("Dec {day}"))
                                                                    .cursor_pointer()
                                                                    .h(px(44.0))
                                                                    .bg(move || {
                                                                        if is_sel() {
                                                                            t.accent()
                                                                        } else if has_ev {
                                                                            t.surface()
                                                                        } else {
                                                                            t.background()
                                                                        }
                                                                    })
                                                                    .border_1()
                                                                    .border_color(move || {
                                                                        if has_ev || is_sel() {
                                                                            t.accent()
                                                                        } else {
                                                                            t.border()
                                                                        }
                                                                    })
                                                                    .flex_col()
                                                                    .items_center()
                                                                    .justify_center()
                                                                    .on_press(move || {
                                                                        selected_day.set(day);
                                                                    })
                                                                    .child(
                                                                        typography::body(text(
                                                                            format!("{day}"),
                                                                        ))
                                                                        .tabular_nums()
                                                                        .text_color(move || {
                                                                            if is_sel() {
                                                                                t.on_accent()
                                                                            } else {
                                                                                t.foreground()
                                                                            }
                                                                        }),
                                                                    )
                                                                },
                                                            )),
                                                    )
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
                                    .on_press(move || add_open.set(true)),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("close")
                                    .on_press(move || cx.emit(CalendarAppEvent::Close)),
                            ),
                    )
                    .into_element()
            }
        }))
}

/// Registers [`OutlookMailApp`] and [`CalendarApp`] in the `nsh-wpui` component registry.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<OutlookMailApp>()
        .register::<CalendarApp>();
}
