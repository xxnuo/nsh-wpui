//! Windows Phone 8.1 **People** hub (`PeopleApp`): Panorama (`all` A–Z
//! `JumpList`, `recent`, `what's new`, `rooms`), contact detail view, add/edit
//! contact form, direct Call / Message / Mail actions, and Pin to Start Live Tile.

use std::collections::BTreeMap;

use nsh_core::prelude::*;

use crate::{
    foundation::{
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        motion::{press_tilt, transition_colors},
        shorthand::ButtonVariant,
        typography,
    },
    kernel::{ActiveCallInfo, active_kernel, use_app_kernel},
    theme::{ThemeMode, WpAccent, WpThemeHandle, scoped_theme},
    tokens,
    ui::{
        actions::button,
        fields::input,
        shells::{
            StartTileItem, StartTileSize, app_bar_button, application_bar, panorama,
            panorama_section,
        },
        tiles_data::{jump_list, jump_list_group},
    },
};

/// Props of [`PeopleApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PeopleAppProps {
    /// Optional initial Panorama section (`"all"`, `"recent"`, `"what's new"`, `"rooms"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`PeopleApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PeopleAppEvent {
    /// Emitted when the user requests to close People.
    Close,
}

#[derive(Clone, Debug, PartialEq)]
struct ContactEntry {
    id: SharedString,
    name: SharedString,
    phone: SharedString,
    email: SharedString,
    company: SharedString,
    status: SharedString,
    recent: bool,
    accent: WpAccent,
}

impl ContactEntry {
    fn initials(&self) -> String {
        self.name
            .split_whitespace()
            .filter_map(|part| part.chars().next())
            .take(2)
            .collect::<String>()
            .to_uppercase()
    }

    fn group_letter(&self) -> SharedString {
        match self.name.trim().chars().next() {
            Some(c) if c.is_ascii_alphabetic() => c.to_ascii_lowercase().to_string().into(),
            _ => SharedString::from("#"),
        }
    }
}

fn default_contacts() -> Vec<ContactEntry> {
    vec![
        ContactEntry {
            id: "c-alex".into(),
            name: "Alex Rivera".into(),
            phone: "+1 206 555 0148".into(),
            email: "alex.rivera@contoso.com".into(),
            company: "Design Studio • Lead".into(),
            status: "Grabbing coffee near Pike Place".into(),
            recent: true,
            accent: WpAccent::Cyan,
        },
        ContactEntry {
            id: "c-ben".into(),
            name: "Ben Carter".into(),
            phone: "+1 425 555 0192".into(),
            email: "ben.carter@contoso.com".into(),
            company: "Surface Hardware".into(),
            status: "Testing Lumia 930 optics".into(),
            recent: false,
            accent: WpAccent::Cobalt,
        },
        ContactEntry {
            id: "c-chloe".into(),
            name: "Chloe Zhang".into(),
            phone: "+1 206 555 0117".into(),
            email: "chloe.zhang@fabrikam.io".into(),
            company: "Metro Typography".into(),
            status: "Refining Pivot header cadence".into(),
            recent: true,
            accent: WpAccent::Magenta,
        },
        ContactEntry {
            id: "c-david".into(),
            name: "David Kim".into(),
            phone: "+1 425 555 0164".into(),
            email: "david.kim@contoso.com".into(),
            company: "Kernel Engineering".into(),
            status: "Available".into(),
            recent: false,
            accent: WpAccent::Emerald,
        },
        ContactEntry {
            id: "c-elena".into(),
            name: "Elena Vance".into(),
            phone: "+1 206 555 0175".into(),
            email: "elena.vance@contoso.com".into(),
            company: "Program Management".into(),
            status: "In Studio B for Team Sync".into(),
            recent: true,
            accent: WpAccent::Orange,
        },
        ContactEntry {
            id: "c-hannah".into(),
            name: "Hannah Abbott".into(),
            phone: "+1 206 555 0133".into(),
            email: "hannah@northwind.org".into(),
            company: "Northwind".into(),
            status: "At Sea-Tac terminal C".into(),
            recent: false,
            accent: WpAccent::Teal,
        },
        ContactEntry {
            id: "c-liam".into(),
            name: "Liam O'Connor".into(),
            phone: "+1 425 555 0181".into(),
            email: "liam@adventureworks.com".into(),
            company: "Audio & DSP".into(),
            status: "Listening to Zune Mix".into(),
            recent: false,
            accent: WpAccent::Violet,
        },
        ContactEntry {
            id: "c-maya".into(),
            name: "Maya Patel".into(),
            phone: "+1 206 555 0159".into(),
            email: "maya.patel@contoso.com".into(),
            company: "Maps & Transit".into(),
            status: "Ferry arriving in 10 mins".into(),
            recent: true,
            accent: WpAccent::Green,
        },
        ContactEntry {
            id: "c-olivia".into(),
            name: "Olivia Grant".into(),
            phone: "+1 425 555 0126".into(),
            email: "olivia.grant@contoso.com".into(),
            company: "Store Partnerships".into(),
            status: "Out of office until Monday".into(),
            recent: false,
            accent: WpAccent::Amber,
        },
    ]
}

#[derive(Clone)]
struct FeedPost {
    author: &'static str,
    network: &'static str,
    time: &'static str,
    body: &'static str,
}

const WHATS_NEW_FEED: &[FeedPost] = &[
    FeedPost {
        author: "Alex Rivera",
        network: "People Feed",
        time: "12m ago",
        body: "Uploaded 4 new shots to Camera Roll from Pike Place Market.",
    },
    FeedPost {
        author: "Elena Vance",
        network: "Contoso Yammer",
        time: "45m ago",
        body: "Reminder: Project Metro design review starts at 2:00 PM in Studio B.",
    },
    FeedPost {
        author: "Chloe Zhang",
        network: "People Feed",
        time: "2h ago",
        body: "Loving the crisp 6-column transparent Start tiles on WP8.1.",
    },
    FeedPost {
        author: "Maya Patel",
        network: "Rooms",
        time: "4h ago",
        body: "Shared weekend hiking route on Maps.",
    },
];

#[derive(Clone)]
struct RoomCard {
    name: &'static str,
    members: &'static str,
    activity: &'static str,
    icon: IconName,
}

const ROOMS: &[RoomCard] = &[
    RoomCard {
        name: "Family Room",
        members: "4 members",
        activity: "Shared calendar & weekend grocery note",
        icon: IconName::Home,
    },
    RoomCard {
        name: "Project Metro",
        members: "7 members",
        activity: "Design review deck posted 15m ago",
        icon: IconName::People,
    },
    RoomCard {
        name: "Weekend Crew",
        members: "5 members",
        activity: "Alex: Coffee near Pike Place at 10?",
        icon: IconName::Star,
    },
];

fn contact_row(
    t: WpThemeHandle,
    contact: ContactEntry,
    on_select: impl Fn(ContactEntry) + 'static,
) -> View {
    let initials = contact.initials();
    let c_clone = contact.clone();
    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(contact.name.clone())
            .focusable(true)
            .cursor_pointer()
            .w_full()
            .min_h(px(56.0))
            .py(px(tokens::SPACE_2))
            .flex_row()
            .items_center()
            .gap(px(tokens::SPACE_3))
            .hover(move |s| s.bg(move || t.surface()))
            .active(|s| press_tilt(s, || false))
            .on_press(move || {
                play_sound(WpSound::Tap);
                trigger_haptic(WpHaptic::Light);
                on_select(c_clone.clone());
            }),
    )
    .child(
        view()
            .size(px(44.0))
            .flex_shrink_0()
            .bg(move || t.accent())
            .flex_row()
            .items_center()
            .justify_center()
            .child(
                typography::subtitle(text(initials))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || t.on_accent()),
            ),
    )
    .child(
        view()
            .flex_1()
            .min_w(px(0.0))
            .flex_col()
            .gap(px(2.0))
            .child(
                typography::title(text(contact.name))
                    .text_color(move || t.foreground())
                    .number_of_lines(1),
            )
            .child(
                typography::caption(text(contact.status))
                    .text_color(move || t.subtle())
                    .number_of_lines(1),
            ),
    )
}

/// Windows Phone 8.1 **People** hub (`PeopleApp`).
#[component]
pub fn PeopleApp(props: PeopleAppProps, cx: Scope<PeopleAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let ver = kernel.use_version();
    let t = scoped_theme();

    let initial_section = match props.initial_tab.get_untracked().as_deref() {
        Some("recent") => 1,
        Some("what's new") | Some("whats-new") => 2,
        Some("rooms") => 3,
        _ => 0,
    };

    let contacts = signal(default_contacts());
    let search_query = signal(SharedString::default());
    let selected_contact_id = signal(None::<SharedString>);

    // Add/Edit form state
    let editor_open = signal(false);
    let editing_id = signal(None::<SharedString>);
    let draft_name = signal(SharedString::default());
    let draft_phone = signal(SharedString::default());
    let draft_email = signal(SharedString::default());
    let draft_company = signal(SharedString::default());
    let next_contact_seq = signal(100u32);

    let open_new_form = move || {
        editing_id.set(None);
        draft_name.set(SharedString::default());
        draft_phone.set(SharedString::default());
        draft_email.set(SharedString::default());
        draft_company.set(SharedString::default());
        editor_open.set(true);
    };

    let open_edit_form = move |c: &ContactEntry| {
        editing_id.set(Some(c.id.clone()));
        draft_name.set(c.name.clone());
        draft_phone.set(c.phone.clone());
        draft_email.set(c.email.clone());
        draft_company.set(c.company.clone());
        editor_open.set(true);
    };

    let k_detail = kernel.clone();
    let k_hub = kernel.clone();

    view()
        .relative()
        .w_full()
        .h_full()
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(dynamic(move || {
            if editor_open.get() {
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .child(
                        view()
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .pt(px(tokens::SPACE_6))
                            .pb(px(tokens::SPACE_3))
                            .flex_col()
                            .gap(px(tokens::SPACE_1))
                            .child(
                                typography::kicker(text("PEOPLE")).text_color(move || t.accent()),
                            )
                            .child(typography::header(text(move || {
                                if editing_id.get().is_some() {
                                    "edit contact"
                                } else {
                                    "new contact"
                                }
                            }))),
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
                                    .child(typography::kicker(text("NAME")))
                                    .child(
                                        input()
                                            .value(move || Some(draft_name.get()))
                                            .placeholder(Some("Full name".into()))
                                            .on_change(move |v: &SharedString| {
                                                draft_name.set(v.clone());
                                            }),
                                    )
                                    .child(typography::kicker(text("MOBILE PHONE")))
                                    .child(
                                        input()
                                            .value(move || Some(draft_phone.get()))
                                            .placeholder(Some("+1 206 555 0100".into()))
                                            .on_change(move |v: &SharedString| {
                                                draft_phone.set(v.clone());
                                            }),
                                    )
                                    .child(typography::kicker(text("EMAIL")))
                                    .child(
                                        input()
                                            .value(move || Some(draft_email.get()))
                                            .placeholder(Some("name@contoso.com".into()))
                                            .on_change(move |v: &SharedString| {
                                                draft_email.set(v.clone());
                                            }),
                                    )
                                    .child(typography::kicker(text("COMPANY / TITLE")))
                                    .child(
                                        input()
                                            .value(move || Some(draft_company.get()))
                                            .placeholder(Some("Company or role".into()))
                                            .on_change(move |v: &SharedString| {
                                                draft_company.set(v.clone());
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
                                        let name = draft_name.get_untracked().trim().to_string();
                                        if name.is_empty() {
                                            return;
                                        }
                                        let phone = draft_phone.get_untracked();
                                        let email = draft_email.get_untracked();
                                        let company = draft_company.get_untracked();
                                        if let Some(eid) = editing_id.get_untracked() {
                                            contacts.update(|list| {
                                                if let Some(c) =
                                                    list.iter_mut().find(|x| x.id == eid)
                                                {
                                                    c.name = SharedString::from(name);
                                                    c.phone = phone;
                                                    c.email = email;
                                                    c.company = company;
                                                }
                                            });
                                        } else {
                                            let seq = next_contact_seq.get_untracked();
                                            next_contact_seq.set(seq + 1);
                                            let new_id = SharedString::from(format!("c-{seq}"));
                                            contacts.update(|list| {
                                                list.push(ContactEntry {
                                                    id: new_id.clone(),
                                                    name: SharedString::from(name),
                                                    phone: if phone.is_empty() {
                                                        "+1 206 555 0100".into()
                                                    } else {
                                                        phone
                                                    },
                                                    email,
                                                    company: if company.is_empty() {
                                                        "Personal contact".into()
                                                    } else {
                                                        company
                                                    },
                                                    status: "Added on Lumia".into(),
                                                    recent: true,
                                                    accent: WpAccent::Cyan,
                                                });
                                            });
                                            selected_contact_id.set(Some(new_id));
                                        }
                                        play_sound(WpSound::Tap);
                                        trigger_haptic(WpHaptic::Success);
                                        editor_open.set(false);
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("cancel")
                                    .on_press(move || editor_open.set(false)),
                            ),
                    )
                    .into_element()
            } else if let Some(cid) = selected_contact_id.get()
                && let Some(contact) = contacts.with(|l| l.iter().find(|c| c.id == cid).cloned())
            {
                let k_call = k_detail.clone();
                let k_msg = k_detail.clone();
                let k_mail = k_detail.clone();
                let k_pin = k_detail.clone();
                let k_pin_state = k_detail.clone();
                let tile_id = SharedString::from(format!("contact-{}", contact.id));
                let tile_id_chk = tile_id.clone();

                let c_call = contact.clone();
                let c_msg = contact.clone();
                let c_mail = contact.clone();
                let c_pin = contact.clone();
                let c_edit = contact.clone();
                let cid_del = contact.id.clone();

                view()
                    .w_full()
                    .h_full()
                    .flex_col()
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
                                    .gap(px(tokens::SPACE_4))
                                    .py(px(tokens::SPACE_6))
                                    .child(
                                        typography::kicker(text("PROFILE"))
                                            .text_color(move || t.accent()),
                                    )
                                    .child(
                                        view()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(tokens::SPACE_4))
                                            .child(
                                                view()
                                                    .size(px(72.0))
                                                    .bg(move || t.accent())
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        typography::subheader(text(
                                                            contact.initials(),
                                                        ))
                                                        .text_color(move || t.on_accent()),
                                                    ),
                                            )
                                            .child(
                                                view()
                                                    .flex_1()
                                                    .min_w(px(0.0))
                                                    .flex_col()
                                                    .gap(px(2.0))
                                                    .child(typography::header(text(
                                                        contact.name.clone(),
                                                    )))
                                                    .child(
                                                        typography::body(text(
                                                            contact.company.clone(),
                                                        ))
                                                        .text_color(move || t.subtle()),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        view()
                                            .p(px(tokens::SPACE_3))
                                            .bg(move || t.surface())
                                            .border_l(px(tokens::ACCENT_BAR))
                                            .border_color(move || t.accent())
                                            .child(
                                                typography::body(text(contact.status.clone()))
                                                    .text_color(move || t.foreground()),
                                            ),
                                    )
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_3))
                                            .child(
                                                view()
                                                    .p(px(tokens::SPACE_3))
                                                    .bg(move || t.surface())
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(
                                                        view()
                                                            .flex_col()
                                                            .child(
                                                                typography::kicker(text(
                                                                    "CALL MOBILE",
                                                                ))
                                                                .text_color(move || t.accent()),
                                                            )
                                                            .child(
                                                                typography::subtitle(text(
                                                                    contact.phone.clone(),
                                                                ))
                                                                .tabular_nums(),
                                                            ),
                                                    )
                                                    .child(
                                                        button("call")
                                                            .variant(ButtonVariant::Primary)
                                                            .icon(Some(IconName::Phone))
                                                            .on_press(move || {
                                                                k_call.set_active_call(Some(
                                                                    ActiveCallInfo {
                                                                        caller_name: c_call
                                                                            .name
                                                                            .clone(),
                                                                        caller_number: c_call
                                                                            .phone
                                                                            .clone(),
                                                                        status: "dialing".into(),
                                                                        duration_seconds: 0,
                                                                        muted: false,
                                                                        speaker: false,
                                                                        on_hold: false,
                                                                        bluetooth: false,
                                                                    },
                                                                ));
                                                                let _ = k_call.launch(
                                                                    "phone",
                                                                    Some(c_call.phone.clone()),
                                                                );
                                                            }),
                                                    ),
                                            )
                                            .child(
                                                view()
                                                    .p(px(tokens::SPACE_3))
                                                    .bg(move || t.surface())
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(
                                                        view()
                                                            .flex_col()
                                                            .child(
                                                                typography::kicker(text("TEXT"))
                                                                    .text_color(move || t.accent()),
                                                            )
                                                            .child(typography::subtitle(text(
                                                                contact.phone.clone(),
                                                            ))),
                                                    )
                                                    .child(
                                                        button("message")
                                                            .icon(Some(IconName::Message))
                                                            .on_press(move || {
                                                                let _ = k_msg.launch(
                                                                    "messaging",
                                                                    Some(c_msg.name.clone()),
                                                                );
                                                            }),
                                                    ),
                                            )
                                            .child(
                                                view()
                                                    .p(px(tokens::SPACE_3))
                                                    .bg(move || t.surface())
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(
                                                        view()
                                                            .flex_1()
                                                            .min_w(px(0.0))
                                                            .flex_col()
                                                            .child(
                                                                typography::kicker(text("EMAIL"))
                                                                    .text_color(move || t.accent()),
                                                            )
                                                            .child(
                                                                typography::body(text(
                                                                    contact.email.clone(),
                                                                ))
                                                                .number_of_lines(1),
                                                            ),
                                                    )
                                                    .child(
                                                        button("mail")
                                                            .icon(Some(IconName::Mail))
                                                            .on_press(move || {
                                                                let _ = k_mail.launch(
                                                                    "outlook",
                                                                    Some(c_mail.email.clone()),
                                                                );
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
                                    .icon(Some(IconName::ArrowLeft))
                                    .label("back")
                                    .on_press(move || selected_contact_id.set(None)),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Pin))
                                    .label(move || {
                                        let _ = ver.get();
                                        if k_pin_state.tiles().is_pinned(&tile_id_chk) {
                                            SharedString::from("unpin")
                                        } else {
                                            SharedString::from("pin to start")
                                        }
                                    })
                                    .on_press(move || {
                                        if k_pin.tiles().is_pinned(&tile_id) {
                                            k_pin.tiles().unpin(&tile_id);
                                        } else {
                                            let tile = StartTileItem::new(
                                                tile_id.clone(),
                                                c_pin.name.clone(),
                                            )
                                            .size(StartTileSize::Small)
                                            .icon(IconName::User)
                                            .accent(c_pin.accent)
                                            .subtitle(c_pin.status.clone());
                                            k_pin.tiles().pin(tile);
                                        }
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Edit))
                                    .label("edit")
                                    .on_press(move || open_edit_form(&c_edit)),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Delete))
                                    .label("delete")
                                    .on_press(move || {
                                        contacts.update(|l| l.retain(|x| x.id != cid_del));
                                        selected_contact_id.set(None);
                                    }),
                            ),
                    )
                    .into_element()
            } else {
                let k_rec = k_hub.clone();
                let k_rooms = k_hub.clone();
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .child(
                        panorama()
                            .title("people")
                            .default_active(initial_section)
                            .child(
                                panorama_section().header("all").child(
                                    view()
                                        .w_full()
                                        .flex_1()
                                        .min_h(px(360.0))
                                        .flex_col()
                                        .gap(px(tokens::SPACE_3))
                                        .child(
                                            view()
                                                .w_full()
                                                .h(px(44.0))
                                                .px(px(tokens::SPACE_3))
                                                .bg(move || t.surface())
                                                .border_2()
                                                .border_color(move || t.control_border())
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_2))
                                                .child(
                                                    icon(IconName::Search)
                                                        .size(px(18.0))
                                                        .text_color(move || t.subtle()),
                                                )
                                                .child(
                                                    nsh_core::element::input()
                                                        .flex_1()
                                                        .min_w(px(0.0))
                                                        .value(move || {
                                                            search_query.get().to_string()
                                                        })
                                                        .placeholder("search contacts")
                                                        .text_color(move || t.foreground())
                                                        .placeholder_color(move || match t.mode() {
                                                            ThemeMode::Dark => t.subtle().dark,
                                                            ThemeMode::Light => t.subtle().light,
                                                        })
                                                        .on_change(move |q: &str| {
                                                            search_query
                                                                .set(SharedString::from(q.to_owned()));
                                                        }),
                                                )
                                                .child(when(
                                                    move || !search_query.get().is_empty(),
                                                    move || {
                                                        view()
                                                            .role(AccessibilityRole::Button)
                                                            .label("Clear search")
                                                            .cursor_pointer()
                                                            .p(px(tokens::SPACE_1))
                                                            .on_press(move || {
                                                                search_query
                                                                    .set(SharedString::default());
                                                            })
                                                            .child(
                                                                icon(IconName::Close)
                                                                    .size(px(14.0))
                                                                    .text_color(move || {
                                                                        t.foreground()
                                                                    }),
                                                            )
                                                    },
                                                )),
                                        )
                                        .child(
                                            view()
                                                .w_full()
                                                .flex_1()
                                                .h(px(400.0))
                                                .min_h(px(320.0))
                                                .flex_col()
                                                .child(dynamic(move || {
                                                    let q =
                                                        search_query.get().trim().to_lowercase();
                                                    let mut filtered: Vec<ContactEntry> = contacts
                                                        .get()
                                                        .into_iter()
                                                        .filter(|c| {
                                                            q.is_empty()
                                                                || c.name
                                                                    .to_lowercase()
                                                                    .contains(&q)
                                                                || c.company
                                                                    .to_lowercase()
                                                                    .contains(&q)
                                                        })
                                                        .collect();
                                                    filtered.sort_by(|a, b| {
                                                        a.name
                                                            .to_lowercase()
                                                            .cmp(&b.name.to_lowercase())
                                                    });
                                                    let mut groups: BTreeMap<
                                                        String,
                                                        Vec<ContactEntry>,
                                                    > = BTreeMap::new();
                                                    for c in filtered {
                                                        groups
                                                            .entry(c.group_letter().to_string())
                                                            .or_default()
                                                            .push(c);
                                                    }
                                                    if groups.is_empty() {
                                                        return view()
                                                            .py(px(tokens::SPACE_4))
                                                            .child(
                                                                typography::body(text(
                                                                    "no contacts match",
                                                                ))
                                                                .text_color(move || t.subtle()),
                                                            )
                                                            .into_element();
                                                    }
                                                    jump_list()
                                                        .children(groups.into_iter().map(
                                                            move |(letter, list)| {
                                                                jump_list_group()
                                                                    .letter(SharedString::from(
                                                                        letter,
                                                                    ))
                                                                    .children(
                                                                        list.into_iter().map(
                                                                            move |c| {
                                                                                contact_row(
                                                                                    t,
                                                                                    c,
                                                                                    move |sel| {
                                                                                        selected_contact_id
                                                                                            .set(Some(
                                                                                                sel.id,
                                                                                            ));
                                                                                    },
                                                                                )
                                                                            },
                                                                        ),
                                                                    )
                                                            },
                                                        ))
                                                        .into_element()
                                                })),
                                        ),
                                ),
                            )
                            .child(
                                panorama_section().header("recent").child(dynamic(move || {
                                    let k_rec = k_rec.clone();
                                    let recent_list: Vec<ContactEntry> = contacts
                                        .get()
                                        .into_iter()
                                        .filter(|c| c.recent)
                                        .collect();
                                    if recent_list.is_empty() {
                                        return view()
                                            .py(px(tokens::SPACE_4))
                                            .child(
                                                typography::body(text("no recent contacts"))
                                                    .text_color(move || t.subtle()),
                                            )
                                            .into_element();
                                    }
                                    view()
                                        .flex_col()
                                        .gap(px(tokens::SPACE_2))
                                        .children(recent_list.into_iter().map(move |c| {
                                            let k_c = k_rec.clone();
                                            let c_call = c.clone();
                                            view()
                                                .p(px(tokens::SPACE_2))
                                                .bg(move || t.surface())
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(tokens::SPACE_2))
                                                .child(view().flex_1().min_w(px(0.0)).child(
                                                    contact_row(t, c, move |sel| {
                                                        selected_contact_id.set(Some(sel.id));
                                                    }),
                                                ))
                                                .child(
                                                    button("call")
                                                        .icon(Some(IconName::Phone))
                                                        .on_press(move || {
                                                            k_c.set_active_call(Some(
                                                                ActiveCallInfo {
                                                                    caller_name: c_call
                                                                        .name
                                                                        .clone(),
                                                                    caller_number: c_call
                                                                        .phone
                                                                        .clone(),
                                                                    status: "dialing".into(),
                                                                    duration_seconds: 0,
                                                                    muted: false,
                                                                    speaker: false,
                                                                    on_hold: false,
                                                                    bluetooth: false,
                                                                },
                                                            ));
                                                            let _ = k_c.launch(
                                                                "phone",
                                                                Some(c_call.phone.clone()),
                                                            );
                                                        }),
                                                )
                                                .into_element()
                                        }))
                                        .into_element()
                                })),
                            )
                            .child(panorama_section().header("what's new").child(
                                view().flex_col().gap(px(tokens::SPACE_3)).children(
                                    WHATS_NEW_FEED.iter().map(move |post| {
                                        view()
                                            .p(px(tokens::SPACE_3))
                                            .bg(move || t.surface())
                                            .border_l(px(tokens::ACCENT_BAR))
                                            .border_color(move || t.accent())
                                            .flex_col()
                                            .gap(px(tokens::SPACE_1))
                                            .child(
                                                view()
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(
                                                        typography::subtitle(text(post.author))
                                                            .text_color(move || t.accent()),
                                                    )
                                                    .child(
                                                        typography::caption(text(post.time))
                                                            .text_color(move || t.subtle()),
                                                    ),
                                            )
                                            .child(typography::body(text(post.body)))
                                            .child(
                                                typography::caption(text(post.network))
                                                    .text_color(move || t.dim()),
                                            )
                                    }),
                                ),
                            ))
                            .child(panorama_section().header("rooms").child(
                                view().flex_col().gap(px(tokens::SPACE_3)).children(
                                    ROOMS.iter().map(move |room| {
                                        let k_rm = k_rooms.clone();
                                        let rname = room.name;
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(room.name)
                                                .cursor_pointer()
                                                .p(px(tokens::SPACE_3))
                                                .bg(move || t.surface())
                                                .border_2()
                                                .border_color(move || t.border())
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .hover(move |s| s.border_color(move || t.accent()))
                                                .active(|s| press_tilt(s, || false))
                                                .on_press(move || {
                                                    let _ = k_rm.launch(
                                                        "messaging",
                                                        Some(SharedString::from(rname)),
                                                    );
                                                }),
                                        )
                                        .child(
                                            view()
                                                .size(px(44.0))
                                                .bg(move || t.accent())
                                                .flex_row()
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    icon(room.icon)
                                                        .size(px(20.0))
                                                        .text_color(move || t.on_accent()),
                                                ),
                                        )
                                        .child(
                                            view()
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .flex_col()
                                                .gap(px(2.0))
                                                .child(typography::title(text(room.name)))
                                                .child(
                                                    typography::caption(text(room.members))
                                                        .text_color(move || t.accent()),
                                                )
                                                .child(
                                                    typography::caption(text(room.activity))
                                                        .text_color(move || t.subtle())
                                                        .number_of_lines(1),
                                                ),
                                        )
                                    }),
                                ),
                            )),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Add))
                                    .label("new")
                                    .on_press(move || open_new_form()),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("close")
                                    .on_press(move || cx.emit(PeopleAppEvent::Close)),
                            ),
                    )
                    .into_element()
            }
        }))
}

/// Registers [`PeopleApp`] in the `nsh-wpui` component registry.
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<PeopleApp>();
}
