//! Windows Phone Live Tiles, data presentation, layout containers, and Metro
//! messaging components:
//! - [`Tile`] (aliased as [`LiveTile`]) & [`TileGrid`]
//! - [`JumpList`] & [`JumpListGroup`] (WP `LongListSelector` with A–Z overlay)
//! - [`ListItem`], [`ListView`], [`Item*`], [`DescriptionList*`]
//! - [`Table*`] & [`DataTable`]
//! - [`Tree`], [`Accordion*`], [`Collapsible*`]
//! - [`Carousel`] (aliased as [`FlipView`]), [`CarouselContent`], [`CarouselItem`], [`CarouselPrevious`], [`CarouselNext`]
//! - [`ResizablePanelGroup`], [`ResizablePanel`], [`ResizableHandle`], [`ScrollArea`], [`Scrollbar`]
//! - Chat/Messaging & Direction: [`MessageGroup`], [`Message*`], [`MessageScroller*`], [`Bubble*`], [`Attachment*`], [`Marker*`], [`DirectionProvider`].

use std::{
    collections::HashMap,
    rc::Rc,
    time::Duration,
};

use nsh_base::{
    DataTableAlign, DataTableClasses, DataTableColumn, DataTablePress, DataTableRows,
    DataTableSelection, DataTableSort, DataTableSortDirection, DataTableStyles, ScrollbarMode,
    ScrollbarTarget, SelectValue, TreeEntry,
    accordion as base_accordion, accordion_header as base_acc_header,
    accordion_item as base_acc_item, accordion_panel as base_acc_panel,
    accordion_trigger as base_acc_trigger,
    text_view::PartStyle,
};
use nsh_core::{
    AccessibilityState, MouseEvent, PressEvent, TouchEvent, TouchPhase,
    element::{
        ImageSrc, JsHost, JsIn, JsKind, JsOwned, JsPrimitive, JsValue, PropError, StyleRefinement,
        TsTypes, overlay,
    },
    geometry::Axis,
    prelude::*,
};

use crate::{
    foundation::{
        drag_scroll::{claim_pointer, release_pointer, wp_scroll, wp_scroll_x},
        feedback::{WpHaptic, trigger_haptic},
        icons::{IconName, icon},
        interaction::{safe_bottom, safe_left, safe_right, safe_top, touch_hit_slop},
        motion::{
            WpPresence, control_tilt, loops_paused, norm_from_point, play_motion, press_tilt,
            tile_tilt, timing_fast, transition_colors, trigger_wp_layout_spring, wp_ease_in,
            wp_ease_out, wp_spring_snappy,
        },
        typography,
    },
    theme::{Theme, WpAccent, scoped_theme},
    tokens,
};

// ============================================================================
// Tile (LiveTile) & TileGrid
// ============================================================================

/// Footprint size of a Windows Phone [`Tile`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum TileSize {
    /// Small `1x1` square tile (`84x84pt`).
    Small,
    /// Medium `2x2` square tile (`176x176pt`).
    #[default]
    Medium,
    /// Wide `4x2` panoramic tile (`360x176pt`).
    Wide,
    /// Large `4x4` hero square tile (`360x360pt`).
    Large,
}

impl TileSize {
    /// Width and height in points for this tile size.
    pub const fn dimensions(self) -> (f32, f32) {
        match self {
            Self::Small => (84.0, 84.0),
            Self::Medium => (176.0, 176.0),
            Self::Wide => (360.0, 176.0),
            Self::Large => (360.0, 360.0),
        }
    }
}

/// Live animation / presentation mode of a Windows Phone [`Tile`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum TileMode {
    /// Static tile showing icon, optional count, and title.
    #[default]
    Static,
    /// Two-sided tile flipping between front icon/title and `backTitle`/`backContent`.
    Flip,
    /// Vertical peek drawer sliding up `backTitle`/`backContent` over the front.
    Peek,
    /// Cycles periodically between front and back faces when `autoCycle` is enabled.
    Cycle,
    /// WP8 Iconic tile emphasizing centered icon + large `tabular_nums` count.
    Iconic,
}

/// Props of [`Tile`] (and [`LiveTile`]).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TileProps {
    /// Primary label shown at the bottom-left corner (hidden on `Small` `1x1` unless flipped).
    pub title: Prop<Option<SharedString>>,
    /// Tile footprint (`"small"` 1x1, `"medium"` 2x2, `"wide"` 4x2, `"large"` 4x4).
    #[prop(default)]
    pub size: Prop<TileSize>,
    /// Live tile mode (`"static"`, `"flip"`, `"peek"`, `"cycle"`, `"iconic"`).
    #[prop(default)]
    pub mode: Prop<TileMode>,
    /// Centered or leading Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Optional numeric badge rendered with `tabular_nums`.
    pub count: Prop<Option<u32>>,
    /// Optional short subtitle shown below or beside the count.
    pub subtitle: Prop<Option<SharedString>>,
    /// Back-face header text for `Flip` / `Peek` / `Cycle` modes.
    pub back_title: Prop<Option<SharedString>>,
    /// Back-face body text for `Flip` / `Peek` / `Cycle` modes.
    pub back_content: Prop<Option<SharedString>>,
    /// Optional WP8 accent override for this tile (defaults to the active theme accent).
    pub accent: Prop<Option<WpAccent>>,
    /// Controlled back-face / flipped state.
    pub flipped: Prop<Option<bool>>,
    /// Initial flipped state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_flipped: Prop<bool>,
    /// Enables periodic front/back or multi-frame cycling for `Flip`/`Peek`/`Cycle` modes.
    #[prop(default)]
    pub auto_cycle: Prop<bool>,
    /// Enables WP8.1 transparent wallpaper-passthrough tile styling with a subtle border
    /// (forces a `2px` high-contrast `control_border` in high-contrast mode).
    #[prop(default)]
    pub transparent: Prop<bool>,
    /// Content frames cycled sequentially when `mode` is `TileMode::Cycle`.
    #[prop(default)]
    pub cycle_items: Prop<Vec<SharedString>>,
    /// Disables presses and tilt feedback when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Custom content overlaid inside the tile.
    pub children: Prop<Children>,
}

/// Events emitted by [`Tile`] (and [`LiveTile`]).
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TileEvent {
    /// Tile was pressed.
    Press,
    /// Tile flipped between front and back faces.
    #[args(flipped)]
    FlipChange(bool),
}

#[derive(Clone, Copy)]
struct TileGridContext {
    cols: Memo<u32>,
    gap: Prop<f32>,
    cell: Memo<f32>,
}

fn tile_stagger_ms(title: Option<&str>, subtitle: Option<&str>, back: Option<&str>) -> u64 {
    let mut h: u64 = 2166136261;
    for s in [title, subtitle, back].into_iter().flatten() {
        for &b in s.as_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(16777619);
        }
    }
    2800 + (h % 1600)
}

/// Windows Phone Live Tile supporting `Small` (1x1), `Medium` (2x2), `Wide` (4x2),
/// and `Large` (4x4) sizes, `Flip`/`Peek`/`Cycle`/`Iconic` modes, WP8.1 transparent
/// wallpaper-passthrough styling, multi-frame `cycle_items`, `tabular_nums` count
/// badge, accent override, and pointer-aware 2.5D [`tile_tilt`] feedback.
#[component]
pub fn Tile(props: TileProps, cx: Scope<TileEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let grid_ctx = use_context::<TileGridContext>();
    let own_flipped = signal(props.default_flipped.get_untracked());
    let cycle_index = signal(0usize);
    let is_flipped = computed(move || props.flipped.get().unwrap_or_else(|| own_flipped.get()));
    let norm = signal((0.0_f32, 0.0_f32));
    let measured_size = signal((0.0_f32, 0.0_f32));

    let tick_gen = signal(0u64);
    effect(move || {
        let _ = own_flipped.get();
        let _ = cycle_index.get();
        let mode = props.mode.get();
        let has_cycle_frames =
            mode == TileMode::Cycle && props.cycle_items.with(|items| items.len() > 1);
        let has_live_text = props.subtitle.with(|s| s.is_some())
            || props.back_content.with(|s| s.is_some())
            || props.back_title.with(|s| s.is_some())
            || has_cycle_frames;
        let should_cycle = props.auto_cycle.get()
            && props.flipped.get().is_none()
            && has_live_text
            && matches!(mode, TileMode::Flip | TileMode::Peek | TileMode::Cycle)
            && !loops_paused()
            && !reduce_motion();
        let generation = tick_gen.with_untracked(|g| g.wrapping_add(1));
        tick_gen.set(generation);
        if should_cycle {
            let delay = tile_stagger_ms(
                props.title.get_untracked().as_deref(),
                props.subtitle.get_untracked().as_deref(),
                props.back_content.get_untracked().as_deref(),
            );
            set_timeout(Duration::from_millis(delay), move || {
                if tick_gen.try_get() == Some(generation)
                    && props.flipped.get_untracked().is_none()
                    && !loops_paused()
                    && !reduce_motion()
                {
                    if props.mode.get_untracked() == TileMode::Cycle {
                        let len = props.cycle_items.with_untracked(Vec::len);
                        if len > 1 {
                            cycle_index.update(|i| *i = (*i + 1) % len);
                        }
                    }
                    let next = !own_flipped.get_untracked();
                    own_flipped.set(next);
                    cx.emit(TileEvent::FlipChange(next));
                }
            });
        }
    });

    let tile_bg = move || {
        if props.transparent.get() {
            if t.is_high_contrast() {
                t.background().opacity(0.0)
            } else {
                t.contrast_bg().opacity(0.12)
            }
        } else if t.is_high_contrast() {
            t.accent()
        } else {
            match props.accent.get() {
                Some(a) => {
                    let h = Theme::dark(a).accent;
                    AdaptiveColor::new(h, h)
                }
                None => t.accent(),
            }
        }
    };
    let tile_fg = move || {
        if props.transparent.get() {
            t.foreground()
        } else if t.is_high_contrast() {
            t.on_accent()
        } else {
            match props.accent.get() {
                Some(a) => {
                    let h = Theme::dark(a).on_accent;
                    AdaptiveColor::new(h, h)
                }
                None => t.on_accent(),
            }
        }
    };

    let dims = move || {
        let sz = props.size.get();
        if let Some(grid) = grid_ctx {
            let cols = grid.cols.get().max(1) as f32;
            let gap = grid.gap.get().max(0.0);
            let cell = grid.cell.get();
            let (raw_cols, raw_rows) = match sz {
                TileSize::Small => (1.0_f32, 1.0_f32),
                TileSize::Medium => (2.0_f32, 2.0_f32),
                TileSize::Wide => (4.0_f32, 2.0_f32),
                TileSize::Large => (4.0_f32, 4.0_f32),
            };
            let span_cols = raw_cols.min(cols);
            let span_rows = raw_rows;
            let w = span_cols * cell + (span_cols - 1.0).max(0.0) * gap;
            let h = span_rows * cell + (span_rows - 1.0).max(0.0) * gap;
            (w, h)
        } else {
            sz.dimensions()
        }
    };
    let tile_wh = move || {
        let (mw, mh) = measured_size.get_untracked();
        if mw > 0.0 && mh > 0.0 {
            (mw, mh)
        } else {
            dims()
        }
    };
    let face_motion = motion();
    let prev_flipped = signal(is_flipped.get_untracked());
    let prev_cycle_index = signal(cycle_index.get_untracked());
    effect(move || {
        let flipped = is_flipped.get();
        let cur_cycle = cycle_index.get();
        let prev = prev_flipped.get_untracked();
        let prev_c = prev_cycle_index.get_untracked();
        prev_flipped.set(flipped);
        prev_cycle_index.set(cur_cycle);
        if (flipped == prev && cur_cycle == prev_c) || reduce_motion() {
            return;
        }
        let mode = props.mode.get();
        if mode == TileMode::Peek {
            let from_y = if flipped { 48.0 } else { -48.0 };
            play_motion(
                &face_motion,
                MotionSpec::new(
                    KeyframeTiming::new(tokens::DURATION_NORMAL).easing(wp_ease_out()),
                )
                .values(MotionChannel::TranslateY, [from_y, 0.0])
                .values(MotionChannel::Opacity, [0.25, 1.0]),
            );
        } else if mode == TileMode::Cycle {
            let (_, h) = tile_wh();
            let dist = h.max(84.0);
            let from_y = if cur_cycle != prev_c || flipped {
                dist
            } else {
                -dist
            };
            play_motion(
                &face_motion,
                MotionSpec::new(
                    KeyframeTiming::new(tokens::DURATION_SLOW).easing(wp_ease_out()),
                )
                .values(MotionChannel::TranslateY, [from_y, 0.0]),
            );
        } else if mode == TileMode::Flip {
            let from_rx = if flipped { -90.0 } else { 90.0 };
            play_motion(
                &face_motion,
                MotionSpec::new(
                    KeyframeTiming::new(tokens::DURATION_NORMAL).easing(wp_ease_out()),
                )
                .values(MotionChannel::RotateX, [from_rx, 0.0])
                .values(MotionChannel::Opacity, [0.35, 1.0]),
            );
        }
    });

    let front_face = view().size_full().child(dynamic(move || {
        let sz = props.size.get();
        let mode = props.mode.get();
        if sz == TileSize::Small {
            view()
                .relative()
                .size_full()
                .p(px(tokens::SPACE_2))
                .flex_col()
                .items_center()
                .justify_center()
                .child(dynamic(move || {
                    props.icon.get().map(|ic| {
                        icon(ic)
                            .size(px(30.0))
                            .text_color(tile_fg)
                            .into_element()
                    })
                }))
                .child(dynamic(move || {
                    props.count.get().map(|n| {
                        view()
                            .absolute()
                            .top(px(4.0))
                            .right(px(6.0))
                            .child(
                                typography::caption(text(n.to_string()))
                                    .font_weight(FontWeight::BOLD)
                                    .tabular_nums()
                                    .text_color(tile_fg),
                            )
                            .into_element()
                    })
                }))
                .into_element()
        } else if mode == TileMode::Iconic {
            // WP8 official Iconic template: centered bold icon, prominent top-right count, bottom-left title.
            let ic_sz = match sz {
                TileSize::Large => 72.0,
                TileSize::Wide => 56.0,
                _ => 52.0,
            };
            view()
                .relative()
                .size_full()
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .child(dynamic(move || {
                            props.icon.get().map(|ic| {
                                icon(ic)
                                    .size(px(ic_sz))
                                    .text_color(tile_fg)
                                    .into_element()
                            })
                        })),
                )
                .child(dynamic(move || {
                    props.count.get().map(|n| {
                        view()
                            .absolute()
                            .top(px(8.0))
                            .right(px(12.0))
                            .child(
                                typography::header(text(n.to_string()))
                                    .text_size(px(36.0))
                                    .line_height(px(38.0))
                                    .tabular_nums()
                                    .text_color(tile_fg),
                            )
                            .into_element()
                    })
                }))
                .child(
                    view()
                        .absolute()
                        .left(px(10.0))
                        .right(px(10.0))
                        .bottom(px(8.0))
                        .child(dynamic(move || {
                            props.title.get().map(|lbl| {
                                typography::caption(text(lbl))
                                    .text_size(px(13.0))
                                    .text_color(tile_fg)
                                    .number_of_lines(1)
                                    .into_element()
                            })
                        })),
                )
                .into_element()
        } else {
            let ic_sz = match sz {
                TileSize::Large => 60.0,
                TileSize::Wide => 44.0,
                _ => 40.0,
            };
            let has_live_sub = props.subtitle.get().is_some();
            if has_live_sub {
                view()
                    .relative()
                    .size_full()
                    .p(px(10.0))
                    .pb(px(26.0))
                    .flex_col()
                    .justify_between()
                    .child(
                        view()
                            .flex_row()
                            .items_start()
                            .justify_between()
                            .child(dynamic(move || {
                                props.icon.get().map(|ic| {
                                    icon(ic)
                                        .size(px(32.0))
                                        .text_color(tile_fg)
                                        .into_element()
                                })
                            }))
                            .child(dynamic(move || {
                                props.count.get().map(|n| {
                                    typography::header(text(n.to_string()))
                                        .text_size(px(28.0))
                                        .line_height(px(30.0))
                                        .tabular_nums()
                                        .text_color(tile_fg)
                                        .into_element()
                                })
                            })),
                    )
                    .child(dynamic(move || {
                        props.subtitle.get().map(|sub| {
                            typography::caption(text(sub))
                                .opacity(0.9)
                                .text_color(tile_fg)
                                .number_of_lines(2)
                                .into_element()
                        })
                    }))
                    .child(
                        view()
                            .absolute()
                            .left(px(8.0))
                            .right(px(8.0))
                            .bottom(px(6.0))
                            .child(dynamic(move || {
                                props.title.get().map(|lbl| {
                                    typography::caption(text(lbl))
                                        .text_size(px(13.0))
                                        .text_color(tile_fg)
                                        .number_of_lines(1)
                                        .into_element()
                                })
                            })),
                    )
                    .into_element()
            } else {
                view()
                    .relative()
                    .size_full()
                    .child(
                        view()
                            .absolute()
                            .inset_0()
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .child(dynamic(move || {
                                props.icon.get().map(|ic| {
                                    icon(ic)
                                        .size(px(ic_sz))
                                        .text_color(tile_fg)
                                        .into_element()
                                })
                            })),
                    )
                    .child(dynamic(move || {
                        props.count.get().map(|n| {
                            view()
                                .absolute()
                                .top(px(8.0))
                                .right(px(10.0))
                                .child(
                                    typography::header(text(n.to_string()))
                                        .text_size(px(28.0))
                                        .line_height(px(30.0))
                                        .tabular_nums()
                                        .text_color(tile_fg),
                                )
                                .into_element()
                        })
                    }))
                    .child(
                        view()
                            .absolute()
                            .left(px(8.0))
                            .right(px(8.0))
                            .bottom(px(6.0))
                            .child(dynamic(move || {
                                props.title.get().map(|lbl| {
                                    typography::caption(text(lbl))
                                        .text_size(px(13.0))
                                        .text_color(tile_fg)
                                        .number_of_lines(1)
                                        .into_element()
                                })
                            })),
                    )
                    .into_element()
            }
        }
    }));

    let back_face = view()
        .size_full()
        .p(px(tokens::SPACE_3))
        .flex_col()
        .justify_between()
        .child(
            view()
                .flex_col()
                .gap(px(tokens::SPACE_1))
                .child(dynamic(move || {
                    props.back_title.get().map(|bt| {
                        typography::body(text(bt))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(tile_fg)
                            .number_of_lines(1)
                            .into_element()
                    })
                }))
                .child(dynamic(move || {
                    props.back_content.get().map(|bc| {
                        typography::caption(text(bc))
                            .text_color(tile_fg)
                            .opacity(0.9)
                            .number_of_lines(3)
                            .into_element()
                    })
                })),
        )
        .child(dynamic(move || {
            props.title.get().map(|lbl| {
                typography::caption(text(lbl))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tile_fg)
                    .number_of_lines(1)
                    .into_element()
            })
        }));

    view()
        .role(AccessibilityRole::Button)
        .focusable(move || !props.disabled.get())
        .disabled(props.disabled)
        .label(move || props.title.get().unwrap_or_default())
        .cursor_pointer()
        .relative()
        .overflow_hidden()
        .perspective(px(900.0))
        .w(move || px(dims().0))
        .h(move || px(dims().1))
        .bg(tile_bg)
        .text_color(tile_fg)
        .style_when(
            move || t.is_high_contrast(),
            move |s| s.border_2().border_color(move || t.control_border()),
        )
        .style_when(
            move || !t.is_high_contrast() && props.transparent.get(),
            move |s| s.border_1().border_color(move || t.border()),
        )
        .on_layout(move |b: &Bounds<Points>| {
            measured_size.set((b.size.width.0, b.size.height.0));
        })
        .on_press_down(move |ev: &PressEvent| {
            if !props.disabled.get_untracked() {
                let (w, h) = tile_wh();
                norm.set(norm_from_point(ev.position.x.0, ev.position.y.0, w, h));
            }
        })
        .on_mouse_move(move |ev: &MouseEvent| {
            let (w, h) = tile_wh();
            norm.set(norm_from_point(ev.position.x.0, ev.position.y.0, w, h));
        })
        .on_press_up(move |_: &PressEvent| {
            norm.set((0.0, 0.0));
        })
        .on_touch(move |ev: &TouchEvent| {
            if props.disabled.get_untracked() {
                return;
            }
            match ev.phase {
                TouchPhase::Start | TouchPhase::Move => {
                    if let Some(pt) = ev.points.first() {
                        let (w, h) = tile_wh();
                        norm.set(norm_from_point(pt.location.x.0, pt.location.y.0, w, h));
                    }
                }
                TouchPhase::End | TouchPhase::Cancel => {
                    norm.set((0.0, 0.0));
                }
            }
        })
        .active(move |s| tile_tilt(s, move || norm.get(), move || props.disabled.get()))
        .on_press(move || {
            if props.disabled.get_untracked() {
                return;
            }
            let mode = props.mode.get_untracked();
            if matches!(mode, TileMode::Flip | TileMode::Peek | TileMode::Cycle) {
                if mode == TileMode::Cycle {
                    let len = props.cycle_items.with_untracked(Vec::len);
                    if len > 1 {
                        cycle_index.update(|i| *i = (*i + 1) % len);
                    }
                }
                let next = !is_flipped.get_untracked();
                if props.flipped.get_untracked().is_none() {
                    own_flipped.set(next);
                }
                cx.emit(TileEvent::FlipChange(next));
            }
            cx.emit(TileEvent::Press);
        })
        .child(
            view()
                .size_full()
                .bind_motion(&face_motion)
                .child(dynamic(move || {
                    let mode = props.mode.get();
                    if mode == TileMode::Cycle {
                        let frame = props.cycle_items.with(|items| {
                            if items.is_empty() {
                                None
                            } else {
                                Some(items[cycle_index.get() % items.len()].clone())
                            }
                        });
                        if let Some(frame_text) = frame {
                            return view()
                                .relative()
                                .size_full()
                                .p(px(tokens::SPACE_3))
                                .flex_col()
                                .justify_between()
                                .child(
                                    view()
                                        .flex_row()
                                        .items_start()
                                        .justify_between()
                                        .child(dynamic(move || {
                                            props.icon.get().map(|ic| {
                                                icon(ic)
                                                    .size(px(24.0))
                                                    .text_color(tile_fg)
                                                    .into_element()
                                            })
                                        }))
                                        .child(dynamic(move || {
                                            props.count.get().map(|n| {
                                                typography::caption(text(n.to_string()))
                                                    .font_weight(FontWeight::BOLD)
                                                    .tabular_nums()
                                                    .text_color(tile_fg)
                                                    .into_element()
                                            })
                                        })),
                                )
                                .child(
                                    typography::body(text(frame_text))
                                        .text_color(tile_fg)
                                        .number_of_lines(3),
                                )
                                .child(dynamic(move || {
                                    props.title.get().map(|lbl| {
                                        typography::caption(text(lbl))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(tile_fg)
                                            .number_of_lines(1)
                                            .into_element()
                                    })
                                }))
                                .into_element();
                        }
                    }
                    let show_back = is_flipped.get()
                        && matches!(mode, TileMode::Flip | TileMode::Peek | TileMode::Cycle)
                        && (props.back_title.get().is_some() || props.back_content.get().is_some());
                    if show_back {
                        back_face.clone().into_element()
                    } else {
                        front_face.clone().into_element()
                    }
                })),
        )
        .child(props.children)
}

/// Rust alias for [`Tile`].
pub type LiveTile = Tile;
/// Rust alias for [`TileProps`].
pub type LiveTileProps = TileProps;
/// Rust alias for [`TileEvent`].
pub type LiveTileEvent = TileEvent;
/// Rust alias for [`TileElement`].
pub type LiveTileElement = TileElement;

/// Creates a [`LiveTile`] element (alias for [`tile`]).
pub fn live_tile() -> LiveTileElement {
    tile()
}

/// Props of [`TileGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TileGridProps {
    /// Explicit column count; when omitted, switches responsively (`4` cols `<640px`, `6` cols `>=640px`).
    pub columns: Prop<Option<u32>>,
    /// Gap between tiles in points (default `8pt`).
    #[prop(default = 8.0)]
    pub gap: Prop<f32>,
    /// [`Tile`] children arranged in the Windows Phone Start grid.
    pub children: Prop<Children>,
}

/// Responsive 4/6-column Windows Phone Start Screen tile grid container.
#[component]
pub fn TileGrid(props: TileGridProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let width = signal(360.0_f32);
    let cols = computed(move || {
        props
            .columns
            .get()
            .unwrap_or_else(|| if width.get() >= 640.0 { 6 } else { 4 })
            .max(1)
    });
    let cell = computed(move || {
        let cw = width.get();
        let avail = if cw > 600.0 {
            cw.min(560.0)
        } else {
            cw.max(200.0)
        };
        let c = cols.get().max(1) as f32;
        let g = props.gap.get().max(0.0);
        ((avail - 0.01 - g * (c - 1.0)) / c).max(24.0)
    });
    provide_context(TileGridContext {
        cols,
        gap: props.gap,
        cell,
    });
    view()
        .w_full()
        .on_layout(move |b: &Bounds<Points>| {
            if b.size.width.0 > 0.0 {
                width.set(b.size.width.0);
            }
        })
        .child(
            view()
                .w_full()
                .perspective(px(900.0))
                .style_when(move || width.get() > 600.0, |s| s.max_w(px(560.0)))
                .flex_row()
                .flex_wrap()
                .gap(move || px(props.gap.get()))
                .child(props.children),
        )
}

// ============================================================================
// BannerTile (Full-Width Metro Callout / Hub Launcher Banner)
// ============================================================================

/// Visual framing variant for [`BannerTile`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum BannerTileVariant {
    /// Full `PhoneAccentBrush` fill with high-contrast `on_accent` title, subtitle, and trailing icon.
    #[default]
    Accent,
    /// Elevated `surface` fill with a `1px` border and a `4pt` leading `PhoneAccentBrush` bar.
    AccentBar,
    /// Transparent Metro surface with a `2px` `control_border` outline.
    Outline,
}

/// Props of [`BannerTile`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BannerTileProps {
    /// Primary `20pt` Metro banner title.
    pub title: Prop<SharedString>,
    /// Optional secondary `12pt` caption line below `title`.
    pub subtitle: Prop<Option<SharedString>>,
    /// Optional trailing Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Visual framing variant (`"accent"`, `"accentBar"`, `"outline"`).
    #[prop(default)]
    pub variant: Prop<BannerTileVariant>,
    /// Optional Windows Phone accent override for this banner.
    pub accent: Prop<Option<WpAccent>>,
    /// Disables presses and dims content when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible label overriding `title`.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`BannerTile`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BannerTileEvent {
    /// Banner tile was activated.
    Press,
}

/// Full-width Windows Phone Metro callout / hub launcher banner tile supporting
/// `Accent`, `AccentBar`, and `Outline` framing with [`press_tilt`] feedback.
#[component]
pub fn BannerTile(props: BannerTileProps, cx: Scope<BannerTileEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let is_disabled = move || props.disabled.get();

    let accent_color = move || match props.accent.get() {
        Some(a) => {
            let h = Theme::dark(a).accent;
            AdaptiveColor::new(h, h)
        }
        None => t.accent(),
    };
    let on_accent_color = move || match props.accent.get() {
        Some(a) => {
            let h = Theme::dark(a).on_accent;
            AdaptiveColor::new(h, h)
        }
        None => t.on_accent(),
    };

    let variant = props.variant;

    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(move || {
                props
                    .accessibility_label
                    .get()
                    .unwrap_or_else(|| props.title.get())
            })
            .focusable(move || !is_disabled())
            .disabled(is_disabled)
            .cursor_pointer()
            .w_full()
            .flex_row()
            .items_stretch()
            .bg(move || match variant.get() {
                BannerTileVariant::Accent => accent_color(),
                BannerTileVariant::AccentBar => t.surface(),
                BannerTileVariant::Outline => AdaptiveColor::TRANSPARENT,
            })
            .style_when(
                move || matches!(variant.get(), BannerTileVariant::AccentBar),
                move |s| s.border_1().border_color(move || t.border()),
            )
            .style_when(
                move || matches!(variant.get(), BannerTileVariant::Outline),
                move |s| s.border_2().border_color(move || t.control_border()),
            )
            .hover(move |s| {
                s.style_when(
                    move || matches!(variant.get(), BannerTileVariant::Outline),
                    move |h| h.border_color(accent_color),
                )
            })
            .active(move |s| press_tilt(s, is_disabled))
            .focus_visible(move |s| {
                s.outline(px(tokens::BORDER))
                    .outline_color(accent_color)
            })
            .on_press(move || {
                if !is_disabled() {
                    cx.emit(BannerTileEvent::Press);
                }
            }),
    )
    .child(when(
        move || matches!(variant.get(), BannerTileVariant::AccentBar),
        move || view().w(px(4.0)).flex_shrink_0().bg(accent_color),
    ))
    .child(
        view()
            .flex_1()
            .min_w(px(0.0))
            .p(px(tokens::SPACE_4))
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(tokens::SPACE_3))
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        typography::subtitle(text(move || props.title.get()))
                            .font_weight(FontWeight::NORMAL)
                            .style_when(
                                move || matches!(variant.get(), BannerTileVariant::Accent),
                                |s| s.font_weight(FontWeight::SEMIBOLD),
                            )
                            .text_color(move || {
                                if is_disabled() {
                                    t.disabled()
                                } else {
                                    match variant.get() {
                                        BannerTileVariant::Accent => on_accent_color(),
                                        _ => t.foreground(),
                                    }
                                }
                            }),
                    )
                    .child(dynamic(move || {
                        props.subtitle.get().map(|sub| {
                            typography::caption(text(sub))
                                .text_color(move || {
                                    if is_disabled() {
                                        t.disabled()
                                    } else {
                                        match variant.get() {
                                            BannerTileVariant::Accent => on_accent_color(),
                                            _ => t.subtle(),
                                        }
                                    }
                                })
                                .into_element()
                        })
                    })),
            )
            .child(dynamic(move || {
                props.icon.get().map(|ic| {
                    let sz = match variant.get() {
                        BannerTileVariant::Accent => 26.0,
                        _ => 24.0,
                    };
                    icon(ic)
                        .size(px(sz))
                        .text_color(move || {
                            if is_disabled() {
                                t.disabled()
                            } else {
                                match variant.get() {
                                    BannerTileVariant::Accent => on_accent_color(),
                                    _ => accent_color(),
                                }
                            }
                        })
                        .into_element()
                })
            })),
    )
}

// ============================================================================
// JumpList & JumpListGroup (WP LongListSelector)
// ============================================================================

#[derive(Clone, Copy)]
struct JumpListContext {
    keys: Signal<Vec<SharedString>>,
    active: Memo<Option<SharedString>>,
    overlay_open_prop: Prop<Option<bool>>,
    own_open: Signal<bool>,
    cx: Scope<JumpListEvent>,
}

impl JumpListContext {
    fn open_overlay(self) {
        if self.overlay_open_prop.get_untracked().is_none() {
            self.own_open.set(true);
        }
        self.cx.emit(JumpListEvent::OverlayOpenChange(true));
    }
}

/// Props of [`JumpList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct JumpListProps {
    /// Custom index keys shown in the 4-column JumpList overlay (defaults to `#` + `a..=z`).
    pub alphabet: Prop<Option<Vec<SharedString>>>,
    /// Controlled active group letter/key.
    pub active_key: Prop<Option<SharedString>>,
    /// Controlled open state of the 4-column A–Z JumpList overlay.
    pub overlay_open: Prop<Option<bool>>,
    /// [`JumpListGroup`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`JumpList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum JumpListEvent {
    /// User picked a group key from the 4-column A–Z JumpList grid overlay.
    #[args(key)]
    Jump(SharedString),
    /// JumpList overlay open state changed.
    #[args(open)]
    OverlayOpenChange(bool),
}

/// Windows Phone `LongListSelector`: grouped list with accent-bordered square
/// letter headers; tapping any header opens the 4-column A–Z JumpList overlay.
#[component]
pub fn JumpList(props: JumpListProps, cx: Scope<JumpListEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let keys = signal(Vec::<SharedString>::new());
    let own_active = signal(None::<SharedString>);
    let own_open = signal(false);

    let active = computed(move || props.active_key.get().or_else(|| own_active.get()));
    let is_open = computed(move || props.overlay_open.get().unwrap_or_else(|| own_open.get()));

    let set_open = move |next: bool| {
        if props.overlay_open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(JumpListEvent::OverlayOpenChange(next));
    };

    provide_context(JumpListContext {
        keys,
        active,
        overlay_open_prop: props.overlay_open,
        own_open,
        cx,
    });

    let overlay_presence = WpPresence::with_default(move || is_open.get());

    let grid_overlay = when(
        move || overlay_presence.mounted.get(),
        move || {
            let overlay_motion = motion();
            let was_open = signal(false);
            effect(move || {
                let open = is_open.get();
                let prev = was_open.get_untracked();
                was_open.set(open);
                if open {
                    overlay_motion.reset();
                    play_motion(
                        &overlay_motion,
                        MotionSpec::new(
                            KeyframeTiming::new(tokens::DURATION_NORMAL).easing(wp_ease_out()),
                        )
                        .values(MotionChannel::Scale, [1.28, 1.0])
                        .values(MotionChannel::Opacity, [0.0, 1.0]),
                    );
                } else if prev {
                    play_motion(
                        &overlay_motion,
                        MotionSpec::new(
                            KeyframeTiming::new(tokens::DURATION_FAST).easing(wp_ease_in()),
                        )
                        .values(MotionChannel::Scale, [1.0, 1.18])
                        .values(MotionChannel::Opacity, [1.0, 0.0]),
                    );
                }
            });

            let available = keys.get();
            let letters = props.alphabet.get().unwrap_or_else(|| {
                let mut v: Vec<SharedString> = vec!["#".into()];
                for ch in 'a'..='z' {
                    v.push(ch.to_string().into());
                }
                v
            });
            let letters_key = letters.clone();
            let available_key = available.clone();
            let focus_idx = signal(None::<usize>);
            let tile_refs: Rc<Vec<ElementRef>> =
                Rc::new((0..letters.len()).map(|_| element_ref()).collect());
            let refs_key = tile_refs.clone();
            overlay()
                .absolute()
                .inset_0()
                .pointer_events(move || overlay_presence.pointer_events())
                .on_cancel(move || {
                    if !overlay_presence.closing.get_untracked() {
                        set_open(false);
                    }
                })
                .child(
                    view()
                        .relative()
                        .size_full()
                        .bg(move || t.scrim())
                        .pt(move || safe_top(tokens::SPACE_4))
                        .pb(move || safe_bottom(tokens::SPACE_4))
                        .pl(move || safe_left(tokens::SPACE_4))
                        .pr(move || safe_right(tokens::SPACE_4))
                        .flex_col()
                        .justify_center()
                        .bind_opacity(&overlay_presence.progress)
                        .on_key_down(move |e: &KeyEvent| {
                            let total = letters_key.len();
                            if total == 0 {
                                return;
                            }
                            match e.key.as_str() {
                                "Escape" => {
                                    set_open(false);
                                }
                                "ArrowRight" | "ArrowLeft" | "ArrowDown" | "ArrowUp" => {
                                    let step: isize = match e.key.as_str() {
                                        "ArrowRight" => 1,
                                        "ArrowLeft" => -1,
                                        "ArrowDown" => 4,
                                        "ArrowUp" => -4,
                                        _ => 0,
                                    };
                                    let cur = focus_idx.get_untracked().unwrap_or(0) as isize;
                                    let next = (cur + step).clamp(0, (total - 1) as isize) as usize;
                                    focus_idx.set(Some(next));
                                    if let Some(r) = refs_key.get(next) {
                                        r.focus();
                                    }
                                    trigger_haptic(WpHaptic::Selection);
                                }
                                ch if ch.len() == 1
                                    && !e.modifiers.ctrl
                                    && !e.modifiers.cmd
                                    && !e.modifiers.alt =>
                                {
                                    if let Some(matched) = available_key
                                        .iter()
                                        .find(|k| k.eq_ignore_ascii_case(ch))
                                    {
                                        trigger_haptic(WpHaptic::Selection);
                                        if props.active_key.get_untracked().is_none() {
                                            own_active.set(Some(matched.clone()));
                                        }
                                        set_open(false);
                                        cx.emit(JumpListEvent::Jump(matched.clone()));
                                    }
                                }
                                _ => {}
                            }
                        })
                        .child(
                            view()
                                .absolute()
                                .inset_0()
                                .on_press(move || set_open(false)),
                        )
                        .child(
                            wp_scroll()
                                .w_full()
                                .flex_1()
                                .min_h(px(0.0))
                                .scrollbar(false)
                                .style_when(
                                    move || window().width >= px(600.0),
                                    |s| s.max_w(px(560.0)).self_center(),
                                )
                                .bind_motion(&overlay_motion)
                                .child(
                                    view()
                                        .grid()
                                        .grid_cols(4)
                                        .w_full()
                                        .gap(px(tokens::SPACE_2))
                                        .children(
                                            letters
                                                .into_iter()
                                                .enumerate()
                                                .map(move |(idx, letter)| {
                                                    let enabled = available
                                                        .iter()
                                                        .any(|k| k.eq_ignore_ascii_case(&letter));
                                                    let k_sel = letter.clone();
                                                    let k_lbl = letter.to_lowercase();
                                                    let tile_ref = tile_refs[idx].clone();
                                                    view()
                                                        .element_ref(&tile_ref)
                                                        .role(AccessibilityRole::Button)
                                                        .focusable(enabled)
                                                        .disabled(!enabled)
                                                        .cursor_pointer()
                                                        .h(px(72.0))
                                                        .bg(move || {
                                                            if enabled {
                                                                t.accent()
                                                            } else {
                                                                t.surface()
                                                            }
                                                        })
                                                        .focus_visible(move |s| {
                                                            s.outline(px(tokens::BORDER))
                                                                .outline_color(move || t.foreground())
                                                        })
                                                        .flex_col()
                                                        .items_start()
                                                        .justify_end()
                                                        .pl(px(10.0))
                                                        .pb(px(6.0))
                                                        .on_focus(move || focus_idx.set(Some(idx)))
                                                        .on_press(move || {
                                                            if enabled {
                                                                trigger_haptic(WpHaptic::Selection);
                                                                if props.active_key.get_untracked().is_none()
                                                                {
                                                                    own_active.set(Some(k_sel.clone()));
                                                                }
                                                                set_open(false);
                                                                cx.emit(JumpListEvent::Jump(k_sel.clone()));
                                                            } else {
                                                                set_open(false);
                                                            }
                                                        })
                                                        .child(
                                                            typography::subheader(text(k_lbl))
                                                                .text_size(px(32.0))
                                                                .line_height(px(34.0))
                                                                .text_color(move || {
                                                                    if enabled {
                                                                        t.on_accent()
                                                                    } else {
                                                                        t.dim()
                                                                    }
                                                                }),
                                                        )
                                                        .into_element()
                                                })
                                                .collect::<Vec<_>>(),
                                        ),
                                ),
                        ),
                )
        },
    );

    view()
        .relative()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .overflow_hidden()
        .flex_col()
        .child(
            wp_scroll()
                .flex_1()
                .min_h(px(0.0))
                .overflow_hidden()
                .scrollbar(false)
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_4))
                        .child(props.children),
                ),
        )
        .child(grid_overlay)
}

/// Props of [`JumpListGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct JumpListGroupProps {
    /// Short letter or symbol rendered inside the accent-bordered square box.
    pub letter: Prop<SharedString>,
    /// Optional descriptive group title beside the letter square.
    pub title: Prop<Option<SharedString>>,
    /// Items belonging to this JumpList group.
    pub children: Prop<Children>,
}

/// Grouped section inside [`JumpList`] whose accent-bordered square header opens
/// the A–Z JumpList overlay when tapped.
#[component]
pub fn JumpListGroup(props: JumpListGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let ctx = use_context::<JumpListContext>();
    let key = props.letter.get_untracked();
    if let Some(c) = ctx {
        let reg = key.clone();
        c.keys.update(|list| {
            if !list.iter().any(|k| k.eq_ignore_ascii_case(&reg)) {
                list.push(reg);
            }
        });
        let rm_keys = c.keys;
        let rm = key.clone();
        cleanup(move || {
            if let Some(mut list) = untracked(|| rm_keys.try_get()) {
                list.retain(|k| k != &rm);
                rm_keys.try_set(list);
            }
        });
    }

    let _is_active = computed(move || {
        ctx.is_some_and(|c| {
            c.active
                .get()
                .is_some_and(|a| a.eq_ignore_ascii_case(&key))
        })
    });

    view()
        .w_full()
        .flex_col()
        .gap(px(tokens::SPACE_2))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_3))
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(move || format!("Jump group {}", props.letter.get()))
                        .focusable(true)
                        .cursor_pointer()
                        .size(px(46.0))
                        .bg(move || t.accent())
                        .active(|s| press_tilt(s, || false))
                        .flex_col()
                        .items_start()
                        .justify_end()
                        .pl(px(6.0))
                        .pb(px(2.0))
                        .on_press(move || {
                            if let Some(c) = ctx {
                                c.open_overlay();
                            }
                        })
                        .child(
                            typography::title(text(move || props.letter.get().to_lowercase()))
                                .text_size(px(28.0))
                                .line_height(px(30.0))
                                .text_color(move || t.on_accent()),
                        ),
                )
                .child(dynamic(move || {
                    props.title.get().map(|lbl| {
                        typography::subtitle(text(lbl))
                            .text_color(move || t.subtle())
                            .into_element()
                    })
                })),
        )
        .child(view().flex_col().gap(px(tokens::SPACE_1)).child(props.children))
}

/// Rust alias for [`JumpList`] (Windows Phone `LongListSelector`).
pub type LongListSelector = JumpList;
/// Rust alias for [`JumpListProps`].
pub type LongListSelectorProps = JumpListProps;
/// Rust alias for [`JumpListEvent`].
pub type LongListSelectorEvent = JumpListEvent;
/// Rust alias for [`JumpListElement`].
pub type LongListSelectorElement = JumpListElement;

/// Creates a [`LongListSelector`] element (alias for [`jump_list`]).
pub fn long_list_selector() -> LongListSelectorElement {
    jump_list()
}

/// Rust alias for [`JumpListGroup`].
pub type LongListSelectorGroup = JumpListGroup;
/// Rust alias for [`JumpListGroupProps`].
pub type LongListSelectorGroupProps = JumpListGroupProps;
/// Rust alias for [`JumpListGroupElement`].
pub type LongListSelectorGroupElement = JumpListGroupElement;

/// Creates a [`LongListSelectorGroup`] element (alias for [`jump_list_group`]).
pub fn long_list_selector_group() -> LongListSelectorGroupElement {
    jump_list_group()
}

// ============================================================================
// ListItem, Item*, DescriptionList*
// ============================================================================

/// Props of [`ListItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListItemProps {
    /// Primary WP `24pt` Light title (`PhoneTextExtraLargeStyle`).
    pub title: Prop<Option<SharedString>>,
    /// Secondary subtle subtitle line below the title.
    pub subtitle: Prop<Option<SharedString>>,
    /// Optional leading Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Optional trailing metadata string.
    pub meta: Prop<Option<SharedString>>,
    /// Marks the row as selected with accent text/bar.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Disables presses and dims text when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Accessible label overriding `title`.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Custom content appended after the text column.
    pub children: Prop<Children>,
}

/// Events emitted by [`ListItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListItemEvent {
    /// Row was pressed.
    Press,
}

/// Windows Phone primary `24pt` Light + subtle subtitle list row with pointer-aware [`control_tilt`] feedback.
#[component]
pub fn ListItem(props: ListItemProps, cx: Scope<ListItemEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let is_disabled = move || props.disabled.get();
    let is_selected = move || props.selected.get();
    let norm = signal((0.0_f32, 0.0_f32));
    let measured = signal((0.0_f32, 0.0_f32));
    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .focusable(move || !is_disabled())
            .disabled(is_disabled)
            .on_layout(move |b: &Bounds<Points>| {
                measured.set((b.size.width.0, b.size.height.0));
            })
            .on_press_down(move |ev: &PressEvent| {
                let (w, h) = measured.get_untracked();
                norm.set(norm_from_point(ev.position.x.0, ev.position.y.0, w, h));
            })
            .on_press_up(move |_: &PressEvent| norm.set((0.0, 0.0)))
            .on_mouse_leave(move |_: &MouseEvent| norm.set((0.0, 0.0)))
            .label(move || {
                props
                    .accessibility_label
                    .get()
                    .or_else(|| props.title.get())
                    .unwrap_or_default()
            })
            .w_full()
            .min_h(px(tokens::TOUCH_TARGET))
            .py(px(tokens::SPACE_2))
            .px(px(tokens::SPACE_2))
            .flex_row()
            .items_center()
            .gap(px(tokens::SPACE_3))
            .bg(move || {
                if is_selected() {
                    t.accent().opacity(0.22)
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
            .active(move |s| control_tilt(s, move || norm.get(), is_disabled))
            .focus_visible(|s| {
                s.outline(px(tokens::BORDER))
                    .outline_color(move || t.accent())
            })
            .on_press(move || {
                if !is_disabled() {
                    cx.emit(ListItemEvent::Press);
                }
            }),
    )
    .child(dynamic(move || {
        props.icon.get().map(|ic| {
            icon(ic)
                .size(px(22.0))
                .text_color(move || {
                    if is_disabled() {
                        t.disabled()
                    } else if is_selected() {
                        t.accent()
                    } else {
                        t.foreground()
                    }
                })
                .into_element()
        })
    }))
    .child(
        view()
            .flex_1()
            .min_w(px(0.0))
            .flex_col()
            .gap(px(2.0))
            .child(dynamic(move || {
                props.title.get().map(|title| {
                    typography::title(text(title))
                        .number_of_lines(1)
                        .text_color(move || {
                            if is_disabled() {
                                t.disabled()
                            } else if is_selected() {
                                t.accent()
                            } else {
                                t.foreground()
                            }
                        })
                        .into_element()
                })
            }))
            .child(dynamic(move || {
                props.subtitle.get().map(|sub| {
                    typography::body(text(sub))
                        .number_of_lines(1)
                        .text_color(move || {
                            if is_disabled() {
                                t.disabled()
                            } else {
                                t.subtle()
                            }
                        })
                        .into_element()
                })
            })),
    )
    .child(dynamic(move || {
        props.meta.get().map(|m| {
            typography::caption(text(m))
                .tabular_nums()
                .text_color(move || t.subtle())
                .into_element()
        })
    }))
    .child(props.children)
}

/// Visual surface variant of [`Item`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ItemVariant {
    /// Transparent surface.
    #[default]
    Default,
    /// `2px` Metro outline border.
    Outline,
    /// Flat `surface` background fill.
    Muted,
}

/// Padding density tier of [`Item`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ItemSize {
    /// Standard comfortable spacing (`16pt`).
    #[default]
    Default,
    /// Compact spacing (`12pt`).
    Sm,
}

/// Media box style of [`ItemMedia`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ItemMediaVariant {
    /// Plain media slot.
    #[default]
    Default,
    /// `36x36pt` icon tile on `surface` with `1px` border.
    Icon,
    /// `44x44pt` square cropped image thumbnail.
    Image,
}

/// Props of [`Item`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemProps {
    /// Surface variant (`"default"`, `"outline"`, `"muted"`).
    #[prop(default)]
    pub variant: Prop<ItemVariant>,
    /// Spacing tier (`"default"`, `"sm"`).
    #[prop(default)]
    pub size: Prop<ItemSize>,
    /// Optional navigation href making the item an interactive Metro link row.
    pub href: Prop<Option<SharedString>>,
    /// [`ItemMedia`], [`ItemContent`], [`ItemActions`], [`ItemHeader`], [`ItemFooter`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`Item`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ItemEvent {
    /// Link item was pressed.
    Press,
}

/// Composable sharp `0px` Metro item row.
#[component]
pub fn Item(props: ItemProps, cx: Scope<ItemEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let style_item = move |v: View| {
        v.w_full()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(move || {
                if props.size.get() == ItemSize::Sm {
                    px(tokens::SPACE_2)
                } else {
                    px(tokens::SPACE_3)
                }
            })
            .p(move || {
                if props.size.get() == ItemSize::Sm {
                    px(tokens::SPACE_2)
                } else {
                    px(tokens::SPACE_3)
                }
            })
            .bg(move || match props.variant.get() {
                ItemVariant::Muted => t.surface(),
                _ => AdaptiveColor::TRANSPARENT,
            })
            .style_when(
                move || props.variant.get() == ItemVariant::Outline,
                move |s| s.border_2().border_color(move || t.control_border()),
            )
            .text_color(move || t.foreground())
    };

    match props.href.get_untracked() {
        Some(_) => nsh_base::link()
            .href(props.href)
            .w_full()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(tokens::SPACE_3))
            .p(px(tokens::SPACE_3))
            .cursor_pointer()
            .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
            .active(|s| press_tilt(s, || false))
            .on_press(move || cx.emit(ItemEvent::Press))
            .child(props.children)
            .into_element(),
        None => style_item(view()).child(props.children).into_element(),
    }
}

/// Props of structural item parts ([`ItemGroup`], [`ItemContent`], [`ItemActions`], [`ItemHeader`], [`ItemFooter`]).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemPartProps {
    /// Child elements.
    pub children: Prop<Children>,
}

/// Vertical list container for [`Item`] entries.
#[component]
pub fn ItemGroup(props: ItemPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::List)
        .w_full()
        .flex_col()
        .child(props.children)
}

/// Props of [`ItemSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemSeparatorProps {}

/// Sharp `1px` hairline divider between [`Item`] rows inside an [`ItemGroup`].
#[component]
pub fn ItemSeparator(_props: ItemSeparatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .accessibility_elements_hidden(true)
        .w_full()
        .h(px(tokens::HAIRLINE))
        .bg(move || t.border())
}

/// Props of [`ItemMedia`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemMediaProps {
    /// Media style (`"default"`, `"icon"`, `"image"`).
    #[prop(default)]
    pub variant: Prop<ItemMediaVariant>,
    /// Optional Windows Phone icon.
    pub icon: Prop<Option<IconName>>,
    /// Optional image source.
    pub src: Prop<Option<ImageSrc>>,
    /// Custom media children.
    pub children: Prop<Children>,
}

/// Leading icon, thumbnail, or avatar slot inside [`Item`].
#[component]
pub fn ItemMedia(props: ItemMediaProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .justify_center()
        .style_with(move |s| match props.variant.get() {
            ItemMediaVariant::Default => s,
            ItemMediaVariant::Icon => s
                .size(px(36.0))
                .bg(move || t.surface())
                .border_1()
                .border_color(move || t.border()),
            ItemMediaVariant::Image => s.size(px(44.0)).overflow_hidden(),
        })
        .child(dynamic(move || {
            props.icon.get().map(|ic| {
                icon(ic)
                    .size(px(18.0))
                    .text_color(move || t.foreground())
                    .into_element()
            })
        }))
        .child(dynamic(move || {
            props
                .src
                .get()
                .map(|src| image(src).size_full().into_element())
        }))
        .child(props.children)
}

/// Main title/description column inside [`Item`].
#[component]
pub fn ItemContent(props: ItemPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.0))
        .flex_col()
        .gap(px(2.0))
        .child(props.children)
}

/// Props of [`ItemTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemTitleProps {
    /// Title text.
    pub title: Prop<Option<SharedString>>,
    /// Additional inline badges or content.
    pub children: Prop<Children>,
}

/// Primary title row inside [`ItemContent`].
#[component]
pub fn ItemTitle(props: ItemTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .child(dynamic(move || {
            props.title.get().map(|lbl| {
                typography::body(text(lbl))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || t.foreground())
                    .into_element()
            })
        }))
        .child(props.children)
}

/// Props of [`ItemDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemDescriptionProps {
    /// Secondary description text.
    pub description: Prop<Option<SharedString>>,
    /// Custom description content.
    pub children: Prop<Children>,
}

/// Secondary subtle description inside [`ItemContent`].
#[component]
pub fn ItemDescription(props: ItemDescriptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    typography::caption(text(move || props.description.get().unwrap_or_default()))
        .text_color(move || t.subtle())
        .number_of_lines(2)
        .child(props.children)
}

/// Trailing action container inside [`Item`].
#[component]
pub fn ItemActions(props: ItemPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .child(props.children)
}

/// Full-width header row inside [`Item`].
#[component]
pub fn ItemHeader(props: ItemPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .w_full()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(tokens::SPACE_2))
        .child(props.children)
}

/// Full-width footer row inside [`Item`].
#[component]
pub fn ItemFooter(props: ItemPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .w_full()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(tokens::SPACE_2))
        .child(props.children)
}

#[derive(Clone, Copy)]
struct DescriptionListContext {
    orientation: Prop<Axis>,
}

/// Props of [`DescriptionList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DescriptionListProps {
    /// Term beside details (`"horizontal"`, default) or stacked (`"vertical"`).
    #[prop(default = Axis::Horizontal)]
    pub orientation: Prop<Axis>,
    /// Number of columns (default `1`).
    #[prop(default = 1)]
    pub columns: Prop<u32>,
    /// [`DescriptionItem`], [`DescriptionTerm`], and [`DescriptionDetails`] children.
    pub children: Prop<Children>,
}

/// Metro read-only definition list displaying term/details pairs in 1 or more columns.
#[component]
pub fn DescriptionList(props: DescriptionListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    provide_context(DescriptionListContext {
        orientation: props.orientation,
    });
    view()
        .role(AccessibilityRole::Group)
        .w_full()
        .grid()
        .grid_template_columns(move || {
            let n = props.columns.get().max(1) as usize;
            SharedString::from(vec!["minmax(0, 1fr)"; n].join(" "))
        })
        .gap_x(px(tokens::SPACE_6))
        .gap_y(px(tokens::SPACE_3))
        .text_color(move || t.foreground())
        .child(props.children)
}

/// Props of [`DescriptionItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DescriptionItemProps {
    /// [`DescriptionTerm`] and [`DescriptionDetails`] pair.
    pub children: Prop<Children>,
}

/// Single term + details row inside [`DescriptionList`].
#[component]
pub fn DescriptionItem(props: DescriptionItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let ctx = use_context::<DescriptionListContext>();
    let vertical = move || ctx.is_some_and(|c| c.orientation.get() == Axis::Vertical);
    view()
        .min_w(px(0.0))
        .style_with(move |s| {
            if vertical() {
                s.flex_col().gap(px(tokens::SPACE_1))
            } else {
                s.flex_row().items_baseline().gap(px(tokens::SPACE_4))
            }
        })
        .child(props.children)
}

/// Props of [`DescriptionTerm`] and [`DescriptionDetails`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DescriptionPartProps {
    /// Term or details content.
    pub children: Prop<Children>,
}

/// Term label inside [`DescriptionList`] / [`DescriptionItem`].
#[component]
pub fn DescriptionTerm(props: DescriptionPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let ctx = use_context::<DescriptionListContext>();
    let vertical = move || ctx.is_some_and(|c| c.orientation.get() == Axis::Vertical);
    view()
        .style_when(
            move || !vertical(),
            |s| s.w(px(140.0)).flex_shrink_0(),
        )
        .children_each(props.children, move |child, _| {
            typography::caption(text("")).text_color(move || t.subtle()).pipe(|lbl| {
                typography::label_or_as_is(child, || lbl)
            })
        })
}

/// Value details inside [`DescriptionList`] / [`DescriptionItem`].
#[component]
pub fn DescriptionDetails(props: DescriptionPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .flex_1()
        .min_w(px(0.0))
        .children_each(props.children, move |child, _| {
            typography::body(text("")).text_color(move || t.foreground()).pipe(|lbl| {
                typography::label_or_as_is(child, || lbl)
            })
        })
}

trait PipeExt: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}
impl<T> PipeExt for T {}

// ============================================================================
// Table* & DataTable
// ============================================================================

#[derive(Clone, Copy)]
struct TableHeaderContext(bool);

/// Props of [`Table`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableProps {
    /// Accessible table label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`TableHeader`], [`TableBody`], [`TableFooter`], [`TableCaption`] children.
    pub children: Prop<Children>,
}

/// Borderless sharp Metro static table with hairline row dividers.
#[component]
pub fn Table(props: TableProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .role(AccessibilityRole::Table)
        .optional_label(props.accessibility_label)
        .w_full()
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(props.children)
}

/// Props of [`TableHeader`], [`TableBody`], [`TableFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableGroupProps {
    /// [`TableRow`] children.
    pub children: Prop<Children>,
}

/// Header row group of a [`Table`].
#[component]
pub fn TableHeader(props: TableGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    provide_context(TableHeaderContext(true));
    view()
        .role(AccessibilityRole::RowGroup)
        .w_full()
        .border_b(px(tokens::BORDER))
        .border_color(move || t.control_border())
        .child(props.children)
}

/// Body row group of a [`Table`].
#[component]
pub fn TableBody(props: TableGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(TableHeaderContext(false));
    view()
        .role(AccessibilityRole::RowGroup)
        .w_full()
        .flex_col()
        .child(props.children)
}

/// Summary footer row group of a [`Table`].
#[component]
pub fn TableFooter(props: TableGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    provide_context(TableHeaderContext(false));
    view()
        .role(AccessibilityRole::RowGroup)
        .w_full()
        .bg(move || t.surface())
        .border_t(px(tokens::BORDER))
        .border_color(move || t.control_border())
        .child(props.children)
}

/// Props of [`TableRow`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableRowProps {
    /// Highlights the row as selected.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Accessible row label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`TableHead`] or [`TableCell`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`TableRow`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TableRowEvent {
    /// Body row was pressed.
    Press,
}

/// Header or interactive body row inside [`Table`].
#[component]
pub fn TableRow(props: TableRowProps, cx: Scope<TableRowEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let in_header = use_context::<TableHeaderContext>().is_some_and(|c| c.0);
    if in_header {
        view()
            .role(AccessibilityRole::Row)
            .optional_label(props.accessibility_label)
            .w_full()
            .min_h(px(36.0))
            .flex_row()
            .items_center()
            .child(props.children)
            .into_element()
    } else {
        transition_colors(
            view()
                .role(AccessibilityRole::Row)
                .focusable(true)
                .optional_label(props.accessibility_label)
                .cursor_pointer()
                .w_full()
                .min_h(px(40.0))
                .flex_row()
                .items_center()
                .border_b_1()
                .border_color(move || t.border())
                .bg(move || {
                    if props.selected.get() {
                        t.accent().opacity(0.22)
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                })
                .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
                .active(|s| press_tilt(s, || false))
                .on_press(move || cx.emit(TableRowEvent::Press)),
        )
        .child(props.children)
        .into_element()
    }
}

/// Props of [`TableHead`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableHeadProps {
    /// Column title text.
    pub title: Prop<Option<SharedString>>,
    /// Fixed column width in points (shares row evenly when omitted).
    pub width: Prop<Option<f32>>,
    /// Right-aligns header text for numeric columns.
    #[prop(default)]
    pub numeric: Prop<bool>,
    /// Custom header content.
    pub children: Prop<Children>,
}

/// Column header cell inside [`TableHeader`].
#[component]
pub fn TableHead(props: TableHeadProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .role(AccessibilityRole::ColumnHeader)
        .px(px(tokens::SPACE_2))
        .py(px(tokens::SPACE_2))
        .style_with(move |s| {
            let s = match props.width.get() {
                Some(w) => s.w(px(w)).flex_none(),
                None => s.flex_1().min_w(px(0.0)),
            };
            if props.numeric.get() {
                s.items_end()
            } else {
                s.items_start()
            }
        })
        .child(dynamic(move || {
            props.title.get().map(|lbl| {
                typography::kicker(text(lbl))
                    .text_color(move || t.subtle())
                    .number_of_lines(1)
                    .into_element()
            })
        }))
        .child(props.children)
}

/// Props of [`TableCell`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableCellProps {
    /// Cell text value.
    pub text: Prop<Option<SharedString>>,
    /// Fixed column width matching [`TableHead::width`].
    pub width: Prop<Option<f32>>,
    /// Right-aligns cell with `tabular_nums` monospace font.
    #[prop(default)]
    pub numeric: Prop<bool>,
    /// Custom cell content.
    pub children: Prop<Children>,
}

/// Data cell inside a [`TableRow`].
#[component]
pub fn TableCell(props: TableCellProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .role(AccessibilityRole::Cell)
        .px(px(tokens::SPACE_2))
        .py(px(tokens::SPACE_2))
        .style_with(move |s| {
            let s = match props.width.get() {
                Some(w) => s.w(px(w)).flex_none(),
                None => s.flex_1().min_w(px(0.0)),
            };
            if props.numeric.get() {
                s.items_end()
            } else {
                s.items_start()
            }
        })
        .child(dynamic(move || {
            props.text.get().map(|val| {
                let lbl = typography::body(text(val))
                    .number_of_lines(1)
                    .text_color(move || t.foreground());
                if props.numeric.get() {
                    lbl.font_family(tokens::font_mono())
                        .tabular_nums()
                        .into_element()
                } else {
                    lbl.into_element()
                }
            })
        }))
        .child(props.children)
}

/// Props of [`TableCaption`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableCaptionProps {
    /// Caption text displayed below or above the table.
    pub text: Prop<Option<SharedString>>,
    /// Custom caption children.
    pub children: Prop<Children>,
}

/// Caption describing a [`Table`].
#[component]
pub fn TableCaption(props: TableCaptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    typography::caption(text(move || props.text.get().unwrap_or_default()))
        .py(px(tokens::SPACE_2))
        .text_color(move || t.subtle())
        .child(props.children)
}

// ---- DataTable -------------------------------------------------------------

/// Column definition for [`DataTable`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct TableColumn {
    /// Field key matching [`DataRow`] cells.
    pub key: SharedString,
    /// Display title in the header strip.
    pub title: SharedString,
    /// Optional fixed width in points.
    pub width: Option<f32>,
    /// Right-aligned `tabular_nums` numeric column.
    #[prop(default)]
    pub numeric: bool,
    /// Enables column sorting header button.
    #[prop(default)]
    pub sortable: bool,
}

impl TableColumn {
    /// Creates a new column for `key` with heading `title`.
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            ..Self::default()
        }
    }

    /// Sets a fixed width in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Formats cells right-aligned with `tabular_nums`.
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }

    /// Enables column header sorting.
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    fn to_base(&self) -> DataTableColumn {
        let mut col = DataTableColumn::default();
        col.key = self.key.clone();
        col.title = Some(self.title.clone());
        col.width = self.width.map(px);
        col.sortable = self.sortable;
        if self.numeric {
            col.align = DataTableAlign::End;
            col.cell_class = Some("font-mono tabular-nums".into());
        }
        col
    }
}

/// Row model for [`DataTable`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DataRow {
    id: SharedString,
    cells: Vec<(SharedString, SharedString)>,
}

impl DataRow {
    /// Creates a row with unique `id`.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            cells: Vec::new(),
        }
    }

    /// Sets the cell value for `key`.
    pub fn cell(mut self, key: impl Into<SharedString>, value: impl std::fmt::Display) -> Self {
        let key = key.into();
        let val = SharedString::from(value.to_string());
        match self.cells.iter_mut().find(|(k, _)| *k == key) {
            Some(c) => c.1 = val,
            None => self.cells.push((key, val)),
        }
        self
    }

    /// Returns this row's unique identifier.
    pub fn id(&self) -> &SharedString {
        &self.id
    }

    /// Returns the cell text for `key`, if present.
    pub fn get(&self, key: &str) -> Option<&SharedString> {
        self.cells.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
}

fn js_number(n: f64) -> String {
    if n.is_nan() {
        String::new()
    } else if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

impl JsValue for DataRow {
    fn ts_type(_types: &mut TsTypes) -> String {
        "{ id: string; [key: string]: string | number | boolean | null | undefined }".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() != JsKind::Object {
            return Err(value.expected("a row object with an `id`"));
        }
        let mut row = DataRow::default();
        let mut id = None;
        for (key, cell) in value.primitive_entries()? {
            let text = match cell {
                JsPrimitive::String(s) => s,
                JsPrimitive::Number(n) | JsPrimitive::Date(n) => js_number(n),
                JsPrimitive::Bool(b) => b.to_string(),
                JsPrimitive::Other => continue,
            };
            if key == "id" {
                id = Some(SharedString::from(text.clone()));
            }
            row.cells.push((key.into(), text.into()));
        }
        row.id = id.ok_or_else(|| value.expected("a row with an `id`"))?;
        Ok(row)
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(host, host.new_object()?);
        host.set_field(obj.get().raw(), "id", host.new_string(&self.id)?)?;
        for (key, value) in &self.cells {
            if key != "id" {
                host.set_field(obj.get().raw(), key, host.new_string(value)?)?;
            }
        }
        Ok(obj)
    }
}

/// Column sort direction in [`DataTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum SortDirection {
    /// Ascending (`A -> Z`, `0 -> 9`).
    #[default]
    Ascending,
    /// Descending (`Z -> A`, `9 -> 0`).
    Descending,
}

/// Active sort key and direction in [`DataTable`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TableSort {
    /// Sorted column key.
    pub key: SharedString,
    /// Sort direction.
    #[prop(default)]
    pub direction: SortDirection,
}

impl TableSort {
    /// Creates a [`TableSort`] on `key` in `direction`.
    pub fn new(key: impl Into<SharedString>, direction: SortDirection) -> Self {
        Self {
            key: key.into(),
            direction,
        }
    }

    fn to_base(&self) -> DataTableSort {
        let mut s = DataTableSort::default();
        s.key = self.key.clone();
        s.direction = match self.direction {
            SortDirection::Descending => DataTableSortDirection::Descending,
            _ => DataTableSortDirection::Ascending,
        };
        s
    }

    fn from_base(s: &DataTableSort) -> Self {
        Self::new(
            s.key.clone(),
            match s.direction {
                DataTableSortDirection::Descending => SortDirection::Descending,
                _ => SortDirection::Ascending,
            },
        )
    }
}

fn base_rows(rows: &[DataRow], columns: &[TableColumn]) -> DataTableRows {
    columns.iter().fold(DataTableRows::new(rows.len()), |data, col| {
        let key = col.key.as_ref();
        data.texts(key, rows.iter().map(|r| r.get(key).map_or("", |v| v.as_ref())))
    })
}

/// Props of [`DataTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableProps {
    /// Column definitions.
    pub columns: Prop<Vec<TableColumn>>,
    /// Row records.
    pub rows: Prop<Vec<DataRow>>,
    /// Controlled selected row ID.
    #[prop(default)]
    pub selected: Prop<SelectValue>,
    /// Controlled active sort configuration (uncontrolled sorting works automatically when omitted).
    pub sort: Prop<Option<TableSort>>,
    /// Optional substring filter query applied across row cells.
    pub filter: Prop<Option<SharedString>>,
    /// Optional page size enabling built-in row pagination (`None` shows all rows).
    pub page_size: Prop<Option<u32>>,
    /// Controlled current page (`1`-based) when `pageSize` is set.
    pub page: Prop<Option<u32>>,
    /// Accessible label for the table.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`DataTable`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataTableEvent {
    /// Selected row ID changed.
    #[args(selected)]
    SelectedChange(SharedString),
    /// Sort column or direction changed.
    #[args(sort)]
    SortChange(TableSort),
    /// A row was pressed.
    #[args(id)]
    RowPress(SharedString),
    /// Current page changed when pagination is active.
    #[args(page)]
    PageChange(u32),
}

/// Virtualized Metro data table supporting column sorting, substring filtering,
/// optional pagination, and keyboard/pointer row selection.
#[component]
pub fn DataTable(props: DataTableProps, cx: Scope<DataTableEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_selected = signal(None::<SharedString>);
    let own_sort = signal(None::<TableSort>);
    let own_page = signal(1u32);

    let selected = move || match props.selected.get() {
        SelectValue::Controlled(id) => id,
        _ => own_selected.get(),
    };
    let active_sort = move || props.sort.get().or_else(|| own_sort.get());

    let processed_rows = computed(move || {
        let q = props
            .filter
            .get()
            .map(|s| s.trim().to_lowercase())
            .unwrap_or_default();
        let mut list: Vec<DataRow> = props.rows.with(|rows| {
            if q.is_empty() {
                rows.clone()
            } else {
                rows.iter()
                    .filter(|r| {
                        r.id.to_lowercase().contains(&q)
                            || r.cells.iter().any(|(_, v)| v.to_lowercase().contains(&q))
                    })
                    .cloned()
                    .collect()
            }
        });
        if props.sort.get().is_none()
            && let Some(sort) = own_sort.get()
        {
            list.sort_by(|a, b| {
                let va = a.get(&sort.key).map_or("", |s| s.as_ref());
                let vb = b.get(&sort.key).map_or("", |s| s.as_ref());
                let cmp = match (va.parse::<f64>(), vb.parse::<f64>()) {
                    (Ok(na), Ok(nb)) => na.partial_cmp(&nb).unwrap_or(std::cmp::Ordering::Equal),
                    _ => va.to_lowercase().cmp(&vb.to_lowercase()),
                };
                match sort.direction {
                    SortDirection::Ascending => cmp,
                    SortDirection::Descending => cmp.reverse(),
                }
            });
        }
        list
    });

    let total_pages = computed(move || match props.page_size.get() {
        Some(ps) if ps > 0 => ((processed_rows.with(Vec::len) as u32).max(1) + ps - 1) / ps,
        _ => 1,
    });
    let active_page = computed(move || {
        props
            .page
            .get()
            .unwrap_or_else(|| own_page.get())
            .clamp(1, total_pages.get())
    });

    let paged_rows = computed(move || match props.page_size.get() {
        Some(ps) if ps > 0 => {
            let p = active_page.get().saturating_sub(1) as usize;
            let start = p * (ps as usize);
            processed_rows.with(|rows| {
                rows.iter()
                    .skip(start)
                    .take(ps as usize)
                    .cloned()
                    .collect::<Vec<_>>()
            })
        }
        _ => processed_rows.get(),
    });

    let ids = computed(move || {
        paged_rows.with(|rows| rows.iter().map(|r| r.id.clone()).collect::<Vec<_>>())
    });
    let id_at = move |row: Option<u32>| -> Option<SharedString> {
        ids.with_untracked(|ids| ids.get(row? as usize).cloned())
    };
    let data = computed(move || paged_rows.with(|rows| props.columns.with(|c| base_rows(rows, c))));

    let mut classes = DataTableClasses::default();
    classes.header_cell = Some("px-2 text-[12px] font-semibold uppercase".into());
    classes.cell = Some("px-2".into());

    fn part(f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Option<PartStyle> {
        Some(PartStyle::from(nsh_core::element::Style::from(f(
            StyleRefinement::default(),
        ))))
    }
    let mut styles = DataTableStyles::default();
    styles.header = part(|s| {
        s.bg(move || t.surface())
            .border_b(px(tokens::BORDER))
            .border_color(move || t.control_border())
    });
    styles.header_cell = part(|s| s.text_color(move || t.subtle()));
    styles.header_cell_sorted = part(|s| s.text_color(move || t.foreground()));
    styles.sort_indicator = part(|s| s.text_color(move || t.accent()));
    styles.row = part(|s| {
        s.border_b_1()
            .border_color(move || t.border())
            .transition_colors()
    });
    styles.row_hover = part(|s| s.bg(move || t.foreground().opacity(0.08)));
    styles.row_selected = part(|s| {
        s.bg(move || t.accent().opacity(0.22))
            .text_color(move || t.foreground())
    });
    styles.cell_selected = part(|s| s.border_1().border_color(move || t.accent()));

    let table_el = nsh_base::data_table()
        .flex_1()
        .min_h(px(0.0))
        .row_height(px(38.0))
        .header_height(px(38.0))
        .font_size(px(tokens::TYPE_BODY))
        .column_selectable(false)
        .movable_columns(false)
        .classes(classes)
        .styles(styles)
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .accessibility_label(move || props.accessibility_label.get())
        .columns(move || {
            props
                .columns
                .with(|c| c.iter().map(TableColumn::to_base).collect::<Vec<_>>())
        })
        .data(move || data.get())
        .sort(move || active_sort().map(|s| s.to_base()))
        .selection(move || {
            let id = selected();
            let mut sel = DataTableSelection::default();
            sel.row = id
                .and_then(|id| ids.with(|ids| ids.iter().position(|i| *i == id)))
                .map(|r| r as u32);
            Some(sel)
        })
        .on_selection_change(move |next: &Option<DataTableSelection>| {
            let Some(id) = id_at(next.and_then(|s| s.row)) else {
                return;
            };
            if untracked(selected).as_ref() != Some(&id) {
                own_selected.set(Some(id.clone()));
                cx.emit(DataTableEvent::SelectedChange(id));
            }
        })
        .on_sort_change(move |next: &Option<DataTableSort>| {
            let next = match next {
                Some(n) => TableSort::from_base(n),
                None => match untracked(active_sort) {
                    Some(now) => TableSort::new(now.key, SortDirection::Ascending),
                    None => return,
                },
            };
            own_sort.set(Some(next.clone()));
            cx.emit(DataTableEvent::SortChange(next));
        })
        .on_row_press(move |press: &DataTablePress| {
            if let Some(id) = id_at(Some(press.row)) {
                cx.emit(DataTableEvent::RowPress(id));
            }
        });

    let pager = when(
        move || props.page_size.get().is_some_and(|ps| ps > 0) && total_pages.get() > 1,
        move || {
            view()
                .w_full()
                .pt(px(tokens::SPACE_2))
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    typography::caption(text(move || {
                        format!("Page {} of {}", active_page.get(), total_pages.get())
                    }))
                    .tabular_nums()
                    .text_color(move || t.subtle()),
                )
                .child(
                    view()
                        .flex_row()
                        .gap(px(tokens::SPACE_1))
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .focusable(true)
                                .cursor_pointer()
                                .px(px(tokens::SPACE_2))
                                .py(px(tokens::SPACE_1))
                                .border_2()
                                .border_color(move || t.control_border())
                                .on_press(move || {
                                    let p = active_page.get_untracked().saturating_sub(1).max(1);
                                    if props.page.get_untracked().is_none() {
                                        own_page.set(p);
                                    }
                                    cx.emit(DataTableEvent::PageChange(p));
                                })
                                .child(typography::caption(text("prev")).text_color(move || t.foreground())),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .focusable(true)
                                .cursor_pointer()
                                .px(px(tokens::SPACE_2))
                                .py(px(tokens::SPACE_1))
                                .border_2()
                                .border_color(move || t.control_border())
                                .on_press(move || {
                                    let p = (active_page.get_untracked() + 1).min(total_pages.get_untracked());
                                    if props.page.get_untracked().is_none() {
                                        own_page.set(p);
                                    }
                                    cx.emit(DataTableEvent::PageChange(p));
                                })
                                .child(typography::caption(text("next")).text_color(move || t.foreground())),
                        ),
                )
        },
    );

    view().w_full().flex_col().child(table_el).child(pager)
}

// ============================================================================
// Tree, Accordion*, Collapsible*
// ============================================================================

/// Hierarchical item inside [`Tree`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct TreeItem {
    /// Unique identifier for expanded/selected tracking.
    pub id: SharedString,
    /// Visible label.
    pub label: SharedString,
    /// Optional leading Windows Phone icon.
    pub icon: Option<IconName>,
    /// Disables selection and expansion when `true`.
    #[prop(default)]
    pub disabled: bool,
    /// Nested child items.
    #[prop(default)]
    pub children: Vec<TreeItem>,
}

impl TreeItem {
    /// Creates a new tree item with `id` and `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            ..Self::default()
        }
    }

    /// Sets the item's icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Marks the item as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Appends a child [`TreeItem`].
    pub fn child(mut self, child: TreeItem) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child [`TreeItem`]s.
    pub fn children(mut self, children: impl IntoIterator<Item = TreeItem>) -> Self {
        self.children.extend(children);
        self
    }

    fn to_base(&self, icons: &mut HashMap<SharedString, IconName>) -> nsh_base::TreeItem {
        if let Some(ic) = self.icon {
            icons.insert(self.id.clone(), ic);
        }
        nsh_base::TreeItem::new(self.id.clone(), self.label.clone())
            .disabled(self.disabled)
            .children(self.children.iter().map(|c| c.to_base(icons)))
    }
}

#[derive(Clone, PartialEq)]
struct TreeData {
    base: Vec<nsh_base::TreeItem>,
    icons: Rc<HashMap<SharedString, IconName>>,
}

/// Props of [`Tree`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreeProps {
    /// Top-level hierarchical items.
    pub items: Prop<Vec<TreeItem>>,
    /// Controlled list of expanded item IDs.
    pub expanded: Prop<Option<Vec<SharedString>>>,
    /// Initial expanded IDs when uncontrolled.
    #[prop(default)]
    pub default_expanded: Prop<Vec<SharedString>>,
    /// Controlled selected item ID.
    #[prop(default)]
    pub selected: Prop<SelectValue>,
    /// Accessible label for the tree.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Tree`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreeEvent {
    /// Expanded item IDs changed.
    #[args(expanded)]
    ExpandedChange(Vec<SharedString>),
    /// Selected item ID changed.
    #[args(selected)]
    SelectedChange(SharedString),
}

/// Virtualized Metro hierarchical tree built on `nsh_base::tree`.
#[component]
pub fn Tree(props: TreeProps, cx: Scope<TreeEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let items = computed(move || {
        let mut icons = HashMap::new();
        let base = props
            .items
            .with(|items| items.iter().map(|i| i.to_base(&mut icons)).collect());
        TreeData {
            base,
            icons: Rc::new(icons),
        }
    });
    let own_expanded = signal(props.default_expanded.get_untracked());
    let own_selected = signal(None::<SharedString>);

    nsh_base::tree()
        .bg(move || t.background())
        .text_size(px(tokens::TYPE_BODY))
        .text_color(move || t.foreground())
        .accessibility_label(move || props.accessibility_label.get())
        .items(move || items.with(|i| i.base.clone()))
        .expanded(move || Some(props.expanded.get().unwrap_or_else(|| own_expanded.get())))
        .selected(move || match props.selected.get() {
            SelectValue::Controlled(id) => SelectValue::Controlled(id),
            _ => SelectValue::Controlled(own_selected.get()),
        })
        .item_style(move |s: StyleRefinement| {
            s.h(px(36.0))
                .flex_row()
                .items_stretch()
                .transition_colors()
                .selected(move |s| s.bg(move || t.accent().opacity(0.22)))
        })
        .render_item(move |entry: &TreeEntry| {
            let glyph = items.with_untracked(|i| i.icons.get(&entry.id).copied());
            let folder = entry.folder;
            let disabled = entry.disabled;
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_2))
                .pl(px(tokens::SPACE_2 + entry.depth as f32 * tokens::SPACE_4))
                .pr(px(tokens::SPACE_2))
                .when(disabled, |r| r.opacity(0.4))
                .child(if folder {
                    icon(IconName::ChevronRight)
                        .size(px(12.0))
                        .text_color(move || t.subtle())
                        .into_element()
                } else {
                    view().w(px(12.0)).into_element()
                })
                .child(glyph.map(|ic| {
                    icon(ic)
                        .size(px(16.0))
                        .text_color(move || t.foreground())
                }))
                .child(
                    typography::body(text(entry.label.clone()))
                        .flex_1()
                        .min_w(px(0.0))
                        .number_of_lines(1),
                )
        })
        .on_expanded_change(move |next: &Vec<SharedString>| {
            trigger_wp_layout_spring();
            if props.expanded.get_untracked().is_none() {
                own_expanded.set(next.clone());
            }
            cx.emit(TreeEvent::ExpandedChange(next.clone()));
        })
        .on_selected_change(move |id: &SharedString| {
            own_selected.set(Some(id.clone()));
            cx.emit(TreeEvent::SelectedChange(id.clone()));
        })
}

// ---- Accordion* ------------------------------------------------------------

#[derive(Clone, Copy)]
struct AccordionContext {
    open_values: Memo<Vec<SharedString>>,
    disabled: Prop<bool>,
    triggers: Signal<Vec<ElementRef>>,
}

impl AccordionContext {
    fn move_focus(self, current: &ElementRef, delta: isize) {
        let list = self.triggers.get_untracked();
        if list.len() < 2 {
            return;
        }
        let idx = list.iter().position(|r| r == current).unwrap_or(0);
        let next = (idx as isize + delta).rem_euclid(list.len() as isize) as usize;
        if let Some(target) = list.get(next) {
            target.focus();
        }
    }

    fn focus_edge(self, first: bool) {
        let list = self.triggers.get_untracked();
        let target = if first { list.first() } else { list.last() };
        if let Some(t) = target {
            t.focus();
        }
    }
}

#[derive(Clone, Copy)]
struct AccordionItemContext {
    open: Memo<bool>,
    disabled: Memo<bool>,
}

/// Props of [`Accordion`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionProps {
    /// Controlled list of open [`AccordionItem`] values.
    pub value: Prop<Option<Vec<SharedString>>>,
    /// Initial open values when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<Vec<SharedString>>,
    /// Allows multiple items to stay open simultaneously (default `false`).
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Disables all accordion triggers when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// [`AccordionItem`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`Accordion`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccordionEvent {
    /// Open items changed.
    #[args(value)]
    Change(Vec<SharedString>),
}

/// Sharp `0px` Metro accordion supporting controlled (`value`) and uncontrolled
/// (`defaultValue`) expansion with `nsh_base::accordion`.
#[component]
pub fn Accordion(props: AccordionProps, cx: Scope<AccordionEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own = signal(props.default_value.get_untracked());
    let open_values = computed(move || props.value.get().unwrap_or_else(|| own.get()));
    let triggers = signal(Vec::<ElementRef>::new());

    provide_context(AccordionContext {
        open_values,
        disabled: props.disabled,
        triggers,
    });

    base_accordion()
        .value(move || open_values.get())
        .multiple(props.multiple)
        .disabled(props.disabled)
        .on_change(move |next: &Vec<SharedString>| {
            trigger_haptic(WpHaptic::Selection);
            trigger_wp_layout_spring();
            if props.value.get_untracked().is_none() {
                own.set(next.clone());
            }
            cx.emit(AccordionEvent::Change(next.clone()));
        })
        .w_full()
        .flex_col()
        .text_color(move || t.foreground())
        .child(props.children)
}

/// Props of [`AccordionItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionItemProps {
    /// Unique identifier matching [`Accordion::value`].
    pub value: Prop<SharedString>,
    /// Optional shorthand title; when provided, auto-renders a trigger + panel unless explicit [`AccordionTrigger`]/[`AccordionPanel`] children are used.
    pub title: Prop<Option<SharedString>>,
    /// Disables this item's trigger when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Either [`AccordionTrigger`] + [`AccordionPanel`], or direct panel content when `title` is given.
    pub children: Prop<Children>,
}

/// Expandable section inside [`Accordion`].
#[component]
pub fn AccordionItem(props: AccordionItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let acc = use_context::<AccordionContext>();
    let value = props.value;
    let open = computed(move || {
        acc.is_some_and(|a| {
            let v = value.get();
            a.open_values.with(|list| list.contains(&v))
        })
    });
    let disabled = computed(move || {
        props.disabled.get() || acc.is_some_and(|a| a.disabled.get())
    });
    provide_context(AccordionItemContext { open, disabled });

    let item = base_acc_item()
        .value(props.value)
        .disabled(props.disabled)
        .w_full()
        .flex_col()
        .border_b_1()
        .border_color(move || t.border());

    match props.title.get_untracked() {
        Some(title_text) => item
            .child(
                accordion_trigger().child(text(title_text)),
            )
            .child(accordion_panel().child(props.children)),
        None => item.child(props.children),
    }
}

/// Props of [`AccordionTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionTriggerProps {
    /// Optional accessible label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Trigger label or rich content.
    pub children: Prop<Children>,
}

/// Clickable Metro header row toggling its enclosing [`AccordionItem`].
#[component]
pub fn AccordionTrigger(
    props: AccordionTriggerProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let acc = use_context::<AccordionContext>();
    let item = use_context::<AccordionItemContext>();
    let trigger_ref = element_ref();
    if let Some(a) = acc {
        let reg = trigger_ref.clone();
        a.triggers.update(|list| {
            if !list.contains(&reg) {
                list.push(reg);
            }
        });
        let rm = trigger_ref.clone();
        let rm_sig = a.triggers;
        cleanup(move || {
            if let Some(mut list) = untracked(|| rm_sig.try_get()) {
                list.retain(|r| r != &rm);
                rm_sig.try_set(list);
            }
        });
    }
    let open = move || item.is_some_and(|i| i.open.get());
    let disabled = move || item.is_some_and(|i| i.disabled.get());
    let chevron_deg = animated_value(if open() { 180.0 } else { 0.0 });
    effect(move || {
        let target = if open() { 180.0 } else { 0.0 };
        if reduce_motion() {
            chevron_deg.set(target);
        } else {
            chevron_deg.spring(target, wp_spring_snappy());
        }
    });
    let key_ref = trigger_ref.clone();

    view()
        .w_full()
        .on_key_down(move |e: &KeyEvent| {
            let Some(a) = acc else { return };
            match e.key.as_str() {
                "ArrowDown" => a.move_focus(&key_ref, 1),
                "ArrowUp" => a.move_focus(&key_ref, -1),
                "Home" => a.focus_edge(true),
                "End" => a.focus_edge(false),
                _ => {}
            }
        })
        .child(
            base_acc_header().w_full().flex_row().child(
                base_acc_trigger()
                    .element_ref(&trigger_ref)
                    .accessibility_label(props.accessibility_label)
                    .flex_1()
                    .min_h(px(tokens::TOUCH_TARGET))
                    .py(px(tokens::SPACE_2))
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(tokens::SPACE_3))
                    .cursor_pointer()
                    .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
                    .focus_visible(move |s| {
                        s.outline(px(tokens::BORDER))
                            .outline_color(move || t.accent())
                    })
                    .active(move |s| press_tilt(s, disabled))
                    .disabled_style(|s| s.opacity(0.4))
                    .child(
                        view()
                            .flex_1()
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_2))
                            .children_each(props.children, move |child, _| {
                                typography::label_or_as_is(child, || {
                                    typography::subtitle(text(""))
                                        .text_color(move || t.foreground())
                                })
                            }),
                    )
                    .child(
                        icon(IconName::ChevronDown)
                            .size(px(16.0))
                            .text_color(move || if open() { t.accent() } else { t.subtle() })
                            .bind_rotate(&chevron_deg),
                    ),
            ),
        )
}

/// Props of [`AccordionPanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionPanelProps {
    /// Content displayed while the [`AccordionItem`] is open.
    pub children: Prop<Children>,
}

/// Collapsible body region inside [`AccordionItem`].
#[component]
pub fn AccordionPanel(props: AccordionPanelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    base_acc_panel()
        .w_full()
        .child(
            view()
                .w_full()
                .pb(px(tokens::SPACE_4))
                .flex_col()
                .gap(px(tokens::SPACE_2))
                .text_color(move || t.subtle())
                .children_each(props.children, move |child, _| {
                    typography::label_or_as_is(child, || {
                        typography::body(text("")).text_color(move || t.subtle())
                    })
                }),
        )
}

// ---- Collapsible* ----------------------------------------------------------

#[derive(Clone, Copy)]
struct CollapsibleContext {
    open: Memo<bool>,
    open_prop: Prop<Option<bool>>,
    own: Signal<bool>,
    disabled: Prop<bool>,
    cx: Scope<CollapsibleEvent>,
}

impl CollapsibleContext {
    fn toggle(self) {
        if self.disabled.get_untracked() {
            return;
        }
        trigger_wp_layout_spring();
        let next = !self.open.get_untracked();
        if self.open_prop.get_untracked().is_none() {
            self.own.set(next);
        }
        self.cx.emit(CollapsibleEvent::OpenChange(next));
    }
}

/// Props of [`Collapsible`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsibleProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional shorthand trigger title (renders automatically when no [`CollapsibleTrigger`] is used).
    pub title: Prop<Option<SharedString>>,
    /// Disables toggling when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// [`CollapsibleTrigger`] + [`CollapsibleContent`] or direct content when `title` is set.
    pub children: Prop<Children>,
}

/// Events emitted by [`Collapsible`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CollapsibleEvent {
    /// Collapsible open state changed.
    #[args(open)]
    OpenChange(bool),
}

/// Metro disclosure region supporting controlled (`open`) and uncontrolled
/// (`defaultOpen`) expansion.
#[component]
pub fn Collapsible(props: CollapsibleProps, cx: Scope<CollapsibleEvent>) -> impl IntoElement {
    let own = signal(props.default_open.get_untracked());
    let open = computed(move || props.open.get().unwrap_or_else(|| own.get()));

    provide_context(CollapsibleContext {
        open,
        open_prop: props.open,
        own,
        disabled: props.disabled,
        cx,
    });

    match props.title.get_untracked() {
        Some(title_text) => view()
            .w_full()
            .flex_col()
            .child(collapsible_trigger().label(Some(title_text)))
            .child(collapsible_content().child(props.children)),
        None => view().w_full().flex_col().child(props.children),
    }
}

/// Props of [`CollapsibleTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsibleTriggerProps {
    /// Optional trigger text.
    pub label: Prop<Option<SharedString>>,
    /// Accessible label overriding `label`.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Custom trigger children.
    pub children: Prop<Children>,
}

/// Interactive Metro trigger toggling its enclosing [`Collapsible`].
#[component]
pub fn CollapsibleTrigger(
    props: CollapsibleTriggerProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let ctx = use_context::<CollapsibleContext>();
    let is_open = move || ctx.is_some_and(|c| c.open.get());
    let is_disabled = move || ctx.is_some_and(|c| c.disabled.get());
    let chevron_deg = animated_value(if is_open() { 180.0 } else { 0.0 });
    effect(move || {
        let target = if is_open() { 180.0 } else { 0.0 };
        if reduce_motion() {
            chevron_deg.set(target);
        } else {
            chevron_deg.spring(target, wp_spring_snappy());
        }
    });

    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .focusable(move || !is_disabled())
            .disabled(is_disabled)
            .cursor_pointer()
            .accessibility_state(move || AccessibilityState {
                expanded: Some(is_open()),
                ..AccessibilityState::default()
            })
            .label(move || {
                props
                    .accessibility_label
                    .get()
                    .or_else(|| props.label.get())
                    .unwrap_or_default()
            })
            .min_h(px(tokens::TOUCH_TARGET))
            .px(px(tokens::SPACE_3))
            .border_2()
            .border_color(move || t.control_border())
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(tokens::SPACE_2))
            .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
            .active(move |s| press_tilt(s, is_disabled))
            .on_press(move || {
                if let Some(c) = ctx {
                    c.toggle();
                }
            }),
    )
    .child(dynamic(move || {
        props.label.get().map(|lbl| {
            typography::body(text(lbl))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || t.foreground())
                .into_element()
        })
    }))
    .child(props.children)
    .child(
        icon(IconName::ChevronDown)
            .size(px(16.0))
            .text_color(move || t.foreground())
            .bind_rotate(&chevron_deg),
    )
}

/// Props of [`CollapsibleContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsibleContentProps {
    /// Content displayed while open.
    pub children: Prop<Children>,
}

/// Body panel inside [`Collapsible`].
#[component]
pub fn CollapsibleContent(
    props: CollapsibleContentProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let ctx = use_context::<CollapsibleContext>();
    let open = move || ctx.is_some_and(|c| c.open.get());
    nsh_base::collapsible()
        .open(open)
        .style_when(move || !open(), |s| s.hidden())
        .content(view().pt(px(tokens::SPACE_2)).child(props.children))
}

// ============================================================================
// Carousel (FlipView), CarouselContent, CarouselItem, CarouselPrevious, CarouselNext
// ============================================================================

/// Slide orientation of [`Carousel`] / [`FlipView`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CarouselOrientation {
    /// Horizontal left-to-right slides (default).
    #[default]
    Horizontal,
    /// Vertical top-to-bottom slides.
    Vertical,
}

#[derive(Clone, Copy)]
struct CarouselContext(Prop<CarouselOrientation>);

/// Props of [`Carousel`] (and [`FlipView`]).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselProps {
    /// Controlled zero-based active slide index.
    pub index: Prop<Option<u32>>,
    /// Initial slide index when uncontrolled (default `0`).
    #[prop(default)]
    pub default_index: Prop<u32>,
    /// Slide axis (`"horizontal"` or `"vertical"`).
    #[prop(default)]
    pub orientation: Prop<CarouselOrientation>,
    /// Wraps around seamlessly past first and last slides.
    #[prop(default)]
    pub looping: Prop<bool>,
    /// Accessible label for the carousel.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`CarouselContent`], [`CarouselPrevious`], and [`CarouselNext`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`Carousel`] (and [`FlipView`]).
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarouselEvent {
    /// Active slide index changed.
    #[args(index)]
    Select(u32),
}

/// Windows Phone `FlipView` / `Carousel` gallery built on `nsh_base::carousel`.
#[component]
pub fn Carousel(props: CarouselProps, cx: Scope<CarouselEvent>) -> impl IntoElement {
    let orientation = props.orientation;
    provide_context(CarouselContext(orientation));
    nsh_base::carousel()
        .index(props.index)
        .default_index(props.default_index)
        .axis(move || match orientation.get() {
            CarouselOrientation::Horizontal => Axis::Horizontal,
            CarouselOrientation::Vertical => Axis::Vertical,
        })
        .looping(props.looping)
        .accessibility_label(props.accessibility_label)
        .on_change(move |index: &u32| {
            trigger_haptic(WpHaptic::Selection);
            cx.emit(CarouselEvent::Select(*index));
        })
        .relative()
        .w_full()
        .child(props.children)
}

/// Rust alias for [`Carousel`].
pub type FlipView = Carousel;
/// Rust alias for [`CarouselProps`].
pub type FlipViewProps = CarouselProps;
/// Rust alias for [`CarouselEvent`].
pub type FlipViewEvent = CarouselEvent;
/// Rust alias for [`CarouselElement`].
pub type FlipViewElement = CarouselElement;

/// Creates a [`FlipView`] element (alias for [`carousel`]).
pub fn flip_view() -> FlipViewElement {
    carousel()
}

/// Props of [`CarouselContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselContentProps {
    /// [`CarouselItem`] slides.
    pub children: Prop<Children>,
}

/// Scrollable snapping track inside [`Carousel`].
#[component]
pub fn CarouselContent(props: CarouselContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let ctx = use_context::<CarouselContext>();
    view().overflow_hidden().w_full().child(
        nsh_base::carousel_content()
            .flex()
            .style_with(move |s| match ctx.map_or(CarouselOrientation::Horizontal, |c| c.0.get()) {
                CarouselOrientation::Horizontal => s.flex_row(),
                CarouselOrientation::Vertical => s.flex_col(),
            })
            .child(props.children),
    )
}

/// Props of [`CarouselItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselItemProps {
    /// Accessible label for this slide.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Slide content.
    pub children: Prop<Children>,
}

/// Individual slide item inside [`CarouselContent`].
#[component]
pub fn CarouselItem(props: CarouselItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::carousel_item()
        .accessibility_label(props.accessibility_label)
        .w_full()
        .flex_shrink_0()
        .child(props.children)
}

/// Props of [`CarouselPrevious`] and [`CarouselNext`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CarouselControlProps {
    /// Accessible label (defaults to `"Previous slide"` / `"Next slide"`).
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Sharp `0px` `2px`-bordered previous-slide button for [`Carousel`].
#[component]
pub fn CarouselPrevious(
    props: CarouselControlProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    nsh_base::carousel_previous()
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| Some("Previous slide".into()))
        })
        .cursor_pointer()
        .size(px(tokens::TOUCH_TARGET))
        .bg(move || t.chrome())
        .border_2()
        .border_color(move || t.control_border())
        .flex_row()
        .items_center()
        .justify_center()
        .hover(|s| s.bg(move || t.accent()))
        .focus_visible(move |s| {
            s.outline(px(tokens::BORDER))
                .outline_color(move || t.accent())
        })
        .child(
            icon(IconName::ChevronLeft)
                .size(px(16.0))
                .text_color(move || t.foreground()),
        )
}

/// Sharp `0px` `2px`-bordered next-slide button for [`Carousel`].
#[component]
pub fn CarouselNext(props: CarouselControlProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    nsh_base::carousel_next()
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| Some("Next slide".into()))
        })
        .cursor_pointer()
        .size(px(tokens::TOUCH_TARGET))
        .bg(move || t.chrome())
        .border_2()
        .border_color(move || t.control_border())
        .flex_row()
        .items_center()
        .justify_center()
        .hover(|s| s.bg(move || t.accent()))
        .focus_visible(move |s| {
            s.outline(px(tokens::BORDER))
                .outline_color(move || t.accent())
        })
        .child(
            icon(IconName::ChevronRight)
                .size(px(16.0))
                .text_color(move || t.foreground()),
        )
}

// ============================================================================
// ResizablePanelGroup, ResizablePanel, ResizableHandle, ScrollArea, Scrollbar
// ============================================================================

/// Props of [`ResizablePanelGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResizablePanelGroupProps {
    /// Split axis: `"horizontal"` (default) or `"vertical"`.
    #[prop(default = Axis::Horizontal)]
    pub layout: Prop<Axis>,
    /// [`ResizablePanel`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`ResizablePanelGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResizablePanelGroupEvent {
    /// Panel sizes changed after a handle drag, in points.
    #[args(sizes)]
    Resize(Vec<f32>),
}

/// Sharp Metro split panel container with accent-highlighted resize dividers.
#[component]
pub fn ResizablePanelGroup(
    props: ResizablePanelGroupProps,
    cx: Scope<ResizablePanelGroupEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    nsh_base::resizable_panel_group()
        .axis(move || props.layout.get())
        .handle_accessibility_label(move || {
            Some(match props.layout.get() {
                Axis::Horizontal => "Resize panels horizontally".into(),
                _ => "Resize panels vertically".into(),
            })
        })
        .handle_style(move |s: StyleRefinement| {
            timing_fast(s.bg(move || t.border()).transition_colors())
                .group_hover(|s| s.bg(move || t.accent()))
                .group_active(|s| s.bg(move || t.accent()))
        })
        .on_resize(move |sizes: &Vec<Points>| {
            cx.emit(ResizablePanelGroupEvent::Resize(
                sizes.iter().map(|p| p.0).collect(),
            ));
        })
        .child(props.children)
}

impl ResizablePanelGroupElement {
    /// Horizontal split orientation: `.layout(Axis::Horizontal)`.
    pub fn horizontal(self) -> Self {
        self.layout(Axis::Horizontal)
    }

    /// Vertical split orientation: `.layout(Axis::Vertical)`.
    pub fn vertical(self) -> Self {
        self.layout(Axis::Vertical)
    }
}

/// Props of [`ResizablePanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResizablePanelProps {
    /// Preferred initial size along the group axis, in points.
    pub size: Prop<Option<f32>>,
    /// Minimum size in points (default `64pt`).
    #[prop(default = 64.0)]
    pub min_size: Prop<f32>,
    /// Maximum size in points.
    pub max_size: Prop<Option<f32>>,
    /// Panel contents.
    pub children: Prop<Children>,
}

/// Individual panel inside [`ResizablePanelGroup`].
#[component]
pub fn ResizablePanel(props: ResizablePanelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::resizable_panel()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .size(move || props.size.get().map(px))
        .min_size(move || px(props.min_size.get()))
        .max_size(move || props.max_size.get().map(px))
        .child(props.children)
}

/// Props of [`ResizableHandle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResizableHandleProps {
    /// Draws a visible Metro grip mark along the handle when `true`.
    #[prop(default)]
    pub with_handle: Prop<bool>,
}

/// Optional Metro divider handle marker for [`ResizablePanelGroup`] compositions.
#[component]
pub fn ResizableHandle(props: ResizableHandleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .w(px(2.0))
        .h_full()
        .bg(move || t.border())
        .flex_row()
        .items_center()
        .justify_center()
        .child(when(
            move || props.with_handle.get(),
            move || view().w(px(4.0)).h(px(20.0)).bg(move || t.control_border()),
        ))
}

/// Scroll direction of [`ScrollArea`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ScrollAreaOrientation {
    /// Vertical scrolling (default).
    #[default]
    Vertical,
    /// Horizontal scrolling.
    Horizontal,
}

/// Visibility behavior of [`ScrollArea`] scrollbar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ScrollAreaType {
    /// Shown while overflowing.
    Auto,
    /// Always visible.
    Always,
    /// Shown while actively scrolling.
    Scroll,
    /// Shown on hover or active scroll (default).
    #[default]
    Hover,
}

#[derive(Clone, Copy)]
struct ScrollAreaContext {
    target: ElementRef,
    kind: Prop<ScrollAreaType>,
    hovered: Signal<bool>,
}

/// Props of [`ScrollArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollAreaProps {
    /// Scroll axis (`"vertical"` or `"horizontal"`).
    #[prop(default)]
    pub orientation: Prop<ScrollAreaOrientation>,
    /// Scrollbar visibility mode (`"hover"`, `"scroll"`, `"auto"`, `"always"`).
    #[prop(default)]
    pub scroll_type: Prop<ScrollAreaType>,
    /// Scrollable content.
    pub children: Prop<Children>,
}

/// Scrollable Metro viewport paired with a slim sharp-edged [`Scrollbar`].
#[component]
pub fn ScrollArea(props: ScrollAreaProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let target = element_ref();
    let hovered = signal(false);
    let orientation = props.orientation.get_untracked();
    provide_context(ScrollAreaContext {
        target,
        kind: props.scroll_type,
        hovered,
    });
    view()
        .relative()
        .overflow_hidden()
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(
            scroll()
                .element_ref(&target)
                .scrollbar(false)
                .size_full()
                .when(orientation == ScrollAreaOrientation::Horizontal, |s| {
                    s.horizontal()
                })
                .child(props.children),
        )
        .child(scrollbar().orientation(orientation))
}

/// Props of [`Scrollbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollbarProps {
    /// Optional explicit scroll view [`ScrollbarTarget`] (inherits enclosing [`ScrollArea`] when omitted).
    pub target: Prop<Option<ScrollbarTarget>>,
    /// Axis of the scrollbar (`"vertical"` or `"horizontal"`).
    #[prop(default)]
    pub orientation: Prop<ScrollAreaOrientation>,
}

/// Slim sharp `0px` Metro scrollbar indicator.
#[component]
pub fn Scrollbar(props: ScrollbarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let area = use_context::<ScrollAreaContext>();
    let orientation = props.orientation.get_untracked();
    let target = move || {
        props
            .target
            .get()
            .unwrap_or_else(|| area.map_or(ScrollbarTarget::None, |a| ScrollbarTarget::Ref(a.target)))
    };

    nsh_base::scrollbar()
        .scroll(target)
        .axis(match orientation {
            ScrollAreaOrientation::Vertical => Axis::Vertical,
            ScrollAreaOrientation::Horizontal => Axis::Horizontal,
        })
        .mode(move || match area {
            None => ScrollbarMode::Scrolling,
            Some(a) => match a.kind.get() {
                ScrollAreaType::Auto | ScrollAreaType::Always => ScrollbarMode::Always,
                ScrollAreaType::Scroll => ScrollbarMode::Scrolling,
                ScrollAreaType::Hover if a.hovered.get() => ScrollbarMode::Always,
                ScrollAreaType::Hover => ScrollbarMode::Scrolling,
            },
        })
        .min_thumb_length(px(20.0))
        .style_with(move |s| match orientation {
            ScrollAreaOrientation::Vertical => s
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(px(6.0))
                .p(px(1.0)),
            ScrollAreaOrientation::Horizontal => s
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(6.0))
                .p(px(1.0)),
        })
        .thumb_style(move |s: StyleRefinement| {
            s.flex_1().bg(move || t.dim())
        })
}

// ============================================================================
// Chat / Messaging & DirectionProvider
// ============================================================================

/// Layout direction (`"ltr"` or `"rtl"`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum Direction {
    /// Left-to-right layout.
    #[default]
    Ltr,
    /// Right-to-left layout.
    Rtl,
}

#[derive(Clone, Copy)]
struct DirectionContext(Prop<Direction>);

/// Props of [`DirectionProvider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DirectionProviderProps {
    /// Layout direction (`"ltr"` or `"rtl"`).
    #[prop(default)]
    pub direction: Prop<Direction>,
    /// Subtree inheriting this direction.
    pub children: Prop<Children>,
}

/// Sets layout direction (`ltr` / `rtl`) for descendant messaging and UI components.
#[component]
pub fn DirectionProvider(props: DirectionProviderProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(DirectionContext(props.direction));
    view()
        .direction(move || match props.direction.get() {
            Direction::Ltr => LayoutDirection::Ltr,
            Direction::Rtl => LayoutDirection::Rtl,
        })
        .child(props.children)
}

/// Returns the active [`Direction`] from the nearest enclosing [`DirectionProvider`].
pub fn use_direction() -> Direction {
    match use_context::<DirectionContext>() {
        Some(c) => c.0.get(),
        None if nsh_core::element::layout_rtl() => Direction::Rtl,
        None => Direction::Ltr,
    }
}

/// Message sender alignment (`"start"` incoming, `"end"` outgoing).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum MessageAlign {
    /// Incoming message aligned to the start edge.
    #[default]
    Start,
    /// Outgoing user message aligned to the end edge.
    End,
}

#[derive(Clone, Copy)]
struct MessageContext {
    align: Prop<MessageAlign>,
}

/// Props of structural message layout wrappers ([`MessageGroup`], [`MessageAvatar`], [`MessageContent`]).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessagePartProps {
    /// Child elements.
    pub children: Prop<Children>,
}

/// Groups consecutive messages from the same sender.
#[component]
pub fn MessageGroup(props: MessagePartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view().w_full().flex_col().gap(px(tokens::SPACE_2)).child(props.children)
}

/// Props of [`Message`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageProps {
    /// Alignment (`"start"` or `"end"`).
    #[prop(default)]
    pub align: Prop<MessageAlign>,
    /// [`MessageAvatar`] and [`MessageContent`] children.
    pub children: Prop<Children>,
}

/// Single conversation turn row.
#[component]
pub fn Message(props: MessageProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(MessageContext { align: props.align });
    view()
        .w_full()
        .gap(px(tokens::SPACE_2))
        .style_with(move |s| {
            if props.align.get() == MessageAlign::End {
                s.flex_row_reverse()
            } else {
                s.flex_row()
            }
        })
        .child(props.children)
}

impl MessageElement {
    /// Aligns the message to the end edge (outgoing user message).
    pub fn end(self) -> Self {
        self.align(MessageAlign::End)
    }
}

/// Square Metro contact avatar slot beside a [`Message`].
#[component]
pub fn MessageAvatar(props: MessagePartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .size(px(32.0))
        .flex_shrink_0()
        .self_end()
        .bg(move || t.surface())
        .flex_row()
        .items_center()
        .justify_center()
        .child(props.children)
}

/// Column holding header, bubbles, attachments, and footer of a [`Message`].
#[component]
pub fn MessageContent(props: MessagePartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let msg = use_context::<MessageContext>();
    let end = move || msg.is_some_and(|m| m.align.get() == MessageAlign::End);
    view()
        .flex_1()
        .min_w(px(0.0))
        .flex_col()
        .gap(px(tokens::SPACE_1))
        .style_when(end, |s| s.items_end())
        .child(props.children)
}

/// Props of [`MessageHeader`] and [`MessageFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageMetaProps {
    /// Metadata text (sender name or delivery status).
    pub text: Prop<Option<SharedString>>,
    /// Additional metadata children.
    pub children: Prop<Children>,
}

/// Sender header label above a [`Message`].
#[component]
pub fn MessageHeader(props: MessageMetaProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .child(dynamic(move || {
            props.text.get().map(|lbl| {
                typography::caption(text(lbl))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || t.subtle())
                    .into_element()
            })
        }))
        .child(props.children)
}

/// Timestamp or delivery status line beneath a [`Message`].
#[component]
pub fn MessageFooter(props: MessageMetaProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .child(dynamic(move || {
            props.text.get().map(|lbl| {
                typography::caption(text(lbl))
                    .text_color(move || t.subtle())
                    .into_element()
            })
        }))
        .child(props.children)
}

// ---- MessageScroller* ------------------------------------------------------

/// Opening scroll position of a [`MessageScrollerProvider`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum MessageScrollerScrollPosition {
    /// First message.
    Start,
    /// Last message (default).
    #[default]
    End,
    /// Last anchored message.
    LastAnchor,
}

/// Scroll target direction for [`MessageScrollerButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum MessageScrollerButtonDirection {
    /// Scroll to top.
    Start,
    /// Scroll to bottom (default).
    #[default]
    End,
}

/// Scroll alignment mode for [`MessageScrollerHandle::scroll_to_message`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum MessageScrollerScrollAlign {
    /// Align top edge.
    #[default]
    Start,
    /// Center in viewport.
    Center,
    /// Align bottom edge.
    End,
    /// Minimal scroll to make visible.
    Nearest,
}

/// Which scroll edges have remaining content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MessageScrollerScrollable {
    /// More content above.
    pub start: bool,
    /// More content below.
    pub end: bool,
}

/// Visible messages report from [`MessageScrollerHandle`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageScrollerVisibility {
    /// Current active anchor message ID.
    pub current_anchor_id: Option<SharedString>,
    /// Visible message IDs.
    pub visible_message_ids: Vec<SharedString>,
}

#[derive(Clone, Copy)]
struct ScrollerState {
    list_ref: ElementRef,
    scrollable: Signal<MessageScrollerScrollable>,
    ids: Signal<Vec<SharedString>>,
}

/// Imperative handle returned by [`use_message_scroller`].
#[derive(Clone, Copy)]
pub struct MessageScrollerHandle {
    state: ScrollerState,
}

impl MessageScrollerHandle {
    /// Scrolls to the first message.
    pub fn scroll_to_start(&self) {
        self.state.list_ref.scroll_to_offset(px(0.0), false);
    }

    /// Scrolls to the last message.
    pub fn scroll_to_end(&self) {
        self.state.list_ref.scroll_to_end(false);
    }

    /// Scrolls to message `id` with `align`.
    pub fn scroll_to_message(&self, id: &str, align: MessageScrollerScrollAlign) {
        if let Some(idx) = self
            .state
            .ids
            .with_untracked(|ids| ids.iter().position(|x| x.as_ref() == id))
        {
            let position = match align {
                MessageScrollerScrollAlign::Start => 0.0,
                MessageScrollerScrollAlign::Center => 0.5,
                MessageScrollerScrollAlign::End => 1.0,
                MessageScrollerScrollAlign::Nearest => 0.5,
            };
            self.state
                .list_ref
                .scroll_to_index(idx as u32, Percentage(position), px(0.0), false);
        }
    }

    /// Returns which edges can currently scroll.
    pub fn scrollable(&self) -> MessageScrollerScrollable {
        self.state.scrollable.get()
    }

    /// Returns a visibility snapshot of anchored/visible message IDs.
    pub fn visibility(&self) -> MessageScrollerVisibility {
        MessageScrollerVisibility {
            current_anchor_id: self.state.ids.with(|v| v.last().cloned()),
            visible_message_ids: self.state.ids.get(),
        }
    }
}

/// Returns a [`MessageScrollerHandle`] for the nearest [`MessageScrollerProvider`].
pub fn use_message_scroller() -> Option<MessageScrollerHandle> {
    use_context::<ScrollerState>().map(|state| MessageScrollerHandle { state })
}

/// Props of [`MessageScrollerProvider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerProviderProps {
    /// Keeps scrolled to bottom as new messages stream in (default `true`).
    #[prop(default = true)]
    pub auto_scroll: Prop<bool>,
    /// Initial scroll anchor position.
    #[prop(default)]
    pub default_scroll_position: Prop<MessageScrollerScrollPosition>,
    /// Child scroller and jump-to-bottom button.
    pub children: Prop<Children>,
}

/// Context provider coordinating transcript scrolling and jump buttons.
#[component]
pub fn MessageScrollerProvider(
    props: MessageScrollerProviderProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let state = ScrollerState {
        list_ref: element_ref(),
        scrollable: signal(MessageScrollerScrollable::default()),
        ids: signal(Vec::new()),
    };
    provide_context(state);
    view()
        .relative()
        .size_full()
        .min_h(px(0.0))
        .flex_col()
        .child(props.children)
}

/// Props of structural scroller parts ([`MessageScroller`], [`MessageScrollerViewport`], [`MessageScrollerItem`]).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerPartProps {
    /// Child elements.
    pub children: Prop<Children>,
}

/// Outer frame of a message transcript.
#[component]
pub fn MessageScroller(
    props: MessageScrollerPartProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    view()
        .relative()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .child(props.children)
}

/// Scrollable viewport wrapper inside [`MessageScroller`].
#[component]
pub fn MessageScrollerViewport(
    props: MessageScrollerPartProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Group)
        .label("Messages")
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .child(props.children)
}

/// Props of [`MessageScrollerContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerContentProps {
    /// Optional virtualized list slot for message rows.
    pub items: Prop<Option<Slot>>,
    /// Message IDs corresponding to each list row.
    #[prop(default)]
    pub message_ids: Prop<Vec<SharedString>>,
    /// Optional non-virtualized children when `items` is omitted.
    pub children: Prop<Children>,
}

/// Transcript list container inside [`MessageScrollerViewport`].
#[component]
pub fn MessageScrollerContent(
    props: MessageScrollerContentProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let state = use_context::<ScrollerState>();
    effect(move || {
        if let Some(s) = state {
            s.ids.set(props.message_ids.get());
        }
    });
    match props.items.get_untracked() {
        Some(slot) => {
            let v = view().flex_1().min_h(px(0.0)).slot(Some(slot), |s| s);
            match state {
                Some(s) => v.element_ref(&s.list_ref).into_element(),
                None => v.into_element(),
            }
        }
        None => {
            let sc = scroll().flex_1().min_h(px(0.0)).scrollbar(false);
            let sc = match state {
                Some(s) => sc.element_ref(&s.list_ref),
                None => sc,
            };
            sc.child(
                view()
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .p(px(tokens::SPACE_3))
                    .child(props.children),
            )
            .into_element()
        }
    }
}

/// Individual row wrapper inside [`MessageScrollerContent`].
#[component]
pub fn MessageScrollerItem(
    props: MessageScrollerPartProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    view().w_full().flex_col().child(props.children)
}

/// Props of [`MessageScrollerButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerButtonProps {
    /// Target edge (`"start"` or `"end"`).
    #[prop(default)]
    pub direction: Prop<MessageScrollerButtonDirection>,
    /// Accessible button label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Sharp `0px` `2px`-bordered scroll-to-latest/start floating button.
#[component]
pub fn MessageScrollerButton(
    props: MessageScrollerButtonProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let handle = use_message_scroller();
    let dir = props.direction;
    view()
        .role(AccessibilityRole::Button)
        .label(move || {
            props.accessibility_label.get().unwrap_or_else(|| {
                if dir.get() == MessageScrollerButtonDirection::Start {
                    "Scroll to top".into()
                } else {
                    "Scroll to bottom".into()
                }
            })
        })
        .focusable(true)
        .cursor_pointer()
        .absolute()
        .right(px(tokens::SPACE_4))
        .bottom(px(tokens::SPACE_4))
        .size(px(36.0))
        .bg(move || t.chrome())
        .border_2()
        .border_color(move || t.control_border())
        .flex_row()
        .items_center()
        .justify_center()
        .hover(|s| s.bg(move || t.accent()))
        .active(|s| press_tilt(s, || false))
        .on_press(move || {
            if let Some(h) = handle {
                match dir.get_untracked() {
                    MessageScrollerButtonDirection::Start => h.scroll_to_start(),
                    MessageScrollerButtonDirection::End => h.scroll_to_end(),
                }
            }
        })
        .child(dynamic(move || {
            let ic = if dir.get() == MessageScrollerButtonDirection::Start {
                IconName::ArrowUp
            } else {
                IconName::ArrowDown
            };
            icon(ic)
                .size(px(16.0))
                .text_color(move || t.foreground())
                .into_element()
        }))
}

// ---- Bubble* (WP8 Messaging Sharp Corner-Tailed Bubbles) -------------------

/// Visual style of a [`Bubble`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum BubbleVariant {
    /// WP8 user accent bubble (`PhoneAccentBrush` + `on_accent`).
    #[default]
    Default,
    /// Secondary surface bubble.
    Secondary,
    /// Incoming chrome/surface bubble.
    Muted,
    /// Subtle accent-tinted bubble.
    Tinted,
    /// `2px` bordered transparent bubble.
    Outline,
    /// Unboxed plain message text.
    Ghost,
    /// Destructive error bubble.
    Destructive,
}

/// Bubble horizontal alignment (`"start"` or `"end"`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum BubbleAlign {
    /// Start side (incoming).
    #[default]
    Start,
    /// End side (outgoing).
    End,
}

/// Vertical edge for [`BubbleReactions`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum BubbleReactionsSide {
    /// Top edge.
    Top,
    /// Bottom edge (default).
    #[default]
    Bottom,
}

/// Horizontal corner for [`BubbleReactions`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum BubbleReactionsAlign {
    /// Start corner.
    Start,
    /// End corner (default).
    #[default]
    End,
}

#[derive(Clone, Copy)]
struct BubbleContext {
    variant: Prop<BubbleVariant>,
    align: Prop<BubbleAlign>,
}

/// Props of [`BubbleGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BubbleGroupProps {
    /// [`Bubble`] children.
    pub children: Prop<Children>,
}

/// Vertical stack of consecutive [`Bubble`]s.
#[component]
pub fn BubbleGroup(props: BubbleGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view().w_full().flex_col().gap(px(tokens::SPACE_2)).child(props.children)
}

/// Props of [`Bubble`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BubbleProps {
    /// Bubble color style (`"default"`, `"secondary"`, `"muted"`, `"tinted"`, `"outline"`, `"ghost"`, `"destructive"`).
    #[prop(default)]
    pub variant: Prop<BubbleVariant>,
    /// Bubble horizontal alignment (`"start"` or `"end"`).
    #[prop(default)]
    pub align: Prop<BubbleAlign>,
    /// [`BubbleContent`] and optional [`BubbleReactions`].
    pub children: Prop<Children>,
}

/// Windows Phone 8 sharp `0px` messaging bubble with corner tail indicator.
#[component]
pub fn Bubble(props: BubbleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let msg = use_context::<MessageContext>();
    let effective_align = computed(move || {
        if msg.is_some_and(|m| m.align.get() == MessageAlign::End) {
            BubbleAlign::End
        } else {
            props.align.get()
        }
    });
    provide_context(BubbleContext {
        variant: props.variant,
        align: props.align,
    });
    view()
        .relative()
        .flex_col()
        .gap(px(2.0))
        .max_w(move || {
            if props.variant.get() == BubbleVariant::Ghost {
                relative(1.0)
            } else {
                relative(0.82)
            }
        })
        .style_when(
            move || effective_align.get() == BubbleAlign::End,
            |s| s.self_end(),
        )
        .child(props.children)
}

impl BubbleElement {
    /// Applies `BubbleVariant::Secondary`.
    pub fn secondary(self) -> Self {
        self.variant(BubbleVariant::Secondary)
    }
    /// Applies `BubbleVariant::Muted`.
    pub fn muted(self) -> Self {
        self.variant(BubbleVariant::Muted)
    }
    /// Applies `BubbleVariant::Tinted`.
    pub fn tinted(self) -> Self {
        self.variant(BubbleVariant::Tinted)
    }
    /// Applies `BubbleVariant::Outline`.
    pub fn outline(self) -> Self {
        self.variant(BubbleVariant::Outline)
    }
    /// Applies `BubbleVariant::Ghost`.
    pub fn ghost(self) -> Self {
        self.variant(BubbleVariant::Ghost)
    }
    /// Applies `BubbleVariant::Destructive`.
    pub fn destructive(self) -> Self {
        self.variant(BubbleVariant::Destructive)
    }
    /// Aligns the bubble to the end edge.
    pub fn end(self) -> Self {
        self.align(BubbleAlign::End)
    }
}

/// Props of [`BubbleContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BubbleContentProps {
    /// Message body text.
    pub text: Prop<Option<SharedString>>,
    /// Makes the bubble interactive (quick reply / clickable message).
    #[prop(default)]
    pub pressable: Prop<bool>,
    /// Accessible label when `pressable` is `true`.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Rich content inside the bubble.
    pub children: Prop<Children>,
}

/// Events emitted by [`BubbleContent`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BubbleContentEvent {
    /// Pressable bubble was tapped.
    Press,
}

/// Text/content box inside [`Bubble`] styled with sharp `0px` Metro colors and corner tail accent.
#[component]
pub fn BubbleContent(
    props: BubbleContentProps,
    cx: Scope<BubbleContentEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let b = use_context::<BubbleContext>();
    let msg = use_context::<MessageContext>();
    let variant = move || b.map_or(BubbleVariant::Default, |c| c.variant.get());
    let is_end = move || {
        msg.is_some_and(|m| m.align.get() == MessageAlign::End)
            || b.is_some_and(|c| c.align.get() == BubbleAlign::End)
    };
    let pressable = props.pressable.get_untracked();

    let box_bg = move || match variant() {
        BubbleVariant::Default => t.accent(),
        BubbleVariant::Secondary => t.surface(),
        BubbleVariant::Muted => t.chrome(),
        BubbleVariant::Tinted => t.accent().opacity(0.22),
        BubbleVariant::Outline => t.background(),
        BubbleVariant::Ghost => AdaptiveColor::TRANSPARENT,
        BubbleVariant::Destructive => t.danger(),
    };
    let box_fg = move || match variant() {
        BubbleVariant::Default | BubbleVariant::Destructive => t.on_accent(),
        _ => t.foreground(),
    };

    let tail = when(
        move || variant() != BubbleVariant::Ghost,
        move || {
            view()
                .w(px(10.0))
                .h(px(6.0))
                .bg(box_bg)
                .style_when(is_end, |s| s.self_end())
        },
    );

    let body = view()
        .px(move || {
            if variant() == BubbleVariant::Ghost {
                px(0.0)
            } else {
                px(tokens::SPACE_3)
            }
        })
        .py(move || {
            if variant() == BubbleVariant::Ghost {
                px(0.0)
            } else {
                px(tokens::SPACE_2)
            }
        })
        .bg(box_bg)
        .text_color(box_fg)
        .style_when(
            move || variant() == BubbleVariant::Outline,
            move |s| s.border_2().border_color(move || t.control_border()),
        )
        .when(pressable, move |v| {
            v.role(AccessibilityRole::Button)
                .focusable(true)
                .cursor_pointer()
                .optional_label(move || props.accessibility_label.get().or_else(|| props.text.get()))
                .active(|s| press_tilt(s, || false))
                .on_press(move || cx.emit(BubbleContentEvent::Press))
        })
        .child(dynamic(move || {
            props.text.get().map(|lbl| {
                typography::body(text(lbl))
                    .text_color(box_fg)
                    .into_element()
            })
        }))
        .child(props.children);

    view().flex_col().child(body).child(tail)
}

/// Props of [`BubbleReactions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BubbleReactionsProps {
    /// Vertical edge (`"top"` or `"bottom"`).
    #[prop(default)]
    pub side: Prop<BubbleReactionsSide>,
    /// Horizontal alignment (`"start"` or `"end"`).
    #[prop(default)]
    pub align: Prop<BubbleReactionsAlign>,
    /// Accessible description for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Reaction badges or buttons.
    pub children: Prop<Children>,
}

/// Sharp `0px` reaction strip attached to a [`Bubble`] edge.
#[component]
pub fn BubbleReactions(props: BubbleReactionsProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_1))
        .px(px(tokens::SPACE_2))
        .py(px(2.0))
        .bg(move || t.surface())
        .border_1()
        .border_color(move || t.border())
        .optional_label(props.accessibility_label)
        .style_when(
            move || props.align.get() == BubbleReactionsAlign::End,
            |s| s.self_end(),
        )
        .child(props.children)
}

// ---- Attachment* -----------------------------------------------------------

/// Lifecycle state of an [`Attachment`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AttachmentState {
    /// Queued, dashed border.
    Idle,
    /// Upload in progress.
    Uploading,
    /// Processing preview.
    Processing,
    /// Failed with `danger` border/text.
    Error,
    /// Ready/completed (default).
    #[default]
    Done,
}

/// Size tier of an [`Attachment`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AttachmentSize {
    /// Standard size (`40pt` media).
    #[default]
    Default,
    /// Small size (`32pt` media).
    Sm,
    /// Extra small size (`28pt` media).
    Xs,
}

/// Layout direction of an [`Attachment`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AttachmentOrientation {
    /// Horizontal row (default).
    #[default]
    Horizontal,
    /// Vertical tile card.
    Vertical,
}

/// Media variant inside [`AttachmentMedia`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AttachmentMediaVariant {
    /// File icon box (default).
    #[default]
    Icon,
    /// Image preview thumbnail.
    Image,
}

/// Props of [`Attachment`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentProps {
    /// Upload/processing state.
    #[prop(default)]
    pub state: Prop<AttachmentState>,
    /// Size tier.
    #[prop(default)]
    pub size: Prop<AttachmentSize>,
    /// Horizontal or vertical layout.
    #[prop(default)]
    pub orientation: Prop<AttachmentOrientation>,
    /// [`AttachmentMedia`], [`AttachmentContent`], [`AttachmentActions`], [`AttachmentTrigger`] children.
    pub children: Prop<Children>,
}

/// Sharp `0px` Metro file/media attachment card.
#[component]
pub fn Attachment(props: AttachmentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .relative()
        .p(px(tokens::SPACE_2))
        .bg(move || t.surface())
        .border_2()
        .border_color(move || {
            if props.state.get() == AttachmentState::Error {
                t.danger()
            } else {
                t.border()
            }
        })
        .text_color(move || t.foreground())
        .style_with(move |s| match props.orientation.get() {
            AttachmentOrientation::Horizontal => {
                s.flex_row().items_center().gap(px(tokens::SPACE_2)).min_w(px(180.0))
            }
            AttachmentOrientation::Vertical => {
                s.flex_col().items_start().gap(px(tokens::SPACE_2)).w(px(120.0))
            }
        })
        .child(props.children)
}

/// Props of [`AttachmentMedia`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentMediaProps {
    /// `"icon"` or `"image"`.
    #[prop(default)]
    pub variant: Prop<AttachmentMediaVariant>,
    /// Windows Phone icon when `variant` is `"icon"`.
    pub icon: Prop<Option<IconName>>,
    /// Image URI when `variant` is `"image"`.
    pub src: Prop<Option<SharedString>>,
    /// Accessible alt text for the image.
    pub alt: Prop<Option<SharedString>>,
    /// Custom media children.
    pub children: Prop<Children>,
}

/// Square icon or thumbnail preview inside [`Attachment`].
#[component]
pub fn AttachmentMedia(props: AttachmentMediaProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .size(px(40.0))
        .flex_shrink_0()
        .bg(move || t.inset())
        .flex_row()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .child(dynamic(move || {
            props.icon.get().map(|ic| {
                icon(ic)
                    .size(px(18.0))
                    .text_color(move || t.foreground())
                    .into_element()
            })
        }))
        .child(dynamic(move || {
            props.src.get().map(|src| {
                image(src)
                    .size_full()
                    .accessible(props.alt.get().is_some())
                    .optional_label(props.alt.get())
                    .into_element()
            })
        }))
        .child(props.children)
}

/// Props of structural attachment wrappers ([`AttachmentContent`], [`AttachmentActions`], [`AttachmentGroup`]).
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentPartProps {
    /// Child elements.
    pub children: Prop<Children>,
}

/// Text metadata column inside [`Attachment`].
#[component]
pub fn AttachmentContent(props: AttachmentPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.0))
        .flex_col()
        .gap(px(2.0))
        .child(props.children)
}

/// Props of [`AttachmentTitle`] and [`AttachmentDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentTextProps {
    /// Displayed text.
    pub text: Prop<SharedString>,
}

/// File name inside [`AttachmentContent`].
#[component]
pub fn AttachmentTitle(props: AttachmentTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    typography::body(text(move || props.text.get()))
        .font_weight(FontWeight::SEMIBOLD)
        .number_of_lines(1)
        .text_color(move || t.foreground())
}

/// File metadata inside [`AttachmentContent`].
#[component]
pub fn AttachmentDescription(
    props: AttachmentTextProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    typography::caption(text(move || props.text.get()))
        .number_of_lines(1)
        .text_color(move || t.subtle())
}

/// Action button strip inside [`Attachment`].
#[component]
pub fn AttachmentActions(props: AttachmentPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .relative()
        .z_index(2)
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_1))
        .child(props.children)
}

/// Props of [`AttachmentAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentActionProps {
    /// Action icon.
    pub icon: Prop<Option<IconName>>,
    /// Accessible label for the action button.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`AttachmentAction`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AttachmentActionEvent {
    /// Action button was pressed.
    Press,
}

/// Small icon action button inside [`AttachmentActions`].
#[component]
pub fn AttachmentAction(
    props: AttachmentActionProps,
    cx: Scope<AttachmentActionEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .optional_label(props.accessibility_label)
            .focusable(true)
            .cursor_pointer()
            .size(px(28.0))
            .flex_row()
            .items_center()
            .justify_center()
            .hover(|s| s.bg(move || t.foreground().opacity(0.08)))
            .active(|s| press_tilt(s, || false))
            .on_press(move || cx.emit(AttachmentActionEvent::Press)),
    )
    .child(dynamic(move || {
        props.icon.get().map(|ic| {
            icon(ic)
                .size(px(14.0))
                .text_color(move || t.foreground())
                .into_element()
        })
    }))
}

/// Props of [`AttachmentTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentTriggerProps {
    /// Accessible label for opening the attachment.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`AttachmentTrigger`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AttachmentTriggerEvent {
    /// Attachment overlay trigger was pressed.
    Press,
}

/// Full-card interactive overlay inside [`Attachment`].
#[component]
pub fn AttachmentTrigger(
    props: AttachmentTriggerProps,
    cx: Scope<AttachmentTriggerEvent>,
) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .z_index(1)
        .role(AccessibilityRole::Button)
        .optional_label(props.accessibility_label)
        .focusable(true)
        .cursor_pointer()
        .on_press(move || cx.emit(AttachmentTriggerEvent::Press))
}

/// Horizontal scrolling group of [`Attachment`]s.
#[component]
pub fn AttachmentGroup(props: AttachmentPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    wp_scroll_x()
        .scrollbar(false)
        .w_full()
        .child(
            view()
                .flex_row()
                .items_stretch()
                .gap(px(tokens::SPACE_2))
                .py(px(tokens::SPACE_1))
                .child(props.children),
        )
}

// ---- Marker* ---------------------------------------------------------------

/// Visual style of a conversation timeline [`Marker`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum MarkerVariant {
    /// Inline subtle text marker.
    #[default]
    Default,
    /// Centered text flanked by hairline horizontal rules.
    Separator,
    /// Marker underlined by a full-width hairline divider.
    Border,
}

/// Props of [`Marker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MarkerProps {
    /// Visual style (`"default"`, `"separator"`, `"border"`).
    #[prop(default)]
    pub variant: Prop<MarkerVariant>,
    /// Makes the marker clickable as a button.
    #[prop(default)]
    pub pressable: Prop<bool>,
    /// Styles and exposes the marker as a link.
    #[prop(default)]
    pub link: Prop<bool>,
    /// Accessible label when interactive.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// [`MarkerIcon`] and [`MarkerContent`] children.
    pub children: Prop<Children>,
}

/// Events emitted by [`Marker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarkerEvent {
    /// Interactive marker was pressed.
    Press,
}

/// Conversation timeline marker (day divider, system status, or event note).
#[component]
pub fn Marker(props: MarkerProps, cx: Scope<MarkerEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let link = props.link.get_untracked();
    let pressable = link || props.pressable.get_untracked();
    let is_sep = move || props.variant.get() == MarkerVariant::Separator;
    let is_border = move || props.variant.get() == MarkerVariant::Border;

    let row = view()
        .w_full()
        .min_h(px(24.0))
        .flex_row()
        .items_center()
        .gap(px(tokens::SPACE_2))
        .text_color(move || t.subtle())
        .style_when(is_border, move |s| {
            s.pb(px(tokens::SPACE_2))
                .border_b_1()
                .border_color(move || t.border())
        })
        .child(when(is_sep, move || {
            view().flex_1().h(px(tokens::HAIRLINE)).bg(move || t.border())
        }))
        .child(props.children)
        .child(when(is_sep, move || {
            view().flex_1().h(px(tokens::HAIRLINE)).bg(move || t.border())
        }));

    if !pressable {
        row
    } else {
        row.role(if link {
            AccessibilityRole::Link
        } else {
            AccessibilityRole::Button
        })
        .focusable(true)
        .optional_label(props.accessibility_label)
        .cursor_pointer()
        .on_press(move || cx.emit(MarkerEvent::Press))
    }
}

impl MarkerElement {
    /// Applies `MarkerVariant::Separator`.
    pub fn separator(self) -> Self {
        self.variant(MarkerVariant::Separator)
    }
    /// Applies `MarkerVariant::Border`.
    pub fn border(self) -> Self {
        self.variant(MarkerVariant::Border)
    }
}

/// Props of [`MarkerIcon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MarkerIconProps {
    /// Windows Phone icon name.
    pub icon: Prop<Option<IconName>>,
    /// Custom icon content.
    pub children: Prop<Children>,
}

/// Leading `14pt` icon inside [`Marker`].
#[component]
pub fn MarkerIcon(props: MarkerIconProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .accessibility_elements_hidden(true)
        .flex_row()
        .items_center()
        .child(dynamic(move || {
            props.icon.get().map(|ic| {
                icon(ic)
                    .size(px(14.0))
                    .text_color(move || t.subtle())
                    .into_element()
            })
        }))
        .child(props.children)
}

/// Props of [`MarkerContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MarkerContentProps {
    /// Marker label text.
    pub text: Prop<Option<SharedString>>,
    /// Custom marker content.
    pub children: Prop<Children>,
}

/// Text label inside [`Marker`].
#[component]
pub fn MarkerContent(props: MarkerContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    view()
        .flex_row()
        .items_center()
        .child(dynamic(move || {
            props.text.get().map(|lbl| {
                typography::caption(text(lbl))
                    .text_color(move || t.subtle())
                    .into_element()
            })
        }))
        .child(props.children)
}

// ============================================================================
// ListView (with ReorderMode & Drag-to-Reorder)
// ============================================================================

/// Selection behavior for [`ListView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum ListViewSelectionMode {
    /// Rows emit `Press` only without persistent selection state (default).
    #[default]
    None,
    /// Single-row selection with accent indicator.
    Single,
    /// Multi-row selection tracking a list of selected item IDs.
    Multiple,
}

/// Data item rendered inside [`ListView`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ListViewItem {
    /// Unique row identifier.
    pub id: SharedString,
    /// Primary `24pt` Light Metro row title.
    pub title: SharedString,
    /// Optional subtle subtitle line.
    pub subtitle: Option<SharedString>,
    /// Optional trailing metadata text.
    pub meta: Option<SharedString>,
    /// Optional leading Windows Phone icon.
    pub icon: Option<IconName>,
    /// Disables selection, press, and reordering for this item when `true`.
    #[prop(default)]
    pub disabled: bool,
}

impl ListViewItem {
    /// Creates a new [`ListViewItem`] with `id` and `title`.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            meta: None,
            icon: None,
            disabled: false,
        }
    }

    /// Sets the row subtitle.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets the trailing metadata text.
    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Sets the leading icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Marks the row disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Payload emitted by [`ListViewEvent::Reorder`] after an item moves.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ListViewReorderEvent {
    /// Original zero-based index before the reorder.
    pub from: u32,
    /// Destination zero-based index after the reorder.
    pub to: u32,
    /// Reordered item list reflecting the new order.
    pub items: Vec<ListViewItem>,
}

/// Props of [`ListView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListViewProps {
    /// Ordered list items rendered by the list view.
    #[prop(default)]
    pub items: Prop<Vec<ListViewItem>>,
    /// Controlled reorder mode state (`true` reveals grip handles, Move Up/Down, and drag-to-reorder).
    pub reorder_mode: Prop<Option<bool>>,
    /// Initial reorder mode when uncontrolled (default `false`).
    #[prop(default)]
    pub default_reorder_mode: Prop<bool>,
    /// Row selection mode (`"none"`, `"single"`, `"multiple"`).
    #[prop(default)]
    pub selection_mode: Prop<ListViewSelectionMode>,
    /// Controlled selected item IDs.
    pub selected_ids: Prop<Option<Vec<SharedString>>>,
    /// Initial selected item IDs when uncontrolled.
    #[prop(default)]
    pub default_selected_ids: Prop<Vec<SharedString>>,
    /// Shows a Metro header toggle button (`"reorder"` / `"done"`) to switch `reorder_mode`.
    #[prop(default)]
    pub show_reorder_toggle: Prop<bool>,
    /// Label displayed when `items` is empty.
    pub empty_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`ListView`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListViewEvent {
    /// Row was pressed (when not in reorder mode).
    #[args(id)]
    Press(SharedString),
    /// Selection ID list changed (`Single` or `Multiple` mode).
    #[args(selected)]
    SelectionChange(Vec<SharedString>),
    /// Reorder mode toggled on or off.
    #[args(reorder_mode)]
    ReorderModeChange(bool),
    /// Item was moved via drag-to-reorder or Move Up/Down controls.
    #[args(event)]
    Reorder(ListViewReorderEvent),
}

/// Windows Phone `ListView` supporting `None`/`Single`/`Multiple` selection and
/// `ReorderMode` with grip handles, accessible Move Up / Move Down buttons, and
/// vertical pointer/touch drag-to-reorder with a live accent drop indicator.
#[component]
pub fn ListView(props: ListViewProps, cx: Scope<ListViewEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_items = signal(props.items.get_untracked());
    effect(move || {
        own_items.set(props.items.get());
    });

    let own_reorder = signal(props.default_reorder_mode.get_untracked());
    let own_selected = signal(props.default_selected_ids.get_untracked());

    let is_reorder = computed(move || props.reorder_mode.get().unwrap_or_else(|| own_reorder.get()));
    let current_selected =
        computed(move || props.selected_ids.get().unwrap_or_else(|| own_selected.get()));

    // Active drag state: (from_index, start_page_y, current_dy, target_to_index)
    let drag_state = signal(None::<(usize, f32, f32, usize)>);
    let focused_idx = signal(None::<usize>);
    let row_height = signal(58.0_f32);

    let set_reorder_mode = move |next: bool| {
        trigger_haptic(WpHaptic::Selection);
        trigger_wp_layout_spring();
        if props.reorder_mode.get_untracked().is_none() {
            own_reorder.set(next);
        }
        cx.emit(ListViewEvent::ReorderModeChange(next));
    };

    let move_item = move |from: usize, to: usize| {
        let mut list = own_items.get_untracked();
        if from >= list.len() || to >= list.len() || from == to {
            return;
        }
        trigger_haptic(WpHaptic::Selection);
        trigger_wp_layout_spring();
        let item = list.remove(from);
        list.insert(to, item);
        own_items.set(list.clone());
        cx.emit(ListViewEvent::Reorder(ListViewReorderEvent {
            from: from as u32,
            to: to as u32,
            items: list,
        }));
    };

    let toggle_select = move |id: SharedString| {
        let mode = props.selection_mode.get_untracked();
        match mode {
            ListViewSelectionMode::None => {}
            ListViewSelectionMode::Single => {
                trigger_haptic(WpHaptic::Selection);
                let next = vec![id];
                if props.selected_ids.get_untracked().is_none() {
                    own_selected.set(next.clone());
                }
                cx.emit(ListViewEvent::SelectionChange(next));
            }
            ListViewSelectionMode::Multiple => {
                trigger_haptic(WpHaptic::Selection);
                let mut next = current_selected.get_untracked();
                if let Some(pos) = next.iter().position(|x| x == &id) {
                    next.remove(pos);
                } else {
                    next.push(id);
                }
                if props.selected_ids.get_untracked().is_none() {
                    own_selected.set(next.clone());
                }
                cx.emit(ListViewEvent::SelectionChange(next));
            }
        }
    };

    let update_drag = move |page_y: f32| {
        let Some((from, start_y, _, _)) = drag_state.get_untracked() else {
            return;
        };
        let len = own_items.with_untracked(|v| v.len());
        if len == 0 {
            return;
        }
        let rh = row_height.get_untracked().max(24.0);
        let dy = page_y - start_y;
        let to = (from as isize + (dy / rh).round() as isize).clamp(0, (len - 1) as isize) as usize;
        drag_state.set(Some((from, start_y, dy, to)));
    };

    let finish_drag = move || {
        let Some((from, _, _, to)) = drag_state.get_untracked() else {
            return;
        };
        trigger_wp_layout_spring();
        drag_state.set(None);
        if from != to {
            move_item(from, to);
        }
    };

    let header_bar = when(
        move || props.show_reorder_toggle.get(),
        move || {
            view()
                .w_full()
                .pb(px(tokens::SPACE_2))
                .flex_row()
                .items_center()
                .justify_end()
                .child(
                    transition_colors(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(move || {
                                if is_reorder.get() {
                                    "Done reordering"
                                } else {
                                    "Reorder items"
                                }
                            })
                            .focusable(true)
                            .cursor_pointer()
                            .hit_slop(touch_hit_slop(44.0, 34.0))
                            .focus_visible(move |s| {
                                s.outline(px(tokens::BORDER))
                                    .outline_color(move || t.accent())
                            })
                            .h(px(34.0))
                            .px(px(tokens::SPACE_3))
                            .border(px(tokens::BORDER))
                            .border_color(move || {
                                if is_reorder.get() {
                                    t.accent()
                                } else {
                                    t.control_border()
                                }
                            })
                            .bg(move || {
                                if is_reorder.get() {
                                    t.accent()
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_2))
                            .active(|s| press_tilt(s, || false))
                            .on_press(move || set_reorder_mode(!is_reorder.get_untracked())),
                    )
                    .child(
                        icon(if is_reorder.get() {
                            IconName::Check
                        } else {
                            IconName::List
                        })
                        .size(px(14.0))
                        .text_color(move || {
                            if is_reorder.get() {
                                t.on_accent()
                            } else {
                                t.foreground()
                            }
                        }),
                    )
                    .child(
                        typography::caption(text(move || {
                            if is_reorder.get() {
                                crate::wp_text("done")
                            } else {
                                crate::wp_text("reorder")
                            }
                        }))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || {
                            if is_reorder.get() {
                                t.on_accent()
                            } else {
                                t.foreground()
                            }
                        }),
                    ),
                )
        },
    );

    view()
        .w_full()
        .flex_col()
        .on_key_down(move |e: &KeyEvent| {
            let list = own_items.get_untracked();
            if list.is_empty() {
                return;
            }
            match e.key.as_str() {
                "Escape" => {
                    if is_reorder.get_untracked() {
                        set_reorder_mode(false);
                    }
                }
                "ArrowUp" => {
                    let cur = focused_idx.get_untracked().unwrap_or(0);
                    if e.modifiers.alt && is_reorder.get_untracked() && cur > 0 {
                        move_item(cur, cur - 1);
                        focused_idx.set(Some(cur - 1));
                    } else if cur > 0 {
                        let next = cur - 1;
                        focused_idx.set(Some(next));
                        if matches!(
                            props.selection_mode.get_untracked(),
                            ListViewSelectionMode::Single
                        ) && let Some(item) = list.get(next)
                            && !item.disabled
                        {
                            toggle_select(item.id.clone());
                        }
                    }
                }
                "ArrowDown" => {
                    let cur = focused_idx.get_untracked().unwrap_or(0);
                    let last = list.len().saturating_sub(1);
                    if e.modifiers.alt && is_reorder.get_untracked() && cur < last {
                        move_item(cur, cur + 1);
                        focused_idx.set(Some(cur + 1));
                    } else if cur < last {
                        let next = cur + 1;
                        focused_idx.set(Some(next));
                        if matches!(
                            props.selection_mode.get_untracked(),
                            ListViewSelectionMode::Single
                        ) && let Some(item) = list.get(next)
                            && !item.disabled
                        {
                            toggle_select(item.id.clone());
                        }
                    }
                }
                ch if (e.modifiers.ctrl || e.modifiers.cmd)
                    && ch.eq_ignore_ascii_case("a")
                    && matches!(
                        props.selection_mode.get_untracked(),
                        ListViewSelectionMode::Multiple
                    ) =>
                {
                    let all_ids: Vec<SharedString> = list
                        .iter()
                        .filter(|i| !i.disabled)
                        .map(|i| i.id.clone())
                        .collect();
                    let next = if current_selected.get_untracked().len() == all_ids.len() {
                        Vec::new()
                    } else {
                        all_ids
                    };
                    trigger_haptic(WpHaptic::Selection);
                    if props.selected_ids.get_untracked().is_none() {
                        own_selected.set(next.clone());
                    }
                    cx.emit(ListViewEvent::SelectionChange(next));
                }
                _ => {}
            }
        })
        .on_touch(move |ev: &TouchEvent| {
            if let Some(pt) = ev.points.first() {
                match ev.phase {
                    TouchPhase::Move => {
                        if drag_state.get_untracked().is_some() {
                            update_drag(pt.page.y.0);
                        }
                    }
                    TouchPhase::End | TouchPhase::Cancel => {
                        release_pointer(pt.id);
                        if drag_state.get_untracked().is_some() {
                            finish_drag();
                        }
                    }
                    TouchPhase::Start => {}
                }
            }
        })
        .child(header_bar)
        .child(dynamic(move || {
            let items = own_items.get();
            let reordering = is_reorder.get();
            let selected = current_selected.get();
            let total = items.len();

            if items.is_empty() {
                return view()
                    .w_full()
                    .py(px(tokens::SPACE_4))
                    .child(
                        typography::body(text(
                            props
                                .empty_label
                                .get()
                                .unwrap_or_else(|| SharedString::from("no items")),
                        ))
                        .text_color(move || t.subtle()),
                    )
                    .into_element();
            }

            view()
                .w_full()
                .flex_col()
                .children(
                    items
                        .into_iter()
                        .enumerate()
                        .map(move |(idx, item)| {
                            let item_id = item.id.clone();
                            let item_title = item.title.clone();
                            let item_subtitle = item.subtitle.clone();
                            let item_meta = item.meta.clone();
                            let item_icon = item.icon;
                            let disabled = item.disabled;
                            let is_sel = selected.iter().any(|s| s == &item_id);

                            let is_dragging_this =
                                move || drag_state.get().is_some_and(|(from, _, _, _)| from == idx);
                            let drop_before = move || {
                                drag_state
                                    .get()
                                    .is_some_and(|(from, _, _, to)| from != to && to == idx && to < from)
                            };
                            let drop_after = move || {
                                drag_state
                                    .get()
                                    .is_some_and(|(from, _, _, to)| from != to && to == idx && to > from)
                            };

                            let id_press = item_id.clone();
                            let row_main = transition_colors(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label(item_title.clone())
                                    .focusable(!disabled && !reordering)
                                    .disabled(disabled)
                                    .accessibility_state(move || AccessibilityState {
                                        selected: is_sel,
                                        disabled,
                                        ..AccessibilityState::default()
                                    })
                                    .cursor(if reordering && !disabled {
                                        Cursor::Grab
                                    } else {
                                        Cursor::Pointer
                                    })
                                    .w_full()
                                    .min_h(px(56.0))
                                    .px(px(tokens::SPACE_3))
                                    .py(px(tokens::SPACE_2))
                                    .border_b_1()
                                    .border_color(move || t.border())
                                    .bg(move || {
                                        if is_dragging_this() {
                                            t.chrome()
                                        } else if is_sel {
                                            t.accent().opacity(0.18)
                                        } else {
                                            AdaptiveColor::TRANSPARENT
                                        }
                                    })
                                    .style_when(is_dragging_this, move |s| {
                                        let dy = drag_state
                                            .get()
                                            .map_or(0.0, |(_, _, dy, _)| dy);
                                        s.z_index(10).translate_y(px(dy)).opacity(0.9)
                                    })
                                    .on_layout(move |b: &Bounds<Points>| {
                                        if idx == 0 && b.size.height.0 > 20.0 {
                                            row_height.set(b.size.height.0);
                                        }
                                    })
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_3))
                                    .focus_visible(move |s| {
                                        s.outline(px(tokens::BORDER))
                                            .outline_color(move || t.accent())
                                    })
                                    .on_focus(move || focused_idx.set(Some(idx)))
                                    .on_press(move || {
                                        if disabled || reordering {
                                            return;
                                        }
                                        focused_idx.set(Some(idx));
                                        toggle_select(id_press.clone());
                                        cx.emit(ListViewEvent::Press(id_press.clone()));
                                    }),
                            )
                            .child(if reordering {
                                Some(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label(format!("Drag {}", item_title))
                                        .cursor(Cursor::Grab)
                                        .hit_slop(touch_hit_slop(32.0, 32.0))
                                        .size(px(32.0))
                                        .flex_row()
                                        .items_center()
                                        .justify_center()
                                        .on_touch(move |ev: &TouchEvent| {
                                            if !disabled
                                                && ev.phase == TouchPhase::Start
                                                && let Some(pt) = ev.points.first()
                                            {
                                                claim_pointer(pt.id);
                                                trigger_haptic(WpHaptic::Light);
                                                focused_idx.set(Some(idx));
                                                drag_state.set(Some((
                                                    idx,
                                                    pt.page.y.0,
                                                    0.0,
                                                    idx,
                                                )));
                                            }
                                        })
                                        .child(
                                            icon(IconName::Menu)
                                                .size(px(16.0))
                                                .text_color(move || t.accent()),
                                        )
                                        .into_element(),
                                )
                            } else {
                                None
                            })
                            .child(item_icon.map(|ic| {
                                icon(ic)
                                    .size(px(20.0))
                                    .text_color(move || {
                                        if is_sel {
                                            t.accent()
                                        } else {
                                            t.foreground()
                                        }
                                    })
                                    .into_element()
                            }))
                            .child(
                                view()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        typography::title(text(item_title.clone()))
                                            .number_of_lines(1)
                                            .text_color(move || {
                                                if disabled {
                                                    t.disabled()
                                                } else if is_sel {
                                                    t.accent()
                                                } else {
                                                    t.foreground()
                                                }
                                            }),
                                    )
                                    .child(item_subtitle.map(|sub| {
                                        typography::caption(text(sub))
                                            .number_of_lines(1)
                                            .text_color(move || {
                                                if disabled {
                                                    t.disabled()
                                                } else {
                                                    t.subtle()
                                                }
                                            })
                                            .into_element()
                                    })),
                            )
                            .child(item_meta.map(|m| {
                                typography::caption(text(m))
                                    .tabular_nums()
                                    .text_color(move || t.subtle())
                                    .into_element()
                            }))
                            .child(if reordering {
                                let can_up = !disabled && idx > 0;
                                let can_down = !disabled && idx + 1 < total;
                                Some(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(tokens::SPACE_1))
                                        .child(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(format!("Move {} up", item_title))
                                                .focusable(can_up)
                                                .disabled(!can_up)
                                                .cursor_pointer()
                                                .hit_slop(touch_hit_slop(32.0, 32.0))
                                                .focus_visible(move |s| {
                                                    s.outline(px(tokens::BORDER))
                                                        .outline_color(move || t.accent())
                                                })
                                                .size(px(32.0))
                                                .border_1()
                                                .border_color(move || t.border())
                                                .flex_row()
                                                .items_center()
                                                .justify_center()
                                                .on_press(move || {
                                                    if can_up {
                                                        move_item(idx, idx - 1);
                                                    }
                                                })
                                                .child(
                                                    icon(IconName::ChevronUp)
                                                        .size(px(14.0))
                                                        .text_color(move || {
                                                            if can_up {
                                                                t.foreground()
                                                            } else {
                                                                t.disabled()
                                                            }
                                                        }),
                                                ),
                                        )
                                        .child(
                                            view()
                                                .role(AccessibilityRole::Button)
                                                .label(format!("Move {} down", item_title))
                                                .focusable(can_down)
                                                .disabled(!can_down)
                                                .cursor_pointer()
                                                .hit_slop(touch_hit_slop(32.0, 32.0))
                                                .focus_visible(move |s| {
                                                    s.outline(px(tokens::BORDER))
                                                        .outline_color(move || t.accent())
                                                })
                                                .size(px(32.0))
                                                .border_1()
                                                .border_color(move || t.border())
                                                .flex_row()
                                                .items_center()
                                                .justify_center()
                                                .on_press(move || {
                                                    if can_down {
                                                        move_item(idx, idx + 1);
                                                    }
                                                })
                                                .child(
                                                    icon(IconName::ChevronDown)
                                                        .size(px(14.0))
                                                        .text_color(move || {
                                                            if can_down {
                                                                t.foreground()
                                                            } else {
                                                                t.disabled()
                                                            }
                                                        }),
                                                ),
                                        )
                                        .into_element(),
                                )
                            } else {
                                None
                            });

                            view()
                                .w_full()
                                .flex_col()
                                .child(when(drop_before, move || {
                                    view().w_full().h(px(tokens::ACCENT_BAR)).bg(move || t.accent())
                                }))
                                .child(row_main)
                                .child(when(drop_after, move || {
                                    view().w_full().h(px(tokens::ACCENT_BAR)).bg(move || t.accent())
                                }))
                                .into_element()
                        })
                        .collect::<Vec<_>>(),
                )
                .into_element()
        }))
}

// ============================================================================
// PullToRefresh
// ============================================================================

/// Props of [`PullToRefresh`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PullToRefreshProps {
    /// Controlled refreshing state; shows the Metro accent progress strip while `true`.
    #[prop(default)]
    pub refreshing: Prop<bool>,
    /// Downward pull distance in points required to arm a refresh (default `64pt`).
    #[prop(default = 64.0)]
    pub threshold: Prop<f32>,
    /// Label shown while pulling before reaching `threshold`.
    pub pull_label: Prop<Option<SharedString>>,
    /// Label shown once the pull exceeds `threshold`.
    pub release_label: Prop<Option<SharedString>>,
    /// Label shown while `refreshing` is `true`.
    pub refreshing_label: Prop<Option<SharedString>>,
    /// Disables pull-to-refresh and keyboard refresh shortcuts when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Scrollable content hosted inside the pull-to-refresh container.
    pub children: Prop<Children>,
}

/// Events emitted by [`PullToRefresh`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PullToRefreshEvent {
    /// User pulled past `threshold` and released, or pressed `F5` / `Ctrl+R` / `Cmd+R`.
    Refresh,
}

/// Cross-platform Metro pull-to-refresh container combining touch pull-down at the
/// top of a vertical scroll view with haptic threshold detent and desktop `F5` /
/// `Ctrl+R` / `Cmd+R` refresh parity.
#[component]
pub fn PullToRefresh(
    props: PullToRefreshProps,
    cx: Scope<PullToRefreshEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let scroll_y = signal(0.0_f32);
    let drag_start = signal(None::<(f32, f32)>);
    let pull_px = signal(0.0_f32);
    let armed_haptic = signal(false);

    let trigger_refresh = move || {
        if props.disabled.get_untracked() || props.refreshing.get_untracked() {
            return;
        }
        trigger_haptic(WpHaptic::Medium);
        cx.emit(PullToRefreshEvent::Refresh);
    };

    on_key("f5", move |_| trigger_refresh());
    on_key("mod+r", move |_| trigger_refresh());

    let progress = computed(move || {
        let thr = props.threshold.get().max(16.0);
        (pull_px.get() / thr).clamp(0.0, 1.0)
    });
    let show_header = computed(move || props.refreshing.get() || pull_px.get() > 2.0);
    let header_h = computed(move || {
        if props.refreshing.get() {
            36.0
        } else {
            pull_px.get().clamp(0.0, 52.0)
        }
    });

    let status_text = move || -> SharedString {
        if props.refreshing.get() {
            props
                .refreshing_label
                .get()
                .unwrap_or_else(|| SharedString::from("refreshing..."))
        } else if progress.get() >= 1.0 {
            props
                .release_label
                .get()
                .unwrap_or_else(|| SharedString::from("release to refresh"))
        } else {
            props
                .pull_label
                .get()
                .unwrap_or_else(|| SharedString::from("pull to refresh"))
        }
    };

    let on_start = move |x: f32, y: f32| {
        if props.disabled.get_untracked()
            || props.refreshing.get_untracked()
            || scroll_y.get_untracked() > 1.0
        {
            drag_start.set(None);
            return;
        }
        drag_start.set(Some((x, y)));
        armed_haptic.set(false);
    };

    let on_move = move |x: f32, y: f32| {
        let Some((sx, sy)) = drag_start.get_untracked() else {
            return;
        };
        if scroll_y.get_untracked() > 1.0 {
            drag_start.set(None);
            pull_px.set(0.0);
            return;
        }
        let dy = y - sy;
        let dx = x - sx;
        if dy > 4.0 && dy > dx.abs() * 1.1 {
            let thr = props.threshold.get_untracked().max(16.0);
            let damped = (dy * 0.5).clamp(0.0, thr * 1.6);
            pull_px.set(damped);
            if damped >= thr && !armed_haptic.get_untracked() {
                armed_haptic.set(true);
                trigger_haptic(WpHaptic::Medium);
            } else if damped < thr {
                armed_haptic.set(false);
            }
        } else if dy <= 0.0 {
            pull_px.set(0.0);
        }
    };

    let on_end = move |cancelled: bool| {
        if drag_start.get_untracked().is_none() {
            return;
        }
        let pulled = pull_px.get_untracked();
        let thr = props.threshold.get_untracked().max(16.0);
        drag_start.set(None);
        pull_px.set(0.0);
        armed_haptic.set(false);
        if !cancelled && pulled >= thr {
            trigger_refresh();
        }
    };

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .overflow_hidden()
        .on_key_down(move |e: &KeyEvent| {
            let is_f5 = e.key.as_str() == "F5";
            let is_mod_r = (e.modifiers.ctrl || e.modifiers.cmd) && e.key.eq_ignore_ascii_case("r");
            if is_f5 || is_mod_r {
                trigger_refresh();
            }
        })
        .on_touch(move |e: &TouchEvent| match e.phase {
            TouchPhase::Start => {
                if let Some(pt) = e.points.first() {
                    on_start(pt.location.x.0, pt.location.y.0);
                }
            }
            TouchPhase::Move => {
                if let Some(pt) = e.points.first() {
                    on_move(pt.location.x.0, pt.location.y.0);
                }
            }
            TouchPhase::End => on_end(false),
            TouchPhase::Cancel => on_end(true),
        })
        .on_press_down(move |e: &PressEvent| on_start(e.position.x.0, e.position.y.0))
        .on_mouse_move(move |e: &MouseEvent| {
            if drag_start.get_untracked().is_some() {
                on_move(e.position.x.0, e.position.y.0);
            }
        })
        .on_press_up(move |_e: &PressEvent| on_end(false))
        .child(when(
            move || show_header.get(),
            move || {
                view()
                    .w_full()
                    .h(move || px(header_h.get()))
                    .overflow_hidden()
                    .bg(move || t.chrome())
                    .flex_col()
                    .justify_between()
                    .child(
                        view()
                            .w_full()
                            .h(px(tokens::ACCENT_BAR))
                            .bg(move || t.border())
                            .child(
                                view()
                                    .h_full()
                                    .w(move || {
                                        if props.refreshing.get() {
                                            relative(1.0)
                                        } else {
                                            relative(progress.get())
                                        }
                                    })
                                    .bg(move || t.accent()),
                            ),
                    )
                    .child(
                        view()
                            .flex_1()
                            .w_full()
                            .px(px(tokens::SPACE_3))
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                icon(IconName::Refresh)
                                    .size(px(14.0))
                                    .text_color(move || {
                                        if props.refreshing.get() || progress.get() >= 1.0 {
                                            t.accent()
                                        } else {
                                            t.subtle()
                                        }
                                    }),
                            )
                            .child(
                                typography::caption(text(status_text))
                                    .text_color(move || {
                                        if props.refreshing.get() || progress.get() >= 1.0 {
                                            t.accent()
                                        } else {
                                            t.subtle()
                                        }
                                    }),
                            ),
                    )
            },
        ))
        .child(
            wp_scroll()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .on_scroll(move |e: &ScrollEvent| scroll_y.set(e.offset.y.0))
                .child(props.children),
        )
}

// ============================================================================
// SwipeItem / SwipeActions
// ============================================================================

/// Action button descriptor revealed on the leading or trailing side of a [`SwipeItem`].
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct SwipeActionItem {
    /// Action identifier emitted with [`SwipeItemEvent::Action`].
    pub id: SharedString,
    /// Short visible label rendered inside the sharp Metro action strip.
    pub label: SharedString,
    /// Optional Windows Phone icon shown above the label.
    pub icon: Option<IconName>,
    /// Renders the action in destructive `danger` red when `true`.
    pub destructive: bool,
    /// Renders the action in active `accent` fill when `true`.
    pub accent: bool,
}

impl SwipeActionItem {
    /// Creates a standard Metro [`SwipeActionItem`].
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            destructive: false,
            accent: false,
        }
    }

    /// Attaches a Windows Phone icon to the swipe action button.
    pub fn with_icon(mut self, ic: IconName) -> Self {
        self.icon = Some(ic);
        self
    }

    /// Styles the action as a destructive (`danger`) action.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// Styles the action with the active Windows Phone accent color.
    pub fn accent(mut self) -> Self {
        self.accent = true;
        self
    }
}

/// Props of [`SwipeItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwipeItemProps {
    /// Actions revealed by swiping right (leading edge).
    #[prop(default)]
    pub leading_actions: Prop<Vec<SwipeActionItem>>,
    /// Actions revealed by swiping left (trailing edge).
    #[prop(default)]
    pub trailing_actions: Prop<Vec<SwipeActionItem>>,
    /// Width in points of each sharp Metro action button (default `76pt`).
    #[prop(default = 76.0)]
    pub action_width: Prop<f32>,
    /// Disables horizontal swipe gestures and keyboard shortcuts when `true`.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Foreground row content that slides to reveal actions.
    pub children: Prop<Children>,
}

/// Events emitted by [`SwipeItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwipeItemEvent {
    /// User pressed or triggered one of the swipe actions.
    #[args(id)]
    Action(SharedString),
    /// Revealed action tray opened (`true`) or closed (`false`).
    #[args(open)]
    OpenChange(bool),
}

/// Cross-platform Metro swipeable list row (`SwipeItem` / `SwipeActions`) supporting
/// touch and mouse horizontal drag-to-reveal, haptic detent, desktop right-click
/// toggle, and keyboard (`ArrowLeft` / `ArrowRight` / `Delete` / `Escape`) fallback.
#[component]
pub fn SwipeItem(props: SwipeItemProps, cx: Scope<SwipeItemEvent>) -> impl IntoElement {
    let t = scoped_theme();
    // Positive offset = leading revealed (swiped right); negative = trailing revealed (swiped left).
    let offset_x = signal(0.0_f32);
    let drag_start = signal(None::<(f32, f32, f32)>);
    let was_open = signal(false);

    let leading_extent = move || {
        props.leading_actions.with_untracked(Vec::len) as f32
            * props.action_width.get_untracked().max(48.0)
    };
    let trailing_extent = move || {
        props.trailing_actions.with_untracked(Vec::len) as f32
            * props.action_width.get_untracked().max(48.0)
    };

    let set_offset = move |next: f32| {
        offset_x.set(next);
        let now_open = next.abs() > 1.0;
        if was_open.get_untracked() != now_open {
            was_open.set(now_open);
            cx.emit(SwipeItemEvent::OpenChange(now_open));
        }
    };

    let invoke_action = move |id: SharedString| {
        trigger_haptic(WpHaptic::Light);
        set_offset(0.0);
        cx.emit(SwipeItemEvent::Action(id));
    };

    let begin_drag = move |x: f32, y: f32| {
        if props.disabled.get_untracked() {
            return;
        }
        drag_start.set(Some((x, y, offset_x.get_untracked())));
    };

    let update_drag = move |x: f32, y: f32| {
        let Some((sx, sy, base)) = drag_start.get_untracked() else {
            return;
        };
        let dx = x - sx;
        let dy = y - sy;
        if base.abs() < 1.0 && dy.abs() > dx.abs() * 1.25 && dx.abs() < 14.0 {
            return;
        }
        let max_pos = leading_extent();
        let max_neg = -trailing_extent();
        offset_x.set((base + dx).clamp(max_neg, max_pos));
    };

    let finish_drag = move |cancelled: bool| {
        if drag_start.get_untracked().is_none() {
            return;
        }
        drag_start.set(None);
        if cancelled {
            set_offset(0.0);
            return;
        }
        let cur = offset_x.get_untracked();
        let lead = leading_extent();
        let trail = trailing_extent();
        if cur > 0.0 && lead > 0.0 && cur >= lead * 0.4 {
            trigger_haptic(WpHaptic::Light);
            set_offset(lead);
        } else if cur < 0.0 && trail > 0.0 && cur.abs() >= trail * 0.4 {
            trigger_haptic(WpHaptic::Light);
            set_offset(-trail);
        } else {
            set_offset(0.0);
        }
    };

    let render_strip = move |actions: Vec<SwipeActionItem>| {
        let w = props.action_width.get().max(48.0);
        view()
            .h_full()
            .flex_row()
            .items_stretch()
            .children(actions.into_iter().map(move |act| {
                let id_press = act.id.clone();
                let destructive = act.destructive;
                let accent = act.accent;
                let ic = act.icon;
                let lbl = act.label.clone();
                view()
                    .role(AccessibilityRole::Button)
                    .label(act.label)
                    .focusable(true)
                    .cursor_pointer()
                    .w(px(w))
                    .min_h(px(tokens::TOUCH_TARGET))
                    .px(px(tokens::SPACE_2))
                    .bg(move || {
                        if destructive {
                            t.danger()
                        } else if accent {
                            t.accent()
                        } else {
                            t.chrome()
                        }
                    })
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(4.0))
                    .focus_visible(move |s| {
                        s.outline(px(tokens::BORDER))
                            .outline_color(move || t.foreground())
                    })
                    .on_press(move || invoke_action(id_press.clone()))
                    .child(ic.map(|name| {
                        icon(name)
                            .size(px(16.0))
                            .text_color(move || {
                                if destructive || accent {
                                    t.on_accent()
                                } else {
                                    t.foreground()
                                }
                            })
                            .into_element()
                    }))
                    .child(
                        typography::caption(text(lbl))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || {
                                if destructive || accent {
                                    t.on_accent()
                                } else {
                                    t.foreground()
                                }
                            }),
                    )
                    .into_element()
            }))
    };

    view()
        .relative()
        .w_full()
        .overflow_hidden()
        .focusable(move || !props.disabled.get())
        .focus_visible(move |s| {
            s.outline(px(tokens::BORDER))
                .outline_color(move || t.accent())
        })
        .on_context_menu(move |_e: &ContextMenuEvent| {
            if props.disabled.get_untracked() {
                return;
            }
            let trail = trailing_extent();
            let lead = leading_extent();
            if offset_x.get_untracked().abs() > 1.0 {
                set_offset(0.0);
            } else if trail > 0.0 {
                trigger_haptic(WpHaptic::Light);
                set_offset(-trail);
            } else if lead > 0.0 {
                trigger_haptic(WpHaptic::Light);
                set_offset(lead);
            }
        })
        .on_key_down(move |e: &KeyEvent| {
            if props.disabled.get_untracked() {
                return;
            }
            match e.key.as_str() {
                "ArrowLeft" => {
                    let cur = offset_x.get_untracked();
                    let trail = trailing_extent();
                    if cur > 1.0 {
                        set_offset(0.0);
                    } else if trail > 0.0 {
                        trigger_haptic(WpHaptic::Light);
                        set_offset(-trail);
                    }
                }
                "ArrowRight" => {
                    let cur = offset_x.get_untracked();
                    let lead = leading_extent();
                    if cur < -1.0 {
                        set_offset(0.0);
                    } else if lead > 0.0 {
                        trigger_haptic(WpHaptic::Light);
                        set_offset(lead);
                    }
                }
                "Escape" => {
                    if offset_x.get_untracked().abs() > 1.0 {
                        set_offset(0.0);
                    }
                }
                "Delete" | "Backspace" => {
                    let found = props
                        .trailing_actions
                        .with_untracked(|v| v.iter().find(|a| a.destructive).map(|a| a.id.clone()))
                        .or_else(|| {
                            props.leading_actions.with_untracked(|v| {
                                v.iter().find(|a| a.destructive).map(|a| a.id.clone())
                            })
                        });
                    if let Some(id) = found {
                        invoke_action(id);
                    }
                }
                _ => {}
            }
        })
        // Underlying leading & trailing Metro action strips
        .child(
            view()
                .absolute()
                .inset_0()
                .flex_row()
                .items_stretch()
                .justify_between()
                .child(dynamic(move || {
                    let actions = props.leading_actions.get();
                    if actions.is_empty() {
                        view().into_element()
                    } else {
                        render_strip(actions).into_element()
                    }
                }))
                .child(dynamic(move || {
                    let actions = props.trailing_actions.get();
                    if actions.is_empty() {
                        view().into_element()
                    } else {
                        render_strip(actions).into_element()
                    }
                })),
        )
        // Sliding foreground content
        .child(
            view()
                .w_full()
                .bg(move || t.background())
                .translate_x(move || px(offset_x.get()))
                .on_touch(move |e: &TouchEvent| match e.phase {
                    TouchPhase::Start => {
                        if let Some(pt) = e.points.first() {
                            begin_drag(pt.location.x.0, pt.location.y.0);
                        }
                    }
                    TouchPhase::Move => {
                        if let Some(pt) = e.points.first() {
                            update_drag(pt.location.x.0, pt.location.y.0);
                        }
                    }
                    TouchPhase::End => finish_drag(false),
                    TouchPhase::Cancel => finish_drag(true),
                })
                .on_press_down(move |e: &PressEvent| begin_drag(e.position.x.0, e.position.y.0))
                .on_mouse_move(move |e: &MouseEvent| {
                    if drag_start.get_untracked().is_some() {
                        update_drag(e.position.x.0, e.position.y.0);
                    }
                })
                .on_press_up(move |_e: &PressEvent| finish_drag(false))
                .child(props.children),
        )
}

/// Rust alias for [`SwipeItem`].
pub type SwipeActions = SwipeItem;
/// Rust alias for [`SwipeItemProps`].
pub type SwipeActionsProps = SwipeItemProps;
/// Rust alias for [`SwipeItemEvent`].
pub type SwipeActionsEvent = SwipeItemEvent;
/// Rust alias for [`SwipeItemElement`].
pub type SwipeActionsElement = SwipeItemElement;

/// Creates a [`SwipeActions`] element (alias for [`swipe_item`]).
pub fn swipe_actions() -> SwipeActionsElement {
    swipe_item()
}

pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<Tile>()
        .register::<TileGrid>()
        .register::<BannerTile>()
        .register::<JumpList>()
        .register::<JumpListGroup>()
        .register::<ListItem>()
        .register::<ListView>()
        .register::<PullToRefresh>()
        .register::<SwipeItem>()
        .register::<Item>()
        .register::<ItemGroup>()
        .register::<ItemSeparator>()
        .register::<ItemMedia>()
        .register::<ItemContent>()
        .register::<ItemTitle>()
        .register::<ItemDescription>()
        .register::<ItemActions>()
        .register::<ItemHeader>()
        .register::<ItemFooter>()
        .register::<DescriptionList>()
        .register::<DescriptionItem>()
        .register::<DescriptionTerm>()
        .register::<DescriptionDetails>()
        .register::<Table>()
        .register::<TableHeader>()
        .register::<TableBody>()
        .register::<TableFooter>()
        .register::<TableRow>()
        .register::<TableHead>()
        .register::<TableCell>()
        .register::<TableCaption>()
        .register::<DataTable>()
        .register::<Tree>()
        .register::<Accordion>()
        .register::<AccordionItem>()
        .register::<AccordionTrigger>()
        .register::<AccordionPanel>()
        .register::<Collapsible>()
        .register::<CollapsibleTrigger>()
        .register::<CollapsibleContent>()
        .register::<Carousel>()
        .register::<CarouselContent>()
        .register::<CarouselItem>()
        .register::<CarouselPrevious>()
        .register::<CarouselNext>()
        .register::<ResizablePanelGroup>()
        .register::<ResizablePanel>()
        .register::<ResizableHandle>()
        .register::<ScrollArea>()
        .register::<Scrollbar>()
        .register::<MessageGroup>()
        .register::<Message>()
        .register::<MessageAvatar>()
        .register::<MessageContent>()
        .register::<MessageHeader>()
        .register::<MessageFooter>()
        .register::<MessageScrollerProvider>()
        .register::<MessageScroller>()
        .register::<MessageScrollerViewport>()
        .register::<MessageScrollerContent>()
        .register::<MessageScrollerItem>()
        .register::<MessageScrollerButton>()
        .register::<BubbleGroup>()
        .register::<Bubble>()
        .register::<BubbleContent>()
        .register::<BubbleReactions>()
        .register::<Attachment>()
        .register::<AttachmentMedia>()
        .register::<AttachmentContent>()
        .register::<AttachmentTitle>()
        .register::<AttachmentDescription>()
        .register::<AttachmentActions>()
        .register::<AttachmentAction>()
        .register::<AttachmentTrigger>()
        .register::<AttachmentGroup>()
        .register::<Marker>()
        .register::<MarkerIcon>()
        .register::<MarkerContent>()
        .register::<DirectionProvider>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn TileGridPhoneHarness() -> impl IntoElement {
        crate::init();
        view().w_full().p(px(tokens::SPACE_3)).child(
            tile_grid()
                .columns(4)
                .gap(8.0)
                .child(
                    live_tile()
                        .title("WideOne")
                        .size(TileSize::Wide)
                        .mode(TileMode::Flip)
                        .back_title("Back")
                        .back_content("Details"),
                )
                .child(live_tile().title("MedOne").size(TileSize::Medium))
                .child(live_tile().title("MedTwo").size(TileSize::Medium))
                .child(live_tile().title("SmOne").size(TileSize::Small)),
        )
    }

    #[test]
    fn tile_grid_fills_phone_width_with_exact_cell_math() {
        // 400pt viewport with 12pt left/right padding -> 376pt available.
        // 4 cols, 8pt gap -> cell = (376 - 24 - 0.01) / 4 = 87.9975pt.
        // Wide = 375.99pt, Med = 183.995pt (two Mediums sit on same row!).
        let mut config = EngineConfig {
            viewport: Viewport::new(px(400.0), px(700.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<TileGridPhoneHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        let wide = app.screen().layout("role:button[WideOne]").unwrap().unwrap().bounds;
        let med1 = app.screen().layout("role:button[MedOne]").unwrap().unwrap().bounds;
        let med2 = app.screen().layout("role:button[MedTwo]").unwrap().unwrap().bounds;
        let sm1 = app.screen().layout("role:button[SmOne]").unwrap().unwrap().bounds;

        assert!(
            (wide.size.width.0 - 376.0).abs() < 0.5,
            "wide tile should fill 376pt container, got {}",
            wide.size.width.0
        );
        assert!(
            (med1.origin.y.0 - med2.origin.y.0).abs() < 0.5,
            "two medium tiles should share one row: med1={:?}, med2={:?}",
            med1,
            med2
        );
        assert!(
            (med1.size.width.0 * 2.0 + 8.0 - wide.size.width.0).abs() < 0.5,
            "2 medium + gap should match wide width: med={}, wide={}",
            med1.size.width.0,
            wide.size.width.0
        );
        assert!(
            (sm1.size.width.0 * 2.0 + 8.0 - med1.size.width.0).abs() < 0.5,
            "2 small + gap should match medium width: sm={}, med={}",
            sm1.size.width.0,
            med1.size.width.0
        );
    }

    #[component]
    fn AutoFlipTileHarness() -> impl IntoElement {
        crate::init();
        let flips = signal(0u32);
        view().w_full().child(
            view().child(text(move || format!("flips={}", flips.get()))),
        ).child(
            live_tile()
                .title("Weather")
                .size(TileSize::Medium)
                .mode(TileMode::Flip)
                .subtitle("Seattle")
                .back_title("Forecast")
                .back_content("Sunny 24C")
                .auto_cycle(true)
                .on_flip_change(move |_: &bool| flips.update(|n| *n += 1)),
        )
    }

    #[test]
    fn auto_cycle_tile_staggers_and_repeats_flips() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(360.0), px(400.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<AutoFlipTileHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();

        app.wait_for("text:flips=0").unwrap();
        app.run_for(Duration::from_millis(4500)).unwrap();
        app.wait_for("text:flips=1").unwrap();
        app.run_for(Duration::from_millis(4500)).unwrap();
        app.wait_for("text:flips=2").unwrap();
    }

    #[component]
    fn JumpListPresenceHarness() -> impl IntoElement {
        crate::init();
        view().size_full().child(
            view().w(px(240.0)).h(px(160.0)).overflow_hidden().child(
                jump_list().child(
                    jump_list_group()
                        .letter("a")
                        .title(Some("Alpha".into()))
                        .child(list_item().title("Alex")),
                ),
            ),
        )
    }

    #[test]
    fn jump_list_overlay_uses_wp_presence_enter_and_exit() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(420.0), px(820.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<JumpListPresenceHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();

        app.press("role:button[Jump group a]").unwrap();
        app.wait_for("text:#").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();

        let leaf = app.screen().layout("text:#").unwrap().unwrap();
        assert!(!leaf.clipped);
        let nodes = app.screen().layout_nodes();
        let by_id: HashMap<_, _> = nodes.iter().map(|n| (n.id, n)).collect();
        let mut cur = nodes
            .iter()
            .find(|n| {
                (n.bounds.origin.x.0 - leaf.bounds.origin.x.0).abs() < 0.5
                    && (n.bounds.origin.y.0 - leaf.bounds.origin.y.0).abs() < 0.5
                    && (n.bounds.size.width.0 - leaf.bounds.size.width.0).abs() < 0.5
                    && (n.bounds.size.height.0 - leaf.bounds.size.height.0).abs() < 0.5
            })
            .expect("JumpList text node");
        let mut top = cur;
        while let Some(&p) = by_id.get(&cur.parent) {
            assert!(
                !p.clips || (p.bounds.size.width.0 - 240.0).abs() > 1.0,
                "JumpList overlay trapped in 240x160 container: {:?}",
                p.bounds
            );
            top = cur;
            cur = p;
        }
        assert!(
            top.bounds.origin.x.0.abs() < 0.5
                && top.bounds.origin.y.0.abs() < 0.5
                && (top.bounds.size.width.0 - 420.0).abs() < 0.5
                && (top.bounds.size.height.0 - 820.0).abs() < 0.5,
            "JumpList overlay expected full 420x820, got {:?}",
            top.bounds
        );

        // Pressing Escape triggers WpPresence exit (140ms): stays mounted briefly, then unmounts.
        app.press_key("Escape").unwrap();
        assert!(app.screen().matches("text:#").unwrap());
        app.run_for(Duration::from_millis(200)).unwrap();
        assert!(!app.screen().matches("text:#").unwrap());

        // Re-opening after full close and mid-close must never stay stuck invisible.
        app.press("role:button[Jump group a]").unwrap();
        app.wait_for("text:#").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(40)).unwrap();
        // Mid-exit reopen
        app.press("role:button[Jump group a]").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        let reopened = app.screen().layout("text:#").unwrap().unwrap();
        assert!(!reopened.clipped);
        app.press("text:a >> nth=1").unwrap();
        app.run_for(Duration::from_millis(220)).unwrap();
        assert!(!app.screen().matches("text:#").unwrap());
    }

    #[test]
    fn tile_size_large_dimensions_match_4x4_spec() {
        assert_eq!(TileSize::Small.dimensions(), (84.0, 84.0));
        assert_eq!(TileSize::Medium.dimensions(), (176.0, 176.0));
        assert_eq!(TileSize::Wide.dimensions(), (360.0, 176.0));
        assert_eq!(TileSize::Large.dimensions(), (360.0, 360.0));
    }

    #[component]
    fn LargeTransparentCycleTileHarness() -> impl IntoElement {
        crate::init();
        view()
            .size_full()
            .flex_col()
            .gap(px(8.0))
            .child(
                live_tile()
                    .title("HeroLarge")
                    .size(TileSize::Large)
                    .transparent(true)
                    .icon(IconName::Camera),
            )
            .child(
                crate::theme_scope()
                    .high_contrast(Some(true))
                    .child(
                        live_tile()
                            .title("HcTransparent")
                            .size(TileSize::Medium)
                            .transparent(true)
                            .icon(IconName::Settings),
                    ),
            )
            .child(
                live_tile()
                    .title("NewsCycle")
                    .size(TileSize::Wide)
                    .mode(TileMode::Cycle)
                    .cycle_items(vec![
                        "Frame Alpha".into(),
                        "Frame Beta".into(),
                        "Frame Gamma".into(),
                    ]),
            )
    }

    #[test]
    fn large_transparent_and_cycle_items_tiles_work() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(420.0), px(900.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<LargeTransparentCycleTileHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        let large = app
            .screen()
            .layout("role:button[HeroLarge]")
            .unwrap()
            .unwrap()
            .bounds;
        assert!((large.size.width.0 - 360.0).abs() < 0.5);
        assert!((large.size.height.0 - 360.0).abs() < 0.5);

        let hc = app
            .screen()
            .layout("role:button[HcTransparent]")
            .unwrap()
            .unwrap()
            .bounds;
        assert!((hc.size.width.0 - 176.0).abs() < 0.5);
        assert!((hc.size.height.0 - 176.0).abs() < 0.5);

        // Cycle mode with cycle_items renders Frame Alpha, then advances on each press and wraps.
        app.wait_for("text:Frame Alpha").unwrap();
        app.press("role:button[NewsCycle]").unwrap();
        app.wait_for("text:Frame Beta").unwrap();
        app.press("role:button[NewsCycle]").unwrap();
        app.wait_for("text:Frame Gamma").unwrap();
        app.press("role:button[NewsCycle]").unwrap();
        app.wait_for("text:Frame Alpha").unwrap();
    }

    #[component]
    fn AutoCycleItemsHarness() -> impl IntoElement {
        crate::init();
        view().size_full().child(
            live_tile()
                .title("Gallery")
                .size(TileSize::Medium)
                .mode(TileMode::Cycle)
                .auto_cycle(true)
                .cycle_items(vec!["Slide 1".into(), "Slide 2".into(), "Slide 3".into()]),
        )
    }

    #[test]
    fn auto_cycle_advances_through_cycle_items() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(360.0), px(400.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<AutoCycleItemsHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.pause_clock().unwrap();

        app.wait_for("text:Slide 1").unwrap();
        app.run_for(Duration::from_millis(4500)).unwrap();
        app.wait_for("text:Slide 2").unwrap();
        app.run_for(Duration::from_millis(4500)).unwrap();
        app.wait_for("text:Slide 3").unwrap();
        app.run_for(Duration::from_millis(4500)).unwrap();
        app.wait_for("text:Slide 1").unwrap();
    }
}
