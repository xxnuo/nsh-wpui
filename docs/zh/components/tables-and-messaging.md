---
title: "表格与消息"
description: "Table、DataTable、DescriptionList、Item、ResizablePanelGroup、ScrollArea、Scrollbar、Message、MessageGroup、MessageScroller、Bubble、Attachment、Marker、TypingIndicator 与 DirectionProvider。"
section: components
order: 7
galleryCategory: "tiles"
---

数据表格与 WP8 消息组件延续一致的 `0px` 直角规范：`Table` 与 `DataTable` 省去外框线，采用细分隔线和等宽数字 `tabular_nums`；`ResizablePanelGroup` 与 `ScrollArea` 提供桌面端纤细滚动与分栏；消息组件套件还原 WP8 尖角气泡、时间线标记及 RTL 镜像排版。

本页覆盖 `Table` 系列、`DataTable`、`DescriptionList` 系列、`Item` 系列、`ResizablePanelGroup` / `ResizablePanel`、`ScrollArea` / `Scrollbar`、`Message` 系列、`MessageGroup`、`MessageScroller` 系列、`Bubble` 系列、`Attachment` 系列、`Marker` 系列、`TypingIndicator` 和 `DirectionProvider`。

## 用法

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, DataRow, TableColumn};

view()
    .flex_col()
    .gap(px(16.0))
    .child(
        wp::data_table()
            .columns(vec![
                TableColumn::new("name", "名称"),
                TableColumn::new("status", "状态"),
            ])
            .rows(vec![DataRow::new("1")
                .cell("name", "Lumia 930")
                .cell("status", "在线")])
            .page_size(Some(10)),
    )
    .child(
        wp::description_list()
            .columns(2)
            .child(
                wp::description_item()
                    .child(wp::description_term("系统"))
                    .child(wp::description_details("Windows Phone")),
            ),
    )
    .child(
        wp::resizable_panel_group()
            .horizontal()
            .child(wp::resizable_panel().min_size(120.0).child(wp::body("左侧栏")))
            .child(wp::resizable_panel().min_size(160.0).child(wp::body("右侧栏"))),
    )
    .child(
        wp::message_group()
            .child(
                wp::message()
                    .end()
                    .child(
                        wp::message_content().child(
                            wp::bubble().end().child(
                                wp::bubble_content().child(wp::body("正在路上。")),
                            ),
                        ),
                    ),
            )
            .child(
                wp::marker()
                    .separator()
                    .child(wp::marker_content().child(wp::caption("昨天"))),
            ),
    )
```

```tsx
import {
  Attachment,
  AttachmentContent,
  AttachmentDescription,
  AttachmentTitle,
  Bubble,
  BubbleContent,
  BubbleGroup,
  DataTable,
  DescriptionDetails,
  DescriptionItem,
  DescriptionList,
  DescriptionTerm,
  DirectionProvider,
  Item,
  ItemContent,
  ItemDescription,
  ItemTitle,
  Marker,
  MarkerContent,
  Message,
  MessageContent,
  MessageGroup,
  MessageScroller,
  MessageScrollerContent,
  MessageScrollerItem,
  MessageScrollerViewport,
  ResizablePanel,
  ResizablePanelGroup,
  ScrollArea,
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "nsh-wpui";

export function TablesAndMessagingExample() {
  return (
    <>
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead>设备</TableHead>
            <TableHead>主题色</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <TableRow>
            <TableCell>Lumia 930</TableCell>
            <TableCell>Cyan</TableCell>
          </TableRow>
        </TableBody>
      </Table>

      <DataTable columns={[]} rows={[]} pageSize={10} onRowPress={() => {}} />

      <DescriptionList columns={2}>
        <DescriptionItem>
          <DescriptionTerm>系统</DescriptionTerm>
          <DescriptionDetails>Windows Phone</DescriptionDetails>
        </DescriptionItem>
      </DescriptionList>

      <Item variant="default" size="md">
        <ItemContent>
          <ItemTitle>同步服务</ItemTitle>
          <ItemDescription>2 分钟前更新</ItemDescription>
        </ItemContent>
      </Item>

      <ResizablePanelGroup layout="horizontal">
        <ResizablePanel minSize={120}>左侧栏</ResizablePanel>
        <ResizablePanel minSize={160}>右侧栏</ResizablePanel>
      </ResizablePanelGroup>

      <ScrollArea orientation="vertical">
        <DirectionProvider direction="ltr">
          <MessageScroller>
            <MessageScrollerViewport>
              <MessageScrollerContent>
                <MessageScrollerItem>
                  <MessageGroup>
                    <Message align="end">
                      <MessageContent>
                        <BubbleGroup>
                          <Bubble variant="default" align="end">
                            <BubbleContent>正在路上。</BubbleContent>
                          </Bubble>
                        </BubbleGroup>
                        <Attachment>
                          <AttachmentContent>
                            <AttachmentTitle>route.gpx</AttachmentTitle>
                            <AttachmentDescription>14 KB</AttachmentDescription>
                          </AttachmentContent>
                        </Attachment>
                      </MessageContent>
                    </Message>
                    <Marker variant="separator">
                      <MarkerContent>昨天</MarkerContent>
                    </Marker>
                  </MessageGroup>
                </MessageScrollerItem>
              </MessageScrollerContent>
            </MessageScrollerViewport>
          </MessageScroller>
        </DirectionProvider>
      </ScrollArea>
    </>
  );
}
```

## 表格与元数据

### Table 与 DataTable

`Table` 提供静态组合子组件：`TableHeader`、`TableBody`、`TableFooter`、`TableRow`、`TableHead`、`TableCell`、`TableCaption`。属性：`accessibility_label`。

`DataTable` 内置排序、子串过滤、分页和行选择：

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `columns` | `columns` | `Vec<TableColumn>` | `[]` | 列定义集合。 |
| `rows` | `rows` | `Vec<DataRow>` | `[]` | 行数据集合。 |
| `selected` | `selected` | `SelectValue` | 默认 | 选中行 ID。 |
| `sort` | `sort` | `Option<TableSort>` | `None` | 当前排序列与方向。 |
| `filter` | `filter` | `Option<SharedString>` | `None` | 过滤关键字。 |
| `page_size` / `page` | `pageSize` / `page` | `Option<u32>` | `None` | 分页配置。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 表格无障碍标签。 |

事件：`SelectedChange(SharedString)`、`SortChange(TableSort)`、`RowPress(SharedString)`、`PageChange(u32)`。

### DescriptionList 与 Item

- `DescriptionList`：`orientation`（`Axis::Horizontal`）、`columns`（`1`）、`children`。子组件：`DescriptionItem`、`DescriptionTerm`、`DescriptionDetails`。
- `Item`：`variant`（`ItemVariant`）、`size`（`ItemSize`）、`href`（`Option<SharedString>`）、`children`。事件：`Press`。子组件：`ItemGroup`、`ItemSeparator`、`ItemMedia`、`ItemContent`、`ItemTitle`、`ItemDescription`、`ItemActions`、`ItemHeader`、`ItemFooter`。

## 分栏与滚动容器

- `ResizablePanelGroup`：`layout`（`Axis::Horizontal`）、`children`。简写方法：`.horizontal()`、`.vertical()`。事件：`Resize(Vec<f32>)`（`sizes`）。
- `ResizablePanel`：`size`（`Option<f32>`）、`min_size`（`64.0`）、`max_size`（`Option<f32>`）、`children`。
- `ScrollArea`：`orientation`（`ScrollAreaOrientation`）、`scroll_type`（`ScrollAreaType`）、`children`。
- `Scrollbar`：`target`（`Option<ScrollbarTarget>`）、`orientation`（`ScrollAreaOrientation`）。

## 消息会话组件

- `Message`：`align`（`MessageAlign`）、`children`。简写方法：`.end()`。子组件：`MessageGroup`、`MessageAvatar`、`MessageContent`、`MessageHeader`、`MessageFooter`。
- `MessageScroller`：消息记录外框，配套 `MessageScrollerProvider`、`MessageScrollerViewport`、`MessageScrollerContent`、`MessageScrollerItem` 和 `MessageScrollerButton`。
- `Bubble`：WP8 `0px` 直角尖角对话气泡。属性：`variant`（`BubbleVariant`）、`align`（`BubbleAlign`）、`children`。简写方法：`.secondary()`、`.muted()`、`.tinted()`、`.outline()`、`.ghost()`、`.destructive()`、`.end()`。子组件：`BubbleGroup`、`BubbleContent`、`BubbleReactions`。
- `Attachment`：`state`（`AttachmentState`）、`size`（`AttachmentSize`）、`orientation`（`AttachmentOrientation`）、`children`。子组件：`AttachmentMedia`、`AttachmentContent`、`AttachmentTitle`、`AttachmentDescription`、`AttachmentActions`、`AttachmentAction`、`AttachmentTrigger`、`AttachmentGroup`。
- `Marker`：`variant`（`MarkerVariant`）、`pressable`（`false`）、`link`（`false`）、`accessibility_label`、`children`。简写方法：`.separator()`、`.border()`。事件：`Press`。子组件：`MarkerIcon`、`MarkerContent`。
- `TypingIndicator`（`src/ui/wp_experience.rs`）：错峰三点 Metro 正在输入脉冲指示器（`0ms` / `180ms` / `360ms`），适用于对话气泡或会话顶部状态行。Props：`active`（`true`）、`label`（`SharedString`，如 `"typing"`）、`dot_size`（`6.0`），自动遵守 `loops_paused()` 与 `reduce_motion()`。
- `DirectionProvider`：`direction`（`Direction`，`ltr` / `rtl`）、`children`。

## 交互说明

### 移动端触控
- `DataTable` 支持宽表平滑滚动，点击行触发 `RowPress`。
- `ScrollArea` 提供惯性触控滚动与纤细渐隐滚动条；`MessageScrollerButton` 可一键跳回最新消息。

### 桌面端键盘与鼠标
- `DataTable` 表头支持点击排序，数据行支持键盘选择。
- `ResizablePanelGroup` 分隔条在悬停或拖拽时以强调色高亮。
- `DirectionProvider` 在 RTL 语言环境下自动镜像对齐方式与气泡尾尖方向。
