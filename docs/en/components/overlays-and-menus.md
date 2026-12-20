---
title: "Overlays & Menus"
description: "Dialog, AlertDialog, CustomMessageBox, InputPrompt, PasswordInputPrompt, MessagePrompt, AboutPrompt, AppBarPrompt, ToastPrompt, Sheet, Drawer, Popover, PickerFlyout, ListPickerFlyout, HoverCard, Tooltip, Command, Toaster, SelectionBar, DropdownMenu, and ContextMenu."
section: components
order: 9
galleryCategory: "dialogs"
---

Metro overlays dock across the full width of the top edge in `PhoneChromeBrush` with X-axis `Swivel` entrance animations (`Dialog`, `AlertDialog`, `CustomMessageBox`, Coding4Fun prompts, and `ToastPrompt`), while edge panels (`Sheet` / `SettingsFlyout`, `Drawer`), flyouts (`PickerFlyout`, `ListPickerFlyout`), and `ContextMenu` (scaling the background to `0.94` when `is_zoom_enabled` is true) preserve spatial continuity.

This page covers `Dialog`, `AlertDialog` (`MessageBox`), `CustomMessageBox`, `InputPrompt`, `PasswordInputPrompt`, `MessagePrompt`, `AboutPrompt`, `AppBarPrompt`, `ToastPrompt`, `Sheet` (`SettingsFlyout`), `Drawer`, `Popover`, `PickerFlyout`, `ListPickerFlyout`, `HoverCard`, `Tooltip`, `Command` (`CommandDialog`), `Toaster` (`ToasterOutlet`, `toast()`), `SelectionBar`, `DropdownMenu`, and `ContextMenu`.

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

- `DropdownMenu`: `open`/`default_open`, `side`, `align` (`Align::Start`), `side_offset` (`4.0`), `content_class`, `trigger`, `children`. Event: `OpenChange(bool)`. Parts: `DropdownMenuTrigger`, `DropdownMenuContent`, `DropdownMenuItem`, `DropdownMenuCheckboxItem`, `DropdownMenuRadioGroup`, `DropdownMenuRadioItem`, `DropdownMenuLabel`, `DropdownMenuSeparator`, `DropdownMenuShortcut`, `DropdownMenuSub*`.
- `ContextMenu`: `open`/`default_open`, `disabled`, `is_zoom_enabled` (`true`, scales target to `0.94`), `trigger`, `menu`, `content_class`, `children`. Event: `OpenChange(bool)`. Parts: `ContextMenuTrigger`, `ContextMenuContent`, `ContextMenuItem`, `ContextMenuCheckboxItem`, `ContextMenuRadioGroup`, `ContextMenuRadioItem`, `ContextMenuLabel`, `ContextMenuSeparator`, `ContextMenuShortcut`, `ContextMenuSub*`.

## Interaction Notes

### Mobile Touch
- `ContextMenu` opens on touch long-press and softly scales the underlying target to `0.94` when `is_zoom_enabled` is enabled.
- `Drawer` and `AppBarPrompt` dismiss on swipe or tapping the dimmed backdrop scrim.
- `PickerFlyout` and `ListPickerFlyout` dock confirm/cancel circular buttons along the bottom edge for thumb reach.

### Desktop Keyboard & Mouse
- `ContextMenu` opens on right-click; `HoverCard` and `Tooltip` honor configurable hover delays.
- All modal dialogs, sheets, popovers, and menus dismiss on `Escape` and trap/restore keyboard focus appropriately.
- `Command` / `CommandDialog` supports instant keyboard filtering and selection.
