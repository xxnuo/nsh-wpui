//! Built-in Windows Phone Photos Hub (`photos`) and Lumia Camera (`camera`) applications.

use std::collections::HashSet;

use nsh_core::prelude::*;

use crate::{
    foundation::{
        feedback::{WpHaptic, WpSound, play_sound, trigger_haptic},
        icons::{IconName, icon},
        motion::{press_tilt, transition_colors},
        typography,
    },
    kernel::{AppKernel, LiveTileUpdate, NotificationItem, active_kernel, use_app_kernel},
    theme::{Theme, WpAccent, scoped_theme},
    tokens,
    ui::{
        actions::{button_ghost, button_secondary},
        contract_pickers::{SharePayload, share_picker},
        shells::{app_bar_button, app_bar_menu_item, application_bar, panorama, panorama_section},
        wp_controls::{
            CameraCaptureResult, CameraLensFilter, CameraLensItem, CameraMode, camera_viewfinder,
            lens,
        },
    },
};

#[derive(Clone, Debug, PartialEq)]
struct PhotoEntry {
    path: SharedString,
    name: SharedString,
    album: SharedString,
    scene: SharedString,
    camera: SharedString,
    iso: SharedString,
    shutter: SharedString,
    accent: WpAccent,
}

fn parse_photo_field(raw: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}=");
    for part in raw.split(';') {
        let trimmed = part.trim();
        let cleaned = trimmed
            .strip_prefix("photo-metadata:")
            .or_else(|| trimmed.strip_prefix("screenshot-metadata:"))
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

fn photo_accent_for_path(path: &str) -> WpAccent {
    let sum: usize = path.bytes().map(|b| b as usize).sum();
    const PALETTE: &[WpAccent] = &[
        WpAccent::Cyan,
        WpAccent::Orange,
        WpAccent::Cobalt,
        WpAccent::Emerald,
        WpAccent::Magenta,
        WpAccent::Indigo,
        WpAccent::Teal,
    ];
    PALETTE[sum % PALETTE.len()]
}

fn load_vfs_photos(kernel: &AppKernel) -> Vec<PhotoEntry> {
    let vfs = kernel.vfs();
    let mut photos = Vec::new();
    let mut entries = vfs.walk("/Pictures");
    entries.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms));

    for entry in entries {
        let mime = entry.mime.to_ascii_lowercase();
        if !mime.starts_with("image/")
            && !entry.name.ends_with(".jpg")
            && !entry.name.ends_with(".png")
        {
            continue;
        }
        let raw = vfs.read_text(&entry.path).unwrap_or_default();
        let album = entry
            .parent
            .rsplit('/')
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or("Pictures")
            .to_owned()
            .into();
        let scene = parse_photo_field(&raw, "scene")
            .unwrap_or_else(|| entry.name.to_string())
            .into();
        let camera = parse_photo_field(&raw, "camera")
            .unwrap_or_else(|| "Lumia PureView".into())
            .into();
        let iso = parse_photo_field(&raw, "iso")
            .unwrap_or_else(|| "100".into())
            .into();
        let shutter = parse_photo_field(&raw, "shutter")
            .unwrap_or_else(|| "1/250".into())
            .into();

        photos.push(PhotoEntry {
            accent: photo_accent_for_path(&entry.path),
            path: entry.path,
            name: entry.name,
            album,
            scene,
            camera,
            iso,
            shutter,
        });
    }
    photos
}

fn photos_initial_section(tab: Option<&str>) -> u32 {
    match tab.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("albums") => 1,
        Some("favorites") => 2,
        _ => 0,
    }
}

/// Props for [`PhotosApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PhotosAppProps {
    /// Optional initial Panorama section (`"camera roll"`, `"albums"`, `"favorites"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`PhotosApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PhotosAppEvent {
    /// Emitted when the user chooses to open Lumia Camera.
    OpenCamera,
    /// Emitted when a photo is applied as Lock Screen or Start wallpaper.
    SetWallpaper {
        /// Target surface (`"lock"` or `"start"`).
        target: SharedString,
        /// VFS path of the selected photo.
        path: SharedString,
    },
}

/// Windows Phone Photos Hub (`id: "photos"`) with Camera Roll, Albums,
/// Favorites, EXIF detail viewer, `SharePicker` contract, and Lock/Start wallpaper assignment.
#[component]
pub fn PhotosApp(props: PhotosAppProps, cx: Scope<PhotosAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let ver = kernel.use_version();
    let t = scoped_theme();

    let active_section = signal(photos_initial_section(
        props.initial_tab.get_untracked().as_deref(),
    ));
    let selected_photo = signal(None::<SharedString>);
    let selected_album = signal(None::<SharedString>);
    let favorites = signal(HashSet::<SharedString>::from([SharedString::from(
        "/Pictures/Saved Pictures/Seattle_Skyline.jpg",
    )]));
    let share_open = signal(false);

    kernel.use_back_handler(move || {
        if share_open.get_untracked() {
            share_open.set(false);
            true
        } else if selected_photo.get_untracked().is_some() {
            selected_photo.set(None);
            true
        } else if selected_album.get_untracked().is_some() {
            selected_album.set(None);
            true
        } else {
            false
        }
    });

    let k_all = kernel.clone();
    let all_photos = computed(move || {
        let _ = ver.get();
        load_vfs_photos(&k_all)
    });

    let viewed_photo = computed(move || {
        let sel = selected_photo.get()?;
        all_photos.get().into_iter().find(|p| p.path == sel)
    });

    let render_photo_tile = move |photo: PhotoEntry, compact: bool| {
        let path_click = photo.path.clone();
        let accent_bg = {
            let c = Theme::dark(photo.accent).accent;
            AdaptiveColor::new(c, c)
        };
        let accent_fg = {
            let c = Theme::dark(photo.accent).on_accent;
            AdaptiveColor::new(c, c)
        };
        let h = if compact { 82.0 } else { 88.0 };
        transition_colors(
            view()
                .role(AccessibilityRole::Button)
                .label(photo.scene.clone())
                .cursor_pointer()
                .relative()
                .w_full()
                .h(px(h))
                .bg(accent_bg)
                .overflow_hidden()
                .flex_col()
                .justify_between()
                .p(px(tokens::SPACE_2))
                .hover(|s| s.border_color(move || t.contrast_bg()))
                .active(|s| press_tilt(s, || false))
                .on_press(move || {
                    play_sound(WpSound::Tap);
                    selected_photo.set(Some(path_click.clone()));
                }),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .child(icon(IconName::Image).size(px(22.0)).text_color(accent_fg))
                .child(
                    typography::caption(text(format!("ISO {}", photo.iso)))
                        .tabular_nums()
                        .text_color(accent_fg),
                ),
        )
        .child(
            view()
                .flex_col()
                .child(
                    typography::body(text(photo.scene))
                        .font_weight(FontWeight::SEMIBOLD)
                        .number_of_lines(1)
                        .text_color(accent_fg),
                )
                .child(
                    typography::caption(text(photo.album))
                        .number_of_lines(1)
                        .text_color(accent_fg),
                ),
        )
    };

    let k_cam = kernel.clone();
    let camera_roll_section = panorama_section().header("camera roll").child(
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
                        typography::caption(text(move || {
                            format!("{} photos", all_photos.get().len())
                        }))
                        .tabular_nums()
                        .text_color(move || t.subtle()),
                    )
                    .child(button_secondary("take photo").on_press(move || {
                        play_sound(WpSound::Tap);
                        let _ = k_cam.launch("camera", None);
                        cx.emit(PhotosAppEvent::OpenCamera);
                    })),
            )
            .child(dynamic(move || {
                let list = all_photos.get();
                if list.is_empty() {
                    return typography::body(text("no photos found in /Pictures"))
                        .text_color(move || t.subtle())
                        .into_element();
                }
                view()
                    .w_full()
                    .grid()
                    .grid_cols(4)
                    .gap(px(tokens::SPACE_1))
                    .children(
                        list.into_iter()
                            .map(|p| render_photo_tile(p, false).into_element())
                            .collect::<Vec<_>>(),
                    )
                    .into_element()
            })),
    );

    let albums_section = panorama_section().header("albums").child(dynamic(move || {
        let photos = all_photos.get();
        let filter_album = selected_album.get();

        if let Some(album_name) = filter_album {
            let matching: Vec<PhotoEntry> = photos
                .into_iter()
                .filter(|p| p.album == album_name)
                .collect();
            return view()
                .w_full()
                .flex_col()
                .gap(px(tokens::SPACE_3))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            typography::header(text(album_name.clone()))
                                .text_color(move || t.accent()),
                        )
                        .child(
                            button_ghost("all albums").on_press(move || selected_album.set(None)),
                        ),
                )
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(tokens::SPACE_2))
                        .children(
                            matching
                                .into_iter()
                                .map(|p| render_photo_tile(p, true).into_element())
                                .collect::<Vec<_>>(),
                        ),
                )
                .into_element();
        }

        let mut album_names: Vec<SharedString> = Vec::new();
        for p in &photos {
            if !album_names.contains(&p.album) {
                album_names.push(p.album.clone());
            }
        }
        view()
            .w_full()
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .children(album_names.into_iter().map(move |alb| {
                let count = photos.iter().filter(|p| p.album == alb).count();
                let alb_click = alb.clone();
                transition_colors(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(alb.clone())
                        .cursor_pointer()
                        .w_full()
                        .py(px(tokens::SPACE_2))
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .hover(|s| s.bg(move || t.foreground().opacity(0.05)))
                        .on_press(move || {
                            play_sound(WpSound::Tap);
                            selected_album.set(Some(alb_click.clone()));
                        }),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            view()
                                .size(px(46.0))
                                .bg(move || t.accent())
                                .items_center()
                                .justify_center()
                                .child(
                                    icon(IconName::Folder)
                                        .size(px(20.0))
                                        .text_color(move || t.on_accent()),
                                ),
                        )
                        .child(
                            view()
                                .flex_col()
                                .child(
                                    typography::subtitle(text(alb))
                                        .text_size(px(19.0))
                                        .text_color(move || t.foreground()),
                                )
                                .child(
                                    typography::caption(text(format!("{count} items")))
                                        .tabular_nums()
                                        .text_color(move || t.subtle()),
                                ),
                        ),
                )
                .into_element()
            }))
            .into_element()
    }));

    let favorites_section = panorama_section()
        .header("favorites")
        .child(dynamic(move || {
            let favs = favorites.get();
            let list: Vec<PhotoEntry> = all_photos
                .get()
                .into_iter()
                .filter(|p| favs.contains(&p.path))
                .collect();
            if list.is_empty() {
                return typography::body(text("tap the star on any photo to add favorites"))
                    .text_color(move || t.subtle())
                    .into_element();
            }
            view()
                .w_full()
                .flex_row()
                .flex_wrap()
                .gap(px(tokens::SPACE_2))
                .children(
                    list.into_iter()
                        .map(|p| render_photo_tile(p, true).into_element())
                        .collect::<Vec<_>>(),
                )
                .into_element()
        }));

    let k_lock = kernel.clone();
    let k_start = kernel.clone();
    let k_share = kernel.clone();

    view()
        .relative()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .child(
            panorama()
                .title("photos")
                .active(move || Some(active_section.get()))
                .on_change(move |idx: &u32| active_section.set(*idx))
                .child(camera_roll_section)
                .child(albums_section)
                .child(favorites_section),
        )
        // Full-pane Photo Viewer when a photo is tapped
        .child(dynamic(move || {
            let Some(photo) = viewed_photo.get() else {
                return None;
            };
            let p_fav = photo.path.clone();
            let p_lock = photo.path.clone();
            let p_start = photo.path.clone();
            let s_lock = photo.scene.clone();
            let s_start = photo.scene.clone();
            let is_fav = favorites.get().contains(&photo.path);
            let k_lock = k_lock.clone();
            let k_start = k_start.clone();
            let accent_bg = {
                let c = Theme::dark(photo.accent).accent;
                AdaptiveColor::new(c, c)
            };
            let accent_fg = {
                let c = Theme::dark(photo.accent).on_accent;
                AdaptiveColor::new(c, c)
            };
            Some(
                view()
                    .absolute()
                    .inset_0()
                    .z_index(20)
                    .bg(move || t.background())
                    .flex_col()
                    .child(
                        view()
                            .flex_1()
                            .min_h(px(0.0))
                            .p(px(tokens::SPACE_6))
                            .flex_col()
                            .gap(px(tokens::SPACE_3))
                            .child(
                                view()
                                    .flex_col()
                                    .child(
                                        typography::kicker(text(photo.album.clone()))
                                            .text_color(move || t.foreground()),
                                    )
                                    .child(
                                        typography::header(text(photo.scene.clone()))
                                            .text_color(move || t.foreground()),
                                    ),
                            )
                            .child(
                                view()
                                    .w_full()
                                    .flex_1()
                                    .min_h(px(160.0))
                                    .bg(accent_bg)
                                    .p(px(tokens::SPACE_4))
                                    .flex_col()
                                    .justify_between()
                                    .child(
                                        icon(IconName::Camera).size(px(48.0)).text_color(accent_fg),
                                    )
                                    .child(
                                        view()
                                            .flex_col()
                                            .gap(px(tokens::SPACE_1))
                                            .child(
                                                typography::title(text(photo.scene.clone()))
                                                    .text_color(accent_fg),
                                            )
                                            .child(
                                                typography::caption(text(format!(
                                                    "{} · ISO {} · {}",
                                                    photo.camera, photo.iso, photo.shutter
                                                )))
                                                .tabular_nums()
                                                .text_color(accent_fg),
                                            )
                                            .child(
                                                typography::caption(text(photo.path.clone()))
                                                    .text_color(accent_fg),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        application_bar()
                            .child(
                                app_bar_button()
                                    .icon(IconName::Share)
                                    .label("share")
                                    .on_press(move || {
                                        play_sound(WpSound::Tap);
                                        share_open.set(true);
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(IconName::Heart)
                                    .label(if is_fav { "unfavorite" } else { "favorite" })
                                    .on_press(move || {
                                        favorites.update(|set| {
                                            if !set.remove(&p_fav) {
                                                set.insert(p_fav.clone());
                                            }
                                        });
                                    }),
                            )
                            .child(
                                app_bar_button()
                                    .icon(IconName::Close)
                                    .label("close")
                                    .on_press(move || selected_photo.set(None)),
                            )
                            .child(
                                app_bar_menu_item()
                                    .label("set as lock screen")
                                    .on_press(move || {
                                        let p = p_lock.clone();
                                        k_lock.settings().update(|s| s.lock_wallpaper = p.clone());
                                        let _ = k_lock.notify(
                                            NotificationItem::new(
                                                "photos",
                                                "Lock screen updated",
                                                format!("Wallpaper set to {s_lock}"),
                                            )
                                            .icon(IconName::Lock),
                                        );
                                        trigger_haptic(WpHaptic::Success);
                                        cx.emit(PhotosAppEvent::SetWallpaper {
                                            target: "lock".into(),
                                            path: p,
                                        });
                                    }),
                            )
                            .child(
                                app_bar_menu_item()
                                    .label("set as start wallpaper")
                                    .on_press(move || {
                                        let p = p_start.clone();
                                        k_start
                                            .settings()
                                            .update(|s| s.start_background = Some(p.clone()));
                                        k_start.push_tile_update(
                                            "photos",
                                            LiveTileUpdate::new()
                                                .subtitle(format!("Start: {s_start}"))
                                                .back("Start wallpaper", s_start.clone())
                                                .mode("flip"),
                                        );
                                        let _ = k_start.notify(
                                            NotificationItem::new(
                                                "photos",
                                                "Start background updated",
                                                format!("Wallpaper set to {s_start}"),
                                            )
                                            .icon(IconName::Image),
                                        );
                                        trigger_haptic(WpHaptic::Success);
                                        cx.emit(PhotosAppEvent::SetWallpaper {
                                            target: "start".into(),
                                            path: p,
                                        });
                                    }),
                            ),
                    )
                    .into_element(),
            )
        }))
        .child(
            share_picker()
                .open(move || Some(share_open.get()))
                .payload(move || {
                    let mut payload = SharePayload::default();
                    if let Some(photo) = viewed_photo.get() {
                        payload.title = photo.scene;
                        payload.text = Some(SharedString::from(format!(
                            "{} · ISO {} · {}",
                            photo.camera, photo.iso, photo.shutter
                        )));
                        payload.url = Some(photo.path);
                        payload.mime = Some("image/jpeg".into());
                    }
                    payload
                })
                .on_open_change(move |o: &bool| share_open.set(*o))
                .on_share_app({
                    let k_share_app = k_share.clone();
                    move |target_id: &SharedString| {
                        share_open.set(false);
                        let title = viewed_photo
                            .get_untracked()
                            .map(|p| p.scene)
                            .unwrap_or_else(|| "Photo".into());
                        let _ = k_share_app.launch(target_id, Some(title));
                    }
                })
                .on_copy_text({
                    let k_share_copy = k_share.clone();
                    move || {
                        share_open.set(false);
                        let _ = k_share_copy.notify(
                            NotificationItem::new("photos", "Copied", "Photo link copied to clipboard")
                                .icon(IconName::Copy),
                        );
                    }
                })
                .on_save_to_device(move || {
                    share_open.set(false);
                    if let Some(photo) = viewed_photo.get_untracked() {
                        let dest = k_share
                            .vfs()
                            .unique_path(&format!("/Pictures/Saved Pictures/{}", photo.name));
                        let _ = k_share.vfs().copy_path(&photo.path, &dest);
                    }
                })
                .on_cancel(move || share_open.set(false)),
        )
}

/// Props for [`CameraApp`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CameraAppProps {
    /// Optional initial camera mode (`"photo"` or `"video"`).
    #[prop(default)]
    pub initial_tab: Prop<Option<SharedString>>,
}

/// Events emitted by [`CameraApp`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CameraAppEvent {
    /// Emitted when a captured photo or video clip is saved into the VFS.
    #[args(path)]
    PhotoSaved(SharedString),
    /// Emitted when the user opens the Camera Roll in Photos.
    OpenPhotos,
}

fn lens_filter_label(filter: CameraLensFilter) -> &'static str {
    match filter {
        CameraLensFilter::None => "Natural",
        CameraLensFilter::Mono => "Mono",
        CameraLensFilter::Sepia => "Sepia",
        CameraLensFilter::Vivid => "Vivid",
        CameraLensFilter::HighContrast => "High Contrast",
        CameraLensFilter::BingVision => "Bing Vision",
    }
}

/// Lumia PureView Camera application (`id: "camera"`) embedding [`CameraViewfinder`]
/// + [`Lens`] Pro dials, saving captures into `Vfs` `/Pictures/Camera Roll/`
/// and pushing Live Tile updates to `"photos"`.
#[component]
pub fn CameraApp(props: CameraAppProps, cx: Scope<CameraAppEvent>) -> impl IntoElement {
    let kernel = use_app_kernel().unwrap_or_else(active_kernel);
    let _ver = kernel.use_version();
    let t = scoped_theme();

    let default_mode = match props
        .initial_tab
        .get_untracked()
        .as_deref()
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("video") => CameraMode::Video,
        _ => CameraMode::Photo,
    };

    let active_lens_id = signal(Some(SharedString::from("pro")));
    let active_filter = signal(CameraLensFilter::None);
    let last_saved = signal(None::<SharedString>);
    let capture_seq = signal(1_u32);

    let lenses = vec![
        CameraLensItem::new("pro", "Lumia Pro", IconName::Camera, CameraLensFilter::None),
        CameraLensItem::new("mono", "Noir Mono", IconName::Eye, CameraLensFilter::Mono),
        CameraLensItem::new(
            "vivid",
            "Vivid",
            IconName::Sparkles,
            CameraLensFilter::Vivid,
        ),
        CameraLensItem::new("sepia", "Classic", IconName::Image, CameraLensFilter::Sepia),
        CameraLensItem::new(
            "vision",
            "Bing Vision",
            IconName::Search,
            CameraLensFilter::BingVision,
        ),
    ];

    let k_cap = kernel.clone();
    let k_roll = kernel.clone();

    view()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .bg(move || t.background())
        .text_color(move || t.foreground())
        .child(
            crate::foundation::drag_scroll::wp_scroll()
                .flex_1()
                .min_h(px(0.0))
                .scrollbar(false)
                .child(
                    view()
                        .w_full()
                        .px(px(tokens::SPACE_6))
                        .py(px(tokens::SPACE_3))
                        .flex_col()
                        .gap(px(tokens::SPACE_3))
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    view()
                                        .flex_col()
                                        .child(
                                            typography::kicker(text("LUMIA CAMERA"))
                                                .text_color(move || t.foreground()),
                                        )
                                        .child(
                                            typography::header(text("pureview pro"))
                                                .text_color(move || t.foreground()),
                                        ),
                                )
                                .child(button_ghost("camera roll").on_press(move || {
                                    let _ = k_roll.launch("photos", Some("camera roll".into()));
                                    cx.emit(CameraAppEvent::OpenPhotos);
                                })),
                        )
                        .child(
                            camera_viewfinder()
                                .default_mode(default_mode)
                                .default_pro_mode(true)
                                .lens(move || Some(active_filter.get()))
                                .lenses(lenses.clone())
                                .height(420.0)
                                .on_lens_change(move |filter: &CameraLensFilter| {
                                    active_filter.set(*filter);
                                })
                                .on_capture(move |res: &CameraCaptureResult| {
                                    play_sound(WpSound::Shutter);
                                    trigger_haptic(WpHaptic::Medium);
                                    let seq = capture_seq.get_untracked();
                                    capture_seq.set(seq + 1);
                                    let is_vid = res.mode == CameraMode::Video;
                                    let ext = if is_vid { "mp4" } else { "jpg" };
                                    let raw_path = format!(
                                        "/Pictures/Camera Roll/WP_2026_{seq:03}.{ext}"
                                    );
                                    let path = k_cap.vfs().unique_path(&raw_path);
                                    let mime = if is_vid { "video/mp4" } else { "image/jpeg" };
                                    let filter_name = lens_filter_label(res.filter);
                                    let meta = format!(
                                        "photo-metadata:scene=Lumia Shot {seq};camera=Lumia PureView;iso={};shutter={};ev={:.1};wb={};filter={filter_name}",
                                        res.iso, res.shutter_label, res.ev, res.wb
                                    );
                                    if k_cap.vfs().write_text(&path, Some(mime), &meta).is_ok() {
                                        last_saved.set(Some(path.clone()));
                                        let count = k_cap
                                            .vfs()
                                            .list("/Pictures/Camera Roll")
                                            .len() as u32;
                                        k_cap.push_tile_update(
                                            "photos",
                                            LiveTileUpdate::new()
                                                .count(count)
                                                .subtitle(format!("Latest: Lumia Shot {seq}"))
                                                .back(
                                                    "Camera Roll",
                                                    format!(
                                                        "Saved {filter_name} shot (ISO {}, {})",
                                                        res.iso, res.shutter_label
                                                    ),
                                                )
                                                .mode("flip"),
                                        );
                                        let _ = k_cap.notify(
                                            NotificationItem::new(
                                                "camera",
                                                "Photo saved",
                                                path.clone(),
                                            )
                                            .icon(IconName::Camera),
                                        );
                                        cx.emit(CameraAppEvent::PhotoSaved(path));
                                    }
                                })
                                .on_open_roll(move || {
                                    let _ = kernel.launch("photos", Some("camera roll".into()));
                                    cx.emit(CameraAppEvent::OpenPhotos);
                                }),
                        )
                        .child(
                            view()
                                .flex_col()
                                .gap(px(tokens::SPACE_1))
                                .child(
                                    typography::kicker(text("LUMIA LENSES"))
                                        .text_color(move || t.subtle()),
                                )
                                .child(
                                    lens()
                                        .items(lenses)
                                        .selected(move || active_lens_id.get())
                                        .on_select(move |item: &CameraLensItem| {
                                            active_lens_id.set(Some(item.id.clone()));
                                            active_filter.set(item.filter);
                                        }),
                                ),
                        )
                        .child(dynamic(move || {
                            last_saved.get().map(|path| {
                                view()
                                    .w_full()
                                    .pl(px(tokens::SPACE_3))
                                    .border_l(px(tokens::ACCENT_BAR))
                                    .border_color(move || t.accent())
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        typography::caption(text(format!("saved: {path}")))
                                            .text_color(move || t.foreground())
                                            .number_of_lines(1),
                                    )
                                    .into_element()
                            })
                        })),
                ),
        )
}

/// Registers [`PhotosApp`] and [`CameraApp`] in `registry`.
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<PhotosApp>().register::<CameraApp>();
}
