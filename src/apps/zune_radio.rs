//! Built-in Zune Music+Video (`music`) and FM Radio (`radio`) applications.

use std::{collections::HashSet, rc::Rc};

use nsh_core::{
    element::{Painter, canvas},
    prelude::*,
};

use crate::{
    foundation::{
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        motion::{press_tilt, transition_colors},
        typography,
    },
    kernel::{AppKernel, LiveTileUpdate, NotificationItem, active_kernel, use_app_kernel},
    theme::{WpThemeHandle, scoped_theme},
    tokens,
    ui::{
        actions::{button_ghost, button_primary, button_secondary},
        choices::{slider, switch},
        fields::input,
        media::{MediaKind, media_player},
        shells::{panorama, panorama_section},
    },
};

#[derive(Clone, Debug, PartialEq)]
struct MediaEntry {
    path: SharedString,
    title: SharedString,
    artist: SharedString,
    album: SharedString,
    duration: f64,
    is_video: bool,
}

fn parse_meta_field(raw: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}=");
    for part in raw.split(';') {
        let trimmed = part.trim();
        let cleaned = trimmed
            .strip_prefix("audio-metadata:")
            .or_else(|| trimmed.strip_prefix("video-metadata:"))
            .unwrap_or(trimmed);
        if let Some(val) = cleaned.strip_prefix(&prefix) {
            let v = val.trim();
            if !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn load_vfs_media(kernel: &AppKernel) -> Vec<MediaEntry> {
    let vfs = kernel.vfs();
    let mut entries = Vec::new();
    for entry in vfs.walk("/") {
        let mime = entry.mime.to_ascii_lowercase();
        let is_audio = mime.starts_with("audio/") && !entry.path.starts_with("/Ringtones/");
        let is_video = mime.starts_with("video/");
        if !is_audio && !is_video {
            continue;
        }
        let raw = vfs.read_text(&entry.path).unwrap_or_default();
        let fallback_title = entry
            .name
            .rsplit_once('.')
            .map(|(s, _)| s.replace('_', " "))
            .unwrap_or_else(|| entry.name.to_string());
        let title = parse_meta_field(&raw, "title")
            .unwrap_or(fallback_title)
            .into();
        let artist = parse_meta_field(&raw, "artist")
            .unwrap_or_else(|| {
                if is_video {
                    "Lumia PureView".into()
                } else {
                    "Zune Artist".into()
                }
            })
            .into();
        let album = parse_meta_field(&raw, "album")
            .unwrap_or_else(|| {
                if is_video {
                    "Camera & Videos".into()
                } else {
                    "Phone Collection".into()
                }
            })
            .into();
        let duration = parse_meta_field(&raw, "duration")
            .and_then(|d| d.parse::<f64>().ok())
            .unwrap_or(if is_video { 45.0 } else { 195.0 })
            .max(10.0);
        entries.push(MediaEntry {
            path: entry.path,
            title,
            artist,
            album,
            duration,
            is_video,
        });
    }
    if entries.is_empty() {
        entries.push(MediaEntry {
            path: "/Music/Metro_Pulse.mp3".into(),
            title: "Metro Pulse".into(),
            artist: "Zune Sessions".into(),
            album: "Live Tiles".into(),
            duration: 214.0,
            is_video: false,
        });
    }
    entries
}

fn format_secs(secs: f64) -> String {
    let total = secs.max(0.0).round() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

fn music_initial_section(tab: Option<&str>) -> u32 {
    match tab.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("now playing") | Some("now-playing") | Some("playing") => 1,
        Some("playlists") => 2,
        Some("videos") => 3,
        _ => 0,
    }
}

/// Props for [`MusicVideoApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MusicVideoAppProps {
    /// Optional initial Panorama section (`"collection"`, `"now playing"`, `"playlists"`, `"videos"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`MusicVideoApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MusicVideoAppEvent {
    /// Emitted when the active track or video changes.
    TrackChange {
        /// Track or video title.
        title: SharedString,
        /// Artist or creator name.
        artist: SharedString,
    },
    /// Emitted when playback state changes.
    #[args(playing)]
    PlayStateChange(bool),
}

/// Zune-inspired Windows Phone 8.1 Music+Video hub (`id: "music"`).
#[component]
pub fn MusicVideoApp(props: MusicVideoAppProps, cx: Scope<MusicVideoAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let ver = kernel.use_version();
    let t = scoped_theme();

    let initial_tracks = load_vfs_media(&kernel);
    let default_path = initial_tracks
        .iter()
        .find(|m| !m.is_video)
        .or_else(|| initial_tracks.first())
        .map(|m| m.path.clone())
        .unwrap_or_else(|| "/Music/Metro_Pulse.mp3".into());

    let selected_path = signal(default_path);
    let is_playing = signal(false);
    let active_playlist = signal(SharedString::from("all songs"));
    let search_query = signal(SharedString::default());
    let favorites = signal(HashSet::<SharedString>::new());
    let active_section = signal(music_initial_section(
        props.initial_tab.get_untracked().as_deref(),
    ));

    let k_sync = kernel.clone();
    let sync_now_playing: Rc<dyn Fn(&MediaEntry, bool)> = Rc::new(move |entry: &MediaEntry, playing: bool| {
        let state_label = if playing { "Playing" } else { "Paused" };
        k_sync.push_tile_update(
            "music",
            LiveTileUpdate::new()
                .subtitle(format!("{} - {}", entry.title, entry.artist))
                .back(state_label, format!("{} ({})", entry.title, entry.album))
                .mode("flip"),
        );
    });

    let k_all_media = kernel.clone();
    let all_media = computed(move || {
        let _ = ver.get();
        load_vfs_media(&k_all_media)
    });

    let current_media = computed(move || {
        let list = all_media.get();
        let target = selected_path.get();
        list.iter()
            .find(|m| m.path == target)
            .cloned()
            .unwrap_or_else(|| list[0].clone())
    });

    let k_play = kernel.clone();
    let sync_play = sync_now_playing.clone();
    let select_and_play: Rc<dyn Fn(MediaEntry, bool)> = Rc::new(move |entry: MediaEntry, play: bool| {
        selected_path.set(entry.path.clone());
        is_playing.set(play);
        active_section.set(1);
        sync_play(&entry, play);
        cx.emit(MusicVideoAppEvent::TrackChange {
            title: entry.title,
            artist: entry.artist,
        });
        cx.emit(MusicVideoAppEvent::PlayStateChange(play));
    });

    let sync_step = sync_now_playing;
    let step_track = move |delta: isize| {
        let list: Vec<MediaEntry> = all_media
            .get_untracked()
            .into_iter()
            .filter(|m| !m.is_video)
            .collect();
        if list.is_empty() {
            return;
        }
        let cur = selected_path.get_untracked();
        let idx = list.iter().position(|m| m.path == cur).unwrap_or(0) as isize;
        let next_idx = (idx + delta).rem_euclid(list.len() as isize) as usize;
        let next = list[next_idx].clone();
        let playing = is_playing.get_untracked();
        selected_path.set(next.path.clone());
        sync_step(&next, playing);
        cx.emit(MusicVideoAppEvent::TrackChange {
            title: next.title,
            artist: next.artist,
        });
    };

    let k_vol = k_play.clone();
    let k_vol_set = k_play.clone();
    let k_vol_lbl = k_play.clone();
    let k_tile = k_play;

    let collection_section = panorama_section().header("collection").child(
        view()
            .w_full()
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(
                input()
                    .accessibility_label("Search music collection")
                    .placeholder("Filter songs or artists...")
                    .value(move || Some(search_query.get()))
                    .on_change(move |v: &SharedString| search_query.set(v.clone())),
            )
            .child({
                let select_col = select_and_play.clone();
                dynamic(move || {
                    let q = search_query.get().trim().to_lowercase();
                    let favs = favorites.get();
                    let cur_path = selected_path.get();
                    let tracks: Vec<MediaEntry> = all_media
                        .get()
                        .into_iter()
                        .filter(|m| !m.is_video)
                        .filter(|m| {
                            q.is_empty()
                                || m.title.to_lowercase().contains(&q)
                                || m.artist.to_lowercase().contains(&q)
                                || m.album.to_lowercase().contains(&q)
                        })
                        .collect();

                    if tracks.is_empty() {
                        return typography::body(text("no matching tracks in /Music"))
                            .text_color(move || t.subtle())
                            .into_element();
                    }

                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .children(tracks.into_iter().map({
                            let select_item = select_col.clone();
                            move |track| {
                                let is_cur = track.path == cur_path;
                                let is_fav = favs.contains(&track.path);
                                let t_play = track.clone();
                                let t_fav = track.path.clone();
                                let select_fn = select_item.clone();
                        transition_colors(
                            view()
                                .role(AccessibilityRole::Button)
                                .label(format!("Play {}", track.title))
                                .cursor_pointer()
                                .w_full()
                                .p(px(tokens::SPACE_3))
                                .bg(move || {
                                    if is_cur {
                                        t.accent().opacity(0.18)
                                    } else {
                                        t.surface()
                                    }
                                })
                                .border(px(tokens::BORDER))
                                .border_color(move || if is_cur { t.accent() } else { t.border() })
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(tokens::SPACE_2))
                                .active(|s| press_tilt(s, || false))
                                .on_press(move || {
                                    play_sound(WpSound::Tap);
                                    select_fn(t_play.clone(), true);
                                }),
                        )
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.0))
                                .flex_col()
                                .child(
                                    typography::title(text(track.title.clone()))
                                        .number_of_lines(1)
                                        .text_color(move || {
                                            if is_cur { t.accent() } else { t.foreground() }
                                        }),
                                )
                                .child(
                                    typography::caption(text(format!(
                                        "{} · {} · {}",
                                        track.artist,
                                        track.album,
                                        format_secs(track.duration)
                                    )))
                                    .tabular_nums()
                                    .number_of_lines(1)
                                    .text_color(move || t.subtle()),
                                ),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Favorite track")
                                .cursor_pointer()
                                .p(px(tokens::SPACE_2))
                                .on_press(move || {
                                    favorites.update(|set| {
                                        if !set.remove(&t_fav) {
                                            set.insert(t_fav.clone());
                                        }
                                    });
                                })
                                .child(icon(IconName::Heart).size(px(18.0)).text_color(
                                    move || {
                                        if is_fav { t.accent() } else { t.dim() }
                                    },
                                )),
                        )
                        .into_element()
                    }}))
                    .into_element()
            })}),
    );

    let step_next = step_track.clone();
    let step_prev = step_track;
    let now_playing_section = panorama_section().header("now playing").child(
        view()
            .w_full()
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(
                media_player()
                    .title(move || Some(current_media.get().title))
                    .artist(move || Some(current_media.get().artist))
                    .album(move || Some(current_media.get().album))
                    .duration(move || current_media.get().duration)
                    .kind(move || {
                        if current_media.get().is_video {
                            MediaKind::Video
                        } else {
                            MediaKind::Audio
                        }
                    })
                    .playing(move || Some(is_playing.get()))
                    .volume(move || {
                        let _ = ver.get();
                        let v = k_vol.settings().with_data(|d| d.media_volume);
                        Some((v as f64 / 30.0).clamp(0.0, 1.0))
                    })
                    .on_play_change(move |next: &bool| {
                        is_playing.set(*next);
                        let entry = current_media.get_untracked();
                        let state_label = if *next { "Playing" } else { "Paused" };
                        k_tile.push_tile_update(
                            "music",
                            LiveTileUpdate::new()
                                .subtitle(format!("{} - {}", entry.title, entry.artist))
                                .back(state_label, format!("{} ({})", entry.title, entry.album))
                                .mode("flip"),
                        );
                        cx.emit(MusicVideoAppEvent::PlayStateChange(*next));
                    })
                    .on_volume_change(move |vol: &f64| {
                        let scaled = (vol * 30.0).round().clamp(0.0, 30.0) as u32;
                        k_vol_set.settings().update(|s| s.media_volume = scaled);
                    })
                    .on_next(move || step_next(1))
                    .on_prev(move || step_prev(-1)),
            )
            .child(
                view()
                    .w_full()
                    .p(px(tokens::SPACE_3))
                    .bg(move || t.surface())
                    .border_1()
                    .border_color(move || t.border())
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        typography::caption(text(move || {
                            let _ = ver.get();
                            let v = k_vol_lbl.settings().with_data(|d| d.media_volume);
                            format!("queue: {} · system volume {v}/30", active_playlist.get())
                        }))
                        .tabular_nums()
                        .text_color(move || t.subtle()),
                    )
                    .child(
                        icon(IconName::Shuffle)
                            .size(px(16.0))
                            .text_color(move || t.accent()),
                    ),
            ),
    );

    let pl_select = select_and_play.clone();
    let playlists_section = panorama_section().header("playlists").child(
        view()
            .w_full()
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .children(
                [
                    ("all songs", "Every audio track in /Music"),
                    ("favorites", "Hearted songs from your collection"),
                    ("seattle focus", "Instrumental Metro & Acoustic cuts"),
                    ("commute mix", "High-energy live tile rhythms"),
                ]
                .into_iter()
                .map(move |(name, desc)| {
                    let pl_name = SharedString::from(name);
                    let pl_click = pl_name.clone();
                    let pl_bg = pl_name.clone();
                    let pl_bd = pl_name;
                    let pl_select = pl_select.clone();
                    transition_colors(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(name)
                            .cursor_pointer()
                            .w_full()
                            .p(px(tokens::SPACE_3))
                            .bg(move || {
                                if active_playlist.get() == pl_bg {
                                    t.accent().opacity(0.18)
                                } else {
                                    t.surface()
                                }
                            })
                            .border(px(tokens::BORDER))
                            .border_color(move || {
                                if active_playlist.get() == pl_bd {
                                    t.accent()
                                } else {
                                    t.border()
                                }
                            })
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_3))
                            .active(|s| press_tilt(s, || false))
                            .on_press(move || {
                                play_sound(WpSound::Tap);
                                active_playlist.set(pl_click.clone());
                                let list = all_media.get_untracked();
                                let favs = favorites.get_untracked();
                                let pick = if pl_click.as_ref() == "favorites" {
                                    list.iter()
                                        .find(|m| !m.is_video && favs.contains(&m.path))
                                        .cloned()
                                } else {
                                    None
                                }
                                .or_else(|| list.into_iter().find(|m| !m.is_video));
                                if let Some(entry) = pick {
                                    pl_select(entry, true);
                                }
                            }),
                    )
                    .child(
                        view()
                            .size(px(44.0))
                            .bg(move || t.accent())
                            .items_center()
                            .justify_center()
                            .child(
                                icon(IconName::Music)
                                    .size(px(20.0))
                                    .text_color(move || t.on_accent()),
                            ),
                    )
                    .child(
                        view()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex_col()
                            .child(
                                typography::subtitle(text(name)).text_color(move || t.foreground()),
                            )
                            .child(
                                typography::caption(text(desc))
                                    .text_color(move || t.subtle())
                                    .number_of_lines(1),
                            ),
                    )
                }),
            ),
    );

    let videos_section = panorama_section().header("videos").child({
        let select_vid = select_and_play.clone();
        dynamic(move || {
            let videos: Vec<MediaEntry> = all_media.get().into_iter().filter(|m| m.is_video).collect();
            if videos.is_empty() {
                return typography::body(text("no videos in /Videos"))
                    .text_color(move || t.subtle())
                    .into_element();
            }
            view()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_2))
                .children(videos.into_iter().map({
                    let select_vid_item = select_vid.clone();
                    move |vid| {
                        let vid_play = vid.clone();
                        let vid_select = select_vid_item.clone();
                transition_colors(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(format!("Play video {}", vid.title))
                        .cursor_pointer()
                        .w_full()
                        .p(px(tokens::SPACE_3))
                        .bg(move || t.surface())
                        .border(px(tokens::BORDER))
                        .border_color(move || t.border())
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_3))
                        .hover(|s| s.border_color(move || t.accent()))
                        .active(|s| press_tilt(s, || false))
                        .on_press(move || {
                            play_sound(WpSound::Tap);
                            vid_select(vid_play.clone(), true);
                        }),
                )
                .child(
                    view()
                        .size(px(52.0))
                        .bg(move || t.accent())
                        .items_center()
                        .justify_center()
                        .child(
                            icon(IconName::Video)
                                .size(px(24.0))
                                .text_color(move || t.on_accent()),
                        ),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex_col()
                        .child(
                            typography::title(text(vid.title))
                                .text_color(move || t.foreground())
                                .number_of_lines(1),
                        )
                        .child(
                            typography::caption(text(format!(
                                "{} · {}",
                                vid.path,
                                format_secs(vid.duration)
                            )))
                            .tabular_nums()
                            .text_color(move || t.subtle())
                            .number_of_lines(1),
                        ),
                )
            }}))
            .into_element()
    })});

    panorama()
        .title("music+video")
        .active(move || Some(active_section.get()))
        .on_change(move |idx: &u32| active_section.set(*idx))
        .child(collection_section)
        .child(now_playing_section)
        .child(playlists_section)
        .child(videos_section)
}

#[derive(Clone)]
struct FmPreset {
    freq: f64,
    call: &'static str,
    rds: &'static str,
}

const DEFAULT_FM_PRESETS: &[FmPreset] = &[
    FmPreset {
        freq: 88.5,
        call: "KPLU Jazz",
        rds: "Miles Davis - Blue in Green",
    },
    FmPreset {
        freq: 90.3,
        call: "KEXP Seattle",
        rds: "Live from Seattle Center",
    },
    FmPreset {
        freq: 94.9,
        call: "KUOW News",
        rds: "Puget Sound Morning Edition",
    },
    FmPreset {
        freq: 98.1,
        call: "KING Classical",
        rds: "Debussy - Clair de Lune",
    },
    FmPreset {
        freq: 103.7,
        call: "The Mountain",
        rds: "Fleetwood Mac - Dreams",
    },
    FmPreset {
        freq: 107.7,
        call: "The End",
        rds: "Pearl Jam - Even Flow",
    },
];

fn rds_for_frequency(freq: f64) -> (&'static str, &'static str) {
    for preset in DEFAULT_FM_PRESETS {
        if (preset.freq - freq).abs() < 0.15 {
            return (preset.call, preset.rds);
        }
    }
    ("FM Stereo", "RDS scanning local broadcast...")
}

type CanvasColor = nsh_core::color::Hsla;

fn resolve_canvas_color(t: WpThemeHandle, ac: AdaptiveColor) -> CanvasColor {
    if t.mode() == crate::theme::ThemeMode::Dark {
        ac.dark
    } else {
        ac.light
    }
}

/// Props for [`FmRadioApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FmRadioAppProps {
    /// Optional initial view parameter (`"tuner"` or `"presets"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`FmRadioApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FmRadioAppEvent {
    /// Emitted when tuned FM frequency changes (`87.5..=108.0` MHz).
    #[args(mhz)]
    FrequencyChange(f64),
    /// Emitted when the FM radio tuner is powered on or off.
    #[args(powered)]
    PowerChange(bool),
}

/// Windows Phone 8.1 FM Radio tuner (`id: "radio"`) with `87.5-108.0 MHz`
/// Metro frequency dial, preset stations, RDS readout, favorites, and speaker toggle.
#[component]
pub fn FmRadioApp(props: FmRadioAppProps, cx: Scope<FmRadioAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let _ver = kernel.use_version();
    let t = scoped_theme();

    let _initial = props.initial_tab.get_untracked();
    let frequency = signal(90.3_f64);
    let powered = signal(true);
    let speaker_mode = signal(false);
    let favorites = signal(vec![90.3_f64, 98.1]);
    let dial_width = signal(320.0_f32);

    let k_tile = kernel.clone();
    let set_freq: Rc<dyn Fn(f64)> = Rc::new(move |next: f64| {
        let clamped = (next.clamp(87.5, 108.0) * 10.0).round() / 10.0;
        frequency.set(clamped);
        let (call, rds) = rds_for_frequency(clamped);
        k_tile.push_tile_update(
            "radio",
            LiveTileUpdate::new()
                .subtitle(format!("{clamped:.1} MHz · {call}"))
                .back(call, rds),
        );
        cx.emit(FmRadioAppEvent::FrequencyChange(clamped));
    });
    let set_freq_slider = set_freq.clone();
    let set_freq_seek_prev = set_freq.clone();
    let set_freq_dec = set_freq.clone();
    let set_freq_inc = set_freq.clone();
    let set_freq_seek_next = set_freq.clone();
    let set_freq_presets = set_freq;

    let toggle_favorite = move || {
        let cur = frequency.get_untracked();
        favorites.update(|list| {
            if let Some(pos) = list.iter().position(|f| (*f - cur).abs() < 0.05) {
                list.remove(pos);
            } else {
                list.push(cur);
            }
        });
        play_sound(WpSound::Tap);
        trigger_haptic(WpHaptic::Selection);
    };

    let dial_canvas = canvas(move || {
        let w = dial_width.get().max(120.0);
        let h = 68.0_f32;
        let cur = frequency.get();
        let on = powered.get();

        let bg = resolve_canvas_color(t, t.surface());
        let tick_c = resolve_canvas_color(t, t.dim());
        let major_c = resolve_canvas_color(t, t.foreground().opacity(0.75));
        let needle_c = resolve_canvas_color(t, if on { t.accent() } else { t.disabled() });

        let mut p = Painter::new()
            .fill_color(bg)
            .fill_rect(px(0.0), px(0.0), px(w), px(h));

        // Draw tick marks across 87.5..=108.0 MHz centered around current frequency
        let px_per_mhz = 28.0_f32;
        let center_x = w * 0.5;
        let mut mhz = 87.5_f64;
        while mhz <= 108.05 {
            let x = center_x + ((mhz - cur) as f32) * px_per_mhz;
            if x >= -4.0 && x <= w + 4.0 {
                let tenth = (mhz * 10.0).round() as i32;
                let is_whole = tenth % 10 == 0;
                let is_half = tenth % 5 == 0;
                let tick_h = if is_whole {
                    28.0
                } else if is_half {
                    18.0
                } else {
                    10.0
                };
                p = p
                    .fill_color(if is_whole { major_c } else { tick_c })
                    .fill_rect(
                        px(x - 0.5),
                        px(h - tick_h),
                        px(if is_whole { 2.0 } else { 1.0 }),
                        px(tick_h),
                    );
            }
            mhz += 0.2;
        }

        // Accent center tuning needle
        p = p
            .fill_color(needle_c)
            .fill_rect(px(center_x - 1.5), px(4.0), px(3.0), px(h - 4.0));

        p.finish()
    })
    .w_full()
    .h(px(68.0));

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(
            scroll().flex_1().min_h(px(0.0)).scrollbar(false).child(
                view()
                    .w_full()
                    .px(px(tokens::SPACE_6))
                    .py(px(tokens::SPACE_4))
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                view()
                                    .flex_col()
                                    .child(
                                        typography::kicker(text("FM RADIO"))
                                            .text_color(move || t.accent()),
                                    )
                                    .child(
                                        typography::header(text("radio"))
                                            .text_color(move || t.foreground()),
                                    ),
                            )
                            .child(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label(move || {
                                        if powered.get() {
                                            "Turn radio off"
                                        } else {
                                            "Turn radio on"
                                        }
                                    })
                                    .cursor_pointer()
                                    .size(px(44.0))
                                    .rounded_full()
                                    .border_2()
                                    .border_color(move || {
                                        if powered.get() {
                                            t.accent()
                                        } else {
                                            t.control_border()
                                        }
                                    })
                                    .bg(move || {
                                        if powered.get() {
                                            t.accent()
                                        } else {
                                            AdaptiveColor::TRANSPARENT
                                        }
                                    })
                                    .items_center()
                                    .justify_center()
                                    .on_press(move || {
                                        let next = !powered.get_untracked();
                                        powered.set(next);
                                        play_sound(WpSound::Tap);
                                        cx.emit(FmRadioAppEvent::PowerChange(next));
                                    })
                                    .child(icon(IconName::Power).size(px(20.0)).text_color(
                                        move || {
                                            if powered.get() {
                                                t.on_accent()
                                            } else {
                                                t.foreground()
                                            }
                                        },
                                    )),
                            ),
                    )
                    // Frequency hero readout + RDS
                    .child(
                        view()
                            .w_full()
                            .p(px(tokens::SPACE_4))
                            .bg(move || t.surface())
                            .border_2()
                            .border_color(move || {
                                if powered.get() {
                                    t.accent()
                                } else {
                                    t.border()
                                }
                            })
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                view()
                                    .flex_row()
                                    .items_baseline()
                                    .justify_between()
                                    .child(
                                        view()
                                            .flex_row()
                                            .items_baseline()
                                            .gap(px(tokens::SPACE_2))
                                            .child(
                                                typography::panorama_title(text(move || {
                                                    format!("{:.1}", frequency.get())
                                                }))
                                                .tabular_nums()
                                                .text_color(move || {
                                                    if powered.get() {
                                                        t.foreground()
                                                    } else {
                                                        t.disabled()
                                                    }
                                                }),
                                            )
                                            .child(
                                                typography::title(text("MHz"))
                                                    .text_color(move || t.accent()),
                                            ),
                                    )
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label("Favorite station")
                                            .cursor_pointer()
                                            .p(px(tokens::SPACE_2))
                                            .on_press(toggle_favorite)
                                            .child(dynamic(move || {
                                                let cur = frequency.get();
                                                let is_fav = favorites
                                                    .get()
                                                    .iter()
                                                    .any(|f| (*f - cur).abs() < 0.05);
                                                icon(if is_fav {
                                                    IconName::Star
                                                } else {
                                                    IconName::Heart
                                                })
                                                .size(px(22.0))
                                                .text_color(move || {
                                                    if is_fav { t.accent() } else { t.subtle() }
                                                })
                                                .into_element()
                                            })),
                                    ),
                            )
                            .child(
                                typography::subtitle(text(move || {
                                    if !powered.get() {
                                        "radio off".to_string()
                                    } else {
                                        let (call, rds) = rds_for_frequency(frequency.get());
                                        format!("{call} · {rds}")
                                    }
                                }))
                                .text_color(move || t.subtle())
                                .number_of_lines(1),
                            )
                            .child(
                                view()
                                    .w_full()
                                    .border_1()
                                    .border_color(move || t.border())
                                    .on_layout(move |b: &Bounds<Points>| {
                                        dial_width.set(b.size.width.0.max(120.0));
                                    })
                                    .child(dial_canvas),
                            )
                            .child(
                                slider()
                                    .accessibility_label("FM frequency tuner")
                                    .min(87.5)
                                    .max(108.0)
                                    .step(0.1)
                                    .value(move || {
                                        Some(crate::SliderValue::Single(frequency.get()))
                                    })
                                    .on_change(move |v: &crate::SliderValue| {
                                        if let crate::SliderValue::Single(mhz) = v {
                                            set_freq_slider(*mhz);
                                        }
                                    }),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(tokens::SPACE_2))
                                    .child(button_ghost("<< seek").on_press(move || {
                                        let cur = frequency.get_untracked();
                                        let prev = DEFAULT_FM_PRESETS
                                            .iter()
                                            .rev()
                                            .find(|p| p.freq < cur - 0.15)
                                            .map(|p| p.freq)
                                            .unwrap_or(107.7);
                                        set_freq_seek_prev(prev);
                                    }))
                                    .child(button_secondary("-0.1").on_press(move || {
                                        set_freq_dec(frequency.get_untracked() - 0.1)
                                    }))
                                    .child(button_secondary("+0.1").on_press(move || {
                                        set_freq_inc(frequency.get_untracked() + 0.1)
                                    }))
                                    .child(button_ghost("seek >>").on_press(move || {
                                        let cur = frequency.get_untracked();
                                        let next = DEFAULT_FM_PRESETS
                                            .iter()
                                            .find(|p| p.freq > cur + 0.15)
                                            .map(|p| p.freq)
                                            .unwrap_or(88.5);
                                        set_freq_seek_next(next);
                                    })),
                            ),
                    )
                    // Output mode switch: Headset / Speaker
                    .child(
                        view()
                            .w_full()
                            .p(px(tokens::SPACE_3))
                            .bg(move || t.surface())
                            .border_1()
                            .border_color(move || t.border())
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                view()
                                    .w_full()
                                    .flex_col()
                                    .child(
                                        typography::body(text(move || {
                                            if speaker_mode.get() {
                                                "audio output: phone speaker"
                                            } else {
                                                "audio output: wired headset"
                                            }
                                        }))
                                        .text_color(move || t.foreground()),
                                    )
                                    .child(
                                        typography::caption(text(
                                            "headset cable acts as FM antenna",
                                        ))
                                        .text_color(move || t.subtle()),
                                    ),
                            )
                            .child(
                                switch()
                                    .accessibility_label("Speaker output")
                                    .on_label("Speaker")
                                    .off_label("Headset")
                                    .checked(move || Some(speaker_mode.get()))
                                    .on_change({
                                        let k_notify = kernel.clone();
                                        move |v: &bool| {
                                            speaker_mode.set(*v);
                                            let _ = k_notify.notify(
                                                NotificationItem::new(
                                                    "radio",
                                                    "FM Radio",
                                                    if *v {
                                                        "Switched output to phone speaker"
                                                    } else {
                                                        "Switched output to headset"
                                                    },
                                                )
                                                .icon(IconName::Volume),
                                            );
                                        }
                                    }),
                            ),
                    )
                    // Preset stations
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                typography::kicker(text("PRESETS & FAVORITES"))
                                    .text_color(move || t.subtle()),
                            )
                            .child(dynamic(move || {
                                let cur = frequency.get();
                                let favs = favorites.get();
                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(tokens::SPACE_2))
                                    .children(DEFAULT_FM_PRESETS.iter().map({
                                        let set_freq_row = set_freq_presets.clone();
                                        move |preset| {
                                            let is_cur = (preset.freq - cur).abs() < 0.15;
                                            let is_fav =
                                                favs.iter().any(|f| (*f - preset.freq).abs() < 0.15);
                                            let f_mhz = preset.freq;
                                            let sf = set_freq_row.clone();
                                            transition_colors(
                                                view()
                                                    .role(AccessibilityRole::Button)
                                                    .label(format!(
                                                        "{:.1} MHz {}",
                                                        preset.freq, preset.call
                                                    ))
                                                    .cursor_pointer()
                                                    .w_full()
                                                    .p(px(tokens::SPACE_3))
                                                    .bg(move || {
                                                        if is_cur {
                                                            t.accent().opacity(0.18)
                                                        } else {
                                                            t.surface()
                                                        }
                                                    })
                                                    .border(px(tokens::BORDER))
                                                    .border_color(move || {
                                                        if is_cur { t.accent() } else { t.border() }
                                                    })
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .on_press(move || {
                                                        play_sound(WpSound::Tap);
                                                        powered.set(true);
                                                        sf(f_mhz);
                                                    }),
                                            )
                                        .child(
                                            view()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(tokens::SPACE_3))
                                                .child(
                                                    typography::title(text(format!(
                                                        "{:.1}",
                                                        preset.freq
                                                    )))
                                                    .tabular_nums()
                                                    .text_color(move || {
                                                        if is_cur {
                                                            t.accent()
                                                        } else {
                                                            t.foreground()
                                                        }
                                                    }),
                                                )
                                                .child(
                                                    view()
                                                        .flex_col()
                                                        .child(
                                                            typography::body(text(preset.call))
                                                                .text_color(move || t.foreground()),
                                                        )
                                                        .child(
                                                            typography::caption(text(preset.rds))
                                                                .text_color(move || t.subtle()),
                                                        ),
                                                ),
                                        )
                                        .child(when(
                                            move || is_fav,
                                            move || {
                                                icon(IconName::Star)
                                                    .size(px(16.0))
                                                    .text_color(move || t.accent())
                                            },
                                        ))
                                    }}))
                                    .into_element()
                            })),
                    )
                    .child(button_primary("pin radio to start").on_press(move || {
                        let cur = frequency.get_untracked();
                        let (call, rds) = rds_for_frequency(cur);
                        kernel.tiles().pin(
                            crate::StartTileItem::new("radio", "FM Radio")
                                .size(crate::StartTileSize::Medium)
                                .icon(IconName::Volume)
                                .subtitle(format!("{cur:.1} MHz · {call}"))
                                .back(call, rds),
                        );
                    })),
            ),
        )
}

/// Registers [`MusicVideoApp`] and [`FmRadioApp`] in `registry`.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<MusicVideoApp>()
        .register::<FmRadioApp>();
}
