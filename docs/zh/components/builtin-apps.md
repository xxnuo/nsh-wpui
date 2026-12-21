---
title: "内置应用与系统外壳"
description: "WpOsShell 与全部 21 款接入 WpKernel（VFS、SettingsStore、LiveTileStore、ActionCenterBus 与 AppLifecycle）的内置 Windows Phone 应用。"
section: components
order: 13
galleryCategory: "os"
---

`WpOsShell` 是开箱即用的完整 Windows Phone (Metro & Modern UI) 操作系统外壳，统一串联 `WpKernel`、`WpShell`、`StatusBar`、`StartScreen`、`AppList`、`LockScreen`、`ActionCenter`、`TaskSwitcher`、全部全局 HUD 浮层、全部 9 个系统契约选择器以及 21 款内置应用。每款应用也支持在 Rust 或 TSX 中独立挂载。

## 用法

```rust
use nsh_core::prelude::*;
use nsh_wpui as wp;

// 完整开箱即用的 Windows Phone (Metro & Modern UI) 系统外壳
wp::wp_os_shell()
    .initial_locked(false)
    .initial_oobe(false)
    .show_hardware_strip(true)
    .on_app_launch(|id: &SharedString| { /* 应用已启动 */ })
    .on_exit(|_| { /* 返回宿主应用 */ })

// 也可独立挂载任意内置应用：
// wp::settings_app().initial_tab("system")
// wp::calculator_app()
```

```tsx
import { SettingsApp, WeatherApp, WpOsShell } from "nsh-wpui";

export function OsShellExample() {
  return (
    <WpOsShell
      initialLocked={false}
      initialOobe={false}
      defaultShowGridHelper={false}
      showHardwareStrip
      onAppLaunch={(id) => console.log("Launched:", id)}
      onLockedChange={() => {}}
      onPowerOff={() => {}}
      onExit={() => {}}
    />
  );
}

export function StandaloneAppExample() {
  return (
    <>
      <SettingsApp initialTab="system" onClose={() => {}} />
      <WeatherApp initialTab="now" onCityChange={() => {}} />
    </>
  );
}
```

## WpOsShell

### Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `initial_locked` | `initialLocked` | `bool` | `false` | 启动时是否进入锁屏 `LockScreen`。 |
| `initial_oobe` | `initialOobe` | `bool` | `false` | 启动时是否先进入 4 步 `OobeWizard` 初始化向导。 |
| `show_grid_helper` | `showGridHelper` | `Option<bool>` | `None` | 受控 `MetroGridHelper` 红色辅助网格开关。 |
| `default_show_grid_helper` | `defaultShowGridHelper` | `bool` | `false` | 初始网格显示状态。 |
| `show_hardware_strip` | `showHardwareStrip` | `bool` | `false` | 显示可选的模拟电源/音量侧键条。 |
| `gallery_slot` | `gallerySlot` | `Option<Slot>` | `None` | 可选的宿主展廊页面插槽。 |
| `exit_label` | `exitLabel` | `Option<SharedString>` | `None` | 退出外壳按钮文案。 |

### Events

| Rust 变体 | TSX 回调 | 载荷 | 说明 |
| --- | --- | --- | --- |
| `AppLaunch(SharedString)` | `onAppLaunch` | `id: string` | 从开始屏幕、应用列表或 Cortana 启动应用时触发。 |
| `PowerOff` | `onPowerOff` | — | `PowerOffCurtain` 滑过关机阈值时触发。 |
| `LockedChange(bool)` | `onLockedChange` | `locked: boolean` | 锁屏状态变更时触发。 |
| `Exit` | `onExit` | — | 用户点击退出外壳操作时触发。 |

## 全部 21 款内置 Windows Phone 应用

所有内置应用均接受 `initial_tab`（`initialTab: string | null`，默认 `None`）以指定初始打开的 Pivot 或 Panorama 分页。

| 应用组件 | 源码模块 | 事件（真实 Rust 变体 / 载荷） | 功能概要 |
| --- | --- | --- | --- |
| `SettingsApp` | `src/apps/settings.rs` | `Close` | `system` / `applications` Pivot，直连 `SettingsStore`。 |
| `PeopleApp` | `src/apps/people.rs` | `Close` | A–Z `JumpList` 联系人中心，支持通话/短信/邮件联动。 |
| `OutlookMailApp` | `src/apps/outlook_calendar.rs` | `Close` | 邮件阅读与撰写，集成 `FileOpenPicker`、`SharePicker` 与动态磁贴同步。 |
| `CalendarApp` | `src/apps/outlook_calendar.rs` | `Close` | 日程/日/周/月视图，将下个日程推送至 `LockScreen`。 |
| `PhoneApp` | `src/apps/phone_messaging.rs` | `Close` | 通话记录、速拨及 T9 `PhoneDialerPad`。 |
| `MessagingApp` | `src/apps/phone_messaging.rs` | `Close` | `MessageGroup`/`Bubble` 会话、`WordFlowKeyboard` 与 `PhotoChooser`。 |
| `PhotosApp` | `src/apps/photos_camera.rs` | `OpenCamera`、`SetWallpaper { target, path }` | 读取 `Vfs` `/Pictures/*`，支持设为锁屏或开始屏幕壁纸。 |
| `CameraApp` | `src/apps/photos_camera.rs` | `PhotoSaved(path)`、`OpenPhotos` | 封装 `CameraViewfinder` 与 `Lens`，将照片写入 `Vfs`。 |
| `MusicVideoApp` | `src/apps/zune_radio.rs` | `TrackChange { title, artist }`、`PlayStateChange(playing)` | Zune 音乐视频中心，联动 `VolumeOverlay` 与 `LockScreen`。 |
| `FmRadioApp` | `src/apps/zune_radio.rs` | `FrequencyChange(mhz)`、`PowerChange(powered)` | `87.5–108.0 MHz` 调谐器、电台预设、RDS 显示与扬声器切换。 |
| `MapsApp` | `src/apps/utilities.rs` | `PlaceSelected(place_id)` | 内置矢量 `Map`、图钉、图层切换与路线预览。 |
| `BrowserApp` | `src/apps/utilities.rs` | `Navigated(url)` | 底部地址栏、多标签、收藏夹、历史记录与阅读视图。 |
| `StoreApp` | `src/apps/store_games.rs` | `AppInstalled(id)`、`AppUninstalled(id)`、`AppLaunched(id)` | Panorama 应用商店，管理 `WpKernel` 应用安装与卸载。 |
| `GamesApp` | `src/apps/store_games.rs` | `AchievementUnlocked(id)`、`PuzzleSolved(moves)` | Xbox 玩家分数卡及可玩 Metro 15 拼图小游戏。 |
| `OfficeApp` | `src/apps/utilities.rs` | `DocumentSaved(path)` | `.wdoc`/`.wxls`/`.one` `Vfs` 编辑及内置 `InkPresenter`。 |
| `FilesApp` | `src/apps/utilities.rs` | `OpenFile { path, app_id }` | `Vfs` 文件管理器，集成 `OpenWithPicker`、`SharePicker`、`FileSavePicker`。 |
| `CalculatorApp` | `src/apps/utilities.rs` | `Evaluated(result)` | 标准与科学计算器，采用 `tabular_nums` 显示。 |
| `AlarmsApp` | `src/apps/alarms.rs` | `AlarmToggled { id, enabled }`、`TimerCompleted` | 闹钟、计时器、秒表计次、世界时钟及 `RingtoneChooser`。 |
| `WeatherApp` | `src/apps/utilities.rs` | `CityChange(city)` | 小时 `LineChart`、7 天预报与动态磁贴同步。 |
| `BatterySaverApp` | `src/apps/utilities.rs` | `BatterySaverChange(enabled)` | 电量仪表、续航估算与 `battery_saver` 系统开关。 |
| `StorageSenseApp` | `src/apps/utilities.rs` | `TempCleaned(bytes_freed)` | 实时读取 `Vfs::usage_by_category()` 并用 `BarChart` 展示与清理缓存。 |

## 交互说明

### 移动端触控
- `WpOsShell` 还原原生 Windows Phone 操作：下拉 `StatusBar` 打开 `ActionCenter`，长按返回键进入 `TaskSwitcher`，长按 Start 键进入单手模式，上滑解锁 `LockScreen`。
- 全部 21 款应用共享同一 `WpKernel` 实例（`Vfs`、`SettingsStore`、`LiveTileStore`、`ActionCenterBus`），在一个应用中的修改（如主题色切换或相机拍照）会实时反映到整个系统外壳中。

### 桌面端键盘与鼠标
- 在没有实体侧键的桌面环境调试电源或音量面板时，可开启 `show_hardware_strip`。
- 桌面端键盘导航、`Alt+Left` 返回历史与鼠标点击在开始屏幕磁贴、应用列表搜索和独立应用视图中均可顺畅运行。
