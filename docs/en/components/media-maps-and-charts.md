---
title: "Media, Maps & Charts"
description: "MediaPlayer, ImageViewer, SuperImage, ImageCropper, InkPresenter, Map (Pushpin, UserLocationMarker), CameraViewfinder (Lens), LineChart, AreaChart, BarChart, PieChart, and ChartContainer."
section: components
order: 11
galleryCategory: "media"
---

Media, mapping, camera, and charting components use NSH's hardware-accelerated `canvas` and `nsh-base/plot` primitives styled with semantic WP8 theme tokens (`PhoneAccentBrush` + the 5-color series palette). Charts are enabled via the default `chart` Cargo feature.

This page covers `MediaPlayer`, `ImageViewer`, `SuperImage`, `ImageCropper` (`CropAspectRatio`, `CropRect`), `InkPresenter`, `Map` (plus `Pushpin` and `UserLocationMarker`), `CameraViewfinder` (plus `Lens`), `LineChart`, `AreaChart`, `BarChart`, `PieChart`, and `ChartContainer`.

## Usage

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, ChartPoint, MapCoord, MapLayer, MediaKind};

view()
    .flex_col()
    .gap(px(16.0))
    .child(
        wp::media_player()
            .kind(MediaKind::Audio)
            .title("Midnight Signal")
            .artist("Zune Radio")
            .duration(215.0)
            .show_visualizer(true),
    )
    .child(wp::ink_presenter().height(240.0).stroke_width(3.0))
    .child(
        wp::map()
            .default_center(MapCoord { lat: 47.6062, lon: -122.3321 })
            .default_zoom(12.0)
            .default_layer(MapLayer::Dark)
            .height(280.0),
    )
    .child(wp::camera_viewfinder().height(360.0).default_pro_mode(true))
    .child(
        wp::line_chart()
            .height(200.0)
            .data(vec![
                ChartPoint::new("Mon", 18.0),
                ChartPoint::new("Tue", 22.0),
                ChartPoint::new("Wed", 19.0),
            ]),
    )
```

```tsx
import {
  AreaChart,
  BarChart,
  CameraViewfinder,
  ChartContainer,
  ImageViewer,
  InkPresenter,
  Lens,
  LineChart,
  Map,
  MediaPlayer,
  PieChart,
  Pushpin,
  UserLocationMarker,
} from "nsh-wpui";

export function MediaMapsChartsExample() {
  return (
    <>
      <MediaPlayer
        kind="audio"
        title="Midnight Signal"
        artist="Zune Radio"
        duration={215}
        showVisualizer
        onPlayChange={() => {}}
      />
      <ImageViewer open={false} items={[]} minZoom={1} maxZoom={4} />
      <InkPresenter height={240} strokeWidth={3} showToolbar />

      <Map defaultCenter={{ lat: 47.6062, lon: -122.3321 }} defaultZoom={12} defaultLayer="dark" height={280}>
        <Pushpin label="Seattle" sublabel="47.60, -122.33" useAccent onClicked={() => {}} />
        <UserLocationMarker />
      </Map>

      <CameraViewfinder height={360} defaultProMode onCapture={() => {}} />
      <Lens items={[]} onSelect={() => {}} />

      <LineChart
        height={200}
        data={[
          { label: "Mon", value: 18 },
          { label: "Tue", value: 22 },
          { label: "Wed", value: 19 },
        ]}
      />
      <AreaChart height={200} data={[]} stacked />
      <BarChart height={200} data={[]} />
      <PieChart size={180} donut={0.55} data={[]} />
      <ChartContainer config={[]} data={[]} labels={[]} />
    </>
  );
}
```

## Media & Ink

### MediaPlayer

Zune-styled audio/video player with native playback hooks and deterministic simulated timeline fallback when `src` is `None`.
- Props: `src`, `kind` (`MediaKind`), `title`, `artist`, `album`, `artwork`, `playing`/`default_playing`, `position`/`default_position`, `duration` (`180.0`), `volume`, `muted`/`default_muted`, `repeat`/`default_repeat` (`MediaRepeatMode`), `shuffle`/`default_shuffle`, `compact` (`false`), `show_visualizer` (`true`).
- Events: `PlayChange(bool)`, `PositionChange(f64)`, `Next`, `Prev`, `VolumeChange(f64)`, `MutedChange(bool)`, `RepeatChange(MediaRepeatMode)`, `ShuffleChange(bool)`, `Ended`, `Error(SharedString)`.

### ImageViewer

Full-screen photo lightbox supporting pinch/wheel zoom, panning, swipe navigation, swipe-down dismiss, and four-sided `safe_area()` insets.
- Props: `open`/`default_open`, `items` (`Vec<ImageViewerItem>`), `index`/`default_index`, `min_zoom` (`1.0`), `max_zoom` (`4.0`), `show_chrome` (`true`).
- Events: `OpenChange(bool)`, `IndexChange(usize)`, `ZoomChange(f32)`.

### SuperImage & ImageCropper

- `SuperImage` (`src/ui/metro_controls.rs`): Coding4Fun-inspired Metro image frame with placeholder icon/caption surface when empty or loading.
  - Props: `src` (`Option<SharedString>`), `alt` (`Option<SharedString>`), `placeholder_icon` (`Some(IconName::Image)`), `placeholder_label` (`Option<SharedString>`), `width` (`176.0`), `height` (`176.0`), `show_placeholder_on_empty` (`true`).
- `ImageCropper` (`src/ui/metro_controls.rs`): Windows Phone 8 photo/avatar cropper with rule-of-thirds overlay, aspect ratio presets (`CropAspectRatio`: `"free"` | `"square"` (default) | `"wide16x9"` | `"portrait4x5"`), normalized crop rectangle (`CropRect { x, y, width, height }` in `0.0..=1.0`), zoom/reset nudges, and confirm/cancel controls.
  - Props: `src` (`Option<SharedString>`), `aspect_ratio` (`CropAspectRatio`), `crop` (`Option<CropRect>`), `width` (`320.0`), `height` (`240.0`), `show_grid` (`true`), `show_controls` (`true`).
  - Events: `Change(CropRect)` (`onChange(crop)`), `Confirm(CropRect)` (`onConfirm(crop)`), `Cancel` (`onCancel`).

### InkPresenter

Hardware-accelerated `canvas` drawing surface with semantic theme color swatches, `eraser`, undo stack, and clear action.
- Props: `strokes`/`default_strokes` (`Vec<InkStroke>`), `stroke_width` (`3.0`), `color` (`InkColorRole`), `eraser` (`false`), `readonly` (`false`), `width`, `height` (`260.0`), `show_toolbar` (`true`).
- Events: `StrokeStart`, `StrokeEnd(InkStroke)`, `StrokesChange(Vec<InkStroke>)`, `Clear`.

## Maps & Camera

### Map, Pushpin & UserLocationMarker

- `Map`: vector Metro map with `Road`/`Aerial`/`Dark`/`Transit` layers, pushpins, polyline routes, scale bar, drag-pan, and zoom controls.
  - Props: `center`/`default_center` (`MapCoord { lat, lon }`), `zoom`/`default_zoom` (`12.0`), `layer`/`default_layer` (`MapLayer`), `pushpins` (`Vec<MapPushpin>`), `routes` (`Vec<MapRoute>`), `show_controls` (`true`), `show_user_location` (`true`), `interactive` (`true`), `height` (`320.0`).
  - Events: `CenterChange(MapCoord)`, `ZoomChange(f32)`, `LayerChange(MapLayer)`, `PushpinPress(SharedString)`.
- `Pushpin` (`src/ui/wp_controls.rs`): standalone Metro flag marker with `12x12` bottom-left spike (`label`, `sublabel`, `use_accent`, `children`; event `Clicked`).
- `UserLocationMarker` (`src/ui/wp_controls.rs`): standalone GPS accuracy halo + diamond bezel marker.

### CameraViewfinder & Lens

- `CameraViewfinder`: Lumia Pro Camera viewfinder with composition grids, tap-to-focus reticle, and concentric semi-circular Pro arc dials (`WB`, `Focus`, `ISO`, `Shutter`, `EV`).
  - Props: `mode`/`default_mode` (`CameraMode`), `facing`/`default_facing` (`CameraFacing`), `flash`/`default_flash` (`CameraFlashMode`), `grid`/`default_grid` (`CameraGridMode`), `timer_seconds`, `lens` (`Option<CameraLensFilter>`), `pro_mode`/`default_pro_mode` (`true`), `recording`, `lenses` (`Vec<CameraLensItem>`), `height` (`420.0`).
  - Events: `Capture(CameraCaptureResult)`, `RecordingChange(bool)`, `ModeChange(CameraMode)`, `LensChange(CameraLensFilter)`, `FocusPoint { x, y }`, `OpenRoll`.
- `Lens`: horizontal selector strip (`items`, `selected`/`default_selected`; event `Select(CameraLensItem)`).

## Charts (`chart` Feature)

All Cartesian charts (`LineChart`, `AreaChart`, `BarChart`) share: `data` (`Vec<ChartPoint>`), `name`, `series` (`Vec<SeriesData>`), `accessibility_label`, `height` (`200.0`), `grid` (`true`), `x_axis` (`true`), `y_axis` (`true`), `legend`, `interactive` (`true`), `y_min`, `y_max`, `decimals`, `unit`.
- `LineChart` adds `curve` (`ChartCurve`) and `dots` (`false`).
- `AreaChart` adds `curve` (`ChartCurve`) and `stacked` (`false`).
- `BarChart` adds `stacked` (`false`).
- `PieChart`: `data` (`Vec<ChartPoint>`), `accessibility_label`, `size` (`180.0`), `donut` (`0.0`), `legend` (`true`), `interactive` (`true`), `decimals`, `unit`.
- `ChartContainer`: composable `nsh_base::plot` host (`config`, `data`, `labels`, `x_axis_labels`, `x_scale`, `y_scale`, `grid`, `tooltip`, `tooltip_indicator`, `tooltip_hide_label`, `cursor`, `legend`, `margin_x`, `accessibility_label`, `children`). Event: `HoverChange(Option<u32>)`.

## Interaction Notes

### Mobile Touch
- `ImageViewer` handles two-finger pinch zoom, double-tap zoom, zoomed panning, horizontal photo swipes, and swipe-down dismissal.
- `Map` supports drag-panning and pinch zoom; `InkPresenter` captures smooth single-finger strokes.
- `CameraViewfinder` supports tap-to-focus placement and scrubbing the concentric Pro dials.

### Desktop Keyboard & Mouse
- `ImageViewer` responds to trackpad pinch, mouse wheel zoom, double-click zoom, and `ArrowLeft` / `ArrowRight` / `+` / `-` / `0` / `Escape`.
- Charts display interactive Metro tooltips on pointer hover (`ChartContainer` emits `HoverChange`).
- `Map` supports mouse drag panning and on-screen zoom/layer controls.
