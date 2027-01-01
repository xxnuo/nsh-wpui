---
title: "Tiles & Lists"
description: "Tile (LiveTile), BannerTile, HubTile, LiveFolder, TileGrid, VariableSizedWrapGrid, JumpList, SemanticZoom, ListItem, ListView, LongListMultiSelector, GridView, PullToRefresh, SwipeItem, Tree, Accordion, ExpanderView, Collapsible, Carousel (FlipView), MetroFlow, and PropertyGrid."
section: components
order: 6
galleryCategory: "tiles"
---

Live tiles and typographic lists form the signature experience of Windows Phone. Every tile sits flush on a `0px` grid with pointer-aware 2.5D `tile_tilt`, while grouped lists pair accent letter squares (`JumpList`) with `SemanticZoom` overview jumps, drag-to-reorder (`ListView`), and cross-platform `PullToRefresh` / `SwipeItem` interactions.

This page covers `Tile` (`LiveTile`), `BannerTile`, `HubTile`, `LiveFolder` (`LiveFolderTile`), `TileGrid`, `VariableSizedWrapGrid` (`VariableSizedWrapGridItem`), `JumpList` (`LongListSelector`, `JumpListGroup`), `SemanticZoom`, `ListItem`, `ListView`, `LongListMultiSelector` (`MultiselectList`), `GridView`, `PullToRefresh`, `SwipeItem` (`SwipeActions`), `Tree`, `Accordion`, `ExpanderView`, `Collapsible`, `Carousel` (`FlipView`), `MetroFlow`, and `PropertyGrid`.

## Usage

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
                    .back_content("2 unread threads"),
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
            .subtitle("explore Windows Phone controls")
            .icon(IconName::Star),
    )
    .child(
        wp::semantic_zoom()
            .zoomed_out(move || Some(zoomed_out.get()))
            .on_view_change(move |z: &bool| zoomed_out.set(*z))
            .zoomed_out_view(wp::body("A–Z Overview Grid"))
            .child(
                wp::jump_list()
                    .child(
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
                title: "First item".into(),
                subtitle: Some("drag handle to reorder".into()),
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
          backContent="2 unread threads"
        />
        <HubTile title="photos" tileSize="medium" notification="12" displayNotification />
      </TileGrid>

      <BannerTile title="featured hub" subtitle="explore Windows Phone controls" icon="star" />

      <PullToRefresh refreshing={refreshing()} onRefresh={() => setRefreshing(true)}>
        <SwipeItem trailingActions={[{ id: "delete", label: "delete", icon: "delete", destructive: true, accent: false }]} onAction={() => {}}>
          <ListItem title="Inbox thread" subtitle="swipe left for actions" meta="12:04" />
        </SwipeItem>
      </PullToRefresh>

      <JumpList>
        <JumpListGroup letter="A">
          <ListItem title="Alex Morgan" subtitle="online" />
        </JumpListGroup>
      </JumpList>

      <SemanticZoom zoomedOutView={<div>A–Z Overview</div>}>
        <ListView
          selectionMode="single"
          showReorderToggle
          items={[{ id: "1", title: "First item", disabled: false }]}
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

## Tiles

### Tile (`LiveTile`)

Rust alias: `LiveTile`. `TileSize`: `"small"` (1×1, `84×84pt`) | `"medium"` (2×2, `176×176pt`, default) | `"wide"` (4×2, `360×176pt`) | `"large"` (4×4, `360×360pt`). `TileMode`: `"static"` | `"flip"` | `"peek"` | `"cycle"` | `"iconic"`.

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `title` / `subtitle` | same | `Option<SharedString>` | `None` | Front title and subtitle. |
| `size` | `size` | `TileSize` | `Medium` | Grid span tier (`small`, `medium`, `wide`, `large`). |
| `mode` | `mode` | `TileMode` | `Static` | Live animation template. |
| `icon` | `icon` | `Option<IconName>` | `None` | Front glyph. |
| `count` | `count` | `Option<u32>` | `None` | `tabular_nums` badge counter. |
| `back_title` / `back_content` | `backTitle` / `backContent` | `Option<SharedString>` | `None` | Flip/peek reverse side text. |
| `accent` | `accent` | `Option<WpAccent>` | `None` | Per-tile accent override. |
| `flipped` / `default_flipped` | `flipped` / `defaultFlipped` | `Option<bool>` / `bool` | `None` / `false` | Flip state. |
| `auto_cycle` / `disabled` | `autoCycle` / `disabled` | `bool` | `false` | Auto-flip/cycle timer and disabled flag. |
| `transparent` | `transparent` | `bool` | `false` | WP8.1 wallpaper-passthrough transparent tile surface (renders `2px` `control_border` in high contrast). |
| `cycle_items` | `cycleItems` | `Vec<SharedString>` | `[]` | Multi-frame content strings cycled sequentially in `TileMode::Cycle`. |
| `children` | `children` | `Children` | — | Custom overlay nodes. |

Events: `Press` (`onPress`), `FlipChange(bool)` (`onFlipChange`).

### BannerTile, HubTile, LiveFolder, TileGrid & VariableSizedWrapGrid

- `BannerTile`: `title`, `subtitle`, `icon`, `variant` (`BannerTileVariant`), `accent`, `disabled`, `accessibility_label`. Event: `Press`.
- `HubTile`: `HubTileSize` (`"default"` / `"medium"` `173x173`, `"small"` `99x99`, `"large"` `358x173`), `title`, `message`, `notification`, `display_notification` (`false`), `icon`, `group_tag`, `is_frozen` (`false`), `state` (`Option<HubTileState>`), `accent`, `size` (`Option<f32>`). Events: `Press`, `StateChange(HubTileState)`.
- `LiveFolder` (`src/ui/metro_shell.rs`): reusable WP8.1 Start Screen live tile folder with 2×2 / 3×3 miniature tile preview, full-width in-place expansion drawer, and inline folder renaming.
  - Child item `LiveFolderTile`: `{ id, title, icon?, count?, accent? }`.
  - Props: `name` (`"Folder"`), `tiles` (`Vec<LiveFolderTile>`), `expanded` (`Option<bool>`), `default_expanded` (`false`), `editable_name` (`true`), `accent` (`Option<WpAccent>`), `size` (`TileSize::Medium`).
  - Events: `OpenChange(bool)` (`onOpenChange(open)`), `TileClick(SharedString)` (`onTileClick(id)`), `NameChange(SharedString)` (`onNameChange(name)`).
- `TileGrid`: `columns` (`Option<u32>` for 4/6-column responsive layouts), `gap` (`8.0`), `children`.
- `VariableSizedWrapGrid` & `VariableSizedWrapGridItem` (`src/ui/metro_controls.rs`): Win8 Start Screen multi-span wrap grid supporting mixed `1×1` / `2×2` / `4×2` / `4×4` cells.
  - `VariableSizedWrapGrid` props: `item_width` (`84.0`), `item_height` (`84.0`), `gap` (`8.0`), `columns` (`4`), `children`.
  - `VariableSizedWrapGridItem` props: `col_span` (`1`, clamped to `1..=columns`), `row_span` (`1`), `children`.

## Lists, Grids & Zoom

- `JumpList` (alias `LongListSelector`) & `JumpListGroup` (alias `LongListSelectorGroup`): `alphabet`, `active_key`, `overlay_open`, `children`; events `Jump(SharedString)`, `OverlayOpenChange(bool)`. Group accepts `letter`, `title`, `children`. The A–Z JumpList grid overlay uses authentic WP8.1 scale-zoom motion (`1.28 -> 1.0` in, `1.0 -> 1.18` out) with per-mount motion reset so rapid re-opening stays crisp.
- `SemanticZoom`: `zoomed_out`/`default_zoomed_out`, `zoomed_out_view` (`Option<Slot>`), `can_change_views` (`true`), `toggle_label`, `children`; event `ViewChange(bool)` (`zoomed_out`).
- `ListItem`: `title`, `subtitle`, `icon`, `meta`, `selected` (`false`), `disabled` (`false`), `accessibility_label`, `children`; event `Press`.
- `ListView`: `items` (`Vec<ListViewItem>`), `reorder_mode`/`default_reorder_mode`, `selection_mode` (`ListViewSelectionMode`: `"none"` | `"single"` | `"multiple"`), `selected_ids`/`default_selected_ids`, `show_reorder_toggle` (`false`), `empty_label`. Events: `Press(SharedString)`, `SelectionChange(Vec<SharedString>)`, `ReorderModeChange(bool)`, `Reorder(ListViewReorderEvent)`.
- `LongListMultiSelector` (alias `MultiselectList`): `items` (`Vec<LongListMultiItem>`), `selected_ids`, `selection_enabled`/`default_selection_enabled`, `enforce_selection_enabled` (`false`), `layout_mode` (`LongListLayoutMode`: `"list"` | `"grid"`), `grid_columns` (`4`), `show_group_headers` (`true`). Events: `SelectionChange(Vec<SharedString>)`, `SelectionEnabledChange(bool)`, `ItemTap(SharedString)`.
- `GridView`: `items` (`Vec<GridViewItem>`), `columns` (`3`), `gap` (`8.0`), `cell_height` (`104.0`), `selection_mode` (`GridViewSelectionMode`), `selected_ids`. Events: `ItemClick(SharedString)`, `SelectionChange(Vec<SharedString>)`.

## Gestures, Containers & Expanders

- `PullToRefresh`: `refreshing` (`false`), `threshold` (`64.0`), `pull_label`, `release_label`, `refreshing_label`, `disabled`, `children`. Event: `Refresh`.
- `SwipeItem` (alias `SwipeActions`): `leading_actions`, `trailing_actions` (`Vec<SwipeActionItem>`), `action_width` (`76.0`), `disabled`, `children`. Events: `Action(SharedString)`, `OpenChange(bool)`.
- `Tree`: `items` (`Vec<TreeItem>`), `expanded`/`default_expanded`, `selected` (`SelectValue`), `accessibility_label`. Events: `ExpandedChange(Vec<SharedString>)`, `SelectedChange(SharedString)`.
- `Accordion`: `value`/`default_value`, `multiple` (`false`), `disabled`, `children`. Event: `Change(Vec<SharedString>)`.
- `ExpanderView`: `header`, `expander`, `badge`, `non_expandable_header`, `expanded`/`default_expanded`, `non_expandable` (`false`), `children`. Event: `ExpandedChange(bool)`.
- `Collapsible`: `open`/`default_open`, `title`, `disabled`, `children`. Event: `OpenChange(bool)`.
- `Carousel` (alias `FlipView`): `index`/`default_index`, `orientation` (`CarouselOrientation`), `looping` (`false`), `accessibility_label`, `children`. Event: `Select(u32)`.
- `MetroFlow`: `items` (`Vec<MetroFlowItemData>`), `selected_index`/`default_selected_index`, `height` (`120.0`). Event: `SelectionChange(u32)`.
- `PropertyGrid`: Cimbalino object inspector with accent category bars — `entries` (`Vec<PropertyGridEntry>` with `{ group, name, value, kind, options, writable }`, `PropertyEditorKind`: `"text"` | `"bool"` | `"enum"` | `"number"` | `"readOnly"`), `show_categories` (`true`). Event: `Changed(PropertyGridChange)`.

## Interaction Notes

### Mobile Touch
- `Tile`, `BannerTile`, `HubTile`, and `ListItem` apply pointer-aware 2.5D tilt feedback.
- `PullToRefresh` and `SwipeItem` detect touch drag thresholds with haptic detents; `SemanticZoom` supports pinch toggling.
- `ListView` drag handles allow touch drag-to-reorder with a live accent drop indicator.

### Desktop Keyboard & Mouse
- `PullToRefresh` responds to `F5` / `Ctrl+R` / `Cmd+R`.
- `SwipeItem` supports mouse drag, right-click reveal, and keyboard `ArrowLeft` / `ArrowRight` / `Delete` / `Escape`.
- `ListView` includes accessible Move Up / Move Down buttons alongside drag handles; `Tree` and `Accordion` support standard keyboard expansion.
