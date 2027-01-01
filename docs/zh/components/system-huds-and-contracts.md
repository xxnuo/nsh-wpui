---
title: "系统浮层与契约选择器"
description: "ActionCenter、LockScreen、GlanceScreen、SplashScreen、CharmsBar、TaskSwitcher、VolumeOverlay、PowerOffCurtain、AlarmRingCurtain、ResetGearOverlay、CortanaOverlay、IncomingCallBanner、PhoneCallScreen、OobeWizard 与 9 个 Windows Phone 系统契约选择器。"
section: components
order: 10
galleryCategory: "overlays"
---

Windows Phone 通过系统级 HUD 层与全屏契约选择器覆盖在应用之上。所有契约选择器均统一暴露 `open` / `default_open` 可见性属性，以及 `Cancel` 与 `OpenChange(bool)` 事件，并在底部提供 Metro 圆形确认/取消按钮。

本页覆盖系统 HUD（`ActionCenter`、`ActionCenterToggle`、`LockScreen`、`GlanceScreen`、`SplashScreen`、`CharmsBar`、`TaskSwitcher`、`VolumeOverlay`、`PowerOffCurtain`、`AlarmRingCurtain`、`ResetGearOverlay`、`CortanaOverlay`、`IncomingCallBanner`、`PhoneCallScreen`、`OobeWizard`）以及全部 9 个已实现的契约选择器（`SharePicker`、`FileOpenPicker`、`FileSavePicker`、`FolderPicker`、`OpenWithPicker`、`ContactPicker`、`PhoneNumberChooser`、`PhotoChooser`、`RingtoneChooser`）。

> **命名说明：** 本库未单独导出 `CameraCaptureTask`、`RingtonePicker` 或 `AccountPicker` 组件。铃声选择请使用 `RingtoneChooser`；拍照捕获请使用 `CameraViewfinder` 或 `PhotoChooser`（响应 `onOpenCamera`）。

## 用法

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, SharePayload};

let action_open = signal(false);
let share_open = signal(false);
let file_open = signal(false);

view()
    .flex_col()
    .gap(px(12.0))
    .child(
        wp::action_center()
            .open(move || Some(action_open.get()))
            .on_open_change(move |o: &bool| action_open.set(*o))
            .battery_percent(Some(88))
            .time_text("09:41"),
    )
    .child(
        wp::volume_overlay()
            .default_ringer_volume(18)
            .default_media_volume(20)
            .auto_hide_ms(3000),
    )
    .child(
        wp::share_picker()
            .open(move || Some(share_open.get()))
            .payload(SharePayload {
                title: "Metro 设计".into(),
                text: Some("Windows Phone UI".into()),
                ..Default::default()
            })
            .on_open_change(move |o: &bool| share_open.set(*o)),
    )
    .child(
        wp::file_open_picker()
            .open(move || Some(file_open.get()))
            .accept(".md,.txt")
            .on_open_change(move |o: &bool| file_open.set(*o)),
    )
```

```tsx
import { createSignal } from "nsh";
import {
  ActionCenter,
  ActionCenterToggle,
  ContactPicker,
  CortanaOverlay,
  FileOpenPicker,
  FileSavePicker,
  FolderPicker,
  IncomingCallBanner,
  LockScreen,
  OobeWizard,
  OpenWithPicker,
  PhoneCallScreen,
  PhoneNumberChooser,
  PhotoChooser,
  PowerOffCurtain,
  RingtoneChooser,
  SharePicker,
  TaskSwitcher,
  VolumeOverlay,
} from "nsh-wpui";

export function SystemHudsExample() {
  const [acOpen, setAcOpen] = createSignal(false);
  const [locked, setLocked] = createSignal(false);
  const [shareOpen, setShareOpen] = createSignal(false);

  return (
    <>
      <ActionCenter open={acOpen()} batteryPercent={88} onOpenChange={setAcOpen}>
        <ActionCenterToggle label="wi-fi" icon="wifi" defaultActive />
      </ActionCenter>

      <LockScreen locked={locked()} time="09:41" date="12月20日 星期六" onLockedChange={setLocked} />
      <TaskSwitcher open={false} tasks={[]} />
      <VolumeOverlay defaultRingerVolume={18} defaultMediaVolume={20} autoHideMs={3000} />
      <PowerOffCurtain open={false} threshold={140} />
      <CortanaOverlay open={false} showNotebook />
      <IncomingCallBanner open={false} callerName="Alex Morgan" callerNumber="+1 555-0100" />
      <PhoneCallScreen open={false} callerName="Alex Morgan" callerNumber="+1 555-0100" durationSeconds={42} />
      <OobeWizard open={false} initialName="Lumia owner" />

      <SharePicker open={shareOpen()} onOpenChange={setShareOpen} />
      <FileOpenPicker open={false} accept=".png,.jpg" multiple />
      <FileSavePicker open={false} defaultName="note.txt" />
      <FolderPicker open={false} allowCreate />
      <OpenWithPicker open={false} filePath="/Documents/readme.md" />
      <ContactPicker open={false} multiple />
      <PhoneNumberChooser open={false} />
      <PhotoChooser open={false} multiple />
      <RingtoneChooser open={false} />
    </>
  );
}
```

## 系统 HUD 组件

- `ActionCenter`：`open`/`default_open`、`quick_actions`（`Option<Vec<QuickActionItem>>`）、`notifications`（`Vec<NotificationItem>`）、`battery_percent`、`charging`、`time_text`、`date_text`、`children`。事件：`OpenChange(bool)`、`QuickAction(SharedString)`、`NotificationPress(SharedString)`、`NotificationDismiss(SharedString)`、`ClearAll`、`AllSettings`。非受控模式下开启 `"airplane"` 快捷开关会自动记录并关闭 `wifi`/`bluetooth`/`cellular`，关闭飞行模式时自动恢复原状态。
- `ActionCenterToggle`：`label`、`icon`（`IconName::Settings`）、`active`/`default_active`、`detail`、`disabled`。事件：`Change(bool)`。
- `LockScreen`：`locked`/`default_locked`（`true`）、`time`、`date`、`detail`、`badges`、`media_title`、`media_artist`、`media_playing`、`media_artwork`（`Option<SharedString>`，在 `media_playing` 为 `true` 时作为锁屏壁纸展示并叠加轻度遮罩）、`wallpaper_accent`、`wallpaper_mode`（`LockWallpaperMode`）、`wallpaper_src`、`wallpaper_caption`、`calendar_title`、`calendar_time`、`calendar_location`、`pin_required`、`expected_pin`、`kids_corner_enabled`、`kids_apps`、`children`。事件：`LockedChange(bool)`、`Unlock`、`PinVerify(SharedString)`、`PinSuccess`、`PinFailure`、`KidsCornerLaunch(SharedString)`、`MediaToggle`、`MediaNext`、`MediaPrev`。轻触锁屏背景会触发经典 WP8.1 `-48pt` 向上弹性提示跳动。
- `GlanceScreen`（`src/ui/metro_shell.rs`）：Nokia Lumia / WP8 低功耗 OLED 概览待机屏幕，带 `72pt` Light 等宽时钟、夜间语义着色（`GlanceNightColor`：`"default"` | `"red"` | `"green"` | `"blue"` | `"accent"`）、防烧屏位移（`shift_step` `0..=2`）、充电/静音图标与通知角标条（`GlanceNotification { icon, count, label? }`）。
  - Props：`open`（`false`）、`time_text`（`"10:42"`）、`date_text`、`status_text`、`notifications`（`Vec<GlanceNotification>`）、`charging`（`false`）、`muted`（`false`）、`night_color`（`GlanceNightColor`）、`shift_step`（`0`）、`dimmed`（`true`）。
  - 事件：`Wake`（`onWake`）、`OpenChange(bool)`（`onOpenChange(open)`）。
- `SplashScreen`（`src/ui/metro_shell.rs`）：Windows Phone / Windows 8 全屏强调色启动页与扩展启动页，支持居中 `WindowsLogo` 或图标徽标、`PerformanceProgressBar` 与 `splash_out` 放大淡出退场。
  - Props：`open`（`false`）、`title`、`subtitle`、`icon`（`Option<IconName>`）、`use_windows_logo`（`false`）、`accent`（`Option<WpAccent>`）、`loading`（`true`）、`dismissible`（`false`）、`children`。
  - 事件：`Dismiss`（`onDismiss`）、`OpenChange(bool)`（`onOpenChange(open)`）。
- `CharmsBar`（`src/ui/metro_shell.rs`）：Windows 8 右侧停靠 `88pt` 垂直超级按钮栏（`CharmKind`：`"search"` | `"share"` | `"start"` | `"devices"` | `"settings"`），配左下角经典时钟/日期/Wi-Fi/电量浮卡。
  - Props：`open`（`false`）、`active_charm`（`Option<CharmKind>`）、`time_text`（`"10:42"`）、`date_text`（`"Friday, January 1"`）、`network_label`、`battery_percent`（`Some(85)`）、`show_clock_card`（`true`）、`light_dismiss`（`true`）。
  - 事件：`CharmClick(CharmKind)`（`onCharmClick(charm)`）、`OpenChange(bool)`（`onOpenChange(open)`）、`Close`（`onClose`）。
- `TaskSwitcher`：`open`/`default_open`、`tasks`（`Vec<TaskCard>`）、`empty_label`。事件：`OpenChange(bool)`、`Select(SharedString)`、`CloseTask(SharedString)`。任务卡片实时响应向下拖拽位移与透明度衰减（`1.0 -> 0.15`），超过 `64pt` 触发关闭，未达阈值则弹性回位。
- `VolumeOverlay`：双通道 `0..=30` 音量面板 —— `open`/`default_open`、`ringer_volume`/`default_ringer_volume`（`18`）、`media_volume`/`default_media_volume`（`20`）、`expanded`/`default_expanded`、`vibrate`/`default_vibrate`（`true`）、`silent`、`media_title`、`media_artist`、`media_playing`、`auto_hide_ms`（`3000`）。事件：`OpenChange(bool)`、`RingerChange(u32)`、`MediaChange(u32)`、`VibrateChange(bool)`、`ExpandedChange(bool)`、`MediaToggle`、`MediaPrev`、`MediaNext`。
- `PowerOffCurtain`：下滑关机幕布 —— `open`/`default_open`、`threshold`（`140.0`）。事件：`OpenChange(bool)`、`PowerOff`、`Cancel`。
- `AlarmRingCurtain`（`src/ui/wp_experience.rs`）：高优先级全屏 Accent WP8.1 响铃闹钟幕布，带顶部铰链 `Swivel` 进出场、抖动闹铃图标、展开自动播放可选 `WpSound` 铃声、贪睡时长循环选择器以及等宽 `2pt` 贪睡/关闭按钮。
  - Props：`open`（`Option<bool>`）、`default_open`（`false`）、`time`（`"07:00"`）、`label`（`"Wake up"`）、`ringtone`（`Option<WpSound>`）、`snooze_options`（`[5, 10, 15, 30]`）、`default_snooze_minutes`（`10`）、`dismiss_label`（`"dismiss"`）、`snooze_label`（`"snooze"`）。
  - 事件：`OpenChange(bool)`（`onOpenChange({ open })`）、`Dismiss`、`Snooze(u32)`（`onSnooze({ minutes })`）、`SnoozeMinutesChange(u32)`（`onSnoozeMinutesChange({ minutes })`）。
- `ResetGearOverlay`（`src/ui/wp_experience.rs`）：经典 WP8 系统更新与重置浮层，内置物理啮合双向对转矢量齿轮、完成/错误状态图标及确定/不确定 `4pt` Accent 进度轨道。
  - `ResetGearState`：`"spinning"`（默认）| `"completed"` | `"error"`。
  - Props：`open`（`Option<bool>`）、`default_open`（`false`）、`state`（`ResetGearState`）、`progress`（`Option<f32>`）、`title`、`subtitle`、`dismissible`（`false`）。
  - 事件：`OpenChange(bool)`（`onOpenChange({ open })`）。
- `CortanaOverlay`：`open`/`default_open`、`owner_name`、`state`（`Option<CortanaState>`）、`query`、`cards`（`Vec<CortanaCard>`）、`show_notebook`（`true`）。事件：`OpenChange(bool)`、`Submit(SharedString)`、`VoiceToggle`、`CardAction(SharedString)`、`OpenNotebook`。内置四态（`Idle` / `Listening` / `Thinking` / `Speaking`）同心圆环呼吸/波纹/旋转动效与 WP8.1 标志性顶部全宽 `3pt` Accent 状态带。
- `IncomingCallBanner`：`open`/`default_open`、`caller_name`、`caller_number`、`caller_label`。事件：`OpenChange(bool)`、`Answer`、`Ignore`、`TextReply`。
- `PhoneCallScreen`：6 键通话界面与内置 DTMF `PhoneDialerPad` —— `open`、`caller_name`、`caller_number`、`call_state`（`PhoneCallState`）、`duration_seconds`、`muted`、`speaker`、`on_hold`、`bluetooth`、`keypad_open`。事件：`EndCall`、`MuteToggle(bool)`、`SpeakerToggle(bool)`、`HoldToggle(bool)`、`BluetoothToggle(bool)`、`AddCall`、`Dtmf(SharedString)`。
- `OobeWizard`：4 步 Turnstile 首次开机向导 —— `open`/`default_open`、`initial_name`（`"Lumia owner"`）、`initial_accent`（`WpAccent`）、`initial_mode`（`ThemeMode`）。事件：`StepChange(u32)`、`Complete { owner_name, mode, accent, location, cortana, sounds }`、`Cancel`。

## 系统契约选择器（`src/ui/contract_pickers.rs`）

| 选择器 | 专有 Props（除 `open`/`default_open`） | 专有事件（除 `Cancel`、`OpenChange(bool)`） |
| --- | --- | --- |
| `SharePicker` | `payload`（`SharePayload`）、`targets`（`Vec<ShareTargetApp>`） | `ShareApp(SharedString)`、`CopyText`、`SaveToDevice` |
| `FileOpenPicker` | `accept`、`multiple`、`start_dir`、`entries`（`Vec<PickerFileEntry>`） | `Pick(Vec<PickerFileEntry>)` |
| `FileSavePicker` | `default_name`、`start_dir`、`entries`（`Vec<PickerFileEntry>`） | `Save(SharedString)`（`path`） |
| `FolderPicker` | `start_dir`、`entries`、`allow_create`（`true`） | `Pick(SharedString)`、`CreateFolder(SharedString)` |
| `OpenWithPicker` | `file_path`、`mime`、`apps`（`Vec<OpenWithApp>`） | `SelectApp(SharedString)`、`SearchStore` |
| `ContactPicker` | `multiple`、`contacts`（`Vec<PickerContactItem>`） | `Pick(Vec<PickerContactItem>)` |
| `PhoneNumberChooser` | `contacts`（`Vec<PickerContactItem>`） | `Pick(PickerPhoneChoice)` |
| `PhotoChooser` | `multiple`、`photos`（`Vec<PickerPhotoItem>`） | `Pick(Vec<PickerPhotoItem>)`、`OpenCamera` |
| `RingtoneChooser` | `selected`、`ringtones`（`Vec<PickerRingtoneItem>`） | `Pick(SharedString)`、`Preview(SharedString)` |

## 交互说明

### 移动端触控
- `LockScreen` 支持上滑解锁/拉起 `PinPad`、轻触背景 `-48pt` 弹性上跳提示，以及左滑进入儿童园地（Kid's Corner）。
- `TaskSwitcher` 任务卡片支持实时纵向拖滑跟随与透明渐变，下滑超过 `64pt` 关闭，松手未达阈值自动弹回。
- `PowerOffCurtain` 需下滑超过 `threshold`（默认 `140pt`）后触发 `PowerOff`。
- `ActionCenter` 通知支持横滑消除；所有契约选择器将圆形确认/取消按钮固定在底部。

### 桌面端键盘与鼠标
- `VolumeOverlay` 在 `auto_hide_ms` 后自动收起（设为 `0` 保持常显），点击展开箭头切换双通道音量。
- `CortanaOverlay`、`TaskSwitcher` 与全部 9 个契约选择器支持鼠标点选及 `Escape` / 取消关闭。
