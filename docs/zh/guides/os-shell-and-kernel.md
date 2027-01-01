---
title: "系统壳与内核"
description: "对比可组合应用框架（WpShell、StatusBar、ApplicationBar、SystemNavBar、Panorama、Pivot）与基于 AppKernel / WpKernel 的整机 WpOsShell。"
section: guides
order: 7
---

`nsh-wpui` 清晰区分了两套层级：**可组合应用框架**（用于构建独立 Metro 应用）与**整机操作系统壳**（用于呈现包含开始屏幕、通知总线、VFS、系统设置与 21 个内置应用的完整 Windows Phone 7/8（Metro UI）环境）。

## 可组合应用框架（`WpShell`）

当你的应用需要原生的 Windows Phone 导航与底栏时，使用 `WpShell`（Rust 别名：`phone_shell()`）：

- **`StatusBar`**：顶部 `32pt` `SystemTray`，含蜂窝网络类型（`NetworkType`）、信号格（`0..=5`）、Wi-Fi、飞行模式、漫游、蓝牙、省电模式、震动/静音、勿扰时段、驾驶模式、定位、媒体播放、电量/充电、`tabular_nums` 时钟、不确定态进度条，以及点击/下拉事件（`StatusBarEvent::{Tap, Pull}`）。
- **`ApplicationBar`**（及 `CommandBar`）：底部 `PhoneChromeBrush` 操作栏（固定 `72pt` `APPBAR_H` / `Mini` `29pt`），最多容纳 4 个圆形 `40pt` `2px` 描边 `AppBarButton`（`10pt` 小写标签随抽屉进度平滑淡入淡出），并提供 `•••` 按钮展开 `AppBarMenuItem` 抽屉。
- **`SystemNavBar`**：底部导航键栏（`48pt` 或紧凑 `40pt`），包含返回键、透视倾斜四格 Windows 开始键与搜索键。长按返回触发 `TaskSwitcher`，长按开始键触发 `OneHanded`（单手模式 `240pt` 下移）。
- **`Panorama` 与 `PanoramaSection`**：杂志式中心页，配 `72pt` 细体主标题、三层差速视差（`backdrop` `0.18x`、`title` `0.42x`、`sections` `1.0x`）与循环吸附滑动。
- **`Pivot` 与 `PivotItem`**（及 `lockable_pivot()`）：横向 `46pt` 细体标签页，支持当前页左移无限循环、方向性滑入转场与 `is_locked` 锁定。
- **`NavigationFrame` 与 `use_wp_nav()`**：带返回栈的路由视口（`push`、`push_with`、`pop`、`go_forward`、`replace`、`go_home`、`current`、`can_go_back`、`can_go_forward`、`depth`、`stack`、`forward_stack`），集成 `WpTransition` 转场以及移动端/桌面端手势快捷键。

`WpShell` 还通过可选 `Slot` 属性接收 `action_center`、`lock_screen` 与 `task_switcher` 浮层（由 `action_center_open`、`locked`、`task_switcher_open` 受控驱动），并可通过 `use_wp_shell()` 在子组件内读取 `WpShellController`。

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, IconName, WpTransition};

#[component]
pub fn ChromeApp() -> impl IntoElement {
    wp::init();

    wp::wp_shell()
        .safe_area(true)
        .application_bar(
            wp::application_bar()
                .child(wp::app_bar_button().icon(IconName::Add).label("add"))
                .child(wp::app_bar_menu_item().label("settings")),
        )
        .child(
            wp::navigation_frame()
                .default_route("hub")
                .transition(WpTransition::Turnstile)
                .child(
                    wp::panorama()
                        .title("my hub")
                        .child(
                            wp::panorama_section()
                                .header("featured")
                                .child(wp::body("左右滑动浏览分区")),
                        ),
                ),
        )
}
```

```tsx
import {
  AppBarButton,
  AppBarMenuItem,
  ApplicationBar,
  Body,
  NavigationFrame,
  Panorama,
  PanoramaSection,
  WpShell,
  WpTheme,
} from "nsh-wpui";

export function ChromeApp() {
  WpTheme.applyTheme("dark", "cyan");

  return (
    <WpShell
      safeArea={true}
      applicationBar={
        <ApplicationBar>
          <AppBarButton icon="add" label="add" />
          <AppBarMenuItem label="settings" />
        </ApplicationBar>
      }
    >
      <NavigationFrame defaultRoute="hub" transition="turnstile">
        <Panorama title="my hub">
          <PanoramaSection header="featured">
            <Body text="左右滑动浏览分区" />
          </PanoramaSection>
        </Panorama>
      </NavigationFrame>
    </WpShell>
  );
}
```

## 整机系统壳（`WpOsShell`）

如需开箱即用的完整 Windows Phone 体验，直接挂载 `WpOsShell`：

```rust
use nsh_core::prelude::*;
use nsh_wpui as wp;

#[component]
pub fn PhoneOs() -> impl IntoElement {
    wp::init();
    wp::wp_os_shell()
        .show_hardware_strip(true)
        .initial_locked(false)
        .initial_oobe(false)
}
```

```tsx
import { WpOsShell, WpTheme } from "nsh-wpui";

export function PhoneOs() {
  WpTheme.applyTheme("dark", "cyan");
  return <WpOsShell showHardwareStrip={true} initialLocked={false} initialOobe={false} />;
}
```

`WpOsShell` 内置并串联了以下子系统：

- **`StartScreen`**：Windows Phone 开始屏幕磁贴网格（`more_tiles` 为 `true` 时 6 小列 / 3 中列，为 `false` 时 4 小列 / 2 中列），支持 `StartTileSize`（`Small`、`Medium`、`Wide`、`Large`）、`WpWallpaperPreset`（`MetroLines`、`LumiaPrism`、`AcrylicWave`）或自定义图片 `0.35x` 视差壁纸、`transparent_tiles` 半透明磁贴、`battery_saver` 省电模式下动态磁贴翻面间隔加倍、`launch_wave` 点击错峰启动脉冲，以及编辑模式缩放（`0.88` 缩放 / `0.75` 透明度）/拖拽重排。
- **`AppList`**：带 `"new"` 分组的 A–Z 应用列表，支持搜索过滤（`searchable`、`collapsible_search`）与固定按钮/长按菜单。
- **`ActionCenter`**：下拉抽屉，内置快捷开关（`wifi`、`bluetooth`、非受控模式下自动记忆并恢复无线电状态的 `airplane`、`rotation_lock`、`brightness`、`battery_saver`、`quiet_hours`、`location`、`camera`、`theme`）与按应用分组的可滑动清除通知流。
- **`LockScreen`**：`72pt` 细体时钟、日期、日历下一日程槽位（读取 `/Documents/CalendarNext.json` 或 `calendar` 磁贴）、`LockWallpaperMode`（`BingDaily`、`Accent`、`Photo`）、播放媒体时展示 `media_artwork` 专辑封面壁纸、轻触背景 `-48pt` 弹性上跳提示、角标计数、媒体控制、上滑解锁、`PinPad` 与儿童角。
- **`TaskSwitcher`**：横向多任务卡片切换器，支持点击切换、实时纵向拖滑下滑关闭（跟随位移与透明度渐变及回弹）与 `×` 关闭。
- **全局 HUD 浮层**：`VolumeOverlay`、`PowerOffCurtain`、`CortanaOverlay`（四态同心圆环与顶部 `3pt` Accent 状态带）、`IncomingCallBanner`、`PhoneCallScreen`、`AlarmRingCurtain`、`ResetGearOverlay`、`OobeWizard` 与可选的 `MetroGridHelper`。
- **9 个系统契约选择器**：`FileOpenPicker`、`FileSavePicker`、`FolderPicker`、`SharePicker`、`OpenWithPicker`、`PhotoChooser`、`ContactPicker`、`PhoneNumberChooser` 与 `RingtoneChooser`。
- **21 个内置 Windows Phone 应用**：`SettingsApp`、`PeopleApp`、`PhoneApp`、`MessagingApp`、`OutlookMailApp`、`CalendarApp`、`MusicVideoApp`、`FmRadioApp`、`PhotosApp`、`CameraApp`、`AlarmsApp`、`StoreApp`、`GamesApp`、`FilesApp`、`StorageSenseApp`、`BatterySaverApp`、`CalculatorApp`、`WeatherApp`、`MapsApp`、`BrowserApp` 与 `OfficeApp`。
- **可选 `gallery_slot` 与 `exit_label`**：可将自定义控件目录挂载为开始屏幕上的内置应用，并通过硬件条上的退出按钮触发 `WpOsShellEvent::Exit`。

## 运行时内核（`AppKernel` 与 `WpKernel`）

`src/kernel/mod.rs` 中的 `AppKernel` 是基于 `Rc<RefCell<KernelState>>` 的轻量句柄，既可用于响应式 NSH 组件，也可在无引擎运行时的 `cargo test` 单元测试中直接运行：

- **上下文注入**：`provide_app_kernel(kernel)`、`use_app_kernel()`、`active_kernel()`、`set_active_kernel(kernel)`。
- **响应式桥接**：在组件内调用 `kernel.use_version()`（返回带自动 `cleanup` 的 `ReadSignal<u64>`）或 `kernel.subscribe_in_scope(...)`。从同步 TSX 模块调用发起的变更会延迟合并，并通过 `flush_runtime_effects()` 统一刷新。
- **内存隔离测试**：调用 `AppKernel::in_memory()` 代替 `AppKernel::new()`，避免读写 `nsh_core::data_dir()`。

### 内核子存储

| 子存储 | 职责 | 核心方法 |
| --- | --- | --- |
| **`Vfs`**（`kernel.vfs()`） | 内存层级虚拟文件系统，预置 `/Documents`、`/Downloads`、`/Music`、`/Videos`、`/Ringtones`、`/Pictures/{Camera Roll,Saved Pictures,Screenshots}` | `list`、`stat`、`exists`、`mkdir`、`write_text`、`read_text`、`remove`、`rename`、`move_path`、`copy_path`、`walk`、`find_by_mime`、`unique_path`、`usage_by_category` |
| **`SettingsStore`**（`kernel.settings()`） | 持久化/内存 `SettingsData`（主题、强调色、`more_tiles`、壁纸、`lock_pin`、`h24`、单位、无线电、亮度、音量、震动、音效、单手模式、快捷操作、`first_run`） | `data`、`with_data`、`update`、`get_string`、`set_string`、`sync_theme`、`flush_theme_sync`、`register_feedback_hook` |
| **`AppManifest`**（`builtin_manifests()`） | 包含 **22** 个内置清单的目录（上述 21 个应用加上 `"cortana"`），支持通过 `register_manifest` 动态注册 | `matches_query`、`handles_target` 与链式构建方法（`category`、`preinstalled`、`removable`、`accent`、`default_tile`、`handles`、`share_target`、`fullscreen`、`rating`、`keywords`） |
| **`LiveTileStore`**（`kernel.tiles()`） | 开始屏幕固定磁贴记录与实时更新 | `tiles`、`records`、`record`、`is_pinned`、`pin`、`pin_record`、`unpin`、`resize`、`reorder`、`push_update` |
| **`ActionCenterBus`**（`kernel.notifications()`） | 操作中心通知流与运行时横幅 Toast 队列 | `notifications`、`push`、`push_with_args`、`dismiss`、`clear_all`、`clear_app`、`unread_count`、`mark_read`、`args_for` |
| **`AppLifecycle`**（`kernel.lifecycle()`） | 应用安装态、运行/挂起实例与 Windows Phone 打开者返回栈 | `manifests`、`installed`、`is_installed`、`new_apps`、`running`、`backstack`、`foreground`、`foreground_id`、`install`、`uninstall`、`launch`、`suspend`、`resume`、`switch_to`、`close`、`go_home`、`go_back` |

### TSX `WpKernel` 模块

所有内核能力均通过 `WpKernel` 同步暴露给 TSX：

- **应用与生命周期**：`apps()`、`installedApps()`、`install(id)`、`uninstall(id)`、`launch(id, args?)`、`goHome()`、`goBack()`、`running()`、`backstack()`。
- **系统设置**：`getSetting(key)`、`setSetting(key, val)`（同时兼容 `snake_case` 与 `camelCase` 键名）。
- **磁贴与通知**：`pushTileUpdate(id, update)`、`notify(item)`、`notifications()`、`dismissNotification(id)`、`clearNotifications()`。
- **虚拟文件系统**：`vfsList(dir)`、`vfsRead(path)`、`vfsWrite(path, mime, text)`、`vfsMkdir(dir)`、`vfsRemove(path)`、`vfsUsage()`。
- **变更订阅**：`onChange((version) => ...)`，返回取消订阅函数。

```tsx
import { WpKernel } from "nsh-wpui";

const docs = WpKernel.vfsList("/Documents");
WpKernel.vfsWrite("/Documents/Note.txt", "text/plain", "Hello Windows Phone");

WpKernel.pushTileUpdate("outlook", {
  count: 7,
  subtitle: "收件箱已更新",
  backTitle: "团队",
  backContent: "10 分钟后站会",
});

WpKernel.setSetting("accent", "emerald");
const stop = WpKernel.onChange((version) => {
  console.log("kernel version", version, docs.length);
});
stop();
```
