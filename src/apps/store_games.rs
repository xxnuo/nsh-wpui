//! Built-in Windows Phone Store (`store`) and Xbox Games Hub (`games`) applications.

use std::{collections::HashMap, rc::Rc};

use nsh_core::prelude::*;

use crate::{
    foundation::{
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        motion::{press_tilt, transition_colors},
        shorthand::ControlSize,
        typography,
    },
    kernel::{
        AppCategory, AppKernel, AppManifest, LiveTileUpdate, NotificationItem, active_kernel,
        use_app_kernel,
    },
    theme::{Theme, WpAccent, scoped_theme},
    tokens,
    ui::{
        actions::{button_danger, button_ghost, button_primary, button_secondary},
        choices::rating,
        fields::input,
        shells::{StartTileItem, StartTileSize, panorama, panorama_section, pivot, pivot_item},
    },
};

fn resolve_store_target(
    tab: Option<&str>,
    manifests: &[AppManifest],
) -> (u32, Option<SharedString>) {
    let Some(raw) = tab.map(str::trim).filter(|s| !s.is_empty()) else {
        return (0, None);
    };
    match raw.to_ascii_lowercase().as_str() {
        "0" | "spotlight" => (0, None),
        "1" | "apps" => (1, None),
        "2" | "games" => (2, None),
        "3" | "installed" => (3, None),
        _ => {
            if let Some(m) = manifests.iter().find(|m| m.id.eq_ignore_ascii_case(raw)) {
                let sec = if m.category == AppCategory::Game {
                    2
                } else {
                    1
                };
                (sec, Some(m.id.clone()))
            } else {
                (0, None)
            }
        }
    }
}

/// Props for [`StoreApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StoreAppProps {
    /// Optional initial Panorama section (`"spotlight"`, `"apps"`, `"games"`, `"installed"`)
    /// or target app id (such as from `"Rate and review"`) to open directly in Store detail view.
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`StoreApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StoreAppEvent {
    /// Emitted when an app is installed from the Store.
    #[args(id)]
    AppInstalled(SharedString),
    /// Emitted when a removable app is uninstalled from the Store.
    #[args(id)]
    AppUninstalled(SharedString),
    /// Emitted when an installed app is launched from the Store.
    #[args(id)]
    AppLaunched(SharedString),
}

/// Windows Phone 8.1 Store (`id: "store"`) with Spotlight, Apps, Games,
/// Installed management, star [`Rating`](crate::Rating), search, Start pinning,
/// and live `AppKernel` install/uninstall/launch actions.
#[component]
pub fn StoreApp(props: StoreAppProps, cx: Scope<StoreAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let ver = kernel.use_version();
    let t = scoped_theme();

    let init_tab = props.initial_tab.get_untracked();
    let init_manifests = kernel.manifests();
    let (init_sec, init_selected) = resolve_store_target(init_tab.as_deref(), &init_manifests);

    let active_section = signal(init_sec);
    let search_query = signal(SharedString::default());
    let selected_id = signal(init_selected);
    let last_initial_tab = signal(init_tab);
    let user_ratings = signal(HashMap::<SharedString, f64>::new());

    let k_mf = kernel.clone();
    let manifests = computed(move || {
        let _ = ver.get();
        k_mf.manifests()
    });

    let k_sync = kernel.clone();
    effect(move || {
        let next_tab = props.initial_tab.get();
        if last_initial_tab.get_untracked() != next_tab {
            last_initial_tab.set(next_tab.clone());
            let (sec, sel) = resolve_store_target(next_tab.as_deref(), &k_sync.manifests());
            active_section.set(sec);
            selected_id.set(sel);
        }
    });

    let selected_app = computed(move || {
        let id = selected_id.get()?;
        manifests.get().into_iter().find(|m| m.id == id)
    });

    let k_list = kernel.clone();
    let render_app_card = move |m: AppManifest| {
        let id_sel = m.id.clone();
        let installed = k_list.lifecycle().is_installed(&m.id);
        let tile_bg = move || match m.accent {
            Some(a) => {
                let c = Theme::dark(a).accent;
                AdaptiveColor::new(c, c)
            }
            None => t.accent(),
        };
        let tile_fg = move || match m.accent {
            Some(a) => {
                let c = Theme::dark(a).on_accent;
                AdaptiveColor::new(c, c)
            }
            None => t.on_accent(),
        };
        let rating_val = user_ratings
            .get()
            .get(&m.id)
            .copied()
            .unwrap_or(m.rating as f64);

        transition_colors(
            view()
                .role(AccessibilityRole::Button)
                .label(m.name.clone())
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
                    selected_id.set(Some(id_sel.clone()));
                }),
        )
        .child(
            view()
                .size(px(52.0))
                .flex_shrink_0()
                .bg(tile_bg)
                .items_center()
                .justify_center()
                .child(icon(m.icon).size(px(26.0)).text_color(tile_fg)),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_col()
                .gap(px(2.0))
                .child(
                    typography::subtitle(text(m.name.clone()))
                        .text_color(move || t.foreground())
                        .number_of_lines(1),
                )
                .child(
                    typography::caption(text(format!(
                        "{} · {} · {:.1}★",
                        m.publisher, m.size_label, rating_val
                    )))
                    .tabular_nums()
                    .text_color(move || t.subtle())
                    .number_of_lines(1),
                )
                .child(
                    typography::caption(text(if installed { "installed" } else { "free" }))
                        .text_color(move || if installed { t.accent() } else { t.success() }),
                ),
        )
    };

    let k_filt = kernel.clone();
    let render_filtered = move |predicate: fn(&AppManifest, &AppKernel) -> bool| {
        let k = k_filt.clone();
        let rc = render_app_card.clone();
        dynamic(move || {
            let _ = ver.get();
            let q = search_query.get();
            let list: Vec<AppManifest> = manifests
                .get()
                .into_iter()
                .filter(|m| m.matches_query(&q) && predicate(m, &k))
                .collect();
            if list.is_empty() {
                return typography::body(text("no matching store items"))
                    .text_color(move || t.subtle())
                    .into_element();
            }
            view()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_2))
                .children(
                    list.into_iter()
                        .map(|m| rc(m).into_element())
                        .collect::<Vec<_>>(),
                )
                .into_element()
        })
    };

    let spotlight_section = panorama_section().header("spotlight").child(
        view()
            .w_full()
            .flex_col()
            .gap(px(tokens::SPACE_3))
            .child(
                input()
                    .accessibility_label("Search Store")
                    .placeholder("Search apps and games...")
                    .value(move || Some(search_query.get()))
                    .on_change(move |v: &SharedString| search_query.set(v.clone())),
            )
            .child(
                view()
                    .w_full()
                    .p(px(tokens::SPACE_4))
                    .bg(move || t.accent())
                    .text_color(move || t.on_accent())
                    .flex_col()
                    .gap(px(tokens::SPACE_1))
                    .child(
                        typography::kicker(text("FEATURED PICK")).text_color(move || t.on_accent()),
                    )
                    .child(
                        typography::title(text("Xbox Games & Weather"))
                            .text_color(move || t.on_accent()),
                    )
                    .child(
                        typography::caption(text(
                            "Install, rate, launch, or uninstall apps directly in AppKernel.",
                        ))
                        .text_color(move || t.on_accent()),
                    ),
            )
            .child(render_filtered(|m, _| {
                matches!(
                    m.id.as_ref(),
                    "weather" | "games" | "office" | "calculator" | "camera" | "radio"
                )
            })),
    );

    let apps_section = panorama_section()
        .header("apps")
        .child(render_filtered(|m, _| m.category != AppCategory::Game));

    let games_section = panorama_section()
        .header("games")
        .child(render_filtered(|m, _| m.category == AppCategory::Game));

    let installed_section = panorama_section()
        .header("installed")
        .child(render_filtered(|m, k| k.lifecycle().is_installed(&m.id)));

    let k_detail = kernel.clone();

    view()
        .relative()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .child(
            panorama()
                .title("store")
                .active(move || Some(active_section.get()))
                .on_change(move |idx: &u32| active_section.set(*idx))
                .child(spotlight_section)
                .child(apps_section)
                .child(games_section)
                .child(installed_section),
        )
        // App detail modal overlay
        .child(dynamic(move || {
            let _ = ver.get();
            let Some(app) = selected_app.get() else {
                return None;
            };
            let installed = k_detail.lifecycle().is_installed(&app.id);
            let pinned = k_detail.tiles().is_pinned(&app.id);
            let cur_rating = user_ratings
                .get()
                .get(&app.id)
                .copied()
                .unwrap_or(app.rating as f64);

            let id_rate = app.id.clone();
            let id_inst = app.id.clone();
            let id_launch = app.id.clone();
            let id_uninst = app.id.clone();
            let app_pin = app.clone();
            let name_inst = app.name.clone();
            let name_uninst = app.name.clone();

            let k_inst = k_detail.clone();
            let k_launch = k_detail.clone();
            let k_uninst = k_detail.clone();
            let k_pin = k_detail.clone();

            let tile_bg = move || match app.accent {
                Some(a) => {
                    let c = Theme::dark(a).accent;
                    AdaptiveColor::new(c, c)
                }
                None => t.accent(),
            };
            let tile_fg = move || match app.accent {
                Some(a) => {
                    let c = Theme::dark(a).on_accent;
                    AdaptiveColor::new(c, c)
                }
                None => t.on_accent(),
            };

            Some(
                view()
                    .absolute()
                    .inset_0()
                    .z_index(20)
                    .bg(move || t.background())
                    .p(px(tokens::SPACE_6))
                    .flex_col()
                    .gap(px(tokens::SPACE_4))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                typography::kicker(text("WINDOWS PHONE STORE"))
                                    .text_color(move || t.accent()),
                            )
                            .child(button_ghost("close").on_press(move || selected_id.set(None))),
                    )
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(tokens::SPACE_4))
                            .child(
                                view()
                                    .size(px(72.0))
                                    .bg(tile_bg)
                                    .items_center()
                                    .justify_center()
                                    .child(icon(app.icon).size(px(36.0)).text_color(tile_fg)),
                            )
                            .child(
                                view()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .flex_col()
                                    .child(
                                        typography::header(text(app.name.clone()))
                                            .text_color(move || t.foreground())
                                            .number_of_lines(1),
                                    )
                                    .child(
                                        typography::caption(text(format!(
                                            "{} · v{} · {}",
                                            app.publisher, app.version, app.size_label
                                        )))
                                        .tabular_nums()
                                        .text_color(move || t.subtle()),
                                    ),
                            ),
                    )
                    .child(
                        typography::body(text(app.description.clone()))
                            .text_color(move || t.foreground()),
                    )
                    .child(
                        view()
                            .flex_col()
                            .gap(px(tokens::SPACE_1))
                            .child(
                                typography::kicker(text("RATE & REVIEW"))
                                    .text_color(move || t.subtle()),
                            )
                            .child(
                                rating()
                                    .accessibility_label(format!("Rate {}", app.name))
                                    .size(ControlSize::Medium)
                                    .show_value(true)
                                    .value(move || Some(cur_rating))
                                    .on_change(move |val: &f64| {
                                        let v = *val;
                                        user_ratings.update(|map| {
                                            map.insert(id_rate.clone(), v);
                                        });
                                        play_sound(WpSound::Tap);
                                    }),
                            ),
                    )
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(tokens::SPACE_2))
                            .child(if installed {
                                button_primary("launch")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        let _ = k_launch.launch(&id_launch, None);
                                        cx.emit(StoreAppEvent::AppLaunched(id_launch.clone()));
                                    })
                                    .into_element()
                            } else {
                                button_primary("install")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        trigger_haptic(WpHaptic::Success);
                                        if k_inst.install(&id_inst).is_ok() {
                                            let _ = k_inst.notify(
                                                NotificationItem::new(
                                                    "store",
                                                    format!("Installed {name_inst}"),
                                                    "Ready in your App List",
                                                )
                                                .icon(IconName::Download),
                                            );
                                            cx.emit(StoreAppEvent::AppInstalled(id_inst.clone()));
                                        }
                                    })
                                    .into_element()
                            })
                            .child(when(
                                move || installed && app.removable,
                                move || {
                                    let id_u = id_uninst.clone();
                                    let name_u = name_uninst.clone();
                                    let k_u = k_uninst.clone();
                                    button_danger("uninstall").on_press(move || {
                                        play_sound(WpSound::Tap);
                                        if k_u.uninstall(&id_u).is_ok() {
                                            let _ = k_u.notify(
                                                NotificationItem::new(
                                                    "store",
                                                    format!("Uninstalled {name_u}"),
                                                    "Removed from phone storage",
                                                )
                                                .icon(IconName::Trash),
                                            );
                                            cx.emit(StoreAppEvent::AppUninstalled(id_u.clone()));
                                        }
                                    })
                                },
                            ))
                            .child(when(
                                move || installed,
                                move || {
                                    let app_p = app_pin.clone();
                                    let k_p = k_pin.clone();
                                    button_secondary(if pinned {
                                        "unpin from start"
                                    } else {
                                        "pin to start"
                                    })
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        if pinned {
                                            k_p.tiles().unpin(&app_p.id);
                                        } else {
                                            let mut tile = StartTileItem::new(
                                                app_p.id.clone(),
                                                app_p.name.clone(),
                                            )
                                            .size(
                                                app_p
                                                    .default_tile_size
                                                    .unwrap_or(StartTileSize::Medium),
                                            )
                                            .icon(app_p.icon);
                                            if let Some(a) = app_p.accent {
                                                tile = tile.accent(a);
                                            }
                                            k_p.tiles().pin(tile);
                                        }
                                    })
                                },
                            )),
                    )
                    .into_element(),
            )
        }))
}

#[derive(Clone, Debug, PartialEq)]
struct XboxAchievement {
    id: &'static str,
    title: &'static str,
    description: &'static str,
    points: u32,
}

const XBOX_ACHIEVEMENTS: &[XboxAchievement] = &[
    XboxAchievement {
        id: "metro_welcome",
        title: "Metro Explorer",
        description: "Open Xbox Games Hub on Windows Phone 8.1",
        points: 25,
    },
    XboxAchievement {
        id: "puzzle_master",
        title: "15-Puzzle Master",
        description: "Solve the Metro 15-Puzzle mini-game",
        points: 50,
    },
    XboxAchievement {
        id: "tile_collector",
        title: "Live Tile Fanatic",
        description: "Pin 10 or more Live Tiles to your Start Screen",
        points: 30,
    },
    XboxAchievement {
        id: "first_win",
        title: "Speed Slider",
        description: "Complete at least 10 legal moves in 15-Puzzle",
        points: 15,
    },
];

fn solved_puzzle() -> [u8; 16] {
    [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0]
}

fn is_puzzle_solved(board: &[u8; 16]) -> bool {
    *board == solved_puzzle()
}

fn puzzle_can_slide(idx: usize, empty_idx: usize) -> bool {
    let r1 = idx / 4;
    let c1 = idx % 4;
    let r2 = empty_idx / 4;
    let c2 = empty_idx % 4;
    r1.abs_diff(r2) + c1.abs_diff(c2) == 1
}

fn shuffled_solvable_puzzle(seed: u64) -> [u8; 16] {
    let mut board = solved_puzzle();
    let mut empty = 15_usize;
    let mut state = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut prev_empty = empty;
    for _ in 0..48 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let r = empty / 4;
        let c = empty % 4;
        let mut neighbors = Vec::with_capacity(4);
        if r > 0 {
            neighbors.push(empty - 4);
        }
        if r < 3 {
            neighbors.push(empty + 4);
        }
        if c > 0 {
            neighbors.push(empty - 1);
        }
        if c < 3 {
            neighbors.push(empty + 1);
        }
        neighbors.retain(|&n| n != prev_empty);
        let pick = neighbors[(state as usize) % neighbors.len()];
        board.swap(empty, pick);
        prev_empty = empty;
        empty = pick;
    }
    if is_puzzle_solved(&board) {
        board.swap(15, 14);
    }
    board
}

fn normalize_games_tab(tab: Option<&str>) -> SharedString {
    match tab.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("collection") => "collection".into(),
        Some("achievements") => "achievements".into(),
        _ => "spotlight".into(),
    }
}

/// Props for [`GamesApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GamesAppProps {
    /// Optional initial Pivot tab (`"spotlight"`, `"collection"`, `"achievements"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`GamesApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GamesAppEvent {
    /// Emitted when an Xbox achievement is unlocked.
    #[args(id)]
    AchievementUnlocked(SharedString),
    /// Emitted when the playable Metro 15-Puzzle mini-game is solved.
    #[args(moves)]
    PuzzleSolved(u32),
}

/// Xbox Games Hub (`id: "games"`) featuring Gamerscore banner, achievements,
/// installed games list, and a playable interactive Metro 15-Puzzle mini-game.
#[component]
pub fn GamesApp(props: GamesAppProps, cx: Scope<GamesAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let ver = kernel.use_version();
    let t = scoped_theme();

    let active_tab = signal(normalize_games_tab(
        props.initial_tab.get_untracked().as_deref(),
    ));

    // Playable 15-Puzzle state (starts 2 moves from solved or shuffled for fun)
    let board = signal(shuffled_solvable_puzzle(42));
    let moves = signal(0_u32);
    let shuffle_seed = signal(43_u64);
    let solved_banner = signal(false);
    let unlocked = signal(vec!["metro_welcome"]);

    let xbox_green_bg = move || {
        let c = Theme::dark(WpAccent::Green).accent;
        AdaptiveColor::new(c, c)
    };
    let xbox_green_fg = move || {
        let c = Theme::dark(WpAccent::Green).on_accent;
        AdaptiveColor::new(c, c)
    };

    let gamerscore = computed(move || {
        let u = unlocked.get();
        let bonus: u32 = XBOX_ACHIEVEMENTS
            .iter()
            .filter(|a| u.contains(&a.id))
            .map(|a| a.points)
            .sum();
        1425 + bonus
    });

    let k_slide = kernel.clone();
    let slide_tile: Rc<dyn Fn(usize)> = Rc::new(move |idx: usize| {
        let mut cur = board.get_untracked();
        let empty = cur.iter().position(|&v| v == 0).unwrap_or(15);
        if !puzzle_can_slide(idx, empty) {
            return;
        }
        cur.swap(idx, empty);
        let next_moves = moves.get_untracked() + 1;
        board.set(cur);
        moves.set(next_moves);
        play_sound(WpSound::Tap);

        if next_moves >= 10 && !unlocked.with_untracked(|u| u.contains(&"first_win")) {
            unlocked.update(|u| u.push("first_win"));
            cx.emit(GamesAppEvent::AchievementUnlocked("first_win".into()));
        }

        if is_puzzle_solved(&cur) {
            solved_banner.set(true);
            trigger_haptic(WpHaptic::Success);
            play_sound(WpSound::Notify);
            if !unlocked.with_untracked(|u| u.contains(&"puzzle_master")) {
                unlocked.update(|u| u.push("puzzle_master"));
                cx.emit(GamesAppEvent::AchievementUnlocked("puzzle_master".into()));
            }
            k_slide.push_tile_update(
                "games",
                LiveTileUpdate::new()
                    .subtitle(format!("15-Puzzle solved in {next_moves} moves"))
                    .back(
                        "Xbox Live",
                        format!("Gamerscore: {} G", gamerscore.get_untracked()),
                    ),
            );
            let _ = k_slide.notify(
                NotificationItem::new(
                    "games",
                    "Achievement unlocked!",
                    format!("15-Puzzle Master (+50 G) in {next_moves} moves"),
                )
                .icon(IconName::Trophy),
            );
            cx.emit(GamesAppEvent::PuzzleSolved(next_moves));
        }
    });

    let spotlight_panel = pivot_item().header("spotlight").value("spotlight").child(
        scroll().flex_1().min_h(px(0.0)).scrollbar(false).child(
            view()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_3))
                .pb(px(tokens::SPACE_6))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            view()
                                .flex_col()
                                .child(
                                    typography::subtitle(text("metro 15-puzzle"))
                                        .text_color(move || t.foreground()),
                                )
                                .child(
                                    typography::caption(text(move || {
                                        format!("moves: {}", moves.get())
                                    }))
                                    .tabular_nums()
                                    .text_color(move || t.accent()),
                                ),
                        )
                        .child(
                            view()
                                .flex_row()
                                .gap(px(tokens::SPACE_2))
                                .child(button_secondary("shuffle").on_press(move || {
                                    let s = shuffle_seed.get_untracked();
                                    shuffle_seed.set(s + 1);
                                    board.set(shuffled_solvable_puzzle(s));
                                    moves.set(0);
                                    solved_banner.set(false);
                                }))
                                .child(button_ghost("solve").on_press(move || {
                                    let mut almost = solved_puzzle();
                                    almost.swap(15, 14);
                                    board.set(almost);
                                    solved_banner.set(false);
                                })),
                        ),
                )
                .child(when(
                    move || solved_banner.get(),
                    move || {
                        view()
                            .w_full()
                            .p(px(tokens::SPACE_3))
                            .bg(xbox_green_bg)
                            .child(
                                typography::subtitle(text(move || {
                                    format!("Puzzle Solved in {} moves! +50 G", moves.get())
                                }))
                                .tabular_nums()
                                .text_color(xbox_green_fg),
                            )
                    },
                ))
                // 4x4 Metro 15-Puzzle board
                .child({
                    let slide_dyn = slide_tile.clone();
                    dynamic(move || {
                        let b = board.get();
                        let empty = b.iter().position(|&v| v == 0).unwrap_or(15);
                        view()
                            .w(px(272.0))
                            .p(px(tokens::SPACE_2))
                            .bg(move || t.surface())
                            .border_2()
                            .border_color(move || t.border())
                            .flex_col()
                            .gap(px(tokens::SPACE_1))
                            .children((0..4).map({
                                let slide_row = slide_dyn.clone();
                                move |row| {
                                    view()
                                        .flex_row()
                                        .gap(px(tokens::SPACE_1))
                                        .children((0..4).map({
                                            let slide_col = slide_row.clone();
                                            move |col| {
                                                let idx = row * 4 + col;
                                                let val = b[idx];
                                                let movable =
                                                    val != 0 && puzzle_can_slide(idx, empty);
                                                if val == 0 {
                                                    view()
                                                        .size(px(60.0))
                                                        .bg(move || t.inset())
                                                        .border_1()
                                                        .border_color(move || t.border())
                                                        .into_element()
                                                } else {
                                                    let in_place = val as usize == idx + 1;
                                                    let slide_press = slide_col.clone();
                                                    transition_colors(
                                                        view()
                                                            .role(AccessibilityRole::Button)
                                                            .label(format!("Tile {val}"))
                                                            .cursor(if movable {
                                                                Cursor::Pointer
                                                            } else {
                                                                Cursor::Default
                                                            })
                                                            .size(px(60.0))
                                                            .bg(move || {
                                                                if in_place {
                                                                    xbox_green_bg()
                                                                } else if movable {
                                                                    t.accent()
                                                                } else {
                                                                    t.chrome()
                                                                }
                                                            })
                                                            .border_1()
                                                            .border_color(move || t.border())
                                                            .items_center()
                                                            .justify_center()
                                                            .on_press(move || slide_press(idx)),
                                                    )
                                                    .child(
                                                        typography::title(text(format!("{val}")))
                                                            .tabular_nums()
                                                            .text_color(move || {
                                                                if in_place {
                                                                    xbox_green_fg()
                                                                } else if movable {
                                                                    t.on_accent()
                                                                } else {
                                                                    t.foreground()
                                                                }
                                                            }),
                                                    )
                                                    .into_element()
                                                }
                                            }
                                        }))
                                        .into_element()
                                }
                            }))
                            .into_element()
                    })
                }),
        ),
    );

    let k_coll = kernel.clone();
    let collection_panel = pivot_item().header("collection").value("collection").child(
        scroll().flex_1().min_h(px(0.0)).scrollbar(false).child(
            view()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_3))
                .pb(px(tokens::SPACE_6))
                .child(dynamic(move || {
                    let _ = ver.get();
                    let games: Vec<AppManifest> = k_coll
                        .lifecycle()
                        .installed()
                        .into_iter()
                        .filter(|m| m.category == AppCategory::Game)
                        .collect();
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .children(games.into_iter().map(move |g| {
                            view()
                                .w_full()
                                .p(px(tokens::SPACE_3))
                                .bg(move || t.surface())
                                .border_1()
                                .border_color(move || t.border())
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_3))
                                .child(
                                    view()
                                        .size(px(44.0))
                                        .bg(xbox_green_bg)
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            icon(g.icon).size(px(22.0)).text_color(xbox_green_fg),
                                        ),
                                )
                                .child(
                                    view()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .flex_col()
                                        .child(
                                            typography::subtitle(text(g.name))
                                                .text_color(move || t.foreground()),
                                        )
                                        .child(
                                            typography::caption(text(g.description))
                                                .text_color(move || t.subtle())
                                                .number_of_lines(2),
                                        ),
                                )
                        }))
                        .into_element()
                }))
                .child(button_primary("get more games in store").on_press(move || {
                    let _ = kernel.launch("store", Some("games".into()));
                })),
        ),
    );

    let achievements_panel = pivot_item()
        .header("achievements")
        .value("achievements")
        .child(
            scroll().flex_1().min_h(px(0.0)).scrollbar(false).child(
                view()
                    .w_full()
                    .flex_col()
                    .gap(px(tokens::SPACE_2))
                    .pb(px(tokens::SPACE_6))
                    .child(dynamic(move || {
                        let u = unlocked.get();
                        view()
                            .w_full()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .children(XBOX_ACHIEVEMENTS.iter().map(move |ach| {
                                let is_unlocked = u.contains(&ach.id);
                                view()
                                    .w_full()
                                    .p(px(tokens::SPACE_3))
                                    .bg(move || t.surface())
                                    .border(px(tokens::BORDER))
                                    .border_color(move || {
                                        if is_unlocked {
                                            xbox_green_bg()
                                        } else {
                                            t.border()
                                        }
                                    })
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(tokens::SPACE_3))
                                    .child(
                                        view()
                                            .size(px(40.0))
                                            .bg(move || {
                                                if is_unlocked {
                                                    xbox_green_bg()
                                                } else {
                                                    t.inset()
                                                }
                                            })
                                            .items_center()
                                            .justify_center()
                                            .child(
                                                icon(if is_unlocked {
                                                    IconName::Trophy
                                                } else {
                                                    IconName::Lock
                                                })
                                                .size(px(18.0))
                                                .text_color(move || {
                                                    if is_unlocked {
                                                        xbox_green_fg()
                                                    } else {
                                                        t.dim()
                                                    }
                                                }),
                                            ),
                                    )
                                    .child(
                                        view()
                                            .flex_1()
                                            .min_w(px(0.0))
                                            .flex_col()
                                            .child(
                                                typography::subtitle(text(ach.title))
                                                    .text_color(move || t.foreground()),
                                            )
                                            .child(
                                                typography::caption(text(ach.description))
                                                    .text_color(move || t.subtle()),
                                            ),
                                    )
                                    .child(
                                        typography::title(text(format!("{} G", ach.points)))
                                            .tabular_nums()
                                            .text_color(move || {
                                                if is_unlocked {
                                                    xbox_green_bg()
                                                } else {
                                                    t.dim()
                                                }
                                            }),
                                    )
                            }))
                            .into_element()
                    })),
            ),
        );

    let k_owner = use_app_kernel().unwrap_or_else(active_kernel);

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        // Xbox Live Gamerscore Banner
        .child(
            view()
                .w_full()
                .px(px(tokens::SPACE_6))
                .py(px(tokens::SPACE_3))
                .bg(xbox_green_bg)
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            icon(IconName::Xbox)
                                .size(px(28.0))
                                .text_color(xbox_green_fg),
                        )
                        .child(
                            view()
                                .flex_col()
                                .child(
                                    typography::kicker(text("XBOX LIVE")).text_color(xbox_green_fg),
                                )
                                .child(
                                    typography::subtitle(text(move || {
                                        let _ = ver.get();
                                        k_owner.settings().with_data(|d| d.owner_name.clone())
                                    }))
                                    .text_color(xbox_green_fg),
                                ),
                        ),
                )
                .child(
                    typography::title(text(move || format!("{} G", gamerscore.get())))
                        .tabular_nums()
                        .text_color(xbox_green_fg),
                ),
        )
        .child(
            pivot()
                .active(move || Some(active_tab.get()))
                .on_change(move |v: &SharedString| active_tab.set(v.clone()))
                .child(spotlight_panel)
                .child(collection_panel)
                .child(achievements_panel),
        )
}

/// Registers [`StoreApp`] and [`GamesApp`] in `registry`.
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<StoreApp>().register::<GamesApp>();
}
