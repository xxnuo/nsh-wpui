---
title: "System HUDs & Contracts"
description: "ActionCenter, LockScreen, GlanceScreen, SplashScreen, CharmsBar, TaskSwitcher, VolumeOverlay, PowerOffCurtain, CortanaOverlay, IncomingCallBanner, PhoneCallScreen, OobeWizard, and the 9 Windows Phone system contract pickers."
section: components
order: 10
galleryCategory: "overlays"
---

Windows Phone overlays system-wide chrome above running applications via dedicated HUD layers and full-screen picker contracts. All contract pickers expose consistent `open` / `default_open` visibility, `Cancel`, and `OpenChange(bool)` events alongside Metro AppBar confirmation actions.

This page covers the system HUDs (`ActionCenter`, `ActionCenterToggle`, `LockScreen`, `GlanceScreen`, `SplashScreen`, `CharmsBar`, `TaskSwitcher`, `VolumeOverlay`, `PowerOffCurtain`, `CortanaOverlay`, `IncomingCallBanner`, `PhoneCallScreen`, `OobeWizard`) and all 9 implemented contract pickers (`SharePicker`, `FileOpenPicker`, `FileSavePicker`, `FolderPicker`, `OpenWithPicker`, `ContactPicker`, `PhoneNumberChooser`, `PhotoChooser`, `RingtoneChooser`).

> **Note on naming:** This library does not export separate `CameraCaptureTask`, `RingtonePicker`, or `AccountPicker` components. Use `RingtoneChooser` for ringtone selection, and `CameraViewfinder` or `PhotoChooser` (`onOpenCamera`) for photo capture flows.

## Usage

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
                title: "Metro design".into(),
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

      <LockScreen locked={locked()} time="09:41" date="Saturday, December 20" onLockedChange={setLocked} />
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

## System HUDs

- `ActionCenter`: `open`/`default_open`, `quick_actions` (`Option<Vec<QuickActionItem>>`), `notifications` (`Vec<NotificationItem>`), `battery_percent`, `charging`, `time_text`, `date_text`, `children`. Events: `OpenChange(bool)`, `QuickAction(SharedString)`, `NotificationPress(SharedString)`, `NotificationDismiss(SharedString)`, `ClearAll`, `AllSettings`.
- `ActionCenterToggle`: `label`, `icon` (`IconName::Settings`), `active`/`default_active`, `detail`, `disabled`. Event: `Change(bool)`.
- `LockScreen`: `locked`/`default_locked` (`true`), `time`, `date`, `detail`, `badges`, `media_title`, `media_artist`, `media_playing`, `wallpaper_accent`, `wallpaper_mode` (`LockWallpaperMode`), `wallpaper_src`, `wallpaper_caption`, `calendar_title`, `calendar_time`, `calendar_location`, `pin_required`, `expected_pin`, `kids_corner_enabled`, `kids_apps`, `children`. Events: `LockedChange(bool)`, `Unlock`, `PinVerify(SharedString)`, `PinSuccess`, `PinFailure`, `KidsCornerLaunch(SharedString)`, `MediaToggle`, `MediaNext`, `MediaPrev`.
- `GlanceScreen` (`src/ui/metro_shell.rs`): Nokia Lumia / WP8 low-power OLED standby screen with `72pt` Light `tabular_nums` clock, semantic night-mode colors (`GlanceNightColor`: `"default"` | `"red"` | `"green"` | `"blue"` | `"accent"`), burn-in `shift_step` (`0..=2`), charging/muted glyphs, and notification badges (`GlanceNotification { icon, count, label? }`).
  - Props: `open` (`false`), `time_text` (`"10:42"`), `date_text`, `status_text`, `notifications` (`Vec<GlanceNotification>`), `charging` (`false`), `muted` (`false`), `night_color` (`GlanceNightColor`), `shift_step` (`0`), `dimmed` (`true`).
  - Events: `Wake` (`onWake`), `OpenChange(bool)` (`onOpenChange(open)`).
- `SplashScreen` (`src/ui/metro_shell.rs`): Windows Phone / Windows 8 full-screen accent launch & extended splash screen with optional `WindowsLogo` / icon emblem, `PerformanceProgressBar`, and `splash_out` zoom-fade exit transition.
  - Props: `open` (`false`), `title`, `subtitle`, `icon` (`Option<IconName>`), `use_windows_logo` (`false`), `accent` (`Option<WpAccent>`), `loading` (`true`), `dismissible` (`false`), `children`.
  - Events: `Dismiss` (`onDismiss`), `OpenChange(bool)` (`onOpenChange(open)`).
- `CharmsBar` (`src/ui/metro_shell.rs`): Windows 8 right-docked `88pt` vertical Charms bar (`CharmKind`: `"search"` | `"share"` | `"start"` | `"devices"` | `"settings"`) paired with the iconic bottom-left floating clock/date/Wi-Fi/battery card.
  - Props: `open` (`false`), `active_charm` (`Option<CharmKind>`), `time_text` (`"10:42"`), `date_text` (`"Friday, January 1"`), `network_label`, `battery_percent` (`Some(85)`), `show_clock_card` (`true`), `light_dismiss` (`true`).
  - Events: `CharmClick(CharmKind)` (`onCharmClick(charm)`), `OpenChange(bool)` (`onOpenChange(open)`), `Close` (`onClose`).
- `TaskSwitcher`: `open`/`default_open`, `tasks` (`Vec<TaskCard>`), `empty_label`. Events: `OpenChange(bool)`, `Select(SharedString)`, `CloseTask(SharedString)`.
- `VolumeOverlay`: dual-channel `0..=30` UVC — `open`/`default_open`, `ringer_volume`/`default_ringer_volume` (`18`), `media_volume`/`default_media_volume` (`20`), `expanded`/`default_expanded`, `vibrate`/`default_vibrate` (`true`), `silent`, `media_title`, `media_artist`, `media_playing`, `auto_hide_ms` (`3000`). Events: `OpenChange(bool)`, `RingerChange(u32)`, `MediaChange(u32)`, `VibrateChange(bool)`, `ExpandedChange(bool)`, `MediaToggle`, `MediaPrev`, `MediaNext`.
- `PowerOffCurtain`: drag-down curtain — `open`/`default_open`, `threshold` (`140.0`). Events: `OpenChange(bool)`, `PowerOff`, `Cancel`.
- `CortanaOverlay`: `open`/`default_open`, `owner_name`, `state` (`Option<CortanaState>`), `query`, `cards` (`Vec<CortanaCard>`), `show_notebook` (`true`). Events: `OpenChange(bool)`, `Submit(SharedString)`, `VoiceToggle`, `CardAction(SharedString)`, `OpenNotebook`.
- `IncomingCallBanner`: `open`/`default_open`, `caller_name`, `caller_number`, `caller_label`. Events: `OpenChange(bool)`, `Answer`, `Ignore`, `TextReply`.
- `PhoneCallScreen`: 6-button call UI + inline DTMF `PhoneDialerPad` — `open`, `caller_name`, `caller_number`, `call_state` (`PhoneCallState`), `duration_seconds`, `muted`, `speaker`, `on_hold`, `bluetooth`, `keypad_open`. Events: `EndCall`, `MuteToggle(bool)`, `SpeakerToggle(bool)`, `HoldToggle(bool)`, `BluetoothToggle(bool)`, `AddCall`, `Dtmf(SharedString)`.
- `OobeWizard`: 4-step Turnstile setup — `open`/`default_open`, `initial_name` (`"Lumia owner"`), `initial_accent` (`WpAccent`), `initial_mode` (`ThemeMode`). Events: `StepChange(u32)`, `Complete { owner_name, mode, accent, location, cortana, sounds }`, `Cancel`.

## System Contract Pickers (`src/ui/contract_pickers.rs`)

| Picker | Extra props (beyond `open`/`default_open`) | Events (beyond `Cancel`, `OpenChange(bool)`) |
| --- | --- | --- |
| `SharePicker` | `payload` (`SharePayload`), `targets` (`Vec<ShareTargetApp>`) | `ShareApp(SharedString)`, `CopyText`, `SaveToDevice` |
| `FileOpenPicker` | `accept`, `multiple`, `start_dir`, `entries` (`Vec<PickerFileEntry>`) | `Pick(Vec<PickerFileEntry>)` |
| `FileSavePicker` | `default_name`, `start_dir`, `entries` (`Vec<PickerFileEntry>`) | `Save(SharedString)` (`path`) |
| `FolderPicker` | `start_dir`, `entries`, `allow_create` (`true`) | `Pick(SharedString)`, `CreateFolder(SharedString)` |
| `OpenWithPicker` | `file_path`, `mime`, `apps` (`Vec<OpenWithApp>`) | `SelectApp(SharedString)`, `SearchStore` |
| `ContactPicker` | `multiple`, `contacts` (`Vec<PickerContactItem>`) | `Pick(Vec<PickerContactItem>)` |
| `PhoneNumberChooser` | `contacts` (`Vec<PickerContactItem>`) | `Pick(PickerPhoneChoice)` |
| `PhotoChooser` | `multiple`, `photos` (`Vec<PickerPhotoItem>`) | `Pick(Vec<PickerPhotoItem>)`, `OpenCamera` |
| `RingtoneChooser` | `selected`, `ringtones` (`Vec<PickerRingtoneItem>`) | `Pick(SharedString)`, `Preview(SharedString)` |

## Interaction Notes

### Mobile Touch
- `LockScreen` tracks upward drag gestures to reveal the dashboard or `PinPad`, and supports left-swipe into Kid's Corner.
- `PowerOffCurtain` tracks downward drag across `threshold` (`140pt`) before emitting `PowerOff`.
- `ActionCenter` notifications swipe horizontally to dismiss; contract pickers dock circular confirm/cancel AppBar buttons at the bottom.

### Desktop Keyboard & Mouse
- `VolumeOverlay` auto-dismisses after `auto_hide_ms` (`0` keeps it open) and supports clicking the chevron to expand dual channels.
- `CortanaOverlay`, `TaskSwitcher`, and all 9 contract pickers support mouse click selection and `Escape` / cancel dismissal.
