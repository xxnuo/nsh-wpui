---
title: "媒体、地图与图表"
description: "MediaPlayer、AudioWaveform、VoiceRecorderHud、ImageViewer、SuperImage、ImageCropper、InkPresenter、Map（Pushpin、UserLocationMarker）、CompassDial、CameraViewfinder（Lens）、BarcodeScannerViewfinder、LineChart、AreaChart、BarChart、PieChart、Sparkline 与 ChartContainer。"
section: components
order: 11
galleryCategory: "media"
---

媒体、地图、相机与图表组件基于 NSH 硬件加速 `canvas` 与 `nsh-base/plot` 实现，默认复用当前 WP8 语义色与 5 色图表调色板。图表组件由默认启用的 `chart` Cargo feature 控制。

本页覆盖 `MediaPlayer`、`AudioWaveform`、`VoiceRecorderHud`（`RecordingState`）、`ImageViewer`、`SuperImage`、`ImageCropper`（`CropAspectRatio`、`CropRect`）、`InkPresenter`、`Map`（含 `Pushpin` 与 `UserLocationMarker`）、`CompassDial`、`CameraViewfinder`（含 `Lens`）、`BarcodeScannerViewfinder`（`BarcodeScanStatus`）、`LineChart`、`AreaChart`、`BarChart`、`PieChart`、`Sparkline`（`SparklineTrend`）与 `ChartContainer`。

## 用法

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

## 媒体与墨迹

### MediaPlayer

Zune 风格音视频播放器，接入原生播放接口并在 `src` 为 `None` 时回退到可测试的确定性模拟时间轴。
- Props：`src`、`kind`（`MediaKind`）、`title`、`artist`、`album`、`artwork`、`playing`/`default_playing`、`position`/`default_position`、`duration`（`180.0`）、`volume`、`muted`/`default_muted`、`repeat`/`default_repeat`（`MediaRepeatMode`）、`shuffle`/`default_shuffle`、`compact`（`false`）、`show_visualizer`（`true`）。
- 事件：`PlayChange(bool)`、`PositionChange(f64)`、`Next`、`Prev`、`VolumeChange(f64)`、`MutedChange(bool)`、`RepeatChange(MediaRepeatMode)`、`ShuffleChange(bool)`、`Ended`、`Error(SharedString)`。

### AudioWaveform 与 VoiceRecorderHud（`src/ui/wp_experience.rs`）

- `AudioWaveform`：对称横向 Metro 柱状波形，支持任意长度采样自动重采样（`1..=128` 柱）、实时脉冲与播放进度高亮。
  - Props：`levels`（`Vec<f32>`，`0.0..=1.0`）、`bar_count`（`28`）、`progress`（`Option<f32>`）、`active`（`false`）、`height`（`56.0`）。
- `VoiceRecorderHud`：WP 语音备忘录 HUD，集成闪烁 `REC` 指示灯、大号 Metro Light 等宽计时器（`MM:SS.d`）、内置 `AudioWaveform` 以及圆形描边播控按钮。
  - `RecordingState`：`"idle"`（默认）| `"recording"` | `"paused"` | `"playback"`。
  - Props：`state`（`Option<RecordingState>`）、`default_state`（`RecordingState::Idle`）、`elapsed_ms`（`0`）、`duration_ms`（`Option<u32>`）、`title`（`"voice memo"`）、`levels`（`Vec<f32>`）。
  - 事件：`StateChange(RecordingState)`（`onStateChange({ state })`）、`Record`、`Pause`、`Resume`、`Stop`、`PlayToggle(bool)`（`onPlayToggle({ playing })`）。

### ImageViewer

全屏照片灯箱，支持双指/滚轮缩放、拖拽平移、横滑切图、下滑关闭与四边 `safe_area()` 适配。
- Props：`open`/`default_open`、`items`（`Vec<ImageViewerItem>`）、`index`/`default_index`、`min_zoom`（`1.0`）、`max_zoom`（`4.0`）、`show_chrome`（`true`）。
- 事件：`OpenChange(bool)`、`IndexChange(usize)`、`ZoomChange(f32)`。

### SuperImage 与 ImageCropper

- `SuperImage`（`src/ui/metro_controls.rs`）：源自 Coding4Fun 的 Metro 图片容器，为空或加载时展示占位图标与说明文案。
  - Props：`src`（`Option<SharedString>`）、`alt`（`Option<SharedString>`）、`placeholder_icon`（`Some(IconName::Image)`）、`placeholder_label`（`Option<SharedString>`）、`width`（`176.0`）、`height`（`176.0`）、`show_placeholder_on_empty`（`true`）。
- `ImageCropper`（`src/ui/metro_controls.rs`）：Windows Phone 8 照片与头像裁剪器，内置三分构图网格、纵横比预设（`CropAspectRatio`：`"free"` | `"square"`（默认）| `"wide16x9"` | `"portrait4x5"`）、归一化裁剪矩形（`CropRect { x, y, width, height }`，范围 `0.0..=1.0`）、缩放/复位微调与确认/取消操作栏。
  - Props：`src`（`Option<SharedString>`）、`aspect_ratio`（`CropAspectRatio`）、`crop`（`Option<CropRect>`）、`width`（`320.0`）、`height`（`240.0`）、`show_grid`（`true`）、`show_controls`（`true`）。
  - 事件：`Change(CropRect)`（`onChange(crop)`）、`Confirm(CropRect)`（`onConfirm(crop)`）、`Cancel`（`onCancel`）。

### InkPresenter

硬件加速 `canvas` 手写与绘图板，支持语义色板、橡皮擦、撤销栈与清空。
- Props：`strokes`/`default_strokes`（`Vec<InkStroke>`）、`stroke_width`（`3.0`）、`color`（`InkColorRole`）、`eraser`（`false`）、`readonly`（`false`）、`width`、`height`（`260.0`）、`show_toolbar`（`true`）。
- 事件：`StrokeStart`、`StrokeEnd(InkStroke)`、`StrokesChange(Vec<InkStroke>)`、`Clear`。

## 地图与相机

### Map、Pushpin 与 UserLocationMarker

- `Map`：矢量 Metro 地图，支持 `Road`/`Aerial`/`Dark`/`Transit` 图层、图钉、路线折线、比例尺、拖拽平移与缩放控制。
  - Props：`center`/`default_center`（`MapCoord { lat, lon }`）、`zoom`/`default_zoom`（`12.0`）、`layer`/`default_layer`（`MapLayer`）、`pushpins`（`Vec<MapPushpin>`）、`routes`（`Vec<MapRoute>`）、`show_controls`（`true`）、`show_user_location`（`true`）、`interactive`（`true`）、`height`（`320.0`）。
  - 事件：`CenterChange(MapCoord)`、`ZoomChange(f32)`、`LayerChange(MapLayer)`、`PushpinPress(SharedString)`。
- `Pushpin`（`src/ui/wp_controls.rs`）：独立 Metro 旗帜图钉，带左下 `12x12` 三角尖角（`label`、`sublabel`、`use_accent`、`children`；事件 `Clicked`）。
- `UserLocationMarker`（`src/ui/wp_controls.rs`）：独立 GPS 定位精度光环与菱形边框中心点组件。
- `CompassDial`（`src/ui/wp_gadgets.rs`）：可交互 360° Metro 指南针罗盘，支持最短弧连续旋转、90° 象限触觉刻度、等宽数字与 8 方位读数以及可选倾角气泡水平仪。
  - Props：`heading`（`Option<f32>`）、`default_heading`（`0.0`）、`size`（`220.0`）、`interactive`（`true`）、`show_level`（`false`）、`tilt_x`（`0.0`）、`tilt_y`（`0.0`）、`show_readout`（`true`）。
  - 事件：`CompassDialEvent::HeadingChange(f32)`（`onHeadingChange({ heading })`）。

### CameraViewfinder、Lens 与 BarcodeScannerViewfinder

- `CameraViewfinder`：Lumia 专业相机取景器，带构图网格、点按对焦框与同心半圆 Pro 参数拨盘（`WB`、`Focus`、`ISO`、`Shutter`、`EV`）。
  - Props：`mode`/`default_mode`（`CameraMode`）、`facing`/`default_facing`（`CameraFacing`）、`flash`/`default_flash`（`CameraFlashMode`）、`grid`/`default_grid`（`CameraGridMode`）、`timer_seconds`、`lens`（`Option<CameraLensFilter>`）、`pro_mode`/`default_pro_mode`（`true`）、`recording`、`lenses`（`Vec<CameraLensItem>`）、`height`（`420.0`）。
  - 事件：`Capture(CameraCaptureResult)`、`RecordingChange(bool)`、`ModeChange(CameraMode)`、`LensChange(CameraLensFilter)`、`FocusPoint { x, y }`、`OpenRoll`。
- `Lens`：横向镜头模式选择条（`items`、`selected`/`default_selected`；事件 `Select(CameraLensItem)`）。
- `BarcodeScannerViewfinder`（`src/ui/wp_experience.rs`）：Bing Vision 风格条码/二维码扫描取景框，带四角 `3pt` 取景括号、强调色扫描激光线、闪光灯开关与上滑识别结果卡片。
  - `BarcodeScanStatus`：`"scanning"`（默认）| `"detected"` | `"paused"` | `"error"`。
  - Props：`status`（`BarcodeScanStatus`）、`title`（`"bing vision"`）、`hint`（`"align code inside the frame"`）、`result_title`、`result_value`、`result_action_label`（`"open"`）、`height`（`340.0`）、`show_torch`（`true`）、`torch_on`（`Option<bool>`）。
  - 事件：`TorchChange(bool)`（`onTorchChange({ on })`）、`ResultAction(SharedString)`（`onResultAction({ value })`）、`DismissResult`、`Rescan`。

## 图表（`chart` Feature）

直角坐标系图表（`LineChart`、`AreaChart`、`BarChart`）共享：`data`（`Vec<ChartPoint>`）、`name`、`series`（`Vec<SeriesData>`）、`accessibility_label`、`height`（`200.0`）、`grid`（`true`）、`x_axis`（`true`）、`y_axis`（`true`）、`legend`、`interactive`（`true`）、`y_min`、`y_max`、`decimals`、`unit`。
- `LineChart` 增加 `curve`（`ChartCurve`）与 `dots`（`false`）。
- `AreaChart` 增加 `curve`（`ChartCurve`）与 `stacked`（`false`）。
- `BarChart` 增加 `stacked`（`false`）。
- `PieChart`：`data`（`Vec<ChartPoint>`）、`accessibility_label`、`size`（`180.0`）、`donut`（`0.0`）、`legend`（`true`）、`interactive`（`true`）、`decimals`、`unit`。
- `Sparkline`（`src/ui/wp_gadgets.rs`）：超轻量行内矢量迷你折线图，适用于金融/遥测列表行（不依赖 `chart` feature）。
  - `SparklineTrend`：`"auto"`（默认：末值大于首值用 `success`，小于首值用 `danger`，其余用 `accent`）| `"accent"` | `"positive"` | `"negative"`。
  - Props：`values`（`Vec<f32>`）、`width`（`72.0`）、`height`（`30.0`）、`trend`（`SparklineTrend`）、`show_end_dot`（`true`）、`filled`（`true`）。
- `ChartContainer`：`nsh_base::plot` 组合宿主（`config`、`data`、`labels`、`x_axis_labels`、`x_scale`、`y_scale`、`grid`、`tooltip`、`tooltip_indicator`、`tooltip_hide_label`、`cursor`、`legend`、`margin_x`、`accessibility_label`、`children`）。事件：`HoverChange(Option<u32>)`。

## 交互说明

### 移动端触控
- `ImageViewer` 支持双指缩放、双击放大、放大后平移、横滑切图与下滑退出。
- `Map` 支持拖拽平移与双指缩放；`InkPresenter` 支持流畅单指书写。
- `CameraViewfinder` 支持点按对焦与拨动同心圆专业参数环。

### 桌面端键盘与鼠标
- `ImageViewer` 支持触控板双指缩放、滚轮缩放、双击缩放以及 `ArrowLeft` / `ArrowRight` / `+` / `-` / `0` / `Escape`。
- 图表在鼠标悬停时显示锐利 Metro 提示框（`ChartContainer` 触发 `HoverChange`）。
- `Map` 支持鼠标拖拽平移与界面缩放/图层按钮切换。
