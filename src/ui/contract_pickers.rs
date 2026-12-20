//! Windows Phone 8.1 full-screen system contract pickers (R3):
//! [`FileOpenPicker`], [`FileSavePicker`], [`FolderPicker`], [`SharePicker`],
//! [`OpenWithPicker`], [`PhotoChooser`], [`ContactPicker`],
//! [`PhoneNumberChooser`], and [`RingtoneChooser`].
//!
//! Each picker renders full-screen with a Turnstile entrance
//! ([`turnstile_in`]), uppercase WP kicker, `46pt` Light Metro title, built-in
//! sensible sample items when caller lists are empty, and a bottom
//! [`ApplicationBar`] (`confirm` / `cancel` + contract actions).

use std::rc::Rc;

use nsh_core::{TransformKind, element::overlay, prelude::*};

use crate::{
    foundation::{
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        interaction::{ime_bottom_inset, safe_left, safe_right},
        motion::{WpPresence, press_tilt, transition_colors, wp_perspective_stage},
        typography,
    },
    theme::{Theme, WpAccent, WpThemeHandle, scoped_theme},
    tokens,
    ui::{
        actions::{icon_button, IconButtonVariant},
        fields::{clear_field_context, input},
        shells::{app_bar_button, application_bar},
    },
};

// ===========================================================================
// Shared Picker Helpers & Data Models
// ===========================================================================

#[derive(Clone)]
struct PickerOpenState {
    controlled: Prop<Option<bool>>,
    own: Signal<bool>,
    on_change: Rc<dyn Fn(bool)>,
}

impl PickerOpenState {
    fn new(
        controlled: Prop<Option<bool>>,
        default_open: Prop<bool>,
        on_change: impl Fn(bool) + 'static,
    ) -> Self {
        Self {
            controlled,
            own: signal(default_open.get_untracked()),
            on_change: Rc::new(on_change),
        }
    }

    fn get(&self) -> bool {
        self.controlled.get().unwrap_or_else(|| self.own.get())
    }

    fn set(&self, next: bool) {
        let cur = self
            .controlled
            .get_untracked()
            .unwrap_or_else(|| self.own.get_untracked());
        if cur == next {
            return;
        }
        if self.controlled.get_untracked().is_none() {
            self.own.set(next);
        }
        (self.on_change)(next);
    }
}

#[derive(Clone, Copy)]
struct PickerMotion {
    presence: WpPresence,
    rotate_y: AnimatedNode,
    translate_x: AnimatedNode,
}

fn wp_picker_motion(is_open: impl Fn() -> bool + 'static) -> PickerMotion {
    let presence = WpPresence::new(is_open, 320.0, 180.0);
    let rotate_y = presence.progress.interpolate(&[0.0, 1.0], &[-28.0, 0.0]);
    let translate_x = presence.progress.interpolate(&[0.0, 1.0], &[24.0, 0.0]);
    PickerMotion {
        presence,
        rotate_y,
        translate_x,
    }
}

fn wp_picker_stage(anim: PickerMotion, content: View) -> View {
    wp_perspective_stage(
        view()
            .w_full()
            .h_full()
            .pointer_events(move || anim.presence.pointer_events()),
    )
    .child(
        content
            .origin_left()
            .bind_opacity(&anim.presence.progress)
            .bind_transform(TransformKind::RotateY, &anim.rotate_y)
            .bind_translate_x(&anim.translate_x),
    )
}

fn accent_bg(t: WpThemeHandle, accent: Option<WpAccent>) -> AdaptiveColor {
    accent
        .map(|a| {
            let c = Theme::dark(a).accent;
            AdaptiveColor::new(c, c)
        })
        .unwrap_or_else(|| t.accent())
}

fn accent_fg(t: WpThemeHandle, accent: Option<WpAccent>) -> AdaptiveColor {
    accent
        .map(|a| {
            let c = Theme::dark(a).on_accent;
            AdaptiveColor::new(c, c)
        })
        .unwrap_or_else(|| t.on_accent())
}

fn norm_dir(dir: &str) -> String {
    let trimmed = dir.trim();
    if trimmed.is_empty() || trimmed == "/" {
        "/".to_string()
    } else {
        let s = trimmed.trim_end_matches('/');
        if s.starts_with('/') {
            s.to_string()
        } else {
            format!("/{s}")
        }
    }
}

fn parent_dir(path: &str) -> String {
    let norm = norm_dir(path);
    if norm == "/" {
        return "/".to_string();
    }
    match norm.rfind('/') {
        Some(0) | None => "/".to_string(),
        Some(idx) => norm[..idx].to_string(),
    }
}

fn join_path(dir: &str, name: &str) -> SharedString {
    let d = norm_dir(dir);
    let n = name.trim().trim_start_matches('/');
    if d == "/" {
        format!("/{n}").into()
    } else if n.is_empty() {
        d.into()
    } else {
        format!("{d}/{n}").into()
    }
}

fn entries_in_dir(all: &[PickerFileEntry], dir: &str, dirs_only: bool) -> Vec<PickerFileEntry> {
    let target = norm_dir(dir);
    let mut matched: Vec<PickerFileEntry> = all
        .iter()
        .filter(|e| (!dirs_only || e.is_dir) && parent_dir(&e.path) == target && norm_dir(&e.path) != target)
        .cloned()
        .collect();
    if matched.is_empty() && target == "/" {
        matched = all
            .iter()
            .filter(|e| !dirs_only || e.is_dir)
            .cloned()
            .collect();
    }
    matched.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    matched
}

fn matches_accept(entry: &PickerFileEntry, accept: Option<&str>) -> bool {
    if entry.is_dir {
        return true;
    }
    let Some(acc) = accept.map(str::trim).filter(|s| !s.is_empty()) else {
        return true;
    };
    let name_l = entry.name.to_lowercase();
    let mime_l = entry
        .mime
        .as_deref()
        .unwrap_or_default()
        .to_lowercase();
    for raw in acc.split(',') {
        let token = raw.trim().to_lowercase();
        if token.is_empty() || token == "*/*" {
            return true;
        }
        if let Some(prefix) = token.strip_suffix("/*") {
            if mime_l.starts_with(prefix) {
                return true;
            }
        } else if token.starts_with('.') {
            if name_l.ends_with(&token) {
                return true;
            }
        } else if mime_l == token || mime_l.starts_with(&token) || name_l.ends_with(&token) {
            return true;
        }
    }
    false
}

fn picker_header(t: WpThemeHandle, kicker_text: &'static str, title_text: SharedString) -> View {
    view()
        .w_full()
        .px(px(tokens::SPACE_6))
        .pt(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_3))
        .flex_col()
        .gap(px(tokens::SPACE_1))
        .child(
            typography::kicker(text(kicker_text))
                .text_color(move || t.accent()),
        )
        .child(
            typography::header(text(title_text))
                .text_color(move || t.foreground())
                .number_of_lines(1),
        )
}

fn picker_breadcrumb(
    t: WpThemeHandle,
    current_dir: Signal<SharedString>,
    on_up: Rc<dyn Fn()>,
) -> View {
    view()
        .w_full()
        .px(px(tokens::SPACE_6))
        .pb(px(tokens::SPACE_2))
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(tokens::SPACE_2))
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .px(px(tokens::SPACE_3))
                .py(px(tokens::SPACE_2))
                .bg(move || t.surface())
                .border(px(tokens::HAIRLINE))
                .border_color(move || t.border())
                .child(
                    typography::caption(text(move || current_dir.get()))
                        .text_color(move || t.subtle())
                        .number_of_lines(1),
                ),
        )
        .child(when(
            move || norm_dir(&current_dir.get()) != "/",
            move || {
                let on_up = on_up.clone();
                transition_colors(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Up folder")
                        .px(px(tokens::SPACE_3))
                        .h(px(34.0))
                        .border(px(tokens::BORDER))
                        .border_color(move || t.control_border())
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_1))
                        .cursor_pointer()
                        .hover(|s| s.bg(move || t.surface()))
                        .on_press(move || on_up()),
                )
                .child(icon(IconName::ArrowUp).size(px(14.0)))
                .child(typography::caption(text("up")))
            },
        ))
}

// ===========================================================================
// Default Sample Data
// ===========================================================================

fn default_file_entries() -> Vec<PickerFileEntry> {
    vec![
        PickerFileEntry {
            path: "/Documents".into(),
            name: "Documents".into(),
            is_dir: true,
            mime: None,
            size_label: Some("3 items".into()),
            modified: Some("Today".into()),
        },
        PickerFileEntry {
            path: "/Downloads".into(),
            name: "Downloads".into(),
            is_dir: true,
            mime: None,
            size_label: Some("2 items".into()),
            modified: Some("Yesterday".into()),
        },
        PickerFileEntry {
            path: "/Pictures".into(),
            name: "Pictures".into(),
            is_dir: true,
            mime: None,
            size_label: Some("2 folders".into()),
            modified: Some("Today".into()),
        },
        PickerFileEntry {
            path: "/Music".into(),
            name: "Music".into(),
            is_dir: true,
            mime: None,
            size_label: Some("1 item".into()),
            modified: Some("Dec 12".into()),
        },
        PickerFileEntry {
            path: "/Ringtones".into(),
            name: "Ringtones".into(),
            is_dir: true,
            mime: None,
            size_label: Some("1 item".into()),
            modified: Some("Dec 10".into()),
        },
        PickerFileEntry {
            path: "/Documents/Quarterly Review.wdoc".into(),
            name: "Quarterly Review.wdoc".into(),
            is_dir: false,
            mime: Some("application/vnd.wp.word".into()),
            size_label: Some("48 KB".into()),
            modified: Some("Today 09:40".into()),
        },
        PickerFileEntry {
            path: "/Documents/Budget 2026.wxls".into(),
            name: "Budget 2026.wxls".into(),
            is_dir: false,
            mime: Some("application/vnd.wp.excel".into()),
            size_label: Some("92 KB".into()),
            modified: Some("Yesterday".into()),
        },
        PickerFileEntry {
            path: "/Documents/Meeting Notes.one".into(),
            name: "Meeting Notes.one".into(),
            is_dir: false,
            mime: Some("text/plain".into()),
            size_label: Some("14 KB".into()),
            modified: Some("Dec 14".into()),
        },
        PickerFileEntry {
            path: "/Downloads/Lumia User Guide.pdf".into(),
            name: "Lumia User Guide.pdf".into(),
            is_dir: false,
            mime: Some("application/pdf".into()),
            size_label: Some("2.4 MB".into()),
            modified: Some("Dec 11".into()),
        },
        PickerFileEntry {
            path: "/Downloads/Metro Design Spec.txt".into(),
            name: "Metro Design Spec.txt".into(),
            is_dir: false,
            mime: Some("text/plain".into()),
            size_label: Some("18 KB".into()),
            modified: Some("Dec 09".into()),
        },
        PickerFileEntry {
            path: "/Pictures/Camera Roll".into(),
            name: "Camera Roll".into(),
            is_dir: true,
            mime: None,
            size_label: Some("2 items".into()),
            modified: Some("Today".into()),
        },
        PickerFileEntry {
            path: "/Pictures/Camera Roll/Lumia Sunset.jpg".into(),
            name: "Lumia Sunset.jpg".into(),
            is_dir: false,
            mime: Some("image/jpeg".into()),
            size_label: Some("3.1 MB".into()),
            modified: Some("Today".into()),
        },
        PickerFileEntry {
            path: "/Pictures/Camera Roll/Seattle Ferry.jpg".into(),
            name: "Seattle Ferry.jpg".into(),
            is_dir: false,
            mime: Some("image/jpeg".into()),
            size_label: Some("2.7 MB".into()),
            modified: Some("Yesterday".into()),
        },
        PickerFileEntry {
            path: "/Music/Nokia Tune.mp3".into(),
            name: "Nokia Tune.mp3".into(),
            is_dir: false,
            mime: Some("audio/mpeg".into()),
            size_label: Some("1.8 MB".into()),
            modified: Some("Dec 12".into()),
        },
        PickerFileEntry {
            path: "/Ringtones/Lumia Chime.wav".into(),
            name: "Lumia Chime.wav".into(),
            is_dir: false,
            mime: Some("audio/wav".into()),
            size_label: Some("420 KB".into()),
            modified: Some("Dec 10".into()),
        },
    ]
}

fn default_share_targets() -> Vec<ShareTargetApp> {
    vec![
        ShareTargetApp {
            id: "messaging".into(),
            name: "Messaging".into(),
            icon: Some(IconName::Message),
            accent: Some(WpAccent::Emerald),
            subtitle: Some("SMS / MMS thread".into()),
        },
        ShareTargetApp {
            id: "outlook".into(),
            name: "Outlook Mail".into(),
            icon: Some(IconName::Mail),
            accent: Some(WpAccent::Cobalt),
            subtitle: Some("Send by email".into()),
        },
        ShareTargetApp {
            id: "office".into(),
            name: "OneNote".into(),
            icon: Some(IconName::Book),
            accent: Some(WpAccent::Violet),
            subtitle: Some("Clip to Quick Notes".into()),
        },
        ShareTargetApp {
            id: "people".into(),
            name: "People".into(),
            icon: Some(IconName::People),
            accent: Some(WpAccent::Orange),
            subtitle: Some("Post to room".into()),
        },
        ShareTargetApp {
            id: "bluetooth".into(),
            name: "Bluetooth".into(),
            icon: Some(IconName::Bluetooth),
            accent: Some(WpAccent::Steel),
            subtitle: Some("Send to nearby device".into()),
        },
    ]
}

fn default_open_with_apps() -> Vec<OpenWithApp> {
    vec![
        OpenWithApp {
            id: "office".into(),
            name: "Office".into(),
            description: Some("Word, Excel & OneNote viewer".into()),
            icon: Some(IconName::Book),
            accent: Some(WpAccent::Orange),
        },
        OpenWithApp {
            id: "photos".into(),
            name: "Photos".into(),
            description: Some("View & crop images".into()),
            icon: Some(IconName::Image),
            accent: Some(WpAccent::Teal),
        },
        OpenWithApp {
            id: "music".into(),
            name: "Music+Video".into(),
            description: Some("Zune media player".into()),
            icon: Some(IconName::Music),
            accent: Some(WpAccent::Magenta),
        },
        OpenWithApp {
            id: "ie".into(),
            name: "Internet Explorer".into(),
            description: Some("Open web & text documents".into()),
            icon: Some(IconName::Globe),
            accent: Some(WpAccent::Cyan),
        },
        OpenWithApp {
            id: "files".into(),
            name: "Files".into(),
            description: Some("Inspect file details".into()),
            icon: Some(IconName::Folder),
            accent: Some(WpAccent::Amber),
        },
    ]
}

fn default_photos() -> Vec<PickerPhotoItem> {
    vec![
        PickerPhotoItem {
            id: "photo-1".into(),
            title: "Lumia Sunset".into(),
            album: Some("Camera Roll".into()),
            date: Some("Today".into()),
            src: None,
            accent: Some(WpAccent::Orange),
        },
        PickerPhotoItem {
            id: "photo-2".into(),
            title: "Puget Sound Ferry".into(),
            album: Some("Camera Roll".into()),
            date: Some("Yesterday".into()),
            src: None,
            accent: Some(WpAccent::Cobalt),
        },
        PickerPhotoItem {
            id: "photo-3".into(),
            title: "Space Needle Dusk".into(),
            album: Some("Camera Roll".into()),
            date: Some("Dec 14".into()),
            src: None,
            accent: Some(WpAccent::Indigo),
        },
        PickerPhotoItem {
            id: "photo-4".into(),
            title: "Metro Prism".into(),
            album: Some("Saved Pictures".into()),
            date: Some("Dec 12".into()),
            src: None,
            accent: Some(WpAccent::Cyan),
        },
        PickerPhotoItem {
            id: "photo-5".into(),
            title: "Evergreen Trail".into(),
            album: Some("Camera Roll".into()),
            date: Some("Dec 10".into()),
            src: None,
            accent: Some(WpAccent::Emerald),
        },
        PickerPhotoItem {
            id: "photo-6".into(),
            title: "Neon Skyline".into(),
            album: Some("Saved Pictures".into()),
            date: Some("Dec 08".into()),
            src: None,
            accent: Some(WpAccent::Magenta),
        },
    ]
}

fn default_contacts() -> Vec<PickerContactItem> {
    vec![
        PickerContactItem {
            id: "c-alex".into(),
            name: "Alex Mercer".into(),
            phone: Some("+1 (206) 555-0142".into()),
            email: Some("alex.mercer@contoso.com".into()),
            company: Some("Contoso Mobile".into()),
            accent: Some(WpAccent::Cyan),
        },
        PickerContactItem {
            id: "c-claire".into(),
            name: "Claire Lin".into(),
            phone: Some("+1 (425) 555-0198".into()),
            email: Some("claire.lin@fabrikam.com".into()),
            company: Some("Fabrikam Design".into()),
            accent: Some(WpAccent::Magenta),
        },
        PickerContactItem {
            id: "c-david".into(),
            name: "David Kim".into(),
            phone: Some("+1 (206) 555-0175".into()),
            email: Some("david.kim@outlook.com".into()),
            company: Some("Northwind Labs".into()),
            accent: Some(WpAccent::Emerald),
        },
        PickerContactItem {
            id: "c-elena".into(),
            name: "Elena Rostova".into(),
            phone: Some("+1 (425) 555-0113".into()),
            email: Some("elena@lumia.org".into()),
            company: Some("Lumia Studio".into()),
            accent: Some(WpAccent::Orange),
        },
        PickerContactItem {
            id: "c-marcus".into(),
            name: "Marcus Vance".into(),
            phone: Some("+1 (206) 555-0164".into()),
            email: Some("marcus@wingtip.io".into()),
            company: Some("Wingtip Toys".into()),
            accent: Some(WpAccent::Cobalt),
        },
        PickerContactItem {
            id: "c-sophia".into(),
            name: "Sophia Patel".into(),
            phone: Some("+1 (425) 555-0181".into()),
            email: Some("sophia.patel@live.com".into()),
            company: Some("Litware Inc.".into()),
            accent: Some(WpAccent::Violet),
        },
    ]
}

fn default_ringtones() -> Vec<PickerRingtoneItem> {
    vec![
        PickerRingtoneItem {
            id: "nokia-tune".into(),
            name: "Nokia Tune".into(),
            category: Some("Classic".into()),
            duration_label: Some("0:14".into()),
        },
        PickerRingtoneItem {
            id: "lumia-chime".into(),
            name: "Lumia Chime".into(),
            category: Some("Windows Phone".into()),
            duration_label: Some("0:12".into()),
        },
        PickerRingtoneItem {
            id: "windows-phone".into(),
            name: "Windows Phone".into(),
            category: Some("Windows Phone".into()),
            duration_label: Some("0:16".into()),
        },
        PickerRingtoneItem {
            id: "metro-pulse".into(),
            name: "Metro Pulse".into(),
            category: Some("Modern".into()),
            duration_label: Some("0:18".into()),
        },
        PickerRingtoneItem {
            id: "crystal".into(),
            name: "Crystal".into(),
            category: Some("Alert".into()),
            duration_label: Some("0:09".into()),
        },
        PickerRingtoneItem {
            id: "horizon".into(),
            name: "Horizon".into(),
            category: Some("Ambient".into()),
            duration_label: Some("0:22".into()),
        },
    ]
}

// ===========================================================================
// 1. FileOpenPicker
// ===========================================================================

/// A file or directory entry displayed in [`FileOpenPicker`],
/// [`FileSavePicker`], and [`FolderPicker`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[non_exhaustive]
pub struct PickerFileEntry {
    /// Full virtual filesystem path (e.g. `"/Documents/Notes.wdoc"`).
    pub path: SharedString,
    /// Display name shown in the picker row.
    pub name: SharedString,
    /// Whether this entry represents a directory.
    #[prop(default)]
    pub is_dir: bool,
    /// Optional MIME type used for `accept` filtering and icon hints.
    #[prop(default)]
    pub mime: Option<SharedString>,
    /// Optional formatted file size label (e.g. `"48 KB"`).
    #[prop(default)]
    pub size_label: Option<SharedString>,
    /// Optional modified timestamp label.
    #[prop(default)]
    pub modified: Option<SharedString>,
}

/// Props of [`FileOpenPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileOpenPickerProps {
    /// Controlled open state (`Some(true)` shows the full-screen picker).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional MIME or extension filter (e.g. `".wdoc"` or `"image/*"`).
    pub accept: Prop<Option<SharedString>>,
    /// Allows selecting multiple files when `true`.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Initial directory path (defaults to `"/Documents"` when default tree is used, else `"/"`).
    pub start_dir: Prop<Option<SharedString>>,
    /// Caller-supplied entries; falls back to built-in sample filesystem entries when empty.
    #[prop(default)]
    pub entries: Prop<Vec<PickerFileEntry>>,
}

/// Events emitted by [`FileOpenPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileOpenPickerEvent {
    /// Fired when the user confirms selected file(s).
    #[args(files)]
    Pick(Vec<PickerFileEntry>),
    /// Fired when the user cancels the picker.
    Cancel,
    /// Fired when the open state requests to change.
    #[args(open)]
    OpenChange(bool),
}

/// Full-screen Windows Phone 8.1 file open contract picker (`CHOOSE A FILE`).
#[component]
pub fn FileOpenPicker(
    props: FileOpenPickerProps,
    cx: Scope<FileOpenPickerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let open_state = PickerOpenState::new(props.open, props.default_open, move |next| {
        cx.emit(FileOpenPickerEvent::OpenChange(next));
    });
    let initial_dir = props
        .start_dir
        .get_untracked()
        .map(|d| SharedString::from(norm_dir(&d)))
        .unwrap_or_else(|| SharedString::from("/"));
    let current_dir = signal(initial_dir);
    let selected_paths = signal(Vec::<SharedString>::new());

    let shown_anim = open_state.clone();
    let anim = wp_picker_motion(move || shown_anim.get());

    let effective_entries = move || {
        let provided = props.entries.get();
        if provided.is_empty() {
            default_file_entries()
        } else {
            provided
        }
    };

    when(move || anim.presence.mounted.get(), move || {
        clear_field_context();
        let cancel_overlay = open_state.clone();
        let cancel_btn = open_state.clone();
        let confirm_btn = open_state.clone();

        overlay()
            .absolute()
            .inset_0()
            .pointer_events(move || anim.presence.pointer_events())
            .on_cancel(move || {
                if anim.presence.closing.get_untracked() {
                    return;
                }
                cancel_overlay.set(false);
                cx.emit(FileOpenPickerEvent::Cancel);
            })
            .child(wp_picker_stage(
                anim,
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .bg(move || t.background())
                    .text_color(move || t.foreground())
                    .pt(move || px(safe_area().top.0))
                    .pb(move || ime_bottom_inset(0.0))
                    .pl(move || safe_left(0.0))
                    .pr(move || safe_right(0.0))
                    .child(picker_header(t, "CHOOSE A FILE", SharedString::from("open file")))
                    .child(picker_breadcrumb(
                        t,
                        current_dir,
                        Rc::new(move || {
                            let p = parent_dir(&current_dir.get_untracked());
                            current_dir.set(p.into());
                        }),
                    ))
                    .child(dynamic(move || {
                        props.accept.get().map(|acc| {
                            view()
                                .px(px(tokens::SPACE_6))
                                .pb(px(tokens::SPACE_2))
                                .child(
                                    typography::caption(text(format!("filter: {acc}")))
                                        .text_color(move || t.accent()),
                                )
                                .into_element()
                        })
                    }))
                    .child(
                        crate::foundation::drag_scroll::wp_scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .child(dynamic(move || {
                                let all = effective_entries();
                                let acc = props.accept.get();
                                let dir = current_dir.get();
                                let visible: Vec<PickerFileEntry> = entries_in_dir(&all, &dir, false)
                                    .into_iter()
                                    .filter(|e| matches_accept(e, acc.as_deref()))
                                    .collect();
                                let sel = selected_paths.get();

                                if visible.is_empty() {
                                    return view()
                                        .w_full()
                                        .py(px(tokens::SPACE_6))
                                        .child(
                                            typography::body(text("this folder is empty"))
                                                .text_color(move || t.subtle()),
                                        )
                                        .into_element();
                                }

                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_1))
                                    .pb(px(tokens::SPACE_4))
                                    .children(visible.into_iter().map(move |entry| {
                                        let is_dir = entry.is_dir;
                                        let path = entry.path.clone();
                                        let is_sel = !is_dir && sel.contains(&path);
                                        let row_icon = if is_dir {
                                            IconName::Folder
                                        } else {
                                            IconName::File
                                        };
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(entry.name.clone())
                                                .w_full()
                                                .min_h(px(54.0))
                                                .px(px(tokens::SPACE_3))
                                                .py(px(tokens::SPACE_2))
                                                .bg(move || {
                                                    if is_sel {
                                                        t.accent().opacity(0.18)
                                                    } else {
                                                        t.surface()
                                                    }
                                                })
                                                .border(px(tokens::BORDER))
                                                .border_color(move || {
                                                    if is_sel {
                                                        t.accent()
                                                    } else {
                                                        t.border()
                                                    }
                                                })
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .cursor_pointer()
                                                .hover(|s| s.border_color(move || t.accent()))
                                                .on_press(move || {
                                                    play_sound(WpSound::Tap);
                                                    trigger_haptic(WpHaptic::Selection);
                                                    if is_dir {
                                                        current_dir.set(SharedString::from(norm_dir(&path)));
                                                    } else if props.multiple.get_untracked() {
                                                        selected_paths.update(|list| {
                                                            if let Some(pos) =
                                                                list.iter().position(|p| p == &path)
                                                            {
                                                                list.remove(pos);
                                                            } else {
                                                                list.push(path.clone());
                                                            }
                                                        });
                                                    } else {
                                                        selected_paths.set(vec![path.clone()]);
                                                    }
                                                }),
                                        )
                                        .child(
                                            icon(row_icon)
                                                .size(px(22.0))
                                                .text_color(move || {
                                                    if is_dir || is_sel {
                                                        t.accent()
                                                    } else {
                                                        t.foreground()
                                                    }
                                                }),
                                        )
                                        .child(
                                            view()
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .flex_col()
                                                .child(
                                                    typography::body(text(entry.name))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(move || t.foreground())
                                                        .number_of_lines(1),
                                                )
                                                .child(
                                                    typography::caption(text(
                                                        entry
                                                            .size_label
                                                            .or(entry.modified)
                                                            .unwrap_or_else(|| {
                                                                if is_dir {
                                                                    SharedString::from("folder")
                                                                } else {
                                                                    entry.path.clone()
                                                                }
                                                            }),
                                                    ))
                                                    .text_color(move || t.subtle()),
                                                ),
                                        )
                                        .child(when(
                                            move || is_sel,
                                            move || {
                                                icon(IconName::Check)
                                                    .size(px(18.0))
                                                    .text_color(move || t.accent())
                                            },
                                        ))
                                    }))
                                    .into_element()
                            })),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Check))
                                    .label("confirm")
                                    .disabled(move || selected_paths.with(Vec::is_empty))
                                    .on_press(move || {
                                        let sel = selected_paths.get_untracked();
                                        let all = effective_entries();
                                        let picked: Vec<PickerFileEntry> = all
                                            .into_iter()
                                            .filter(|e| !e.is_dir && sel.contains(&e.path))
                                            .collect();
                                        if !picked.is_empty() {
                                            play_sound(WpSound::Tap);
                                            trigger_haptic(WpHaptic::Success);
                                            confirm_btn.set(false);
                                            cx.emit(FileOpenPickerEvent::Pick(picked));
                                        }
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("cancel")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        cancel_btn.set(false);
                                        cx.emit(FileOpenPickerEvent::Cancel);
                                    }),
                            ),
                ),
            ))
            .into_element()
    })
}

// ===========================================================================
// 2. FileSavePicker
// ===========================================================================

/// Props of [`FileSavePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileSavePickerProps {
    /// Controlled open state (`Some(true)` shows the full-screen picker).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Suggested initial filename (defaults to `"Untitled.wdoc"`).
    pub default_name: Prop<Option<SharedString>>,
    /// Initial target directory path (defaults to `"/Documents"`).
    pub start_dir: Prop<Option<SharedString>>,
    /// Caller-supplied entries; falls back to built-in sample filesystem entries when empty.
    #[prop(default)]
    pub entries: Prop<Vec<PickerFileEntry>>,
}

/// Events emitted by [`FileSavePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileSavePickerEvent {
    /// Fired when the user confirms saving to the resolved destination path.
    #[args(path)]
    Save(SharedString),
    /// Fired when the user cancels saving.
    Cancel,
    /// Fired when the open state requests to change.
    #[args(open)]
    OpenChange(bool),
}

/// Full-screen Windows Phone 8.1 file save contract picker (`SAVE AS`).
#[component]
pub fn FileSavePicker(
    props: FileSavePickerProps,
    cx: Scope<FileSavePickerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let open_state = PickerOpenState::new(props.open, props.default_open, move |next| {
        cx.emit(FileSavePickerEvent::OpenChange(next));
    });
    let initial_dir = props
        .start_dir
        .get_untracked()
        .map(|d| SharedString::from(norm_dir(&d)))
        .unwrap_or_else(|| SharedString::from("/Documents"));
    let current_dir = signal(initial_dir);
    let file_name = signal(
        props
            .default_name
            .get_untracked()
            .unwrap_or_else(|| SharedString::from("Untitled.wdoc")),
    );

    let shown_anim = open_state.clone();
    let anim = wp_picker_motion(move || shown_anim.get());

    let effective_entries = move || {
        let provided = props.entries.get();
        if provided.is_empty() {
            default_file_entries()
        } else {
            provided
        }
    };

    when(move || anim.presence.mounted.get(), move || {
        clear_field_context();
        let cancel_overlay = open_state.clone();
        let cancel_btn = open_state.clone();
        let confirm_btn = open_state.clone();

        overlay()
            .absolute()
            .inset_0()
            .pointer_events(move || anim.presence.pointer_events())
            .on_cancel(move || {
                if anim.presence.closing.get_untracked() {
                    return;
                }
                cancel_overlay.set(false);
                cx.emit(FileSavePickerEvent::Cancel);
            })
            .child(wp_picker_stage(
                anim,
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .bg(move || t.background())
                    .text_color(move || t.foreground())
                    .pt(move || px(safe_area().top.0))
                    .pb(move || ime_bottom_inset(0.0))
                    .pl(move || safe_left(0.0))
                    .pr(move || safe_right(0.0))
                    .child(picker_header(t, "SAVE AS", SharedString::from("save file")))
                    .child(picker_breadcrumb(
                        t,
                        current_dir,
                        Rc::new(move || {
                            let p = parent_dir(&current_dir.get_untracked());
                            current_dir.set(p.into());
                        }),
                    ))
                    .child(
                        view()
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .pb(px(tokens::SPACE_3))
                            .flex_col()
                            .gap(px(tokens::SPACE_1))
                            .child(
                                typography::caption(text("file name"))
                                    .text_color(move || t.subtle()),
                            )
                            .child(
                                input()
                                    .accessibility_label("File name")
                                    .placeholder("Enter file name...")
                                    .return_key_type(ReturnKeyType::Done)
                                    .value(move || Some(file_name.get()))
                                    .on_change(move |v: &SharedString| file_name.set(v.clone())),
                            )
                            .child(
                                typography::caption(text(move || {
                                    format!(
                                        "destination: {}",
                                        join_path(&current_dir.get(), &file_name.get())
                                    )
                                }))
                                .text_color(move || t.accent()),
                            ),
                    )
                    .child(
                        crate::foundation::drag_scroll::wp_scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .child(dynamic(move || {
                                let all = effective_entries();
                                let dir = current_dir.get();
                                let visible = entries_in_dir(&all, &dir, false);
                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_1))
                                    .pb(px(tokens::SPACE_4))
                                    .children(visible.into_iter().map(move |entry| {
                                        let is_dir = entry.is_dir;
                                        let path = entry.path.clone();
                                        let name = entry.name.clone();
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(name.clone())
                                                .w_full()
                                                .min_h(px(48.0))
                                                .px(px(tokens::SPACE_3))
                                                .bg(move || t.surface())
                                                .border(px(tokens::HAIRLINE))
                                                .border_color(move || t.border())
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .cursor_pointer()
                                                .hover(|s| s.border_color(move || t.accent()))
                                                .on_press(move || {
                                                    play_sound(WpSound::Tap);
                                                    if is_dir {
                                                        current_dir
                                                            .set(SharedString::from(norm_dir(&path)));
                                                    } else {
                                                        file_name.set(name.clone());
                                                    }
                                                }),
                                        )
                                        .child(
                                            icon(if is_dir {
                                                IconName::Folder
                                            } else {
                                                IconName::File
                                            })
                                            .size(px(20.0))
                                            .text_color(move || {
                                                if is_dir {
                                                    t.accent()
                                                } else {
                                                    t.subtle()
                                                }
                                            }),
                                        )
                                        .child(
                                            typography::body(text(entry.name))
                                                .text_color(move || t.foreground())
                                                .number_of_lines(1),
                                        )
                                    }))
                                    .into_element()
                            })),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Check))
                                    .label("confirm")
                                    .disabled(move || file_name.with(|n| n.trim().is_empty()))
                                    .on_press(move || {
                                        let name = file_name.get_untracked();
                                        if name.trim().is_empty() {
                                            return;
                                        }
                                        let target =
                                            join_path(&current_dir.get_untracked(), &name);
                                        play_sound(WpSound::Tap);
                                        trigger_haptic(WpHaptic::Success);
                                        confirm_btn.set(false);
                                        cx.emit(FileSavePickerEvent::Save(target));
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("cancel")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        cancel_btn.set(false);
                                        cx.emit(FileSavePickerEvent::Cancel);
                                    }),
                            ),
                ),
            ))
            .into_element()
    })
}

// ===========================================================================
// 3. FolderPicker
// ===========================================================================

/// Props of [`FolderPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FolderPickerProps {
    /// Controlled open state (`Some(true)` shows the full-screen picker).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Initial folder path (defaults to `"/"`).
    pub start_dir: Prop<Option<SharedString>>,
    /// Caller-supplied folder entries; falls back to built-in sample folders when empty.
    #[prop(default)]
    pub entries: Prop<Vec<PickerFileEntry>>,
    /// Allows creating new subfolders inline (default `true`).
    #[prop(default = true)]
    pub allow_create: Prop<bool>,
}

/// Events emitted by [`FolderPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FolderPickerEvent {
    /// Fired when the user confirms the selected folder path.
    #[args(path)]
    Pick(SharedString),
    /// Fired when the user creates a new subfolder inside the picker.
    #[args(path)]
    CreateFolder(SharedString),
    /// Fired when the user cancels folder selection.
    Cancel,
    /// Fired when the open state requests to change.
    #[args(open)]
    OpenChange(bool),
}

/// Full-screen Windows Phone 8.1 folder picker (`CHOOSE A FOLDER`).
#[component]
pub fn FolderPicker(
    props: FolderPickerProps,
    cx: Scope<FolderPickerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let open_state = PickerOpenState::new(props.open, props.default_open, move |next| {
        cx.emit(FolderPickerEvent::OpenChange(next));
    });
    let initial_dir = props
        .start_dir
        .get_untracked()
        .map(|d| SharedString::from(norm_dir(&d)))
        .unwrap_or_else(|| SharedString::from("/"));
    let current_dir = signal(initial_dir);
    let created_folders = signal(Vec::<PickerFileEntry>::new());
    let creating = signal(false);
    let new_folder_name = signal(SharedString::default());

    let shown_anim = open_state.clone();
    let anim = wp_picker_motion(move || shown_anim.get());

    let effective_entries = move || {
        let mut list = props.entries.get();
        if list.is_empty() {
            list = default_file_entries();
        }
        list.extend(created_folders.get());
        list
    };

    when(move || anim.presence.mounted.get(), move || {
        clear_field_context();
        let cancel_overlay = open_state.clone();
        let cancel_btn = open_state.clone();
        let confirm_btn = open_state.clone();

        overlay()
            .absolute()
            .inset_0()
            .pointer_events(move || anim.presence.pointer_events())
            .on_cancel(move || {
                if anim.presence.closing.get_untracked() {
                    return;
                }
                cancel_overlay.set(false);
                cx.emit(FolderPickerEvent::Cancel);
            })
            .child(wp_picker_stage(
                anim,
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .bg(move || t.background())
                    .text_color(move || t.foreground())
                    .pt(move || px(safe_area().top.0))
                    .pb(move || ime_bottom_inset(0.0))
                    .pl(move || safe_left(0.0))
                    .pr(move || safe_right(0.0))
                    .child(picker_header(
                        t,
                        "CHOOSE A FOLDER",
                        SharedString::from("select folder"),
                    ))
                    .child(picker_breadcrumb(
                        t,
                        current_dir,
                        Rc::new(move || {
                            let p = parent_dir(&current_dir.get_untracked());
                            current_dir.set(p.into());
                        }),
                    ))
                    .child(when(
                        move || props.allow_create.get() && creating.get(),
                        move || {
                            view()
                                .w_full()
                                .px(px(tokens::SPACE_6))
                                .pb(px(tokens::SPACE_3))
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_2))
                                .child(
                                    view().flex_1().child(
                                        input()
                                            .accessibility_label("New folder name")
                                            .placeholder("New folder name...")
                                            .return_key_type(ReturnKeyType::Done)
                                            .value(move || Some(new_folder_name.get()))
                                            .on_change(move |v: &SharedString| {
                                                new_folder_name.set(v.clone());
                                            }),
                                    ),
                                )
                                .child(icon_button(IconName::Check, "Create folder").primary().on_press(
                                    move || {
                                        let raw = new_folder_name.get_untracked();
                                        let trimmed = raw.trim();
                                        if trimmed.is_empty() {
                                            return;
                                        }
                                        let full = join_path(&current_dir.get_untracked(), trimmed);
                                        created_folders.update(|list| {
                                            list.push(PickerFileEntry {
                                                path: full.clone(),
                                                name: SharedString::from(trimmed.to_owned()),
                                                is_dir: true,
                                                mime: None,
                                                size_label: Some("new folder".into()),
                                                modified: Some("Just now".into()),
                                            });
                                        });
                                        new_folder_name.set(SharedString::default());
                                        creating.set(false);
                                        play_sound(WpSound::Tap);
                                        cx.emit(FolderPickerEvent::CreateFolder(full));
                                    },
                                ))
                        },
                    ))
                    .child(
                        crate::foundation::drag_scroll::wp_scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .child(dynamic(move || {
                                let all = effective_entries();
                                let dir = current_dir.get();
                                let folders = entries_in_dir(&all, &dir, true);
                                if folders.is_empty() {
                                    return view()
                                        .w_full()
                                        .py(px(tokens::SPACE_6))
                                        .child(
                                            typography::body(text("no subfolders here"))
                                                .text_color(move || t.subtle()),
                                        )
                                        .into_element();
                                }
                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_1))
                                    .pb(px(tokens::SPACE_4))
                                    .children(folders.into_iter().map(move |entry| {
                                        let path = entry.path.clone();
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(entry.name.clone())
                                                .w_full()
                                                .min_h(px(54.0))
                                                .px(px(tokens::SPACE_3))
                                                .bg(move || t.surface())
                                                .border(px(tokens::BORDER))
                                                .border_color(move || t.border())
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(tokens::SPACE_3))
                                                .cursor_pointer()
                                                .hover(|s| s.border_color(move || t.accent()))
                                                .on_press(move || {
                                                    play_sound(WpSound::Tap);
                                                    trigger_haptic(WpHaptic::Selection);
                                                    current_dir
                                                        .set(SharedString::from(norm_dir(&path)));
                                                }),
                                        )
                                        .child(
                                            view()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .child(
                                                    icon(IconName::Folder)
                                                        .size(px(22.0))
                                                        .text_color(move || t.accent()),
                                                )
                                                .child(
                                                    typography::body(text(entry.name))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(move || t.foreground()),
                                                ),
                                        )
                                        .child(
                                            icon(IconName::ChevronRight)
                                                .size(px(16.0))
                                                .text_color(move || t.subtle()),
                                        )
                                    }))
                                    .into_element()
                            })),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Check))
                                    .label("confirm")
                                    .on_press(move || {
                                        let picked = current_dir.get_untracked();
                                        play_sound(WpSound::Tap);
                                        trigger_haptic(WpHaptic::Success);
                                        confirm_btn.set(false);
                                        cx.emit(FolderPickerEvent::Pick(picked));
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Add))
                                    .label("new folder")
                                    .disabled(move || !props.allow_create.get())
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        creating.update(|v| *v = !*v);
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("cancel")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        cancel_btn.set(false);
                                        cx.emit(FolderPickerEvent::Cancel);
                                    }),
                            ),
                ),
            ))
            .into_element()
    })
}

// ===========================================================================
// 4. SharePicker
// ===========================================================================

/// Shared content payload passed into [`SharePicker`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[non_exhaustive]
pub struct SharePayload {
    /// Primary share headline.
    #[prop(default)]
    pub title: SharedString,
    /// Optional body text or message excerpt.
    #[prop(default)]
    pub text: Option<SharedString>,
    /// Optional URL associated with the shared item.
    #[prop(default)]
    pub url: Option<SharedString>,
    /// Optional MIME type of the shared content.
    #[prop(default)]
    pub mime: Option<SharedString>,
}

/// Target application offered inside [`SharePicker`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[non_exhaustive]
pub struct ShareTargetApp {
    /// Target application identifier emitted by [`SharePickerEvent::ShareApp`].
    pub id: SharedString,
    /// Display name of the target app.
    pub name: SharedString,
    /// Optional icon rendered on the target Metro tile.
    #[prop(default)]
    pub icon: Option<IconName>,
    /// Optional Windows Phone accent override for the tile.
    #[prop(default)]
    pub accent: Option<WpAccent>,
    /// Optional secondary capability description.
    #[prop(default)]
    pub subtitle: Option<SharedString>,
}

/// Props of [`SharePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SharePickerProps {
    /// Controlled open state (`Some(true)` shows the full-screen share contract).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Content payload previewed at the top of the share sheet.
    #[prop(default)]
    pub payload: Prop<SharePayload>,
    /// Caller-supplied share targets; falls back to built-in system share apps when empty.
    #[prop(default)]
    pub targets: Prop<Vec<ShareTargetApp>>,
}

/// Events emitted by [`SharePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SharePickerEvent {
    /// Fired when a share target app is chosen.
    #[args(app_id)]
    ShareApp(SharedString),
    /// Fired when the user chooses to copy the shared text/link.
    CopyText,
    /// Fired when the user chooses to save the shared item to device storage.
    SaveToDevice,
    /// Fired when the user cancels sharing.
    Cancel,
    /// Fired when the open state requests to change.
    #[args(open)]
    OpenChange(bool),
}

/// Full-screen Windows Phone 8.1 system Share contract picker (`SHARE`).
#[component]
pub fn SharePicker(props: SharePickerProps, cx: Scope<SharePickerEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let open_state = PickerOpenState::new(props.open, props.default_open, move |next| {
        cx.emit(SharePickerEvent::OpenChange(next));
    });
    let selected_id = signal(None::<SharedString>);

    let shown_anim = open_state.clone();
    let anim = wp_picker_motion(move || shown_anim.get());

    let effective_targets = move || {
        let provided = props.targets.get();
        if provided.is_empty() {
            default_share_targets()
        } else {
            provided
        }
    };

    when(move || anim.presence.mounted.get(), move || {
        clear_field_context();
        let cancel_overlay = open_state.clone();
        let cancel_btn = open_state.clone();
        let confirm_btn = open_state.clone();
        let copy_btn = open_state.clone();
        let save_btn = open_state.clone();
        let list_open = open_state.clone();

        overlay()
            .absolute()
            .inset_0()
            .pointer_events(move || anim.presence.pointer_events())
            .on_cancel(move || {
                if anim.presence.closing.get_untracked() {
                    return;
                }
                cancel_overlay.set(false);
                cx.emit(SharePickerEvent::Cancel);
            })
            .child(wp_picker_stage(
                anim,
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .bg(move || t.background())
                    .text_color(move || t.foreground())
                    .pt(move || px(safe_area().top.0))
                    .pb(move || ime_bottom_inset(0.0))
                    .pl(move || safe_left(0.0))
                    .pr(move || safe_right(0.0))
                    .child(picker_header(t, "SHARE", SharedString::from("share")))
                    .child(
                        view()
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .pb(px(tokens::SPACE_4))
                            .child(dynamic(move || {
                                let p = props.payload.get();
                                let heading = if p.title.is_empty() {
                                    SharedString::from("Shared item")
                                } else {
                                    p.title
                                };
                                view()
                                    .w_full()
                                    .p(px(tokens::SPACE_3))
                                    .bg(move || t.surface())
                                    .border(px(tokens::BORDER))
                                    .border_l(px(tokens::ACCENT_BAR))
                                    .border_color(move || t.accent())
                                    .flex_col()
                                    .gap(px(tokens::SPACE_1))
                                    .child(
                                        typography::title(text(heading))
                                            .text_color(move || t.foreground())
                                            .number_of_lines(1),
                                    )
                                    .child(dynamic(move || {
                                        p.text.clone().map(|body_txt| {
                                            typography::body(text(body_txt))
                                                .text_color(move || t.subtle())
                                                .number_of_lines(2)
                                                .into_element()
                                        })
                                    }))
                                    .child(dynamic(move || {
                                        p.url.clone().map(|url_txt| {
                                            typography::caption(text(url_txt))
                                                .text_color(move || t.accent())
                                                .number_of_lines(1)
                                                .into_element()
                                        })
                                    }))
                                    .into_element()
                            })),
                    )
                    .child(
                        crate::foundation::drag_scroll::wp_scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .child(dynamic(move || {
                                let list = effective_targets();
                                let cur_sel = selected_id.get();
                                let tap_open = list_open.clone();
                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_2))
                                    .pb(px(tokens::SPACE_4))
                                    .children(list.into_iter().map(move |app| {
                                        let id = app.id.clone();
                                        let is_sel = cur_sel.as_ref() == Some(&id);
                                        let tap_open = tap_open.clone();
                                        let bg = move || accent_bg(t, app.accent);
                                        let fg = move || accent_fg(t, app.accent);
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(app.name.clone())
                                                .w_full()
                                                .min_h(px(58.0))
                                                .p(px(tokens::SPACE_2))
                                                .bg(move || {
                                                    if is_sel {
                                                        t.accent().opacity(0.18)
                                                    } else {
                                                        t.surface()
                                                    }
                                                })
                                                .border(px(tokens::BORDER))
                                                .border_color(move || {
                                                    if is_sel {
                                                        t.accent()
                                                    } else {
                                                        t.border()
                                                    }
                                                })
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .cursor_pointer()
                                                .hover(|s| s.border_color(move || t.accent()))
                                                .active(|s| press_tilt(s, || false))
                                                .on_press(move || {
                                                    play_sound(WpSound::Tap);
                                                    trigger_haptic(WpHaptic::Success);
                                                    selected_id.set(Some(id.clone()));
                                                    tap_open.set(false);
                                                    cx.emit(SharePickerEvent::ShareApp(id.clone()));
                                                }),
                                        )
                                        .child(
                                            view()
                                                .w(px(42.0))
                                                .h(px(42.0))
                                                .bg(bg)
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    icon(app.icon.unwrap_or(IconName::Share))
                                                        .size(px(20.0))
                                                        .text_color(fg),
                                                ),
                                        )
                                        .child(
                                            view()
                                                .flex_1()
                                                .flex_col()
                                                .child(
                                                    typography::subtitle(text(app.name))
                                                        .text_color(move || t.foreground()),
                                                )
                                                .child(dynamic(move || {
                                                    app.subtitle.clone().map(|sub| {
                                                        typography::caption(text(sub))
                                                            .text_color(move || t.subtle())
                                                            .into_element()
                                                    })
                                                })),
                                        )
                                    }))
                                    .into_element()
                            })),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Check))
                                    .label("confirm")
                                    .on_press(move || {
                                        let target = selected_id
                                            .get_untracked()
                                            .or_else(|| {
                                                effective_targets().first().map(|a| a.id.clone())
                                            });
                                        if let Some(id) = target {
                                            play_sound(WpSound::Tap);
                                            trigger_haptic(WpHaptic::Success);
                                            confirm_btn.set(false);
                                            cx.emit(SharePickerEvent::ShareApp(id));
                                        }
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Copy))
                                    .label("copy")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        trigger_haptic(WpHaptic::Selection);
                                        copy_btn.set(false);
                                        cx.emit(SharePickerEvent::CopyText);
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Save))
                                    .label("save")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        trigger_haptic(WpHaptic::Selection);
                                        save_btn.set(false);
                                        cx.emit(SharePickerEvent::SaveToDevice);
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("cancel")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        cancel_btn.set(false);
                                        cx.emit(SharePickerEvent::Cancel);
                                    }),
                            ),
                ),
            ))
            .into_element()
    })
}

// ===========================================================================
// 5. OpenWithPicker
// ===========================================================================

/// Application candidate entry rendered inside [`OpenWithPicker`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[non_exhaustive]
pub struct OpenWithApp {
    /// Application identifier emitted by [`OpenWithPickerEvent::SelectApp`].
    pub id: SharedString,
    /// Display name of the application.
    pub name: SharedString,
    /// Optional description of supported formats or actions.
    #[prop(default)]
    pub description: Option<SharedString>,
    /// Optional app icon.
    #[prop(default)]
    pub icon: Option<IconName>,
    /// Optional Windows Phone accent override.
    #[prop(default)]
    pub accent: Option<WpAccent>,
}

/// Props of [`OpenWithPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OpenWithPickerProps {
    /// Controlled open state (`Some(true)` shows the full-screen picker).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Target file path to open.
    #[prop(default)]
    pub file_path: Prop<SharedString>,
    /// Optional MIME type of the file.
    pub mime: Prop<Option<SharedString>>,
    /// Caller-supplied compatible apps; falls back to built-in system apps when empty.
    #[prop(default)]
    pub apps: Prop<Vec<OpenWithApp>>,
}

/// Events emitted by [`OpenWithPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OpenWithPickerEvent {
    /// Fired when an application is selected to open the file.
    #[args(app_id)]
    SelectApp(SharedString),
    /// Fired when the user chooses to search the Store for an app.
    SearchStore,
    /// Fired when the user cancels the picker.
    Cancel,
    /// Fired when the open state requests to change.
    #[args(open)]
    OpenChange(bool),
}

/// Full-screen Windows Phone 8.1 file association picker (`OPEN WITH`).
#[component]
pub fn OpenWithPicker(
    props: OpenWithPickerProps,
    cx: Scope<OpenWithPickerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let open_state = PickerOpenState::new(props.open, props.default_open, move |next| {
        cx.emit(OpenWithPickerEvent::OpenChange(next));
    });
    let selected_id = signal(None::<SharedString>);

    let shown_anim = open_state.clone();
    let anim = wp_picker_motion(move || shown_anim.get());

    let effective_apps = move || {
        let provided = props.apps.get();
        if provided.is_empty() {
            default_open_with_apps()
        } else {
            provided
        }
    };

    when(move || anim.presence.mounted.get(), move || {
        clear_field_context();
        let cancel_overlay = open_state.clone();
        let cancel_btn = open_state.clone();
        let confirm_btn = open_state.clone();
        let store_btn = open_state.clone();

        overlay()
            .absolute()
            .inset_0()
            .pointer_events(move || anim.presence.pointer_events())
            .on_cancel(move || {
                if anim.presence.closing.get_untracked() {
                    return;
                }
                cancel_overlay.set(false);
                cx.emit(OpenWithPickerEvent::Cancel);
            })
            .child(wp_picker_stage(
                anim,
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .bg(move || t.background())
                    .text_color(move || t.foreground())
                    .pt(move || px(safe_area().top.0))
                    .pb(move || ime_bottom_inset(0.0))
                    .pl(move || safe_left(0.0))
                    .pr(move || safe_right(0.0))
                    .child(picker_header(
                        t,
                        "OPEN WITH",
                        SharedString::from("choose an app"),
                    ))
                    .child(
                        view()
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .pb(px(tokens::SPACE_3))
                            .child(
                                view()
                                    .w_full()
                                    .px(px(tokens::SPACE_3))
                                    .py(px(tokens::SPACE_2))
                                    .bg(move || t.surface())
                                    .border(px(tokens::HAIRLINE))
                                    .border_color(move || t.border())
                                    .flex_col()
                                    .child(
                                        typography::body(text(move || {
                                            let p = props.file_path.get();
                                            if p.is_empty() {
                                                SharedString::from("Document.wdoc")
                                            } else {
                                                p
                                            }
                                        }))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .number_of_lines(1),
                                    )
                                    .child(dynamic(move || {
                                        props.mime.get().map(|m| {
                                            typography::caption(text(m))
                                                .text_color(move || t.subtle())
                                                .into_element()
                                        })
                                    })),
                            ),
                    )
                    .child(
                        crate::foundation::drag_scroll::wp_scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .child(dynamic(move || {
                                let apps = effective_apps();
                                let cur_sel = selected_id
                                    .get()
                                    .or_else(|| apps.first().map(|a| a.id.clone()));
                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_2))
                                    .pb(px(tokens::SPACE_4))
                                    .children(apps.into_iter().map(move |app| {
                                        let id = app.id.clone();
                                        let is_sel = cur_sel.as_ref() == Some(&id);
                                        let bg = move || accent_bg(t, app.accent);
                                        let fg = move || accent_fg(t, app.accent);
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(app.name.clone())
                                                .w_full()
                                                .min_h(px(58.0))
                                                .p(px(tokens::SPACE_2))
                                                .bg(move || {
                                                    if is_sel {
                                                        t.accent().opacity(0.18)
                                                    } else {
                                                        t.surface()
                                                    }
                                                })
                                                .border(px(tokens::BORDER))
                                                .border_color(move || {
                                                    if is_sel {
                                                        t.accent()
                                                    } else {
                                                        t.border()
                                                    }
                                                })
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .cursor_pointer()
                                                .hover(|s| s.border_color(move || t.accent()))
                                                .on_press(move || {
                                                    play_sound(WpSound::Tap);
                                                    trigger_haptic(WpHaptic::Selection);
                                                    selected_id.set(Some(id.clone()));
                                                }),
                                        )
                                        .child(
                                            view()
                                                .w(px(42.0))
                                                .h(px(42.0))
                                                .bg(bg)
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    icon(app.icon.unwrap_or(IconName::ExternalLink))
                                                        .size(px(20.0))
                                                        .text_color(fg),
                                                ),
                                        )
                                        .child(
                                            view()
                                                .flex_1()
                                                .flex_col()
                                                .child(
                                                    typography::subtitle(text(app.name))
                                                        .text_color(move || t.foreground()),
                                                )
                                                .child(dynamic(move || {
                                                    app.description.clone().map(|desc| {
                                                        typography::caption(text(desc))
                                                            .text_color(move || t.subtle())
                                                            .into_element()
                                                    })
                                                })),
                                        )
                                        .child(when(
                                            move || is_sel,
                                            move || {
                                                icon(IconName::Check)
                                                    .size(px(18.0))
                                                    .text_color(move || t.accent())
                                            },
                                        ))
                                    }))
                                    .into_element()
                            })),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Check))
                                    .label("confirm")
                                    .on_press(move || {
                                        let picked = selected_id.get_untracked().or_else(|| {
                                            effective_apps().first().map(|a| a.id.clone())
                                        });
                                        if let Some(id) = picked {
                                            play_sound(WpSound::Tap);
                                            trigger_haptic(WpHaptic::Success);
                                            confirm_btn.set(false);
                                            cx.emit(OpenWithPickerEvent::SelectApp(id));
                                        }
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Search))
                                    .label("store")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        store_btn.set(false);
                                        cx.emit(OpenWithPickerEvent::SearchStore);
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("cancel")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        cancel_btn.set(false);
                                        cx.emit(OpenWithPickerEvent::Cancel);
                                    }),
                            ),
                ),
            ))
            .into_element()
    })
}

// ===========================================================================
// 6. PhotoChooser
// ===========================================================================

/// A photo item displayed inside [`PhotoChooser`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[non_exhaustive]
pub struct PickerPhotoItem {
    /// Unique photo identifier.
    pub id: SharedString,
    /// Display title or filename.
    pub title: SharedString,
    /// Optional album name (e.g. `"Camera Roll"`).
    #[prop(default)]
    pub album: Option<SharedString>,
    /// Optional capture date label.
    #[prop(default)]
    pub date: Option<SharedString>,
    /// Optional image source URI/path.
    #[prop(default)]
    pub src: Option<SharedString>,
    /// Optional Metro color swatch used when `src` is `None`.
    #[prop(default)]
    pub accent: Option<WpAccent>,
}

/// Props of [`PhotoChooser`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PhotoChooserProps {
    /// Controlled open state (`Some(true)` shows the full-screen chooser).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Allows selecting multiple photos when `true`.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Caller-supplied photo items; falls back to built-in sample Camera Roll items when empty.
    #[prop(default)]
    pub photos: Prop<Vec<PickerPhotoItem>>,
}

/// Events emitted by [`PhotoChooser`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhotoChooserEvent {
    /// Fired when the user confirms selected photo(s).
    #[args(photos)]
    Pick(Vec<PickerPhotoItem>),
    /// Fired when the user taps the Camera button inside the chooser.
    OpenCamera,
    /// Fired when the user cancels photo selection.
    Cancel,
    /// Fired when the open state requests to change.
    #[args(open)]
    OpenChange(bool),
}

/// Full-screen Windows Phone 8.1 photo chooser contract (`PICTURES`).
#[component]
pub fn PhotoChooser(
    props: PhotoChooserProps,
    cx: Scope<PhotoChooserEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let open_state = PickerOpenState::new(props.open, props.default_open, move |next| {
        cx.emit(PhotoChooserEvent::OpenChange(next));
    });
    let selected_ids = signal(Vec::<SharedString>::new());

    let shown_anim = open_state.clone();
    let anim = wp_picker_motion(move || shown_anim.get());

    let effective_photos = move || {
        let provided = props.photos.get();
        if provided.is_empty() {
            default_photos()
        } else {
            provided
        }
    };

    when(move || anim.presence.mounted.get(), move || {
        clear_field_context();
        let cancel_overlay = open_state.clone();
        let cancel_btn = open_state.clone();
        let confirm_btn = open_state.clone();
        let cam_btn = open_state.clone();

        overlay()
            .absolute()
            .inset_0()
            .pointer_events(move || anim.presence.pointer_events())
            .on_cancel(move || {
                if anim.presence.closing.get_untracked() {
                    return;
                }
                cancel_overlay.set(false);
                cx.emit(PhotoChooserEvent::Cancel);
            })
            .child(wp_picker_stage(
                anim,
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .bg(move || t.background())
                    .text_color(move || t.foreground())
                    .pt(move || px(safe_area().top.0))
                    .pb(move || ime_bottom_inset(0.0))
                    .pl(move || safe_left(0.0))
                    .pr(move || safe_right(0.0))
                    .child(picker_header(
                        t,
                        "PICTURES",
                        if props.multiple.get() {
                            SharedString::from("choose photos")
                        } else {
                            SharedString::from("choose photo")
                        },
                    ))
                    .child(
                        crate::foundation::drag_scroll::wp_scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .child(dynamic(move || {
                                let photos = effective_photos();
                                let sel = selected_ids.get();
                                view()
                                    .grid()
                                    .grid_cols(2)
                                    .w_full()
                                    .gap(px(tokens::SPACE_2))
                                    .pb(px(tokens::SPACE_4))
                                    .children(photos.into_iter().map(move |photo| {
                                        let id = photo.id.clone();
                                        let is_sel = sel.contains(&id);
                                        let bg = move || accent_bg(t, photo.accent);
                                        let fg = move || accent_fg(t, photo.accent);
                                        let thumb = if let Some(src) = photo.src.clone() {
                                            image(src)
                                                .size_full()
                                                .object_fit(ResizeMode::Cover)
                                                .into_element()
                                        } else {
                                            view()
                                                .size_full()
                                                .bg(bg)
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    icon(IconName::Image)
                                                        .size(px(34.0))
                                                        .text_color(fg),
                                                )
                                                .into_element()
                                        };
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(photo.title.clone())
                                                .relative()
                                                .w_full()
                                                .h(px(148.0))
                                                .border(px(tokens::BORDER))
                                                .border_color(move || {
                                                    if is_sel {
                                                        t.accent()
                                                    } else {
                                                        t.border()
                                                    }
                                                })
                                                .overflow_hidden()
                                                .cursor_pointer()
                                                .active(|s| press_tilt(s, || false))
                                                .on_press(move || {
                                                    play_sound(WpSound::Tap);
                                                    trigger_haptic(WpHaptic::Selection);
                                                    if props.multiple.get_untracked() {
                                                        selected_ids.update(|list| {
                                                            if let Some(pos) =
                                                                list.iter().position(|x| x == &id)
                                                            {
                                                                list.remove(pos);
                                                            } else {
                                                                list.push(id.clone());
                                                            }
                                                        });
                                                    } else {
                                                        selected_ids.set(vec![id.clone()]);
                                                    }
                                                }),
                                        )
                                        .child(thumb)
                                        .child(
                                            view()
                                                .absolute()
                                                .bottom_0()
                                                .left_0()
                                                .right_0()
                                                .px(px(tokens::SPACE_2))
                                                .py(px(tokens::SPACE_1))
                                                .bg(move || t.chrome().opacity(0.86))
                                                .child(
                                                    typography::caption(text(photo.title))
                                                        .text_color(move || t.foreground())
                                                        .number_of_lines(1),
                                                ),
                                        )
                                        .child(when(
                                            move || is_sel,
                                            move || {
                                                view()
                                                    .absolute()
                                                    .top(px(tokens::SPACE_1))
                                                    .right(px(tokens::SPACE_1))
                                                    .w(px(24.0))
                                                    .h(px(24.0))
                                                    .bg(move || t.accent())
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        icon(IconName::Check)
                                                            .size(px(14.0))
                                                            .text_color(move || t.on_accent()),
                                                    )
                                            },
                                        ))
                                    }))
                                    .into_element()
                            })),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Check))
                                    .label("confirm")
                                    .disabled(move || selected_ids.with(Vec::is_empty))
                                    .on_press(move || {
                                        let sel = selected_ids.get_untracked();
                                        let picked: Vec<PickerPhotoItem> = effective_photos()
                                            .into_iter()
                                            .filter(|p| sel.contains(&p.id))
                                            .collect();
                                        if !picked.is_empty() {
                                            play_sound(WpSound::Tap);
                                            trigger_haptic(WpHaptic::Success);
                                            confirm_btn.set(false);
                                            cx.emit(PhotoChooserEvent::Pick(picked));
                                        }
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Camera))
                                    .label("camera")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        cam_btn.set(false);
                                        cx.emit(PhotoChooserEvent::OpenCamera);
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("cancel")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        cancel_btn.set(false);
                                        cx.emit(PhotoChooserEvent::Cancel);
                                    }),
                            ),
                ),
            ))
            .into_element()
    })
}

// ===========================================================================
// 7. ContactPicker
// ===========================================================================

/// A contact item displayed in [`ContactPicker`] and [`PhoneNumberChooser`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[non_exhaustive]
pub struct PickerContactItem {
    /// Unique contact identifier.
    pub id: SharedString,
    /// Full display name.
    pub name: SharedString,
    /// Optional primary phone number.
    #[prop(default)]
    pub phone: Option<SharedString>,
    /// Optional primary email address.
    #[prop(default)]
    pub email: Option<SharedString>,
    /// Optional company or role subtitle.
    #[prop(default)]
    pub company: Option<SharedString>,
    /// Optional Metro avatar tile accent color.
    #[prop(default)]
    pub accent: Option<WpAccent>,
}

/// Props of [`ContactPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContactPickerProps {
    /// Controlled open state (`Some(true)` shows the full-screen picker).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Allows selecting multiple contacts when `true`.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Caller-supplied contacts; falls back to built-in sample contacts when empty.
    #[prop(default)]
    pub contacts: Prop<Vec<PickerContactItem>>,
}

/// Events emitted by [`ContactPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContactPickerEvent {
    /// Fired when the user confirms selected contact(s).
    #[args(contacts)]
    Pick(Vec<PickerContactItem>),
    /// Fired when the user cancels contact selection.
    Cancel,
    /// Fired when the open state requests to change.
    #[args(open)]
    OpenChange(bool),
}

fn contact_initials(name: &str) -> SharedString {
    let mut out = String::new();
    for part in name.split_whitespace().take(2) {
        if let Some(ch) = part.chars().next() {
            out.push(ch.to_ascii_uppercase());
        }
    }
    if out.is_empty() {
        out.push('?');
    }
    out.into()
}

/// Full-screen Windows Phone 8.1 contact picker (`PEOPLE`).
#[component]
pub fn ContactPicker(
    props: ContactPickerProps,
    cx: Scope<ContactPickerEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let open_state = PickerOpenState::new(props.open, props.default_open, move |next| {
        cx.emit(ContactPickerEvent::OpenChange(next));
    });
    let query = signal(SharedString::default());
    let selected_ids = signal(Vec::<SharedString>::new());

    let shown_anim = open_state.clone();
    let anim = wp_picker_motion(move || shown_anim.get());

    let effective_contacts = move || {
        let provided = props.contacts.get();
        if provided.is_empty() {
            default_contacts()
        } else {
            provided
        }
    };

    when(move || anim.presence.mounted.get(), move || {
        clear_field_context();
        let cancel_overlay = open_state.clone();
        let cancel_btn = open_state.clone();
        let confirm_btn = open_state.clone();

        overlay()
            .absolute()
            .inset_0()
            .pointer_events(move || anim.presence.pointer_events())
            .on_cancel(move || {
                if anim.presence.closing.get_untracked() {
                    return;
                }
                cancel_overlay.set(false);
                cx.emit(ContactPickerEvent::Cancel);
            })
            .child(wp_picker_stage(
                anim,
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .bg(move || t.background())
                    .text_color(move || t.foreground())
                    .pt(move || px(safe_area().top.0))
                    .pb(move || ime_bottom_inset(0.0))
                    .pl(move || safe_left(0.0))
                    .pr(move || safe_right(0.0))
                    .child(picker_header(
                        t,
                        "PEOPLE",
                        if props.multiple.get() {
                            SharedString::from("choose contacts")
                        } else {
                            SharedString::from("choose contact")
                        },
                    ))
                    .child(
                        view()
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .pb(px(tokens::SPACE_3))
                            .child(
                                input()
                                    .accessibility_label("Search contacts")
                                    .placeholder("Search contacts...")
                                    .return_key_type(ReturnKeyType::Search)
                                    .value(move || Some(query.get()))
                                    .on_change(move |v: &SharedString| query.set(v.clone())),
                            ),
                    )
                    .child(
                        crate::foundation::drag_scroll::wp_scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .child(dynamic(move || {
                                let q = query.get().trim().to_lowercase();
                                let sel = selected_ids.get();
                                let mut list: Vec<PickerContactItem> = effective_contacts()
                                    .into_iter()
                                    .filter(|c| {
                                        q.is_empty()
                                            || c.name.to_lowercase().contains(&q)
                                            || c.phone
                                                .as_deref()
                                                .is_some_and(|p| p.to_lowercase().contains(&q))
                                            || c.email
                                                .as_deref()
                                                .is_some_and(|e| e.to_lowercase().contains(&q))
                                    })
                                    .collect();
                                list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

                                if list.is_empty() {
                                    return view()
                                        .w_full()
                                        .py(px(tokens::SPACE_6))
                                        .child(
                                            typography::body(text("no matching contacts"))
                                                .text_color(move || t.subtle()),
                                        )
                                        .into_element();
                                }

                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_1))
                                    .pb(px(tokens::SPACE_4))
                                    .children(list.into_iter().map(move |c| {
                                        let id = c.id.clone();
                                        let is_sel = sel.contains(&id);
                                        let initials = contact_initials(&c.name);
                                        let bg = move || accent_bg(t, c.accent);
                                        let fg = move || accent_fg(t, c.accent);
                                        let detail = c
                                            .phone
                                            .or(c.email)
                                            .or(c.company)
                                            .unwrap_or_default();
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(c.name.clone())
                                                .w_full()
                                                .min_h(px(58.0))
                                                .p(px(tokens::SPACE_2))
                                                .bg(move || {
                                                    if is_sel {
                                                        t.accent().opacity(0.18)
                                                    } else {
                                                        t.surface()
                                                    }
                                                })
                                                .border(px(tokens::BORDER))
                                                .border_color(move || {
                                                    if is_sel {
                                                        t.accent()
                                                    } else {
                                                        t.border()
                                                    }
                                                })
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .cursor_pointer()
                                                .hover(|s| s.border_color(move || t.accent()))
                                                .on_press(move || {
                                                    play_sound(WpSound::Tap);
                                                    trigger_haptic(WpHaptic::Selection);
                                                    if props.multiple.get_untracked() {
                                                        selected_ids.update(|items| {
                                                            if let Some(pos) =
                                                                items.iter().position(|x| x == &id)
                                                            {
                                                                items.remove(pos);
                                                            } else {
                                                                items.push(id.clone());
                                                            }
                                                        });
                                                    } else {
                                                        selected_ids.set(vec![id.clone()]);
                                                    }
                                                }),
                                        )
                                        .child(
                                            view()
                                                .w(px(42.0))
                                                .h(px(42.0))
                                                .bg(bg)
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    typography::subtitle(text(initials))
                                                        .text_color(fg),
                                                ),
                                        )
                                        .child(
                                            view()
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .flex_col()
                                                .child(
                                                    typography::subtitle(text(c.name))
                                                        .text_color(move || t.foreground())
                                                        .number_of_lines(1),
                                                )
                                                .child(
                                                    typography::caption(text(detail))
                                                        .tabular_nums()
                                                        .text_color(move || t.subtle())
                                                        .number_of_lines(1),
                                                ),
                                        )
                                        .child(when(
                                            move || is_sel,
                                            move || {
                                                icon(IconName::Check)
                                                    .size(px(18.0))
                                                    .text_color(move || t.accent())
                                            },
                                        ))
                                    }))
                                    .into_element()
                            })),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Check))
                                    .label("confirm")
                                    .disabled(move || selected_ids.with(Vec::is_empty))
                                    .on_press(move || {
                                        let sel = selected_ids.get_untracked();
                                        let picked: Vec<PickerContactItem> = effective_contacts()
                                            .into_iter()
                                            .filter(|c| sel.contains(&c.id))
                                            .collect();
                                        if !picked.is_empty() {
                                            play_sound(WpSound::Tap);
                                            trigger_haptic(WpHaptic::Success);
                                            confirm_btn.set(false);
                                            cx.emit(ContactPickerEvent::Pick(picked));
                                        }
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("cancel")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        cancel_btn.set(false);
                                        cx.emit(ContactPickerEvent::Cancel);
                                    }),
                            ),
                ),
            ))
            .into_element()
    })
}

// ===========================================================================
// 8. PhoneNumberChooser
// ===========================================================================

/// Selected contact phone number payload emitted by [`PhoneNumberChooser`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[non_exhaustive]
pub struct PickerPhoneChoice {
    /// Selected contact identifier.
    pub contact_id: SharedString,
    /// Contact display name.
    pub name: SharedString,
    /// Chosen phone number string.
    pub phone: SharedString,
}

/// Props of [`PhoneNumberChooser`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PhoneNumberChooserProps {
    /// Controlled open state (`Some(true)` shows the full-screen chooser).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Caller-supplied contacts; falls back to built-in sample contacts when empty.
    #[prop(default)]
    pub contacts: Prop<Vec<PickerContactItem>>,
}

/// Events emitted by [`PhoneNumberChooser`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhoneNumberChooserEvent {
    /// Fired when the user confirms a phone number choice.
    #[args(choice)]
    Pick(PickerPhoneChoice),
    /// Fired when the user cancels selection.
    Cancel,
    /// Fired when the open state requests to change.
    #[args(open)]
    OpenChange(bool),
}

/// Full-screen Windows Phone 8.1 phone number chooser contract (`PEOPLE`).
#[component]
pub fn PhoneNumberChooser(
    props: PhoneNumberChooserProps,
    cx: Scope<PhoneNumberChooserEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let open_state = PickerOpenState::new(props.open, props.default_open, move |next| {
        cx.emit(PhoneNumberChooserEvent::OpenChange(next));
    });
    let query = signal(SharedString::default());
    let selected_id = signal(None::<SharedString>);

    let shown_anim = open_state.clone();
    let anim = wp_picker_motion(move || shown_anim.get());

    let effective_contacts = move || {
        let provided = props.contacts.get();
        let base = if provided.is_empty() {
            default_contacts()
        } else {
            provided
        };
        base.into_iter()
            .filter(|c| c.phone.as_deref().is_some_and(|p| !p.trim().is_empty()))
            .collect::<Vec<_>>()
    };

    when(move || anim.presence.mounted.get(), move || {
        clear_field_context();
        let cancel_overlay = open_state.clone();
        let cancel_btn = open_state.clone();
        let confirm_btn = open_state.clone();

        overlay()
            .absolute()
            .inset_0()
            .pointer_events(move || anim.presence.pointer_events())
            .on_cancel(move || {
                if anim.presence.closing.get_untracked() {
                    return;
                }
                cancel_overlay.set(false);
                cx.emit(PhoneNumberChooserEvent::Cancel);
            })
            .child(wp_picker_stage(
                anim,
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .bg(move || t.background())
                    .text_color(move || t.foreground())
                    .pt(move || px(safe_area().top.0))
                    .pb(move || ime_bottom_inset(0.0))
                    .pl(move || safe_left(0.0))
                    .pr(move || safe_right(0.0))
                    .child(picker_header(
                        t,
                        "PEOPLE",
                        SharedString::from("choose number"),
                    ))
                    .child(
                        view()
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .pb(px(tokens::SPACE_3))
                            .child(
                                input()
                                    .accessibility_label("Search phone numbers")
                                    .placeholder("Search name or number...")
                                    .return_key_type(ReturnKeyType::Search)
                                    .value(move || Some(query.get()))
                                    .on_change(move |v: &SharedString| query.set(v.clone())),
                            ),
                    )
                    .child(
                        crate::foundation::drag_scroll::wp_scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .child(dynamic(move || {
                                let q = query.get().trim().to_lowercase();
                                let sel = selected_id.get();
                                let list: Vec<PickerContactItem> = effective_contacts()
                                    .into_iter()
                                    .filter(|c| {
                                        q.is_empty()
                                            || c.name.to_lowercase().contains(&q)
                                            || c.phone
                                                .as_deref()
                                                .is_some_and(|p| p.to_lowercase().contains(&q))
                                    })
                                    .collect();
                                if list.is_empty() {
                                    return view()
                                        .w_full()
                                        .py(px(tokens::SPACE_6))
                                        .child(
                                            typography::body(text("no phone numbers found"))
                                                .text_color(move || t.subtle()),
                                        )
                                        .into_element();
                                }
                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_1))
                                    .pb(px(tokens::SPACE_4))
                                    .children(list.into_iter().map(move |c| {
                                        let id = c.id.clone();
                                        let is_sel = sel.as_ref() == Some(&id);
                                        let phone_str = c.phone.clone().unwrap_or_default();
                                        let bg = move || accent_bg(t, c.accent);
                                        let fg = move || accent_fg(t, c.accent);
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(format!("{} {}", c.name, phone_str))
                                                .w_full()
                                                .min_h(px(58.0))
                                                .p(px(tokens::SPACE_2))
                                                .bg(move || {
                                                    if is_sel {
                                                        t.accent().opacity(0.18)
                                                    } else {
                                                        t.surface()
                                                    }
                                                })
                                                .border(px(tokens::BORDER))
                                                .border_color(move || {
                                                    if is_sel {
                                                        t.accent()
                                                    } else {
                                                        t.border()
                                                    }
                                                })
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .cursor_pointer()
                                                .hover(|s| s.border_color(move || t.accent()))
                                                .on_press(move || {
                                                    play_sound(WpSound::Tap);
                                                    trigger_haptic(WpHaptic::Selection);
                                                    selected_id.set(Some(id.clone()));
                                                }),
                                        )
                                        .child(
                                            view()
                                                .w(px(42.0))
                                                .h(px(42.0))
                                                .bg(bg)
                                                .items_center()
                                                .justify_center()
                                                .child(
                                                    icon(IconName::Phone)
                                                        .size(px(18.0))
                                                        .text_color(fg),
                                                ),
                                        )
                                        .child(
                                            view()
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .flex_col()
                                                .child(
                                                    typography::subtitle(text(c.name))
                                                        .text_color(move || t.foreground())
                                                        .number_of_lines(1),
                                                )
                                                .child(
                                                    typography::body(text(phone_str))
                                                        .tabular_nums()
                                                        .text_color(move || t.accent()),
                                                ),
                                        )
                                        .child(when(
                                            move || is_sel,
                                            move || {
                                                icon(IconName::Check)
                                                    .size(px(18.0))
                                                    .text_color(move || t.accent())
                                            },
                                        ))
                                    }))
                                    .into_element()
                            })),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Check))
                                    .label("confirm")
                                    .disabled(move || selected_id.with(Option::is_none))
                                    .on_press(move || {
                                        let Some(sel_id) = selected_id.get_untracked() else {
                                            return;
                                        };
                                        let found = effective_contacts()
                                            .into_iter()
                                            .find(|c| c.id == sel_id);
                                        if let Some(c) = found {
                                            let choice = PickerPhoneChoice {
                                                contact_id: c.id,
                                                name: c.name,
                                                phone: c.phone.unwrap_or_default(),
                                            };
                                            play_sound(WpSound::Tap);
                                            trigger_haptic(WpHaptic::Success);
                                            confirm_btn.set(false);
                                            cx.emit(PhoneNumberChooserEvent::Pick(choice));
                                        }
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("cancel")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        cancel_btn.set(false);
                                        cx.emit(PhoneNumberChooserEvent::Cancel);
                                    }),
                            ),
                ),
            ))
            .into_element()
    })
}

// ===========================================================================
// 9. RingtoneChooser
// ===========================================================================

/// A ringtone option displayed inside [`RingtoneChooser`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
#[non_exhaustive]
pub struct PickerRingtoneItem {
    /// Unique ringtone identifier.
    pub id: SharedString,
    /// Display name (e.g. `"Nokia Tune"`).
    pub name: SharedString,
    /// Optional ringtone category label (e.g. `"Windows Phone"`).
    #[prop(default)]
    pub category: Option<SharedString>,
    /// Optional formatted duration label (e.g. `"0:14"`).
    #[prop(default)]
    pub duration_label: Option<SharedString>,
}

/// Props of [`RingtoneChooser`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RingtoneChooserProps {
    /// Controlled open state (`Some(true)` shows the full-screen chooser).
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Initially highlighted ringtone identifier.
    pub selected: Prop<Option<SharedString>>,
    /// Caller-supplied ringtones; falls back to built-in WP8.1 ringtones when empty.
    #[prop(default)]
    pub ringtones: Prop<Vec<PickerRingtoneItem>>,
}

/// Events emitted by [`RingtoneChooser`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RingtoneChooserEvent {
    /// Fired when the user confirms the chosen ringtone ID.
    #[args(id)]
    Pick(SharedString),
    /// Fired when the user previews a ringtone ID.
    #[args(id)]
    Preview(SharedString),
    /// Fired when the user cancels selection.
    Cancel,
    /// Fired when the open state requests to change.
    #[args(open)]
    OpenChange(bool),
}

/// Full-screen Windows Phone 8.1 ringtone chooser contract (`RINGTONES + SOUNDS`).
#[component]
pub fn RingtoneChooser(
    props: RingtoneChooserProps,
    cx: Scope<RingtoneChooserEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let open_state = PickerOpenState::new(props.open, props.default_open, move |next| {
        cx.emit(RingtoneChooserEvent::OpenChange(next));
    });
    let own_selected = signal(props.selected.get_untracked());
    let previewing_id = signal(None::<SharedString>);

    let shown_anim = open_state.clone();
    let anim = wp_picker_motion(move || shown_anim.get());

    let effective_ringtones = move || {
        let provided = props.ringtones.get();
        if provided.is_empty() {
            default_ringtones()
        } else {
            provided
        }
    };

    let current_selected = move || {
        own_selected
            .get()
            .or_else(|| props.selected.get())
            .or_else(|| effective_ringtones().first().map(|r| r.id.clone()))
    };

    when(move || anim.presence.mounted.get(), move || {
        clear_field_context();
        let cancel_overlay = open_state.clone();
        let cancel_btn = open_state.clone();
        let confirm_btn = open_state.clone();

        overlay()
            .absolute()
            .inset_0()
            .pointer_events(move || anim.presence.pointer_events())
            .on_cancel(move || {
                if anim.presence.closing.get_untracked() {
                    return;
                }
                previewing_id.set(None);
                cancel_overlay.set(false);
                cx.emit(RingtoneChooserEvent::Cancel);
            })
            .child(wp_picker_stage(
                anim,
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .bg(move || t.background())
                    .text_color(move || t.foreground())
                    .pt(move || px(safe_area().top.0))
                    .pb(move || ime_bottom_inset(0.0))
                    .pl(move || safe_left(0.0))
                    .pr(move || safe_right(0.0))
                    .child(picker_header(
                        t,
                        "RINGTONES + SOUNDS",
                        SharedString::from("choose ringtone"),
                    ))
                    .child(
                        crate::foundation::drag_scroll::wp_scroll()
                            .flex_1()
                            .min_h(px(0.0))
                            .w_full()
                            .px(px(tokens::SPACE_6))
                            .child(dynamic(move || {
                                let tones = effective_ringtones();
                                let sel = current_selected();
                                let prev = previewing_id.get();
                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_1))
                                    .pb(px(tokens::SPACE_4))
                                    .children(tones.into_iter().map(move |tone| {
                                        let id_select = tone.id.clone();
                                        let id_play = tone.id.clone();
                                        let is_sel = sel.as_ref() == Some(&tone.id);
                                        let is_playing = prev.as_ref() == Some(&tone.id);
                                        let meta = match (tone.category, tone.duration_label) {
                                            (Some(c), Some(d)) => SharedString::from(format!("{c} • {d}")),
                                            (Some(c), None) => c,
                                            (None, Some(d)) => d,
                                            (None, None) => SharedString::from("Ringtone"),
                                        };
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(tone.name.clone())
                                                .w_full()
                                                .min_h(px(58.0))
                                                .px(px(tokens::SPACE_3))
                                                .py(px(tokens::SPACE_2))
                                                .bg(move || {
                                                    if is_sel {
                                                        t.accent().opacity(0.18)
                                                    } else {
                                                        t.surface()
                                                    }
                                                })
                                                .border(px(tokens::BORDER))
                                                .border_color(move || {
                                                    if is_sel {
                                                        t.accent()
                                                    } else {
                                                        t.border()
                                                    }
                                                })
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .cursor_pointer()
                                                .hover(|s| s.border_color(move || t.accent()))
                                                .on_press(move || {
                                                    play_sound(WpSound::Tap);
                                                    trigger_haptic(WpHaptic::Selection);
                                                    own_selected.set(Some(id_select.clone()));
                                                }),
                                        )
                                        .child(
                                            icon_button(
                                                if is_playing {
                                                    IconName::Pause
                                                } else {
                                                    IconName::Play
                                                },
                                                format!("Preview {}", tone.name),
                                            )
                                            .variant(if is_playing {
                                                IconButtonVariant::Primary
                                            } else {
                                                IconButtonVariant::Circle
                                            })
                                            .on_press(move || {
                                                let next_prev = if previewing_id
                                                    .get_untracked()
                                                    .as_ref()
                                                    == Some(&id_play)
                                                {
                                                    None
                                                } else {
                                                    play_sound(WpSound::Ringtone);
                                                    trigger_haptic(WpHaptic::Selection);
                                                    cx.emit(RingtoneChooserEvent::Preview(
                                                        id_play.clone(),
                                                    ));
                                                    Some(id_play.clone())
                                                };
                                                previewing_id.set(next_prev);
                                                own_selected.set(Some(id_play.clone()));
                                            }),
                                        )
                                        .child(
                                            view()
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .flex_col()
                                                .child(
                                                    typography::subtitle(text(tone.name))
                                                        .text_color(move || {
                                                            if is_sel {
                                                                t.accent()
                                                            } else {
                                                                t.foreground()
                                                            }
                                                        })
                                                        .number_of_lines(1),
                                                )
                                                .child(
                                                    typography::caption(text(meta))
                                                        .tabular_nums()
                                                        .text_color(move || t.subtle()),
                                                ),
                                        )
                                        .child(when(
                                            move || is_sel,
                                            move || {
                                                icon(IconName::Check)
                                                    .size(px(18.0))
                                                    .text_color(move || t.accent())
                                            },
                                        ))
                                    }))
                                    .into_element()
                            })),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Check))
                                    .label("confirm")
                                    .on_press(move || {
                                        if let Some(id) = current_selected() {
                                            play_sound(WpSound::Tap);
                                            trigger_haptic(WpHaptic::Success);
                                            previewing_id.set(None);
                                            confirm_btn.set(false);
                                            cx.emit(RingtoneChooserEvent::Pick(id));
                                        }
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(Some(IconName::Close))
                                    .label("cancel")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        previewing_id.set(None);
                                        cancel_btn.set(false);
                                        cx.emit(RingtoneChooserEvent::Cancel);
                                    }),
                            ),
                ),
            ))
            .into_element()
    })
}

// ===========================================================================
// TSX Registration
// ===========================================================================

/// Registers all 9 full-screen system contract pickers for TSX
/// (`import { ... } from "nsh-wpui"`).
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<FileOpenPicker>()
        .register::<FileSavePicker>()
        .register::<FolderPicker>()
        .register::<SharePicker>()
        .register::<OpenWithPicker>()
        .register::<PhotoChooser>()
        .register::<ContactPicker>()
        .register::<PhoneNumberChooser>()
        .register::<RingtoneChooser>();
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn PickersPresenceHarness() -> impl IntoElement {
        crate::init();
        let open = signal(false);
        view()
            .size_full()
            .child(crate::button("OpenPicker").on_press(move || open.set(true)))
            .child(
                file_open_picker()
                    .open(move || Some(open.get()))
                    .on_open_change(move |v: &bool| open.set(*v)),
            )
    }

    #[test]
    fn picker_presence_plays_exit_animation_before_unmount() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(360.0), px(720.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<PickersPresenceHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();

        app.press("role:button[OpenPicker]").unwrap();
        app.wait_for("text:open file").unwrap();

        app.press("label:cancel").unwrap();
        assert!(app.shows("open file"));
        app.run_for(Duration::from_millis(240)).unwrap();
        app.wait_for_gone("text:open file", Duration::from_millis(500))
            .unwrap();
    }
}
