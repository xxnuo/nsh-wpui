//! Built-in Windows Phone 8.1 utility and productivity apps:
//! - [`FilesApp`] (`id: "files"`)
//! - [`StorageSenseApp`] (`id: "storage"`)
//! - [`BatterySaverApp`] (`id: "battery"`)
//! - [`CalculatorApp`] (`id: "calculator"`)
//! - [`WeatherApp`] (`id: "weather"`)
//! - [`MapsApp`] (`id: "maps"`)
//! - [`BrowserApp`] (`id: "ie"`)
//! - [`OfficeApp`] (`id: "office"`)

use nsh_core::{element::web_view_html, prelude::*};

use crate::{
    foundation::{
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        motion::{press_tilt, transition_colors},
        typography,
    },
    kernel::{
        AppKernel, LiveTileUpdate, NotificationItem, VfsEntry, VfsKind, active_kernel,
        use_app_kernel, vfs::dirname_path,
    },
    theme::{Theme, WpAccent, scoped_theme},
    tokens,
    ui::{
        actions::{button_danger, button_ghost, button_primary, button_secondary},
        choices::switch,
        contract_pickers::{
            OpenWithApp, PickerFileEntry, SharePayload, file_open_picker, file_save_picker,
            open_with_picker, share_picker,
        },
        feedback::progress,
        fields::{input, textarea},
        media::{InkStroke, ink_presenter},
        shells::{app_bar_button, application_bar, page_header, pivot, pivot_item},
        wp_controls::{MapCoord, MapLayer, MapPushpin, MapRoute, wp_map},
    },
};

#[cfg(feature = "chart")]
use crate::ui::charts::{ChartCurve, ChartPoint, bar_chart, line_chart};

fn vfs_to_picker_entries(kernel: &AppKernel) -> Vec<PickerFileEntry> {
    kernel
        .vfs()
        .walk("/")
        .into_iter()
        .map(|e| {
            let mut p = PickerFileEntry::default();
            p.path = e.path;
            p.name = e.name;
            p.is_dir = e.kind == VfsKind::Dir;
            p.mime = Some(e.mime);
            p.size_label = if e.kind == VfsKind::Dir {
                None
            } else {
                Some(format_bytes(e.size).into())
            };
            p
        })
        .collect()
}

fn format_bytes(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", (bytes as f64) / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.1} KB", (bytes as f64) / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

// ============================================================================
// 1. FilesApp ("files")
// ============================================================================

/// Props for [`FilesApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilesAppProps {
    /// Optional initial directory path (e.g. `"/Documents"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`FilesApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilesAppEvent {
    /// Emitted when a file is opened via `OpenWithPicker`.
    OpenFile {
        /// File path in VFS.
        path: SharedString,
        /// Target app identifier.
        app_id: SharedString,
    },
}

/// Full `Vfs` directory browser (`id: "files"`) with folder creation, rename,
/// delete, `OpenWithPicker`, `SharePicker`, and `FileSavePicker` integration.
#[component]
pub fn FilesApp(props: FilesAppProps, cx: Scope<FilesAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let ver = kernel.use_version();
    let t = scoped_theme();

    let start_dir = props
        .initial_tab
        .get_untracked()
        .filter(|p| p.starts_with('/') && kernel.vfs().exists(p))
        .unwrap_or_else(|| "/".into());

    let cwd = signal(start_dir);
    let selected_path = signal(None::<SharedString>);
    let new_folder_name = signal(SharedString::default());
    let rename_draft = signal(SharedString::default());
    let show_new_folder = signal(false);
    let show_rename = signal(false);
    let open_with_open = signal(false);
    let share_open = signal(false);
    let save_as_open = signal(false);

    kernel.use_back_handler(move || {
        if save_as_open.get_untracked() {
            save_as_open.set(false);
            true
        } else if share_open.get_untracked() {
            share_open.set(false);
            true
        } else if open_with_open.get_untracked() {
            open_with_open.set(false);
            true
        } else if show_rename.get_untracked() {
            show_rename.set(false);
            true
        } else if show_new_folder.get_untracked() {
            show_new_folder.set(false);
            true
        } else if selected_path.get_untracked().is_some() {
            selected_path.set(None);
            true
        } else if cwd.get_untracked().as_ref() != "/" {
            let parent = dirname_path(&cwd.get_untracked());
            cwd.set(parent);
            true
        } else {
            false
        }
    });

    let k_list = kernel.clone();
    let entries = computed(move || {
        let _ = ver.get();
        k_list.vfs().list(&cwd.get())
    });

    let k_sel = kernel.clone();
    let selected_entry = computed(move || {
        let _ = ver.get();
        let p = selected_path.get()?;
        k_sel.vfs().stat(&p)
    });

    let k_mk = kernel.clone();
    let k_ren = kernel.clone();
    let k_del = kernel.clone();
    let k_ow = kernel.clone();
    let k_sh = kernel.clone();
    let k_sa = kernel.clone();

    view()
        .relative()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(page_header().app_title("FILES").title("phone storage"))
        .child(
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
                        .py(px(tokens::SPACE_1))
                        .child(
                            typography::caption(text(move || cwd.get()))
                                .text_color(move || t.accent())
                                .number_of_lines(1),
                        ),
                )
                .child(when(
                    move || cwd.get().as_ref() != "/",
                    move || {
                        button_secondary("up").on_press(move || {
                            let parent = dirname_path(&cwd.get_untracked());
                            cwd.set(parent);
                            selected_path.set(None);
                        })
                    },
                ))
                .child(button_primary("new folder").on_press(move || {
                    show_new_folder.update(|v| *v = !*v);
                })),
        )
        .child(when(
            move || show_new_folder.get(),
            move || {
                let k_mk = k_mk.clone();
                view()
                    .w_full()
                    .px(px(tokens::SPACE_6))
                    .pb(px(tokens::SPACE_2))
                    .flex_row()
                    .items_center()
                    .gap(px(tokens::SPACE_2))
                    .child(
                        view().flex_1().min_w(px(0.0)).child(
                            input()
                                .accessibility_label("Folder name")
                                .placeholder("New folder name...")
                                .value(move || Some(new_folder_name.get()))
                                .on_change(move |v: &SharedString| new_folder_name.set(v.clone())),
                        ),
                    )
                    .child(button_primary("create").on_press(move || {
                        let name = new_folder_name.get_untracked();
                        let trimmed = name.trim();
                        if !trimmed.is_empty() {
                            let cur = cwd.get_untracked();
                            let dest = if cur.as_ref() == "/" {
                                format!("/{trimmed}")
                            } else {
                                format!("{cur}/{trimmed}")
                            };
                            let _ = k_mk.vfs().mkdir(&dest);
                            new_folder_name.set(SharedString::default());
                            show_new_folder.set(false);
                            play_sound(WpSound::Tap);
                        }
                    }))
            },
        ))
        .child(
            crate::foundation::drag_scroll::wp_scroll()
                .flex_1()
                .min_h(px(0.0))
                .scrollbar(false)
                .px(px(tokens::SPACE_6))
                .child(dynamic(move || {
                    let list = entries.get();
                    let cur_sel = selected_path.get();
                    if list.is_empty() {
                        return typography::body(text("this folder is empty"))
                            .text_color(move || t.subtle())
                            .into_element();
                    }
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_1))
                        .pb(px(tokens::SPACE_4))
                        .children(list.into_iter().map(move |item| {
                            let is_dir = item.kind == VfsKind::Dir;
                            let is_sel = cur_sel.as_ref() == Some(&item.path);
                            let p_tap = item.path.clone();
                            let name_ren = item.name.clone();
                            transition_colors(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label(item.name.clone())
                                    .cursor_pointer()
                                    .w_full()
                                    .py(px(tokens::SPACE_2))
                                    .pl(px(tokens::SPACE_3))
                                    .border_l(px(tokens::ACCENT_BAR))
                                    .border_color(move || {
                                        if is_sel {
                                            t.accent()
                                        } else {
                                            AdaptiveColor::TRANSPARENT
                                        }
                                    })
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(tokens::SPACE_2))
                                    .hover(|s| s.bg(move || t.foreground().opacity(0.05)))
                                    .active(|s| press_tilt(s, || false))
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        if is_dir {
                                            cwd.set(p_tap.clone());
                                            selected_path.set(None);
                                            show_rename.set(false);
                                        } else {
                                            selected_path.set(Some(p_tap.clone()));
                                            rename_draft.set(name_ren.clone());
                                            show_rename.set(false);
                                        }
                                    }),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_3))
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .child(
                                        icon(if is_dir {
                                            IconName::Folder
                                        } else {
                                            IconName::File
                                        })
                                        .size(px(20.0))
                                        .text_color(
                                            move || {
                                                if is_dir { t.accent() } else { t.foreground() }
                                            },
                                        ),
                                    )
                                    .child(
                                        view()
                                            .flex_1()
                                            .min_w(px(0.0))
                                            .flex_col()
                                            .child(
                                                typography::body(text(item.name))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .number_of_lines(1)
                                                    .text_color(move || t.foreground()),
                                            )
                                            .child(
                                                typography::caption(text(if is_dir {
                                                    "folder".to_string()
                                                } else {
                                                    format!(
                                                        "{} · {}",
                                                        item.mime,
                                                        format_bytes(item.size)
                                                    )
                                                }))
                                                .tabular_nums()
                                                .number_of_lines(1)
                                                .text_color(move || t.subtle()),
                                            ),
                                    ),
                            )
                        }))
                        .into_element()
                })),
        )
        // Selected file inspector & actions
        .child(dynamic(move || {
            let Some(entry) = selected_entry.get() else {
                return None;
            };
            let k_ren = k_ren.clone();
            let k_del = k_del.clone();
            let p_ren = entry.path.clone();
            let p_del = entry.path.clone();
            let preview = k_ren
                .vfs()
                .read_text(&entry.path)
                .unwrap_or_else(|_| SharedString::from(""));

            Some(
                view()
                    .w_full()
                    .px(px(tokens::SPACE_6))
                    .py(px(tokens::SPACE_3))
                    .bg(move || t.chrome())
                    .border_t(px(tokens::BORDER))
                    .border_color(move || t.accent())
                    .flex_col()
                    .gap(px(tokens::SPACE_2))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                typography::subtitle(text(entry.name.clone()))
                                    .number_of_lines(1)
                                    .text_color(move || t.foreground()),
                            )
                            .child(button_ghost("close").on_press(move || selected_path.set(None))),
                    )
                    .child(
                        typography::caption(text(preview))
                            .number_of_lines(2)
                            .text_color(move || t.subtle()),
                    )
                    .child(when(
                        move || show_rename.get(),
                        move || {
                            let k_ren = k_ren.clone();
                            let p_ren = p_ren.clone();
                            view()
                                .flex_row()
                                .gap(px(tokens::SPACE_2))
                                .child(
                                    view().flex_1().min_w(px(0.0)).child(
                                        input()
                                            .accessibility_label("Rename file")
                                            .value(move || Some(rename_draft.get()))
                                            .on_change(move |v: &SharedString| {
                                                rename_draft.set(v.clone())
                                            }),
                                    ),
                                )
                                .child(button_primary("apply").on_press(move || {
                                    let next_name = rename_draft.get_untracked();
                                    if let Ok(updated) = k_ren.vfs().rename(&p_ren, &next_name) {
                                        selected_path.set(Some(updated.path));
                                        show_rename.set(false);
                                    }
                                }))
                        },
                    ))
                    .child(
                        view()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(tokens::SPACE_2))
                            .child(button_primary("open with").on_press(move || {
                                open_with_open.set(true);
                            }))
                            .child(button_secondary("share").on_press(move || {
                                share_open.set(true);
                            }))
                            .child(button_secondary("save as").on_press(move || {
                                save_as_open.set(true);
                            }))
                            .child(button_ghost("rename").on_press(move || {
                                show_rename.update(|v| *v = !*v);
                            }))
                            .child(button_danger("delete").on_press(move || {
                                if k_del.vfs().remove(&p_del).is_ok() {
                                    selected_path.set(None);
                                    play_sound(WpSound::Tap);
                                }
                            })),
                    )
                    .into_element(),
            )
        }))
        .child({
            let k_ow_apps = k_ow.clone();
            let k_ow_launch = k_ow.clone();
            open_with_picker()
                .open(move || Some(open_with_open.get()))
                .file_path(move || {
                    selected_entry
                        .get()
                        .map(|e| e.path)
                        .unwrap_or_else(|| "/Documents/Welcome.wdoc".into())
                })
                .mime(move || selected_entry.get().map(|e| e.mime))
                .apps(move || {
                    let target = selected_entry
                        .get()
                        .map(|e| e.path)
                        .unwrap_or_else(|| ".wdoc".into());
                    k_ow_apps
                        .manifests()
                        .into_iter()
                        .filter(|m| m.handles_target(&target) || m.id.as_ref() == "ie")
                        .map(|m| {
                            let mut app = OpenWithApp::default();
                            app.id = m.id;
                            app.name = m.name;
                            app.description = Some(m.description);
                            app.icon = Some(m.icon);
                            app.accent = m.accent;
                            app
                        })
                        .collect::<Vec<_>>()
                })
                .on_open_change(move |o: &bool| open_with_open.set(*o))
                .on_select_app(move |app_id: &SharedString| {
                    open_with_open.set(false);
                    let path = selected_path.get_untracked().unwrap_or_default();
                    let _ = k_ow_launch.launch(app_id, Some(path.clone()));
                    cx.emit(FilesAppEvent::OpenFile {
                        path,
                        app_id: app_id.clone(),
                    });
                })
                .on_search_store(move || {
                    open_with_open.set(false);
                    let _ = k_ow.launch("store", None);
                })
                .on_cancel(move || open_with_open.set(false))
        })
        .child({
            let k_sh_pay = k_sh.clone();
            let k_sh_copy = k_sh.clone();
            let k_sh_save = k_sh.clone();
            share_picker()
                .open(move || Some(share_open.get()))
                .payload(move || {
                    let mut p = SharePayload::default();
                    if let Some(entry) = selected_entry.get() {
                        p.title = entry.name;
                        p.text = k_sh_pay.vfs().read_text(&entry.path).ok();
                        p.url = Some(entry.path);
                        p.mime = Some(entry.mime);
                    }
                    p
                })
                .on_open_change(move |o: &bool| share_open.set(*o))
                .on_share_app(move |app_id: &SharedString| {
                    share_open.set(false);
                    let _ = k_sh.launch(app_id, selected_path.get_untracked());
                })
                .on_copy_text(move || {
                    share_open.set(false);
                    let _ = k_sh_copy.notify(
                        NotificationItem::new("files", "Copied", "File path copied")
                            .icon(IconName::Copy),
                    );
                })
                .on_save_to_device(move || {
                    share_open.set(false);
                    if let Some(src) = selected_path.get_untracked() {
                        let base = src.rsplit('/').next().unwrap_or("copy.txt");
                        let dest = k_sh_save.vfs().unique_path(&format!("/Downloads/{base}"));
                        let _ = k_sh_save.vfs().copy_path(&src, &dest);
                    }
                })
                .on_cancel(move || share_open.set(false))
        })
        .child({
            let k_sa_entries = k_sa.clone();
            file_save_picker()
                .open(move || Some(save_as_open.get()))
                .default_name(move || {
                    selected_entry
                        .get()
                        .map(|e| e.name)
                        .or_else(|| Some("Copy.txt".into()))
                })
                .entries(move || {
                    let _ = ver.get();
                    vfs_to_picker_entries(&k_sa_entries)
                })
                .on_open_change(move |o: &bool| save_as_open.set(*o))
                .on_save(move |dest: &SharedString| {
                    save_as_open.set(false);
                    if let Some(src) = selected_path.get_untracked() {
                        let _ = k_sa.vfs().copy_path(&src, dest);
                        let _ = k_sa.notify(
                            NotificationItem::new("files", "File saved", dest.clone())
                                .icon(IconName::Save),
                        );
                    }
                })
                .on_cancel(move || save_as_open.set(false))
        })
}

// ============================================================================
// 2. StorageSenseApp ("storage")
// ============================================================================

/// Props for [`StorageSenseApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StorageSenseAppProps {
    /// Optional initial tab or focus section.
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`StorageSenseApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StorageSenseAppEvent {
    /// Emitted when temporary files are cleaned.
    #[args(bytes_freed)]
    TempCleaned(u64),
}

/// Windows Phone 8.1 Storage Sense (`id: "storage"`) inspecting live
/// `Vfs::usage_by_category()`, rendering category breakdown bars & `BarChart`,
/// and cleaning temporary files.
#[component]
pub fn StorageSenseApp(
    props: StorageSenseAppProps,
    cx: Scope<StorageSenseAppEvent>,
) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let ver = kernel.use_version();
    let t = scoped_theme();
    let _init = props.initial_tab.get_untracked();

    let temp_cache_bytes = signal(18_432_u64);
    let cleaned_banner = signal(None::<SharedString>);

    let k_usage = kernel.clone();
    let usage_snapshot = computed(move || {
        let _ = ver.get();
        k_usage.vfs().usage_by_category()
    });

    let k_clean = kernel.clone();
    let k_files = kernel.clone();

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(page_header().app_title("STORAGE SENSE").title("phone"))
        .child(
            crate::foundation::drag_scroll::wp_scroll()
                .flex_1()
                .min_h(px(0.0))
                .scrollbar(false)
                .px(px(tokens::SPACE_6))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_4))
                        .pb(px(tokens::SPACE_6))
                        .child(dynamic(move || {
                            let u = usage_snapshot.get();
                            let temp = temp_cache_bytes.get();
                            let total_used = u.total.saturating_add(temp);
                            let pct = ((total_used as f32) / 65_536.0 * 100.0).clamp(6.0, 96.0);
                            view()
                                .w_full()
                                .py(px(tokens::SPACE_2))
                                .flex_col()
                                .gap(px(tokens::SPACE_2))
                                .child(
                                    view()
                                        .flex_row()
                                        .items_baseline()
                                        .justify_between()
                                        .child(
                                            typography::title(text(format!(
                                                "{} used",
                                                format_bytes(total_used)
                                            )))
                                            .tabular_nums()
                                            .text_color(move || t.foreground()),
                                        )
                                        .child(
                                            typography::caption(text("32 GB internal"))
                                                .text_color(move || t.subtle()),
                                        ),
                                )
                                .child(
                                    view()
                                        .w_full()
                                        .h(px(18.0))
                                        .bg(move || t.inset())
                                        .child(
                                            view()
                                                .h_full()
                                                .w(relative(pct / 100.0))
                                                .bg(move || t.accent()),
                                        ),
                                )
                                .into_element()
                        }))
                        // Category breakdown bars
                        .child(dynamic(move || {
                            let u = usage_snapshot.get();
                            let temp = temp_cache_bytes.get();
                            let denom = u.total.saturating_add(temp).max(1) as f32;
                            let categories = [
                                ("Pictures", u.pictures),
                                ("Music", u.music),
                                ("Videos", u.videos),
                                ("Documents", u.documents),
                                ("Temporary", temp),
                                ("Other", u.other),
                            ];
                            view()
                                .w_full()
                                .flex_col()
                                .gap(px(tokens::SPACE_2))
                                .children(categories.into_iter().map(move |(label, bytes)| {
                                    let pct = ((bytes as f32) / denom * 100.0).clamp(0.0, 100.0);
                                    view()
                                        .w_full()
                                        .py(px(tokens::SPACE_1))
                                        .flex_col()
                                        .gap(px(tokens::SPACE_1))
                                        .child(
                                            view()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .child(
                                                    typography::body(text(label))
                                                        .text_color(move || t.foreground()),
                                                )
                                                .child(
                                                    typography::caption(text(format_bytes(bytes)))
                                                        .tabular_nums()
                                                        .text_color(move || t.accent()),
                                                ),
                                        )
                                        .child(progress(pct))
                                }))
                                .into_element()
                        }))
                        // BarChart (feature = "chart") with fallback
                        .child({
                            #[cfg(feature = "chart")]
                            {
                                view()
                                    .w_full()
                                    .py(px(tokens::SPACE_2))
                                    .flex_col()
                                    .gap(px(tokens::SPACE_2))
                                    .child(
                                        typography::kicker(text("CATEGORY BREAKDOWN (KB)"))
                                            .text_color(move || t.subtle()),
                                    )
                                    .child(bar_chart().height(170.0).unit(" KB").decimals(1).data(
                                        move || {
                                            let u = usage_snapshot.get();
                                            let temp = temp_cache_bytes.get();
                                            vec![
                                                ChartPoint::new("Pics", u.pictures as f64 / 1024.0),
                                                ChartPoint::new("Music", u.music as f64 / 1024.0),
                                                ChartPoint::new("Video", u.videos as f64 / 1024.0),
                                                ChartPoint::new(
                                                    "Docs",
                                                    u.documents as f64 / 1024.0,
                                                ),
                                                ChartPoint::new("Temp", temp as f64 / 1024.0),
                                            ]
                                        },
                                    ))
                                    .into_element()
                            }
                            #[cfg(not(feature = "chart"))]
                            {
                                typography::caption(text("chart visualization unavailable"))
                                    .text_color(move || t.subtle())
                                    .into_element()
                            }
                        })
                        .child(when(
                            move || cleaned_banner.get().is_some(),
                            move || {
                                typography::body(text(move || {
                                    cleaned_banner.get().unwrap_or_default()
                                }))
                                .text_color(move || t.success())
                            },
                        ))
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .gap(px(tokens::SPACE_2))
                                .child(button_primary("clean temporary files").on_press(
                                    move || {
                                        let mut freed = temp_cache_bytes.get_untracked();
                                        temp_cache_bytes.set(0);
                                        for entry in k_clean.vfs().walk("/") {
                                            if entry.name.ends_with(".tmp") {
                                                freed = freed.saturating_add(entry.size);
                                                let _ = k_clean.vfs().remove(&entry.path);
                                            }
                                        }
                                        let msg = format!(
                                            "Reclaimed {} of temporary data",
                                            format_bytes(freed)
                                        );
                                        cleaned_banner.set(Some(msg.clone().into()));
                                        let _ = k_clean.notify(
                                            NotificationItem::new("storage", "Storage Sense", msg)
                                                .icon(IconName::Clean),
                                        );
                                        play_sound(WpSound::Tap);
                                        trigger_haptic(WpHaptic::Success);
                                        cx.emit(StorageSenseAppEvent::TempCleaned(freed));
                                    },
                                ))
                                .child(button_secondary("browse files").on_press(move || {
                                    let _ = k_files.launch("files", None);
                                })),
                        ),
                ),
        )
}

// ============================================================================
// 3. BatterySaverApp ("battery")
// ============================================================================

/// Props for [`BatterySaverApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BatterySaverAppProps {
    /// Optional initial Pivot/view tab (`"overview"` or `"usage"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`BatterySaverApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BatterySaverAppEvent {
    /// Emitted when the system Battery Saver setting toggles.
    #[args(enabled)]
    BatterySaverChange(bool),
}

/// Windows Phone 8.1 Battery Saver (`id: "battery"`) with battery gauge,
/// estimated remaining hours, `SettingsStore` `battery_saver` toggle, and per-app usage.
#[component]
pub fn BatterySaverApp(
    props: BatterySaverAppProps,
    cx: Scope<BatterySaverAppEvent>,
) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let ver = kernel.use_version();
    let t = scoped_theme();
    let _init = props.initial_tab.get_untracked();

    let battery_pct = signal(88_u32);
    let bg_allowed = signal(vec![
        ("Outlook Mail", true, 14.0_f32),
        ("Maps", true, 22.0_f32),
        ("Internet Explorer", false, 19.0_f32),
        ("Music+Video", true, 16.0_f32),
        ("Photos", false, 9.0_f32),
        ("Lumia Camera", false, 20.0_f32),
    ]);

    let k_saver = kernel.clone();
    let is_saver = computed(move || {
        let _ = ver.get();
        k_saver.settings().with_data(|d| d.battery_saver)
    });

    let k_toggle = kernel.clone();

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(page_header().app_title("BATTERY SAVER").title("battery"))
        .child(
            crate::foundation::drag_scroll::wp_scroll()
                .flex_1()
                .min_h(px(0.0))
                .scrollbar(false)
                .px(px(tokens::SPACE_6))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_4))
                        .pb(px(tokens::SPACE_6))
                        .child(
                            view()
                                .w_full()
                                .py(px(tokens::SPACE_2))
                                .flex_col()
                                .gap(px(tokens::SPACE_3))
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            view()
                                                .flex_row()
                                                .items_center()
                                                .child(
                                                    view()
                                                        .w(px(120.0))
                                                        .h(px(56.0))
                                                        .p(px(4.0))
                                                        .border(px(3.0))
                                                        .border_color(move || t.contrast_bg())
                                                        .child(
                                                            view()
                                                                .h_full()
                                                                .w(move || {
                                                                    relative(
                                                                        battery_pct.get() as f32
                                                                            / 100.0,
                                                                    )
                                                                })
                                                                .bg(move || t.accent()),
                                                        ),
                                                )
                                                .child(
                                                    view()
                                                        .w(px(8.0))
                                                        .h(px(20.0))
                                                        .bg(move || t.contrast_bg()),
                                                ),
                                        )
                                        .child(
                                            typography::panorama_title(text(move || {
                                                format!("{}%", battery_pct.get())
                                            }))
                                            .tabular_nums()
                                            .text_color(move || t.foreground()),
                                        ),
                                )
                                .child(
                                    typography::body(text(move || {
                                        let hrs = if is_saver.get() { 19 } else { 14 };
                                        let mins = if is_saver.get() { 15 } else { 20 };
                                        format!("estimated time remaining: {hrs} hrs {mins} mins")
                                    }))
                                    .tabular_nums()
                                    .text_color(move || t.subtle()),
                                ),
                        )
                        .child(
                            switch()
                                .label("Battery Saver")
                                .checked(move || Some(is_saver.get()))
                                .on_change(move |next: &bool| {
                                    k_toggle.settings().update(|s| s.battery_saver = *next);
                                    play_sound(WpSound::Tap);
                                    cx.emit(BatterySaverAppEvent::BatterySaverChange(
                                        *next,
                                    ));
                                }),
                        )
                        .child(
                            typography::kicker(text("USAGE BY APP")).text_color(move || t.subtle()),
                        )
                        .child(dynamic(move || {
                            let rows = bg_allowed.get();
                            view()
                                .w_full()
                                .flex_col()
                                .gap(px(tokens::SPACE_2))
                                .children(rows.into_iter().enumerate().map(
                                    move |(idx, (name, allowed, pct))| {
                                        view()
                                            .w_full()
                                            .py(px(tokens::SPACE_1))
                                            .flex_col()
                                            .gap(px(tokens::SPACE_1))
                                            .child(
                                                view()
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(
                                                        typography::body(text(name))
                                                            .text_color(move || t.foreground()),
                                                    )
                                                    .child(
                                                        typography::caption(text(format!(
                                                            "{pct:.0}%"
                                                        )))
                                                        .tabular_nums()
                                                        .text_color(move || t.accent()),
                                                    ),
                                            )
                                            .child(progress(pct))
                                            .child(
                                                switch()
                                                    .label("Allow background task")
                                                    .checked(move || Some(allowed))
                                                    .on_change(move |next: &bool| {
                                                        bg_allowed.update(|list| {
                                                            if let Some(item) = list.get_mut(idx) {
                                                                item.1 = *next;
                                                            }
                                                        });
                                                    }),
                                            )
                                    },
                                ))
                                .into_element()
                        })),
                ),
        )
}

// ============================================================================
// 4. CalculatorApp ("calculator")
// ============================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
enum CalcOp {
    Add,
    Sub,
    Mul,
    Div,
}

impl CalcOp {
    fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "×",
            Self::Div => "÷",
        }
    }

    fn apply(self, a: f64, b: f64) -> Result<f64, &'static str> {
        match self {
            Self::Add => Ok(a + b),
            Self::Sub => Ok(a - b),
            Self::Mul => Ok(a * b),
            Self::Div => {
                if b.abs() < 1e-12 {
                    Err("Cannot divide by zero")
                } else {
                    Ok(a / b)
                }
            }
        }
    }
}

fn format_calc_num(v: f64) -> String {
    if !v.is_finite() {
        return "Error".to_string();
    }
    let rounded = if (v - v.round()).abs() < 1e-10 {
        v.round()
    } else {
        v
    };
    if rounded.fract() == 0.0 && rounded.abs() < 1e12 {
        format!("{:.0}", rounded)
    } else {
        let s = format!("{rounded:.8}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Props for [`CalculatorApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalculatorAppProps {
    /// Optional initial mode (`"standard"` or `"scientific"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`CalculatorApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CalculatorAppEvent {
    /// Emitted when `=` evaluates an expression.
    #[args(result)]
    Evaluated(SharedString),
}

/// Windows Phone 8.1 Standard & Scientific Calculator (`id: "calculator"`).
#[component]
pub fn CalculatorApp(props: CalculatorAppProps, cx: Scope<CalculatorAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let _ver = kernel.use_version();
    let t = scoped_theme();

    let init_sci = props
        .initial_tab
        .get_untracked()
        .as_deref()
        .is_some_and(|s| s.eq_ignore_ascii_case("scientific"));

    let scientific = signal(init_sci);
    let display = signal(SharedString::from("0"));
    let expression = signal(SharedString::default());
    let accumulator = signal(None::<f64>);
    let pending_op = signal(None::<CalcOp>);
    let clear_on_next = signal(false);
    let history = signal(Vec::<SharedString>::new());

    let push_digit = move |d: &'static str| {
        play_sound(WpSound::Key);
        if clear_on_next.get_untracked() {
            display.set(SharedString::from(if d == "." { "0." } else { d }));
            clear_on_next.set(false);
            return;
        }
        display.update(|cur| {
            if cur.as_ref() == "Error" {
                *cur = SharedString::from(if d == "." { "0." } else { d });
                return;
            }
            if d == "." {
                if !cur.contains('.') {
                    *cur = SharedString::from(format!("{cur}."));
                }
            } else if cur.as_ref() == "0" {
                *cur = SharedString::from(d.to_owned());
            } else if cur.len() < 16 {
                *cur = SharedString::from(format!("{cur}{d}"));
            }
        });
    };

    let press_op = move |op: CalcOp| {
        play_sound(WpSound::Tap);
        let cur_val = display.get_untracked().parse::<f64>().unwrap_or(0.0);
        let next_acc = match (accumulator.get_untracked(), pending_op.get_untracked()) {
            (Some(prev), Some(prev_op)) if !clear_on_next.get_untracked() => {
                match prev_op.apply(prev, cur_val) {
                    Ok(v) => {
                        display.set(format_calc_num(v).into());
                        v
                    }
                    Err(msg) => {
                        display.set(msg.into());
                        accumulator.set(None);
                        pending_op.set(None);
                        clear_on_next.set(true);
                        return;
                    }
                }
            }
            _ => cur_val,
        };
        accumulator.set(Some(next_acc));
        pending_op.set(Some(op));
        expression.set(format!("{} {}", format_calc_num(next_acc), op.symbol()).into());
        clear_on_next.set(true);
    };

    let press_equals = move || {
        play_sound(WpSound::Tap);
        let cur_val = display.get_untracked().parse::<f64>().unwrap_or(0.0);
        if let (Some(prev), Some(op)) = (accumulator.get_untracked(), pending_op.get_untracked()) {
            match op.apply(prev, cur_val) {
                Ok(res) => {
                    let res_str: SharedString = format_calc_num(res).into();
                    let line: SharedString = format!(
                        "{} {} {} = {}",
                        format_calc_num(prev),
                        op.symbol(),
                        format_calc_num(cur_val),
                        res_str
                    )
                    .into();
                    expression.set(line.clone());
                    display.set(res_str.clone());
                    history.update(|h| {
                        h.insert(0, line);
                        h.truncate(12);
                    });
                    accumulator.set(None);
                    pending_op.set(None);
                    clear_on_next.set(true);
                    cx.emit(CalculatorAppEvent::Evaluated(res_str));
                }
                Err(msg) => {
                    display.set(msg.into());
                    accumulator.set(None);
                    pending_op.set(None);
                    clear_on_next.set(true);
                }
            }
        }
    };

    let apply_unary = move |label: &'static str, f: fn(f64) -> f64| {
        play_sound(WpSound::Tap);
        let v = display.get_untracked().parse::<f64>().unwrap_or(0.0);
        let out = f(v);
        if out.is_finite() {
            let formatted = format_calc_num(out);
            expression.set(format!("{label}({}) = {formatted}", format_calc_num(v)).into());
            display.set(formatted.into());
        } else {
            display.set("Error".into());
        }
        clear_on_next.set(true);
    };

    let calc_key = move |lbl: &'static str, accent: bool, on_tap: Box<dyn Fn()>| {
        transition_colors(
            view()
                .role(AccessibilityRole::Button)
                .label(lbl)
                .cursor_pointer()
                .flex_1()
                .h(px(56.0))
                .bg(move || if accent { t.accent() } else { t.inset() })
                .items_center()
                .justify_center()
                .active(|s| press_tilt(s, || false))
                .on_press(move || on_tap()),
        )
        .child(
            typography::title(text(lbl))
                .tabular_nums()
                .text_color(move || {
                    if accent {
                        t.on_accent()
                    } else {
                        t.foreground()
                    }
                }),
        )
    };

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(
            view()
                .w_full()
                .px(px(tokens::SPACE_6))
                .pt(px(tokens::SPACE_3))
                .pb(px(tokens::SPACE_2))
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    view()
                        .flex_col()
                        .child(
                            typography::kicker(text("CALCULATOR")).text_color(move || t.foreground()),
                        )
                        .child(
                            typography::title(text(move || {
                                if scientific.get() {
                                    "scientific"
                                } else {
                                    "standard"
                                }
                            }))
                            .text_color(move || t.foreground()),
                        ),
                )
                .child(
                    button_secondary(move || {
                        if scientific.get() {
                            "standard"
                        } else {
                            "scientific"
                        }
                    })
                    .on_press(move || scientific.update(|s| *s = !*s)),
                ),
        )
        .child(
            view()
                .w_full()
                .px(px(tokens::SPACE_6))
                .child(
                    view()
                        .w_full()
                        .py(px(tokens::SPACE_3))
                        .flex_col()
                        .items_end()
                        .gap(px(tokens::SPACE_1))
                        .child(
                            typography::caption(text(move || expression.get()))
                                .tabular_nums()
                                .text_color(move || t.subtle())
                                .number_of_lines(1),
                        )
                        .child(
                            typography::header(text(move || display.get()))
                                .tabular_nums()
                                .text_color(move || t.foreground())
                                .number_of_lines(1),
                        ),
                ),
        )
        .child(when(
            move || scientific.get(),
            move || {
                view()
                    .w_full()
                    .px(px(tokens::SPACE_6))
                    .pt(px(tokens::SPACE_2))
                    .flex_row()
                    .gap(px(tokens::SPACE_1))
                    .child(calc_key(
                        "sin",
                        false,
                        Box::new(move || apply_unary("sin", |x| x.to_radians().sin())),
                    ))
                    .child(calc_key(
                        "cos",
                        false,
                        Box::new(move || apply_unary("cos", |x| x.to_radians().cos())),
                    ))
                    .child(calc_key(
                        "√",
                        false,
                        Box::new(move || {
                            apply_unary("sqrt", |x| if x < 0.0 { f64::NAN } else { x.sqrt() })
                        }),
                    ))
                    .child(calc_key(
                        "x²",
                        false,
                        Box::new(move || apply_unary("sqr", |x| x * x)),
                    ))
                    .child(calc_key(
                        "π",
                        false,
                        Box::new(move || {
                            display.set(format_calc_num(std::f64::consts::PI).into());
                            clear_on_next.set(true);
                        }),
                    ))
            },
        ))
        .child(
            view()
                .w_full()
                .px(px(tokens::SPACE_6))
                .pt(px(tokens::SPACE_2))
                .flex_col()
                .gap(px(tokens::SPACE_1))
                .child(
                    view()
                        .flex_row()
                        .gap(px(tokens::SPACE_1))
                        .child(calc_key(
                            "C",
                            false,
                            Box::new(move || {
                                display.set("0".into());
                                expression.set(SharedString::default());
                                accumulator.set(None);
                                pending_op.set(None);
                                clear_on_next.set(false);
                            }),
                        ))
                        .child(calc_key(
                            "CE",
                            false,
                            Box::new(move || {
                                display.set("0".into());
                                clear_on_next.set(false);
                            }),
                        ))
                        .child(calc_key(
                            "⌫",
                            false,
                            Box::new(move || {
                                display.update(|s| {
                                    let mut chars = s.to_string();
                                    chars.pop();
                                    *s = if chars.is_empty() || chars == "-" {
                                        "0".into()
                                    } else {
                                        chars.into()
                                    };
                                });
                            }),
                        ))
                        .child(calc_key("÷", true, Box::new(move || press_op(CalcOp::Div)))),
                )
                .child(
                    view()
                        .flex_row()
                        .gap(px(tokens::SPACE_1))
                        .child(calc_key("7", false, Box::new(move || push_digit("7"))))
                        .child(calc_key("8", false, Box::new(move || push_digit("8"))))
                        .child(calc_key("9", false, Box::new(move || push_digit("9"))))
                        .child(calc_key("×", true, Box::new(move || press_op(CalcOp::Mul)))),
                )
                .child(
                    view()
                        .flex_row()
                        .gap(px(tokens::SPACE_1))
                        .child(calc_key("4", false, Box::new(move || push_digit("4"))))
                        .child(calc_key("5", false, Box::new(move || push_digit("5"))))
                        .child(calc_key("6", false, Box::new(move || push_digit("6"))))
                        .child(calc_key("-", true, Box::new(move || press_op(CalcOp::Sub)))),
                )
                .child(
                    view()
                        .flex_row()
                        .gap(px(tokens::SPACE_1))
                        .child(calc_key("1", false, Box::new(move || push_digit("1"))))
                        .child(calc_key("2", false, Box::new(move || push_digit("2"))))
                        .child(calc_key("3", false, Box::new(move || push_digit("3"))))
                        .child(calc_key("+", true, Box::new(move || press_op(CalcOp::Add)))),
                )
                .child(
                    view()
                        .flex_row()
                        .gap(px(tokens::SPACE_1))
                        .child(calc_key(
                            "±",
                            false,
                            Box::new(move || {
                                apply_unary("neg", |x| -x);
                            }),
                        ))
                        .child(calc_key("0", false, Box::new(move || push_digit("0"))))
                        .child(calc_key(".", false, Box::new(move || push_digit("."))))
                        .child(calc_key("=", true, Box::new(press_equals))),
                ),
        )
        .child(
            crate::foundation::drag_scroll::wp_scroll()
                .w_full()
                .flex_1()
                .min_h(px(48.0))
                .scrollbar(false)
                .px(px(tokens::SPACE_6))
                .pt(px(tokens::SPACE_2))
                .child(dynamic(move || {
                    let h = history.get();
                    if h.is_empty() {
                        return typography::caption(text("operator history appears here"))
                            .text_color(move || t.subtle())
                            .into_element();
                    }
                    view()
                        .flex_col()
                        .gap(px(tokens::SPACE_1))
                        .children(h.into_iter().map(move |line| {
                            typography::caption(text(line))
                                .tabular_nums()
                                .text_color(move || t.subtle())
                        }))
                        .into_element()
                })),
        )
}

// ============================================================================
// 5. WeatherApp ("weather")
// ============================================================================

#[derive(Clone, Debug)]
struct CityWeather {
    name: &'static str,
    temp_f: i32,
    high_f: i32,
    low_f: i32,
    condition: &'static str,
    humidity: u32,
    wind_mph: u32,
    hourly_f: [f64; 6],
    weekly: [(&'static str, &'static str, i32, i32); 7],
}

const WEATHER_CITIES: &[CityWeather] = &[
    CityWeather {
        name: "Seattle",
        temp_f: 62,
        high_f: 66,
        low_f: 51,
        condition: "Partly Cloudy",
        humidity: 68,
        wind_mph: 9,
        hourly_f: [58.0, 60.0, 62.0, 65.0, 64.0, 59.0],
        weekly: [
            ("Mon", "Partly Cloudy", 66, 51),
            ("Tue", "Light Rain", 59, 49),
            ("Wed", "Cloudy", 61, 50),
            ("Thu", "Sunny", 69, 52),
            ("Fri", "Clear", 72, 54),
            ("Sat", "Partly Cloudy", 68, 52),
            ("Sun", "Showers", 60, 49),
        ],
    },
    CityWeather {
        name: "Redmond",
        temp_f: 64,
        high_f: 68,
        low_f: 50,
        condition: "Mostly Sunny",
        humidity: 62,
        wind_mph: 7,
        hourly_f: [57.0, 61.0, 64.0, 67.0, 66.0, 60.0],
        weekly: [
            ("Mon", "Mostly Sunny", 68, 50),
            ("Tue", "Partly Cloudy", 62, 48),
            ("Wed", "Sunny", 70, 51),
            ("Thu", "Clear", 73, 53),
            ("Fri", "Sunny", 74, 54),
            ("Sat", "Breezy", 66, 50),
            ("Sun", "Showers", 61, 48),
        ],
    },
    CityWeather {
        name: "New York",
        temp_f: 74,
        high_f: 78,
        low_f: 63,
        condition: "Clear Skies",
        humidity: 52,
        wind_mph: 11,
        hourly_f: [68.0, 71.0, 74.0, 77.0, 76.0, 72.0],
        weekly: [
            ("Mon", "Clear", 78, 63),
            ("Tue", "Sunny", 80, 64),
            ("Wed", "Thunderstorms", 75, 62),
            ("Thu", "Partly Cloudy", 74, 60),
            ("Fri", "Sunny", 79, 63),
            ("Sat", "Clear", 81, 65),
            ("Sun", "Breezy", 76, 61),
        ],
    },
    CityWeather {
        name: "London",
        temp_f: 59,
        high_f: 62,
        low_f: 48,
        condition: "Light Rain",
        humidity: 78,
        wind_mph: 13,
        hourly_f: [54.0, 56.0, 59.0, 61.0, 58.0, 55.0],
        weekly: [
            ("Mon", "Light Rain", 62, 48),
            ("Tue", "Overcast", 60, 47),
            ("Wed", "Partly Cloudy", 63, 49),
            ("Thu", "Sunny Breaks", 65, 50),
            ("Fri", "Showers", 58, 47),
            ("Sat", "Cloudy", 61, 48),
            ("Sun", "Clear", 64, 50),
        ],
    },
    CityWeather {
        name: "Tokyo",
        temp_f: 71,
        high_f: 75,
        low_f: 61,
        condition: "Sunny",
        humidity: 56,
        wind_mph: 8,
        hourly_f: [65.0, 68.0, 71.0, 74.0, 73.0, 69.0],
        weekly: [
            ("Mon", "Sunny", 75, 61),
            ("Tue", "Clear", 77, 62),
            ("Wed", "Partly Cloudy", 74, 60),
            ("Thu", "Showers", 69, 58),
            ("Fri", "Sunny", 76, 61),
            ("Sat", "Clear", 78, 63),
            ("Sun", "Partly Cloudy", 75, 61),
        ],
    },
];

fn fmt_temp(temp_f: i32, metric: bool) -> String {
    if metric {
        let c = ((temp_f as f64 - 32.0) * 5.0 / 9.0).round() as i32;
        format!("{c}°C")
    } else {
        format!("{temp_f}°F")
    }
}

fn conv_temp_num(temp_f: f64, metric: bool) -> f64 {
    if metric {
        ((temp_f - 32.0) * 5.0 / 9.0).round()
    } else {
        temp_f
    }
}

/// Props for [`WeatherApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WeatherAppProps {
    /// Optional initial city name (e.g. `"Seattle"`, `"Tokyo"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`WeatherApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WeatherAppEvent {
    /// Emitted when the active city changes.
    #[args(city)]
    CityChange(SharedString),
}

/// MSN Weather application (`id: "weather"`) with current conditions, hourly
/// `LineChart` trend, 7-day forecast, city switcher, and `"weather"` Live Tile sync.
#[component]
pub fn WeatherApp(props: WeatherAppProps, cx: Scope<WeatherAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let ver = kernel.use_version();
    let t = scoped_theme();

    let init_idx = props
        .initial_tab
        .get_untracked()
        .and_then(|q| {
            WEATHER_CITIES
                .iter()
                .position(|c| c.name.eq_ignore_ascii_case(q.trim()))
        })
        .unwrap_or(0);
    let city_idx = signal(init_idx);

    let k_metric = kernel.clone();
    let is_metric = computed(move || {
        let _ = ver.get();
        k_metric
            .settings()
            .with_data(|d| d.units.eq_ignore_ascii_case("metric"))
    });

    let k_tile = kernel.clone();
    let select_city = move |idx: usize| {
        city_idx.set(idx);
        let c = &WEATHER_CITIES[idx];
        let metric = k_tile
            .settings()
            .with_data(|d| d.units.eq_ignore_ascii_case("metric"));
        let cur_t = fmt_temp(c.temp_f, metric);
        let hi_t = fmt_temp(c.high_f, metric);
        let lo_t = fmt_temp(c.low_f, metric);
        k_tile.push_tile_update(
            "weather",
            LiveTileUpdate::new()
                .subtitle(format!("{cur_t} {} / {}", c.condition, c.name))
                .back(
                    format!("{} Forecast", c.name),
                    format!("High {hi_t} / Low {lo_t}"),
                )
                .mode("flip"),
        );
        play_sound(WpSound::Tap);
        cx.emit(WeatherAppEvent::CityChange(c.name.into()));
    };

    let sky_theme = Theme::dark(WpAccent::Cobalt);
    let sky_bg = AdaptiveColor::new(sky_theme.accent_dark, sky_theme.accent_dark);
    let sky_fg = AdaptiveColor::new(sky_theme.on_accent, sky_theme.on_accent);
    let sky_card = move || sky_fg.opacity(0.14);

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(sky_bg)
        .text_color(sky_fg)
        .child(
            view()
                .w_full()
                .px(px(tokens::SPACE_6))
                .pt(px(tokens::SPACE_4))
                .pb(px(tokens::SPACE_2))
                .flex_col()
                .gap(px(2.0))
                .child(typography::kicker(text("MSN WEATHER")).text_color(sky_fg))
                .child(
                    typography::header(text(move || {
                        SharedString::from(WEATHER_CITIES[city_idx.get()].name)
                    }))
                    .text_color(sky_fg),
                ),
        )
        .child(
            crate::foundation::drag_scroll::wp_scroll()
                .flex_1()
                .min_h(px(0.0))
                .scrollbar(false)
                .px(px(tokens::SPACE_6))
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .gap(px(tokens::SPACE_4))
                        .pb(px(tokens::SPACE_6))
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .gap(px(tokens::SPACE_1))
                                .children(WEATHER_CITIES.iter().enumerate().map(|(i, c)| {
                                    let sel_fn = select_city.clone();
                                    let is_cur = move || city_idx.get() == i;
                                    transition_colors(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label(c.name)
                                            .cursor_pointer()
                                            .px(px(tokens::SPACE_3))
                                            .py(px(tokens::SPACE_1))
                                            .bg(move || {
                                                if is_cur() {
                                                    sky_fg.opacity(0.28)
                                                } else {
                                                    sky_fg.opacity(0.10)
                                                }
                                            })
                                            .on_press(move || sel_fn(i)),
                                    )
                                    .child(typography::caption(text(c.name)).text_color(sky_fg))
                                })),
                        )
                        // Current Conditions Hero
                        .child(dynamic(move || {
                            let c = &WEATHER_CITIES[city_idx.get()];
                            let metric = is_metric.get();
                            view()
                                .w_full()
                                .py(px(tokens::SPACE_3))
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    view()
                                        .flex_col()
                                        .child(
                                            typography::panorama_title(text(fmt_temp(
                                                c.temp_f, metric,
                                            )))
                                            .text_size(px(88.0))
                                            .line_height(px(92.0))
                                            .tabular_nums()
                                            .text_color(sky_fg),
                                        )
                                        .child(
                                            typography::subtitle(text(c.condition))
                                                .text_color(sky_fg),
                                        )
                                        .child(
                                            typography::caption(text(format!(
                                                "H {} · L {} · Humidity {}% · Wind {} mph",
                                                fmt_temp(c.high_f, metric),
                                                fmt_temp(c.low_f, metric),
                                                c.humidity,
                                                c.wind_mph
                                            )))
                                            .tabular_nums()
                                            .text_color(sky_fg)
                                            .opacity(0.85),
                                        ),
                                )
                                .child(
                                    icon(IconName::Sun)
                                        .size(px(52.0))
                                        .text_color(sky_fg),
                                )
                                .into_element()
                        }))
                        // Hourly Trend LineChart (feature = "chart") with fallback
                        .child({
                            #[cfg(feature = "chart")]
                            {
                                view()
                                    .w_full()
                                    .p(px(tokens::SPACE_3))
                                    .bg(sky_card)
                                    .flex_col()
                                    .gap(px(tokens::SPACE_2))
                                    .child(
                                        typography::kicker(text("HOURLY TEMPERATURE"))
                                            .text_color(sky_fg)
                                            .opacity(0.85),
                                    )
                                    .child(
                                        line_chart()
                                            .height(170.0)
                                            .curve(ChartCurve::Natural)
                                            .dots(true)
                                            .unit(move || {
                                                if is_metric.get() {
                                                    Some("°C".into())
                                                } else {
                                                    Some("°F".into())
                                                }
                                            })
                                            .data(move || {
                                                let c = &WEATHER_CITIES[city_idx.get()];
                                                let metric = is_metric.get();
                                                let labels = ["9a", "12p", "3p", "6p", "9p", "12a"];
                                                labels
                                                    .into_iter()
                                                    .zip(c.hourly_f)
                                                    .map(|(lbl, tf)| {
                                                        ChartPoint::new(
                                                            lbl,
                                                            conv_temp_num(tf, metric),
                                                        )
                                                    })
                                                    .collect::<Vec<_>>()
                                            }),
                                    )
                                    .into_element()
                            }
                            #[cfg(not(feature = "chart"))]
                            {
                                dynamic(move || {
                                    let c = &WEATHER_CITIES[city_idx.get()];
                                    let metric = is_metric.get();
                                    let labels = ["9a", "12p", "3p", "6p", "9p", "12a"];
                                    view()
                                        .w_full()
                                        .flex_row()
                                        .justify_between()
                                        .p(px(tokens::SPACE_3))
                                        .bg(sky_card)
                                        .children(labels.into_iter().zip(c.hourly_f).map(
                                            move |(lbl, tf)| {
                                                view()
                                                    .flex_col()
                                                    .items_center()
                                                    .child(
                                                        typography::caption(text(lbl))
                                                            .text_color(sky_fg)
                                                            .opacity(0.8),
                                                    )
                                                    .child(
                                                        typography::body(text(fmt_temp(
                                                            tf as i32, metric,
                                                        )))
                                                        .tabular_nums()
                                                        .text_color(sky_fg),
                                                    )
                                            },
                                        ))
                                        .into_element()
                                })
                                .into_element()
                            }
                        })
                        // 7-day forecast
                        .child(
                            typography::kicker(text("7-DAY FORECAST"))
                                .text_color(sky_fg)
                                .opacity(0.85),
                        )
                        .child(dynamic(move || {
                            let c = &WEATHER_CITIES[city_idx.get()];
                            let metric = is_metric.get();
                            view()
                                .w_full()
                                .flex_col()
                                .gap(px(tokens::SPACE_1))
                                .children(c.weekly.iter().map(move |(day, cond, hi, lo)| {
                                    view()
                                        .w_full()
                                        .py(px(tokens::SPACE_2))
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            typography::body(text(*day))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(sky_fg)
                                                .w(px(56.0)),
                                        )
                                        .child(
                                            typography::caption(text(*cond))
                                                .flex_1()
                                                .text_color(sky_fg)
                                                .opacity(0.85),
                                        )
                                        .child(
                                            typography::body(text(format!(
                                                "{} / {}",
                                                fmt_temp(*hi, metric),
                                                fmt_temp(*lo, metric)
                                            )))
                                            .tabular_nums()
                                            .text_color(sky_fg),
                                        )
                                }))
                                .into_element()
                        })),
                ),
        )
}

// ============================================================================
// 6. MapsApp ("maps")
// ============================================================================

#[derive(Clone, Debug)]
struct MapPlace {
    id: &'static str,
    name: &'static str,
    coord: MapCoord,
    detail: &'static str,
}

const SEATTLE_PLACES: &[MapPlace] = &[
    MapPlace {
        id: "needle",
        name: "Space Needle",
        coord: MapCoord::new(47.6205, -122.3493),
        detail: "400 Broad St, Seattle, WA",
    },
    MapPlace {
        id: "pike",
        name: "Pike Place Market",
        coord: MapCoord::new(47.6097, -122.3422),
        detail: "85 Pike St, Seattle, WA",
    },
    MapPlace {
        id: "redmond",
        name: "Microsoft Redmond",
        coord: MapCoord::new(47.6423, -122.1369),
        detail: "One Microsoft Way, Redmond, WA",
    },
    MapPlace {
        id: "seatac",
        name: "Sea-Tac Airport",
        coord: MapCoord::new(47.4502, -122.3088),
        detail: "17801 International Blvd, SeaTac, WA",
    },
];

/// Props for [`MapsApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MapsAppProps {
    /// Optional initial search query or place name.
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`MapsApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MapsAppEvent {
    /// Emitted when a place or pushpin is selected on the map.
    #[args(place_id)]
    PlaceSelected(SharedString),
}

/// Windows Phone Maps (`id: "maps"`) embedding [`Map`](crate::Map) with place
/// search, pushpins, `Road`/`Aerial`/`Dark`/`Transit` layer switch, and route preview.
#[component]
pub fn MapsApp(props: MapsAppProps, cx: Scope<MapsAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let _ver = kernel.use_version();
    let t = scoped_theme();

    let query = signal(props.initial_tab.get_untracked().unwrap_or_default());
    let center = signal(MapCoord::new(47.6097, -122.3422));
    let zoom = signal(12.0_f32);
    let layer = signal(MapLayer::Road);
    let selected_id = signal(Some(SharedString::from("pike")));
    let route_active = signal(true);

    let pushpins = computed(move || {
        let sel = selected_id.get();
        let q = query.get().trim().to_lowercase();
        SEATTLE_PLACES
            .iter()
            .filter(|p| q.is_empty() || p.name.to_lowercase().contains(&q))
            .map(|p| {
                let mut pin = MapPushpin::new(p.id, p.name, p.coord.lat, p.coord.lon);
                pin.icon = Some(IconName::Pin);
                pin.selected = sel.as_deref() == Some(p.id);
                pin
            })
            .collect::<Vec<_>>()
    });

    let routes = computed(move || {
        if !route_active.get() {
            return Vec::new();
        }
        let target = selected_id
            .get()
            .and_then(|id| SEATTLE_PLACES.iter().find(|p| p.id == id.as_ref()))
            .unwrap_or(&SEATTLE_PLACES[0]);
        vec![MapRoute {
            points: vec![SEATTLE_PLACES[1].coord, target.coord],
            label: Some(SharedString::from(format!("Route to {}", target.name))),
        }]
    });

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(
            view()
                .w_full()
                .px(px(tokens::SPACE_6))
                .pt(px(tokens::SPACE_3))
                .pb(px(tokens::SPACE_2))
                .flex_col()
                .gap(px(tokens::SPACE_2))
                .child(typography::kicker(text("MAPS")).text_color(move || t.foreground()))
                .child(
                    view()
                        .flex_row()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            view().flex_1().min_w(px(0.0)).child(
                                input()
                                    .accessibility_label("Search places")
                                    .placeholder("Search Seattle / Redmond places...")
                                    .value(move || Some(query.get()))
                                    .on_change(move |v: &SharedString| query.set(v.clone()))
                                    .on_submit(move |v: &SharedString| {
                                        let q = v.trim().to_lowercase();
                                        if let Some(found) = SEATTLE_PLACES
                                            .iter()
                                            .find(|p| p.name.to_lowercase().contains(&q))
                                        {
                                            center.set(found.coord);
                                            selected_id.set(Some(found.id.into()));
                                            cx.emit(MapsAppEvent::PlaceSelected(found.id.into()));
                                        }
                                    }),
                            ),
                        )
                        .child(
                            button_secondary(move || {
                                if route_active.get() {
                                    "hide route"
                                } else {
                                    "route"
                                }
                            })
                            .on_press(move || route_active.update(|r| *r = !*r)),
                        ),
                )
                // Layer switcher
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(tokens::SPACE_1))
                        .children(
                            [
                                (MapLayer::Road, "road"),
                                (MapLayer::Aerial, "aerial"),
                                (MapLayer::Dark, "dark"),
                                (MapLayer::Transit, "transit"),
                            ]
                            .into_iter()
                            .map(|(l, lbl)| {
                                let is_sel = move || layer.get() == l;
                                transition_colors(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label(format!("{lbl} layer"))
                                        .cursor_pointer()
                                        .px(px(tokens::SPACE_3))
                                        .py(px(tokens::SPACE_1))
                                        .bg(move || if is_sel() { t.accent() } else { t.inset() })
                                        .on_press(move || layer.set(l)),
                                )
                                .child(
                                    typography::caption(text(lbl)).text_color(move || {
                                        if is_sel() {
                                            t.on_accent()
                                        } else {
                                            t.foreground()
                                        }
                                    }),
                                )
                            }),
                        ),
                ),
        )
        .child(
            view()
                .w_full()
                .flex_1()
                .min_h(px(220.0))
                .px(px(tokens::SPACE_6))
                .child(
                    wp_map()
                        .height(340.0)
                        .center(move || Some(center.get()))
                        .zoom(move || Some(zoom.get()))
                        .layer(move || Some(layer.get()))
                        .pushpins(move || pushpins.get())
                        .routes(move || routes.get())
                        .on_center_change(move |c: &MapCoord| center.set(*c))
                        .on_zoom_change(move |z: &f32| zoom.set(*z))
                        .on_layer_change(move |l: &MapLayer| layer.set(*l))
                        .on_pushpin_press(move |id: &SharedString| {
                            selected_id.set(Some(id.clone()));
                            if let Some(p) = SEATTLE_PLACES.iter().find(|x| x.id == id.as_ref()) {
                                center.set(p.coord);
                            }
                            cx.emit(MapsAppEvent::PlaceSelected(id.clone()));
                        }),
                ),
        )
        .child(
            view()
                .w_full()
                .px(px(tokens::SPACE_6))
                .py(px(tokens::SPACE_3))
                .bg(move || t.chrome())
                .flex_row()
                .items_center()
                .justify_between()
                .child(dynamic(move || {
                    let place = selected_id
                        .get()
                        .and_then(|id| SEATTLE_PLACES.iter().find(|p| p.id == id.as_ref()))
                        .unwrap_or(&SEATTLE_PLACES[1]);
                    view()
                        .flex_col()
                        .child(
                            typography::subtitle(text(place.name))
                                .text_color(move || t.foreground()),
                        )
                        .child(
                            typography::caption(text(if route_active.get() {
                                format!("{} · ~14 min drive from Pike Place", place.detail)
                            } else {
                                place.detail.to_string()
                            }))
                            .text_color(move || t.subtle()),
                        )
                        .into_element()
                })),
        )
}

// ============================================================================
// 7. BrowserApp ("ie" — Internet Explorer with Bottom Address Bar)
// ============================================================================

#[derive(Clone, Debug, PartialEq)]
struct BrowserTab {
    id: u32,
    title: SharedString,
    url: SharedString,
}

#[derive(Clone, Debug)]
struct OfflinePage {
    url: &'static str,
    title: &'static str,
    summary: &'static str,
    body: &'static str,
}

const OFFLINE_PAGES: &[OfflinePage] = &[
    OfflinePage {
        url: "about:wp",
        title: "Windows Phone 8.1 Start",
        summary: "Internet Explorer 11 Mobile · Fast, fluid Metro browsing",
        body: "Welcome to Internet Explorer on Windows Phone 8.1. Use the bottom address bar to enter a URL, open tabs, save favorites, or toggle Reading View for distraction-free typography.",
    },
    OfflinePage {
        url: "https://bing.com",
        title: "Bing Mobile",
        summary: "Search the web, images, and Seattle local highlights",
        body: "Today on Bing: Puget Sound ferries resume regular spring schedule. Lumia PureView photography showcase in Seattle Center. Ask Cortana anytime with the hardware Search key.",
    },
    OfflinePage {
        url: "https://windowsphone.com",
        title: "Windows Phone Portal",
        summary: "Tips, Live Tiles, and OneDrive sync",
        body: "Customize your Start Screen with 4-column or 6-column Live Tiles, group apps into Live Folders, and stay connected with People Hub, Outlook Mail, and OneNote.",
    },
];

fn lookup_offline_page(url: &str) -> (&'static str, &'static str, &'static str) {
    let lower = url.trim().to_ascii_lowercase();
    for page in OFFLINE_PAGES {
        if lower == page.url || lower.contains(page.url.trim_start_matches("https://")) {
            return (page.title, page.summary, page.body);
        }
    }
    (
        "Metro Web Reader",
        "Offline reader & web preview",
        "Loaded page in Windows Phone 8.1 Internet Explorer. Toggle Reading View for clean Segoe WP article formatting or switch tabs from the bottom bar.",
    )
}

/// Props for [`BrowserApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BrowserAppProps {
    /// Optional initial URL to open in the active tab.
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`BrowserApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BrowserAppEvent {
    /// Emitted when the browser navigates to a URL.
    #[args(url)]
    Navigated(SharedString),
}

/// Authentic WP8.1 Internet Explorer (`id: "ie"`) with **bottom address bar**,
/// tab switcher, favorites, history, Reading View toggle, and `web_view` /
/// Metro offline reader (strictly zero hardcoded color literals).
#[component]
pub fn BrowserApp(props: BrowserAppProps, cx: Scope<BrowserAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let _ver = kernel.use_version();
    let t = scoped_theme();

    let start_url = props
        .initial_tab
        .get_untracked()
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| "about:wp".into());
    let (init_title, _, _) = lookup_offline_page(&start_url);

    let tabs = signal(vec![BrowserTab {
        id: 1,
        title: init_title.into(),
        url: start_url.clone(),
    }]);
    let active_tab_id = signal(1_u32);
    let next_tab_id = signal(2_u32);
    let address_draft = signal(start_url.clone());
    let reading_view = signal(false);
    let use_live_webview = signal(false);
    let panel_mode = signal(None::<&'static str>); // None | Some("tabs") | Some("favorites") | Some("history")
    let favorites = signal(vec![
        SharedString::from("about:wp"),
        SharedString::from("https://bing.com"),
        SharedString::from("https://windowsphone.com"),
    ]);
    let history = signal(vec![start_url]);

    kernel.use_back_handler(move || {
        if panel_mode.get_untracked().is_some() {
            panel_mode.set(None);
            true
        } else {
            false
        }
    });

    let active_tab = computed(move || {
        let id = active_tab_id.get();
        let list = tabs.get();
        list.iter()
            .find(|tb| tb.id == id)
            .cloned()
            .unwrap_or_else(|| list[0].clone())
    });

    let navigate_to = move |raw_url: SharedString| {
        let normalized: SharedString = {
            let trimmed = raw_url.trim();
            if trimmed.is_empty() {
                "about:wp".into()
            } else if trimmed.starts_with("http://")
                || trimmed.starts_with("https://")
                || trimmed.starts_with("about:")
            {
                trimmed.to_owned().into()
            } else {
                format!("https://{trimmed}").into()
            }
        };
        let (title, _, _) = lookup_offline_page(&normalized);
        let cur_id = active_tab_id.get_untracked();
        tabs.update(|list| {
            if let Some(tab) = list.iter_mut().find(|x| x.id == cur_id) {
                tab.url = normalized.clone();
                tab.title = title.into();
            }
        });
        address_draft.set(normalized.clone());
        history.update(|h| {
            h.retain(|u| u != &normalized);
            h.insert(0, normalized.clone());
            h.truncate(16);
        });
        panel_mode.set(None);
        play_sound(WpSound::Tap);
        cx.emit(BrowserAppEvent::Navigated(normalized));
    };

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        // Main Web / Reader / Drawer Viewport
        .child(
            view()
                .flex_1()
                .min_h(px(0.0))
                .flex_col()
                .child(dynamic(move || {
                    let tab = active_tab.get();
                    if let Some(panel) = panel_mode.get() {
                        return match panel {
                            "tabs" => {
                                let nav_new = navigate_to.clone();
                                crate::foundation::drag_scroll::wp_scroll()
                                    .flex_1()
                                    .min_h(px(0.0))
                                    .scrollbar(false)
                                    .p(px(tokens::SPACE_6))
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_3))
                                            .child(
                                                view()
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(
                                                        typography::header(text("tabs"))
                                                            .text_color(move || t.foreground()),
                                                    )
                                                    .child(button_primary("+ new tab").on_press(
                                                        move || {
                                                            let id = next_tab_id.get_untracked();
                                                            next_tab_id.set(id + 1);
                                                            tabs.update(|list| {
                                                                list.push(BrowserTab {
                                                                    id,
                                                                    title: "Bing Mobile".into(),
                                                                    url: "https://bing.com".into(),
                                                                });
                                                            });
                                                            active_tab_id.set(id);
                                                            nav_new("https://bing.com".into());
                                                        },
                                                    )),
                                            )
                                            .children(tabs.get().into_iter().map(move |tb| {
                                                let tid = tb.id;
                                                let turl = tb.url.clone();
                                                let is_cur = tid == tab.id;
                                                view()
                                                    .w_full()
                                                    .py(px(tokens::SPACE_2))
                                                    .pl(px(tokens::SPACE_3))
                                                    .border_l(px(tokens::ACCENT_BAR))
                                                    .border_color(move || {
                                                        if is_cur {
                                                            t.accent()
                                                        } else {
                                                            AdaptiveColor::TRANSPARENT
                                                        }
                                                    })
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(
                                                        view()
                                                            .role(AccessibilityRole::Button)
                                                            .cursor_pointer()
                                                            .flex_1()
                                                            .min_w(px(0.0))
                                                            .flex_col()
                                                            .on_press(move || {
                                                                active_tab_id.set(tid);
                                                                address_draft.set(turl.clone());
                                                                panel_mode.set(None);
                                                            })
                                                            .child(
                                                                typography::subtitle(text(
                                                                    tb.title,
                                                                ))
                                                                .text_color(move || {
                                                                    t.foreground()
                                                                }),
                                                            )
                                                            .child(
                                                                typography::caption(text(tb.url))
                                                                    .text_color(move || t.subtle())
                                                                    .number_of_lines(1),
                                                            ),
                                                    )
                                                    .child(button_ghost("close").on_press(
                                                        move || {
                                                            tabs.update(|list| {
                                                                if list.len() > 1 {
                                                                    list.retain(|x| x.id != tid);
                                                                }
                                                            });
                                                        },
                                                    ))
                                            })),
                                    )
                                    .into_element()
                            }
                            "favorites" => {
                                let nav_fav = navigate_to.clone();
                                crate::foundation::drag_scroll::wp_scroll()
                                    .flex_1()
                                    .min_h(px(0.0))
                                    .scrollbar(false)
                                    .p(px(tokens::SPACE_6))
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_3))
                                            .child(
                                                typography::header(text("favorites"))
                                                    .text_color(move || t.foreground()),
                                            )
                                            .children(favorites.get().into_iter().map(move |fav| {
                                                let u = fav.clone();
                                                let nav_fav = nav_fav.clone();
                                                view()
                                                    .role(AccessibilityRole::Button)
                                                    .cursor_pointer()
                                                    .w_full()
                                                    .py(px(tokens::SPACE_2))
                                                    .on_press(move || nav_fav(u.clone()))
                                                    .child(
                                                        typography::body(text(fav))
                                                            .text_color(move || t.accent()),
                                                    )
                                            })),
                                    )
                                    .into_element()
                            }
                            _ => {
                                let nav_hist = navigate_to.clone();
                                crate::foundation::drag_scroll::wp_scroll()
                                    .flex_1()
                                    .min_h(px(0.0))
                                    .scrollbar(false)
                                    .p(px(tokens::SPACE_6))
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_3))
                                            .child(
                                                typography::header(text("history"))
                                                    .text_color(move || t.foreground()),
                                            )
                                            .children(history.get().into_iter().map(move |item| {
                                                let u = item.clone();
                                                let nav_hist = nav_hist.clone();
                                                view()
                                                    .role(AccessibilityRole::Button)
                                                    .cursor_pointer()
                                                    .w_full()
                                                    .py(px(tokens::SPACE_2))
                                                    .on_press(move || nav_hist(u.clone()))
                                                    .child(
                                                        typography::body(text(item))
                                                            .text_color(move || t.foreground()),
                                                    )
                                            })),
                                    )
                                    .into_element()
                            }
                        };
                    }

                    let (title, summary, body) = lookup_offline_page(&tab.url);
                    if use_live_webview.get() && try_os().is_some() {
                        let html = format!(
                            "<!doctype html><html><head><meta charset='utf-8'><style>html,body{{margin:0;padding:18px;font-family:sans-serif;color-scheme:dark light;line-height:1.5;}}h1{{font-weight:300;margin-top:0;}}.meta{{opacity:0.7;font-size:13px;}}</style></head><body><div class='meta'>{}</div><h1>{}</h1><p>{}</p><p>{}</p></body></html>",
                            tab.url, title, summary, body
                        );
                        return web_view_html(html, None)
                            .w_full()
                            .flex_1()
                            .min_h(px(180.0))
                            .into_element();
                    }

                    let is_reading = reading_view.get();
                    let nav_quick = navigate_to.clone();
                    crate::foundation::drag_scroll::wp_scroll()
                        .flex_1()
                        .min_h(px(0.0))
                        .scrollbar(false)
                        .p(px(tokens::SPACE_6))
                        .child(
                            view()
                                .w_full()
                                .flex_col()
                                .gap(px(tokens::SPACE_4))
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            typography::kicker(text(if is_reading {
                                                "READING VIEW"
                                            } else {
                                                "INTERNET EXPLORER"
                                            }))
                                            .text_color(move || t.foreground()),
                                        )
                                        .child(
                                            button_ghost(if use_live_webview.get() {
                                                "metro reader"
                                            } else {
                                                "web engine"
                                            })
                                            .on_press(move || {
                                                use_live_webview.update(|v| *v = !*v)
                                            }),
                                        ),
                                )
                                .child(
                                    typography::header(text(title))
                                        .text_color(move || t.foreground()),
                                )
                                .child(
                                    typography::subtitle(text(summary))
                                        .text_color(move || t.accent()),
                                )
                                .child(
                                    view()
                                        .pl(px(tokens::SPACE_3))
                                        .border_l(px(tokens::ACCENT_BAR))
                                        .border_color(move || t.accent())
                                        .child(
                                            typography::body(text(body))
                                                .text_color(move || t.foreground()),
                                        ),
                                )
                                .child(when(
                                    move || !is_reading,
                                    move || {
                                        view()
                                            .flex_row()
                                            .flex_wrap()
                                            .gap(px(tokens::SPACE_2))
                                            .children(OFFLINE_PAGES.iter().map(move |pg| {
                                                let u: SharedString = pg.url.into();
                                                let nav_quick = nav_quick.clone();
                                                button_secondary(pg.title)
                                                    .on_press(move || nav_quick(u.clone()))
                                            }))
                                    },
                                )),
                        )
                        .into_element()
                })),
        )
        // Signature WP8.1 Bottom Address Bar
        .child(
            view()
                .w_full()
                .px(px(tokens::SPACE_3))
                .py(px(tokens::SPACE_2))
                .bg(move || t.chrome())
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_2))
                .child(
                    view().flex_1().min_w(px(0.0)).child({
                        let nav_sub = navigate_to.clone();
                        input()
                            .accessibility_label("Address bar")
                            .placeholder("Search or enter web address")
                            .value(move || Some(address_draft.get()))
                            .on_change(move |v: &SharedString| address_draft.set(v.clone()))
                            .on_submit(move |v: &SharedString| nav_sub(v.clone()))
                    }),
                )
                .child(
                    button_ghost(move || if reading_view.get() { "web" } else { "read" })
                        .on_press(move || reading_view.update(|r| *r = !*r)),
                )
                .child(button_primary("go").on_press(move || {
                    navigate_to(address_draft.get_untracked());
                })),
        )
        // Bottom Application Bar (tabs, refresh, favorites, history)
        .child(
            application_bar()
                .child(
                    app_bar_button()
                        .icon(Some(IconName::Layers))
                        .label(move || SharedString::from(format!("tabs ({})", tabs.get().len())))
                        .on_press(move || {
                            panel_mode.update(|m| {
                                *m = if *m == Some("tabs") { None } else { Some("tabs") };
                            });
                        }),
                )
                .child(
                    app_bar_button()
                        .icon(Some(IconName::Bookmark))
                        .label("favorites")
                        .on_press(move || {
                            panel_mode.update(|m| {
                                *m = if *m == Some("favorites") {
                                    None
                                } else {
                                    Some("favorites")
                                };
                            });
                        }),
                )
                .child(
                    app_bar_button()
                        .icon(Some(IconName::Clock))
                        .label("history")
                        .on_press(move || {
                            panel_mode.update(|m| {
                                *m = if *m == Some("history") {
                                    None
                                } else {
                                    Some("history")
                                };
                            });
                        }),
                )
                .child(
                    app_bar_button()
                        .icon(Some(IconName::Star))
                        .label("add fav")
                        .on_press(move || {
                            let cur = active_tab.get_untracked().url;
                            favorites.update(|f| {
                                if !f.contains(&cur) {
                                    f.push(cur);
                                }
                            });
                            play_sound(WpSound::Tap);
                        }),
                ),
        )
}

// ============================================================================
// 8. OfficeApp ("office" — Office & OneNote)
// ============================================================================

fn normalize_office_tab(tab: Option<&str>) -> SharedString {
    match tab.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("places") => "places".into(),
        Some("onenote") | Some("notes") => "onenote".into(),
        _ => "recent".into(),
    }
}

fn doc_icon_for_name(name: &str) -> IconName {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".wxls") {
        IconName::OfficeExcel
    } else if lower.ends_with(".one") {
        IconName::OfficeOnenote
    } else {
        IconName::OfficeWord
    }
}

/// Props for [`OfficeApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OfficeAppProps {
    /// Optional initial Pivot tab (`"recent"`, `"places"`, `"onenote"`) or VFS file path.
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`OfficeApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OfficeAppEvent {
    /// Emitted when an Office document or OneNote ink page is saved to VFS.
    #[args(path)]
    DocumentSaved(SharedString),
}

/// Office Mobile & OneNote (`id: "office"`) with `"recent"`, `"places"`, and
/// `"onenote"` Pivot tabs, `.wdoc`/`.wxls`/`.one` VFS editing,
/// `FileOpenPicker`/`FileSavePicker` integration, and embedded [`InkPresenter`](crate::InkPresenter).
#[component]
pub fn OfficeApp(props: OfficeAppProps, cx: Scope<OfficeAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let ver = kernel.use_version();
    let t = scoped_theme();

    let init_raw = props.initial_tab.get_untracked();
    let init_doc = init_raw
        .as_deref()
        .filter(|p| p.starts_with('/'))
        .map(|s| SharedString::from(s.to_owned()));

    let active_tab = signal(normalize_office_tab(init_raw.as_deref()));
    let open_doc_path = signal(init_doc);
    let doc_draft = signal(SharedString::default());
    let file_open_shown = signal(false);
    let file_save_shown = signal(false);

    // OneNote ink sketch state
    let note_title = signal(SharedString::from("Quick Ink Note"));
    let note_body = signal(SharedString::from("Meeting sketch & action items:"));
    let ink_strokes = signal(Vec::<InkStroke>::new());

    kernel.use_back_handler(move || {
        if file_save_shown.get_untracked() {
            file_save_shown.set(false);
            true
        } else if file_open_shown.get_untracked() {
            file_open_shown.set(false);
            true
        } else if open_doc_path.get_untracked().is_some() {
            open_doc_path.set(None);
            true
        } else {
            false
        }
    });

    if let Some(p) = open_doc_path.get_untracked()
        && let Ok(text_content) = kernel.vfs().read_text(&p)
    {
        doc_draft.set(text_content);
    }

    let k_recent = kernel.clone();
    let load_doc: std::rc::Rc<dyn Fn(SharedString)> = std::rc::Rc::new(move |path: SharedString| {
        if let Ok(content) = k_recent.vfs().read_text(&path) {
            open_doc_path.set(Some(path));
            doc_draft.set(content);
            play_sound(WpSound::Tap);
        }
    });

    let k_docs = kernel.clone();
    let office_docs = computed(move || {
        let _ = ver.get();
        k_docs
            .vfs()
            .walk("/")
            .into_iter()
            .filter(|e| {
                e.kind == VfsKind::File
                    && (e.name.ends_with(".wdoc")
                        || e.name.ends_with(".wxls")
                        || e.name.ends_with(".one")
                        || e.name.ends_with(".txt"))
            })
            .collect::<Vec<VfsEntry>>()
    });

    let k_save_doc = kernel.clone();
    let load_recent = load_doc.clone();
    let recent_panel = pivot_item().header("recent").value("recent").child(
        crate::foundation::drag_scroll::wp_scroll().flex_1().min_h(px(0.0)).scrollbar(false).child(
            view()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_3))
                .pb(px(tokens::SPACE_6))
                .child(dynamic(move || {
                    if let Some(path) = open_doc_path.get() {
                        let k_save = k_save_doc.clone();
                        let p_save = path.clone();
                        return view()
                            .w_full()
                            .py(px(tokens::SPACE_2))
                            .pl(px(tokens::SPACE_3))
                            .border_l(px(tokens::ACCENT_BAR))
                            .border_color(move || t.accent())
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        typography::subtitle(text(path))
                                            .number_of_lines(1)
                                            .text_color(move || t.accent()),
                                    )
                                    .child(
                                        button_ghost("close")
                                            .on_press(move || open_doc_path.set(None)),
                                    ),
                            )
                            .child(
                                textarea()
                                    .accessibility_label("Document editor")
                                    .rows(6)
                                    .value(move || Some(doc_draft.get()))
                                    .on_change(move |v: &SharedString| doc_draft.set(v.clone())),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .gap(px(tokens::SPACE_2))
                                    .child(button_primary("save").on_press(move || {
                                        let content = doc_draft.get_untracked();
                                        if k_save.vfs().write_text(&p_save, None, &content).is_ok()
                                        {
                                            play_sound(WpSound::Tap);
                                            trigger_haptic(WpHaptic::Success);
                                            cx.emit(OfficeAppEvent::DocumentSaved(p_save.clone()));
                                        }
                                    }))
                                    .child(button_secondary("save as").on_press(move || {
                                        file_save_shown.set(true);
                                    })),
                            )
                            .into_element();
                    }
                    view().into_element()
                }))
                .child({
                    let load_recent_dyn = load_recent.clone();
                    dynamic(move || {
                        let docs = office_docs.get();
                        view()
                            .w_full()
                            .flex_col()
                            .gap(px(tokens::SPACE_2))
                            .children(docs.into_iter().map({
                                let load_recent_item = load_recent_dyn.clone();
                                move |doc| {
                                    let p = doc.path.clone();
                                    let ld = load_recent_item.clone();
                            transition_colors(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label(doc.name.clone())
                                    .cursor_pointer()
                                    .w_full()
                                    .py(px(tokens::SPACE_2))
                                    .flex_row()
                                    .items_center()
                                    .gap(px(tokens::SPACE_3))
                                    .hover(|s| s.bg(move || t.foreground().opacity(0.05)))
                                    .on_press(move || ld(p.clone())),
                            )
                            .child(
                                icon(doc_icon_for_name(&doc.name))
                                    .size(px(24.0))
                                    .text_color(move || t.accent()),
                            )
                            .child(
                                view()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .flex_col()
                                    .child(
                                        typography::subtitle(text(doc.name))
                                            .text_color(move || t.foreground())
                                            .number_of_lines(1),
                                    )
                                    .child(
                                        typography::caption(text(format!(
                                            "{} · {}",
                                            doc.path,
                                            format_bytes(doc.size)
                                        )))
                                        .tabular_nums()
                                        .text_color(move || t.subtle())
                                        .number_of_lines(1),
                                    ),
                            )
                        }}))
                        .into_element()
                })}),
        ),
    );

    let k_places = kernel.clone();
    let places_panel = pivot_item().header("places").value("places").child(
        crate::foundation::drag_scroll::wp_scroll().flex_1().min_h(px(0.0)).scrollbar(false).child(
            view()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_3))
                .pb(px(tokens::SPACE_6))
                .child(
                    view()
                        .w_full()
                        .py(px(tokens::SPACE_2))
                        .flex_col()
                        .gap(px(tokens::SPACE_2))
                        .child(
                            typography::subtitle(text("Phone Storage (/Documents)"))
                                .text_color(move || t.foreground()),
                        )
                        .child(
                            typography::caption(text(
                                "Open an existing document or create a new Word or OneNote file.",
                            ))
                            .text_color(move || t.subtle()),
                        )
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .gap(px(tokens::SPACE_2))
                                .child(button_primary("open file picker").on_press(move || {
                                    file_open_shown.set(true);
                                }))
                                .child(button_secondary("new word doc").on_press(move || {
                                    let dest =
                                        k_places.vfs().unique_path("/Documents/Document.wdoc");
                                    let payload = serde_json::json!({
                                        "title": "New Document",
                                        "paragraphs": ["Created in Office Mobile."]
                                    })
                                    .to_string();
                                    if k_places
                                        .vfs()
                                        .write_text(
                                            &dest,
                                            Some("application/x-wp-document"),
                                            &payload,
                                        )
                                        .is_ok()
                                    {
                                        open_doc_path.set(Some(dest));
                                        doc_draft.set(payload.into());
                                        active_tab.set("recent".into());
                                    }
                                })),
                        ),
                ),
        ),
    );

    let k_note = kernel.clone();
    let onenote_panel = pivot_item().header("onenote").value("onenote").child(
        crate::foundation::drag_scroll::wp_scroll().flex_1().min_h(px(0.0)).scrollbar(false).child(
            view()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_3))
                .pb(px(tokens::SPACE_6))
                .child(
                    input()
                        .accessibility_label("Note title")
                        .placeholder("Note title...")
                        .value(move || Some(note_title.get()))
                        .on_change(move |v: &SharedString| note_title.set(v.clone())),
                )
                .child(
                    textarea()
                        .accessibility_label("Note text")
                        .rows(3)
                        .value(move || Some(note_body.get()))
                        .on_change(move |v: &SharedString| note_body.set(v.clone())),
                )
                .child(
                    ink_presenter()
                        .height(220.0)
                        .strokes(move || Some(ink_strokes.get()))
                        .on_strokes_change(move |s: &Vec<InkStroke>| ink_strokes.set(s.clone())),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            typography::caption(text(move || {
                                format!("{} ink strokes", ink_strokes.get().len())
                            }))
                            .tabular_nums()
                            .text_color(move || t.subtle()),
                        )
                        .child(button_primary("save note to /Documents").on_press(move || {
                            let title = note_title.get_untracked();
                            let slug: String = title
                                .chars()
                                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                                .collect();
                            let dest = k_note.vfs().unique_path(&format!("/Documents/{slug}.one"));
                            let json = serde_json::json!({
                                "title": title.as_ref(),
                                "notebook": "Personal",
                                "body": note_body.get_untracked().as_ref(),
                                "strokeCount": ink_strokes.get_untracked().len()
                            })
                            .to_string();
                            if k_note
                                .vfs()
                                .write_text(&dest, Some("application/x-wp-note"), &json)
                                .is_ok()
                            {
                                let _ = k_note.notify(
                                    NotificationItem::new("office", "OneNote saved", dest.clone())
                                        .icon(IconName::OfficeOnenote),
                                );
                                play_sound(WpSound::Tap);
                                trigger_haptic(WpHaptic::Success);
                                cx.emit(OfficeAppEvent::DocumentSaved(dest));
                            }
                        })),
                ),
        ),
    );

    let k_fop = kernel.clone();
    let k_fsp = kernel.clone();
    let load_fop = load_doc;

    view()
        .relative()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .child(
            pivot()
                .title("OFFICE")
                .active(move || Some(active_tab.get()))
                .on_change(move |v: &SharedString| active_tab.set(v.clone()))
                .child(recent_panel)
                .child(places_panel)
                .child(onenote_panel),
        )
        .child(
            file_open_picker()
                .open(move || Some(file_open_shown.get()))
                .start_dir(Some("/Documents".into()))
                .entries(move || {
                    let _ = ver.get();
                    vfs_to_picker_entries(&k_fop)
                })
                .on_open_change(move |o: &bool| file_open_shown.set(*o))
                .on_pick(move |picked: &Vec<PickerFileEntry>| {
                    file_open_shown.set(false);
                    if let Some(first) = picked.first() {
                        load_fop(first.path.clone());
                        active_tab.set("recent".into());
                    }
                })
                .on_cancel(move || file_open_shown.set(false)),
        )
        .child({
            let k_fsp_entries = k_fsp.clone();
            file_save_picker()
                .open(move || Some(file_save_shown.get()))
                .default_name(move || {
                    open_doc_path
                        .get()
                        .and_then(|p| {
                            p.rsplit('/')
                                .next()
                                .map(|s| SharedString::from(s.to_owned()))
                        })
                        .or_else(|| Some("Untitled.wdoc".into()))
                })
                .entries(move || {
                    let _ = ver.get();
                    vfs_to_picker_entries(&k_fsp_entries)
                })
                .on_open_change(move |o: &bool| file_save_shown.set(*o))
                .on_save(move |dest: &SharedString| {
                    file_save_shown.set(false);
                    let content = doc_draft.get_untracked();
                    if k_fsp.vfs().write_text(dest, None, &content).is_ok() {
                        open_doc_path.set(Some(dest.clone()));
                        cx.emit(OfficeAppEvent::DocumentSaved(dest.clone()));
                    }
                })
                .on_cancel(move || file_save_shown.set(false))
        })
}

/// Registers all 8 utility and productivity apps in `registry`.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<FilesApp>()
        .register::<StorageSenseApp>()
        .register::<BatterySaverApp>()
        .register::<CalculatorApp>()
        .register::<WeatherApp>()
        .register::<MapsApp>()
        .register::<BrowserApp>()
        .register::<OfficeApp>();
}
