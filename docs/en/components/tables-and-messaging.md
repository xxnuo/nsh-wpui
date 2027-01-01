---
title: "Tables & Messaging"
description: "Table, DataTable, DescriptionList, Item, ResizablePanelGroup, ScrollArea, Scrollbar, Message, MessageGroup, MessageScroller, Bubble, Attachment, Marker, TypingIndicator, and DirectionProvider."
section: components
order: 7
galleryCategory: "tiles"
---

Data presentation and WP8 messaging primitives share the same sharp `0px` discipline: `Table` and `DataTable` drop outer box borders in favor of hairline dividers and `tabular_nums`, `ResizablePanelGroup` and `ScrollArea` provide slim desktop workspace framing, and the messaging suite renders Windows Phone corner-tailed speech bubbles with timeline markers and RTL mirroring support.

This page covers `Table` (`TableHeader`, `TableBody`, `TableFooter`, `TableRow`, `TableHead`, `TableCell`, `TableCaption`), `DataTable`, `DescriptionList` (`DescriptionItem`, `DescriptionTerm`, `DescriptionDetails`), `Item` (`ItemGroup`, `ItemSeparator`, `ItemMedia`, `ItemContent`, `ItemTitle`, `ItemDescription`, `ItemActions`, `ItemHeader`, `ItemFooter`), `ResizablePanelGroup` (`ResizablePanel`), `ScrollArea`, `Scrollbar`, `Message` (`MessageAvatar`, `MessageContent`, `MessageHeader`, `MessageFooter`), `MessageGroup`, `MessageScroller` (`MessageScrollerProvider`, `MessageScrollerViewport`, `MessageScrollerContent`, `MessageScrollerItem`, `MessageScrollerButton`), `Bubble` (`BubbleGroup`, `BubbleContent`, `BubbleReactions`), `Attachment` (`AttachmentMedia`, `AttachmentContent`, `AttachmentTitle`, `AttachmentDescription`, `AttachmentActions`, `AttachmentAction`, `AttachmentTrigger`, `AttachmentGroup`), `Marker` (`MarkerIcon`, `MarkerContent`), `TypingIndicator`, and `DirectionProvider`.

## Usage

```rust
use nsh_core::prelude::*;
use nsh_wpui::{self as wp, DataRow, TableColumn};

view()
    .flex_col()
    .gap(px(16.0))
    .child(
        wp::data_table()
            .columns(vec![
                TableColumn::new("name", "Name"),
                TableColumn::new("status", "Status"),
            ])
            .rows(vec![DataRow::new("1")
                .cell("name", "Lumia 930")
                .cell("status", "Active")])
            .page_size(Some(10)),
    )
    .child(
        wp::description_list()
            .columns(2)
            .child(
                wp::description_item()
                    .child(wp::description_term("OS"))
                    .child(wp::description_details("Windows Phone")),
            ),
    )
    .child(
        wp::resizable_panel_group()
            .horizontal()
            .child(wp::resizable_panel().min_size(120.0).child(wp::body("Left")))
            .child(wp::resizable_panel().min_size(160.0).child(wp::body("Right"))),
    )
    .child(
        wp::message_group()
            .child(
                wp::message()
                    .end()
                    .child(
                        wp::message_content().child(
                            wp::bubble().end().child(
                                wp::bubble_content().child(wp::body("On my way.")),
                            ),
                        ),
                    ),
            )
            .child(
                wp::marker()
                    .separator()
                    .child(wp::marker_content().child(wp::caption("yesterday"))),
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
            <TableHead>Device</TableHead>
            <TableHead>Accent</TableHead>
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
          <DescriptionTerm>OS</DescriptionTerm>
          <DescriptionDetails>Windows Phone</DescriptionDetails>
        </DescriptionItem>
      </DescriptionList>

      <Item variant="default" size="md">
        <ItemContent>
          <ItemTitle>Sync service</ItemTitle>
          <ItemDescription>Last updated 2 minutes ago</ItemDescription>
        </ItemContent>
      </Item>

      <ResizablePanelGroup layout="horizontal">
        <ResizablePanel minSize={120}>Left</ResizablePanel>
        <ResizablePanel minSize={160}>Right</ResizablePanel>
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
                            <BubbleContent>On my way.</BubbleContent>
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
                      <MarkerContent>yesterday</MarkerContent>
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

## Tables & Metadata

### Table & DataTable

`Table` provides static composable parts: `TableHeader`, `TableBody`, `TableFooter`, `TableRow`, `TableHead`, `TableCell`, and `TableCaption`. Prop: `accessibility_label`.

`DataTable` adds sorting, substring filtering, pagination, and selection:

| Rust prop | TSX prop | Type | Default | Description |
| --- | --- | --- | --- | --- |
| `columns` | `columns` | `Vec<TableColumn>` | `[]` | Column definitions. |
| `rows` | `rows` | `Vec<DataRow>` | `[]` | Row records. |
| `selected` | `selected` | `SelectValue` | default | Selected row ID(s). |
| `sort` | `sort` | `Option<TableSort>` | `None` | Active sort column and direction. |
| `filter` | `filter` | `Option<SharedString>` | `None` | Substring filter query. |
| `page_size` / `page` | `pageSize` / `page` | `Option<u32>` | `None` | Pagination controls. |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | Table accessible label. |

Events: `SelectedChange(SharedString)`, `SortChange(TableSort)`, `RowPress(SharedString)`, `PageChange(u32)`.

### DescriptionList & Item

- `DescriptionList`: `orientation` (`Axis::Horizontal`), `columns` (`1`), `children`. Sub-parts: `DescriptionItem`, `DescriptionTerm`, `DescriptionDetails`.
- `Item`: `variant` (`ItemVariant`), `size` (`ItemSize`), `href` (`Option<SharedString>`), `children`. Event: `Press`. Sub-parts: `ItemGroup`, `ItemSeparator`, `ItemMedia`, `ItemContent`, `ItemTitle`, `ItemDescription`, `ItemActions`, `ItemHeader`, `ItemFooter`.

## Split Panes & Scrolling

- `ResizablePanelGroup`: `layout` (`Axis::Horizontal`), `children`. Shorthands: `.horizontal()`, `.vertical()`. Event: `Resize(Vec<f32>)` (`sizes`).
- `ResizablePanel`: `size` (`Option<f32>`), `min_size` (`64.0`), `max_size` (`Option<f32>`), `children`.
- `ScrollArea`: `orientation` (`ScrollAreaOrientation`), `scroll_type` (`ScrollAreaType`), `children`.
- `Scrollbar`: `target` (`Option<ScrollbarTarget>`), `orientation` (`ScrollAreaOrientation`).

## Messaging Suite

- `Message`: `align` (`MessageAlign`), `children`. Shorthand: `.end()`. Parts: `MessageGroup`, `MessageAvatar`, `MessageContent`, `MessageHeader`, `MessageFooter`.
- `MessageScroller`: outer transcript frame paired with `MessageScrollerProvider`, `MessageScrollerViewport`, `MessageScrollerContent`, `MessageScrollerItem`, and `MessageScrollerButton`.
- `Bubble`: WP8 sharp `0px` speech bubble with corner tail. Props: `variant` (`BubbleVariant`), `align` (`BubbleAlign`), `children`. Shorthands: `.secondary()`, `.muted()`, `.tinted()`, `.outline()`, `.ghost()`, `.destructive()`, `.end()`. Parts: `BubbleGroup`, `BubbleContent`, `BubbleReactions`.
- `Attachment`: `state` (`AttachmentState`), `size` (`AttachmentSize`), `orientation` (`AttachmentOrientation`), `children`. Parts: `AttachmentMedia`, `AttachmentContent`, `AttachmentTitle`, `AttachmentDescription`, `AttachmentActions`, `AttachmentAction`, `AttachmentTrigger`, `AttachmentGroup`.
- `Marker`: `variant` (`MarkerVariant`), `pressable` (`false`), `link` (`false`), `accessibility_label`, `children`. Shorthands: `.separator()`, `.border()`. Event: `Press`. Parts: `MarkerIcon`, `MarkerContent`.
- `TypingIndicator` (`src/ui/wp_experience.rs`): staggered 3-dot Metro typing pulse (`0ms` / `180ms` / `360ms`) suitable for embedding inside chat bubbles or conversation headers. Props: `active` (`true`), `label` (`SharedString`, e.g. `"typing"`), `dot_size` (`6.0`). Honors `loops_paused()` and `reduce_motion()`.
- `DirectionProvider`: `direction` (`Direction`, `ltr` / `rtl`), `children`.

## Interaction Notes

### Mobile Touch
- `DataTable` scrolls smoothly across wide columns and handles row taps via `RowPress`.
- `ScrollArea` supports inertial touch scrolling with slim fading Metro scrollbars; `MessageScrollerButton` jumps back to the latest message.

### Desktop Keyboard & Mouse
- `DataTable` headers toggle sort direction on click/activation and rows support keyboard selection.
- `ResizablePanelGroup` dividers highlight with the active accent color on hover/drag for precise pane resizing.
- `DirectionProvider` mirrors alignment and bubble tail geometry cleanly for RTL locales.
