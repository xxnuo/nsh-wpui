//! Windows Phone (Metro & Modern UI) specialized controls and alignment tools:
//! - [`Map`], [`Pushpin`], and [`UserLocationMarker`]: Vector Metro map with
//!   `Road`/`Aerial`/`Dark`/`Transit` layers, WPToolkit `maptk:Pushpin` flag-spike
//!   markers, `maptk:UserLocationMarker` GPS accuracy halo + heading reticle,
//!   route polylines, panning, and zoom controls
//! - [`CameraViewfinder`] & [`Lens`]: Lumia Camera viewfinder with tap-to-focus,
//!   grid overlays, and interactive `canvas` concentric arc dials for Pro mode
//!   (`WB`, `Focus`, `ISO`, `Shutter`, `EV`)
//! - [`SemanticZoom`]: Two-state pinch/toggle zoom container with `Continuum` transitions
//! - [`MetroGridHelper`]: Official WP7/WP8 `25x25pt + 12pt` red alignment debug grid overlay.

use std::f32::consts::PI;

use nsh_core::{
    AccessibilityState, KeyEvent, PointerEvents, PressEvent, TouchEvent, TouchPhase, WheelEvent,
    canvas::{LineCap, LineJoin},
    element::{Painter, canvas, overlay},
    prelude::*,
};

use crate::{
    foundation::{
        drag_scroll::{claim_pointer, release_pointer, wp_scroll_x},
        feedback::{WpHaptic, trigger_haptic},
        icons::{IconName, icon},
        interaction::{attach_pinch_zoom, attach_wheel_step, touch_hit_slop, wheel_delta_points},
        motion::{VelocityTracker, continuum_in, play_motion, press_tilt, transition_colors},
        typography,
    },
    theme::{Theme, ThemeMode, WpAccent, WpThemeHandle, scoped_theme},
    tokens,
};

type CanvasColor = nsh_core::color::Hsla;

fn resolve_canvas_color(t: WpThemeHandle, ac: AdaptiveColor) -> CanvasColor {
    if t.mode() == ThemeMode::Dark {
        ac.dark
    } else {
        ac.light
    }
}

// ============================================================================
// Map (Metro Vector Map, Pushpins & Routes)
// ============================================================================

/// Geographic WGS-84 coordinate for [`Map`].
#[derive(Debug, Clone, Copy, PartialEq, JsObject)]
pub struct MapCoord {
    /// Latitude in decimal degrees (`-85.0..=85.0`).
    pub lat: f64,
    /// Longitude in decimal degrees (`-180.0..=180.0`).
    pub lon: f64,
}

impl Default for MapCoord {
    fn default() -> Self {
        Self {
            lat: 47.6062,
            lon: -122.3321,
        }
    }
}

impl MapCoord {
    /// Creates a new [`MapCoord`] at `(lat, lon)`.
    pub const fn new(lat: f64, lon: f64) -> Self {
        Self { lat, lon }
    }
}

/// Interactive pushpin marker placed on a [`Map`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MapPushpin {
    /// Unique pushpin identifier returned in `onPushpinPress`.
    pub id: SharedString,
    /// Short label rendered in the pushpin callout tag.
    pub label: SharedString,
    /// Marker latitude in decimal degrees.
    pub lat: f64,
    /// Marker longitude in decimal degrees.
    pub lon: f64,
    /// Optional Windows Phone accent override for this pin.
    pub accent: Option<WpAccent>,
    /// Optional icon glyph rendered inside the square pushpin tile.
    pub icon: Option<IconName>,
    /// Highlights the pushpin as currently selected.
    #[prop(default)]
    pub selected: bool,
}

impl MapPushpin {
    /// Creates a new [`MapPushpin`].
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        lat: f64,
        lon: f64,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            lat,
            lon,
            accent: None,
            icon: None,
            selected: false,
        }
    }
}

/// Polyline route rendered across ordered [`MapCoord`] waypoints on a [`Map`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct MapRoute {
    /// Ordered route vertices.
    pub points: Vec<MapCoord>,
    /// Optional route label.
    pub label: Option<SharedString>,
}

/// Cartographic presentation layer for [`Map`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum MapLayer {
    /// Clean Metro vector street map (default).
    #[default]
    Road,
    /// High-contrast aerial/satellite tonal rendering.
    Aerial,
    /// Midnight OLED dark navigation map.
    Dark,
    /// Transit-emphasized street map with Metro rail corridors.
    Transit,
}

impl MapLayer {
    fn next(self) -> Self {
        match self {
            Self::Road => Self::Transit,
            Self::Transit => Self::Aerial,
            Self::Aerial => Self::Dark,
            Self::Dark => Self::Road,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Road => "road",
            Self::Aerial => "aerial",
            Self::Dark => "dark",
            Self::Transit => "transit",
        }
    }
}

/// Props of [`Map`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MapProps {
    /// Controlled map center coordinate.
    pub center: Prop<Option<MapCoord>>,
    /// Initial center coordinate when uncontrolled (defaults to Seattle `(47.6062, -122.3321)`).
    #[prop(default)]
    pub default_center: Prop<MapCoord>,
    /// Controlled zoom level (`2.0..=18.0`).
    pub zoom: Prop<Option<f32>>,
    /// Initial zoom level when uncontrolled (default `12.0`).
    #[prop(default = 12.0)]
    pub default_zoom: Prop<f32>,
    /// Controlled map layer (`"road"`, `"aerial"`, `"dark"`, `"transit"`).
    pub layer: Prop<Option<MapLayer>>,
    /// Initial map layer when uncontrolled (default `"road"`).
    #[prop(default)]
    pub default_layer: Prop<MapLayer>,
    /// Pushpins overlaid on the map.
    #[prop(default)]
    pub pushpins: Prop<Vec<MapPushpin>>,
    /// Polyline routes drawn over the map grid.
    #[prop(default)]
    pub routes: Prop<Vec<MapRoute>>,
    /// Displays floating Metro zoom, layer, and locate buttons (default `true`).
    #[prop(default = true)]
    pub show_controls: Prop<bool>,
    /// Draws a Metro user-location reticle at the initial/default center (default `true`).
    #[prop(default = true)]
    pub show_user_location: Prop<bool>,
    /// Enables pointer/touch panning and wheel/pinch zooming (default `true`).
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// Map viewport height in points (default `320.0`).
    #[prop(default = 320.0)]
    pub height: Prop<f32>,
}

/// Events emitted by [`Map`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MapEvent {
    /// Emitted when the map center changes due to panning or locating.
    #[args(center)]
    CenterChange(MapCoord),
    /// Emitted when zoom level changes (`2.0..=18.0`).
    #[args(zoom)]
    ZoomChange(f32),
    /// Emitted when the user switches the cartographic layer.
    #[args(layer)]
    LayerChange(MapLayer),
    /// Emitted with the pushpin `id` when a pushpin marker is tapped.
    #[args(id)]
    PushpinPress(SharedString),
    /// Emitted with the tapped geographic coordinate when the map canvas is clicked.
    #[args(coord)]
    MapPress(MapCoord),
}

fn coord_to_screen(coord: MapCoord, center: MapCoord, zoom: f32, width: f32, height: f32) -> (f32, f32) {
    let scale = 256.0_f64 * 2.0_f64.powf(zoom as f64);
    let world_x = (coord.lon + 180.0) / 360.0 * scale;
    let center_x = (center.lon + 180.0) / 360.0 * scale;

    let lat_rad = coord.lat.clamp(-85.0, 85.0).to_radians();
    let center_rad = center.lat.clamp(-85.0, 85.0).to_radians();
    let world_y =
        (1.0 - (lat_rad.tan() + 1.0 / lat_rad.cos()).ln() / std::f64::consts::PI) / 2.0 * scale;
    let center_y =
        (1.0 - (center_rad.tan() + 1.0 / center_rad.cos()).ln() / std::f64::consts::PI) / 2.0
            * scale;

    (
        (width as f64 * 0.5 + (world_x - center_x)) as f32,
        (height as f64 * 0.5 + (world_y - center_y)) as f32,
    )
}

fn screen_to_coord(x: f32, y: f32, center: MapCoord, zoom: f32, width: f32, height: f32) -> MapCoord {
    let scale = 256.0_f64 * 2.0_f64.powf(zoom as f64);
    let center_x = (center.lon + 180.0) / 360.0 * scale;
    let center_rad = center.lat.clamp(-85.0, 85.0).to_radians();
    let center_y =
        (1.0 - (center_rad.tan() + 1.0 / center_rad.cos()).ln() / std::f64::consts::PI) / 2.0
            * scale;

    let wx = center_x + (x as f64 - width as f64 * 0.5);
    let wy = center_y + (y as f64 - height as f64 * 0.5);

    let lon = ((wx / scale) * 360.0 - 180.0).clamp(-180.0, 180.0);
    let n = std::f64::consts::PI * (1.0 - 2.0 * (wy / scale));
    let lat = n.sinh().atan().to_degrees().clamp(-85.0, 85.0);
    MapCoord { lat, lon }
}

fn map_circle_ctrl(
    t: WpThemeHandle,
    icon_name: IconName,
    label_str: &'static str,
    on_click: impl Fn() + 'static,
) -> View {
    transition_colors(
        view()
            .role(AccessibilityRole::Button)
            .label(label_str)
            .focusable(true)
            .cursor_pointer()
            .size(px(36.0))
            .rounded_full()
            .bg(move || t.chrome())
            .border(px(tokens::BORDER))
            .border_color(move || t.control_border())
            .text_color(move || t.foreground())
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
    .child(icon(icon_name).size(px(16.0)))
}

/// Windows Phone vector [`Map`] with `Road`/`Aerial`/`Dark`/`Transit` layers,
/// interactive `0px` square pushpins, polyline routes, scale bar, drag-panning,
/// and zoom/pinch controls.
#[component]
pub fn Map(props: MapProps, cx: Scope<MapEvent>) -> impl IntoElement {
    let t = scoped_theme();

    let own_center = signal(props.default_center.get_untracked());
    let own_zoom = signal(props.default_zoom.get_untracked().clamp(2.0, 18.0));
    let own_layer = signal(props.default_layer.get_untracked());
    let viewport = signal((360.0_f32, props.height.get_untracked().max(120.0)));

    let drag_last = signal(None::<(f32, f32)>);
    let drag_moved = signal(false);

    let active_center = computed(move || props.center.get().unwrap_or_else(|| own_center.get()));
    let active_zoom = computed(move || {
        props
            .zoom
            .get()
            .unwrap_or_else(|| own_zoom.get())
            .clamp(2.0, 18.0)
    });
    let active_layer = computed(move || props.layer.get().unwrap_or_else(|| own_layer.get()));

    let set_center = move |next: MapCoord| {
        let clamped = MapCoord {
            lat: next.lat.clamp(-85.0, 85.0),
            lon: ((next.lon + 180.0).rem_euclid(360.0)) - 180.0,
        };
        if props.center.get_untracked().is_none() {
            own_center.set(clamped);
        }
        cx.emit(MapEvent::CenterChange(clamped));
    };

    let set_zoom = move |next: f32| {
        let clamped = next.clamp(2.0, 18.0);
        if props.zoom.get_untracked().is_none() {
            own_zoom.set(clamped);
        }
        cx.emit(MapEvent::ZoomChange(clamped));
    };

    let set_layer = move |next: MapLayer| {
        if props.layer.get_untracked().is_none() {
            own_layer.set(next);
        }
        cx.emit(MapEvent::LayerChange(next));
    };

    let pan_by_pixels = move |dx: f32, dy: f32| {
        let (vw, vh) = viewport.get_untracked();
        let center = active_center.get_untracked();
        let zoom = active_zoom.get_untracked();
        let shifted = screen_to_coord(vw * 0.5 - dx, vh * 0.5 - dy, center, zoom, vw, vh);
        set_center(shifted);
    };

    let map_canvas = canvas(move || {
        let (vw, vh) = viewport.get();
        let center = active_center.get();
        let zoom = active_zoom.get();
        let layer = active_layer.get();

        let dark_palette = Theme::dark(WpAccent::Cyan);
        let light_palette = Theme::light(WpAccent::Cyan);
        let is_dark_theme = t.mode() == ThemeMode::Dark;

        let (land, block, water, arterial, minor, transit_c) = match layer {
            MapLayer::Dark => (
                dark_palette.background(),
                dark_palette.surface(),
                resolve_canvas_color(t, t.info().opacity(0.24)),
                dark_palette.chrome(),
                dark_palette.inset(),
                resolve_canvas_color(t, t.accent()),
            ),
            MapLayer::Aerial => (
                resolve_canvas_color(t, t.inset()),
                resolve_canvas_color(t, t.success().opacity(0.26)),
                resolve_canvas_color(t, t.info().opacity(0.35)),
                resolve_canvas_color(t, t.subtle().opacity(0.65)),
                resolve_canvas_color(t, t.border()),
                resolve_canvas_color(t, t.warning()),
            ),
            MapLayer::Transit => (
                if is_dark_theme {
                    dark_palette.surface()
                } else {
                    light_palette.surface()
                },
                resolve_canvas_color(t, t.inset()),
                resolve_canvas_color(t, t.info().opacity(0.28)),
                resolve_canvas_color(t, t.subtle().opacity(0.45)),
                resolve_canvas_color(t, t.border()),
                resolve_canvas_color(t, t.accent()),
            ),
            MapLayer::Road => (
                if is_dark_theme {
                    dark_palette.surface()
                } else {
                    light_palette.background()
                },
                resolve_canvas_color(t, t.inset()),
                resolve_canvas_color(t, t.info().opacity(0.25)),
                resolve_canvas_color(t, t.warning().opacity(0.65)),
                resolve_canvas_color(t, t.border()),
                resolve_canvas_color(t, t.accent()),
            ),
        };

        let mut p = Painter::new()
            .fill_color(land)
            .fill_rect(px(0.0), px(0.0), px(vw), px(vh));

        // Project world-anchored grid blocks & roads around the current viewport
        let step_deg = 0.01_f64 * (2.0_f64.powf((12.0 - zoom as f64).clamp(-4.0, 6.0)));
        let top_left = screen_to_coord(0.0, 0.0, center, zoom, vw, vh);
        let bot_right = screen_to_coord(vw, vh, center, zoom, vw, vh);
        let lat_min = bot_right.lat.min(top_left.lat);
        let lat_max = bot_right.lat.max(top_left.lat);
        let lon_min = top_left.lon.min(bot_right.lon);
        let lon_max = top_left.lon.max(bot_right.lon);

        let start_lat_idx = (lat_min / step_deg).floor() as i64 - 1;
        let end_lat_idx = (lat_max / step_deg).ceil() as i64 + 1;
        let start_lon_idx = (lon_min / step_deg).floor() as i64 - 1;
        let end_lon_idx = (lon_max / step_deg).ceil() as i64 + 1;

        // Limit iterations so extreme zoom-outs stay instant
        let lat_span = (end_lat_idx - start_lat_idx).clamp(0, 24);
        let lon_span = (end_lon_idx - start_lon_idx).clamp(0, 24);

        for i in 0..lat_span {
            let lat0 = (start_lat_idx + i) as f64 * step_deg;
            let lat1 = lat0 + step_deg * 0.72;
            for j in 0..lon_span {
                let lon0 = (start_lon_idx + j) as f64 * step_deg;
                let lon1 = lon0 + step_deg * 0.72;
                let (x0, y1) = coord_to_screen(MapCoord::new(lat0, lon0), center, zoom, vw, vh);
                let (x1, y0) = coord_to_screen(MapCoord::new(lat1, lon1), center, zoom, vw, vh);
                let hash = ((start_lat_idx + i).wrapping_mul(31) ^ (start_lon_idx + j)).abs();
                let tile_c = if hash % 7 == 0 { water } else { block };
                p = p
                    .fill_color(tile_c)
                    .fill_rect(px(x0), px(y0), px((x1 - x0).max(2.0)), px((y1 - y0).max(2.0)));
            }
        }

        // Minor street grid
        p = p.stroke_color(minor).line_width(1.0);
        for i in 0..=lat_span {
            let lat = (start_lat_idx + i) as f64 * step_deg;
            let (ax, ay) = coord_to_screen(MapCoord::new(lat, lon_min), center, zoom, vw, vh);
            let (bx, by) = coord_to_screen(MapCoord::new(lat, lon_max), center, zoom, vw, vh);
            p = p.begin_path().move_to(px(ax), px(ay)).line_to(px(bx), px(by)).stroke();
        }
        for j in 0..=lon_span {
            let lon = (start_lon_idx + j) as f64 * step_deg;
            let (ax, ay) = coord_to_screen(MapCoord::new(lat_min, lon), center, zoom, vw, vh);
            let (bx, by) = coord_to_screen(MapCoord::new(lat_max, lon), center, zoom, vw, vh);
            p = p.begin_path().move_to(px(ax), px(ay)).line_to(px(bx), px(by)).stroke();
        }

        // Major arterial roads
        p = p.stroke_color(arterial).line_width(2.5);
        for i in 0..=lat_span {
            if (start_lat_idx + i) % 3 == 0 {
                let lat = (start_lat_idx + i) as f64 * step_deg;
                let (ax, ay) = coord_to_screen(MapCoord::new(lat, lon_min), center, zoom, vw, vh);
                let (bx, by) = coord_to_screen(MapCoord::new(lat, lon_max), center, zoom, vw, vh);
                p = p.begin_path().move_to(px(ax), px(ay)).line_to(px(bx), px(by)).stroke();
            }
        }
        for j in 0..=lon_span {
            if (start_lon_idx + j) % 3 == 0 {
                let lon = (start_lon_idx + j) as f64 * step_deg;
                let (ax, ay) = coord_to_screen(MapCoord::new(lat_min, lon), center, zoom, vw, vh);
                let (bx, by) = coord_to_screen(MapCoord::new(lat_max, lon), center, zoom, vw, vh);
                p = p.begin_path().move_to(px(ax), px(ay)).line_to(px(bx), px(by)).stroke();
            }
        }

        // Transit rail overlay in Transit mode
        if layer == MapLayer::Transit {
            let def = props.default_center.get();
            let (sx, sy) = coord_to_screen(
                MapCoord::new(def.lat - step_deg * 2.0, def.lon - step_deg * 2.0),
                center,
                zoom,
                vw,
                vh,
            );
            let (ex, ey) = coord_to_screen(
                MapCoord::new(def.lat + step_deg * 2.0, def.lon + step_deg * 2.0),
                center,
                zoom,
                vw,
                vh,
            );
            p = p
                .stroke_color(transit_c)
                .line_width(3.0)
                .begin_path()
                .move_to(px(sx), px(sy))
                .line_to(px(ex), px(ey))
                .stroke();
        }

        // User routes
        let route_c = resolve_canvas_color(t, t.accent());
        for route in props.routes.get() {
            if route.points.len() >= 2 {
                p = p
                    .stroke_color(route_c)
                    .line_width(4.0)
                    .line_cap(LineCap::Round)
                    .line_join(LineJoin::Round)
                    .begin_path();
                for (idx, pt) in route.points.iter().enumerate() {
                    let (rx, ry) = coord_to_screen(*pt, center, zoom, vw, vh);
                    if idx == 0 {
                        p = p.move_to(px(rx), px(ry));
                    } else {
                        p = p.line_to(px(rx), px(ry));
                    }
                }
                p = p.stroke();
            }
        }

        // User location beacon
        if props.show_user_location.get() {
            let (ux, uy) = coord_to_screen(props.default_center.get(), center, zoom, vw, vh);
            let halo = resolve_canvas_color(t, t.accent().opacity(0.28));
            let core = resolve_canvas_color(t, t.accent());
            let ring = resolve_canvas_color(t, t.on_accent());
            p = p
                .fill_color(halo)
                .begin_path()
                .arc(px(ux), px(uy), px(14.0), 0.0, std::f32::consts::TAU)
                .fill()
                .fill_color(core)
                .begin_path()
                .arc(px(ux), px(uy), px(6.0), 0.0, std::f32::consts::TAU)
                .fill()
                .stroke_color(ring)
                .line_width(2.0)
                .begin_path()
                .arc(px(ux), px(uy), px(6.0), 0.0, std::f32::consts::TAU)
                .stroke();
        }

        // Scale bar (bottom-left)
        let fg = resolve_canvas_color(t, t.foreground());
        p = p
            .stroke_color(fg)
            .line_width(2.0)
            .begin_path()
            .move_to(px(14.0), px(vh - 18.0))
            .line_to(px(14.0), px(vh - 12.0))
            .line_to(px(74.0), px(vh - 12.0))
            .line_to(px(74.0), px(vh - 18.0))
            .stroke();

        p.finish()
    })
    .size_full();

    let pushpin_overlay = view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::BoxNone)
        .child(dynamic(move || {
            let (vw, vh) = viewport.get();
            let center = active_center.get();
            let zoom = active_zoom.get();
            let pins = props.pushpins.get();
            view()
                .size_full()
                .pointer_events(PointerEvents::BoxNone)
                .children(
                    pins.into_iter()
                        .map(move |pin| {
                            let (px_x, px_y) = coord_to_screen(
                                MapCoord::new(pin.lat, pin.lon),
                                center,
                                zoom,
                                vw,
                                vh,
                            );
                            let pin_id = pin.id.clone();
                            let pin_lbl = pin.label.clone();
                            let selected = pin.selected;
                            let pin_bg = move || match pin.accent {
                                Some(a) => {
                                    let h = Theme::dark(a).accent;
                                    AdaptiveColor::new(h, h)
                                }
                                None => t.accent(),
                            };
                            let pin_fg = move || match pin.accent {
                                Some(a) => {
                                    let h = Theme::dark(a).on_accent;
                                    AdaptiveColor::new(h, h)
                                }
                                None => t.on_accent(),
                            };
                            view()
                                .role(AccessibilityRole::Button)
                                .label(pin_lbl.clone())
                                .focusable(true)
                                .cursor_pointer()
                                .hit_slop(touch_hit_slop(32.0, 32.0))
                                .absolute()
                                .left(px(px_x))
                                .top(px(px_y - 40.0))
                                .flex_col()
                                .items_start()
                                .active(|s| press_tilt(s, || false))
                                .on_press(move || {
                                    cx.emit(MapEvent::PushpinPress(pin_id.clone()));
                                })
                                .child(
                                    view()
                                        .min_w(px(29.0))
                                        .min_h(px(28.0))
                                        .px(px(7.0))
                                        .py(px(3.0))
                                        .bg(pin_bg)
                                        .border(px(if selected { 2.0 } else { 1.0 }))
                                        .border_color(move || {
                                            if selected {
                                                t.control_border()
                                            } else {
                                                t.background()
                                            }
                                        })
                                        .flex_row()
                                        .items_center()
                                        .gap(px(4.0))
                                        .child(
                                            icon(pin.icon.unwrap_or(IconName::Pin))
                                                .size(px(12.0))
                                                .text_color(pin_fg),
                                        )
                                        .child(
                                            typography::caption(text(pin_lbl))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(pin_fg),
                                        ),
                                )
                                .child(
                                    // Authentic WP8 maptk:Pushpin 12x12 bottom-left triangle spike
                                    view()
                                        .mt(px(-1.0))
                                        .size(px(12.0))
                                        .child(
                                            canvas(move || {
                                                let fill = resolve_canvas_color(t, pin_bg());
                                                Painter::new()
                                                    .fill_color(fill)
                                                    .begin_path()
                                                    .move_to(px(0.0), px(0.0))
                                                    .line_to(px(12.0), px(0.0))
                                                    .line_to(px(0.0), px(12.0))
                                                    .close_path()
                                                    .fill()
                                                    .finish()
                                            })
                                            .size_full(),
                                        ),
                                )
                                .into_element()
                        })
                        .collect::<Vec<_>>(),
                )
                .into_element()
        }));

    let controls_overlay = when(
        move || props.show_controls.get(),
        move || {
            view()
                .absolute()
                .right(px(tokens::SPACE_3))
                .bottom(px(tokens::SPACE_3))
                .flex_col()
                .gap(px(tokens::SPACE_2))
                .child(map_circle_ctrl(
                    t,
                    IconName::Plus,
                    "Zoom in",
                    move || set_zoom(active_zoom.get_untracked() + 1.0),
                ))
                .child(map_circle_ctrl(
                    t,
                    IconName::Minus,
                    "Zoom out",
                    move || set_zoom(active_zoom.get_untracked() - 1.0),
                ))
                .child(map_circle_ctrl(
                    t,
                    IconName::Layers,
                    "Switch map layer",
                    move || set_layer(active_layer.get_untracked().next()),
                ))
                .child(map_circle_ctrl(
                    t,
                    IconName::Location,
                    "Center on user location",
                    move || set_center(props.default_center.get_untracked()),
                ))
        },
    );

    let pan_tracker = VelocityTracker::new();
    let last_tap = stored(None::<(f64, f32, f32)>);

    let map_surface = attach_pinch_zoom(
        view()
            .size_full()
            .cursor(Cursor::Grab)
            .on_touch(move |ev: &TouchEvent| {
                if !props.interactive.get_untracked() {
                    return;
                }
                if let Some(pt) = ev.points.first() {
                    match ev.phase {
                        TouchPhase::Start => {
                            claim_pointer(pt.id);
                            pan_tracker.reset();
                            pan_tracker.push(pt.location.x.0, pt.location.y.0, ev.timestamp);
                            drag_last.set(Some((pt.location.x.0, pt.location.y.0)));
                            drag_moved.set(false);
                        }
                        TouchPhase::Move => {
                            if let Some((lx, ly)) = drag_last.get_untracked() {
                                let dx = pt.location.x.0 - lx;
                                let dy = pt.location.y.0 - ly;
                                pan_tracker.push(pt.location.x.0, pt.location.y.0, ev.timestamp);
                                if dx.abs() + dy.abs() > 2.0 {
                                    drag_moved.set(true);
                                    drag_last.set(Some((pt.location.x.0, pt.location.y.0)));
                                    pan_by_pixels(dx, dy);
                                }
                            }
                        }
                        TouchPhase::End => {
                            release_pointer(pt.id);
                            let was_dragging = drag_last.get_untracked().is_some();
                            drag_last.set(None);
                            if was_dragging && drag_moved.get_untracked() {
                                let (vx, vy) = pan_tracker.velocity();
                                if vx.hypot(vy) > 180.0 {
                                    pan_by_pixels(
                                        (vx * 0.14).clamp(-160.0, 160.0),
                                        (vy * 0.14).clamp(-160.0, 160.0),
                                    );
                                }
                            } else if was_dragging && !drag_moved.get_untracked() {
                                let now_ms = ev.timestamp;
                                let (tx, ty) = (pt.location.x.0, pt.location.y.0);
                                if let Some((prev_ms, px0, py0)) = last_tap.get()
                                    && (now_ms - prev_ms).abs() < 320.0
                                    && (tx - px0).hypot(ty - py0) < 28.0
                                {
                                    last_tap.replace(None);
                                    trigger_haptic(WpHaptic::Light);
                                    set_zoom(active_zoom.get_untracked() + 1.0);
                                } else {
                                    last_tap.replace(Some((now_ms, tx, ty)));
                                    let (vw, vh) = viewport.get_untracked();
                                    let c = screen_to_coord(
                                        tx,
                                        ty,
                                        active_center.get_untracked(),
                                        active_zoom.get_untracked(),
                                        vw,
                                        vh,
                                    );
                                    cx.emit(MapEvent::MapPress(c));
                                }
                            }
                        }
                        TouchPhase::Cancel => {
                            release_pointer(pt.id);
                            drag_last.set(None);
                        }
                    }
                }
            })
            .on_wheel(move |ev: &WheelEvent| {
                if !props.interactive.get_untracked() {
                    return;
                }
                let (_, dy) = wheel_delta_points(ev);
                if dy.abs() > 0.01 {
                    let step = if dy < 0.0 { 0.5 } else { -0.5 };
                    set_zoom(active_zoom.get_untracked() + step);
                }
            }),
        move |scale_factor| {
            if !props.interactive.get_untracked() {
                return;
            }
            let delta_z = scale_factor.log2() * 2.0;
            if delta_z.abs() > 0.02 {
                set_zoom(active_zoom.get_untracked() + delta_z);
            }
        },
    )
    .child(map_canvas);

    view()
        .relative()
        .w_full()
        .h(move || px(props.height.get().max(120.0)))
        .focusable(move || props.interactive.get())
        .overflow_hidden()
        .border_2()
        .border_color(move || t.border())
        .bg(move || t.surface())
        .on_layout(move |b: &Bounds<Points>| {
            viewport.set((b.size.width.0.max(1.0), b.size.height.0.max(1.0)));
        })
        .on_key_down(move |ev: &KeyEvent| {
            if !props.interactive.get_untracked() {
                return;
            }
            match ev.key.as_str() {
                "ArrowLeft" => pan_by_pixels(48.0, 0.0),
                "ArrowRight" => pan_by_pixels(-48.0, 0.0),
                "ArrowUp" => pan_by_pixels(0.0, 48.0),
                "ArrowDown" => pan_by_pixels(0.0, -48.0),
                "+" | "=" => set_zoom(active_zoom.get_untracked() + 0.5),
                "-" | "_" => set_zoom(active_zoom.get_untracked() - 0.5),
                "0" => set_center(props.default_center.get_untracked()),
                _ => {}
            }
        })
        .child(map_surface)
        .child(pushpin_overlay)
        .child(
            // Top-left layer + coordinate status pill
            view()
                .absolute()
                .left(px(tokens::SPACE_2))
                .top(px(tokens::SPACE_2))
                .px(px(tokens::SPACE_2))
                .py(px(2.0))
                .bg(move || t.chrome().opacity(0.9))
                .border_1()
                .border_color(move || t.border())
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_2))
                .child(icon(IconName::Map).size(px(12.0)).text_color(move || t.accent()))
                .child(
                    typography::caption(text(move || {
                        let c = active_center.get();
                        format!(
                            "{} · {:.3}, {:.3} · z{:.0}",
                            active_layer.get().label(),
                            c.lat,
                            c.lon,
                            active_zoom.get()
                        )
                    }))
                    .tabular_nums()
                    .text_color(move || t.foreground()),
                ),
        )
        .child(controls_overlay)
}

/// Creates a [`Map`] element (alias for [`map`]).
pub fn wp_map() -> MapElement {
    map()
}

// ============================================================================
// Pushpin (Microsoft.Phone.Maps.Toolkit.Pushpin)
// ============================================================================

/// Props of [`Pushpin`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PushpinProps {
    /// Primary label text rendered inside the Metro pushpin flag box.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Optional secondary sublabel displayed beneath `label`.
    pub sublabel: Prop<Option<SharedString>>,
    /// Uses `PhoneAccentBrush` fill instead of Metro chrome/black when `true` (default `false`).
    #[prop(default)]
    pub use_accent: Prop<bool>,
    /// Optional custom content rendered inside the pushpin flag box.
    pub children: Prop<Children>,
}

/// Events emitted by [`Pushpin`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PushpinEvent {
    /// User tapped the pushpin marker.
    Clicked,
}

/// Windows Phone Toolkit Maps `Pushpin` (`Microsoft.Phone.Maps.Toolkit.Pushpin`):
/// standalone Metro map flag marker with a sharp black/chrome or accent content
/// box and an authentic `12x12` bottom-left triangular pointer spike (`Points="0,0 12,0 0,12"`).
#[component]
pub fn Pushpin(props: PushpinProps, cx: Scope<PushpinEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let has_children = !props.children.get_untracked().is_empty();

    let box_bg = move || {
        if props.use_accent.get() {
            t.accent()
        } else {
            t.chrome()
        }
    };
    let box_fg = move || {
        if props.use_accent.get() {
            t.on_accent()
        } else {
            t.foreground()
        }
    };

    view()
        .role(AccessibilityRole::Button)
        .label(move || {
            let lbl = props.label.get();
            if lbl.is_empty() {
                SharedString::from("Pushpin")
            } else {
                lbl
            }
        })
        .focusable(true)
        .cursor_pointer()
        .hit_slop(touch_hit_slop(32.0, 32.0))
        .self_start()
        .flex_col()
        .items_start()
        .active(|s| press_tilt(s, || false))
        .on_press(move || cx.emit(PushpinEvent::Clicked))
        .child(
            view()
                .min_w(px(29.0))
                .min_h(px(31.0))
                .px(px(8.0))
                .py(px(4.0))
                .bg(box_bg)
                .border_1()
                .border_color(move || {
                    if props.use_accent.get() {
                        t.accent()
                    } else {
                        t.border()
                    }
                })
                .flex_col()
                .justify_center()
                .gap(px(1.0))
                .child(when(
                    move || !props.label.get().is_empty(),
                    move || {
                        typography::body(text(move || props.label.get()))
                            .font_weight(FontWeight::SEMIBOLD)
                            .number_of_lines(1)
                            .text_color(box_fg)
                    },
                ))
                .child(dynamic(move || {
                    props
                        .sublabel
                        .get()
                        .filter(|s| !s.is_empty())
                        .map(|sub| {
                            typography::caption(text(sub))
                                .number_of_lines(1)
                                .text_color(move || {
                                    if props.use_accent.get() {
                                        t.on_accent().opacity(0.85)
                                    } else {
                                        t.subtle()
                                    }
                                })
                                .into_element()
                        })
                }))
                .child(when(
                    move || has_children,
                    move || view().child(props.children.clone()),
                )),
        )
        .child(
            // Authentic WPToolkit WP8 Generic.xaml bottom-left pointer spike (Margin="0,-1,0,0", Points="0,0 12,0 0,12")
            view()
                .mt(px(-1.0))
                .size(px(12.0))
                .child(
                    canvas(move || {
                        let fill = resolve_canvas_color(t, box_bg());
                        Painter::new()
                            .fill_color(fill)
                            .begin_path()
                            .move_to(px(0.0), px(0.0))
                            .line_to(px(12.0), px(0.0))
                            .line_to(px(0.0), px(12.0))
                            .close_path()
                            .fill()
                            .finish()
                    })
                    .size_full(),
                ),
        )
}

// ============================================================================
// UserLocationMarker (Microsoft.Phone.Maps.Toolkit.UserLocationMarker)
// ============================================================================

/// Props of [`UserLocationMarker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UserLocationMarkerProps {
    /// Radius in points of the translucent GPS accuracy halo ring (default `28.0`).
    #[prop(default = 28.0)]
    pub accuracy_px: Prop<f32>,
    /// Optional compass heading in degrees (`0.0` = North, clockwise) for the directional beam.
    pub heading: Prop<Option<f32>>,
    /// Optional accessible label describing the marker (defaults to `"User location"`).
    pub label: Prop<Option<SharedString>>,
}

/// Windows Phone Toolkit Maps `UserLocationMarker`
/// (`Microsoft.Phone.Maps.Toolkit.UserLocationMarker`): standalone GPS location
/// indicator featuring a translucent accent accuracy halo ring, optional heading
/// cone, and the classic WP8 diamond chrome bezel with crisp Metro accent core.
#[component]
pub fn UserLocationMarker(
    props: UserLocationMarkerProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let total_size = computed(move || (props.accuracy_px.get().clamp(18.0, 240.0) * 2.0) + 4.0);

    view()
        .role(AccessibilityRole::Image)
        .label(move || {
            props
                .label
                .get()
                .unwrap_or_else(|| SharedString::from("User location"))
        })
        .w(move || px(total_size.get()))
        .h(move || px(total_size.get()))
        .child(
            canvas(move || {
                let radius = props.accuracy_px.get().clamp(18.0, 240.0);
                let size = radius * 2.0 + 4.0;
                let cx = size * 0.5;
                let cy = size * 0.5;

                let halo_fill = resolve_canvas_color(t, t.accent().opacity(0.18));
                let halo_stroke = resolve_canvas_color(t, t.accent().opacity(0.55));
                let beam_fill = resolve_canvas_color(t, t.accent().opacity(0.36));
                let diamond_fill = resolve_canvas_color(t, t.chrome());
                let diamond_stroke = resolve_canvas_color(t, t.subtle());
                let core_fill = resolve_canvas_color(t, t.accent());
                let core_ring = resolve_canvas_color(t, t.on_accent());

                let mut p = Painter::new()
                    // Translucent GPS accuracy halo ring
                    .fill_color(halo_fill)
                    .begin_path()
                    .arc(px(cx), px(cy), px(radius), 0.0, std::f32::consts::TAU)
                    .fill()
                    .stroke_color(halo_stroke)
                    .line_width(1.25)
                    .begin_path()
                    .arc(px(cx), px(cy), px(radius), 0.0, std::f32::consts::TAU)
                    .stroke();

                // Optional directional heading wedge (0 deg = North = -PI/2)
                if let Some(deg) = props.heading.get() {
                    let center_rad = (deg - 90.0).to_radians();
                    let spread = 24.0_f32.to_radians();
                    let beam_r = (radius * 0.86).max(16.0);
                    let a0 = center_rad - spread;
                    let a1 = center_rad + spread;
                    p = p
                        .fill_color(beam_fill)
                        .begin_path()
                        .move_to(px(cx), px(cy))
                        .line_to(px(cx + beam_r * a0.cos()), px(cy + beam_r * a0.sin()))
                        .arc(px(cx), px(cy), px(beam_r), a0, a1)
                        .close_path()
                        .fill();
                }

                // Authentic WP8 Generic.xaml diamond bezel (34x34 scaled to 28x28)
                let d = 14.0_f32;
                p = p
                    .fill_color(diamond_fill)
                    .stroke_color(diamond_stroke)
                    .line_width(1.25)
                    .begin_path()
                    .move_to(px(cx), px(cy - d))
                    .line_to(px(cx + d), px(cy))
                    .line_to(px(cx), px(cy + d))
                    .line_to(px(cx - d), px(cy))
                    .close_path()
                    .fill()
                    .begin_path()
                    .move_to(px(cx), px(cy - d))
                    .line_to(px(cx + d), px(cy))
                    .line_to(px(cx), px(cy + d))
                    .line_to(px(cx - d), px(cy))
                    .close_path()
                    .stroke();

                // Crisp Metro accent center dot (14px diameter, matching Generic.xaml Ellipse)
                p = p
                    .fill_color(core_fill)
                    .begin_path()
                    .arc(px(cx), px(cy), px(7.0), 0.0, std::f32::consts::TAU)
                    .fill()
                    .stroke_color(core_ring)
                    .line_width(1.5)
                    .begin_path()
                    .arc(px(cx), px(cy), px(7.0), 0.0, std::f32::consts::TAU)
                    .stroke();

                p.finish()
            })
            .size_full(),
        )
}

// ============================================================================
// CameraViewfinder & Lens (Lumia Pro Camera Arc Dials)
// ============================================================================

/// Composition grid overlay for [`CameraViewfinder`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum CameraGridMode {
    /// No composition grid (default).
    #[default]
    None,
    /// Rule-of-thirds 3x3 guide lines.
    Thirds,
    /// Golden ratio (`0.382 / 0.618`) guide lines.
    Golden,
    /// Center alignment crosshair.
    Crosshair,
}

impl CameraGridMode {
    fn next(self) -> Self {
        match self {
            Self::None => Self::Thirds,
            Self::Thirds => Self::Golden,
            Self::Golden => Self::Crosshair,
            Self::Crosshair => Self::None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::None => "grid off",
            Self::Thirds => "thirds",
            Self::Golden => "golden",
            Self::Crosshair => "crosshair",
        }
    }
}

/// Camera flash mode for [`CameraViewfinder`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum CameraFlashMode {
    /// Flash disabled (default).
    #[default]
    Off,
    /// Automatic flash metering.
    Auto,
    /// Flash always enabled.
    On,
}

impl CameraFlashMode {
    fn next(self) -> Self {
        match self {
            Self::Off => Self::Auto,
            Self::Auto => Self::On,
            Self::On => Self::Off,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Off => "flash off",
            Self::Auto => "flash auto",
            Self::On => "flash on",
        }
    }
}

/// Capture mode for [`CameraViewfinder`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum CameraMode {
    /// Still photograph capture (default).
    #[default]
    Photo,
    /// Video clip recording.
    Video,
}

/// Physical camera sensor facing for [`CameraViewfinder`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum CameraFacing {
    /// Rear PureView sensor (default).
    #[default]
    Back,
    /// Front-facing selfie sensor.
    Front,
}

/// Lumia Lens / Bing Vision color and processing filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum CameraLensFilter {
    /// Natural unprocessed sensor view (default).
    #[default]
    None,
    /// Monochrome high-tonal black & white lens.
    Mono,
    /// Warm vintage sepia lens.
    Sepia,
    /// Saturated vivid Lumia color profile.
    Vivid,
    /// High-contrast Metro graphic look.
    HighContrast,
    /// Bing Vision scan overlay with live OCR/QR reticle.
    BingVision,
}

/// Descriptor for a Lumia camera [`Lens`] item.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct CameraLensItem {
    /// Unique lens identifier.
    pub id: SharedString,
    /// Display name (e.g. `"Lumia Pro"`, `"Bing Vision"`, `"Mono"`).
    pub name: SharedString,
    /// Optional short lens description.
    pub description: Option<SharedString>,
    /// Official Windows Phone icon displayed in the lens strip.
    pub icon: IconName,
    /// Filter profile applied when selected.
    #[prop(default)]
    pub filter: CameraLensFilter,
}

impl Default for CameraLensItem {
    fn default() -> Self {
        Self {
            id: SharedString::from("default"),
            name: SharedString::from("Camera"),
            description: None,
            icon: IconName::Camera,
            filter: CameraLensFilter::None,
        }
    }
}

impl CameraLensItem {
    /// Creates a new [`CameraLensItem`].
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        icon: IconName,
        filter: CameraLensFilter,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: None,
            icon,
            filter,
        }
    }
}

/// Metadata snapshot emitted by [`CameraViewfinderEvent::Capture`].
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct CameraCaptureResult {
    /// Capture mode (`"photo"` or `"video"`).
    #[prop(default)]
    pub mode: CameraMode,
    /// Active lens filter at capture time.
    #[prop(default)]
    pub filter: CameraLensFilter,
    /// Selected ISO sensitivity (`100..=3200`).
    pub iso: u32,
    /// Formatted shutter speed string (e.g. `"1/125"`, `"1s"`).
    pub shutter_label: SharedString,
    /// Exposure compensation (`-2.0..=+2.0`).
    pub ev: f32,
    /// Focus mode (`"auto"`, `"macro"`, `"infinity"`).
    pub focus_mode: SharedString,
    /// White balance preset (`"auto"`, `"daylight"`, `"cloudy"`, `"tungsten"`).
    pub wb: SharedString,
    /// Active flash mode.
    #[prop(default)]
    pub flash: CameraFlashMode,
    /// Active camera facing.
    #[prop(default)]
    pub facing: CameraFacing,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProDialParam {
    Wb,
    Focus,
    Iso,
    Shutter,
    Ev,
}

impl ProDialParam {
    const ALL: [ProDialParam; 5] = [
        ProDialParam::Wb,
        ProDialParam::Focus,
        ProDialParam::Iso,
        ProDialParam::Shutter,
        ProDialParam::Ev,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Wb => "WB",
            Self::Focus => "FOCUS",
            Self::Iso => "ISO",
            Self::Shutter => "SHUTTER",
            Self::Ev => "EV",
        }
    }
}

const WB_OPTIONS: [&str; 4] = ["auto", "daylight", "cloudy", "tungsten"];
const FOCUS_OPTIONS: [&str; 3] = ["auto", "macro", "infinity"];
const ISO_OPTIONS: [u32; 6] = [100, 200, 400, 800, 1600, 3200];
const SHUTTER_OPTIONS: [&str; 7] = ["1/4000", "1/1000", "1/250", "1/125", "1/30", "1/4", "4s"];
const EV_OPTIONS: [f32; 9] = [-2.0, -1.5, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5, 2.0];

fn default_lenses() -> Vec<CameraLensItem> {
    vec![
        CameraLensItem::new("pro", "Lumia Pro", IconName::Camera, CameraLensFilter::None),
        CameraLensItem::new("mono", "Noir Mono", IconName::Eye, CameraLensFilter::Mono),
        CameraLensItem::new("vivid", "Vivid", IconName::Sparkles, CameraLensFilter::Vivid),
        CameraLensItem::new("sepia", "Classic", IconName::Image, CameraLensFilter::Sepia),
        CameraLensItem::new("vision", "Bing Vision", IconName::Search, CameraLensFilter::BingVision),
    ]
}

/// Props of [`Lens`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LensProps {
    /// Available camera lens items.
    #[prop(default)]
    pub items: Prop<Vec<CameraLensItem>>,
    /// Controlled selected lens ID.
    pub selected: Prop<Option<SharedString>>,
    /// Initial selected lens ID when uncontrolled.
    pub default_selected: Prop<Option<SharedString>>,
}

/// Events emitted by [`Lens`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LensEvent {
    /// Emitted when the user picks a Lumia lens item.
    #[args(item)]
    Select(CameraLensItem),
}

/// Horizontal Metro Lumia Lens selector strip (`CameraLensItem` tiles).
#[component]
pub fn Lens(props: LensProps, cx: Scope<LensEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let own_selected = signal(props.default_selected.get_untracked());
    let current_selected =
        computed(move || props.selected.get().or_else(|| own_selected.get()));

    wp_scroll_x()
        .scrollbar(false)
        .w_full()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(tokens::SPACE_2))
                .py(px(tokens::SPACE_1))
                .child(dynamic(move || {
                    let items = props.items.get();
                    let list = if items.is_empty() {
                        default_lenses()
                    } else {
                        items
                    };
                    let sel = current_selected.get();
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_2))
                        .children(
                            list.into_iter()
                                .map(move |item| {
                                    let is_sel = sel.as_deref() == Some(item.id.as_ref());
                                    let item_click = item.clone();
                                    let item_name = item.name.clone();
                                    transition_colors(
                                        view()
                                            .role(AccessibilityRole::Button)
                                            .label(item_name.clone())
                                            .accessibility_state(move || AccessibilityState {
                                                selected: is_sel,
                                                ..AccessibilityState::default()
                                            })
                                            .focusable(true)
                                            .cursor_pointer()
                                            .px(px(tokens::SPACE_3))
                                            .h(px(36.0))
                                            .border(px(tokens::BORDER))
                                            .border_color(move || {
                                                if is_sel {
                                                    t.accent()
                                                } else {
                                                    t.border()
                                                }
                                            })
                                            .bg(move || {
                                                if is_sel {
                                                    t.accent()
                                                } else {
                                                    t.chrome()
                                                }
                                            })
                                            .flex_row()
                                            .items_center()
                                            .gap(px(tokens::SPACE_2))
                                            .active(|s| press_tilt(s, || false))
                                            .on_press(move || {
                                                if props.selected.get_untracked().is_none() {
                                                    own_selected
                                                        .set(Some(item_click.id.clone()));
                                                }
                                                cx.emit(LensEvent::Select(item_click.clone()));
                                            }),
                                    )
                                    .child(icon(item.icon).size(px(14.0)).text_color(move || {
                                        if is_sel {
                                            t.on_accent()
                                        } else {
                                            t.foreground()
                                        }
                                    }))
                                    .child(
                                        typography::caption(text(item_name))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(move || {
                                                if is_sel {
                                                    t.on_accent()
                                                } else {
                                                    t.foreground()
                                                }
                                            }),
                                    )
                                    .into_element()
                                })
                                .collect::<Vec<_>>(),
                        )
                        .into_element()
                })),
        )
}

/// Props of [`CameraViewfinder`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CameraViewfinderProps {
    /// Controlled capture mode (`"photo"` or `"video"`).
    pub mode: Prop<Option<CameraMode>>,
    /// Initial capture mode when uncontrolled (default `"photo"`).
    #[prop(default)]
    pub default_mode: Prop<CameraMode>,
    /// Controlled sensor facing (`"back"` or `"front"`).
    pub facing: Prop<Option<CameraFacing>>,
    /// Initial sensor facing when uncontrolled (default `"back"`).
    #[prop(default)]
    pub default_facing: Prop<CameraFacing>,
    /// Controlled flash mode (`"off"`, `"auto"`, `"on"`).
    pub flash: Prop<Option<CameraFlashMode>>,
    /// Initial flash mode when uncontrolled (default `"off"`).
    #[prop(default)]
    pub default_flash: Prop<CameraFlashMode>,
    /// Controlled composition grid (`"none"`, `"thirds"`, `"golden"`, `"crosshair"`).
    pub grid: Prop<Option<CameraGridMode>>,
    /// Initial composition grid when uncontrolled (default `"none"`).
    #[prop(default)]
    pub default_grid: Prop<CameraGridMode>,
    /// Self-timer countdown duration (`0`, `3`, or `10` seconds).
    #[prop(default)]
    pub timer_seconds: Prop<u32>,
    /// Controlled lens filter profile.
    pub lens: Prop<Option<CameraLensFilter>>,
    /// Controlled Lumia Pro manual dial bar visibility.
    pub pro_mode: Prop<Option<bool>>,
    /// Initial Lumia Pro mode state when uncontrolled (default `true`).
    #[prop(default = true)]
    pub default_pro_mode: Prop<bool>,
    /// Controlled video recording state.
    pub recording: Prop<Option<bool>>,
    /// Custom Lumia Lenses displayed in the integrated lens strip.
    #[prop(default)]
    pub lenses: Prop<Vec<CameraLensItem>>,
    /// Viewfinder total height in points (default `420.0`).
    #[prop(default = 420.0)]
    pub height: Prop<f32>,
}

/// Events emitted by [`CameraViewfinder`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CameraViewfinderEvent {
    /// Emitted when a photo is captured or a video clip is snapped.
    #[args(result)]
    Capture(CameraCaptureResult),
    /// Emitted when video recording starts or stops.
    #[args(recording)]
    RecordingChange(bool),
    /// Emitted when switching between Photo and Video modes.
    #[args(mode)]
    ModeChange(CameraMode),
    /// Emitted when the active lens filter changes.
    #[args(filter)]
    LensChange(CameraLensFilter),
    /// Emitted when the user taps the viewfinder to set focus coordinates.
    FocusPoint {
        /// Normalized horizontal coordinate (`0.0..=1.0`).
        x: f32,
        /// Normalized vertical coordinate (`0.0..=1.0`).
        y: f32,
    },
    /// Emitted when the user taps the Camera Roll thumbnail.
    OpenRoll,
}

/// Lumia Camera viewfinder featuring composition grids, tap-to-focus reticle,
/// Lumia [`Lens`] switcher, and interactive `canvas`-rendered concentric semi-circular
/// Pro arc dials (`WB`, `Focus`, `ISO`, `Shutter`, `EV`).
#[component]
pub fn CameraViewfinder(
    props: CameraViewfinderProps,
    cx: Scope<CameraViewfinderEvent>,
) -> impl IntoElement {
    let t = scoped_theme();

    let own_mode = signal(props.default_mode.get_untracked());
    let own_facing = signal(props.default_facing.get_untracked());
    let own_flash = signal(props.default_flash.get_untracked());
    let own_grid = signal(props.default_grid.get_untracked());
    let own_lens = signal(CameraLensFilter::None);
    let own_pro = signal(props.default_pro_mode.get_untracked());
    let own_recording = signal(false);
    let own_timer = signal(props.timer_seconds.get_untracked());

    effect(move || {
        own_timer.set(props.timer_seconds.get());
    });

    // Pro camera manual indices
    let wb_idx = signal(0_usize);
    let focus_idx = signal(0_usize);
    let iso_idx = signal(1_usize); // 200
    let shutter_idx = signal(3_usize); // 1/125
    let ev_idx = signal(4_usize); // 0.0
    let active_dial = signal(None::<ProDialParam>);

    let focus_pt = signal((0.5_f32, 0.5_f32));
    let focus_flash = signal(false);
    let shutter_flash = signal(false);
    let lens_tray_open = signal(false);
    let viewfinder_size = signal((360.0_f32, 280.0_f32));
    let dial_size = signal((320.0_f32, 110.0_f32));
    let digital_zoom = signal(1.0_f32);

    let active_mode = computed(move || props.mode.get().unwrap_or_else(|| own_mode.get()));
    let active_facing = computed(move || props.facing.get().unwrap_or_else(|| own_facing.get()));
    let active_flash = computed(move || props.flash.get().unwrap_or_else(|| own_flash.get()));
    let active_grid = computed(move || props.grid.get().unwrap_or_else(|| own_grid.get()));
    let active_lens = computed(move || props.lens.get().unwrap_or_else(|| own_lens.get()));
    let is_pro = computed(move || props.pro_mode.get().unwrap_or_else(|| own_pro.get()));
    let is_recording =
        computed(move || props.recording.get().unwrap_or_else(|| own_recording.get()));

    let param_value_label = move |param: ProDialParam| -> SharedString {
        match param {
            ProDialParam::Wb => SharedString::from(WB_OPTIONS[wb_idx.get()]),
            ProDialParam::Focus => SharedString::from(FOCUS_OPTIONS[focus_idx.get()]),
            ProDialParam::Iso => SharedString::from(format!("{}", ISO_OPTIONS[iso_idx.get()])),
            ProDialParam::Shutter => SharedString::from(SHUTTER_OPTIONS[shutter_idx.get()]),
            ProDialParam::Ev => {
                let ev = EV_OPTIONS[ev_idx.get()];
                if ev > 0.0 {
                    SharedString::from(format!("+{ev:.1}"))
                } else {
                    SharedString::from(format!("{ev:.1}"))
                }
            }
        }
    };

    let step_param = move |param: ProDialParam, delta: isize| match param {
        ProDialParam::Wb => {
            let next = (wb_idx.get_untracked() as isize + delta)
                .clamp(0, (WB_OPTIONS.len() - 1) as isize) as usize;
            wb_idx.set(next);
        }
        ProDialParam::Focus => {
            let next = (focus_idx.get_untracked() as isize + delta)
                .clamp(0, (FOCUS_OPTIONS.len() - 1) as isize) as usize;
            focus_idx.set(next);
        }
        ProDialParam::Iso => {
            let next = (iso_idx.get_untracked() as isize + delta)
                .clamp(0, (ISO_OPTIONS.len() - 1) as isize) as usize;
            iso_idx.set(next);
        }
        ProDialParam::Shutter => {
            let next = (shutter_idx.get_untracked() as isize + delta)
                .clamp(0, (SHUTTER_OPTIONS.len() - 1) as isize) as usize;
            shutter_idx.set(next);
        }
        ProDialParam::Ev => {
            let next = (ev_idx.get_untracked() as isize + delta)
                .clamp(0, (EV_OPTIONS.len() - 1) as isize) as usize;
            ev_idx.set(next);
        }
    };

    let set_param_fraction = move |param: ProDialParam, frac: f32| {
        let f = frac.clamp(0.0, 1.0);
        match param {
            ProDialParam::Wb => wb_idx.set(((f * (WB_OPTIONS.len() - 1) as f32).round()) as usize),
            ProDialParam::Focus => {
                focus_idx.set(((f * (FOCUS_OPTIONS.len() - 1) as f32).round()) as usize)
            }
            ProDialParam::Iso => {
                iso_idx.set(((f * (ISO_OPTIONS.len() - 1) as f32).round()) as usize)
            }
            ProDialParam::Shutter => {
                shutter_idx.set(((f * (SHUTTER_OPTIONS.len() - 1) as f32).round()) as usize)
            }
            ProDialParam::Ev => ev_idx.set(((f * (EV_OPTIONS.len() - 1) as f32).round()) as usize),
        }
    };

    let param_fraction = move |param: ProDialParam| -> (usize, usize) {
        match param {
            ProDialParam::Wb => (wb_idx.get(), WB_OPTIONS.len()),
            ProDialParam::Focus => (focus_idx.get(), FOCUS_OPTIONS.len()),
            ProDialParam::Iso => (iso_idx.get(), ISO_OPTIONS.len()),
            ProDialParam::Shutter => (shutter_idx.get(), SHUTTER_OPTIONS.len()),
            ProDialParam::Ev => (ev_idx.get(), EV_OPTIONS.len()),
        }
    };

    let trigger_shutter = move || {
        let mode = active_mode.get_untracked();
        if mode == CameraMode::Video {
            let next_rec = !is_recording.get_untracked();
            if props.recording.get_untracked().is_none() {
                own_recording.set(next_rec);
            }
            cx.emit(CameraViewfinderEvent::RecordingChange(next_rec));
            if !next_rec {
                cx.emit(CameraViewfinderEvent::Capture(CameraCaptureResult {
                    mode,
                    filter: active_lens.get_untracked(),
                    iso: ISO_OPTIONS[iso_idx.get_untracked()],
                    shutter_label: SharedString::from(SHUTTER_OPTIONS[shutter_idx.get_untracked()]),
                    ev: EV_OPTIONS[ev_idx.get_untracked()],
                    focus_mode: SharedString::from(FOCUS_OPTIONS[focus_idx.get_untracked()]),
                    wb: SharedString::from(WB_OPTIONS[wb_idx.get_untracked()]),
                    flash: active_flash.get_untracked(),
                    facing: active_facing.get_untracked(),
                }));
            }
        } else {
            shutter_flash.set(true);
            if try_os().is_some() {
                set_timeout(std::time::Duration::from_millis(120), move || {
                    shutter_flash.set(false);
                });
            } else {
                shutter_flash.set(false);
            }
            cx.emit(CameraViewfinderEvent::Capture(CameraCaptureResult {
                mode,
                filter: active_lens.get_untracked(),
                iso: ISO_OPTIONS[iso_idx.get_untracked()],
                shutter_label: SharedString::from(SHUTTER_OPTIONS[shutter_idx.get_untracked()]),
                ev: EV_OPTIONS[ev_idx.get_untracked()],
                focus_mode: SharedString::from(FOCUS_OPTIONS[focus_idx.get_untracked()]),
                wb: SharedString::from(WB_OPTIONS[wb_idx.get_untracked()]),
                flash: active_flash.get_untracked(),
                facing: active_facing.get_untracked(),
            }));
        }
    };

    let viewfinder_canvas = canvas(move || {
        let (vw, vh) = viewfinder_size.get();
        let filter = active_lens.get();
        let grid = active_grid.get();
        let facing = active_facing.get();
        let ev = EV_OPTIONS[ev_idx.get()];
        let (fx, fy) = focus_pt.get();
        let focusing = focus_flash.get();
        let flashing = shutter_flash.get();

        let ev_alpha = (0.55 + ev * 0.14).clamp(0.18, 0.95);
        let dark_base = Theme::dark(WpAccent::Cyan);
        let sky_c = match filter {
            CameraLensFilter::Mono => resolve_canvas_color(t, t.inset().opacity(ev_alpha)),
            CameraLensFilter::Sepia => resolve_canvas_color(t, t.warning().opacity(0.28 * ev_alpha)),
            CameraLensFilter::Vivid => resolve_canvas_color(t, t.accent().opacity(0.45 * ev_alpha)),
            CameraLensFilter::HighContrast => dark_base.background(),
            CameraLensFilter::BingVision => resolve_canvas_color(t, t.info().opacity(0.35 * ev_alpha)),
            CameraLensFilter::None => resolve_canvas_color(t, t.surface().opacity(ev_alpha)),
        };
        let horizon_c = match filter {
            CameraLensFilter::Mono => resolve_canvas_color(t, t.dim().opacity(0.55)),
            CameraLensFilter::Sepia => resolve_canvas_color(t, t.warning().opacity(0.42)),
            CameraLensFilter::Vivid => resolve_canvas_color(t, t.success().opacity(0.42)),
            CameraLensFilter::HighContrast => resolve_canvas_color(t, t.contrast_bg().opacity(0.22)),
            CameraLensFilter::BingVision | CameraLensFilter::None => {
                resolve_canvas_color(t, t.chrome().opacity(0.85))
            }
        };

        let mut p = Painter::new()
            .fill_color(dark_base.background())
            .fill_rect(px(0.0), px(0.0), px(vw), px(vh))
            .fill_color(sky_c)
            .fill_rect(px(0.0), px(0.0), px(vw), px(vh * 0.62))
            .fill_color(horizon_c)
            .fill_rect(px(0.0), px(vh * 0.62), px(vw), px(vh * 0.38));

        // Stylized subject silhouette (PureView landscape or front-cam portrait framing)
        let accent_c = resolve_canvas_color(t, t.accent());
        let subtle_c = resolve_canvas_color(t, t.subtle().opacity(0.5));
        if facing == CameraFacing::Front {
            p = p
                .stroke_color(subtle_c)
                .line_width(2.0)
                .begin_path()
                .arc(px(vw * 0.5), px(vh * 0.42), px(42.0), 0.0, std::f32::consts::TAU)
                .stroke()
                .begin_path()
                .arc(px(vw * 0.5), px(vh * 0.85), px(72.0), PI, std::f32::consts::TAU)
                .stroke();
        } else {
            p = p
                .fill_color(subtle_c)
                .begin_path()
                .move_to(px(vw * 0.12), px(vh * 0.62))
                .line_to(px(vw * 0.36), px(vh * 0.30))
                .line_to(px(vw * 0.58), px(vh * 0.62))
                .close_path()
                .fill()
                .begin_path()
                .move_to(px(vw * 0.44), px(vh * 0.62))
                .line_to(px(vw * 0.68), px(vh * 0.24))
                .line_to(px(vw * 0.90), px(vh * 0.62))
                .close_path()
                .fill();
        }

        // Grid overlays
        let grid_c = resolve_canvas_color(t, t.foreground().opacity(0.32));
        p = p.stroke_color(grid_c).line_width(1.0);
        match grid {
            CameraGridMode::None => {}
            CameraGridMode::Thirds => {
                for frac in [1.0_f32 / 3.0, 2.0 / 3.0] {
                    p = p
                        .begin_path()
                        .move_to(px(vw * frac), px(0.0))
                        .line_to(px(vw * frac), px(vh))
                        .move_to(px(0.0), px(vh * frac))
                        .line_to(px(vw), px(vh * frac))
                        .stroke();
                }
            }
            CameraGridMode::Golden => {
                for frac in [0.382_f32, 0.618] {
                    p = p
                        .begin_path()
                        .move_to(px(vw * frac), px(0.0))
                        .line_to(px(vw * frac), px(vh))
                        .move_to(px(0.0), px(vh * frac))
                        .line_to(px(vw), px(vh * frac))
                        .stroke();
                }
            }
            CameraGridMode::Crosshair => {
                p = p
                    .begin_path()
                    .move_to(px(vw * 0.5 - 24.0), px(vh * 0.5))
                    .line_to(px(vw * 0.5 + 24.0), px(vh * 0.5))
                    .move_to(px(vw * 0.5), px(vh * 0.5 - 24.0))
                    .line_to(px(vw * 0.5), px(vh * 0.5 + 24.0))
                    .stroke();
            }
        }

        // Bing Vision scan brackets
        if filter == CameraLensFilter::BingVision {
            let bw = 110.0_f32;
            let bh = 72.0_f32;
            let bx = vw * 0.5 - bw * 0.5;
            let by = vh * 0.5 - bh * 0.5;
            p = p
                .stroke_color(accent_c)
                .line_width(2.0)
                .stroke_rect(bounds(point(px(bx), px(by)), size(px(bw), px(bh))));
        }

        // Tap-to-focus 2px square reticle
        let rx = (fx * vw - 22.0).clamp(4.0, (vw - 48.0).max(4.0));
        let ry = (fy * vh - 22.0).clamp(4.0, (vh - 48.0).max(4.0));
        let ret_c = if focusing {
            resolve_canvas_color(t, t.success())
        } else {
            accent_c
        };
        p = p
            .stroke_color(ret_c)
            .line_width(2.0)
            .stroke_rect(bounds(point(px(rx), px(ry)), size(px(44.0), px(44.0))));

        if flashing {
            p = p
                .fill_color(resolve_canvas_color(t, t.contrast_bg().opacity(0.65)))
                .fill_rect(px(0.0), px(0.0), px(vw), px(vh));
        }

        p.finish()
    })
    .size_full();

    // Lumia Pro Camera concentric semi-circular arc dial
    let arc_dial_overlay = when(
        move || is_pro.get() && active_dial.get().is_some(),
        move || {
            let param = active_dial.get().unwrap_or(ProDialParam::Iso);
            let (cur_idx, total) = param_fraction(param);
            view()
                .w_full()
                .p(px(tokens::SPACE_2))
                .bg(move || t.chrome().opacity(0.94))
                .border_t_1()
                .border_color(move || t.border())
                .flex_col()
                .gap(px(tokens::SPACE_1))
                .child(
                    view()
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            typography::kicker(text(format!(
                                "{} · {}",
                                param.title(),
                                param_value_label(param)
                            )))
                            .text_color(move || t.accent()),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_1))
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label("Decrease parameter")
                                        .focusable(true)
                                        .cursor_pointer()
                                        .size(px(28.0))
                                        .border_1()
                                        .border_color(move || t.control_border())
                                        .flex_row()
                                        .items_center()
                                        .justify_center()
                                        .on_press(move || step_param(param, -1))
                                        .child(
                                            icon(IconName::Minus)
                                                .size(px(12.0))
                                                .text_color(move || t.foreground()),
                                        ),
                                )
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label("Increase parameter")
                                        .focusable(true)
                                        .cursor_pointer()
                                        .size(px(28.0))
                                        .border_1()
                                        .border_color(move || t.control_border())
                                        .flex_row()
                                        .items_center()
                                        .justify_center()
                                        .on_press(move || step_param(param, 1))
                                        .child(
                                            icon(IconName::Plus)
                                                .size(px(12.0))
                                                .text_color(move || t.foreground()),
                                        ),
                                )
                                .child(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label("Close arc dial")
                                        .focusable(true)
                                        .cursor_pointer()
                                        .size(px(28.0))
                                        .flex_row()
                                        .items_center()
                                        .justify_center()
                                        .on_press(move || active_dial.set(None))
                                        .child(
                                            icon(IconName::Close)
                                                .size(px(12.0))
                                                .text_color(move || t.subtle()),
                                        ),
                                ),
                        ),
                )
                .child(
                    attach_wheel_step(
                        view()
                            .w_full()
                            .h(px(92.0))
                            .focusable(true)
                            .cursor_pointer()
                            .on_layout(move |b: &Bounds<Points>| {
                                dial_size.set((b.size.width.0.max(1.0), b.size.height.0.max(1.0)));
                            })
                            .on_key_down(move |ev: &KeyEvent| match ev.key.as_str() {
                                "ArrowLeft" | "ArrowDown" => {
                                    trigger_haptic(WpHaptic::Selection);
                                    step_param(param, -1);
                                }
                                "ArrowRight" | "ArrowUp" => {
                                    trigger_haptic(WpHaptic::Selection);
                                    step_param(param, 1);
                                }
                                "Escape" => active_dial.set(None),
                                _ => {}
                            })
                            .on_touch(move |ev: &TouchEvent| {
                                if let Some(pt) = ev.points.first() {
                                    let (dw, _) = dial_size.get_untracked();
                                    match ev.phase {
                                        TouchPhase::Start => {
                                            claim_pointer(pt.id);
                                            set_param_fraction(param, pt.location.x.0 / dw);
                                        }
                                        TouchPhase::Move => {
                                            set_param_fraction(param, pt.location.x.0 / dw);
                                        }
                                        TouchPhase::End | TouchPhase::Cancel => {
                                            release_pointer(pt.id);
                                        }
                                    }
                                }
                            }),
                        true,
                        move |dir| {
                            trigger_haptic(WpHaptic::Selection);
                            step_param(param, dir as isize);
                        },
                    )
                    .child(
                            canvas(move || {
                                let (dw, dh) = dial_size.get();
                                let cx_arc = dw * 0.5;
                                let cy_arc = dh + 36.0;
                                let radius = (dh + 18.0).min(dw * 0.44);
                                let start_ang = PI + 0.35;
                                let end_ang = std::f32::consts::TAU - 0.35;
                                let frac = if total > 1 {
                                    cur_idx as f32 / (total - 1) as f32
                                } else {
                                    0.0
                                };
                                let active_ang = start_ang + (end_ang - start_ang) * frac;

                                let track_c = resolve_canvas_color(t, t.dim());
                                let accent_c = resolve_canvas_color(t, t.accent());
                                let knob_c = resolve_canvas_color(t, t.contrast_bg());

                                let mut p = Painter::new()
                                    .stroke_color(track_c)
                                    .line_width(2.0)
                                    .begin_path()
                                    .arc(px(cx_arc), px(cy_arc), px(radius), start_ang, end_ang)
                                    .stroke()
                                    .stroke_color(track_c.opacity(0.45))
                                    .line_width(1.0)
                                    .begin_path()
                                    .arc(
                                        px(cx_arc),
                                        px(cy_arc),
                                        px((radius - 14.0).max(16.0)),
                                        start_ang,
                                        end_ang,
                                    )
                                    .stroke()
                                    .stroke_color(accent_c)
                                    .line_width(3.5)
                                    .begin_path()
                                    .arc(px(cx_arc), px(cy_arc), px(radius), start_ang, active_ang)
                                    .stroke();

                                // Tick marks around the semi-circular arc
                                for i in 0..total {
                                    let tf = if total > 1 {
                                        i as f32 / (total - 1) as f32
                                    } else {
                                        0.0
                                    };
                                    let ang = start_ang + (end_ang - start_ang) * tf;
                                    let (cos, sin) = (ang.cos(), ang.sin());
                                    let r0 = radius - 6.0;
                                    let r1 = radius + 6.0;
                                    p = p
                                        .stroke_color(if i == cur_idx { accent_c } else { track_c })
                                        .line_width(if i == cur_idx { 2.5 } else { 1.5 })
                                        .begin_path()
                                        .move_to(px(cx_arc + r0 * cos), px(cy_arc + r0 * sin))
                                        .line_to(px(cx_arc + r1 * cos), px(cy_arc + r1 * sin))
                                        .stroke();
                                }

                                // Active thumb dot on arc
                                let kx = cx_arc + radius * active_ang.cos();
                                let ky = cy_arc + radius * active_ang.sin();
                                p = p
                                    .fill_color(knob_c)
                                    .begin_path()
                                    .arc(px(kx), px(ky), px(7.0), 0.0, std::f32::consts::TAU)
                                    .fill()
                                    .stroke_color(accent_c)
                                    .line_width(2.0)
                                    .begin_path()
                                    .arc(px(kx), px(ky), px(7.0), 0.0, std::f32::consts::TAU)
                                    .stroke();

                                p.finish()
                            })
                            .size_full(),
                        ),
                )
        },
    );

    let pro_pills_bar = when(
        move || is_pro.get(),
        move || {
            view()
                .w_full()
                .px(px(tokens::SPACE_2))
                .py(px(tokens::SPACE_1))
                .bg(move || t.chrome())
                .border_b_1()
                .border_color(move || t.border())
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(tokens::SPACE_1))
                .children(
                    ProDialParam::ALL
                        .into_iter()
                        .map(move |param| {
                            let selected = move || active_dial.get() == Some(param);
                            view()
                                .role(AccessibilityRole::Button)
                                .label(format!("Adjust {}", param.title()))
                                .focusable(true)
                                .cursor_pointer()
                                .flex_1()
                                .py(px(4.0))
                                .px(px(4.0))
                                .border_1()
                                .border_color(move || {
                                    if selected() {
                                        t.accent()
                                    } else {
                                        t.border()
                                    }
                                })
                                .bg(move || {
                                    if selected() {
                                        t.accent()
                                    } else {
                                        AdaptiveColor::TRANSPARENT
                                    }
                                })
                                .flex_col()
                                .items_center()
                                .on_press(move || {
                                    let cur = active_dial.get_untracked();
                                    active_dial.set(if cur == Some(param) { None } else { Some(param) });
                                })
                                .child(
                                    typography::caption(text(param.title()))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || {
                                            if selected() {
                                                t.on_accent()
                                            } else {
                                                t.subtle()
                                            }
                                        }),
                                )
                                .child(
                                    typography::caption(text(move || param_value_label(param)))
                                        .tabular_nums()
                                        .text_color(move || {
                                            if selected() {
                                                t.on_accent()
                                            } else {
                                                t.foreground()
                                            }
                                        }),
                                )
                                .into_element()
                        })
                        .collect::<Vec<_>>(),
                )
        },
    );

    attach_pinch_zoom(
        view()
            .w_full()
            .h(move || px(props.height.get().max(260.0)))
            .focusable(true)
            .bg(move || t.background())
            .border_2()
            .border_color(move || t.border())
            .flex_col()
            .justify_between()
            .overflow_hidden()
            .on_key_down(move |ev: &KeyEvent| match ev.key.as_str() {
                " " | "Enter" => {
                    trigger_haptic(WpHaptic::Medium);
                    trigger_shutter();
                }
                "Escape" => {
                    if active_dial.get_untracked().is_some() {
                        active_dial.set(None);
                    } else if lens_tray_open.get_untracked() {
                        lens_tray_open.set(false);
                    }
                }
                "ArrowLeft" => {
                    if let Some(param) = active_dial.get_untracked() {
                        trigger_haptic(WpHaptic::Selection);
                        step_param(param, -1);
                    }
                }
                "ArrowRight" => {
                    if let Some(param) = active_dial.get_untracked() {
                        trigger_haptic(WpHaptic::Selection);
                        step_param(param, 1);
                    }
                }
                "+" | "=" => {
                    digital_zoom.update(|z| *z = (*z * 1.15).clamp(1.0, 4.0));
                }
                "-" | "_" => {
                    digital_zoom.update(|z| *z = (*z / 1.15).clamp(1.0, 4.0));
                }
                _ => {}
            }),
        move |factor| {
            digital_zoom.update(|z| *z = (*z * factor).clamp(1.0, 4.0));
        },
    )
        .child(
            // Top bar: Flash, Grid, Timer, Facing, Pro toggle, Lenses toggle
            view()
                .w_full()
                .px(px(tokens::SPACE_3))
                .py(px(tokens::SPACE_2))
                .bg(move || t.chrome())
                .border_b_1()
                .border_color(move || t.border())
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
                                .label(move || active_flash.get().label())
                                .focusable(true)
                                .cursor_pointer()
                                .px(px(6.0))
                                .h(px(28.0))
                                .hit_slop(touch_hit_slop(36.0, 28.0))
                                .border_1()
                                .border_color(move || t.border())
                                .flex_row()
                                .items_center()
                                .gap(px(4.0))
                                .on_press(move || {
                                    let next = active_flash.get_untracked().next();
                                    if props.flash.get_untracked().is_none() {
                                        own_flash.set(next);
                                    }
                                })
                                .child(icon(IconName::Sun).size(px(14.0)).text_color(move || {
                                    if active_flash.get() == CameraFlashMode::On {
                                        t.accent()
                                    } else {
                                        t.foreground()
                                    }
                                }))
                                .child(
                                    typography::caption(text(move || match active_flash.get() {
                                        CameraFlashMode::Off => "off",
                                        CameraFlashMode::Auto => "auto",
                                        CameraFlashMode::On => "on",
                                    }))
                                    .text_color(move || t.foreground()),
                                ),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label(move || active_grid.get().label())
                                .focusable(true)
                                .cursor_pointer()
                                .px(px(6.0))
                                .h(px(28.0))
                                .hit_slop(touch_hit_slop(36.0, 28.0))
                                .border_1()
                                .border_color(move || t.border())
                                .flex_row()
                                .items_center()
                                .on_press(move || {
                                    let next = active_grid.get_untracked().next();
                                    if props.grid.get_untracked().is_none() {
                                        own_grid.set(next);
                                    }
                                })
                                .child(icon(IconName::Grid).size(px(14.0)).text_color(move || {
                                    if active_grid.get() != CameraGridMode::None {
                                        t.accent()
                                    } else {
                                        t.foreground()
                                    }
                                })),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Self timer")
                                .focusable(true)
                                .cursor_pointer()
                                .px(px(6.0))
                                .h(px(28.0))
                                .hit_slop(touch_hit_slop(36.0, 28.0))
                                .border_1()
                                .border_color(move || t.border())
                                .flex_row()
                                .items_center()
                                .gap(px(4.0))
                                .on_press(move || {
                                    let next = match own_timer.get_untracked() {
                                        0 => 3,
                                        3 => 10,
                                        _ => 0,
                                    };
                                    own_timer.set(next);
                                })
                                .child(icon(IconName::Clock).size(px(14.0)).text_color(move || {
                                    if own_timer.get() > 0 {
                                        t.accent()
                                    } else {
                                        t.foreground()
                                    }
                                }))
                                .child(
                                    typography::caption(text(move || {
                                        format!("{}s", own_timer.get())
                                    }))
                                    .tabular_nums()
                                    .text_color(move || t.foreground()),
                                ),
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
                                .label("Switch camera facing")
                                .focusable(true)
                                .cursor_pointer()
                                .size(px(28.0))
                                .border_1()
                                .border_color(move || t.border())
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .on_press(move || {
                                    let next = match active_facing.get_untracked() {
                                        CameraFacing::Back => CameraFacing::Front,
                                        CameraFacing::Front => CameraFacing::Back,
                                    };
                                    if props.facing.get_untracked().is_none() {
                                        own_facing.set(next);
                                    }
                                })
                                .child(
                                    icon(IconName::Refresh)
                                        .size(px(14.0))
                                        .text_color(move || t.foreground()),
                                ),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Toggle Pro dials")
                                .focusable(true)
                                .cursor_pointer()
                                .px(px(6.0))
                                .h(px(28.0))
                                .hit_slop(touch_hit_slop(36.0, 28.0))
                                .border_1()
                                .border_color(move || {
                                    if is_pro.get() {
                                        t.accent()
                                    } else {
                                        t.border()
                                    }
                                })
                                .bg(move || {
                                    if is_pro.get() {
                                        t.accent()
                                    } else {
                                        AdaptiveColor::TRANSPARENT
                                    }
                                })
                                .flex_row()
                                .items_center()
                                .gap(px(4.0))
                                .on_press(move || {
                                    let next = !is_pro.get_untracked();
                                    if props.pro_mode.get_untracked().is_none() {
                                        own_pro.set(next);
                                    }
                                    if !next {
                                        active_dial.set(None);
                                    }
                                })
                                .child(
                                    icon(IconName::Settings).size(px(13.0)).text_color(move || {
                                        if is_pro.get() {
                                            t.on_accent()
                                        } else {
                                            t.foreground()
                                        }
                                    }),
                                )
                                .child(
                                    typography::caption(text("pro")).text_color(move || {
                                        if is_pro.get() {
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
                                .label("Lenses")
                                .focusable(true)
                                .cursor_pointer()
                                .px(px(6.0))
                                .h(px(28.0))
                                .hit_slop(touch_hit_slop(36.0, 28.0))
                                .border_1()
                                .border_color(move || {
                                    if lens_tray_open.get() {
                                        t.accent()
                                    } else {
                                        t.border()
                                    }
                                })
                                .flex_row()
                                .items_center()
                                .on_press(move || lens_tray_open.update(|v| *v = !*v))
                                .child(
                                    icon(IconName::Sparkles)
                                        .size(px(14.0))
                                        .text_color(move || t.accent()),
                                ),
                        ),
                ),
        )
        .child(pro_pills_bar)
        .child(
            // Interactive viewfinder preview stage
            view()
                .relative()
                .w_full()
                .flex_1()
                .min_h(px(120.0))
                .overflow_hidden()
                .cursor(Cursor::Crosshair)
                .on_layout(move |b: &Bounds<Points>| {
                    viewfinder_size.set((b.size.width.0.max(1.0), b.size.height.0.max(1.0)));
                })
                .on_press_down(move |ev: &PressEvent| {
                    let (vw, vh) = viewfinder_size.get_untracked();
                    let nx = (ev.position.x.0 / vw).clamp(0.0, 1.0);
                    let ny = (ev.position.y.0 / vh).clamp(0.0, 1.0);
                    focus_pt.set((nx, ny));
                    focus_flash.set(true);
                    if try_os().is_some() {
                        set_timeout(std::time::Duration::from_millis(450), move || {
                            focus_flash.set(false);
                        });
                    } else {
                        focus_flash.set(false);
                    }
                    cx.emit(CameraViewfinderEvent::FocusPoint { x: nx, y: ny });
                })
                .child(viewfinder_canvas),
        )
        .child(arc_dial_overlay)
        .child(when(
            move || lens_tray_open.get(),
            move || {
                view()
                    .w_full()
                    .px(px(tokens::SPACE_2))
                    .bg(move || t.surface())
                    .border_t_1()
                    .border_color(move || t.border())
                    .child(
                        lens()
                            .items(move || props.lenses.get())
                            .on_select(move |item: &CameraLensItem| {
                                if props.lens.get_untracked().is_none() {
                                    own_lens.set(item.filter);
                                }
                                cx.emit(CameraViewfinderEvent::LensChange(item.filter));
                            }),
                    )
            },
        ))
        .child(
            // Bottom shutter & mode bar
            view()
                .w_full()
                .px(px(tokens::SPACE_4))
                .py(px(tokens::SPACE_3))
                .bg(move || t.chrome())
                .border_t_1()
                .border_color(move || t.border())
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Open camera roll")
                        .focusable(true)
                        .cursor_pointer()
                        .size(px(40.0))
                        .bg(move || t.inset())
                        .border_2()
                        .border_color(move || t.control_border())
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .on_press(move || cx.emit(CameraViewfinderEvent::OpenRoll))
                        .child(
                            icon(IconName::Image)
                                .size(px(18.0))
                                .text_color(move || t.foreground()),
                        ),
                )
                .child(
                    transition_colors(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(move || {
                                if active_mode.get() == CameraMode::Video {
                                    if is_recording.get() {
                                        "Stop recording"
                                    } else {
                                        "Record video"
                                    }
                                } else {
                                    "Capture photo"
                                }
                            })
                            .focusable(true)
                            .cursor_pointer()
                            .size(px(52.0))
                            .rounded_full()
                            .border(px(3.0))
                            .border_color(move || {
                                if is_recording.get() {
                                    t.danger()
                                } else {
                                    t.control_border()
                                }
                            })
                            .bg(move || {
                                if is_recording.get() {
                                    t.danger()
                                } else {
                                    t.accent()
                                }
                            })
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .active(|s| press_tilt(s, || false))
                            .on_press(trigger_shutter),
                    )
                    .child(dynamic(move || {
                        let ic = if active_mode.get() == CameraMode::Video {
                            if is_recording.get() {
                                IconName::Stop
                            } else {
                                IconName::Video
                            }
                        } else {
                            IconName::Camera
                        };
                        icon(ic)
                            .size(px(22.0))
                            .text_color(move || t.on_accent())
                            .into_element()
                    })),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Switch photo/video mode")
                        .focusable(true)
                        .cursor_pointer()
                        .px(px(tokens::SPACE_3))
                        .h(px(36.0))
                        .border_2()
                        .border_color(move || t.control_border())
                        .flex_row()
                        .items_center()
                        .gap(px(tokens::SPACE_1))
                        .on_press(move || {
                            let next = match active_mode.get_untracked() {
                                CameraMode::Photo => CameraMode::Video,
                                CameraMode::Video => CameraMode::Photo,
                            };
                            if props.mode.get_untracked().is_none() {
                                own_mode.set(next);
                            }
                            cx.emit(CameraViewfinderEvent::ModeChange(next));
                        })
                        .child(dynamic(move || {
                            let mode = active_mode.get();
                            icon(if mode == CameraMode::Photo {
                                IconName::Video
                            } else {
                                IconName::Camera
                            })
                            .size(px(14.0))
                            .text_color(move || t.foreground())
                            .into_element()
                        }))
                        .child(
                            typography::caption(text(move || {
                                if active_mode.get() == CameraMode::Photo {
                                    "video"
                                } else {
                                    "photo"
                                }
                            }))
                            .text_color(move || t.foreground()),
                        ),
                ),
        )
}

// ============================================================================
// SemanticZoom (Two-State Zoom Container)
// ============================================================================

/// Props of [`SemanticZoom`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SemanticZoomProps {
    /// Controlled zoomed-out state (`true` = overview, `false` = detailed view).
    pub zoomed_out: Prop<Option<bool>>,
    /// Initial zoomed-out state when uncontrolled (default `false`).
    #[prop(default)]
    pub default_zoomed_out: Prop<bool>,
    /// Overview content slot shown when `zoomed_out` is `true`.
    pub zoomed_out_view: Prop<Option<Slot>>,
    /// Allows pinch and button switching between views (default `true`).
    #[prop(default = true)]
    pub can_change_views: Prop<bool>,
    /// Optional label for the header zoom toggle button.
    pub toggle_label: Prop<Option<SharedString>>,
    /// Detailed zoomed-in content children.
    pub children: Prop<Children>,
}

/// Events emitted by [`SemanticZoom`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SemanticZoomEvent {
    /// Emitted when switching between detailed (`false`) and zoomed-out (`true`) views.
    #[args(zoomed_out)]
    ViewChange(bool),
}

/// Windows Phone / UWP two-state [`SemanticZoom`] container supporting pinch
/// gestures and header toggle transitions using Metro [`continuum_in`] motion.
#[component]
pub fn SemanticZoom(
    props: SemanticZoomProps,
    cx: Scope<SemanticZoomEvent>,
) -> impl IntoElement {
    let t = scoped_theme();
    let own_zoomed_out = signal(props.default_zoomed_out.get_untracked());
    let is_zoomed_out = computed(move || {
        props
            .zoomed_out
            .get()
            .unwrap_or_else(|| own_zoomed_out.get())
    });

    let set_zoomed_out = move |next: bool| {
        if !props.can_change_views.get_untracked() || is_zoomed_out.get_untracked() == next {
            return;
        }
        if props.zoomed_out.get_untracked().is_none() {
            own_zoomed_out.set(next);
        }
        cx.emit(SemanticZoomEvent::ViewChange(next));
    };

    let view_motion = motion();
    effect(move || {
        let _ = is_zoomed_out.get();
        play_motion(&view_motion, continuum_in());
    });

    attach_pinch_zoom(
        view()
            .w_full()
            .focusable(move || props.can_change_views.get())
            .flex_col()
            .gap(px(tokens::SPACE_2))
            .on_wheel(move |ev: &WheelEvent| {
                if !props.can_change_views.get_untracked() || !(ev.modifiers.ctrl || ev.modifiers.cmd) {
                    return;
                }
                let (_, dy) = wheel_delta_points(ev);
                if dy > 4.0 {
                    set_zoomed_out(true);
                } else if dy < -4.0 {
                    set_zoomed_out(false);
                }
            })
            .on_key_down(move |ev: &KeyEvent| {
                if !props.can_change_views.get_untracked() || !(ev.modifiers.ctrl || ev.modifiers.cmd) {
                    return;
                }
                match ev.key.as_str() {
                    "-" | "_" => set_zoomed_out(true),
                    "+" | "=" => set_zoomed_out(false),
                    _ => {}
                }
            }),
        move |factor| {
            if !props.can_change_views.get_untracked() {
                return;
            }
            if factor < 0.88 {
                trigger_haptic(WpHaptic::Light);
                set_zoomed_out(true);
            } else if factor > 1.12 {
                trigger_haptic(WpHaptic::Light);
                set_zoomed_out(false);
            }
        },
    )
        .child(when(
            move || props.can_change_views.get(),
            move || {
                view()
                    .w_full()
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .child(
                        transition_colors(
                            view()
                                .role(AccessibilityRole::Button)
                                .label(move || {
                                    props.toggle_label.get().unwrap_or_else(|| {
                                        if is_zoomed_out.get() {
                                            SharedString::from("Zoom in")
                                        } else {
                                            SharedString::from("Zoom out")
                                        }
                                    })
                                })
                                .focusable(true)
                                .cursor_pointer()
                                .h(px(32.0))
                                .hit_slop(touch_hit_slop(44.0, 32.0))
                                .px(px(tokens::SPACE_3))
                                .border_1()
                                .border_color(move || t.control_border())
                                .bg(move || t.surface())
                                .flex_row()
                                .items_center()
                                .gap(px(tokens::SPACE_2))
                                .active(|s| press_tilt(s, || false))
                                .on_press(move || set_zoomed_out(!is_zoomed_out.get_untracked())),
                        )
                        .child(
                            icon(IconName::Grid)
                                .size(px(14.0))
                                .text_color(move || t.accent()),
                        )
                        .child(
                            typography::caption(text(move || {
                                props.toggle_label.get().unwrap_or_else(|| {
                                    if is_zoomed_out.get() {
                                        SharedString::from("zoom in")
                                    } else {
                                        SharedString::from("zoom out")
                                    }
                                })
                            }))
                            .text_color(move || t.foreground()),
                        ),
                    )
            },
        ))
        .child(
            view()
                .w_full()
                .bind_motion(&view_motion)
                .child(
                    view()
                        .w_full()
                        .style_when(move || is_zoomed_out.get(), |s| s.hidden())
                        .child(props.children),
                )
                .child(
                    view()
                        .w_full()
                        .style_when(move || !is_zoomed_out.get(), |s| s.hidden())
                        .child(dynamic(move || {
                            props
                                .zoomed_out_view
                                .get()
                                .map(|slot| view().w_full().slot(Some(slot), |s| s).into_element())
                        })),
                ),
        )
}

// ============================================================================
// MetroGridHelper (25x25 + 12px Alignment Debug Grid Overlay)
// ============================================================================

/// Props of [`MetroGridHelper`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MetroGridHelperProps {
    /// Shows or hides the Metro alignment debug grid overlay (default `true`).
    #[prop(default = true)]
    pub visible: Prop<bool>,
    /// Alpha opacity of the red `25x25pt` Metro alignment squares (default `0.18`).
    #[prop(default = 0.18)]
    pub opacity: Prop<f32>,
    /// Grid square side length in points (default `25.0`).
    #[prop(default = 25.0)]
    pub tile_size: Prop<f32>,
    /// Gutter spacing between alignment squares in points (default `12.0`).
    #[prop(default = 12.0)]
    pub gutter: Prop<f32>,
    /// Draws `24pt` horizontal page margin and `32pt` status bar guide lines (default `true`).
    #[prop(default = true)]
    pub show_margins: Prop<bool>,
}

/// Official Windows Phone `MetroGridHelper` alignment debug overlay drawing
/// non-interactive repeating `25x25pt` red squares separated by `12pt` gutters
/// starting at the `24pt` Metro page margin.
#[component]
pub fn MetroGridHelper(props: MetroGridHelperProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = scoped_theme();
    let overlay_size = signal((360.0_f32, 640.0_f32));

    when(
        move || props.visible.get(),
        move || {
            overlay()
                .absolute()
                .inset_0()
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .on_layout(move |b: &Bounds<Points>| {
                    overlay_size.set((b.size.width.0.max(1.0), b.size.height.0.max(1.0)));
                })
                .child(
                    canvas(move || {
                        let (w, h) = overlay_size.get();
                        let alpha = props.opacity.get().clamp(0.02, 0.9);
                        let tile = props.tile_size.get().max(4.0);
                        let gutter = props.gutter.get().max(1.0);
                        let step = tile + gutter;
                        let margin = tokens::SPACE_6; // 24pt
                        let status_h = tokens::STATUSBAR_H; // 32pt

                        let red_fill = resolve_canvas_color(t, t.danger().opacity(alpha));
                        let guide_c =
                            resolve_canvas_color(t, t.danger().opacity((alpha * 2.2).min(0.85)));

                        let mut p = Painter::new().fill_color(red_fill);
                        let mut y = status_h;
                        while y < h {
                            let mut x = margin;
                            while x + tile <= w - margin + 0.5 {
                                p = p.fill_rect(px(x), px(y), px(tile), px(tile));
                                x += step;
                            }
                            y += step;
                        }

                        if props.show_margins.get() {
                            p = p
                                .stroke_color(guide_c)
                                .line_width(1.0)
                                .begin_path()
                                .move_to(px(margin), px(0.0))
                                .line_to(px(margin), px(h))
                                .move_to(px((w - margin).max(margin)), px(0.0))
                                .line_to(px((w - margin).max(margin)), px(h))
                                .move_to(px(0.0), px(status_h))
                                .line_to(px(w), px(status_h))
                                .stroke();
                        }

                        p.finish()
                    })
                    .size_full()
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true),
                )
        },
    )
}

/// Registers [`Map`], [`Pushpin`], [`UserLocationMarker`], [`CameraViewfinder`],
/// [`Lens`], [`SemanticZoom`], and [`MetroGridHelper`] for TSX and Rust usage.
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<Map>()
        .register::<Pushpin>()
        .register::<UserLocationMarker>()
        .register::<CameraViewfinder>()
        .register::<Lens>()
        .register::<SemanticZoom>()
        .register::<MetroGridHelper>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::Size as Viewport;
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn GridHarness() -> impl IntoElement {
        crate::init();
        let clicks = signal(0_u32);
        view()
            .relative()
            .size_full()
            .child(
                crate::foundation::drag_scroll::wp_scroll().size_full().child(
                    view()
                        .w_full()
                        .p(px(12.0))
                        .gap(px(10.0))
                        .child(text(move || format!("clicks={}", clicks.get())))
                        .child(
                            crate::button("ClickThroughGrid")
                                .on_press(move || clicks.update(|n| *n += 1)),
                        ),
                ),
            )
            .child(metro_grid_helper().visible(true))
    }

    #[test]
    fn metro_grid_helper_is_pointer_transparent() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(900.0), px(720.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<GridHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();
        app.press("role:button[ClickThroughGrid]").unwrap();
        app.wait_for("text:clicks=1").unwrap();
    }

    #[component]
    fn MapsToolkitHarness() -> impl IntoElement {
        crate::init();
        let pin_clicks = signal(0u32);
        let map_pin_id = signal(SharedString::from("none"));
        let pins = vec![MapPushpin::new("needle", "Space Needle", 47.6062, -122.3321)];

        view()
            .size_full()
            .p(px(12.0))
            .flex_col()
            .gap(px(10.0))
            .child(text(move || {
                format!("pin={} map_pin={}", pin_clicks.get(), map_pin_id.get())
            }))
            .child(
                pushpin()
                    .label("Pike Place")
                    .sublabel("Seattle, WA")
                    .use_accent(true)
                    .on_clicked(move || pin_clicks.update(|n| *n += 1)),
            )
            .child(
                user_location_marker()
                    .accuracy_px(32.0)
                    .heading(45.0)
                    .label("Current GPS Fix"),
            )
            .child(
                wp_map()
                    .default_center(MapCoord::new(47.6062, -122.3321))
                    .pushpins(pins)
                    .height(260.0)
                    .on_pushpin_press(move |id: &SharedString| map_pin_id.set(id.clone())),
            )
    }

    #[test]
    fn pushpin_and_user_location_marker_work() {
        let mut config = EngineConfig {
            viewport: Viewport::new(px(900.0), px(720.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..EngineConfig::new(nsh_testing::windowed_root::<MapsToolkitHarness>())
        };
        config.environment.os = nsh_core::platform::Os::Linux;
        let mut app = Headless::start(config).unwrap();
        app.first_render().unwrap();

        app.wait_for("text:Pike Place").unwrap();
        app.wait_for("text:Seattle, WA").unwrap();
        app.wait_for("role:image[Current GPS Fix]").unwrap();

        app.press("role:button[Pike Place]").unwrap();
        app.wait_for("text:pin=1 map_pin=none").unwrap();

        app.press("role:button[Space Needle]").unwrap();
        app.wait_for("text:pin=1 map_pin=needle").unwrap();
    }
}
