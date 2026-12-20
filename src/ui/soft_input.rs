//! Windows Phone 8.1 soft input controls: [`WordFlowKeyboard`],
//! [`PhoneDialerPad`], and [`PinPad`].
//!
//! All controls follow Metro sharp `0px` geometry, `2px` borders, `tabular_nums`
//! numeric readouts, reactive [`ThemeScope`](crate::ThemeScope) tokens, and
//! [`crate::foundation::feedback`] audio + haptic hooks.

use std::rc::Rc;

use nsh_core::{
    KeyEvent, MouseEvent, TouchEvent, TouchPhase,
    canvas::{LineCap, LineJoin},
    prelude::*,
};

use crate::{
    foundation::{
        drag_scroll::{claim_pointer, release_pointer},
        feedback::{WpHaptic, WpSound, play_dtmf, play_sound, trigger_haptic},
        icons::{IconName, icon},
        motion::{press_tilt, transition_colors},
        typography,
    },
    theme::{ThemeMode, WpThemeHandle, scoped_theme},
    tokens,
    ui::fields::Controllable,
};

type CanvasColor = Hsla;

fn resolve_color(t: WpThemeHandle, color: AdaptiveColor) -> CanvasColor {
    match t.mode() {
        ThemeMode::Dark => color.dark,
        ThemeMode::Light => color.light,
    }
}

// ===========================================================================
// Word Flow Dictionary & Swipe-Trail Resolver
// ===========================================================================

const WORD_FLOW_DICT: &[&str] = &[
    "the", "be", "to", "of", "and", "a", "in", "that", "have", "i", "it", "for", "not", "on",
    "with", "he", "as", "you", "do", "at", "this", "but", "his", "by", "from", "they", "we",
    "say", "her", "she", "or", "an", "will", "my", "one", "all", "would", "there", "their",
    "what", "so", "up", "out", "if", "about", "who", "get", "which", "go", "me", "when", "make",
    "can", "like", "time", "no", "just", "him", "know", "take", "people", "into", "year", "your",
    "good", "some", "could", "them", "see", "other", "than", "then", "now", "look", "only",
    "come", "its", "over", "think", "also", "back", "after", "use", "two", "how", "our", "work",
    "first", "well", "way", "even", "new", "want", "because", "any", "these", "give", "day",
    "most", "us", "hello", "hey", "hi", "thanks", "thank", "please", "sorry", "yes", "yeah",
    "okay", "ok", "windows", "phone", "lumia", "metro", "cortana", "nokia", "message", "call",
    "meet", "meeting", "today", "tomorrow", "tonight", "morning", "evening", "home", "office",
    "mail", "email", "photo", "photos", "music", "video", "weather", "maps", "start", "search",
    "settings", "battery", "wifi", "bluetooth", "alarm", "calendar", "notes", "file", "files",
    "folder", "share", "save", "open", "close", "send", "reply", "forward", "love", "great",
    "awesome", "cool", "nice", "soon", "later", "ready", "done", "check", "update", "world",
    "word", "flow", "keyboard", "swipe", "touch", "screen", "tap", "here", "where", "why",
    "help", "happy", "birthday", "friend", "friends", "family", "lunch", "dinner", "coffee",
    "water", "drive", "driving", "walking", "train", "flight", "hotel", "number", "pin", "code",
    "password", "unlock", "ringtone",
];

const QWERTY_ROW0: [char; 10] = ['q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p'];
const QWERTY_ROW1: [char; 9] = ['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l'];
const QWERTY_ROW2: [char; 7] = ['z', 'x', 'c', 'v', 'b', 'n', 'm'];

const SYM_ROW0: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
const SYM_ROW1: [&str; 9] = ["@", "#", "$", "%", "&", "-", "+", "(", ")"];
const SYM_ROW2: [&str; 7] = ["!", "\"", "'", ":", ";", "/", "?"];

const SYM_ALT_ROW0: [&str; 10] = ["~", "`", "|", "\\", "{", "}", "[", "]", "<", ">"];
const SYM_ALT_ROW1: [&str; 9] = ["=", "_", "*", "^", "°", "•", "€", "£", "¥"];
const SYM_ALT_ROW2: [&str; 7] = ["¡", "¿", "§", "¶", "…", "©", "®"];

fn qwerty_key_centers(width: f32, height: f32) -> Vec<(char, f32, f32)> {
    let w = if width > 10.0 { width } else { 360.0 };
    let h = if height > 10.0 { height } else { 176.0 };
    let key_w = w / 10.0;
    let row_h = h / 4.0;
    let mut out = Vec::with_capacity(26);
    for (i, ch) in QWERTY_ROW0.iter().enumerate() {
        out.push((*ch, (i as f32 + 0.5) * key_w, 0.5 * row_h));
    }
    for (i, ch) in QWERTY_ROW1.iter().enumerate() {
        out.push((*ch, (i as f32 + 1.0) * key_w, 1.5 * row_h));
    }
    for (i, ch) in QWERTY_ROW2.iter().enumerate() {
        out.push((*ch, (i as f32 + 2.0) * key_w, 2.5 * row_h));
    }
    out
}

fn nearest_qwerty_key(centers: &[(char, f32, f32)], x: f32, y: f32) -> Option<(char, f32, f32)> {
    centers
        .iter()
        .min_by(|a, b| {
            let da = (a.1 - x).powi(2) + (a.2 - y).powi(2);
            let db = (b.1 - x).powi(2) + (b.2 - y).powi(2);
            da.total_cmp(&db)
        })
        .copied()
}

fn key_center_dist(centers: &[(char, f32, f32)], a: char, b: char) -> f32 {
    let pa = centers.iter().find(|k| k.0 == a);
    let pb = centers.iter().find(|k| k.0 == b);
    match (pa, pb) {
        (Some(pa), Some(pb)) => ((pa.1 - pb.1).powi(2) + (pa.2 - pb.2).powi(2)).sqrt(),
        _ => f32::MAX,
    }
}

fn dedup_consecutive_chars(chars: impl Iterator<Item = char>) -> Vec<char> {
    let mut out = Vec::new();
    for c in chars {
        if out.last().copied() != Some(c) {
            out.push(c);
        }
    }
    out
}

fn is_subsequence(needle: &[char], haystack: &[char]) -> bool {
    let mut ni = 0usize;
    for &h in haystack {
        if ni < needle.len() && needle[ni] == h {
            ni += 1;
        }
    }
    ni == needle.len()
}

fn resolve_swipe_candidates(seq: &[char], width: f32, height: f32) -> Vec<SharedString> {
    if seq.len() < 2 {
        return Vec::new();
    }
    let centers = qwerty_key_centers(width, height);
    let key_w = (if width > 10.0 { width } else { 360.0 }) / 10.0;
    let near_thresh = key_w * 1.55;
    let first = seq[0];
    let last = *seq.last().unwrap_or(&first);

    let mut scored: Vec<(i32, &'static str)> = Vec::new();
    for &word in WORD_FLOW_DICT {
        if word.len() < 2 {
            continue;
        }
        let w_dedup = dedup_consecutive_chars(word.chars());
        let Some(&wf) = w_dedup.first() else {
            continue;
        };
        let Some(&wl) = w_dedup.last() else {
            continue;
        };

        let mut score = 0i32;
        if wf == first {
            score += 40;
        } else if key_center_dist(&centers, wf, first) <= near_thresh {
            score += 14;
        } else {
            continue;
        }

        if wl == last {
            score += 40;
        } else if key_center_dist(&centers, wl, last) <= near_thresh {
            score += 14;
        } else {
            continue;
        }

        if is_subsequence(&w_dedup, seq) {
            let extra = (seq.len() as i32 - w_dedup.len() as i32).abs();
            score += 60 - extra * 4;
        } else {
            // Fuzzy interior match: count how many interior letters are near any swiped key.
            let mut hits = 0i32;
            for &wc in &w_dedup {
                if seq
                    .iter()
                    .any(|&sc| sc == wc || key_center_dist(&centers, sc, wc) <= key_w * 1.15)
                {
                    hits += 1;
                }
            }
            if hits * 2 < w_dedup.len() as i32 {
                continue;
            }
            score += hits * 10 - (w_dedup.len() as i32 - hits) * 12;
        }

        scored.push((score, word));
    }

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.len().cmp(&b.1.len())));
    scored
        .into_iter()
        .take(4)
        .map(|(_, w)| SharedString::from(w))
        .collect()
}

fn prefix_suggestions(text: &str, custom: Option<&[SharedString]>) -> Vec<SharedString> {
    if let Some(list) = custom
        && !list.is_empty()
    {
        return list.iter().take(4).cloned().collect();
    }
    let trailing = text
        .rsplit(|c: char| c.is_whitespace())
        .next()
        .unwrap_or("");
    if trailing.is_empty() {
        return vec![
            SharedString::from("I"),
            SharedString::from("the"),
            SharedString::from("hi"),
            SharedString::from("ok"),
        ];
    }
    let lower = trailing.to_lowercase();
    let cap_first = trailing.chars().next().is_some_and(char::is_uppercase);
    let mut matches: Vec<SharedString> = WORD_FLOW_DICT
        .iter()
        .filter(|w| w.starts_with(&lower))
        .take(4)
        .map(|w| {
            if cap_first {
                let mut chars = w.chars();
                match chars.next() {
                    Some(c) => {
                        let mut s = c.to_uppercase().to_string();
                        s.push_str(chars.as_str());
                        SharedString::from(s)
                    }
                    None => SharedString::from(*w),
                }
            } else {
                SharedString::from(*w)
            }
        })
        .collect();
    if matches.is_empty() {
        matches.push(SharedString::from(trailing.to_owned()));
    }
    matches
}

fn apply_suggestion(current: &str, word: &str) -> SharedString {
    if current.is_empty() || current.ends_with(char::is_whitespace) {
        format!("{current}{word} ").into()
    } else if let Some(idx) = current.rfind(char::is_whitespace) {
        let prefix = &current[..=idx];
        format!("{prefix}{word} ").into()
    } else {
        format!("{word} ").into()
    }
}

// ===========================================================================
// WordFlowKeyboard
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyboardLayer {
    Alpha,
    Symbols,
    SymbolsAlt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShiftState {
    Off,
    Once,
    Caps,
}

#[derive(Clone, Debug, PartialEq)]
struct KeyPopup {
    label: SharedString,
    x: f32,
    y: f32,
}

/// Props of [`WordFlowKeyboard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WordFlowKeyboardProps {
    /// Controls whether the soft keyboard is visible (default `true`).
    #[prop(default = true)]
    pub open: Prop<bool>,
    /// Controlled text value updated on key presses, swipe words, and backspace.
    pub value: Prop<Option<SharedString>>,
    /// Initial text value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Displays the top Word Flow suggestion and swipe-candidate strip (default `true`).
    #[prop(default = true)]
    pub show_suggestions: Prop<bool>,
    /// Optional custom candidate words overriding built-in prefix predictions.
    pub suggestions: Prop<Option<Vec<SharedString>>>,
    /// Label displayed on the Enter / Submit key (default `"enter"`).
    #[prop(default = "enter".into())]
    pub enter_label: Prop<SharedString>,
}

/// Events emitted by [`WordFlowKeyboard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WordFlowKeyboardEvent {
    /// Fired when a key or swipe-resolved word is entered.
    #[args(key)]
    Key(SharedString),
    /// Fired whenever the composed text value changes.
    #[args(value)]
    Change(SharedString),
    /// Fired when the Backspace key is pressed.
    Backspace,
    /// Fired when the Enter / Submit key is pressed with the current text value.
    #[args(value)]
    Submit(SharedString),
}

/// Windows Phone 8.1 Word Flow soft keyboard featuring QWERTY + `123&` symbol
/// layers, `Shift` / Caps Lock, top Word Flow prediction strip, pointer/touch
/// swipe-trail rendering with word-path resolution, key press pop-up preview,
/// and Metro sound + haptic feedback.
#[component]
pub fn WordFlowKeyboard(
    props: WordFlowKeyboardProps,
    cx: Scope<WordFlowKeyboardEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let state = Controllable::new(props.value, props.default_value.get_untracked());
    let layer = signal(KeyboardLayer::Alpha);
    let shift = signal(ShiftState::Off);
    let grid_ref = element_ref();
    let grid_origin = signal(None::<(f32, f32)>);
    let grid_size = signal(Size::<Points>::default());

    let trail = signal(Vec::<(f32, f32)>::new());
    let swipe_keys = signal(Vec::<char>::new());
    let swipe_words = signal(Vec::<SharedString>::new());
    let swiping = signal(false);
    let pointer_down = signal(false);
    let swipe_committed = signal(false);
    let active_popup = signal(None::<KeyPopup>);

    let commit_text = Rc::new(move |next: SharedString| {
        state.set(next.clone());
        cx.emit(WordFlowKeyboardEvent::Change(next));
    });

    let press_char = {
        let commit_text = commit_text.clone();
        Rc::new(move |ch_str: SharedString, is_alpha: bool| {
            play_sound(WpSound::Key);
            trigger_haptic(WpHaptic::Light);
            let out = if is_alpha && shift.get_untracked() != ShiftState::Off {
                SharedString::from(ch_str.to_uppercase())
            } else {
                ch_str
            };
            if is_alpha && shift.get_untracked() == ShiftState::Once {
                shift.set(ShiftState::Off);
            }
            let mut next = state.get_untracked().to_string();
            next.push_str(&out);
            swipe_words.set(Vec::new());
            cx.emit(WordFlowKeyboardEvent::Key(out));
            commit_text(SharedString::from(next));
        })
    };

    let do_backspace = {
        let commit_text = commit_text.clone();
        Rc::new(move || {
            play_sound(WpSound::Key);
            trigger_haptic(WpHaptic::Light);
            let mut cur = state.get_untracked().to_string();
            cur.pop();
            swipe_words.set(Vec::new());
            cx.emit(WordFlowKeyboardEvent::Backspace);
            commit_text(SharedString::from(cur));
        })
    };

    let do_submit = Rc::new(move || {
        play_sound(WpSound::Key);
        trigger_haptic(WpHaptic::Medium);
        let cur = state.get_untracked();
        cx.emit(WordFlowKeyboardEvent::Submit(cur));
    });

    let displayed_suggestions = computed(move || {
        let swipe = swipe_words.get();
        if !swipe.is_empty() {
            return swipe;
        }
        let custom = props.suggestions.get();
        let cur = state.get();
        prefix_suggestions(&cur, custom.as_deref())
    });

    let begin_swipe = move |x: f32, y: f32| {
        if layer.get_untracked() != KeyboardLayer::Alpha {
            return;
        }
        pointer_down.set(true);
        swiping.set(false);
        swipe_committed.set(false);
        trail.set(vec![(x, y)]);
        let sz = grid_size.get_untracked();
        let centers = qwerty_key_centers(sz.width.0, sz.height.0);
        if let Some((ch, _, _)) = nearest_qwerty_key(&centers, x, y) {
            swipe_keys.set(vec![ch]);
        } else {
            swipe_keys.set(Vec::new());
        }
    };

    let move_swipe = move |x: f32, y: f32| {
        if !pointer_down.get_untracked() || layer.get_untracked() != KeyboardLayer::Alpha {
            return;
        }
        let mut pts = trail.get_untracked();
        if let Some(&(sx, sy)) = pts.first() {
            let dist = ((x - sx).powi(2) + (y - sy).powi(2)).sqrt();
            if dist > 14.0 {
                swiping.set(true);
            }
        }
        if pts
            .last()
            .is_none_or(|&(lx, ly)| (x - lx).powi(2) + (y - ly).powi(2) >= 9.0)
        {
            pts.push((x, y));
            trail.set(pts);
        }
        if swiping.get_untracked() {
            let sz = grid_size.get_untracked();
            let centers = qwerty_key_centers(sz.width.0, sz.height.0);
            if let Some((ch, kx, ky)) = nearest_qwerty_key(&centers, x, y) {
                let mut keys = swipe_keys.get_untracked();
                if keys.last().copied() != Some(ch) {
                    keys.push(ch);
                    let candidates = resolve_swipe_candidates(&keys, sz.width.0, sz.height.0);
                    swipe_words.set(candidates);
                    swipe_keys.set(keys);
                }
                active_popup.set(Some(KeyPopup {
                    label: ch.to_string().into(),
                    x: kx,
                    y: ky,
                }));
            }
        }
    };

    let end_swipe = {
        let commit_text = commit_text.clone();
        move || {
            active_popup.set(None);
            if !pointer_down.get_untracked() {
                return;
            }
            pointer_down.set(false);
            let was_swiping = swiping.get_untracked();
            swiping.set(false);
            if was_swiping {
                let sz = grid_size.get_untracked();
                let keys = swipe_keys.get_untracked();
                let candidates = resolve_swipe_candidates(&keys, sz.width.0, sz.height.0);
                if let Some(best) = candidates.first().cloned() {
                    swipe_committed.set(true);
                    play_sound(WpSound::Key);
                    trigger_haptic(WpHaptic::Selection);
                    let next = apply_suggestion(&state.get_untracked(), &best);
                    cx.emit(WordFlowKeyboardEvent::Key(best));
                    commit_text(next);
                }
                swipe_words.set(candidates);
            }
            trail.set(Vec::new());
            swipe_keys.set(Vec::new());
        }
    };

    let make_char_key = {
        let press_char = press_char.clone();
        move |display: SharedString,
              emit_val: SharedString,
              is_alpha: bool,
              key_x_norm: f32,
              key_y_norm: f32| {
            let press_char = press_char.clone();
            let display_for_press = display.clone();
            let display_for_text = display.clone();
            let display_for_label = display.clone();
            transition_colors(
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .h(px(40.0))
                    .bg(move || t.surface())
                    .border(px(tokens::HAIRLINE))
                    .border_color(move || t.border())
                    .rounded(px(tokens::RADIUS))
                    .items_center()
                    .justify_center()
                    .role(AccessibilityRole::Button)
                    .label(move || {
                        if is_alpha && shift.get() != ShiftState::Off {
                            SharedString::from(display_for_label.to_uppercase())
                        } else {
                            display_for_label.clone()
                        }
                    })
                    .active(move |s| {
                        press_tilt(s, || false)
                            .bg(move || t.contrast_bg())
                            .text_color(move || t.contrast_fg())
                    })
                    .on_press_down(move |ev: &PressEvent| {
                        let sz = grid_size.get_untracked();
                        let w = if sz.width.0 > 10.0 { sz.width.0 } else { 360.0 };
                        let h = if sz.height.0 > 10.0 { sz.height.0 } else { 176.0 };
                        let key_w = w / 10.0;
                        let row_h = h / 4.0;
                        let approx_local_x = (key_x_norm * w - key_w * 0.5) + ev.position.x.0;
                        let approx_local_y = (key_y_norm * h - row_h * 0.5) + ev.position.y.0;
                        grid_origin.set(Some((
                            ev.page_position.x.0 - approx_local_x,
                            ev.page_position.y.0 - approx_local_y,
                        )));
                        let lbl = if is_alpha && shift.get_untracked() != ShiftState::Off {
                            SharedString::from(display_for_press.to_uppercase())
                        } else {
                            display_for_press.clone()
                        };
                        active_popup.set(Some(KeyPopup {
                            label: lbl,
                            x: key_x_norm * w,
                            y: key_y_norm * h,
                        }));
                    })
                    .on_press_up(move |_: &PressEvent| {
                        active_popup.set(None);
                    })
                    .on_mouse_leave(move |_: &MouseEvent| {
                        if !pointer_down.get_untracked() {
                            active_popup.set(None);
                        }
                    })
                    .on_press(move || {
                        if swipe_committed.get_untracked() {
                            swipe_committed.set(false);
                            return;
                        }
                        press_char(emit_val.clone(), is_alpha);
                    }),
            )
            .child(
                text(move || {
                    if is_alpha && shift.get() != ShiftState::Off {
                        SharedString::from(display_for_text.to_uppercase())
                    } else {
                        display_for_text.clone()
                    }
                })
                .font_family(tokens::font_body())
                .text_size(px(18.0))
                .font_weight(FontWeight::NORMAL)
                .text_color(move || t.foreground()),
            )
        }
    };

    let make_special_key = move |label_str: SharedString,
                                 w_grow: f32,
                                 is_accent: bool,
                                 on_activate: Rc<dyn Fn()>| {
        transition_colors(
            view()
                .flex_1()
                .flex_grow(w_grow)
                .min_w(px(0.0))
                .h(px(40.0))
                .bg(move || {
                    if is_accent {
                        t.accent()
                    } else {
                        t.inset()
                    }
                })
                .border(px(tokens::HAIRLINE))
                .border_color(move || if is_accent { t.accent() } else { t.border() })
                .rounded(px(tokens::RADIUS))
                .items_center()
                .justify_center()
                .role(AccessibilityRole::Button)
                .label(label_str.clone())
                .active(move |s| {
                    press_tilt(s, || false)
                        .bg(move || t.contrast_bg())
                        .text_color(move || t.contrast_fg())
                })
                .on_press(move || on_activate()),
        )
        .child(
            text(label_str)
                .font_family(tokens::font_body())
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .number_of_lines(1)
                .text_color(move || {
                    if is_accent {
                        t.on_accent()
                    } else {
                        t.foreground()
                    }
                }),
        )
    };

    when(
        move || props.open.get(),
        move || {
            let end_swipe_up = end_swipe.clone();
            let end_swipe_touch = end_swipe.clone();
            let do_bksp_btn = do_backspace.clone();
            let do_submit_btn = do_submit.clone();
            let press_comma = press_char.clone();
            let press_dot = press_char.clone();
            let press_space = press_char.clone();
            let commit_for_sug = commit_text.clone();
            let make_char_key_dyn = make_char_key.clone();
            let make_special_key_dyn = make_special_key;

            view()
                .w_full()
                .flex_col()
                .bg(move || t.chrome())
                .border_t(px(tokens::BORDER))
                .border_color(move || t.border())
                .p(px(tokens::SPACE_1))
                .gap(px(tokens::SPACE_1))
                .child(when(
                    move || props.show_suggestions.get(),
                    move || {
                        let commit_dyn = commit_for_sug.clone();
                        view()
                            .w_full()
                            .h(px(36.0))
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_1))
                            .px(px(tokens::SPACE_1))
                            .border_b(px(tokens::HAIRLINE))
                            .border_color(move || t.border())
                            .child(dynamic(move || {
                                let commit_sug = commit_dyn.clone();
                                let words = displayed_suggestions.get();
                                view()
                                    .w_full()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_2))
                                    .children(words.into_iter().enumerate().map(|(idx, word)| {
                                        let commit_sug = commit_sug.clone();
                                        let w_click = word.clone();
                                        let w_lbl = word.clone();
                                        transition_colors(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(w_lbl)
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .h(px(30.0))
                                                .px(px(tokens::SPACE_1))
                                                .items_center()
                                                .justify_center()
                                                .hover(|s| s.bg(move || t.surface()))
                                                .on_press(move || {
                                                    play_sound(WpSound::Key);
                                                    trigger_haptic(WpHaptic::Selection);
                                                    let next = apply_suggestion(
                                                        &state.get_untracked(),
                                                        &w_click,
                                                    );
                                                    swipe_words.set(Vec::new());
                                                    cx.emit(WordFlowKeyboardEvent::Key(
                                                        w_click.clone(),
                                                    ));
                                                    commit_sug(next);
                                                }),
                                        )
                                        .child(
                                            text(word)
                                                .font_family(tokens::font_body())
                                                .text_size(px(tokens::TYPE_BODY))
                                                .font_weight(if idx == 0 {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                                .text_color(move || {
                                                    if idx == 0 {
                                                        t.accent()
                                                    } else {
                                                        t.foreground()
                                                    }
                                                })
                                                .number_of_lines(1),
                                        )
                                    }))
                                    .into_element()
                            }))
                    },
                ))
                .child(
                    view()
                        .relative()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_1))
                        .element_ref(&grid_ref)
                        .on_layout(move |bounds: &Bounds<Points>| {
                            grid_size.set(bounds.size);
                            spawn(async move {
                                if let Some(m) = grid_ref.measure().await {
                                    grid_origin.set(Some((m.page.x.0, m.page.y.0)));
                                    grid_size.set(m.frame.size);
                                }
                            });
                        })
                        .on_touch({
                            let _ = &end_swipe_up;
                            move |ev: &TouchEvent| {
                                let Some(pt) = ev.points.first() else {
                                    return;
                                };
                                let (gx, gy) = match grid_origin.get_untracked() {
                                    Some(origin) => (
                                        f32::from(pt.page.x) - origin.0,
                                        f32::from(pt.page.y) - origin.1,
                                    ),
                                    None => (pt.location.x.0, pt.location.y.0),
                                };
                                match ev.phase {
                                    TouchPhase::Start => {
                                        claim_pointer(pt.id);
                                        begin_swipe(gx, gy);
                                    }
                                    TouchPhase::Move => move_swipe(gx, gy),
                                    TouchPhase::End | TouchPhase::Cancel => {
                                        release_pointer(pt.id);
                                        end_swipe_touch();
                                    }
                                }
                            }
                        })
                        .child(dynamic(move || {
                            let make_char_key = make_char_key_dyn.clone();
                            let make_special_key = make_special_key_dyn;
                            let cur_layer = layer.get();
                            let row0 = match cur_layer {
                                KeyboardLayer::Alpha => view()
                                    .w_full()
                                    .flex_row()
                                    .gap(px(3.0))
                                    .children(QWERTY_ROW0.iter().enumerate().map(|(i, c)| {
                                        let s = SharedString::from(c.to_string());
                                        make_char_key(
                                            s.clone(),
                                            s,
                                            true,
                                            (i as f32 + 0.5) / 10.0,
                                            0.12,
                                        )
                                    }))
                                    .into_element(),
                                KeyboardLayer::Symbols => view()
                                    .w_full()
                                    .flex_row()
                                    .gap(px(3.0))
                                    .children(SYM_ROW0.iter().enumerate().map(|(i, sym)| {
                                        let s = SharedString::from(*sym);
                                        make_char_key(
                                            s.clone(),
                                            s,
                                            false,
                                            (i as f32 + 0.5) / 10.0,
                                            0.12,
                                        )
                                    }))
                                    .into_element(),
                                KeyboardLayer::SymbolsAlt => view()
                                    .w_full()
                                    .flex_row()
                                    .gap(px(3.0))
                                    .children(SYM_ALT_ROW0.iter().enumerate().map(|(i, sym)| {
                                        let s = SharedString::from(*sym);
                                        make_char_key(
                                            s.clone(),
                                            s,
                                            false,
                                            (i as f32 + 0.5) / 10.0,
                                            0.12,
                                        )
                                    }))
                                    .into_element(),
                            };

                            let row1 = match cur_layer {
                                KeyboardLayer::Alpha => view()
                                    .w_full()
                                    .px(px(16.0))
                                    .flex_row()
                                    .gap(px(3.0))
                                    .children(QWERTY_ROW1.iter().enumerate().map(|(i, c)| {
                                        let s = SharedString::from(c.to_string());
                                        make_char_key(
                                            s.clone(),
                                            s,
                                            true,
                                            (i as f32 + 1.0) / 10.0,
                                            0.37,
                                        )
                                    }))
                                    .into_element(),
                                KeyboardLayer::Symbols => view()
                                    .w_full()
                                    .px(px(16.0))
                                    .flex_row()
                                    .gap(px(3.0))
                                    .children(SYM_ROW1.iter().enumerate().map(|(i, sym)| {
                                        let s = SharedString::from(*sym);
                                        make_char_key(
                                            s.clone(),
                                            s,
                                            false,
                                            (i as f32 + 1.0) / 10.0,
                                            0.37,
                                        )
                                    }))
                                    .into_element(),
                                KeyboardLayer::SymbolsAlt => view()
                                    .w_full()
                                    .px(px(16.0))
                                    .flex_row()
                                    .gap(px(3.0))
                                    .children(SYM_ALT_ROW1.iter().enumerate().map(|(i, sym)| {
                                        let s = SharedString::from(*sym);
                                        make_char_key(
                                            s.clone(),
                                            s,
                                            false,
                                            (i as f32 + 1.0) / 10.0,
                                            0.37,
                                        )
                                    }))
                                    .into_element(),
                            };

                            let shift_or_page = if cur_layer == KeyboardLayer::Alpha {
                                transition_colors(
                                    view()
                                        .flex_1()
                                        .flex_grow(1.5)
                                        .min_w(px(0.0))
                                        .h(px(40.0))
                                        .rounded(px(tokens::RADIUS))
                                        .bg(move || {
                                            if shift.get() != ShiftState::Off {
                                                t.accent()
                                            } else {
                                                t.inset()
                                            }
                                        })
                                        .border(px(tokens::HAIRLINE))
                                        .border_color(move || {
                                            if shift.get() != ShiftState::Off {
                                                t.accent()
                                            } else {
                                                t.border()
                                            }
                                        })
                                        .items_center()
                                        .justify_center()
                                        .role(AccessibilityRole::Button)
                                        .label("Shift")
                                        .on_press(move || {
                                            play_sound(WpSound::Key);
                                            trigger_haptic(WpHaptic::Light);
                                            let next = match shift.get_untracked() {
                                                ShiftState::Off => ShiftState::Once,
                                                ShiftState::Once => ShiftState::Caps,
                                                ShiftState::Caps => ShiftState::Off,
                                            };
                                            shift.set(next);
                                        }),
                                )
                                .child(
                                    icon(IconName::ArrowUp)
                                        .size(px(18.0))
                                        .text_color(move || {
                                            if shift.get() != ShiftState::Off {
                                                t.on_accent()
                                            } else {
                                                t.foreground()
                                            }
                                        }),
                                )
                                .into_element()
                            } else {
                                let page_lbl = if cur_layer == KeyboardLayer::Symbols {
                                    "1/2"
                                } else {
                                    "2/2"
                                };
                                make_special_key(
                                    SharedString::from(page_lbl),
                                    1.5,
                                    false,
                                    Rc::new(move || {
                                        play_sound(WpSound::Key);
                                        trigger_haptic(WpHaptic::Light);
                                        let next = if layer.get_untracked() == KeyboardLayer::Symbols
                                        {
                                            KeyboardLayer::SymbolsAlt
                                        } else {
                                            KeyboardLayer::Symbols
                                        };
                                        layer.set(next);
                                    }),
                                )
                                .into_element()
                            };

                            let do_bksp_row2 = do_bksp_btn.clone();
                            let bksp_btn = transition_colors(
                                view()
                                    .flex_1()
                                    .flex_grow(1.5)
                                    .min_w(px(0.0))
                                    .h(px(40.0))
                                    .rounded(px(tokens::RADIUS))
                                    .bg(move || t.inset())
                                    .border(px(tokens::HAIRLINE))
                                    .border_color(move || t.border())
                                    .items_center()
                                    .justify_center()
                                    .role(AccessibilityRole::Button)
                                    .label("Backspace")
                                    .active(move |s| {
                                        press_tilt(s, || false)
                                            .bg(move || t.contrast_bg())
                                            .text_color(move || t.contrast_fg())
                                    })
                                    .on_press(move || do_bksp_row2()),
                            )
                            .child(
                                icon(IconName::ArrowLeft)
                                    .size(px(18.0))
                                    .text_color(move || t.foreground()),
                            );

                            let row2_center: Vec<View> = match cur_layer {
                                KeyboardLayer::Alpha => QWERTY_ROW2
                                    .iter()
                                    .enumerate()
                                    .map(|(i, c)| {
                                        let s = SharedString::from(c.to_string());
                                        make_char_key(
                                            s.clone(),
                                            s,
                                            true,
                                            (i as f32 + 2.0) / 10.0,
                                            0.62,
                                        )
                                    })
                                    .collect(),
                                KeyboardLayer::Symbols => SYM_ROW2
                                    .iter()
                                    .enumerate()
                                    .map(|(i, sym)| {
                                        let s = SharedString::from(*sym);
                                        make_char_key(
                                            s.clone(),
                                            s,
                                            false,
                                            (i as f32 + 2.0) / 10.0,
                                            0.62,
                                        )
                                    })
                                    .collect(),
                                KeyboardLayer::SymbolsAlt => SYM_ALT_ROW2
                                    .iter()
                                    .enumerate()
                                    .map(|(i, sym)| {
                                        let s = SharedString::from(*sym);
                                        make_char_key(
                                            s.clone(),
                                            s,
                                            false,
                                            (i as f32 + 2.0) / 10.0,
                                            0.62,
                                        )
                                    })
                                    .collect(),
                            };

                            let row2 = view()
                                .w_full()
                                .flex_row()
                                .gap(px(3.0))
                                .child(shift_or_page)
                                .children(row2_center)
                                .child(bksp_btn);

                            let mode_label = if cur_layer == KeyboardLayer::Alpha {
                                "123&"
                            } else {
                                "abc"
                            };
                            let mode_key = make_special_key(
                                SharedString::from(mode_label),
                                1.6,
                                false,
                                Rc::new(move || {
                                    play_sound(WpSound::Key);
                                    trigger_haptic(WpHaptic::Light);
                                    let next = if layer.get_untracked() == KeyboardLayer::Alpha {
                                        KeyboardLayer::Symbols
                                    } else {
                                        KeyboardLayer::Alpha
                                    };
                                    layer.set(next);
                                }),
                            );

                            let comma_cb = press_comma.clone();
                            let comma_key = make_special_key(
                                SharedString::from(","),
                                1.0,
                                false,
                                Rc::new(move || comma_cb(SharedString::from(","), false)),
                            );

                            let space_cb = press_space.clone();
                            let space_key = transition_colors(
                                view()
                                    .flex_1()
                                    .flex_grow(4.4)
                                    .min_w(px(0.0))
                                    .h(px(40.0))
                                    .rounded(px(tokens::RADIUS))
                                    .bg(move || t.surface())
                                    .border(px(tokens::HAIRLINE))
                                    .border_color(move || t.border())
                                    .items_center()
                                    .justify_center()
                                    .role(AccessibilityRole::Button)
                                    .label("Space")
                                    .active(move |s| {
                                        press_tilt(s, || false)
                                            .bg(move || t.contrast_bg())
                                            .text_color(move || t.contrast_fg())
                                    })
                                    .on_press(move || {
                                        if swipe_committed.get_untracked() {
                                            swipe_committed.set(false);
                                            return;
                                        }
                                        space_cb(SharedString::from(" "), false);
                                    }),
                            )
                            .child(
                                typography::caption(text(move || crate::wp_text("keyboard_lang")))
                                    .text_color(move || t.dim()),
                            );

                            let dot_cb = press_dot.clone();
                            let dot_key = make_special_key(
                                SharedString::from("."),
                                1.0,
                                false,
                                Rc::new(move || dot_cb(SharedString::from("."), false)),
                            );

                            let enter_cb = do_submit_btn.clone();
                            let raw_enter = props.enter_label.get();
                            let enter_lbl = if raw_enter.as_str() == "enter" {
                                crate::wp_text("enter")
                            } else {
                                raw_enter
                            };
                            let enter_key = make_special_key(
                                enter_lbl,
                                2.0,
                                true,
                                enter_cb,
                            );

                            let row3 = view()
                                .w_full()
                                .flex_row()
                                .gap(px(3.0))
                                .child(mode_key)
                                .child(comma_key)
                                .child(space_key)
                                .child(dot_key)
                                .child(enter_key);

                            view()
                                .w_full()
                                .flex_col()
                                .gap(px(tokens::SPACE_1))
                                .child(row0)
                                .child(row1)
                                .child(row2)
                                .child(row3)
                                .into_element()
                        }))
                        // Word Flow swipe-trail canvas overlay
                        .child(
                            canvas(move || {
                                let pts = trail.get();
                                let mut painter = Painter::new();
                                if pts.len() < 2 {
                                    return painter;
                                }
                                let accent = resolve_color(t, t.accent());
                                let accent_glow = resolve_color(t, t.accent_light().opacity(0.45));
                                painter = painter
                                    .stroke_style(accent_glow)
                                    .line_width(9.0)
                                    .line_cap(LineCap::Round)
                                    .line_join(LineJoin::Round)
                                    .begin_path()
                                    .move_to(pts[0].0, pts[0].1);
                                for &(x, y) in &pts[1..] {
                                    painter = painter.line_to(x, y);
                                }
                                painter = painter
                                    .stroke()
                                    .stroke_style(accent)
                                    .line_width(4.0)
                                    .line_cap(LineCap::Round)
                                    .line_join(LineJoin::Round)
                                    .begin_path()
                                    .move_to(pts[0].0, pts[0].1);
                                for &(x, y) in &pts[1..] {
                                    painter = painter.line_to(x, y);
                                }
                                painter.stroke()
                            })
                            .absolute()
                            .inset_0()
                            .pointer_events(PointerEvents::None),
                        )
                        // Key press pop-up preview
                        .child(dynamic(move || {
                            active_popup.get().map(|pop| {
                                let left = (pop.x - 20.0).max(2.0);
                                let top = (pop.y - 54.0).max(-36.0);
                                view()
                                    .absolute()
                                    .left(px(left))
                                    .top(px(top))
                                    .w(px(42.0))
                                    .h(px(46.0))
                                    .bg(move || t.contrast_bg())
                                    .border(px(tokens::BORDER))
                                    .border_color(move || t.accent())
                                    .items_center()
                                    .justify_center()
                                    .pointer_events(PointerEvents::None)
                                    .child(
                                        text(pop.label)
                                            .font_family(tokens::font_display())
                                            .text_size(px(24.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(move || t.contrast_fg()),
                                    )
                                    .into_element()
                            })
                        })),
                )
        },
    )
}

// ===========================================================================
// PhoneDialerPad
// ===========================================================================

const DIALER_ROWS: [[(char, &str); 3]; 4] = [
    [('1', "oo"), ('2', "ABC"), ('3', "DEF")],
    [('4', "GHI"), ('5', "JKL"), ('6', "MNO")],
    [('7', "PQRS"), ('8', "TUV"), ('9', "WXYZ")],
    [('*', ""), ('0', "+"), ('#', "")],
];

/// Props of [`PhoneDialerPad`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PhoneDialerPadProps {
    /// Controlled dialed number string.
    pub value: Prop<Option<SharedString>>,
    /// Initial dialed number when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Displays the bottom accent Call button (default `true`).
    #[prop(default = true)]
    pub show_call_button: Prop<bool>,
    /// Displays the dialed number readout bar and backspace key (default `true`).
    #[prop(default = true)]
    pub show_display: Prop<bool>,
}

/// Events emitted by [`PhoneDialerPad`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhoneDialerPadEvent {
    /// Fired when a keypad digit (`0`-`9`, `*`, `#`, or `+` on long-press `0`) is entered.
    #[args(digit)]
    Digit(SharedString),
    /// Fired when the dialed number string changes.
    #[args(value)]
    Change(SharedString),
    /// Fired when the Call button is pressed with the current number.
    #[args(number)]
    Call(SharedString),
    /// Fired when Backspace removes a character.
    Backspace,
}

/// Windows Phone 8.1 telephone dialer keypad with T9 letter sub-labels (`1` `oo`,
/// `2` `ABC` .. `9` `WXYZ`, long-press `0` -> `+`), `tabular_nums` number readout,
/// Call action button, and DTMF tone + haptic feedback.
#[component]
pub fn PhoneDialerPad(
    props: PhoneDialerPadProps,
    cx: Scope<PhoneDialerPadEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let state = Controllable::new(props.value, props.default_value.get_untracked());
    let zero_long_pressed = signal(false);

    let push_digit = Rc::new(move |ch: char| {
        play_dtmf(ch);
        trigger_haptic(WpHaptic::Light);
        let mut next = state.get_untracked().to_string();
        next.push(ch);
        let shared = SharedString::from(next);
        state.set(shared.clone());
        cx.emit(PhoneDialerPadEvent::Digit(ch.to_string().into()));
        cx.emit(PhoneDialerPadEvent::Change(shared));
    });

    let pop_digit = Rc::new(move || {
        play_sound(WpSound::Key);
        trigger_haptic(WpHaptic::Light);
        let mut next = state.get_untracked().to_string();
        next.pop();
        let shared = SharedString::from(next);
        state.set(shared.clone());
        cx.emit(PhoneDialerPadEvent::Backspace);
        cx.emit(PhoneDialerPadEvent::Change(shared));
    });

    let clear_digits = Rc::new(move || {
        play_sound(WpSound::Key);
        trigger_haptic(WpHaptic::Medium);
        let shared = SharedString::default();
        state.set(shared.clone());
        cx.emit(PhoneDialerPadEvent::Backspace);
        cx.emit(PhoneDialerPadEvent::Change(shared));
    });

    let push_key = push_digit.clone();
    let pop_key = pop_digit.clone();

    view()
        .w_full()
        .focusable(true)
        .flex_col()
        .gap(px(tokens::SPACE_2))
        .on_key_down(move |ev: &KeyEvent| match ev.key.as_str() {
            "Backspace" => pop_key(),
            "Enter" => {
                play_sound(WpSound::Tap);
                trigger_haptic(WpHaptic::Medium);
                cx.emit(PhoneDialerPadEvent::Call(state.get_untracked()));
            }
            k if k.len() == 1 => {
                if let Some(ch) = k.chars().next()
                    && (ch.is_ascii_digit() || matches!(ch, '*' | '#' | '+'))
                {
                    push_key(ch);
                }
            }
            _ => {}
        })
        .child(when(
            move || props.show_display.get(),
            move || {
                let pop_btn = pop_digit.clone();
                let clr_btn = clear_digits.clone();
                view()
                    .w_full()
                    .min_h(px(56.0))
                    .px(px(tokens::SPACE_3))
                    .py(px(tokens::SPACE_2))
                    .bg(move || t.surface())
                    .border(px(tokens::BORDER))
                    .border_color(move || t.border())
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(tokens::SPACE_2))
                    .child(
                        text(move || {
                            let val = state.get();
                            if val.is_empty() {
                                SharedString::from(" ")
                            } else {
                                val
                            }
                        })
                        .flex_1()
                        .min_w(px(0.0))
                        .number_of_lines(1)
                        .font_family(tokens::font_display())
                        .font_weight(FontWeight::LIGHT)
                        .text_size(px(tokens::TYPE_SUBHEADER))
                        .tabular_nums()
                        .text_color(move || t.foreground()),
                    )
                    .child(
                        transition_colors(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Backspace")
                                .w(px(44.0))
                                .h(px(44.0))
                                .items_center()
                                .justify_center()
                                .hover(|s| s.bg(move || t.inset()))
                                .active(move |s| {
                                    press_tilt(s, || false)
                                        .bg(move || t.contrast_bg())
                                        .text_color(move || t.contrast_fg())
                                })
                                .on_press(move || pop_btn())
                                .on_long_press(move || clr_btn()),
                        )
                        .child(
                            icon(IconName::ArrowLeft)
                                .size(px(20.0))
                                .text_color(move || t.foreground()),
                        ),
                    )
            },
        ))
        .child(
            view()
                .grid()
                .grid_cols(3)
                .w_full()
                .gap(px(tokens::SPACE_1))
                .children(DIALER_ROWS.iter().flatten().map(|&(digit, sub)| {
                    let push_tap = push_digit.clone();
                    let push_long = push_digit.clone();
                    let key_label = if digit == '0' {
                        SharedString::from("0 +")
                    } else if sub.is_empty() {
                        SharedString::from(digit.to_string())
                    } else {
                        SharedString::from(format!("{digit} {sub}"))
                    };
                    transition_colors(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(key_label)
                            .w_full()
                            .h(px(62.0))
                            .bg(move || t.surface())
                            .border(px(tokens::HAIRLINE))
                            .border_color(move || t.border())
                            .px(px(tokens::SPACE_2))
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(2.0))
                            .hover(|s| s.border_color(move || t.accent()))
                            .active(move |s| {
                                press_tilt(s, || false)
                                    .bg(move || t.contrast_bg())
                                    .text_color(move || t.contrast_fg())
                            })
                            .on_press_down(move |_: &PressEvent| {
                                if digit == '0' {
                                    zero_long_pressed.set(false);
                                }
                            })
                            .on_long_press(move || {
                                if digit == '0' {
                                    zero_long_pressed.set(true);
                                    push_long('+');
                                }
                            })
                            .on_press(move || {
                                if digit == '0' && zero_long_pressed.get_untracked() {
                                    zero_long_pressed.set(false);
                                    return;
                                }
                                push_tap(digit);
                            }),
                    )
                    .child(
                        text(digit.to_string())
                            .font_family(tokens::font_display())
                            .font_weight(FontWeight::LIGHT)
                            .text_size(px(28.0))
                            .line_height(px(30.0))
                            .tabular_nums()
                            .text_color(move || t.foreground()),
                    )
                    .child(when(
                        move || !sub.is_empty(),
                        move || {
                            text(sub)
                                .font_family(tokens::font_body())
                                .text_size(px(tokens::TYPE_CAPTION))
                                .line_height(px(14.0))
                                .text_color(move || t.subtle())
                        },
                    ))
                })),
        )
        .child(when(
            move || props.show_call_button.get(),
            move || {
                transition_colors(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(move || crate::wp_text("call"))
                        .w_full()
                        .h(px(48.0))
                        .bg(move || t.accent())
                        .border(px(tokens::BORDER))
                        .border_color(move || t.accent())
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .gap(px(tokens::SPACE_2))
                        .hover(|s| s.bg(move || t.accent_dark()))
                        .active(move |s| press_tilt(s, || false))
                        .on_press(move || {
                            play_sound(WpSound::Tap);
                            trigger_haptic(WpHaptic::Medium);
                            cx.emit(PhoneDialerPadEvent::Call(state.get_untracked()));
                        }),
                )
                .child(
                    icon(IconName::Phone)
                        .size(px(18.0))
                        .text_color(move || t.on_accent()),
                )
                .child(
                    text(move || crate::wp_text("call"))
                        .font_family(tokens::font_body())
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(tokens::TYPE_BODY))
                        .text_color(move || t.on_accent()),
                )
            },
        ))
}

// ===========================================================================
// PinPad
// ===========================================================================

const PIN_ROWS: [[char; 3]; 3] = [['1', '2', '3'], ['4', '5', '6'], ['7', '8', '9']];

/// Props of [`PinPad`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PinPadProps {
    /// Minimum required PIN length before submission is enabled (default `4`).
    #[prop(default = 4)]
    pub min_length: Prop<u32>,
    /// Maximum allowed PIN length (default `8`).
    #[prop(default = 8)]
    pub max_length: Prop<u32>,
    /// Header prompt displayed above the masked PIN indicator strip (default `"enter PIN"`).
    #[prop(default = "enter PIN".into())]
    pub title: Prop<SharedString>,
    /// Optional validation error message shown beneath the PIN indicators.
    pub error: Prop<Option<SharedString>>,
    /// Shows a bottom `cancel` action button when `true` (default `true`).
    #[prop(default = true)]
    pub show_cancel: Prop<bool>,
}

/// Events emitted by [`PinPad`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PinPadEvent {
    /// Fired when a numeric digit (`0`–`9`) is tapped.
    #[args(digit)]
    Digit(SharedString),
    /// Fired when the entered PIN is submitted (`min_length <= len <= max_length`).
    #[args(pin)]
    Submit(SharedString),
    /// Fired when the Cancel button is pressed.
    Cancel,
}

/// Windows Phone 8.1 numeric PIN entry keypad with masked square indicators,
/// `tabular_nums` digits, Backspace, Submit, optional Cancel action, and
/// Metro sound + haptic feedback.
#[component]
pub fn PinPad(props: PinPadProps, cx: Scope<PinPadEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let pin = signal(SharedString::default());

    let push_digit = Rc::new(move |digit: char| {
        let max_len = props.max_length.get_untracked().clamp(1, 16) as usize;
        let current = pin.get_untracked();
        if current.len() >= max_len {
            play_sound(WpSound::Error);
            trigger_haptic(WpHaptic::Warning);
            return;
        }
        play_sound(WpSound::Key);
        trigger_haptic(WpHaptic::Light);
        let mut next = current.to_string();
        next.push(digit);
        pin.set(SharedString::from(next));
        cx.emit(PinPadEvent::Digit(digit.to_string().into()));
    });

    let pop_digit = Rc::new(move || {
        play_sound(WpSound::Key);
        trigger_haptic(WpHaptic::Light);
        let mut next = pin.get_untracked().to_string();
        next.pop();
        pin.set(SharedString::from(next));
    });

    let can_submit = move || {
        let min_len = props.min_length.get().max(1) as usize;
        pin.with(|p| p.len() >= min_len)
    };

    let submit_pin = Rc::new(move || {
        let min_len = props.min_length.get_untracked().max(1) as usize;
        let cur = pin.get_untracked();
        if cur.len() < min_len {
            play_sound(WpSound::Error);
            trigger_haptic(WpHaptic::Error);
            return;
        }
        play_sound(WpSound::Tap);
        trigger_haptic(WpHaptic::Success);
        cx.emit(PinPadEvent::Submit(cur));
    });

    let push_key = push_digit.clone();
    let make_digit_btn = move |digit: char| {
        let push_digit = push_digit.clone();
        transition_colors(
            view()
                .role(AccessibilityRole::Button)
                .label(digit.to_string())
                .w_full()
                .h(px(56.0))
                .bg(move || t.surface())
                .border(px(tokens::HAIRLINE))
                .border_color(move || t.border())
                .items_center()
                .justify_center()
                .hover(|s| s.border_color(move || t.accent()))
                .active(move |s| {
                    press_tilt(s, || false)
                        .bg(move || t.contrast_bg())
                        .text_color(move || t.contrast_fg())
                })
                .on_press(move || push_digit(digit)),
        )
        .child(
            text(digit.to_string())
                .font_family(tokens::font_display())
                .font_weight(FontWeight::LIGHT)
                .text_size(px(26.0))
                .tabular_nums()
                .text_color(move || t.foreground()),
        )
    };

    let pop_key = pop_digit.clone();
    let submit_key = submit_pin.clone();

    view()
        .w_full()
        .focusable(true)
        .flex_col()
        .items_center()
        .gap(px(tokens::SPACE_4))
        .on_key_down(move |ev: &KeyEvent| match ev.key.as_str() {
            "Backspace" => pop_key(),
            "Enter" => submit_key(),
            "Escape" => {
                if props.show_cancel.get_untracked() {
                    cx.emit(PinPadEvent::Cancel);
                }
            }
            k if k.len() == 1 => {
                if let Some(ch) = k.chars().next()
                    && ch.is_ascii_digit()
                {
                    push_key(ch);
                }
            }
            _ => {}
        })
        .child(
            typography::title(text(move || {
                let raw = props.title.get();
                if raw.as_str() == "enter PIN" {
                    crate::wp_text("enter_pin")
                } else {
                    raw
                }
            }))
            .text_color(move || t.foreground()),
        )
        .child(dynamic(move || {
            let max_len = props.max_length.get().clamp(1, 16) as usize;
            let entered_len = pin.with(|p| p.len());
            let has_err = props.error.with(Option::is_some);
            view()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(tokens::SPACE_2))
                .children((0..max_len).map(|idx| {
                    let filled = idx < entered_len;
                    view()
                        .w(px(14.0))
                        .h(px(14.0))
                        .rounded(px(tokens::RADIUS))
                        .border(px(tokens::BORDER))
                        .border_color(move || {
                            if has_err {
                                t.danger()
                            } else if filled {
                                t.accent()
                            } else {
                                t.control_border()
                            }
                        })
                        .bg(move || {
                            if filled {
                                t.accent()
                            } else {
                                AdaptiveColor::TRANSPARENT
                            }
                        })
                }))
                .into_element()
        }))
        .child(dynamic(move || {
            props.error.get().map(|err| {
                typography::caption(text(err))
                    .text_color(move || t.danger())
                    .into_element()
            })
        }))
        .child(
            view()
                .grid()
                .grid_cols(3)
                .w_full()
                .gap(px(tokens::SPACE_1))
                .children(PIN_ROWS.iter().flatten().map(|&d| make_digit_btn(d)))
                .child({
                    let pop_btn = pop_digit.clone();
                    transition_colors(
                        view()
                            .role(AccessibilityRole::Button)
                            .label("Backspace")
                            .w_full()
                            .h(px(56.0))
                            .bg(move || t.inset())
                            .border(px(tokens::HAIRLINE))
                            .border_color(move || t.border())
                            .items_center()
                            .justify_center()
                            .active(move |s| {
                                press_tilt(s, || false)
                                    .bg(move || t.contrast_bg())
                                    .text_color(move || t.contrast_fg())
                            })
                            .on_press(move || pop_btn()),
                    )
                    .child(
                        icon(IconName::ArrowLeft)
                            .size(px(20.0))
                            .text_color(move || t.foreground()),
                    )
                })
                .child(make_digit_btn('0'))
                .child({
                    let submit_btn = submit_pin.clone();
                    transition_colors(
                        view()
                            .role(AccessibilityRole::Button)
                            .label("OK")
                            .disabled(move || !can_submit())
                            .w_full()
                            .h(px(56.0))
                            .bg(move || {
                                if can_submit() {
                                    t.accent()
                                } else {
                                    t.inset()
                                }
                            })
                            .border(px(tokens::HAIRLINE))
                            .border_color(move || {
                                if can_submit() {
                                    t.accent()
                                } else {
                                    t.border()
                                }
                            })
                            .items_center()
                            .justify_center()
                            .active(move |s| press_tilt(s, move || !can_submit()))
                            .on_press(move || submit_btn()),
                    )
                    .child(
                        icon(IconName::Check)
                            .size(px(20.0))
                            .text_color(move || {
                                if can_submit() {
                                    t.on_accent()
                                } else {
                                    t.disabled()
                                }
                            }),
                    )
                }),
        )
        .child(when(
            move || props.show_cancel.get(),
            move || {
                transition_colors(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(move || crate::wp_text("cancel"))
                        .w_full()
                        .h(px(tokens::TOUCH_TARGET))
                        .border(px(tokens::BORDER))
                        .border_color(move || t.control_border())
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(move || t.surface()))
                        .active(move |s| {
                            press_tilt(s, || false)
                                .bg(move || t.contrast_bg())
                                .text_color(move || t.contrast_fg())
                        })
                        .on_press(move || {
                            play_sound(WpSound::Tap);
                            trigger_haptic(WpHaptic::Light);
                            pin.set(SharedString::default());
                            cx.emit(PinPadEvent::Cancel);
                        }),
                )
                .child(
                    text(move || crate::wp_text("cancel"))
                        .font_family(tokens::font_body())
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(tokens::TYPE_BODY))
                        .text_color(move || t.foreground()),
                )
            },
        ))
}

// ===========================================================================
// TSX Registration
// ===========================================================================

/// Registers all soft input components (`WordFlowKeyboard`, `PhoneDialerPad`,
/// `PinPad`) for TSX (`import { ... } from "nsh-wpui"`).
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<WordFlowKeyboard>()
        .register::<PhoneDialerPad>()
        .register::<PinPad>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn SoftInputGridHarness() -> impl IntoElement {
        crate::init();
        view()
            .w_full()
            .h_full()
            .px(px(tokens::SPACE_6))
            .flex_col()
            .gap(px(tokens::SPACE_4))
            .child(word_flow_keyboard().test_id("wf"))
            .child(phone_dialer_pad().test_id("dial"))
            .child(pin_pad().test_id("pin"))
    }

    #[test]
    fn soft_input_keypads_have_equal_width_columns_and_full_width_rows() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(412.0), px(1200.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<SoftInputGridHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        let container_w = 412.0 - tokens::SPACE_6 * 2.0; // 364.0
        let expected_col_w = (container_w - tokens::SPACE_1 * 2.0) / 3.0;

        for lbl in ["1 oo", "2 ABC", "3 DEF", "*", "0 +", "#"] {
            let b = app
                .screen()
                .layout(&format!("id:dial >> label:{lbl}"))
                .unwrap()
                .unwrap()
                .bounds;
            assert!(
                (b.size.width.0 - expected_col_w).abs() < 1.0,
                "PhoneDialerPad key `{lbl}` width {} != {expected_col_w}",
                b.size.width.0
            );
        }

        for lbl in ["1", "2", "3", "Backspace", "0", "OK"] {
            let b = app
                .screen()
                .layout(&format!("id:pin >> label:{lbl}"))
                .unwrap()
                .unwrap()
                .bounds;
            assert!(
                (b.size.width.0 - expected_col_w).abs() < 1.0,
                "PinPad key `{lbl}` width {} != {expected_col_w}",
                b.size.width.0
            );
        }

        let q_b = app.screen().layout("id:wf >> role:button[q]").unwrap().unwrap().bounds;
        let p_b = app.screen().layout("id:wf >> role:button[p]").unwrap().unwrap().bounds;
        let shift_b = app.screen().layout("id:wf >> label:Shift").unwrap().unwrap().bounds;
        let bksp_b = app.screen().layout("id:wf >> label:Backspace").unwrap().unwrap().bounds;
        let mode_b = app.screen().layout("id:wf >> label:123&").unwrap().unwrap().bounds;
        let enter_b = app.screen().layout("id:wf >> label:enter").unwrap().unwrap().bounds;
        assert!(
            (shift_b.origin.x.0 - q_b.origin.x.0).abs() < 1.0
                && (mode_b.origin.x.0 - q_b.origin.x.0).abs() < 1.0,
            "WordFlowKeyboard left edges should align: q={}, shift={}, mode={}",
            q_b.origin.x.0,
            shift_b.origin.x.0,
            mode_b.origin.x.0
        );
        let right0 = p_b.origin.x.0 + p_b.size.width.0;
        let right2 = bksp_b.origin.x.0 + bksp_b.size.width.0;
        let right3 = enter_b.origin.x.0 + enter_b.size.width.0;
        assert!(
            (right2 - right0).abs() < 1.0 && (right3 - right0).abs() < 1.0,
            "WordFlowKeyboard right edges should align: row0={right0}, row2={right2}, row3={right3}"
        );
    }
}
