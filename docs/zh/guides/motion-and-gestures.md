---
title: "动效与手势"
description: "原生 Windows Phone 转场、2.5D 按压倾角、弹簧物理、预测性返回、桌面快捷键与菜单、双指缩放、滚轮步进、触控热区扩充、IME 避让与四边安全区域。"
section: guides
order: 5
---

`nsh-wpui` 将按 Windows Phone Silverlight / XAML 校准的动效曲线（`src/foundation/motion.rs`）与跨平台移动端/桌面端交互辅助工具（`src/foundation/interaction.rs`、`src/foundation/drag_scroll.rs`）结合在一起。

## 原生 Metro 转场与曲线

Metro 动效采用两条非对称贝塞尔曲线：

- **对数缓出（`wp_ease_out()`）**：`EASE_OUT_BEZIER = (0.1, 0.9, 0.2, 1.0)` — 启动利落、落点轻柔（用于进入与状态切换）。
- **指数缓入（`wp_ease_in()`）**：`EASE_IN_BEZIER = (0.7, 0.0, 1.0, 0.5)` — 离场迅速加速（用于退出）。

`tokens` 中的标准时长常量：

- `DURATION_FAST = 140.0` ms（按压、聚焦、开关、退出动画）
- `DURATION_NORMAL = 250.0` ms（面板、抽屉、列表过渡）
- `DURATION_SLOW = 360.0` ms（整页 3D 转场编排）

### `WpTransition` 与 `MotionSpec` 工厂函数

`NavigationFrame` 支持 `WpTransition`（`Turnstile`、`Continuum`、`Swivel`、`Slide`、`Roll`、`Rotate`、`None`），底层由校准至官方 Windows Phone Toolkit XAML 分镜的 `MotionSpec` 驱动：

| 转场 | 辅助函数 | 通道与时长 |
| --- | --- | --- |
| **Turnstile**（前进） | `turnstile_in()` / `turnstile_forward_in()`、`turnstile_out()` / `turnstile_forward_out()` | 进入：`RotateY -80° -> 0°`、`Opacity 0 -> 1`、`350ms` 缓出。退出：`RotateY 0° -> 50°`、`Opacity 1 -> 0`、`250ms` 缓入。 |
| **Turnstile**（返回） | `turnstile_back_in()`、`turnstile_back_out()` | 进入：`RotateY 50° -> 0°`、`Opacity 0 -> 1`、`350ms` 缓出。退出：`RotateY 0° -> -80°`、`Opacity 1 -> 0`、`250ms` 缓入。 |
| **Swivel** | `swivel_in()`、`swivel_out()` | 对话框/MessageBox/`ContentDialog` X 轴翻转。进入：`RotateX -45° -> 0°`、`350ms` 缓出。退出：`RotateX 0° -> 45°`、`250ms` 缓入。 |
| **Continuum** | `continuum_in()`、`continuum_out()` | 进入：`Scale 0.92 -> 1.0`、`TranslateY 16 -> 0`、`250ms` 缓出。退出：`Scale 1.0 -> 0.92`、`TranslateY 0 -> -16`、`140ms` 缓入。 |
| **Slide** | `slide_in(dir, distance)`、`slide_out(dir, distance)` | 方向滑动（`SlideDirection::{Left, Right, Top, Bottom}`），默认位移 `36pt`（进入 `250ms` / 退出 `140ms`）。 |
| **Roll** | `roll_in()` | Z 轴平面旋转进入（`Rotate -90° -> 0°`、`Opacity 0 -> 1`、`350ms` 缓出）。 |
| **Rotate** | `rotate_in(clockwise)` | `90°` 平面旋转进入（顺时针 `-90° -> 0°` 或逆时针 `90° -> 0°`，`350ms` 缓出）。 |
| **Escalator** | `escalator_in(from_bottom)`、`escalator_out(to_bottom)` | WP8.1/WinRT `Flyout` 与 `MenuFlyout` 垂直升降过渡。进入：`TranslateY ±32pt -> 0pt`、`Opacity 0 -> 1`、`180ms` 缓出。退出：`TranslateY 0pt -> ±24pt`、`Opacity 1 -> 0`、`140ms` 缓入。 |
| **Popup** | `popup_in()`、`popup_out()` | WinRT `PopupThemeTransition` 弹出过渡（用于全屏 `Flyout`、`TeachingTip` 等）。进入：`Scale 0.94 -> 1.0`、`Opacity 0 -> 1`、`180ms` 缓出。退出：`Scale 1.0 -> 0.94`、`Opacity 1 -> 0`、`140ms` 缓入。 |
| **Splash Out** | `splash_out()` | `SplashScreen` 启动页退场放大淡出（`Scale 1.0 -> 1.08`、`Opacity 1 -> 0`、`250ms` 缓入）。 |

用 `wp_perspective_stage(el)` 包裹 3D `Turnstile` 与 `Swivel` 容器以应用 `1000pt` 透视投影；使用 `play_motion(&handle, spec)` 播放动画并自动遵循 `reduce_motion()`。

### 浮层生命周期（`WpPresence`）与减弱动效

- **`WpPresence::new(open, enter_ms, exit_ms)`** / **`WpPresence::with_default(open)`**：在退出动画期间保持节点挂载（`closing = true`，`pointer_events()` 返回 `PointerEvents::None` 避免遮挡点击）。退出中途再次打开会从当前 `progress` 平滑反向打断。
- **减弱动效**：当 `reduce_motion()` 激活时，`duration_ms`、`duration_fast`、`duration_normal`、`duration_slow` 均归零为 `0.0`。
- **循环动画暂停**：`spin_loop(el, active, period_ms)` 在进入 `Lifecycle::Background` 或 `set_loops_paused(...)` 回调返回 `true`（`loops_paused()`）时自动停止。

## 2.5D 按压倾角（Tilt）

Windows Phone 磁贴与控件在按压时会朝触点角落微倾并下陷：

- **`press_tilt(style, idle)`**：按压时缩放至 `tokens::PRESS_SCALE`（`0.97`），在 `idle()` 或 `reduce_motion()` 为真时跳过。
- **`tile_tilt(style, norm_offset, idle)`**：叠加最高 `TILE_TILT_MAX_DEG`（`±6.0°`）的 `rotate_x` / `rotate_y` 与 `0.97` 缩放。
- **`control_tilt(style, norm_offset, idle)`**：用于按钮与列表行的轻微倾角，最高 `CONTROL_TILT_MAX_DEG`（`±3.5°`）与 `0.97` 缩放。
- **`norm_from_point(x, y, w, h)`**：将盒子内局部指针坐标 `(x, y)` 转换为归一化并钳制在 `(-1.0..=1.0, -1.0..=1.0)` 的中心偏移。

## 弹簧物理与速度追踪

- **`wp_spring_snappy()`**：临界阻尼 `Spring::new(220.0)`，适用于开关、指示条与快速回弹。
- **`wp_spring_gesture(velocity)`**：`Spring::new(235.0)`，继承松手速度（`pt/s`，钳制到 `±3600.0 pt/s`，非有限值归零）。
- **`wp_layout_spring()`**：`Spring::new(260.0).damping_ratio(0.88)`，适用于磁贴缩放、重排、文件夹展开与 Pivot 标题切换。在状态变更前调用 `trigger_wp_layout_spring()`（自动跳过 `reduce_motion()`）。
- **`VelocityTracker`**：引用计数滚动速度追踪器，最多保留 5 个采样点（`reset`、`push(x, y, timestamp_ms)`、`velocity() -> (vx, vy)`）。停顿超过 `80ms` 自动重置，采样跨度小于 `4ms` 返回 `(0.0, 0.0)`。

## 系统返回、预测性返回与桌面导航

`src/foundation/interaction.rs` 统一封装了移动端系统返回与桌面键鼠导航：

- **Android 返回与预测性返回**：
  - `bind_system_back(can_back, on_back)` 同时绑定 Android `on_back_press` 与桌面 `alt+left`、`mod+[`（macOS 为 `Cmd+[`，其余平台为 `Ctrl+[`）。
  - `bind_system_navigation(can_back, on_back, can_forward, on_forward)` 额外绑定前进快捷键 `alt+right` 与 `mod+]`。
  - `bind_predictive_back(can_back) -> Memo<f32>` 订阅 Android 14+ 的 `on_back_progress`（`BackPhase::Start | Move | End | Cancel`），返回归一化进度 `0.0..=1.0`。
- **鼠标侧键与边缘侧滑**：
  - `attach_nav_gestures(el, can_back, on_back, can_forward, on_forward)` 绑定桌面鼠标侧键 `AuxClickButton::Back` / `AuxClickButton::Forward` 及移动端左右边缘侧滑（`EDGE_SWIPE_ZONE = 24.0pt` 并叠加 `safe_area().left/right`，位移阈值 `EDGE_SWIPE_THRESHOLD = 64.0pt`，甩动速度阈值 `EDGE_SWIPE_VELOCITY = 360.0pt/s`）。
- **桌面应用菜单**：
  - 参考 `examples/gallery/src/lib.rs`，配合 `nsh_core::element::desktop::{MenuItem, set_application_menu}` 绑定原生菜单与快捷键（如 `"alt+left"`、`"alt+right"`、`"mod+t"`、`"mod+l"`、`"mod+g"`）。

```rust
use nsh_core::prelude::*;
use nsh_wpui::foundation::interaction::{
    attach_nav_gestures, bind_predictive_back, bind_system_navigation,
};

#[component]
pub fn NavigablePane() -> impl IntoElement {
    let depth = signal(1usize);
    let forward = signal(0usize);

    bind_system_navigation(
        move || depth.get() > 0,
        move || {
            depth.update(|d| *d = d.saturating_sub(1));
            forward.update(|f| *f += 1);
        },
        move || forward.get() > 0,
        move || {
            forward.update(|f| *f = f.saturating_sub(1));
            depth.update(|d| *d += 1);
        },
    );

    let back_progress = bind_predictive_back(move || depth.get() > 0);

    attach_nav_gestures(
        view()
            .size_full()
            .opacity(move || 1.0 - back_progress.get() * 0.15),
        move || depth.get() > 0,
        move || depth.update(|d| *d = d.saturating_sub(1)),
        move || forward.get() > 0,
        move || depth.update(|d| *d += 1),
    )
}
```

```tsx
import { signal } from "nsh";
import { NavigationFrame, WpShell } from "nsh-wpui";

export function NavigableApp() {
  const route = signal("home");

  return (
    <WpShell safeArea={true}>
      <NavigationFrame
        route={route()}
        transition="turnstile"
        enableGestures={true}
        enableShortcuts={true}
        onNavigate={({ route: next }) => route.set(next)}
      >
        <view className="p-6" />
      </NavigationFrame>
    </WpShell>
  );
}
```

## 鼠标拖拽滚动与指针认领

NSH 桌面后端将原生滚动拖拽保留给触摸屏（`PointerType::Touch`）。使用 `src/foundation/drag_scroll.rs` 的 `wp_scroll()`、`wp_scroll_x()` 或 `enable_mouse_drag_scroll(sc, horizontal)` 可在桌面端获得带惯性滑行的鼠标拖拽滚动，同时保持移动端原生触控滚动物理完全不受影响。

内部 2D 或拖动手势控件（`InkPresenter`、`Map`、`PowerOffCurtain`、`MediaPlayer`、`WordFlowKeyboard`、`ListView` 重排手柄、`StartScreen` 编辑拖拽、`Switch`）在开始时调用 `claim_pointer(id)`、结束或取消时调用 `release_pointer(id)`（通过 `is_pointer_claimed(id)` 查询），防止外层滚动容器、`Pivot`、`Panorama` 或 `StartScreen` 抢夺手势。

## 双指缩放、滚轮步进与滚轮选择器

- **`attach_pinch_zoom(el, on_scale_factor)`**：统一桌面触控板 `on_pinch`（`1.0 + delta`，钳制 `0.5..=2.0`）与移动端双指 `pinch_value`（`on_pinch_start` / `on_pinch_end`，钳制 `0.25..=4.0`），输出乘法缩放比例。
- **`wheel_delta_points(ev)`**：将 `WheelEvent` 转换为 `(dx, dy)` 逻辑点（1 行 = `24pt`）。
- **`attach_wheel_step(el, horizontal, on_step)`**：将滚轮增量累积为每 `24pt` 触发一次 `±1` 离散步进（水平模式下若按住 `Shift` 或垂直鼠标无 `dx`，自动回退到 `dy`）。
- **`attach_drum_gestures(el, step_px, on_step)`**：驱动 `DatePicker`、`TimePicker` 与 `LoopingSelector` 纵向滚轮列，集成触控拖拽、惯性甩动（`>= 480 pt/s`）、触觉刻度（`WpHaptic::Selection`）、鼠标滚轮与 `ArrowUp` / `ArrowDown` / `PageUp` / `PageDown` 键盘控制。

## 触控热区扩充（`>= 44pt`）、IME 避让与安全区域

- **`touch_hit_slop(visual_w, visual_h) -> EdgeInsets`**：为紧凑视觉元素（如 `20pt` 图标或 `40pt` 圆环）计算对称 `hit_slop` 内边距，使各轴有效触控尺寸达到 `MIN_TOUCH_TARGET`（`44.0pt`），而不破坏 Metro 视觉比例。
- **`ime_bottom_inset(base) -> Points`**：返回 `px(base + safe_area().bottom.0.max(keyboard_height().0))`，确保底部输入框、聊天栏与抽屉始终位于移动端软键盘之上。
- **四边 `safe_area()` 辅助函数**：`safe_top(base)`、`safe_bottom(base)`、`safe_left(base)`、`safe_right(base)` 会自动叠加刘海、状态栏、底部手势条与横屏挖孔的四边安全区边距。
