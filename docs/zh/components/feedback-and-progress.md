---
title: "反馈与进度"
description: "Progress、PerformanceProgressBar、ProgressRing（Spinner）、BatteryGauge、SegmentedBar、RangeIndicatorBar、Skeleton、Shimmer、Alert、ErrorBar、Empty 与 ProgressOverlay。"
section: components
order: 3
galleryCategory: "dialogs"
---

Windows Phone 反馈控件以简洁几何动效替代圆润旋转图标：经典的 5 点 `PerformanceProgressBar` 在 `4px` 高度带内平滑滑行，`ProgressRing`（别名 `Spinner`）让 5 个 Metro 方点绕轨运行，行内 `Alert` 使用左侧 `3px` 语义色条标记级别，`ErrorBar` 提供可手动关闭的顶部横幅。

本页覆盖 `Progress`、`PerformanceProgressBar`、`ProgressRing`（Rust 别名：`Spinner`）、`BatteryGauge`、`SegmentedBar`（`SegmentedBarItem`、`SegmentedBarTone`）、`RangeIndicatorBar`、`Skeleton`、`Shimmer`、`Alert`（`AlertTitle`、`AlertDescription`、`AlertAction`）、`ErrorBar`、`Empty`（Rust 别名：`EmptyState`；子组件：`EmptyHeader`、`EmptyMedia`、`EmptyTitle`、`EmptyDescription`、`EmptyContent`）和 `ProgressOverlay`。

## 用法

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, ErrorBarTone, IconName, ProgressState, SkeletonVariant};

let banner_open = signal(true);

view()
    .flex_col()
    .gap(px(16.0))
    .child(wp::progress(68.0).state(ProgressState::Normal))
    .child(wp::performance_progress_bar().active(true))
    .child(wp::progress_ring().size(36.0))
    .child(wp::skeleton().variant(SkeletonVariant::Inset).h(px(20.0)).w_full())
    .child(wp::shimmer().text("syncing mailbox..."))
    .child(
        wp::alert()
            .warning()
            .child(wp::alert_title("metered connection"))
            .child(wp::alert_description("后台下载已暂停。")),
    )
    .child(
        wp::error_bar("无法连接邮件服务器。")
            .open(move || Some(banner_open.get()))
            .tone(ErrorBarTone::Error)
            .action_label("retry")
            .on_close(move |_| banner_open.set(false)),
    )
    .child(
        wp::empty()
            .icon(IconName::Mail)
            .title("no messages yet")
            .description("新邮件将显示在此处。"),
    )
```

```tsx
import { createSignal } from "nsh";
import {
  Alert,
  AlertAction,
  AlertDescription,
  AlertTitle,
  Button,
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  ErrorBar,
  PerformanceProgressBar,
  Progress,
  ProgressOverlay,
  ProgressRing,
  Shimmer,
  Skeleton,
} from "nsh-wpui";

export function FeedbackExample() {
  const [open, setOpen] = createSignal(true);

  return (
    <>
      <Progress value={68} state="normal" height={6} />
      <PerformanceProgressBar active />
      <ProgressRing active size={36} state="normal" />
      <Skeleton variant="inset" animate />
      <Shimmer text="syncing mailbox..." animate />

      <Alert variant="warning">
        <AlertTitle title="metered connection" />
        <AlertDescription description="后台下载已暂停。" />
        <AlertAction>
          <Button label="settings" size="sm" />
        </AlertAction>
      </Alert>

      <ErrorBar
        message="无法连接邮件服务器。"
        open={open()}
        tone="error"
        actionLabel="retry"
        closeLabel="close"
        onOpenChange={setOpen}
        onClose={() => setOpen(false)}
        onAction={() => {}}
      />

      <Empty>
        <EmptyHeader>
          <EmptyMedia icon="mail" />
          <EmptyTitle title="no messages yet" />
          <EmptyDescription description="新邮件将显示在此处。" />
        </EmptyHeader>
        <EmptyContent>
          <Button label="sync" variant="primary" />
        </EmptyContent>
      </Empty>

      <ProgressOverlay visible={false} label="saving..." />
    </>
  );
}
```

## 共享枚举

- `ProgressState`：`"normal"`（默认）| `"paused"` | `"error"`。
- `SkeletonVariant`：`"inset"`（默认）| `"surface"`。
- `AlertVariant`：`"default"` | `"info"` | `"success"` | `"warning"` | `"danger"`。
- `ErrorBarTone`：`"error"`（默认）| `"warning"` | `"info"` | `"success"`。

## Progress

Rust 构造函数：`wp::progress(value)`。`0px` 直角确定性进度条。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `value` | `value` | `f32` | `0.0` | 进度百分比（`0..=100`）。 |
| `state` | `state` | `ProgressState` | `Normal` | 状态（`normal`、`paused`、`error`）。 |
| `height` | `height` | `f32` | `6.0` | 轨道高度（pt）。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 读屏标签。 |
| `children` | `children` | `Children` | — | 可选附加子元素。 |

## PerformanceProgressBar

还原 WP 5 点不确定进度条（高 `4px`，五个 `4x4` 强调色方块，按 `4.4s` 周期与 `200ms` 错峰滑行）。`loading` / `active` 为 `false` 时自动折叠为 `0px`，并遵守 `loops_paused()` 与 `reduce_motion()`。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `active` | `active` | `bool` | `true` | 是否播放滑点动画。 |
| `loading` | `loading` | `Option<bool>` | `None` | 兼容 WPToolkit `IsIndeterminate`/`loading` 的覆盖开关。 |
| `state` | `state` | `ProgressState` | `Normal` | 颜色状态（`normal`、`paused`、`error`）。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 读屏标签。 |

## ProgressRing（`Spinner`）

Metro 5 点绕轨等待环。Rust 类型别名：`Spinner`。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `active` | `active` | `bool` | `true` | 是否运行动画。 |
| `size` | `size` | `f32` | `36.0` | 正方形尺寸（pt）。 |
| `state` | `state` | `ProgressState` | `Normal` | 颜色状态。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 读屏标签。 |

## BatteryGauge、SegmentedBar 与 RangeIndicatorBar（`src/ui/wp_gadgets.rs`）

- `BatteryGauge`：WP8.1 节电模式横向电池仪表，带正极端子凸头、低电量警告态、受动效开关控制的充电扫光以及省电叶片标识。
  - Props：`level`（`50.0`，自动钳制在 `0..=100`）、`charging`（`false`）、`battery_saver`（`false`）、`low_threshold`（`20.0`）、`show_percentage`（`true`）、`estimated_time`（`SharedString`）、`width`（`140.0`）、`height`（`56.0`）。
- `SegmentedBar`：存储感知（Storage Sense）风格多分类堆叠比例横条与紧凑 Metro 色块图例。
  - `SegmentedBarTone`：`"accent"`（默认）| `"success"` | `"warning"` | `"destructive"` | `"info"` | `"muted"`。
  - `SegmentedBarItem`：`{ label, value, detail?, tone? }`。
  - Props：`items`（`Vec<SegmentedBarItem>`）、`total`（`Option<f32>`）、`height`（`14.0`）、`show_legend`（`true`）、`title`、`summary`。
- `RangeIndicatorBar`：天气预报风格区间占比条，在全域轨道中标记子区间并可选显示高对比度当前值方点。
  - Props：`min`（`0.0`）、`max`（`100.0`）、`domain_min`（`0.0`）、`domain_max`（`100.0`）、`current`（`Option<f32>`）、`min_label`、`max_label`、`track_height`（`6.0`）。

## Skeleton 与 Shimmer

两者均遵守 `loops_paused()` 与 `reduce_motion()`。
- `Skeleton`：`variant`（`SkeletonVariant::Inset`）、`circle`（`false`）、`animate`（`true`）、`children`。
- `Shimmer`：`text`（`Option<SharedString>`，设置后渲染扫光文字）、`variant`（`SkeletonVariant::Inset`）、`animate`（`true`）、`children`。

## Alert 系列

平坦 `0px` `surface` 块配合左侧 `3px` 语义色条。`AlertElement` 简写方法：`.info()`、`.success()`、`.warning()`、`.danger()`。

- `Alert`：`variant`（`AlertVariant::Default`）、`icon`（`Option<IconName>`）、`show_icon`（`true`）、`role`（`Option<AccessibilityRole>`）、`children`。
- `AlertTitle`：`title`（`Option<SharedString>`）、`children`。
- `AlertDescription`：`description`（`Option<SharedString>`）、`children`。
- `AlertAction`：`children`。

## ErrorBar

顶部 Win8 / WP 通知横幅，内置显式关闭按钮。构造函数：`wp::error_bar(message)`。

### Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `message` | `message` | `SharedString` | `""` | 主提示文案。 |
| `open` | `open` | `Option<bool>` | `None` | 受控可见性。 |
| `default_open` | `defaultOpen` | `bool` | `true` | 非受控初始可见性。 |
| `tone` | `tone` | `ErrorBarTone` | `Error` | 语义级别。 |
| `action_label` | `actionLabel` | `Option<SharedString>` | `None` | 可选操作按钮文字。 |
| `close_label` | `closeLabel` | `SharedString` | `"close"` | 关闭按钮文案。 |
| `children` | `children` | `Children` | — | 可选附加内容。 |

### Events

| Rust 变体 | TSX 回调 | 载荷 | 说明 |
| --- | --- | --- | --- |
| `ErrorBarEvent::OpenChange(bool)` | `onOpenChange` | `open: boolean` | 可见状态切换时触发。 |
| `ErrorBarEvent::Close` | `onClose` | — | 点击关闭按钮时触发。 |
| `ErrorBarEvent::Action` | `onAction` | — | 点击操作按钮时触发。 |

## Empty（`EmptyState`）与 ProgressOverlay

- `Empty`（Rust 别名：`EmptyState`）：`title`、`description`、`icon`、`preserve_case`（`false`）、`children`。组合子组件：`EmptyHeader`、`EmptyMedia`（`variant`、`icon`、`children`）、`EmptyTitle`（`title`、`preserve_case`、`children`）、`EmptyDescription`（`description`、`children`）、`EmptyContent`（`children`）。
- `ProgressOverlay`（`src/ui/toolkit_ext.rs`）：Coding4Fun 半透明忙碌遮罩 —— `visible`（`false`）、`label`（`Option<SharedString>`）、`children`。

## 交互说明

### 移动端触控
- `ErrorBar` 为操作按钮和关闭按钮提供充足的触控高度。
- `ProgressOverlay` 在 `visible` 为 true 时阻断底层触控事件。

### 桌面端键盘与鼠标
- `ErrorBar` 的操作与关闭按钮均支持键盘聚焦和 `Enter` / `Space` 激活。
- 不确定动画（`PerformanceProgressBar`、`ProgressRing`、`Skeleton`、`Shimmer`）自动响应系统 `reduce_motion()` 偏好及 `loops_paused()` 控制。
