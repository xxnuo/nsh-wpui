---
title: "工具包与手势"
description: "WrapPanel、HeaderedContentControl、HeaderedItemsControl、TurnstileFeather、GestureListener、TransferControl 与 WpFeedback（WpSound、WpHaptic、DTMF）。"
section: components
order: 12
galleryCategory: "toolkit"
---

本页收录 Windows Phone Toolkit 布局容器、转场协调器、声明式手势探测器、后台传输进度条目，以及内置 PCM WAV 合成音效与 ITU-T DTMF 拨号音的 `WpFeedback` 声触反馈模块。

本页覆盖 `WrapPanel`、`HeaderedContentControl`、`HeaderedItemsControl`、`TurnstileFeather`（`TurnstileFeatherItem`）、`GestureListener`、`TransferControl` 与 `WpFeedback`（`WpSound`、`WpHaptic`、`play_sound` / `playSound`、`play_dtmf` / `playDtmf`、`trigger_haptic` / `haptic`、`set_feedback_prefs` / `setEnabled`、`builtin_ringtones` / `ringtones`），并简要说明 `MetroGridHelper`、`SlideInAnimationGroup` 与 `WindowsLogo`。

## 用法

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, GestureDragDelta, TransferState, WpHaptic, WpSound};

view()
    .flex_col()
    .gap(px(16.0))
    .child(
        wp::wrap_panel()
            .gap(12.0)
            .child(wp::badge("alpha"))
            .child(wp::badge("beta"))
            .child(wp::badge("gamma")),
    )
    .child(
        wp::headered_content_control()
            .header("storage")
            .child(wp::body("14.2 GB 可用")),
    )
    .child(
        wp::headered_items_control()
            .header("recent downloads")
            .items(vec!["update-1.bin".into(), "map-pack.dat".into()]),
    )
    .child(
        wp::turnstile_feather()
            .stagger_ms(40)
            .child(wp::turnstile_feather_item().child(wp::body("First")))
            .child(wp::turnstile_feather_item().child(wp::body("Second"))),
    )
    .child(
        wp::gesture_listener()
            .on_tap(|_| {
                wp::play_sound(WpSound::Tap);
                wp::trigger_haptic(WpHaptic::Light);
            })
            .on_drag_delta(|_d: &GestureDragDelta| { /* 跟踪 dx/dy */ })
            .child(wp::surface().p(px(16.0)).child(wp::body("轻触、长按、拖拽或快滑"))),
    )
    .child(
        wp::transfer_control()
            .header("downloading")
            .title("Lumia Denim Update")
            .state(TransferState::Downloading)
            .progress(62.0)
            .status_text("62% · 124 MB"),
    )
```

```tsx
import {
  Badge,
  GestureListener,
  HeaderedContentControl,
  HeaderedItemsControl,
  TransferControl,
  TurnstileFeather,
  TurnstileFeatherItem,
  WpFeedback,
  WrapPanel,
} from "nsh-wpui";

export function ToolkitExample() {
  return (
    <>
      <WrapPanel gap={12}>
        <Badge label="alpha" />
        <Badge label="beta" />
        <Badge label="gamma" />
      </WrapPanel>

      <HeaderedContentControl header="storage">
        <span>14.2 GB 可用</span>
      </HeaderedContentControl>

      <HeaderedItemsControl header="recent downloads" items={["update-1.bin", "map-pack.dat"]} />

      <TurnstileFeather staggerMs={40}>
        <TurnstileFeatherItem index={0}><span>First</span></TurnstileFeatherItem>
        <TurnstileFeatherItem index={1}><span>Second</span></TurnstileFeatherItem>
      </TurnstileFeather>

      <GestureListener
        doubleTapMs={320}
        holdMs={600}
        dragThreshold={8}
        flickVelocity={450}
        onTap={() => {
          WpFeedback.playSound("tap");
          WpFeedback.haptic("light");
        }}
        onFlick={() => WpFeedback.playDtmf("5")}
      >
        <div>轻触、长按、拖拽或快滑</div>
      </GestureListener>

      <TransferControl
        header="downloading"
        title="Lumia Denim Update"
        progress={62}
        statusText="62% · 124 MB"
        onPause={() => {}}
        onCancel={() => {}}
      />
    </>
  );
}
```

## 布局与带标题容器

### WrapPanel

- Props：`orientation`（`WrapOrientation`）、`gap`（`12.0`）、`item_width`（`Option<f32>`）、`item_height`（`Option<f32>`）、`children`。

### HeaderedContentControl 与 HeaderedItemsControl

- `HeaderedContentControl`：`header`（`Option<SharedString>`）、`header_slot`（`Option<Slot>`）、`children`。
- `HeaderedItemsControl`：`header`（`Option<SharedString>`）、`header_slot`（`Option<Slot>`）、`items`（`Vec<SharedString>`）、`gap`（`8.0`）、`children`。

## TurnstileFeather 与 TurnstileFeatherItem

建立对齐 `TurnstileFeatherEffect.cs` 的 3D 左侧铰链透视舞台。
- `TurnstileFeather`：`stagger_ms`（`40`）、`backward`（`false`）、`trigger`（`0`）、`children`。
- `TurnstileFeatherItem`：`index`（`Option<u32>`）、`children`。

## GestureListener

包裹任意子树的声明式手势识别容器。

### Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `double_tap_ms` | `doubleTapMs` | `u32` | `320` | 判定 `DoubleTap` 的最大间隔（ms）。 |
| `hold_ms` | `holdMs` | `u32` | `600` | 触发 `Hold` 的按住时长阈值（ms）。 |
| `drag_threshold` | `dragThreshold` | `f32` | `8.0` | 触发 `DragStarted` 的最小位移（pt）。 |
| `flick_velocity` | `flickVelocity` | `f32` | `450.0` | 触发 `Flick` 的抬手速度阈值（`pt/s`）。 |
| `disabled` | `disabled` | `bool` | `false` | 禁用手势事件发射。 |
| `children` | `children` | `Children` | — | 被监听的子元素树。 |

### Events

| Rust 变体 | TSX 回调 | 载荷 |
| --- | --- | --- |
| `Tap` | `onTap` | — |
| `DoubleTap` | `onDoubleTap` | — |
| `Hold` | `onHold` | — |
| `DragStarted` | `onDragStarted` | — |
| `DragDelta(GestureDragDelta)` | `onDragDelta` | `{ dx, dy, totalDx, totalDy, direction }` |
| `DragCompleted` | `onDragCompleted` | — |
| `Flick(GestureFlick)` | `onFlick` | `{ vx, vy, angle, direction }` |
| `PinchStarted` / `PinchDelta(f32)` / `PinchCompleted` | `onPinchStarted` / `onPinchDelta` / `onPinchCompleted` | delta 携带 `scale: number` |
| `RotationStarted` / `RotationCompleted(f32)` | `onRotationStarted` / `onRotationCompleted` | completed 携带 `degrees: number` |

`GestureDirection`：`"left"` | `"right"` | `"up"` | `"down"`。

## TransferControl

还原 `WP8/Themes/Generic.xaml` 商店/播客后台下载进度条目。
- Props：`title`、`header`、`state`（`TransferState`）、`progress`（`0.0`）、`bytes_transferred`、`status_text`、`auto_hide`（`false`）、`icon`（`Option<IconName>`）。
- 事件：`Pause`、`Resume`、`Cancel`、`Retry`。

## WpFeedback 模块（`WpSound`、`WpHaptic`、DTMF）

通过 `OnceLock` 懒加载生成内存 16-bit PCM WAV 缓冲（`22,050 Hz`）。在非活跃 NSH 运行时中安全降级为空操作。

- **TSX API（`WpFeedback`）**：
  - `WpFeedback.playSound(sound: WpSound): void`
  - `WpFeedback.playDtmf(digit: string): void`（`"0"`–`"9"`、`*`、`#`）
  - `WpFeedback.haptic(kind: WpHaptic): void`
  - `WpFeedback.setEnabled(sounds: boolean, vibrate: boolean): void`
  - `WpFeedback.ringtones(): WpSound[]`（返回 8 首内置经典合成铃声的 `WpSound` 值，可直接传给 `WpFeedback.playSound`：`"nokiaTune"`、`"lumiaCalling"`、`"xylophone"`、`"windowsDing"`、`"chimes"`、`"digital"`、`"beacon"`、`"alarmClassic"`）
- **Rust API**：`wp::play_sound(WpSound)`、`wp::play_dtmf(char)`、`wp::trigger_haptic(WpHaptic)`、`wp::set_feedback_prefs(sounds, vibrate)`、`wp::feedback_prefs() -> (bool, bool)`、`wp::builtin_ringtones() -> &'static [WpSound]`。
- **`WpSound` 枚举（共 28 项）**：
  - 系统音效与 DTMF：`Tap`、`Key`、`Lock`、`Unlock`、`Shutter`（80ms 确定性白噪声快门声）、`Notify`、`Error`、`Dtmf0`–`Dtmf9`、`DtmfStar`、`DtmfHash`、`Ringtone`。
  - 8 首经典合成铃声：`NokiaTune`（180 BPM 三角波）、`LumiaCalling`（140 BPM 正弦波）、`Xylophone`（200 BPM 正弦波）、`WindowsDing`（120 BPM 正弦波）、`Chimes`（160 BPM 正弦波）、`Digital`（240 BPM 方波）、`Beacon`（100 BPM 正弦波）、`AlarmClassic`（300 BPM 方波）。
- **`WpHaptic` 枚举**：`Light`、`Medium`、`Heavy`、`Selection`、`Success`、`Warning`、`Error`。

## 辅助工具包组件

- `MetroGridHelper`：官方 `25x25pt + 12pt` 间距红色对齐调试网格（`visible = true`、`opacity = 0.18`、`tile_size = 25.0`、`gutter = 12.0`、`show_margins = true`）。
- `SlideInAnimationGroup`：错峰入场延迟协调器（`active = true`、`trigger = 0`、`delay_ms = 35.0`、`distance = 32.0`、`direction: SlideDirection`、`children`）。
- `WindowsLogo`：倾斜透视四格 Windows SVG 徽标（`size = 20.0`、`fill="currentColor"`）。

## 交互说明

### 移动端触控
- `GestureListener` 追踪触控时间戳与位移，在原生移动端与 WebAssembly 下均安全工作。
- `WpFeedback.haptic` 直接映射到平台震动/轻敲/通知触感反馈。

### 桌面端键盘与鼠标
- `GestureListener` 将鼠标按下/移动/释放统一映射为 `Tap`、`DoubleTap`、`Hold`、`Drag*` 和 `Flick`，便于桌面端联调。
- `TransferControl` 提供可键盘聚焦点击的暂停/继续/取消/重试操作按钮。
