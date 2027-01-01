---
title: "Overlays & Menus"
description: "ContentDialog, Dialog, AlertDialog, CustomMessageBox, InputPrompt, PasswordInputPrompt, MessagePrompt, AboutPrompt, AppBarPrompt, ToastPrompt, Flyout, MenuFlyout, TeachingTip, Sheet, Drawer, Popover, PickerFlyout, ListPickerFlyout, HoverCard, Tooltip, Command, Toaster, SelectionBar, DropdownMenu, and ContextMenu."
section: components
order: 9
galleryCategory: "dialogs"
---

Metro overlays dock across the full width of the top edge in `PhoneChromeBrush` with X-axis `Swivel` entrance animations (`Dialog`, `AlertDialog`, `CustomMessageBox`, Coding4Fun prompts, and `ToastPrompt`), while edge panels (`Sheet` / `SettingsFlyout`, `Drawer`), flyouts (`PickerFlyout`, `ListPickerFlyout`), and `ContextMenu` (scaling the background to `0.94` when `is_zoom_enabled` is true) preserve spatial continuity.

This page covers `ContentDialog` (`ContentDialogResult`), `Dialog`, `AlertDialog` (`MessageBox`), `CustomMessageBox`, `InputPrompt`, `PasswordInputPrompt`, `MessagePrompt`, `AboutPrompt`, `AppBarPrompt`, `ToastPrompt`, `Flyout` (`FlyoutPlacement`), `MenuFlyout` (`MenuFlyoutItem`, `ToggleMenuFlyoutItem`, `MenuFlyoutSeparator`, `MenuFlyoutSubItem`), `TeachingTip` (`TeachingTipPlacement`), `Sheet` (`SettingsFlyout`), `Drawer`, `Popover`, `PickerFlyout`, `ListPickerFlyout`, `HoverCard`, `Tooltip`, `Command` (`CommandDialog`), `Toaster` (`ToasterOutlet`, `toast()`), `SelectionBar`, `DropdownMenu`, and `ContextMenu`.

## Usage

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, CustomMessageBoxResult, IconName, SelectItem};

let confirm_open = signal(false);

view()
    .flex_col()
    .gap(px(12.0))
    .child(wp::toaster())
    .child(
        wp::button("open dialog")
            .on_press(move |_| confirm_open.set(true)),
    )
    .child(
        wp::custom_message_box()
            .open(move || confirm_open.get())
            .caption("delete draft")
            .message("This action cannot be undone.")
            .left_button_content("delete")
            .right_button_content("cancel")
            .on_dismissed(move |res: &CustomMessageBoxResult| {
                confirm_open.set(false);
                if *res == CustomMessageBoxResult::LeftButton {
                    wp::toast("draft deleted");
                }
            }),
    )
    .child(
        wp::context_menu()
            .is_zoom_enabled(true)
            .trigger(wp::list_item().title("Long-press or right-click me"))
            .child(
                wp::context_menu_content()
                    .child(wp::context_menu_item().label("pin to start"))
                    .child(wp::context_menu_separator())
                    .child(wp::context_menu_item().label("delete")),
            ),
    )
    .child(
        wp::list_picker_flyout()
            .title("choose ringtone")
            .items(vec![
                SelectItem::new("chime", "Chime"),
                SelectItem::new("pulse", "Pulse"),
            ]),
    )
```

```tsx
import { createSignal } from "nsh";
import {
  AboutPrompt,
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AppBarPrompt,
  Button,
  Command,
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  CustomMessageBox,
  Dialog,
  Drawer,
  DropdownMenu,
  HoverCard,
  InputPrompt,
  ListPickerFlyout,
  MessagePrompt,
  PasswordInputPrompt,
  PickerFlyout,
  Popover,
  SelectionBar,
  Sheet,
  Toaster,
  ToastPrompt,
  Tooltip,
  toast,
} from "nsh-wpui";

export function OverlaysExample() {
  const [open, setOpen] = createSignal(false);

  return (
    <>
      <Toaster />
      <Button label="show toast" onPress={() => toast({ title: "saved" })} />
      <Button label="open message box" onPress={() => setOpen(true)} />

      <CustomMessageBox
        open={open()}
        caption="delete draft"
        message="This action cannot be undone."
        leftButtonContent="delete"
        rightButtonContent="cancel"
        isCheckBoxVisible
        checkBoxContent="don't ask again"
        onDismissed={() => setOpen(false)}
        onOpenChanged={setOpen}
      />

      <AlertDialog>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Confirm</AlertDialogTitle>
            <AlertDialogDescription>Proceed with reset?</AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>cancel</AlertDialogCancel>
            <AlertDialogAction>ok</AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>

      <ContextMenu isZoomEnabled trigger={<Button label="actions" />}>
        <ContextMenuContent>
          <ContextMenuItem label="pin to start" />
          <ContextMenuItem label="uninstall" />
        </ContextMenuContent>
      </ContextMenu>

      <Tooltip label="Save file" shortcut="mod-s">
        <Button label="save" />
      </Tooltip>

      <SelectionBar count={3} label="selected" onClear={() => {}} />
    </>
  );
}
```

## Dialogs & Prompts

- `ContentDialog` (`src/ui/flyouts.rs`, `Windows.UI.Xaml.Controls.ContentDialog`): WP8.1 / WinRT strong-modal `PhoneChromeBrush` dialog with `24pt` title, optional `FullSizeDesired` expansion, equal-width `44pt` primary/secondary buttons, and `Swivel` motion. `ContentDialogResult`: `"none"` | `"primary"` | `"secondary"`.
  - Props: `open` (`false`), `title` (`Option<SharedString>`), `primary_button_text` / `secondary_button_text` (`Option<SharedString>`), `is_primary_button_enabled` / `is_secondary_button_enabled` (`true`), `full_size_desired` (`false`), `dismiss_on_backdrop` (`false`), `children`.
  - Events: `PrimaryButtonClick` (`onPrimaryButtonClick`), `SecondaryButtonClick` (`onSecondaryButtonClick`), `Close(ContentDialogResult)` (`onClose(result)`), `OpenChange(bool)` (`onOpenChange(open)`).
- `Dialog`: `open`/`default_open`, `trigger`, `children`. Event: `OpenChange(bool)`. Sub-parts: `DialogTrigger`, `DialogContent`, `DialogHeader`, `DialogFooter`, `DialogTitle`, `DialogDescription`, `DialogClose`.
- `AlertDialog` (alias `MessageBox`): same core props/events with `AlertDialogTrigger`, `AlertDialogContent`, `AlertDialogHeader`, `AlertDialogFooter`, `AlertDialogTitle`, `AlertDialogDescription`, `AlertDialogAction`, `AlertDialogCancel`.
- `CustomMessageBox` (WPToolkit): `title`, `caption`, `message`, `check_box_content`, `is_check_box_visible` (`false`), `is_checked` (`false`), `left_button_content`, `right_button_content`, `left_button_disabled`, `right_button_disabled`, `is_full_screen` (`false`), `open` (`false`), `children`. Events: `Dismissed(CustomMessageBoxResult)` (`"leftButton"` | `"rightButton"` | `"none"`), `CheckChanged(bool)`, `OpenChanged(bool)`.
- `InputPrompt`: `open`/`default_open`, `title`, `message`, `placeholder`, `default_value`, `is_password` (`false`), `submit_label`, `cancel_label`. Events: `Submit(SharedString)`, `Cancel`, `OpenChange(bool)`.
- `PasswordInputPrompt`: `title`, `message`, `value`, `placeholder`, `is_cancel_visible` (`true`), `open` (`false`). Events: `Submitted(SharedString)`, `Cancelled`, `Changed(SharedString)`, `OpenChanged(bool)`.
- `MessagePrompt`: `title`, `body`, `children`, `is_cancel_visible` (`false`), `open` (`false`). Events: `Completed`, `Cancelled`, `OpenChanged(bool)`.
- `AboutPrompt`: `open`/`default_open`, `app_title`, `version`, `author`, `description`, `website`, `support_email`, `footer`. Events: `Close`, `OpenChange(bool)`.
- `AppBarPrompt`: bottom command tray — `open`/`default_open`, `actions` (`Vec<AppBarPromptAction>`). Events: `Select(SharedString)`, `Cancel`, `OpenChange(bool)`.
- `ToastPrompt`: controllable top accent toast banner — `title`, `message`, `icon`, `text_orientation` (`ToastTextOrientation`: `"horizontal"` | `"vertical"`), `is_wrap_enabled` (`false`), `open` (`false`). Events: `Tapped`, `Dismissed`, `OpenChanged(bool)`.

## Sheets, Flyouts, Popovers & Command

- `Flyout` (`src/ui/flyouts.rs`, `Windows.UI.Xaml.Controls.Flyout`): light-dismiss `PhoneChromeBrush` surface docked to any viewport edge or filling the safe area with `escalator_in`/`escalator_out` (or `popup_in`/`popup_out` for `Full`) motion. `FlyoutPlacement`: `"top"` | `"bottom"` (default) | `"left"` | `"right"` | `"full"`.
  - Props: `open` (`false`), `placement` (`FlyoutPlacement`), `title` (`Option<SharedString>`), `light_dismiss` (`true`), `show_close_button` (`false`), `children`.
  - Events: `OpenChange(bool)` (`onOpenChange(open)`), `Close` (`onClose`).
- `TeachingTip` (`src/ui/flyouts.rs`): Metro feature-callout / onboarding card with `3px` accent bar, optional icon/action/close buttons, and `popup_in`/`popup_out` motion. `TeachingTipPlacement`: `"top"` | `"bottom"` (default) | `"left"` | `"right"` | `"center"`.
  - Props: `open` (`false`), `title` (`SharedString`), `subtitle` (`Option<SharedString>`), `icon` (`Option<IconName>`), `action_label` / `close_label` (`Option<SharedString>`), `placement` (`TeachingTipPlacement`), `is_light_dismiss_enabled` (`false`), `accent_border` (`true`), `children`.
  - Events: `ActionClick` (`onActionClick`), `Close` (`onClose`), `OpenChange(bool)` (`onOpenChange(open)`).
- `Sheet` (alias `SettingsFlyout`): `open`/`default_open`, `trigger`, `children`. Event: `OpenChange(bool)`. Parts: `SheetTrigger`, `SheetContent`, `SheetHeader`, `SheetFooter`, `SheetTitle`, `SheetDescription`, `SheetClose`.
- `Drawer`: swipe-dismissible sheet — `open`/`default_open`, `trigger`, `children`. Event: `OpenChange(bool)`. Parts: `DrawerTrigger`, `DrawerContent`, `DrawerHeader`, `DrawerFooter`, `DrawerTitle`, `DrawerDescription`, `DrawerClose`.
- `Popover`: `open`/`default_open`, `side` (`Placement`), `align` (`Align`), `side_offset` (`4.0`), `trigger`, `children`. Event: `OpenChange(bool)`.
- `PickerFlyout`: full-screen modal picker host — `open`/`default_open`, `title`, `app_title`, `confirmation_visible` (`true`), `children`. Events: `Confirmed`, `Cancelled`, `OpenChange(bool)`.
- `ListPickerFlyout`: `open`/`default_open`, `title`, `app_title`, `items` (`Vec<SelectItem>`), `multiple` (`false`), `value`, `values`. Events: `Pick(SharedString)`, `PickMultiple(Vec<SharedString>)`, `Cancel`, `OpenChange(bool)`.
- `HoverCard`: `open`/`default_open`, `open_delay` (`400.0`), `close_delay` (`200.0`), `side`, `align`, `side_offset` (`4.0`), `trigger`, `children`. Event: `OpenChange(bool)`.
- `Tooltip`: `label`, `shortcut`, `side` (`Placement::Top`), `delay_duration` (`350.0`), `children`.
- `Command` (plus `CommandDialog`): `items` (`Vec<CommandOption>`), `query`, `placeholder`, `empty`, `auto_focus`, `accessibility_label`, `children`.
- `Toaster` / `ToasterOutlet`: mount once near app root; trigger via Rust `wp::toast("...")` / `wp::toast_with(Toast::new(...))` or TSX `toast(...)`, `dismissToast(id)`, `dismissAllToasts()`.
- `SelectionBar`: `count`, `open`, `label`, `edge` (`SelectionBarEdge`), `children`. Event: `Clear`.

## Menus

- `MenuFlyout` (`src/ui/flyouts.rs`, `Windows.UI.Xaml.Controls.MenuFlyout`): light-dismiss WinRT Metro menu surface propagating auto-close context to its items.
  - `MenuFlyout` props: `open` (`false`), `placement` (`FlyoutPlacement`, default `Bottom`), `title` (`Option<SharedString>`), `light_dismiss` (`true`), `children`. Events: `OpenChange(bool)`, `Close`.
  - `MenuFlyoutItem`: `label`, `icon` (`Option<IconName>`), `shortcut` (`Option<SharedString>`), `disabled` (`false`), `destructive` (`false`). Event: `Click` (`onClick`).
  - `ToggleMenuFlyoutItem`: `label`, `checked` (`false`), `icon`, `disabled` (`false`), `close_on_select` (`true`). Event: `Change(bool)` (`onChange(checked)`).
  - `MenuFlyoutSeparator`: zero-prop hairline divider.
  - `MenuFlyoutSubItem`: expandable inline submenu — `label`, `icon`, `disabled` (`false`), `default_expanded` (`false`), `children`.
- `DropdownMenu`: `open`/`default_open`, `side`, `align` (`Align::Start`), `side_offset` (`4.0`), `content_class`, `trigger`, `children`. Event: `OpenChange(bool)`. Parts: `DropdownMenuTrigger`, `DropdownMenuContent`, `DropdownMenuItem`, `DropdownMenuCheckboxItem`, `DropdownMenuRadioGroup`, `DropdownMenuRadioItem`, `DropdownMenuLabel`, `DropdownMenuSeparator`, `DropdownMenuShortcut`, `DropdownMenuSub*`.
- `ContextMenu`: `open`/`default_open`, `disabled`, `is_zoom_enabled` (`true`, scales target to `0.94` with a `2px` Accent trigger outline while open), `trigger`, `menu`, `content_class`, `children`. Contrast menu surface renders top and bottom `2px` Accent borders. Event: `OpenChange(bool)`. Parts: `ContextMenuTrigger`, `ContextMenuContent`, `ContextMenuItem`, `ContextMenuCheckboxItem`, `ContextMenuRadioGroup`, `ContextMenuRadioItem`, `ContextMenuLabel`, `ContextMenuSeparator`, `ContextMenuShortcut`, `ContextMenuSub*`.

## Interaction Notes

### Mobile Touch
- `ContextMenu` opens on touch long-press and softly scales the underlying target to `0.94` when `is_zoom_enabled` is enabled.
- `Drawer` and `AppBarPrompt` dismiss on swipe or tapping the dimmed backdrop scrim.
- `PickerFlyout` and `ListPickerFlyout` dock confirm/cancel circular buttons along the bottom edge for thumb reach.

### Desktop Keyboard & Mouse
- `ContextMenu` opens on right-click; `HoverCard` and `Tooltip` honor configurable hover delays.
- All modal dialogs, sheets, popovers, and menus dismiss on `Escape` and trap/restore keyboard focus appropriately.
- `Command` / `CommandDialog` supports instant keyboard filtering and selection.
