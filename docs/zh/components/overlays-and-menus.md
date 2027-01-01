---
title: "浮层与菜单"
description: "ContentDialog、Dialog、AlertDialog、CustomMessageBox、InputPrompt、PasswordInputPrompt、MessagePrompt、AboutPrompt、AppBarPrompt、ToastPrompt、Flyout、MenuFlyout、TeachingTip、Sheet、Drawer、Popover、PickerFlyout、ListPickerFlyout、HoverCard、Tooltip、Command、Toaster、SelectionBar、DropdownMenu 与 ContextMenu。"
section: components
order: 9
galleryCategory: "dialogs"
---

Metro 浮层以 `PhoneChromeBrush` 顶部全宽展开并搭配 X 轴 `Swivel` 翻入动效（`Dialog`、`AlertDialog`、`CustomMessageBox`、Coding4Fun 系列弹窗与 `ToastPrompt`）；侧滑面板（`Sheet` / `SettingsFlyout`、`Drawer`）、全屏选择器（`PickerFlyout`、`ListPickerFlyout`）及带背景 `0.94` 缩放效果的 `ContextMenu`（`is_zoom_enabled`）则完整保留空间连续性。

本页覆盖 `ContentDialog`（`ContentDialogResult`）、`Dialog`、`AlertDialog`（`MessageBox`）、`CustomMessageBox`、`InputPrompt`、`PasswordInputPrompt`、`MessagePrompt`、`AboutPrompt`、`AppBarPrompt`、`ToastPrompt`、`Flyout`（`FlyoutPlacement`）、`MenuFlyout`（`MenuFlyoutItem`、`ToggleMenuFlyoutItem`、`MenuFlyoutSeparator`、`MenuFlyoutSubItem`）、`TeachingTip`（`TeachingTipPlacement`）、`Sheet`（`SettingsFlyout`）、`Drawer`、`Popover`、`PickerFlyout`、`ListPickerFlyout`、`HoverCard`、`Tooltip`、`Command`（`CommandDialog`）、`Toaster`（`ToasterOutlet`、`toast()`）、`SelectionBar`、`DropdownMenu` 与 `ContextMenu`。

## 用法

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, CustomMessageBoxResult, SelectItem};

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
            .caption("删除草稿")
            .message("此操作无法撤销。")
            .left_button_content("delete")
            .right_button_content("cancel")
            .on_dismissed(move |res: &CustomMessageBoxResult| {
                confirm_open.set(false);
                if *res == CustomMessageBoxResult::LeftButton {
                    wp::toast("草稿已删除");
                }
            }),
    )
    .child(
        wp::context_menu()
            .is_zoom_enabled(true)
            .trigger(wp::list_item().title("长按或右键点击"))
            .child(
                wp::context_menu_content()
                    .child(wp::context_menu_item().label("固定到开始屏幕"))
                    .child(wp::context_menu_separator())
                    .child(wp::context_menu_item().label("删除")),
            ),
    )
    .child(
        wp::list_picker_flyout()
            .title("选择铃声")
            .items(vec![
                SelectItem::new("chime", "Chime"),
                SelectItem::new("pulse", "Pulse"),
            ]),
    )
```

```tsx
import { createSignal } from "nsh";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  CustomMessageBox,
  SelectionBar,
  Toaster,
  Tooltip,
  toast,
} from "nsh-wpui";

export function OverlaysExample() {
  const [open, setOpen] = createSignal(false);

  return (
    <>
      <Toaster />
      <Button label="show toast" onPress={() => toast({ title: "已保存" })} />
      <Button label="open message box" onPress={() => setOpen(true)} />

      <CustomMessageBox
        open={open()}
        caption="删除草稿"
        message="此操作无法撤销。"
        leftButtonContent="delete"
        rightButtonContent="cancel"
        isCheckBoxVisible
        checkBoxContent="不再提示"
        onDismissed={() => setOpen(false)}
        onOpenChanged={setOpen}
      />

      <AlertDialog>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>确认</AlertDialogTitle>
            <AlertDialogDescription>确定执行重置吗？</AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>cancel</AlertDialogCancel>
            <AlertDialogAction>ok</AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>

      <ContextMenu isZoomEnabled trigger={<Button label="actions" />}>
        <ContextMenuContent>
          <ContextMenuItem label="固定到开始屏幕" />
          <ContextMenuItem label="卸载" />
        </ContextMenuContent>
      </ContextMenu>

      <Tooltip label="保存文件" shortcut="mod-s">
        <Button label="save" />
      </Tooltip>

      <SelectionBar count={3} label="selected" onClear={() => {}} />
    </>
  );
}
```

## 对话框与提示框

- `ContentDialog`（`src/ui/flyouts.rs`，`Windows.UI.Xaml.Controls.ContentDialog`）：WP8.1 / WinRT 强模态 `PhoneChromeBrush` 对话框，带 `24pt` 标题、可选 `FullSizeDesired` 全屏扩展、等宽 `44pt` 主/次按钮与 `Swivel` 翻转动画。`ContentDialogResult`：`"none"` | `"primary"` | `"secondary"`。
  - Props：`open`（`false`）、`title`（`Option<SharedString>`）、`primary_button_text` / `secondary_button_text`（`Option<SharedString>`）、`is_primary_button_enabled` / `is_secondary_button_enabled`（`true`）、`full_size_desired`（`false`）、`dismiss_on_backdrop`（`false`）、`children`。
  - 事件：`PrimaryButtonClick`（`onPrimaryButtonClick`）、`SecondaryButtonClick`（`onSecondaryButtonClick`）、`Close(ContentDialogResult)`（`onClose(result)`）、`OpenChange(bool)`（`onOpenChange(open)`）。
- `Dialog`：`open`/`default_open`、`trigger`、`children`。事件：`OpenChange(bool)`。子组件：`DialogTrigger`、`DialogContent`、`DialogHeader`、`DialogFooter`、`DialogTitle`、`DialogDescription`、`DialogClose`。
- `AlertDialog`（别名 `MessageBox`）：参数与事件相同，配套 `AlertDialogTrigger`、`AlertDialogContent`、`AlertDialogHeader`、`AlertDialogFooter`、`AlertDialogTitle`、`AlertDialogDescription`、`AlertDialogAction`、`AlertDialogCancel`。
- `CustomMessageBox`（WPToolkit）：`title`、`caption`、`message`、`check_box_content`、`is_check_box_visible`（`false`）、`is_checked`（`false`）、`left_button_content`、`right_button_content`、`left_button_disabled`、`right_button_disabled`、`is_full_screen`（`false`）、`open`（`false`）、`children`。事件：`Dismissed(CustomMessageBoxResult)`（`"leftButton"` | `"rightButton"` | `"none"`）、`CheckChanged(bool)`、`OpenChanged(bool)`。
- `InputPrompt`：`open`/`default_open`、`title`、`message`、`placeholder`、`default_value`、`is_password`（`false`）、`submit_label`、`cancel_label`。事件：`Submit(SharedString)`、`Cancel`、`OpenChange(bool)`。
- `PasswordInputPrompt`：`title`、`message`、`value`、`placeholder`、`is_cancel_visible`（`true`）、`open`（`false`）。事件：`Submitted(SharedString)`、`Cancelled`、`Changed(SharedString)`、`OpenChanged(bool)`。
- `MessagePrompt`：`title`、`body`、`children`、`is_cancel_visible`（`false`）、`open`（`false`）。事件：`Completed`、`Cancelled`、`OpenChanged(bool)`。
- `AboutPrompt`：`open`/`default_open`、`app_title`、`version`、`author`、`description`、`website`、`support_email`、`footer`。事件：`Close`、`OpenChange(bool)`。
- `AppBarPrompt`：底部操作托盘 —— `open`/`default_open`、`actions`（`Vec<AppBarPromptAction>`）。事件：`Select(SharedString)`、`Cancel`、`OpenChange(bool)`。
- `ToastPrompt`：可控顶部强调色横幅提示 —— `title`、`message`、`icon`、`text_orientation`（`ToastTextOrientation`：`"horizontal"` | `"vertical"`）、`is_wrap_enabled`（`false`）、`open`（`false`）。事件：`Tapped`、`Dismissed`、`OpenChanged(bool)`。

## 抽屉、浮层与命令面板

- `Flyout`（`src/ui/flyouts.rs`，`Windows.UI.Xaml.Controls.Flyout`）：支持轻触关闭的 `PhoneChromeBrush` 浮层，可停靠于视口四边或铺满安全区，配合 `escalator_in`/`escalator_out`（`Full` 使用 `popup_in`/`popup_out`）过渡。`FlyoutPlacement`：`"top"` | `"bottom"`（默认）| `"left"` | `"right"` | `"full"`。
  - Props：`open`（`false`）、`placement`（`FlyoutPlacement`）、`title`（`Option<SharedString>`）、`light_dismiss`（`true`）、`show_close_button`（`false`）、`children`。
  - 事件：`OpenChange(bool)`（`onOpenChange(open)`）、`Close`（`onClose`）。
- `TeachingTip`（`src/ui/flyouts.rs`）：Metro 功能引导提示卡，带 `3px` 强调色边条、可选图标与主/关闭按钮，采用 `popup_in`/`popup_out` 动效。`TeachingTipPlacement`：`"top"` | `"bottom"`（默认）| `"left"` | `"right"` | `"center"`。
  - Props：`open`（`false`）、`title`（`SharedString`）、`subtitle`（`Option<SharedString>`）、`icon`（`Option<IconName>`）、`action_label` / `close_label`（`Option<SharedString>`）、`placement`（`TeachingTipPlacement`）、`is_light_dismiss_enabled`（`false`）、`accent_border`（`true`）、`children`。
  - 事件：`ActionClick`（`onActionClick`）、`Close`（`onClose`）、`OpenChange(bool)`（`onOpenChange(open)`）。
- `Sheet`（别名 `SettingsFlyout`）：`open`/`default_open`、`trigger`、`children`。事件：`OpenChange(bool)`。子组件：`SheetTrigger`、`SheetContent`、`SheetHeader`、`SheetFooter`、`SheetTitle`、`SheetDescription`、`SheetClose`。
- `Drawer`：可滑动关闭抽屉 —— `open`/`default_open`、`trigger`、`children`。事件：`OpenChange(bool)`。子组件：`DrawerTrigger`、`DrawerContent`、`DrawerHeader`、`DrawerFooter`、`DrawerTitle`、`DrawerDescription`、`DrawerClose`。
- `Popover`：`open`/`default_open`、`side`（`Placement`）、`align`（`Align`）、`side_offset`（`4.0`）、`trigger`、`children`。事件：`OpenChange(bool)`。
- `PickerFlyout`：全屏模态选择器宿主 —— `open`/`default_open`、`title`、`app_title`、`confirmation_visible`（`true`）、`children`。事件：`Confirmed`、`Cancelled`、`OpenChange(bool)`。
- `ListPickerFlyout`：`open`/`default_open`、`title`、`app_title`、`items`（`Vec<SelectItem>`）、`multiple`（`false`）、`value`、`values`。事件：`Pick(SharedString)`、`PickMultiple(Vec<SharedString>)`、`Cancel`、`OpenChange(bool)`。
- `HoverCard`：`open`/`default_open`、`open_delay`（`400.0`）、`close_delay`（`200.0`）、`side`、`align`、`side_offset`（`4.0`）、`trigger`、`children`。事件：`OpenChange(bool)`。
- `Tooltip`：`label`、`shortcut`、`side`（`Placement::Top`）、`delay_duration`（`350.0`）、`children`。
- `Command`（含 `CommandDialog`）：`items`（`Vec<CommandOption>`）、`query`、`placeholder`、`empty`、`auto_focus`、`accessibility_label`、`children`。
- `Toaster` / `ToasterOutlet`：挂载在应用根节点；通过 Rust `wp::toast("...")` / `wp::toast_with(Toast::new(...))` 或 TSX `toast(...)`、`dismissToast(id)`、`dismissAllToasts()` 触发。
- `SelectionBar`：`count`、`open`、`label`、`edge`（`SelectionBarEdge`）、`children`。事件：`Clear`。

## 菜单

- `MenuFlyout`（`src/ui/flyouts.rs`，`Windows.UI.Xaml.Controls.MenuFlyout`）：WinRT Metro 轻触关闭菜单浮层，通过上下文向子项传递自动关闭回调。
  - `MenuFlyout` props：`open`（`false`）、`placement`（`FlyoutPlacement`，默认 `Bottom`）、`title`（`Option<SharedString>`）、`light_dismiss`（`true`）、`children`。事件：`OpenChange(bool)`、`Close`。
  - `MenuFlyoutItem`：`label`、`icon`（`Option<IconName>`）、`shortcut`（`Option<SharedString>`）、`disabled`（`false`）、`destructive`（`false`）。事件：`Click`（`onClick`）。
  - `ToggleMenuFlyoutItem`：`label`、`checked`（`false`）、`icon`、`disabled`（`false`）、`close_on_select`（`true`）。事件：`Change(bool)`（`onChange(checked)`）。
  - `MenuFlyoutSeparator`：无属性细分隔线。
  - `MenuFlyoutSubItem`：内联展开子菜单 —— `label`、`icon`、`disabled`（`false`）、`default_expanded`（`false`）、`children`。
- `DropdownMenu`：`open`/`default_open`、`side`、`align`（`Align::Start`）、`side_offset`（`4.0`）、`content_class`、`trigger`、`children`。事件：`OpenChange(bool)`。子组件：`DropdownMenuTrigger`、`DropdownMenuContent`、`DropdownMenuItem`、`DropdownMenuCheckboxItem`、`DropdownMenuRadioGroup`、`DropdownMenuRadioItem`、`DropdownMenuLabel`、`DropdownMenuSeparator`、`DropdownMenuShortcut`、`DropdownMenuSub*`。
- `ContextMenu`：`open`/`default_open`、`disabled`、`is_zoom_enabled`（`true`，展开时将底层目标缩放至 `0.94` 并添加 `2px` Accent 触发框描边）、`trigger`、`menu`、`content_class`、`children`，菜单面板上下边缘带 `2px` Accent 边框。事件：`OpenChange(bool)`。子组件：`ContextMenuTrigger`、`ContextMenuContent`、`ContextMenuItem`、`ContextMenuCheckboxItem`、`ContextMenuRadioGroup`、`ContextMenuRadioItem`、`ContextMenuLabel`、`ContextMenuSeparator`、`ContextMenuShortcut`、`ContextMenuSub*`。

## 交互说明

### 移动端触控
- `ContextMenu` 响应长按弹出，并在 `is_zoom_enabled` 开启时将底层元素缩放到 `0.94`。
- `Drawer` 与 `AppBarPrompt` 支持下滑或点击遮罩关闭。
- `PickerFlyout` 与 `ListPickerFlyout` 将确认/取消圆钮固定在底部，便于单手拇指触达。

### 桌面端键盘与鼠标
- `ContextMenu` 响应右键弹出；`HoverCard` 与 `Tooltip` 遵守可配置的悬停延迟。
- 所有模态框、抽屉、气泡与菜单均支持 `Escape` 关闭，并妥善管理焦点返回。
- `Command` / `CommandDialog` 支持键盘实时筛选与回车执行。
