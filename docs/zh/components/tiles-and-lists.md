---
title: "磁贴与列表"
description: "Tile（LiveTile）、BannerTile、HubTile、LiveFolder、TileGrid、VariableSizedWrapGrid、JumpList、SemanticZoom、ListItem、ListView、LongListMultiSelector、GridView、PullToRefresh、SwipeItem、Tree、Accordion、ExpanderView、Collapsible、Carousel（FlipView）、MetroFlow 与 PropertyGrid。"
section: components
order: 6
galleryCategory: "tiles"
---

动态磁贴与高排版密度列表是 Windows Phone 7/8 (Metro UI) 的核心体验。磁贴紧贴 `0px` 网格并带有基于触点的 2.5D `tile_tilt` 倾斜反馈；分组列表配合强调色字母方块（`JumpList`）、`SemanticZoom` 语义缩放总览、`ListView` 拖拽重排以及跨端 `PullToRefresh` / `SwipeItem` 手势操作。

本页覆盖 `Tile`（`LiveTile`）、`BannerTile`、`HubTile`、`LiveFolder`（`LiveFolderTile`）、`TileGrid`、`VariableSizedWrapGrid`（`VariableSizedWrapGridItem`）、`JumpList`（`LongListSelector`、`JumpListGroup`）、`SemanticZoom`、`ListItem`、`ListView`、`LongListMultiSelector`（`MultiselectList`）、`GridView`、`PullToRefresh`、`SwipeItem`（`SwipeActions`）、`Tree`、`Accordion`、`ExpanderView`、`Collapsible`、`Carousel`（`FlipView`）、`MetroFlow` 与 `PropertyGrid`。

## 用法

```rust
use nsh_core::prelude::*;
use nsh_wpui::{
    self as wp, HubTileSize, IconName, ListViewItem, ListViewSelectionMode,
    LongListLayoutMode, TileMode, TileSize,
};

let zoomed_out = signal(false);

view()
    .flex_col()
    .gap(px(16.0))
    .child(
        wp::tile_grid()
            .columns(Some(4))
            .gap(8.0)
            .child(
                wp::tile()
                    .title("mail")
                    .size(TileSize::Medium)
                    .mode(TileMode::Flip)
                    .icon(IconName::Mail)
                    .count(Some(5))
                    .back_title("outlook")
                    .back_content("2 封未读邮件"),
            )
            .child(
                wp::hub_tile()
                    .title("photos")
                    .tile_size(HubTileSize::Medium)
                    .notification("12")
                    .display_notification(true),
            ),
    )
    .child(
        wp::banner_tile()
            .title("featured hub")
            .subtitle("浏览 Metro UI 控件")
            .icon(IconName::Star),
    )
    .child(
        wp::semantic_zoom()
            .zoomed_out(move || Some(zoomed_out.get()))
            .on_view_change(move |z: &bool| zoomed_out.set(*z))
            .zoomed_out_view(wp::body("A–Z 总览视图"))
            .child(
                wp::jump_list().child(
                    wp::jump_list_group()
                        .letter("A")
                        .child(wp::list_item().title("Alex Morgan").subtitle("online")),
                ),
            ),
    )
    .child(
        wp::list_view()
            .selection_mode(ListViewSelectionMode::Single)
            .show_reorder_toggle(true)
            .items(vec![ListViewItem {
                id: "1".into(),
                title: "第一项".into(),
                subtitle: Some("拖动把手调整顺序".into()),
                meta: None,
                icon: Some(IconName::List),
                disabled: false,
            }]),
    )
    .child(
        wp::long_list_multi_selector()
            .layout_mode(LongListLayoutMode::Grid)
            .grid_columns(4),
    )
```

```tsx
import { createSignal } from "nsh";
import {
  Accordion,
  BannerTile,
  Carousel,
  Collapsible,
  ExpanderView,
  GridView,
  HubTile,
  JumpList,
  JumpListGroup,
  ListItem,
  ListView,
  LongListMultiSelector,
  MetroFlow,
  PropertyGrid,
  PullToRefresh,
  SemanticZoom,
  SwipeItem,
  Tile,
  TileGrid,
  Tree,
} from "nsh-wpui";

export function TilesAndListsExample() {
  const [refreshing, setRefreshing] = createSignal(false);

  return (
    <>
      <TileGrid columns={4} gap={8}>
        <Tile
          title="mail"
          size="medium"
          mode="flip"
          icon="mail"
          count={5}
          backTitle="outlook"
          backContent="2 封未读邮件"
        />
        <HubTile title="photos" tileSize="medium" notification="12" displayNotification />
      </TileGrid>

      <BannerTile title="featured hub" subtitle="浏览 Metro UI 控件" icon="star" />

      <PullToRefresh refreshing={refreshing()} onRefresh={() => setRefreshing(true)}>
        <SwipeItem trailingActions={[{ id: "delete", label: "delete", icon: "delete", destructive: true, accent: false }]} onAction={() => {}}>
          <ListItem title="收件箱会话" subtitle="左滑显示操作" meta="12:04" />
        </SwipeItem>
      </PullToRefresh>

      <JumpList>
        <JumpListGroup letter="A">
          <ListItem title="Alex Morgan" subtitle="online" />
        </JumpListGroup>
      </JumpList>

      <SemanticZoom zoomedOutView={<div>A–Z 总览</div>}>
        <ListView
          selectionMode="single"
          showReorderToggle
          items={[{ id: "1", title: "第一项", disabled: false }]}
        />
      </SemanticZoom>

      <LongListMultiSelector layoutMode="grid" gridColumns={4} items={[]} />
      <GridView columns={3} selectionMode="multiple" items={[]} />
      <Tree items={[]} />
      <Accordion defaultValue={["a"]} />
      <ExpanderView header="outlook thread" expander="2 replies" />
      <Collapsible title="details" defaultOpen={false} />
      <Carousel looping />
      <MetroFlow items={[]} height={120} />
      <PropertyGrid entries={[]} showCategories />
    </>
  );
}
```

## 磁贴

### Tile（`LiveTile`）

Rust 别名：`LiveTile`。`TileSize`：`"small"`（1×1，`84×84pt`）| `"medium"`（2×2，`176×176pt`，默认）| `"wide"`（4×2，`360×176pt`）| `"large"`（4×4，`360×360pt`）。`TileMode`：`"static"` | `"flip"` | `"peek"` | `"cycle"` | `"iconic"`。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `title` / `subtitle` | 同名 | `Option<SharedString>` | `None` | 正面标题与副标题。 |
| `size` | `size` | `TileSize` | `Medium` | 磁贴尺寸档位（`small`、`medium`、`wide`、`large`）。 |
| `mode` | `mode` | `TileMode` | `Static` | 动态翻转/循环模板。 |
| `icon` | `icon` | `Option<IconName>` | `None` | 正面图标。 |
| `count` | `count` | `Option<u32>` | `None` | 等宽数字角标计数。 |
| `back_title` / `back_content` | `backTitle` / `backContent` | `Option<SharedString>` | `None` | 背面标题与内容。 |
| `accent` | `accent` | `Option<WpAccent>` | `None` | 单磁贴强调色覆盖。 |
| `flipped` / `default_flipped` | `flipped` / `defaultFlipped` | `Option<bool>` / `bool` | `None` / `false` | 翻转状态。 |
| `auto_cycle` / `disabled` | `autoCycle` / `disabled` | `bool` | `false` | 自动翻转/轮播与禁用开关。 |
| `transparent` | `transparent` | `bool` | `false` | WP8.1 壁纸透传透明磁贴样式（高对比度下自动绘制 `2px` `control_border`）。 |
| `cycle_items` | `cycleItems` | `Vec<SharedString>` | `[]` | 在 `TileMode::Cycle` 模式下顺序轮播的多帧内容列表。 |
| `children` | `children` | `Children` | — | 自定义叠加子元素。 |

事件：`Press`（`onPress`）、`FlipChange(bool)`（`onFlipChange`）。

### BannerTile、HubTile、LiveFolder、TileGrid 与 VariableSizedWrapGrid

- `BannerTile`：`title`、`subtitle`、`icon`、`variant`（`BannerTileVariant`）、`accent`、`disabled`、`accessibility_label`。事件：`Press`。
- `HubTile`：`HubTileSize`（`"default"` / `"medium"` `173x173`、`"small"` `99x99`、`"large"` `358x173`）、`title`、`message`、`notification`、`display_notification`（`false`）、`icon`、`group_tag`、`is_frozen`（`false`）、`state`（`Option<HubTileState>`）、`accent`、`size`（`Option<f32>`）。事件：`Press`、`StateChange(HubTileState)`。
- `LiveFolder`（`src/ui/metro_shell.rs`）：可复用的 WP8.1 开始屏幕动态磁贴文件夹，支持 2×2 / 3×3 缩略图预览、全宽原地展开抽屉与行内重命名。
  - 子项 `LiveFolderTile`：`{ id, title, icon?, count?, accent? }`。
  - Props：`name`（`"Folder"`）、`tiles`（`Vec<LiveFolderTile>`）、`expanded`（`Option<bool>`）、`default_expanded`（`false`）、`editable_name`（`true`）、`accent`（`Option<WpAccent>`）、`size`（`TileSize::Medium`）。
  - 事件：`OpenChange(bool)`（`onOpenChange(open)`）、`TileClick(SharedString)`（`onTileClick(id)`）、`NameChange(SharedString)`（`onNameChange(name)`）。
- `TileGrid`：`columns`（`Option<u32>`，4 或 6 列布局）、`gap`（`8.0`）、`children`。
- `VariableSizedWrapGrid` 与 `VariableSizedWrapGridItem`（`src/ui/metro_controls.rs`）：Win8 开始屏幕跨行列网格容器，支持混排 `1×1` / `2×2` / `4×2` / `4×4` 磁贴单元。
  - `VariableSizedWrapGrid` props：`item_width`（`84.0`）、`item_height`（`84.0`）、`gap`（`8.0`）、`columns`（`4`）、`children`。
  - `VariableSizedWrapGridItem` props：`col_span`（`1`，自动钳制在 `1..=columns`）、`row_span`（`1`）、`children`。

## 列表、网格与语义缩放

- `JumpList`（别名 `LongListSelector`）与 `JumpListGroup`（别名 `LongListSelectorGroup`）：`alphabet`、`active_key`、`overlay_open`、`children`；事件 `Jump(SharedString)`、`OverlayOpenChange(bool)`。分组接收 `letter`、`title`、`children`。A–Z 索引网格浮层采用 WP8.1 缩放过渡（入场 `1.28 -> 1.0`，退场 `1.0 -> 1.18`）并在每次挂载时复位动效，确保快速重开不卡顿。
- `SemanticZoom`：`zoomed_out`/`default_zoomed_out`、`zoomed_out_view`（`Option<Slot>`）、`can_change_views`（`true`）、`toggle_label`、`children`；事件 `ViewChange(bool)`（`zoomed_out`）。
- `ListItem`：`title`、`subtitle`、`icon`、`meta`、`selected`（`false`）、`disabled`（`false`）、`accessibility_label`、`children`；事件 `Press`。
- `ListView`：`items`（`Vec<ListViewItem>`）、`reorder_mode`/`default_reorder_mode`、`selection_mode`（`ListViewSelectionMode`：`"none"` | `"single"` | `"multiple"`）、`selected_ids`/`default_selected_ids`、`show_reorder_toggle`（`false`）、`empty_label`。事件：`Press(SharedString)`、`SelectionChange(Vec<SharedString>)`、`ReorderModeChange(bool)`、`Reorder(ListViewReorderEvent)`。
- `LongListMultiSelector`（别名 `MultiselectList`）：`items`（`Vec<LongListMultiItem>`）、`selected_ids`、`selection_enabled`/`default_selection_enabled`、`enforce_selection_enabled`（`false`）、`layout_mode`（`LongListLayoutMode`：`"list"` | `"grid"`）、`grid_columns`（`4`）、`show_group_headers`（`true`）。事件：`SelectionChange(Vec<SharedString>)`、`SelectionEnabledChange(bool)`、`ItemTap(SharedString)`。
- `GridView`：`items`（`Vec<GridViewItem>`）、`columns`（`3`）、`gap`（`8.0`）、`cell_height`（`104.0`）、`selection_mode`（`GridViewSelectionMode`）、`selected_ids`。事件：`ItemClick(SharedString)`、`SelectionChange(Vec<SharedString>)`。

## 手势、容器与折叠视图

- `PullToRefresh`：`refreshing`（`false`）、`threshold`（`64.0`）、`pull_label`、`release_label`、`refreshing_label`、`disabled`、`children`。事件：`Refresh`。
- `SwipeItem`（别名 `SwipeActions`）：`leading_actions`、`trailing_actions`（`Vec<SwipeActionItem>`）、`action_width`（`76.0`）、`disabled`、`children`。事件：`Action(SharedString)`、`OpenChange(bool)`。
- `Tree`：`items`（`Vec<TreeItem>`）、`expanded`/`default_expanded`、`selected`（`SelectValue`）、`accessibility_label`。事件：`ExpandedChange(Vec<SharedString>)`、`SelectedChange(SharedString)`。
- `Accordion`：`value`/`default_value`、`multiple`（`false`）、`disabled`、`children`。事件：`Change(Vec<SharedString>)`。
- `ExpanderView`：`header`、`expander`、`badge`、`non_expandable_header`、`expanded`/`default_expanded`、`non_expandable`（`false`）、`children`。事件：`ExpandedChange(bool)`。
- `Collapsible`：`open`/`default_open`、`title`、`disabled`、`children`。事件：`OpenChange(bool)`。
- `Carousel`（别名 `FlipView`）：`index`/`default_index`、`orientation`（`CarouselOrientation`）、`looping`（`false`）、`accessibility_label`、`children`。事件：`Select(u32)`。
- `MetroFlow`：`items`（`Vec<MetroFlowItemData>`）、`selected_index`/`default_selected_index`、`height`（`120.0`）。事件：`SelectionChange(u32)`。
- `PropertyGrid`：Cimbalino 对象属性检查器，带强调色分组条 —— `entries`（`Vec<PropertyGridEntry>`，含 `{ group, name, value, kind, options, writable }`，`PropertyEditorKind`：`"text"` | `"bool"` | `"enum"` | `"number"` | `"readOnly"`）、`show_categories`（`true`）。事件：`Changed(PropertyGridChange)`。

## 交互说明

### 移动端触控
- `Tile`、`BannerTile`、`HubTile` 和 `ListItem` 均响应触点方位产生 2.5D 倾斜反馈。
- `PullToRefresh` 与 `SwipeItem` 支持阈值拖拽与震动卡点；`SemanticZoom` 支持双指缩放切换总览视图。
- `ListView` 拖拽把手支持垂直拖放重排并显示强调色插入指示线。

### 桌面端键盘与鼠标
- `PullToRefresh` 响应 `F5` / `Ctrl+R` / `Cmd+R` 快捷键刷新。
- `SwipeItem` 支持鼠标拖动、右键展开以及 `ArrowLeft` / `ArrowRight` / `Delete` / `Escape` 键盘操作。
- `ListView` 除拖拽把手外还提供无障碍上移/下移按钮；`Tree` 与 `Accordion` 支持标准键盘展开与折叠。
