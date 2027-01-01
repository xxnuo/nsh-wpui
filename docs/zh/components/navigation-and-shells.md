---
title: "导航与外壳"
description: "WpShell、StatusBar、ApplicationBar、SystemNavBar、Panorama、Pivot、StartScreen、AppList、NavigationFrame（use_wp_nav）、MasterDetails、SnapView、PipsPager、ParallaxView、Tabs、Sidebar、Breadcrumb、Pagination、Stepper、TitleBar、Menubar 与 NavigationMenu。"
section: components
order: 8
galleryCategory: "navigation"
---

`nsh-wpui` 将导航与外壳组件明确划分为两个层级，并统一采用无阴影平直角 WP7/8 Metro 视觉语言：

- **WP7/8 原生 Metro 导航组件**：`WpShell`、`StatusBar`、`ApplicationBar`（`72pt`）、`SystemNavBar`、`Panorama`（`96pt` 主标题）、`Pivot`（`54pt` 标题）、`StartScreen` 与 `AppList`。移动端与纯正 Windows Phone 体验优先使用这一层。
- **跨端桌面扩展层**：`Sidebar`、`Tabs`、`Hub`、`CommandBar`、`Menubar`、`Breadcrumb`、`MasterDetails`、`SnapView`、`PipsPager`、`ParallaxView`、`Pagination`、`Stepper`、`TitleBar` 与 `NavigationMenu`。为桌面/平板宽屏保留完整公开 API，同时保持 Metro 排版与高对比度交互风格。

本页覆盖全部 21 个导航与外壳组件及 `use_wp_nav()`。如需开箱即用且内置 21 款应用的全系统外壳，请参见[内置应用](./builtin-apps.md)。

## 用法

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, IconName, WpTransition, use_wp_nav};

wp::wp_shell()
    .time("09:41")
    .application_bar(
        wp::application_bar()
            .child(wp::app_bar_button().icon(IconName::Add).label("add"))
            .child(wp::app_bar_menu_item().label("settings")),
    )
    .child(
        wp::navigation_frame()
            .default_route("home")
            .transition(WpTransition::Turnstile)
            .child(
                wp::pivot()
                    .title("inbox")
                    .default_active("all")
                    .child(wp::pivot_item().header("all").value("all"))
                    .child(wp::pivot_item().header("unread").value("unread")),
            ),
    )
    .on_back(move |_| {
        if let Some(nav) = use_wp_nav() {
            nav.pop();
        }
    })
```

```tsx
import {
  AppBarButton,
  AppBarMenuItem,
  ApplicationBar,
  NavigationFrame,
  Pivot,
  PivotItem,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
  WpShell,
} from "nsh-wpui";

export function NavigationExample() {
  return (
    <WpShell
      time="09:41"
      statusBar
      systemNavBar
      applicationBar={
        <ApplicationBar>
          <AppBarButton icon="add" label="add" onPress={() => {}} />
          <AppBarMenuItem label="settings" onPress={() => {}} />
        </ApplicationBar>
      }
    >
      <NavigationFrame defaultRoute="home" transition="turnstile">
        <Pivot title="inbox" defaultActive="all">
          <PivotItem header="all" value="all">
            <Tabs defaultValue="list" variant="underline">
              <TabsList>
                <TabsTrigger value="list" label="list" />
                <TabsTrigger value="grid" label="grid" />
              </TabsList>
              <TabsContent value="list" />
              <TabsContent value="grid" />
            </Tabs>
          </PivotItem>
          <PivotItem header="unread" value="unread" />
        </Pivot>
      </NavigationFrame>
    </WpShell>
  );
}
```

## WP7/8 原生 Metro 系统外观与导航

### WpShell（Rust 别名：`PhoneShell`）

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `status_bar` / `system_nav_bar` | `statusBar` / `systemNavBar` | `bool` | `true` | 显示顶部 `StatusBar` 与底部 `SystemNavBar`。 |
| `time` / `progress_text` | `time` / `progressText` | `Option<SharedString>` | `None` | 状态栏时钟与进度文案。 |
| `indeterminate_progress` | `indeterminateProgress` | `bool` | `false` | 状态栏不确定进度指示器开关。 |
| `can_go_back` / `can_go_forward` | `canGoBack` / `canGoForward` | `bool` | `true` / `false` | 导航键可用状态。 |
| `one_handed` / `safe_area` | `oneHanded` / `safeArea` | `Option<bool>` / `bool` | `None` / `true` | 单手下拉模式（`240pt`）与系统安全区适配。 |
| `application_bar` / `action_center` / `lock_screen` / `task_switcher` | camelCase | `Option<Slot>` | `None` | 可插拔系统栏与浮层插槽。 |
| `action_center_open` / `locked` / `task_switcher_open` | camelCase | `Option<bool>` | `None` | 受控系统浮层展开状态。 |

事件：`ActionCenterOpenChange(bool)`、`LockedChange(bool)`、`TaskSwitcherOpenChange(bool)`、`OneHandedChange(bool)`、`Back`、`Forward`、`Start`、`Search`。

### StatusBar

`32pt` 高度 WP `SystemTray`。`NetworkType`：`"none"` | `"edge"` | `"3g"` | `"hspa"` | `"h+"` | `"lte"`（默认）。
- Props：`time`、`network_type`、`signal`（`4`）、`wifi`（`true`）、`airplane`、`roaming`、`bluetooth`、`battery_saver`、`vibrate`、`silent`、`quiet_hours`、`driving_mode`、`location_active`、`media_playing`、`battery`（`88`）、`charging`、`indeterminate_progress`、`progress_text`、`show_battery_percent`、`visible`（`true`）、`children`。
- 事件：`Tap`、`Pull`。

### ApplicationBar 与 SystemNavBar

- `ApplicationBar`：`mode`（`AppBarMode`，标准固定 `72pt` `APPBAR_H` / 迷你 `29pt` `APPBAR_MINI_H`）、`open`/`default_open`、`children`。展开菜单抽屉时保持固定 `APPBAR_H` 高度，并通过抽屉进度平滑淡入淡出 `10pt` 小写按钮标签，避免布局抖动。事件：`OpenChange(bool)`。子组件：`AppBarButton`（`icon`、`label`、`disabled`、`accessibility_label`；事件 `Press`）、`AppBarMenuItem`（`label`、`disabled`；事件 `Press`）。另导出 `AppBarToggleButton`、`AppBarSeparator` 与 `CommandBar`（跨端/WinRT 扩展）。
- `SystemNavBar`：`compact`（`false`）、`can_go_back`（`true`）。事件：`Back`、`TaskSwitcher`（长按返回键）、`Start`、`OneHanded`（长按 Start 键）、`Search`。

## WP7/8 原生 Hub 与启动器

- `Panorama`：三层视差滚动（背景 `0.18x`、`96pt` `TYPE_PANORAMA` 大标题 `0.42x`、分区 `1.0x`）与循环吸附。Props：`title`、`active`/`default_active`、`preserve_case`、`backdrop`（`Option<Slot>`）、`children`。事件：`Change(u32)`（`index`）。子组件 `PanoramaSection`：`header`、`preserve_case`、`width`（`312.0`）、`children`。
- `Pivot`（别名 `LockablePivot`）：`title`、`active`/`default_active`、`preserve_case`、`is_locked`（`false`）、`children`。事件：`Change(SharedString)`（`active`）。子组件 `PivotItem`：`header`、`value`、`disabled`、`children`。
- `StartScreen`：4/6 列动态磁贴网格，右滑进入 `AppList`。Props：`view`/`default_view`（`StartScreenView`）、`editing`、`more_tiles`（`true`）、`wallpaper`、`wallpaper_preset`（`Option<WpWallpaperPreset>`）、`transparent_tiles`、`battery_saver`（`false`，开启时将动态磁贴翻面间隔加倍以模拟 WP8.1 省电模式节流）、`launch_wave`（`true`，点击磁贴时触发错峰横向脉冲波并立即发射 `Launch`）、`show_header`、`tiles`、`apps`、`app_list`（`Option<Slot>`）、`children`。编辑模式下未选中磁贴缩放至 `0.88` 且透明度降至 `0.75`。事件：`ViewChange(StartScreenView)`、`Launch(SharedString)`、`Unpin(SharedString)`、`Resize(SharedString, StartTileSize)`、`Reorder { id, to_index }`、`FolderToggle(SharedString)`、`Pin(SharedString)`、`EditingChange(bool)`。
- `AppList`：带 `"new"` 分组与 JumpList 的 A–Z 应用列表。Props：`apps`、`query`、`searchable`（`true`）、`collapsible_search`、`show_pin_button`（`true`）、`children`。事件：`Launch`、`PinToStart`、`Rate`、`Uninstall`、`QueryChange`、`Jump`。

## 路由与跨端桌面扩展层

### NavigationFrame 与 `use_wp_nav()`

`use_wp_nav() -> Option<WpNavController>` 读取最近 `NavigationFrame` 上下文，提供 `stack()` / `forward_stack()` 以及 `push`、`pop`、`go_forward`、`replace`、`go_home`。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `route` / `default_route` | `route` / `defaultRoute` | `Option<SharedString>` / `SharedString` | `None` / `"home"` | 当前活动路由。 |
| `transition` | `transition` | `WpTransition` | 默认 | `turnstile`、`continuum`、`swivel`、`slide` 或 `none`。 |
| `enable_gestures` | `enableGestures` | `bool` | `true` | 边缘滑动前进/后退及鼠标侧键。 |
| `enable_shortcuts` | `enableShortcuts` | `bool` | `true` | Android 返回键与桌面 `Alt+Left`/`Alt+Right`。 |
| `children` | `children` | `Children` | — | 视口内容。 |

事件：`Navigate(SharedString)`（`route`）、`StackChange(Vec<SharedString>)`（`stack`）、`Back`、`Forward`。

### 跨端桌面扩展层（`MasterDetails`、`Tabs`、`Sidebar`、`Menubar`、`Breadcrumb`、`Hub`、`CommandBar`）

> 以上控件属于面向桌面与平板场景的跨端扩展层，而非 WP7/8 原生手机导航栏；它们在保留完整公开 API 的前提下统一遵循无阴影 Metro 视觉规范。

- `MasterDetails`：响应式分栏（`breakpoint = 720.0`、`master_width = 300.0`、`master`、`detail`、`detail_title`、`empty_detail`）。事件：`DetailOpenChange(bool)`、`Back`。
- `SnapView`（`src/ui/metro_shell.rs`）：Windows 8 Metro 贴靠/分屏容器，内置经典 `22pt` 垂直分隔条、三点拖拽把手、拖动贴靠与模式快捷切换。`SnapMode`：`"full"` | `"snappedLeft"`（默认）| `"snappedRight"` | `"split50"`。
  - Props：`mode`（`Option<SnapMode>`）、`default_mode`（`SnapMode::SnappedLeft`）、`snapped_width`（`320.0`）、`show_divider_controls`（`true`）、`primary_title`、`snapped_title`、`snapped`（`Option<Slot>`）、`children`。
  - 事件：`SnapViewEvent::ModeChange(SnapMode)`（`onModeChange(mode)`）。
- `PipsPager`（`src/ui/metro_controls.rs`）：极简 Metro 分页点指示器，支持滑动窗口与前后翻页按钮。`PipsPagerOrientation`：`"horizontal"`（默认）| `"vertical"`。
  - Props：`number_of_pages`（`5`）、`selected_page_index`（`Option<u32>`）、`default_selected_page_index`（`0`）、`max_visible_pips`（`7`）、`orientation`（`PipsPagerOrientation`）、`show_buttons`（`true`）。
  - 事件：`PipsPagerEvent::SelectedIndexChanged(u32)`（`onSelectedIndexChanged(index)`）。
- `ParallaxView`（`src/ui/metro_controls.rs`）：通用 Metro 视差滚动容器，按 `-scroll * ratio`（受 `max_shift` 限制）平移 `backdrop` 背景层。
  - Props：`ratio`（`0.25`）、`scroll_x`（`0.0`）、`scroll_y`（`0.0`）、`max_shift`（`120.0`）、`backdrop`（`Option<Slot>`）、`children`。
- `Tabs`：`value`/`default_value`、`variant`（`TabsVariant`；简写 `.underline()`、`.segmented()`）、`size`（`wp_sizable!`）、`accessibility_label`、`children`。事件：`Change(SharedString)`。子组件：`TabsList`、`TabsTrigger`、`TabsContent`、`Tab`。
- `Sidebar`：Metro 折叠侧边导航栏 `SplitView`（`value`/`default_value`、`open`/`default_open`、`width = 224.0`、`compact_width = 48.0`、`header`、`footer`、`accessibility_label`、`children`）。事件：`Change(SharedString)`、`OpenChange(bool)`。子组件：`SidebarSection`、`SidebarItem`、`SidebarHeader`、`SidebarFooter`、`SidebarTrigger`。
- `Breadcrumb`：`BreadcrumbList`、`BreadcrumbItem`、`BreadcrumbLink`、`BreadcrumbPage`、`BreadcrumbSeparator`、`BreadcrumbEllipsis`。
- `Pagination`：`page`/`default_page`、`total_pages`（`1`）、`visible_pages`（`7`）、`disabled`、`accessibility_label`、`children`。事件：`Change(u32)`。子组件：`PaginationContent`、`PaginationItem`、`PaginationLink`、`PaginationPrevious`、`PaginationNext`、`PaginationEllipsis`。
- `Stepper`：`step`/`default_step`、`orientation`（`Axis::Horizontal`）、`selectable`、`children`。事件：`Change(u32)`。子组件：`StepperItem`。
- `TitleBar`：`title`、`icon`、`children`（支持桌面拖拽与系统窗口按钮避让）。
- `Menubar`：`MenubarMenu`、`MenubarTrigger`、`MenubarContent`、`MenubarItem`、`MenubarCheckboxItem`、`MenubarSeparator`。
- `NavigationMenu`：`NavigationMenuList`、`NavigationMenuItem`、`NavigationMenuTrigger`、`NavigationMenuContent`、`NavigationMenuLink`。

## 交互说明

### 移动端触控
- `Panorama`、`Pivot` 和 `StartScreen` 支持横向手势滑动与惯性吸附；`StatusBar` 响应 `Tap` 与 `Pull` 拉下 `ActionCenter`。
- `SystemNavBar` 支持长按返回键打开 `TaskSwitcher`、长按 Start 键进入单手模式 `OneHanded`。
- `NavigationFrame` 对接 Android 返回键（`on_back_press` / 预测式 `on_back_progress`）与边缘手势。

### 桌面端键盘与鼠标
- `NavigationFrame` 自动响应 `Alt+Left` / `Alt+Right` 与鼠标前进/后退侧键。
- `Tabs`、`Menubar` 与 `NavigationMenu` 支持键盘导航；`Sidebar` 可折叠为 `48pt` 紧凑图标栏。
