//! Windows Phone (Zune / Metro) media and ink controls:
//! - [`MediaPlayer`]: Zune-styled audio/video player with transport controls,
//!   scrubber timeline, equalizer visualizer, and runtime-safe simulated fallback
//! - [`InkPresenter`]: hardware-accelerated [`canvas`] handwriting and drawing
//!   surface with pressure-aware strokes, eraser, undo stack, and theme swatches.

use std::{cell::RefCell, rc::Rc, time::Duration};

use nsh_core::{
    AccessibilityState, KeyEvent, TouchEvent, TouchPhase, WheelEvent,
    audio::{AudioEvent, PlayerSettings},
    canvas::{LineCap, LineJoin},
    element::{AudioPlayer, ImageSrc, Painter, audio_available, audio_player, canvas, overlay, video},
    prelude::*,
};

use crate::{
    foundation::{
        drag_scroll::{claim_pointer, release_pointer},
        feedback::{WpHaptic, trigger_haptic},
        icons::{IconName, icon},
        interaction::{
            attach_pinch_zoom, attach_wheel_step, bind_system_back, safe_bottom, safe_left,
            safe_right, safe_top, touch_hit_slop, wheel_delta_points,
        },
        motion::{WpPresence, loops_paused, press_tilt, timing_fast, transition_colors},
        typography,
    },
    theme::{WpThemeHandle, scoped_theme},
    tokens,
};

// ============================================================================
// MediaPlayer (Zune Audio / Video Transport)
// ============================================================================

/// Media playback mode for [`MediaPlayer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum MediaKind {
    /// Automatically infer audio vs. video from `src` extension (default).
    #[default]
    Auto,
    /// Audio-only Zune player with square album art and optional visualizer.
    Audio,
    /// Video player backed by the platform `<video>` host element.
    Video,
}

/// Repeat mode for [`MediaPlayer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum MediaRepeatMode {
    /// Do not repeat after reaching the end of the track (default).
    #[default]
    Off,
    /// Loop the current track continuously.
    One,
    /// Repeat the playlist / queue (emits `Ended` and restarts).
    All,
}

impl MediaRepeatMode {
    fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::One => "one",
            Self::All => "all",
        }
    }
}

/// Props of [`MediaPlayer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MediaPlayerProps {
    /// Audio or video URI / asset path; falls back to simulated timeline when `None`.
    pub src: Prop<Option<SharedString>>,
    /// Media presentation kind (`"auto"`, `"audio"`, `"video"`).
    #[prop(default)]
    pub kind: Prop<MediaKind>,
    /// Track or video title rendered in `24pt` Light Metro display type.
    pub title: Prop<Option<SharedString>>,
    /// Artist or creator name.
    pub artist: Prop<Option<SharedString>>,
    /// Album or collection subtitle.
    pub album: Prop<Option<SharedString>>,
    /// Square album artwork URI or video poster image.
    pub artwork: Prop<Option<SharedString>>,
    /// Controlled playing state (`true` = playing, `false` = paused).
    pub playing: Prop<Option<bool>>,
    /// Initial playing state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_playing: Prop<bool>,
    /// Controlled playback position in seconds.
    pub position: Prop<Option<f64>>,
    /// Initial playback position in seconds when uncontrolled (default `0.0`).
    #[prop(default)]
    pub default_position: Prop<f64>,
    /// Track duration in seconds when media metadata is unavailable (default `180.0`).
    #[prop(default = 180.0)]
    pub duration: Prop<f64>,
    /// Controlled volume (`0.0..=1.0`, defaults to `0.8` when omitted).
    pub volume: Prop<Option<f64>>,
    /// Controlled muted state.
    pub muted: Prop<Option<bool>>,
    /// Initial muted state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_muted: Prop<bool>,
    /// Controlled repeat mode (`"off"`, `"one"`, `"all"`).
    pub repeat: Prop<Option<MediaRepeatMode>>,
    /// Initial repeat mode when uncontrolled (default `"off"`).
    #[prop(default)]
    pub default_repeat: Prop<MediaRepeatMode>,
    /// Controlled shuffle state.
    pub shuffle: Prop<Option<bool>>,
    /// Initial shuffle state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_shuffle: Prop<bool>,
    /// Renders a compact Zune mini transport bar when `true` (default `false`).
    #[prop(default)]
    pub compact: Prop<bool>,
    /// Shows animated Metro equalizer bars when playing (default `true`).
    #[prop(default = true)]
    pub show_visualizer: Prop<bool>,
}

/// Events emitted by [`MediaPlayer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MediaPlayerEvent {
    /// Emitted when play/pause state changes.
    #[args(playing)]
    PlayChange(bool),
    /// Emitted when playback position changes or is scrubbed (seconds).
    #[args(position)]
    PositionChange(f64),
    /// Emitted when the user presses Next track.
    Next,
    /// Emitted when the user presses Previous track.
    Prev,
    /// Emitted when volume changes (`0.0..=1.0`).
    #[args(volume)]
    VolumeChange(f64),
    /// Emitted when mute state changes.
    #[args(muted)]
    MutedChange(bool),
    /// Emitted when repeat mode cycles.
    #[args(repeat)]
    RepeatChange(MediaRepeatMode),
    /// Emitted when shuffle toggles.
    #[args(shuffle)]
    ShuffleChange(bool),
    /// Emitted when playback reaches the end of the track.
    Ended,
    /// Emitted when the underlying media backend reports an error.
    #[args(message)]
    Error(SharedString),
}

fn is_video_uri(uri: &str) -> bool {
    let lower = uri.split('?').next().unwrap_or(uri).to_ascii_lowercase();
    lower.ends_with(".mp4")
        || lower.ends_with(".mov")
        || lower.ends_with(".webm")
        || lower.ends_with(".m4v")
        || lower.ends_with(".mkv")
}

fn format_mm_ss(seconds: f64) -> String {
    let secs = if seconds.is_finite() {
        seconds.max(0.0).floor() as u64
    } else {
        0
    };
    let mins = secs / 60;
    let rem = secs % 60;
    format!("{mins:02}:{rem:02}")
}

type CanvasColor = nsh_core::color::Hsla;

fn resolve_canvas_color(t: WpThemeHandle, ac: AdaptiveColor) -> CanvasColor {
    if t.mode() == crate::theme::ThemeMode::Dark {
        ac.dark
    } else {
        ac.light
    }
}

fn transport_circle_button(
    t: WpThemeHandle,
    icon_name: IconName,
    label_str: &'static str,
    primary: bool,
    on_click: impl Fn() + 'static,
) -> View {
    let side = if primary { 48.0 } else { 40.0 };
    let glyph = if primary { 22.0 } else { 18.0 };
    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(label_str)
            .focusable(true)
            .cursor_pointer()
            .size(px(side))
            .rounded_full()
            .border(px(tokens::BORDER))
            .border_color(move || {
                if primary {
                    t.accent()
                } else {
                    t.control_border()
                }
            })
            .bg(move || {
                if primary {
                    t.accent()
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .text_color(move || {
                if primary {
                    t.on_accent()
                } else {
                    t.foreground()
                }
            })
            .flex_row()
            .items_center()
            .justify_center()
            .hover(move |s| {
                s.bg(move || t.accent())
                    .border_color(move || t.accent())
                    .text_color(move || t.on_accent())
            })
            .active(|s| press_tilt(s, || false))
            .on_press(on_click),
    )
    .child(icon(icon_name).size(px(glyph)))
}

/// Windows Phone Zune-styled audio and video [`MediaPlayer`] with circular
/// transport controls, scrubber bar, `tabular_nums` counters, animated Metro
/// equalizer visualizer, native [`video`] / [`audio_player`] hooks, and a
/// deterministic simulated timeline fallback for headless tests or `src == None`.
#[component]
pub fn MediaPlayer(props: MediaPlayerProps, cx: Scope<MediaPlayerEvent>) -> impl IntoElement {
    let t = scoped_theme();

    let own_playing = signal(props.default_playing.get_untracked());
    let own_position = signal(props.default_position.get_untracked().max(0.0));
    let own_volume = signal(0.8_f64);
    let own_muted = signal(props.default_muted.get_untracked());
    let own_repeat = signal(props.default_repeat.get_untracked());
    let own_shuffle = signal(props.default_shuffle.get_untracked());

    let discovered_duration = signal(None::<f64>);
    let buffering = signal(false);
    let audio_backend_active = signal(false);
    let scrub_width = signal(280.0_f32);
    let scrubbing = signal(false);
    let volume_width = signal(120.0_f32);
    let volume_dragging = signal(false);
    let viz_phase = signal(0_u32);
    let video_ref = element_ref();

    let is_playing = computed(move || props.playing.get().unwrap_or_else(|| own_playing.get()));
    let current_position =
        computed(move || props.position.get().unwrap_or_else(|| own_position.get()));
    let effective_duration = computed(move || {
        discovered_duration
            .get()
            .filter(|d| d.is_finite() && *d > 0.0)
            .unwrap_or_else(|| props.duration.get().max(1.0))
    });
    let current_volume = computed(move || {
        props
            .volume
            .get()
            .unwrap_or_else(|| own_volume.get())
            .clamp(0.0, 1.0)
    });
    let is_muted = computed(move || props.muted.get().unwrap_or_else(|| own_muted.get()));
    let current_repeat =
        computed(move || props.repeat.get().unwrap_or_else(|| own_repeat.get()));
    let is_shuffle = computed(move || props.shuffle.get().unwrap_or_else(|| own_shuffle.get()));
    let is_video = computed(move || match props.kind.get() {
        MediaKind::Video => true,
        MediaKind::Audio => false,
        MediaKind::Auto => props.src.get().as_deref().is_some_and(is_video_uri),
    });

    let audio_handle: Stored<Rc<RefCell<Option<AudioPlayer>>>> =
        stored(Rc::new(RefCell::new(None)));

    let set_playing = move |next: bool| {
        if props.playing.get_untracked().is_none() {
            own_playing.set(next);
        }
        if let Some(player) = audio_handle.get().borrow().as_ref() {
            if next {
                player.play();
            } else {
                player.pause();
            }
        }
        cx.emit(MediaPlayerEvent::PlayChange(next));
    };

    let seek_to = move |sec: f64| {
        let dur = effective_duration.get_untracked();
        let clamped = sec.clamp(0.0, dur);
        if props.position.get_untracked().is_none() {
            own_position.set(clamped);
        }
        if is_video.get_untracked() {
            video_ref.seek(clamped);
        }
        if let Some(player) = audio_handle.get().borrow().as_ref() {
            player.seek(Duration::from_secs_f64(clamped));
        }
        cx.emit(MediaPlayerEvent::PositionChange(clamped));
    };

    let set_volume = move |next: f64| {
        let clamped = next.clamp(0.0, 1.0);
        if props.volume.get_untracked().is_none() {
            own_volume.set(clamped);
        }
        if let Some(player) = audio_handle.get().borrow().as_ref() {
            let mut settings = player.settings();
            settings.volume = if is_muted.get_untracked() {
                0.0
            } else {
                clamped as f32
            };
            player.set_settings(settings);
        }
        cx.emit(MediaPlayerEvent::VolumeChange(clamped));
    };

    let toggle_muted = move || {
        let next = !is_muted.get_untracked();
        if props.muted.get_untracked().is_none() {
            own_muted.set(next);
        }
        if let Some(player) = audio_handle.get().borrow().as_ref() {
            let mut settings = player.settings();
            settings.volume = if next {
                0.0
            } else {
                current_volume.get_untracked() as f32
            };
            player.set_settings(settings);
        }
        cx.emit(MediaPlayerEvent::MutedChange(next));
    };

    let cycle_repeat = move || {
        let next = current_repeat.get_untracked().next();
        if props.repeat.get_untracked().is_none() {
            own_repeat.set(next);
        }
        if let Some(player) = audio_handle.get().borrow().as_ref() {
            let mut settings = player.settings();
            settings.looped = next == MediaRepeatMode::One;
            player.set_settings(settings);
        }
        cx.emit(MediaPlayerEvent::RepeatChange(next));
    };

    let toggle_shuffle = move || {
        let next = !is_shuffle.get_untracked();
        if props.shuffle.get_untracked().is_none() {
            own_shuffle.set(next);
        }
        cx.emit(MediaPlayerEvent::ShuffleChange(next));
    };

    // Guarded native AudioPlayer lifecycle when src is audio and engine runtime is active.
    let audio_task: Stored<Option<Spawned<()>>> = stored(None);
    effect(move || {
        let src = props.src.get();
        let video_mode = is_video.get();

        if let Some(prev) = audio_task.replace(None) {
            prev.cancel();
        }
        if let Some(prev_player) = audio_handle.get().borrow_mut().take() {
            prev_player.close();
        }
        audio_backend_active.set(false);
        discovered_duration.set(None);

        let Some(url) = src else {
            return;
        };
        if video_mode || try_os().is_none() {
            return;
        }

        let handle_slot = audio_handle.get();
        let task = spawn(async move {
            if !audio_available().await {
                return;
            }
            let mut settings = PlayerSettings::default();
            settings.volume = if is_muted.get_untracked() {
                0.0
            } else {
                current_volume.get_untracked() as f32
            };
            settings.looped = current_repeat.get_untracked() == MediaRepeatMode::One;

            let player = audio_player(&url, settings);
            if is_playing.get_untracked() {
                player.play();
            } else {
                player.preload();
            }
            audio_backend_active.set(true);
            *handle_slot.borrow_mut() = Some(player);

            loop {
                let next_event = std::future::poll_fn(|task_cx| {
                    let mut guard = handle_slot.borrow_mut();
                    let Some(p) = guard.as_mut() else {
                        return std::task::Poll::Ready(None);
                    };
                    p.poll_next(task_cx)
                })
                .await;
                let Some(ev) = next_event else {
                    break;
                };
                match ev {
                    AudioEvent::Load { duration } => {
                        if let Some(d) = duration {
                            discovered_duration.set(Some(d.as_secs_f64()));
                        }
                    }
                    AudioEvent::Playing => {
                        if props.playing.get_untracked().is_none() {
                            own_playing.set(true);
                        }
                    }
                    AudioEvent::Paused => {
                        if props.playing.get_untracked().is_none() {
                            own_playing.set(false);
                        }
                    }
                    AudioEvent::Progress { position, duration } => {
                        if let Some(d) = duration {
                            discovered_duration.set(Some(d.as_secs_f64()));
                        }
                        let pos = position.as_secs_f64();
                        if props.position.get_untracked().is_none() {
                            own_position.set(pos);
                        }
                        cx.emit(MediaPlayerEvent::PositionChange(pos));
                    }
                    AudioEvent::Buffer { buffering: buf } => {
                        buffering.set(buf);
                    }
                    AudioEvent::Ended => {
                        if props.playing.get_untracked().is_none() {
                            own_playing.set(false);
                        }
                        cx.emit(MediaPlayerEvent::Ended);
                    }
                    AudioEvent::Failed { message, .. } => {
                        audio_backend_active.set(false);
                        cx.emit(MediaPlayerEvent::Error(SharedString::from(message)));
                    }
                    _ => {}
                }
            }
        });
        audio_task.replace(Some(task));
    });

    // Keep native AudioPlayer settings synced with reactive volume/mute/repeat.
    effect(move || {
        let vol = if is_muted.get() {
            0.0
        } else {
            current_volume.get() as f32
        };
        let looped = current_repeat.get() == MediaRepeatMode::One;
        if let Some(player) = audio_handle.get().borrow().as_ref() {
            let mut settings = player.settings();
            settings.volume = vol;
            settings.looped = looped;
            player.set_settings(settings);
        }
    });

    // Simulated timeline & Metro EQ visualizer timer fallback (runs when playing and no native stream drives progress).
    let sim_gen = signal(0_u64);
    effect(move || {
        let _tick = viz_phase.get();
        let playing = is_playing.get();
        let paused_loops = loops_paused();
        let has_native =
            audio_backend_active.get() || (is_video.get() && props.src.get().is_some());
        let generation = sim_gen.with_untracked(|g| g.wrapping_add(1));
        sim_gen.set(generation);

        if playing && !paused_loops && try_os().is_some() {
            set_timeout(Duration::from_millis(250), move || {
                if sim_gen.try_get() != Some(generation) || !is_playing.get_untracked() {
                    return;
                }
                if !has_native {
                    let dur = effective_duration.get_untracked();
                    let next_pos = current_position.get_untracked() + 0.25;
                    if next_pos >= dur {
                        match current_repeat.get_untracked() {
                            MediaRepeatMode::One => {
                                if props.position.get_untracked().is_none() {
                                    own_position.set(0.0);
                                }
                                cx.emit(MediaPlayerEvent::PositionChange(0.0));
                            }
                            MediaRepeatMode::All => {
                                if props.position.get_untracked().is_none() {
                                    own_position.set(0.0);
                                }
                                cx.emit(MediaPlayerEvent::Ended);
                                cx.emit(MediaPlayerEvent::PositionChange(0.0));
                            }
                            MediaRepeatMode::Off => {
                                if props.position.get_untracked().is_none() {
                                    own_position.set(dur);
                                }
                                if props.playing.get_untracked().is_none() {
                                    own_playing.set(false);
                                }
                                cx.emit(MediaPlayerEvent::PositionChange(dur));
                                cx.emit(MediaPlayerEvent::PlayChange(false));
                                cx.emit(MediaPlayerEvent::Ended);
                                return;
                            }
                        }
                    } else {
                        if props.position.get_untracked().is_none() {
                            own_position.set(next_pos);
                        }
                        cx.emit(MediaPlayerEvent::PositionChange(next_pos));
                    }
                }
                viz_phase.update(|p| *p = p.wrapping_add(1));
            });
        }
    });

    let progress_fraction = computed(move || {
        let dur = effective_duration.get().max(0.001);
        (current_position.get() / dur).clamp(0.0, 1.0) as f32
    });

    let scrub_from_x = move |x: f32| {
        let w = scrub_width.get_untracked().max(1.0);
        let frac = (x / w).clamp(0.0, 1.0) as f64;
        seek_to(frac * effective_duration.get_untracked());
    };

    let vol_from_x = move |x: f32| {
        let w = volume_width.get_untracked().max(1.0);
        let frac = (x / w).clamp(0.0, 1.0) as f64;
        set_volume(frac);
    };

    let artwork_tile = move |side: f32| {
        view()
            .size(px(side))
            .flex_shrink_0()
            .bg(move || t.inset())
            .border_1()
            .border_color(move || t.border())
            .overflow_hidden()
            .flex_row()
            .items_center()
            .justify_center()
            .child(dynamic(move || {
                if let Some(art) = props.artwork.get() {
                    image(art)
                        .size_full()
                        .object_fit(ResizeMode::Cover)
                        .into_element()
                } else {
                    let ic = if is_video.get() {
                        IconName::Video
                    } else {
                        IconName::Music
                    };
                    icon(ic)
                        .size(px((side * 0.42).max(18.0)))
                        .text_color(move || t.accent())
                        .into_element()
                }
            }))
    };

    let make_visualizer_canvas = move || when(
        move || props.show_visualizer.get() && !props.compact.get(),
        move || {
            canvas(move || {
                let phase = viz_phase.get();
                let active = is_playing.get() && !loops_paused() && !reduce_motion();
                let bar_c = resolve_canvas_color(t, t.accent());
                let idle_c = resolve_canvas_color(t, t.dim());
                let mut p = Painter::new();
                let count = 12_usize;
                let w = 132.0_f32;
                let h = 24.0_f32;
                let gap = 3.0_f32;
                let bar_w = (w - gap * ((count - 1) as f32)) / (count as f32);
                for i in 0..count {
                    let level = if active {
                        let angle = (phase as f32) * 0.75 + (i as f32) * 0.62;
                        0.22 + 0.78 * ((angle.sin() * 0.5 + 0.5) * 0.75 + 0.25 * ((i % 3) as f32 / 2.0))
                    } else if is_playing.get() {
                        0.45 + 0.25 * ((i % 3) as f32 / 2.0)
                    } else {
                        0.18
                    };
                    let bh = (h * level).max(3.0);
                    let x = (i as f32) * (bar_w + gap);
                    let y = h - bh;
                    p = p
                        .fill_color(if active || is_playing.get() { bar_c } else { idle_c })
                        .fill_rect(px(x), px(y), px(bar_w), px(bh));
                }
                p.finish()
            })
            .w(px(132.0))
            .h(px(24.0))
        },
    );

    let make_video_stage = move || when(
        move || is_video.get() && props.src.get().is_some() && !props.compact.get(),
        move || {
            let src_url = props.src.get().unwrap_or_default().to_string();
            let mut v = video(src_url)
                .element_ref(&video_ref)
                .w_full()
                .h(px(200.0))
                .bg(move || t.background())
                .paused(move || !is_playing.get())
                .muted(is_muted)
                .volume(move || current_volume.get() as f32)
                .repeat(move || current_repeat.get() == MediaRepeatMode::One)
                .controls(false)
                .on_load(move |info: &VideoInfo| {
                    if info.duration > 0.0 {
                        discovered_duration.set(Some(info.duration as f64));
                    }
                })
                .on_progress(move |prog: &VideoProgress| {
                    if prog.duration > 0.0 {
                        discovered_duration.set(Some(prog.duration as f64));
                    }
                    let pos = prog.current_time as f64;
                    if props.position.get_untracked().is_none() {
                        own_position.set(pos);
                    }
                    cx.emit(MediaPlayerEvent::PositionChange(pos));
                })
                .on_buffer(move |buf: &bool| buffering.set(*buf))
                .on_end(move || {
                    if props.playing.get_untracked().is_none() {
                        own_playing.set(false);
                    }
                    cx.emit(MediaPlayerEvent::Ended);
                })
                .on_error(move |msg: &str| {
                    cx.emit(MediaPlayerEvent::Error(SharedString::from(msg.to_owned())));
                });
            if let Some(poster_url) = props.artwork.get() {
                v = v.poster(poster_url.to_string());
            }
            v
        },
    );

    view()
        .w_full()
        .child(dynamic(move || {
            if props.compact.get() {
                view()
                    .w_full()
                    .h(px(64.0))
                    .bg(move || t.chrome())
                    .border_t_1()
                    .border_color(move || t.border())
                    .flex_col()
                    .justify_between()
                    .child(
                        view()
                            .flex_1()
                            .px(px(tokens::SPACE_3))
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_3))
                            .child(artwork_tile(44.0))
                            .child(
                                view()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .flex_col()
                                    .child(
                                        typography::body(text(move || {
                                            props
                                                .title
                                                .get()
                                                .unwrap_or_else(|| SharedString::from("no track"))
                                        }))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .number_of_lines(1)
                                        .text_color(move || t.foreground()),
                                    )
                                    .child(
                                        typography::caption(text(move || {
                                            props
                                                .artist
                                                .get()
                                                .unwrap_or_else(|| SharedString::from("zune media"))
                                        }))
                                        .number_of_lines(1)
                                        .text_color(move || t.subtle()),
                                    ),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_2))
                                    .child(transport_circle_button(
                                        t,
                                        IconName::SkipPrev,
                                        "Previous track",
                                        false,
                                        move || cx.emit(MediaPlayerEvent::Prev),
                                    ))
                                    .child(dynamic(move || {
                                        let playing = is_playing.get();
                                        transport_circle_button(
                                            t,
                                            if playing {
                                                IconName::Pause
                                            } else {
                                                IconName::Play
                                            },
                                            if playing { "Pause" } else { "Play" },
                                            true,
                                            move || set_playing(!is_playing.get_untracked()),
                                        )
                                        .into_element()
                                    }))
                                    .child(transport_circle_button(
                                        t,
                                        IconName::SkipNext,
                                        "Next track",
                                        false,
                                        move || cx.emit(MediaPlayerEvent::Next),
                                    )),
                            ),
                    )
                    .child(
                        view()
                            .w_full()
                            .h(px(tokens::ACCENT_BAR))
                            .bg(move || t.inset())
                            .child(
                                view()
                                    .h_full()
                                    .w(move || relative(progress_fraction.get()))
                                    .bg(move || t.accent()),
                            ),
                    )
                    .into_element()
            } else {
                let stage_w = signal(320.0_f32);
                let last_tap = stored(None::<(f64, f32)>);
                view()
                    .w_full()
                    .focusable(true)
                    .p(px(tokens::SPACE_4))
                    .bg(move || t.surface())
                    .border_2()
                    .border_color(move || t.border())
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .on_layout(move |b: &Bounds<Points>| {
                        stage_w.set(b.size.width.0.max(1.0));
                    })
                    .on_key_down(move |ev: &KeyEvent| match ev.key.as_str() {
                        " " => set_playing(!is_playing.get_untracked()),
                        "ArrowLeft" => seek_to(current_position.get_untracked() - 5.0),
                        "ArrowRight" => seek_to(current_position.get_untracked() + 5.0),
                        "ArrowUp" => set_volume(current_volume.get_untracked() + 0.05),
                        "ArrowDown" => set_volume(current_volume.get_untracked() - 0.05),
                        "m" | "M" => toggle_muted(),
                        _ => {}
                    })
                    .on_touch(move |ev: &TouchEvent| {
                        if ev.phase != TouchPhase::End {
                            return;
                        }
                        if let Some(pt) = ev.points.first() {
                            let x = pt.location.x.0;
                            let now_ms = ev.timestamp;
                            if let Some((prev_ms, prev_x)) = last_tap.get()
                                && (now_ms - prev_ms).abs() < 320.0
                                && (x - prev_x).abs() < 48.0
                            {
                                last_tap.replace(None);
                                trigger_haptic(WpHaptic::Light);
                                let half = stage_w.get_untracked() * 0.5;
                                let delta = if x < half { -10.0 } else { 10.0 };
                                seek_to(current_position.get_untracked() + delta);
                            } else {
                                last_tap.replace(Some((now_ms, x)));
                            }
                        }
                    })
                    .child(make_video_stage())
                    .child(
                        view()
                            .w_full()
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_4))
                            .child(when(
                                move || !is_video.get() || props.src.get().is_none(),
                                move || artwork_tile(104.0),
                            ))
                            .child(
                                view()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .flex_col()
                                    .gap(px(tokens::SPACE_1))
                                    .child(
                                        typography::kicker(text(move || {
                                            if buffering.get() {
                                                SharedString::from("BUFFERING")
                                            } else if is_video.get() {
                                                SharedString::from("NOW PLAYING VIDEO")
                                            } else {
                                                SharedString::from("ZUNE MUSIC")
                                            }
                                        }))
                                        .text_color(move || t.accent()),
                                    )
                                    .child(
                                        typography::title(text(move || {
                                            props
                                                .title
                                                .get()
                                                .unwrap_or_else(|| SharedString::from("Untitled Track"))
                                        }))
                                        .number_of_lines(1)
                                        .text_color(move || t.foreground()),
                                    )
                                    .child(dynamic(move || {
                                        props.artist.get().map(|a| {
                                            typography::body(text(a))
                                                .number_of_lines(1)
                                                .text_color(move || t.subtle())
                                                .into_element()
                                        })
                                    }))
                                    .child(dynamic(move || {
                                        props.album.get().map(|al| {
                                            typography::caption(text(al))
                                                .number_of_lines(1)
                                                .text_color(move || t.dim())
                                                .into_element()
                                        })
                                    }))
                                    .child(make_visualizer_canvas()),
                            ),
                    )
                    .child(
                        // Scrubber timeline (44pt touch hit-box)
                        view()
                            .w_full()
                            .flex_col()
                            .gap(px(tokens::SPACE_1))
                            .child(
                                attach_wheel_step(
                                    view()
                                        .role(AccessibilityRole::Adjustable)
                                        .label("Playback timeline")
                                        .focusable(true)
                                        .cursor_pointer()
                                        .w_full()
                                        .h(px(tokens::TOUCH_TARGET))
                                        .justify_center()
                                        .on_layout(move |b: &Bounds<Points>| {
                                            scrub_width.set(b.size.width.0.max(1.0));
                                        })
                                        .on_touch(move |ev: &TouchEvent| {
                                            if let Some(pt) = ev.points.first() {
                                                match ev.phase {
                                                    TouchPhase::Start => {
                                                        claim_pointer(pt.id);
                                                        scrubbing.set(true);
                                                        scrub_from_x(pt.location.x.0);
                                                    }
                                                    TouchPhase::Move => {
                                                        if scrubbing.get_untracked() {
                                                            scrub_from_x(pt.location.x.0);
                                                        }
                                                    }
                                                    TouchPhase::End | TouchPhase::Cancel => {
                                                        release_pointer(pt.id);
                                                        scrubbing.set(false);
                                                    }
                                                }
                                            }
                                        }),
                                    true,
                                    move |dir| {
                                        seek_to(current_position.get_untracked() + (dir as f64) * 5.0);
                                    },
                                )
                                .child(
                                        view()
                                            .relative()
                                            .w_full()
                                            .h(px(4.0))
                                            .bg(move || t.inset())
                                            .child(
                                                view()
                                                    .h_full()
                                                    .w(move || relative(progress_fraction.get()))
                                                    .bg(move || t.accent()),
                                            ),
                                    ),
                            )
                            .child(
                                view()
                                    .w_full()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        typography::caption(text(move || {
                                            format_mm_ss(current_position.get())
                                        }))
                                        .tabular_nums()
                                        .text_color(move || t.foreground()),
                                    )
                                    .child(
                                        typography::caption(text(move || {
                                            let rem = (effective_duration.get()
                                                - current_position.get())
                                            .max(0.0);
                                            format!("-{}", format_mm_ss(rem))
                                        }))
                                        .tabular_nums()
                                        .text_color(move || t.subtle()),
                                    ),
                            ),
                    )
                    .child(
                        // Transport + secondary controls
                        view()
                            .w_full()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_2))
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label(move || {
                                                format!("Repeat: {}", current_repeat.get().label())
                                            })
                                            .focusable(true)
                                            .cursor_pointer()
                                            .h(px(36.0))
                                            .hit_slop(touch_hit_slop(44.0, 36.0))
                                            .px(px(tokens::SPACE_2))
                                            .border_1()
                                            .border_color(move || {
                                                if current_repeat.get() != MediaRepeatMode::Off {
                                                    t.accent()
                                                } else {
                                                    t.border()
                                                }
                                            })
                                            .flex_row()
                                            .items_center()
                                            .gap(px(tokens::SPACE_1))
                                            .on_press(cycle_repeat)
                                            .child(icon(IconName::Repeat).size(px(14.0)).text_color(
                                                move || {
                                                    if current_repeat.get() != MediaRepeatMode::Off {
                                                        t.accent()
                                                    } else {
                                                        t.subtle()
                                                    }
                                                },
                                            ))
                                            .child(
                                                typography::caption(text(move || {
                                                    current_repeat.get().label()
                                                }))
                                                .text_color(move || {
                                                    if current_repeat.get() != MediaRepeatMode::Off {
                                                        t.accent()
                                                    } else {
                                                        t.subtle()
                                                    }
                                                }),
                                            ),
                                    )
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label("Shuffle")
                                            .accessibility_state(move || AccessibilityState {
                                                selected: is_shuffle.get(),
                                                ..AccessibilityState::default()
                                            })
                                            .focusable(true)
                                            .cursor_pointer()
                                            .h(px(36.0))
                                            .hit_slop(touch_hit_slop(44.0, 36.0))
                                            .px(px(tokens::SPACE_2))
                                            .border_1()
                                            .border_color(move || {
                                                if is_shuffle.get() {
                                                    t.accent()
                                                } else {
                                                    t.border()
                                                }
                                            })
                                            .flex_row()
                                            .items_center()
                                            .gap(px(tokens::SPACE_1))
                                            .on_press(toggle_shuffle)
                                            .child(icon(IconName::Refresh).size(px(14.0)).text_color(
                                                move || {
                                                    if is_shuffle.get() {
                                                        t.accent()
                                                    } else {
                                                        t.subtle()
                                                    }
                                                },
                                            ))
                                            .child(
                                                typography::caption(text("shuffle")).text_color(
                                                    move || {
                                                        if is_shuffle.get() {
                                                            t.accent()
                                                        } else {
                                                            t.subtle()
                                                        }
                                                    },
                                                ),
                                            ),
                                    ),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_3))
                                    .child(transport_circle_button(
                                        t,
                                        IconName::SkipPrev,
                                        "Previous track",
                                        false,
                                        move || cx.emit(MediaPlayerEvent::Prev),
                                    ))
                                    .child(dynamic(move || {
                                        let playing = is_playing.get();
                                        transport_circle_button(
                                            t,
                                            if playing {
                                                IconName::Pause
                                            } else {
                                                IconName::Play
                                            },
                                            if playing { "Pause" } else { "Play" },
                                            true,
                                            move || set_playing(!is_playing.get_untracked()),
                                        )
                                        .into_element()
                                    }))
                                    .child(transport_circle_button(
                                        t,
                                        IconName::SkipNext,
                                        "Next track",
                                        false,
                                        move || cx.emit(MediaPlayerEvent::Next),
                                    )),
                            )
                            .child(
                                // Mute + volume bar
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_2))
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label(move || {
                                                if is_muted.get() { "Unmute" } else { "Mute" }
                                            })
                                            .focusable(true)
                                            .cursor_pointer()
                                            .size(px(36.0))
                                            .hit_slop(touch_hit_slop(36.0, 36.0))
                                            .flex_row()
                                            .items_center()
                                            .justify_center()
                                            .on_press(toggle_muted)
                                            .child(dynamic(move || {
                                                let muted = is_muted.get();
                                                icon(if muted {
                                                    IconName::Mute
                                                } else {
                                                    IconName::Volume
                                                })
                                                .size(px(18.0))
                                                .text_color(move || {
                                                    if muted {
                                                        t.danger()
                                                    } else {
                                                        t.foreground()
                                                    }
                                                })
                                                .into_element()
                                            })),
                                    )
                                    .child(
                                        attach_wheel_step(
                                            view()
                                                .role(AccessibilityRole::Adjustable)
                                                .label("Volume")
                                                .focusable(true)
                                                .cursor_pointer()
                                                .w(px(76.0))
                                                .h(px(36.0))
                                                .hit_slop(touch_hit_slop(76.0, 36.0))
                                                .justify_center()
                                                .on_layout(move |b: &Bounds<Points>| {
                                                    volume_width.set(b.size.width.0.max(1.0));
                                                })
                                                .on_touch(move |ev: &TouchEvent| {
                                                    if let Some(pt) = ev.points.first() {
                                                        match ev.phase {
                                                            TouchPhase::Start => {
                                                                claim_pointer(pt.id);
                                                                volume_dragging.set(true);
                                                                vol_from_x(pt.location.x.0);
                                                            }
                                                            TouchPhase::Move => {
                                                                if volume_dragging.get_untracked() {
                                                                    vol_from_x(pt.location.x.0);
                                                                }
                                                            }
                                                            TouchPhase::End | TouchPhase::Cancel => {
                                                                release_pointer(pt.id);
                                                                volume_dragging.set(false);
                                                            }
                                                        }
                                                    }
                                                }),
                                            false,
                                            move |dir| {
                                                let delta = if dir < 0 { 0.05 } else { -0.05 };
                                                set_volume(current_volume.get_untracked() + delta);
                                            },
                                        )
                                        .child(
                                                view()
                                                    .w_full()
                                                    .h(px(4.0))
                                                    .bg(move || t.inset())
                                                    .child(
                                                        view()
                                                            .h_full()
                                                            .w(move || {
                                                                let v = if is_muted.get() {
                                                                    0.0
                                                                } else {
                                                                    current_volume.get() as f32
                                                                };
                                                                relative(v)
                                                            })
                                                            .bg(move || t.accent()),
                                                    ),
                                            ),
                                    ),
                            ),
                    )
                    .into_element()
            }
        }))
}

// ============================================================================
// InkPresenter (Handwriting & Vector Ink Canvas)
// ============================================================================

/// Semantic color role for an [`InkStroke`], resolved dynamically from the active theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum InkColorRole {
    /// Theme `PhoneForegroundBrush`.
    Foreground,
    /// Theme `PhoneAccentBrush` (default).
    #[default]
    Accent,
    /// Theme destructive `danger` brush.
    Danger,
    /// Theme `success` brush.
    Success,
    /// Theme `warning` brush.
    Warning,
    /// Theme `contrast_bg` high-contrast ink brush.
    Contrast,
}

impl InkColorRole {
    /// All semantic ink color roles in toolbar display order.
    pub const ALL: &'static [InkColorRole] = &[
        Self::Accent,
        Self::Foreground,
        Self::Danger,
        Self::Success,
        Self::Warning,
        Self::Contrast,
    ];

    fn adaptive(self, t: WpThemeHandle) -> AdaptiveColor {
        match self {
            Self::Foreground => t.foreground(),
            Self::Accent => t.accent(),
            Self::Danger => t.danger(),
            Self::Success => t.success(),
            Self::Warning => t.warning(),
            Self::Contrast => t.contrast_bg(),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Foreground => "Foreground",
            Self::Accent => "Accent",
            Self::Danger => "Red",
            Self::Success => "Green",
            Self::Warning => "Amber",
            Self::Contrast => "Contrast",
        }
    }
}

/// Single sampled pointer/stylus point inside an [`InkStroke`].
#[derive(Debug, Clone, Copy, PartialEq, Default, JsObject)]
pub struct InkPoint {
    /// Horizontal coordinate in points relative to the ink canvas.
    pub x: f32,
    /// Vertical coordinate in points relative to the ink canvas.
    pub y: f32,
    /// Normalized pen/touch pressure (`0.0..=1.0`, default `0.5`).
    pub pressure: f32,
}

impl InkPoint {
    /// Creates a new [`InkPoint`].
    pub fn new(x: f32, y: f32, pressure: f32) -> Self {
        Self {
            x,
            y,
            pressure: pressure.clamp(0.0, 1.0),
        }
    }
}

/// Vector ink stroke drawn on [`InkPresenter`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct InkStroke {
    /// Unique stroke identifier.
    pub id: SharedString,
    /// Semantic theme color role of the stroke.
    #[prop(default)]
    pub color: InkColorRole,
    /// Base stroke width in points.
    pub width: f32,
    /// Ordered polyline samples along the stroke path.
    pub points: Vec<InkPoint>,
}

/// Props of [`InkPresenter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InkPresenterProps {
    /// Controlled stroke list.
    pub strokes: Prop<Option<Vec<InkStroke>>>,
    /// Initial strokes when uncontrolled.
    #[prop(default)]
    pub default_strokes: Prop<Vec<InkStroke>>,
    /// Base stroke width in points (default `3.0`).
    #[prop(default = 3.0)]
    pub stroke_width: Prop<f32>,
    /// Active pen color role (default `"accent"`).
    #[prop(default)]
    pub color: Prop<InkColorRole>,
    /// Enables stroke-intersection eraser mode (default `false`).
    #[prop(default)]
    pub eraser: Prop<bool>,
    /// Disables drawing and erasing when `true` (default `false`).
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Optional explicit canvas width in points.
    pub width: Prop<Option<f32>>,
    /// Canvas height in points (default `260.0`).
    #[prop(default = 260.0)]
    pub height: Prop<f32>,
    /// Displays the pen color/width/eraser/undo/clear toolbar (default `true`).
    #[prop(default = true)]
    pub show_toolbar: Prop<bool>,
}

/// Events emitted by [`InkPresenter`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InkPresenterEvent {
    /// Emitted when a new ink stroke begins.
    StrokeStart,
    /// Emitted when a completed ink stroke is committed.
    #[args(stroke)]
    StrokeEnd(InkStroke),
    /// Emitted whenever the stroke collection changes (draw, erase, undo, clear).
    #[args(strokes)]
    StrokesChange(Vec<InkStroke>),
    /// Emitted when the canvas is cleared.
    Clear,
}

fn dist_sq_point_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let abx = bx - ax;
    let aby = by - ay;
    let len_sq = abx * abx + aby * aby;
    if len_sq <= f32::EPSILON {
        let dx = px - ax;
        let dy = py - ay;
        return dx * dx + dy * dy;
    }
    let t = (((px - ax) * abx + (py - ay) * aby) / len_sq).clamp(0.0, 1.0);
    let cx = ax + t * abx;
    let cy = ay + t * aby;
    let dx = px - cx;
    let dy = py - cy;
    dx * dx + dy * dy
}

fn stroke_hits_point(stroke: &InkStroke, x: f32, y: f32, radius: f32) -> bool {
    let r = radius + stroke.width.max(1.0) * 0.5;
    let r_sq = r * r;
    if stroke.points.is_empty() {
        return false;
    }
    if stroke.points.len() == 1 {
        let p = stroke.points[0];
        let dx = x - p.x;
        let dy = y - p.y;
        return dx * dx + dy * dy <= r_sq;
    }
    stroke.points.windows(2).any(|w| {
        dist_sq_point_to_segment(x, y, w[0].x, w[0].y, w[1].x, w[1].y) <= r_sq
    })
}

/// Hardware-accelerated [`canvas`] handwriting & ink presenter supporting
/// mouse/touch strokes, semantic theme colors, stroke-width selection,
/// stroke-intersection eraser, undo history, and clear.
#[component]
pub fn InkPresenter(props: InkPresenterProps, cx: Scope<InkPresenterEvent>) -> impl IntoElement {
    let t = scoped_theme();

    let own_strokes = signal(props.default_strokes.get_untracked());
    let undo_stack = signal(Vec::<Vec<InkStroke>>::new());
    let redo_stack = signal(Vec::<Vec<InkStroke>>::new());
    let active_stroke = signal(None::<InkStroke>);
    let next_id = signal(1_u64);
    let canvas_size = signal((320.0_f32, props.height.get_untracked()));

    // Local toolbar overrides (sync cleanly with prop changes via defaults)
    let own_color = signal(props.color.get_untracked());
    let own_width = signal(props.stroke_width.get_untracked().max(1.0));
    let own_eraser = signal(props.eraser.get_untracked());

    effect(move || {
        own_color.set(props.color.get());
    });
    effect(move || {
        own_width.set(props.stroke_width.get().max(1.0));
    });
    effect(move || {
        own_eraser.set(props.eraser.get());
    });

    let all_strokes =
        computed(move || props.strokes.get().unwrap_or_else(|| own_strokes.get()));

    let commit_strokes = move |next: Vec<InkStroke>, push_undo: bool| {
        if push_undo {
            let prev = all_strokes.get_untracked();
            undo_stack.update(|stack| {
                if stack.len() >= 32 {
                    stack.remove(0);
                }
                stack.push(prev);
            });
            redo_stack.set(Vec::new());
        }
        if props.strokes.get_untracked().is_none() {
            own_strokes.set(next.clone());
        }
        cx.emit(InkPresenterEvent::StrokesChange(next));
    };

    let do_undo = move || {
        let popped = undo_stack.with_untracked(|s| s.last().cloned());
        if let Some(prev) = popped {
            let current = all_strokes.get_untracked();
            undo_stack.update(|s| {
                s.pop();
            });
            redo_stack.update(|s| {
                if s.len() >= 32 {
                    s.remove(0);
                }
                s.push(current);
            });
            commit_strokes(prev, false);
        }
    };

    let do_redo = move || {
        let popped = redo_stack.with_untracked(|s| s.last().cloned());
        if let Some(next) = popped {
            let current = all_strokes.get_untracked();
            redo_stack.update(|s| {
                s.pop();
            });
            undo_stack.update(|s| {
                if s.len() >= 32 {
                    s.remove(0);
                }
                s.push(current);
            });
            commit_strokes(next, false);
        }
    };

    let erase_at = move |x: f32, y: f32| {
        let cur = all_strokes.get_untracked();
        let before = cur.len();
        let filtered: Vec<InkStroke> = cur
            .into_iter()
            .filter(|s| !stroke_hits_point(s, x, y, 12.0))
            .collect();
        if filtered.len() != before {
            commit_strokes(filtered, true);
        }
    };

    let begin_input = move |x: f32, y: f32, pressure: f32| {
        if props.readonly.get_untracked() {
            return;
        }
        if own_eraser.get_untracked() {
            erase_at(x, y);
            return;
        }
        let cur = next_id.get_untracked();
        next_id.set(cur.wrapping_add(1));
        let id = SharedString::from(format!("stroke-{cur}"));
        let stroke = InkStroke {
            id,
            color: own_color.get_untracked(),
            width: own_width.get_untracked(),
            points: vec![InkPoint::new(x, y, pressure)],
        };
        active_stroke.set(Some(stroke));
        cx.emit(InkPresenterEvent::StrokeStart);
    };

    let move_input = move |x: f32, y: f32, pressure: f32| {
        if props.readonly.get_untracked() {
            return;
        }
        if own_eraser.get_untracked() {
            erase_at(x, y);
            return;
        }
        active_stroke.update(|slot| {
            if let Some(stroke) = slot {
                if let Some(last) = stroke.points.last() {
                    let dx = x - last.x;
                    let dy = y - last.y;
                    if dx * dx + dy * dy < 1.5 {
                        return;
                    }
                }
                stroke.points.push(InkPoint::new(x, y, pressure));
            }
        });
    };

    let end_input = move || {
        let Some(finished) = active_stroke.with_untracked(|s| s.clone()) else {
            return;
        };
        active_stroke.set(None);
        if finished.points.is_empty() {
            return;
        }
        let mut next = all_strokes.get_untracked();
        next.push(finished.clone());
        commit_strokes(next, true);
        cx.emit(InkPresenterEvent::StrokeEnd(finished));
    };

    let toolbar = when(
        move || props.show_toolbar.get(),
        move || {
            let widths = [2.0_f32, 4.0, 8.0];
            view()
                .w_full()
                .p(px(tokens::SPACE_2))
                .bg(move || t.chrome())
                .border_b_1()
                .border_color(move || t.border())
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(tokens::SPACE_2))
                .child(
                    // Color swatches
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_1))
                        .children(
                            InkColorRole::ALL
                                .iter()
                                .copied()
                                .map(move |role| {
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label(role.label())
                                        .focusable(true)
                                        .cursor_pointer()
                                        .size(px(24.0))
                                        .hit_slop(touch_hit_slop(24.0, 24.0))
                                        .border_2()
                                        .border_color(move || {
                                            if !own_eraser.get() && own_color.get() == role {
                                                t.control_border()
                                            } else {
                                                t.border()
                                            }
                                        })
                                        .bg(move || role.adaptive(t))
                                        .on_press(move || {
                                            own_eraser.set(false);
                                            own_color.set(role);
                                        })
                                        .into_element()
                                })
                                .collect::<Vec<_>>(),
                        ),
                )
                .child(
                    // Width selector
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_1))
                        .children(
                            widths
                                .into_iter()
                                .map(move |w| {
                                    let lbl = format!("{w:.0}pt pen");
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label(lbl)
                                        .focusable(true)
                                        .cursor_pointer()
                                        .size(px(28.0))
                                        .hit_slop(touch_hit_slop(28.0, 28.0))
                                        .border_1()
                                        .border_color(move || {
                                            if !own_eraser.get()
                                                && (own_width.get() - w).abs() < 0.5
                                            {
                                                t.accent()
                                            } else {
                                                t.border()
                                            }
                                        })
                                        .flex_row()
                                        .items_center()
                                        .justify_center()
                                        .on_press(move || {
                                            own_eraser.set(false);
                                            own_width.set(w);
                                        })
                                        .child(
                                            view()
                                                .size(px((w * 1.8).clamp(4.0, 14.0)))
                                                .rounded_full()
                                                .bg(move || t.foreground()),
                                        )
                                        .into_element()
                                })
                                .collect::<Vec<_>>(),
                        ),
                )
                .child(
                    // Pen / Eraser / Undo / Clear
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_1))
                        .child(
                            timing_fast(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label("Toggle eraser")
                                    .focusable(true)
                                    .cursor_pointer()
                                    .h(px(28.0))
                                    .hit_slop(touch_hit_slop(44.0, 28.0))
                                    .px(px(tokens::SPACE_2))
                                    .border_1()
                                    .border_color(move || {
                                        if own_eraser.get() {
                                            t.accent()
                                        } else {
                                            t.border()
                                        }
                                    })
                                    .bg(move || {
                                        if own_eraser.get() {
                                            t.accent()
                                        } else {
                                            AdaptiveColor::TRANSPARENT
                                        }
                                    })
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_1))
                                    .on_press(move || own_eraser.update(|e| *e = !*e)),
                            )
                            .child(icon(IconName::Brush).size(px(14.0)).text_color(move || {
                                if own_eraser.get() {
                                    t.on_accent()
                                } else {
                                    t.foreground()
                                }
                            }))
                            .child(
                                typography::caption(text(move || {
                                    if own_eraser.get() { "eraser" } else { "pen" }
                                }))
                                .text_color(move || {
                                    if own_eraser.get() {
                                        t.on_accent()
                                    } else {
                                        t.foreground()
                                    }
                                }),
                            ),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Undo ink stroke")
                                .focusable(true)
                                .cursor_pointer()
                                .size(px(28.0))
                                .hit_slop(touch_hit_slop(28.0, 28.0))
                                .border_1()
                                .border_color(move || t.border())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .on_press(do_undo)
                                .child(
                                    icon(IconName::Undo)
                                        .size(px(14.0))
                                        .text_color(move || t.foreground()),
                                ),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Redo ink stroke")
                                .focusable(true)
                                .cursor_pointer()
                                .size(px(28.0))
                                .hit_slop(touch_hit_slop(28.0, 28.0))
                                .border_1()
                                .border_color(move || t.border())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .on_press(do_redo)
                                .child(
                                    icon(IconName::Redo)
                                        .size(px(14.0))
                                        .text_color(move || t.foreground()),
                                ),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Clear ink")
                                .focusable(true)
                                .cursor_pointer()
                                .size(px(28.0))
                                .hit_slop(touch_hit_slop(28.0, 28.0))
                                .border_1()
                                .border_color(move || t.border())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .on_press(move || {
                                    if !all_strokes.get_untracked().is_empty() {
                                        commit_strokes(Vec::new(), true);
                                    }
                                    cx.emit(InkPresenterEvent::Clear);
                                })
                                .child(
                                    icon(IconName::Trash)
                                        .size(px(14.0))
                                        .text_color(move || t.danger()),
                                ),
                        ),
                )
        },
    );

    let drawing_canvas = canvas(move || {
        let (cw, ch) = canvas_size.get();
        let bg = resolve_canvas_color(t, t.surface());
        let grid_c = resolve_canvas_color(t, t.border().opacity(0.45));
        let strokes = all_strokes.get();
        let live = active_stroke.get();

        let mut p = Painter::new()
            .fill_color(bg)
            .fill_rect(px(0.0), px(0.0), px(cw), px(ch))
            .stroke_color(grid_c)
            .line_width(1.0);

        let step = 28.0_f32;
        let mut y = step;
        while y < ch {
            p = p
                .begin_path()
                .move_to(px(0.0), px(y))
                .line_to(px(cw), px(y))
                .stroke();
            y += step;
        }

        let draw_stroke = |mut painter: Painter, s: &InkStroke| -> Painter {
            if s.points.is_empty() {
                return painter;
            }
            let sc = resolve_canvas_color(t, s.color.adaptive(t));
            let w = s.width.max(1.0);
            if s.points.len() == 1 {
                let pt = s.points[0];
                let r = (w * (0.65 + pt.pressure * 0.5)).max(1.0);
                return painter
                    .fill_color(sc)
                    .begin_path()
                    .arc(px(pt.x), px(pt.y), px(r * 0.5), 0.0, std::f32::consts::TAU)
                    .fill();
            }
            painter = painter
                .stroke_color(sc)
                .line_cap(LineCap::Round)
                .line_join(LineJoin::Round);
            for seg in s.points.windows(2) {
                let pressure_scale = 0.75 + ((seg[0].pressure + seg[1].pressure) * 0.5) * 0.5;
                painter = painter
                    .line_width((w * pressure_scale).max(1.0))
                    .begin_path()
                    .move_to(px(seg[0].x), px(seg[0].y))
                    .line_to(px(seg[1].x), px(seg[1].y))
                    .stroke();
            }
            painter
        };

        for s in &strokes {
            p = draw_stroke(p, s);
        }
        if let Some(ref s) = live {
            p = draw_stroke(p, s);
        }
        p.finish()
    })
    .size_full();

    view()
        .flex_col()
        .focusable(true)
        .on_key_down(move |ev: &KeyEvent| {
            let mod_key = ev.modifiers.ctrl || ev.modifiers.cmd;
            if !mod_key {
                return;
            }
            match ev.key.as_str() {
                "z" | "Z" if ev.modifiers.shift => do_redo(),
                "z" | "Z" => do_undo(),
                "y" | "Y" => do_redo(),
                _ => {}
            }
        })
        .style_with(move |s| match props.width.get() {
            Some(w) => s.w(px(w)),
            None => s.w_full(),
        })
        .border_2()
        .border_color(move || t.control_border())
        .bg(move || t.surface())
        .child(toolbar)
        .child(
            view()
                .role(AccessibilityRole::Image)
                .label("Ink canvas")
                .w_full()
                .h(move || px(props.height.get().max(80.0)))
                .overflow_hidden()
                .cursor(Cursor::Crosshair)
                .on_layout(move |b: &Bounds<Points>| {
                    canvas_size.set((b.size.width.0.max(1.0), b.size.height.0.max(1.0)));
                })
                .on_touch(move |ev: &TouchEvent| {
                    if let Some(pt) = ev.points.first() {
                        let p = if pt.pressure > 0.0 { pt.pressure } else { 0.6 };
                        match ev.phase {
                            TouchPhase::Start => {
                                claim_pointer(pt.id);
                                if pt.eraser {
                                    erase_at(pt.location.x.0, pt.location.y.0);
                                } else {
                                    begin_input(pt.location.x.0, pt.location.y.0, p);
                                }
                            }
                            TouchPhase::Move => {
                                if pt.eraser {
                                    erase_at(pt.location.x.0, pt.location.y.0);
                                } else {
                                    move_input(pt.location.x.0, pt.location.y.0, p);
                                }
                            }
                            TouchPhase::End | TouchPhase::Cancel => {
                                release_pointer(pt.id);
                                end_input();
                            }
                        }
                    }
                })
                .child(drawing_canvas),
        )
}

// ============================================================================
// ImageViewer (Full-Screen Metro Photo Lightbox with Pinch-Zoom, Pan & Swipe)
// ============================================================================

/// A single photo item displayed inside [`ImageViewer`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ImageViewerItem {
    /// Image source URI or asset path.
    pub src: SharedString,
    /// Optional photo title displayed in the top Metro bar.
    #[prop(skip_none)]
    pub title: Option<SharedString>,
    /// Optional photo caption displayed in the bottom bar.
    #[prop(skip_none)]
    pub caption: Option<SharedString>,
}

impl ImageViewerItem {
    /// Creates a new [`ImageViewerItem`] from an image URI or asset path.
    pub fn new(src: impl Into<SharedString>) -> Self {
        Self {
            src: src.into(),
            title: None,
            caption: None,
        }
    }

    /// Sets the photo title.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the photo caption.
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }
}

/// Props of [`ImageViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageViewerProps {
    /// Controlled open state of the lightbox.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Photos shown in the lightbox gallery.
    #[prop(default)]
    pub items: Prop<Vec<ImageViewerItem>>,
    /// Controlled active photo index.
    pub index: Prop<Option<usize>>,
    /// Initial active photo index when uncontrolled (default `0`).
    #[prop(default)]
    pub default_index: Prop<usize>,
    /// Minimum zoom factor (default `1.0`).
    #[prop(default = 1.0)]
    pub min_zoom: Prop<f32>,
    /// Maximum zoom factor (default `4.0`).
    #[prop(default = 4.0)]
    pub max_zoom: Prop<f32>,
    /// Shows the Metro top/bottom chrome bars when `true` (default `true`).
    #[prop(default = true)]
    pub show_chrome: Prop<bool>,
}

/// Events emitted by [`ImageViewer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageViewerEvent {
    /// Lightbox open state changed.
    #[args(open)]
    OpenChange(bool),
    /// Active photo index changed.
    #[args(index)]
    IndexChange(usize),
    /// Current zoom level changed.
    #[args(zoom)]
    ZoomChange(f32),
}

/// Full-screen Windows Phone photo lightbox supporting mobile two-finger pinch
/// zoom, desktop trackpad pinch & mouse wheel zoom, double-tap/click zoom,
/// pan while zoomed, horizontal swipe between photos, swipe-down to dismiss,
/// keyboard shortcuts (`ArrowLeft`/`ArrowRight`/`+`/`-`/`0`/`Escape`), and
/// four-sided `safe_area()` insets.
#[component]
pub fn ImageViewer(props: ImageViewerProps, cx: Scope<ImageViewerEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_open = signal(props.default_open.get_untracked());
    let own_index = signal(props.default_index.get_untracked());
    let zoom = signal(1.0_f32);
    let pan_x = signal(0.0_f32);
    let pan_y = signal(0.0_f32);
    let chrome_visible = signal(props.show_chrome.get_untracked());
    let stage_size = signal((360.0_f32, 640.0_f32));

    let is_open = computed(move || props.open.get().unwrap_or_else(|| own_open.get()));
    let active_index = computed(move || {
        let len = props.items.with(Vec::len);
        if len == 0 {
            0
        } else {
            props
                .index
                .get()
                .unwrap_or_else(|| own_index.get())
                .min(len - 1)
        }
    });

    let reset_transform = move || {
        zoom.set(1.0);
        pan_x.set(0.0);
        pan_y.set(0.0);
    };

    let set_open = Rc::new(move |next: bool| {
        if !next {
            reset_transform();
        }
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(ImageViewerEvent::OpenChange(next));
    });

    let set_index = move |next: usize| {
        let len = props.items.with_untracked(Vec::len);
        if len == 0 {
            return;
        }
        let clamped = next.min(len - 1);
        if clamped != active_index.get_untracked() {
            reset_transform();
            trigger_haptic(WpHaptic::Selection);
            if props.index.get_untracked().is_none() {
                own_index.set(clamped);
            }
            cx.emit(ImageViewerEvent::IndexChange(clamped));
        }
    };

    let set_zoom = move |next: f32| {
        let lo = props.min_zoom.get_untracked().max(0.5);
        let hi = props.max_zoom.get_untracked().max(lo);
        let clamped = next.clamp(lo, hi);
        if (clamped - zoom.get_untracked()).abs() > 0.005 {
            zoom.set(clamped);
            if clamped <= 1.02 {
                pan_x.set(0.0);
                pan_y.set(0.0);
            }
            cx.emit(ImageViewerEvent::ZoomChange(clamped));
        }
    };

    let presence = WpPresence::with_default(move || is_open.get());
    let close_sys = set_open.clone();
    bind_system_back(
        move || is_open.get_untracked() && !presence.closing.get_untracked(),
        move || close_sys(false),
    );
    let viewer_active = move || is_open.get_untracked() && !presence.closing.get_untracked();
    {
        let close_esc = set_open.clone();
        on_key("escape", move |_| {
            if viewer_active() {
                close_esc(false);
            }
        });
        on_key("left", move |_| {
            if viewer_active() {
                let cur = active_index.get_untracked();
                if cur > 0 {
                    set_index(cur - 1);
                }
            }
        });
        on_key("right", move |_| {
            if viewer_active() {
                let len = props.items.with_untracked(Vec::len);
                let cur = active_index.get_untracked();
                if cur + 1 < len {
                    set_index(cur + 1);
                }
            }
        });
        for plus in ["=", "plus"] {
            on_key(plus, move |_| {
                if viewer_active() {
                    set_zoom(zoom.get_untracked() * 1.25);
                }
            });
        }
        on_key("-", move |_| {
            if viewer_active() {
                set_zoom(zoom.get_untracked() / 1.25);
            }
        });
        on_key("0", move |_| {
            if viewer_active() {
                set_zoom(1.0);
            }
        });
    }

    when(
        move || presence.mounted.get(),
        move || {
            let close_cancel = set_open.clone();
            let close_btn = set_open.clone();
            let close_swipe = set_open.clone();
            let drag_start = stored(None::<(u32, f32, f32, f32, f32)>);
            let drag_moved = stored(false);
            let last_tap = stored(None::<(f64, f32, f32)>);
            let stage_ref = element_ref();
            let focus_ref = stage_ref.clone();
            set_timeout(Duration::ZERO, move || focus_ref.focus());

            let stage = attach_pinch_zoom(
                view()
                    .element_ref(&stage_ref)
                    .size_full()
                    .focusable(true)
                    .pointer_events(move || presence.pointer_events())
                    .bind_opacity(&presence.progress)
                    .bg(move || t.background())
                    .text_color(move || t.foreground())
                    .flex_col()
                    .justify_between()
                    .on_layout(move |b: &Bounds<Points>| {
                        stage_size.set((b.size.width.0.max(1.0), b.size.height.0.max(1.0)));
                    })
                    .on_wheel(move |ev: &WheelEvent| {
                        let (_, dy) = wheel_delta_points(ev);
                        if dy.abs() > 0.5 {
                            let factor = if dy < 0.0 { 1.15 } else { 1.0 / 1.15 };
                            set_zoom(zoom.get_untracked() * factor);
                        }
                    })
                    .on_touch(move |ev: &TouchEvent| {
                        let Some(pt) = ev.points.first() else {
                            return;
                        };
                        let (x, y) = (f32::from(pt.page.x), f32::from(pt.page.y));
                        match ev.phase {
                            TouchPhase::Start => {
                                drag_moved.replace(false);
                                drag_start.replace(Some((
                                    pt.id,
                                    x,
                                    y,
                                    pan_x.get_untracked(),
                                    pan_y.get_untracked(),
                                )));
                            }
                            TouchPhase::Move => {
                                if let Some((pid, sx, sy, px0, py0)) = drag_start.get()
                                    && pid == pt.id
                                {
                                    let dx = x - sx;
                                    let dy = y - sy;
                                    if dx.hypot(dy) > 8.0 {
                                        drag_moved.replace(true);
                                    }
                                    let z = zoom.get_untracked();
                                    if z > 1.05 {
                                        let (sw, sh) = stage_size.get_untracked();
                                        let max_x = sw * (z - 1.0) * 0.5;
                                        let max_y = sh * (z - 1.0) * 0.5;
                                        pan_x.set((px0 + dx).clamp(-max_x, max_x));
                                        pan_y.set((py0 + dy).clamp(-max_y, max_y));
                                    }
                                }
                            }
                            TouchPhase::End => {
                                if let Some((pid, sx, sy, _, _)) = drag_start.replace(None)
                                    && pid == pt.id
                                {
                                    let dx = x - sx;
                                    let dy = y - sy;
                                    let z = zoom.get_untracked();
                                    if !drag_moved.get() {
                                        let now_ms = ev.timestamp;
                                        if let Some((prev_ms, tx0, ty0)) = last_tap.get()
                                            && (now_ms - prev_ms).abs() < 320.0
                                            && (x - tx0).hypot(y - ty0) < 32.0
                                        {
                                            last_tap.replace(None);
                                            trigger_haptic(WpHaptic::Light);
                                            if z > 1.2 {
                                                set_zoom(1.0);
                                            } else {
                                                set_zoom(2.5);
                                            }
                                        } else {
                                            last_tap.replace(Some((now_ms, x, y)));
                                            chrome_visible.update(|v| *v = !*v);
                                        }
                                    } else if z <= 1.05 {
                                        if dy > 72.0 && dy.abs() > dx.abs() * 1.3 {
                                            close_swipe(false);
                                        } else if dx.abs() > 56.0 && dx.abs() > dy.abs() * 1.2 {
                                            let cur = active_index.get_untracked();
                                            let len = props.items.with_untracked(Vec::len);
                                            if dx < 0.0 && cur + 1 < len {
                                                set_index(cur + 1);
                                            } else if dx > 0.0 && cur > 0 {
                                                set_index(cur - 1);
                                            }
                                        }
                                    }
                                }
                            }
                            TouchPhase::Cancel => {
                                drag_start.replace(None);
                            }
                        }
                    }),
                move |factor| {
                    set_zoom(zoom.get_untracked() * factor);
                },
            );

            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || presence.pointer_events())
                .on_cancel(move || {
                    if !presence.closing.get_untracked() {
                        close_cancel(false);
                    }
                })
                .child(
                    stage
                        // Top bar
                        .child(when(
                            move || props.show_chrome.get() && chrome_visible.get(),
                            move || {
                                let close_top = close_btn.clone();
                                view()
                                    .w_full()
                                    .bg(move || t.chrome().opacity(0.92))
                                    .pt(move || safe_top(tokens::SPACE_3))
                                    .pb(px(tokens::SPACE_3))
                                    .pl(move || safe_left(tokens::SPACE_4))
                                    .pr(move || safe_right(tokens::SPACE_4))
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(tokens::SPACE_3))
                                    .child(
                                        view()
                                            .flex_1()
                                            .min_w(px(0.0))
                                            .flex_col()
                                            .child(
                                                typography::body(text(move || {
                                                    let idx = active_index.get();
                                                    props.items.with(|list| {
                                                        list.get(idx)
                                                            .and_then(|it| it.title.clone())
                                                            .unwrap_or_else(|| {
                                                                format!(
                                                                    "{} / {}",
                                                                    idx + 1,
                                                                    list.len().max(1)
                                                                )
                                                                .into()
                                                            })
                                                    })
                                                }))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .number_of_lines(1),
                                            )
                                            .child(
                                                typography::caption(text(move || {
                                                    let idx = active_index.get();
                                                    let total = props.items.with(Vec::len);
                                                    format!(
                                                        "{} / {} · {:.0}%",
                                                        (idx + 1).min(total.max(1)),
                                                        total.max(1),
                                                        zoom.get() * 100.0
                                                    )
                                                }))
                                                .tabular_nums()
                                                .text_color(move || t.subtle()),
                                            ),
                                    )
                                    .child(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label("Close image viewer")
                                            .focusable(true)
                                            .cursor_pointer()
                                            .size(px(36.0))
                                            .hit_slop(touch_hit_slop(36.0, 36.0))
                                            .border_1()
                                            .border_color(move || t.control_border())
                                            .items_center()
                                            .justify_center()
                                            .on_press(move || close_top(false))
                                            .child(icon(IconName::Close).size(px(16.0))),
                                    )
                            },
                        ))
                        // Center photo stage
                        .child(
                            view()
                                .flex_1()
                                .w_full()
                                .min_h(px(0.0))
                                .overflow_hidden()
                                .items_center()
                                .justify_center()
                                .child(dynamic(move || {
                                    let idx = active_index.get();
                                    props.items.with(|list| {
                                        list.get(idx).map(|item| {
                                            view()
                                                .size_full()
                                                .items_center()
                                                .justify_center()
                                                .scale(move || zoom.get())
                                                .translate_x(move || px(pan_x.get()))
                                                .translate_y(move || px(pan_y.get()))
                                                .child(
                                                    image(ImageSrc::from(item.src.clone()))
                                                        .size_full()
                                                        .object_fit(ResizeMode::Contain),
                                                )
                                                .into_element()
                                        })
                                    })
                                })),
                        )
                        // Bottom controls + caption bar
                        .child(when(
                            move || props.show_chrome.get() && chrome_visible.get(),
                            move || {
                                view()
                                    .w_full()
                                    .bg(move || t.chrome().opacity(0.92))
                                    .pt(px(tokens::SPACE_3))
                                    .pb(move || safe_bottom(tokens::SPACE_3))
                                    .pl(move || safe_left(tokens::SPACE_4))
                                    .pr(move || safe_right(tokens::SPACE_4))
                                    .flex_col()
                                    .gap(px(tokens::SPACE_2))
                                    .child(dynamic(move || {
                                        let idx = active_index.get();
                                        props.items.with(|list| {
                                            list.get(idx).and_then(|it| it.caption.clone()).map(
                                                |cap| {
                                                    typography::caption(text(cap))
                                                        .text_color(move || t.subtle())
                                                        .into_element()
                                                },
                                            )
                                        })
                                    }))
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_row()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(tokens::SPACE_2))
                                            .child(
                                                view()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(tokens::SPACE_2))
                                                    .child(
                                                        view()
                                                            .role(AccessibilityRole::Button)
                                                            .label("Previous photo")
                                                            .focusable(true)
                                                            .cursor_pointer()
                                                            .size(px(36.0))
                                                            .hit_slop(touch_hit_slop(36.0, 36.0))
                                                            .border_1()
                                                            .border_color(move || t.border())
                                                            .items_center()
                                                            .justify_center()
                                                            .on_press(move || {
                                                                let c = active_index.get_untracked();
                                                                if c > 0 {
                                                                    set_index(c - 1);
                                                                }
                                                            })
                                                            .child(icon(IconName::ChevronLeft).size(px(16.0))),
                                                    )
                                                    .child(
                                                        view()
                                                            .role(AccessibilityRole::Button)
                                                            .label("Next photo")
                                                            .focusable(true)
                                                            .cursor_pointer()
                                                            .size(px(36.0))
                                                            .hit_slop(touch_hit_slop(36.0, 36.0))
                                                            .border_1()
                                                            .border_color(move || t.border())
                                                            .items_center()
                                                            .justify_center()
                                                            .on_press(move || {
                                                                let c = active_index.get_untracked();
                                                                let len = props.items.with_untracked(Vec::len);
                                                                if c + 1 < len {
                                                                    set_index(c + 1);
                                                                }
                                                            })
                                                            .child(icon(IconName::ChevronRight).size(px(16.0))),
                                                    ),
                                            )
                                            .child(
                                                view()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(tokens::SPACE_2))
                                                    .child(
                                                        view()
                                                            .role(AccessibilityRole::Button)
                                                            .label("Zoom out")
                                                            .focusable(true)
                                                            .cursor_pointer()
                                                            .size(px(36.0))
                                                            .hit_slop(touch_hit_slop(36.0, 36.0))
                                                            .border_1()
                                                            .border_color(move || t.border())
                                                            .items_center()
                                                            .justify_center()
                                                            .on_press(move || {
                                                                set_zoom(zoom.get_untracked() / 1.25);
                                                            })
                                                            .child(icon(IconName::Minus).size(px(14.0))),
                                                    )
                                                    .child(
                                                        view()
                                                            .role(AccessibilityRole::Button)
                                                            .label("Reset zoom")
                                                            .focusable(true)
                                                            .cursor_pointer()
                                                            .h(px(36.0))
                                                            .px(px(tokens::SPACE_2))
                                                            .hit_slop(touch_hit_slop(44.0, 36.0))
                                                            .border_1()
                                                            .border_color(move || t.border())
                                                            .items_center()
                                                            .justify_center()
                                                            .on_press(move || set_zoom(1.0))
                                                            .child(typography::caption(text("1:1"))),
                                                    )
                                                    .child(
                                                        view()
                                                            .role(AccessibilityRole::Button)
                                                            .label("Zoom in")
                                                            .focusable(true)
                                                            .cursor_pointer()
                                                            .size(px(36.0))
                                                            .hit_slop(touch_hit_slop(36.0, 36.0))
                                                            .border_1()
                                                            .border_color(move || t.border())
                                                            .items_center()
                                                            .justify_center()
                                                            .on_press(move || {
                                                                set_zoom(zoom.get_untracked() * 1.25);
                                                            })
                                                            .child(icon(IconName::Plus).size(px(14.0))),
                                                    ),
                                            ),
                                    )
                            },
                        )),
                )
        },
    )
}

/// Registers [`MediaPlayer`], [`InkPresenter`], and [`ImageViewer`] for TSX and Rust usage.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<MediaPlayer>()
        .register::<InkPresenter>()
        .register::<ImageViewer>();
}
