---
title: "展示与排版"
description: "Windows Phone 字阶排版、Markdown、Badge、FilterChip、Avatar、Card、Panel、Surface、MetroSection、Separator、Kbd、Shortcut、Icon 与 IconCatalog。"
section: components
order: 2
galleryCategory: "typography"
---

Metro 设计语言以排版层级和平坦色块取代多余边框与投影。所有展示容器默认采用 `0px` 直角与零阴影，配合内置 Open Sans 字阶（`46/34/24/20/15/12pt`）以及 `WindowsIcons`（`1,263` 枚 `currentColor` 单色图标）。

本页覆盖 `Heading`、`Subheader`、`Title`、`Subtitle`、`Body`、`Caption`、`Code`、`Markdown`、`Badge`、`FilterChip`、`Avatar`（`AvatarBadge`、`AvatarGroup`、`AvatarGroupCount`）、`Card`（`CardHeader`、`CardTitle`、`CardDescription`、`CardAction`、`CardContent`、`CardFooter`）、`ImageCard`、`Panel`、`Surface`、`MetroSection`、`Separator`、`Kbd`（`KbdGroup`）、`Shortcut`、`Icon` 和 `IconCatalog`，并附带 `AspectRatio`、`Marquee`、`RelativeTimeText` 与 `WpDateTimeText`。

## 用法

```rust
use nsh_core::prelude::*;
use nsh_wpui::{
    self as wp, AvatarBadgeStatus, BadgeVariant, IconName, SurfaceLevel,
};

let unread_only = signal(true);

view()
    .flex_col()
    .gap(px(16.0))
    .child(wp::heading("messages"))
    .child(wp::subheader("recent"))
    .child(wp::title("thread summary"))
    .child(wp::subtitle("unread conversations"))
    .child(wp::body("Flat Metro hierarchy relies on scale and contrast."))
    .child(wp::caption("12PT · SUBTLE METADATA"))
    .child(wp::code("nsh_wpui::init()"))
    .child(wp::markdown("See **Metro** docs or [source](https://example.com)."))
    .child(
        view()
            .flex_row()
            .gap(px(8.0))
            .child(wp::badge("live").variant(BadgeVariant::Accent))
            .child(
                wp::filter_chip("unread")
                    .selected(move || Some(unread_only.get()))
                    .on_change(move |v: &bool| unread_only.set(*v)),
            ),
    )
    .child(
        wp::avatar_group()
            .child(
                wp::avatar("Alex Morgan")
                    .child(wp::avatar_badge(AvatarBadgeStatus::Online)),
            )
            .child(wp::avatar_group_count("+3")),
    )
    .child(
        wp::metro_section()
            .title("appearance")
            .description(Some(SharedString::from("平坦无阴影容器")))
            .child(
                wp::card()
                    .accent_bar(true)
                    .child(wp::card_header().child(wp::card_title("accent card")))
                    .child(wp::card_content().child(wp::body("左侧 3px 强调色条。"))),
            ),
    )
    .child(wp::separator().thick())
    .child(
        view()
            .flex_row()
            .gap(px(8.0))
            .child(wp::icon(IconName::Mail).size(px(20.0)))
            .child(wp::shortcut("mod-shift-p")),
    )
    .child(wp::surface().level(SurfaceLevel::Inset).child(wp::icon_catalog()))
```

```tsx
import { createSignal } from "nsh";
import {
  Avatar,
  AvatarBadge,
  AvatarGroup,
  AvatarGroupCount,
  Badge,
  Body,
  Caption,
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  Code,
  FilterChip,
  Heading,
  Icon,
  IconCatalog,
  ImageCard,
  Kbd,
  KbdGroup,
  Markdown,
  MetroSection,
  Panel,
  Separator,
  Shortcut,
  Subheader,
  Subtitle,
  Surface,
  Title,
} from "nsh-wpui";

export function DisplayExample() {
  const [unreadOnly, setUnreadOnly] = createSignal(true);

  return (
    <>
      <Heading text="messages" />
      <Subheader text="recent" />
      <Title text="thread summary" />
      <Subtitle text="unread conversations" />
      <Body text="Flat Metro hierarchy relies on scale and contrast." />
      <Caption text="12PT · SUBTLE METADATA" />
      <Code text="nsh_wpui::init()" />
      <Markdown source="See **Metro** docs or [source](https://example.com)." onLinkPress={() => {}} />

      <Badge label="live" variant="accent" />
      <FilterChip label="unread" selected={unreadOnly()} onChange={setUnreadOnly} />

      <AvatarGroup>
        <Avatar name="Alex Morgan">
          <AvatarBadge status="online" />
        </Avatar>
        <AvatarGroupCount count="+3" />
      </AvatarGroup>

      <MetroSection title="appearance" description="平坦无阴影容器">
        <Card accentBar>
          <CardHeader><CardTitle text="accent card" /></CardHeader>
          <CardContent><Body text="左侧 3px 强调色条。" /></CardContent>
        </Card>
      </MetroSection>

      <ImageCard imageUrl="/cover.jpg" caption="Lumia 930" subtitle="camera roll" ratio={4 / 3} />
      <Panel title="notes" variant="fill" accentBar />
      <Surface level="inset"><IconCatalog limit={24} onSelect={() => {}} /></Surface>
      <Separator orientation="horizontal" thickness={2} />
      <KbdGroup><Kbd key="Win" /><Kbd key="S" /></KbdGroup>
      <Shortcut keys="mod-shift-p" />
      <Icon name="mail" size={20} color="accent" />
    </>
  );
}
```

## 字阶与代码文本

`Heading`（`46pt` Light）、`Subheader`（`34pt` Light）、`Title`（`24pt` Light）、`Subtitle`（`20pt` Regular）、`Body`（`15pt` Regular）、`Caption`（`12pt` Subtle）以及 `Code`（等宽行内代码 + `tabular_nums`）共享 `TypeProps`：

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `text` | `text` | `Option<SharedString>` | `None` | 显示文本。 |
| `scale` | `scale` | `Option<WpTypeScale>` | `None` | 覆盖字阶（`panorama`、`header`、`subheader`、`title`、`subtitle`、`body`、`kicker`、`caption`）。 |
| `numeric` | `numeric` | `bool` | `false` | 启用等宽数字 `tabular_nums`。 |
| `lowercase` | `lowercase` | `bool` | `false` | 强制小写转换。 |
| `uppercase` | `uppercase` | `bool` | `false` | 强制大写转换。 |
| `children` | `children` | `Children` | — | 可选子元素。 |

### Markdown

Rust 构造函数：`wp::markdown(source)`。

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `source` | `source` | `SharedString` | — | CommonMark / GFM 文档内容。 |
| `selectable` | `selectable` | `bool` | `true` | 是否允许选中文本。 |

事件：`MarkdownEvent::LinkPress(SharedString)`（`onLinkPress(url)`）。

## Badge 与 FilterChip

`BadgeVariant`：`"default"` | `"accent"` | `"primary"` | `"success"` | `"warning"` | `"danger"` | `"info"`。`Badge` 与 `FilterChip` 均支持 `wp_sizable!`（`.small()`、`.medium()`、`.large()`）。

### Badge Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `label` | `label` | `Option<SharedString>` | `None` | 徽标文案或数字。 |
| `variant` | `variant` | `BadgeVariant` | `Default` | 语义色彩变体。 |
| `outline` | `outline` | `bool` | `false` | 启用描边模式。 |
| `size` | `size` | `ControlSize` | `Medium` | 尺寸档位。 |
| `numeric` | `numeric` | `bool` | `true` | 对计数启用等宽数字。 |
| `children` | `children` | `Children` | — | 可选自定义内容。 |

### FilterChip Props 与事件

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `label` | `label` | `SharedString` | `""` | 标签文本。 |
| `value_text` | `valueText` | `Option<SharedString>` | `None` | 可选附加值文本。 |
| `selected` | `selected` | `Option<bool>` | `None` | 受控选中态。 |
| `default_selected` | `defaultSelected` | `bool` | `false` | 非受控初始态。 |
| `dismissible` | `dismissible` | `bool` | `false` | 显示移除按钮。 |
| `icon` | `icon` | `Option<IconName>` | `None` | 可选前置图标。 |
| `size` | `size` | `ControlSize` | `Medium` | 尺寸档位。 |
| `disabled` | `disabled` | `bool` | `false` | 禁用切换与移除。 |
| `accessibility_label` | `accessibilityLabel` | `Option<SharedString>` | `None` | 读屏标签。 |

事件：`Change(bool)`（`onChange(selected)`）、`Press`（`onPress`）、`Dismiss`（`onDismiss`）、`Clear`（`onClear`）。

## Avatar 头像系列

默认采用 Windows Phone People Hub 方形头像（`circle = false`）。`AvatarSize`：`"sm"` | `"default"` | `"lg"` | `"xl"`。`AvatarBadgeStatus`：`"accent"` | `"online"` | `"away"` | `"busy"` | `"offline"`。

- `Avatar`：`name`、`src`（`Option<ImageSrc>`）、`fallback`、`alt`、`size`（`AvatarSize`）、`circle`（`false`）、`children`。
- `AvatarBadge`：`status`（`AvatarBadgeStatus`）、`icon`（`Option<IconName>`）、`children`。
- `AvatarGroup`：`limit`（`4`）、`total`（`Option<u32>`）、`accessibility_label`、`children`。
- `AvatarGroupCount`：`count`、`size`（`AvatarSize`）、`circle`（`false`）、`icon`、`children`。

## Card、ImageCard、Panel、Surface 与 MetroSection

- `Card`：`accent_bar`（`false`）、`bordered`（`false`）、`children`。组合子组件：`CardHeader`、`CardTitle`、`CardDescription`、`CardAction`、`CardContent`、`CardFooter`。
- `ImageCard`：`src`（`Option<ImageSrc>`）、`image_url`（`Option<SharedString>`）、`caption`、`subtitle`、`alt`、`ratio`（`4.0 / 3.0`）、`accent_bar`（`false`）、`children`。
- `Panel`：`title`、`variant`（`PanelVariant`：`"fill"` | `"outline"`）、`accent_bar`（`false`）、`children`。构造函数：`wp::panel(title)`。
- `Surface`：`level`（`SurfaceLevel`：`"background"` | `"surface"` | `"inset"` | `"chrome"`）、`accent_bar`（`false`）、`bordered`（`false`）、`children`。
- `MetroSection`：`title`（`SharedString`）、`description`（`Option<SharedString>`）、`divider`（`true`）、`action`（`Option<Slot>`）、`children`。

## Separator、Kbd、KbdGroup 与 Shortcut

- `Separator`：`orientation`（`Axis::Horizontal`）、`thickness`（`tokens::HAIRLINE`）、`decorative`（`true`）。简写方法：`.thick()`、`.horizontal()`、`.vertical()`。
- `Kbd`：`key`、`icon`、`accessibility_label`、`children`。构造函数：`wp::kbd(key)`。
- `KbdGroup`：`children`。
- `Shortcut`：`keys`（`SharedString`，如 `"mod-shift-p"`）。构造函数：`wp::shortcut(keys)`。

## Icon 与 IconCatalog

`IconColor`：`"inherit"` | `"foreground"` | `"subtle"` | `"dim"` | `"accent"` | `"onAccent"` | `"danger"` | `"warning"` | `"success"` | `"info"`。注意：Rust 中 `wp::icon(IconName)` 直接返回样式化的 `Svg`，TSX/组件 `Icon` 使用 `IconProps`。

### Icon Props

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name` | `name` | `IconName` | `IconName::Info` | 1,263 枚 `WindowsIcons` 图标之一。 |
| `size` | `size` | `f32` | `ICON_SIZE` | 图标尺寸（pt）。 |
| `color` | `color` | `IconColor` | `Inherit` | 语义色角色（`Inherit` 时跟随 `currentColor`）。 |
| `label` | `label` | `Option<SharedString>` | `None` | 非装饰性图标的无障碍标签。 |

### IconCatalog Props 与事件

| Rust prop | TSX prop | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `query` | `query` | `Option<SharedString>` | `None` | 受控搜索词。 |
| `default_query` | `defaultQuery` | `SharedString` | `""` | 非受控初始搜索词。 |
| `search_label` | `searchLabel` | `Option<SharedString>` | `None` | 搜索框无障碍标签。 |
| `placeholder` | `placeholder` | `Option<SharedString>` | `None` | 占位提示文字。 |
| `selected` | `selected` | `Option<SharedString>` | `None` | 当前高亮图标名称。 |
| `limit` | `limit` | `u32` | `24` | 单次查询最大展示数量。 |

事件：`Select(IconName)`（`onSelect(icon)`）、`QueryChange(SharedString)`（`onQueryChange(query)`）。

## 辅助展示组件

- `AspectRatio`：`ratio`（`1.0`）、`children`。
- `Marquee`：`items`（`Vec<SharedString>`）、`speed`（`60.0`）、`reverse`（`false`）、`gap`（`SPACE_6`）、`pause_on_hover`（`false`）、`children`。
- `RelativeTimeText`：`seconds_ago`（`0`）、`accent`（`false`）。
- `WpDateTimeText`：`epoch_secs`（`0`）、`now_secs`（`Option<i64>`）、`format`（`WpDateTimeFormat`：`"relative"` | `"hourly"` | `"daily"` | `"listView"` | `"thread"` | `"fullView"`）、`accent`（`false`）。

## 交互说明

### 移动端触控
- `FilterChip` 提供足够的触控高度与反色按压反馈；启用 `dismissible` 时关闭按钮具有独立热区。
- `IconCatalog` 支持触控滚动浏览 `WindowsIcons` 并点选触发 `Select`。
- `Markdown` 链接通过 `LinkPress` 响应轻触打开。

### 桌面端键盘与鼠标
- `FilterChip` 支持 `Enter` / `Space` 切换并显示聚焦轮廓。
- `IconCatalog` 可直接在搜索框输入关键词，实时筛选全部 1,263 枚图标。
- `Marquee` 在启用 `pause_on_hover` 时支持悬停暂停，并自动遵守 `reduce_motion()`。
- `Markdown` 默认开启文本选择（`selectable = true`）。
