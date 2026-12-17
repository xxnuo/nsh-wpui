import { signal, View } from "nsh";
import {
  AspectRatio,
  Avatar,
  AvatarBadge,
  AvatarGroup,
  AvatarGroupCount,
  Badge,
  Body,
  Button,
  ButtonGroup,
  ButtonGroupSeparator,
  ButtonGroupText,
  Caption,
  Card,
  CardAction,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
  Code,
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  FilterChip,
  Heading,
  Icon,
  IconButton,
  type IconName,
  ImageCard,
  Input,
  Kbd,
  KbdGroup,
  Link,
  Markdown,
  Marquee,
  Panel,
  Separator,
  Shortcut,
  Subheader,
  Subtitle,
  Surface,
  Title,
  Toggle,
  ToggleGroup,
  ToggleGroupItem,
  WindowsLogo,
  WpIcons,
  toast,
} from "nsh-wpui";
import { Demos, Row, Section, Status } from "./Section";

const WINDOWS_ICONS: IconName[] = [
  "home", "arrow-left", "arrow-right", "arrow-up", "arrow-down",
  "chevron-left", "chevron-right", "add", "minus", "close",
  "check", "edit", "delete", "save", "refresh",
  "search", "share", "pin", "unpin", "filter",
  "sort", "settings", "clock", "calendar", "mail",
  "message", "phone", "people", "user", "lock",
  "unlock", "eye", "eye-off", "warning", "alert",
  "star", "heart", "folder", "file", "cloud",
  "wifi", "signal", "battery", "battery-charging", "camera",
  "image", "music", "video", "play", "pause",
  "stop", "moon", "sun", "grid", "list",
  "list-check", "more", "menu", "globe", "download",
];

export function ActionsDisplayPage() {
  const presses = signal(0);
  const bold = signal(false);
  const formats = signal<string[]>(["bold"]);
  const layout = signal("tile");
  const chipFilters = signal<string[]>(["unread", "pinned"]);
  const iconQuery = signal("");

  const totalIcons = WpIcons.count();
  const visibleIcons = () => {
    const q = iconQuery().trim();
    if (!q) return WINDOWS_ICONS;
    return WpIcons.search(q).slice(0, 60) as IconName[];
  };

  const toggleChip = (id: string) => {
    chipFilters.update((prev) => (prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]));
  };

  return (
    <Demos>
      <Section
        title="Buttons & IconButton"
        description="Sharp 0px 2px-bordered Metro buttons with reverse-video press & Tilt, plus 40pt circular IconButtons."
      >
        <Row>
          <Button label="default" onPress={() => presses.update((n) => n + 1)} />
          <Button label="primary" variant="primary" onPress={() => presses.update((n) => n + 1)} />
          <Button label="secondary" variant="secondary" onPress={() => presses.update((n) => n + 1)} />
          <Button label="ghost" variant="ghost" onPress={() => presses.update((n) => n + 1)} />
          <Button label="danger" variant="danger" onPress={() => presses.update((n) => n + 1)} />
          <Button label="disabled" disabled />
        </Row>
        <Row>
          <Button label="small" size="sm" />
          <Button label="medium" size="md" icon="save" />
          <Button label="large" size="lg" variant="primary" />
          <Button label="saving" loading />
        </Row>
        <Row>
          <IconButton icon="add" label="Add" onPress={() => presses.update((n) => n + 1)} />
          <IconButton icon="check" label="Accept" variant="primary" />
          <IconButton icon="edit" label="Edit" variant="square" />
          <IconButton icon="settings" label="Settings" variant="ghost" />
        </Row>
        <Status text={`Button activations: ${presses()}`} />
      </Section>

      <Section
        title="ButtonGroup, Toggle, ToggleGroup & Link"
        description="Joined button strip, sharp toggle buttons, single/multi toggle groups, and HyperlinkButton."
      >
        <Row>
          <ButtonGroup>
            <Button label="tile" selected={layout() === "tile"} onPress={() => layout.set("tile")} />
            <ButtonGroupSeparator />
            <Button label="list" selected={layout() === "list"} onPress={() => layout.set("list")} />
            <ButtonGroupSeparator />
            <ButtonGroupText text={layout()} />
          </ButtonGroup>
          <Toggle label="star" icon="star" pressed={bold()} onChange={({ pressed }) => bold.set(pressed)} />
        </Row>
        <Row>
          <ToggleGroup value={formats()} onChange={({ value }) => formats.set(value)}>
            <ToggleGroupItem value="bold" label="B" />
            <ToggleGroupItem value="italic" label="I" />
            <ToggleGroupItem value="underline" label="U" />
          </ToggleGroup>
          <Link
            label="windows phone design guidelines"
            href="https://learn.microsoft.com"
            openWith="app"
            onPress={() => toast("HyperlinkButton pressed")}
          />
        </Row>
        <Status text={`Layout: ${layout()} · Marks: ${formats().join(", ") || "none"}`} />
      </Section>

      <Section
        title="Windows Phone Type Ramp & Markdown"
        description="46pt Header, 34pt Subheader, 24pt Title, 20pt Subtitle, 15pt Body, 12pt Caption, Code, and Markdown."
      >
        <Heading text="heading 46pt" />
        <Subheader text="subheader 34pt" />
        <Title text="title 24pt light" />
        <Subtitle text="subtitle 20pt regular" />
        <Body text="body 15pt regular — flush-left ragged-right Windows Phone copy." />
        <Caption text="CAPTION 12PT SUBTLE METADATA" />
        <Row>
          <Code text="WpTheme.setAccent('cyan')" />
          <KbdGroup>
            <Kbd key="Win" />
            <Kbd key="Space" />
          </KbdGroup>
          <Shortcut keys="Ctrl+K" />
        </Row>
        <Markdown source="**Metro Typography** favors *clean* spacing and `0px` geometry." />
      </Section>

      <Section
        title="Badge, FilterChip & Avatar"
        description="Sharp 0px Metro status pills, interactive FilterChips, and square People Hub contact avatars."
      >
        <Row>
          <Badge label="default" />
          <Badge label="accent" variant="accent" />
          <Badge label="success" variant="success" />
          <Badge label="warning" variant="warning" />
          <Badge label="danger" variant="danger" />
        </Row>
        <Row>
          {(["unread", "pinned", "flagged"] as const).map((id) => (
            <FilterChip
              label={id}
              selected={chipFilters().includes(id)}
              onPress={() => toggleChip(id)}
            />
          ))}
        </Row>
        <Row>
          <Avatar name="Alex Mercer" size="lg">
            <AvatarBadge status="online" />
          </Avatar>
          <Avatar name="Mina Sato" size="default">
            <AvatarBadge status="busy" />
          </Avatar>
          <AvatarGroup>
            <Avatar name="Alex" size="sm" />
            <Avatar name="Mina" size="sm" />
            <Avatar name="Liam" size="sm" />
            <AvatarGroupCount count="+4" />
          </AvatarGroup>
        </Row>
      </Section>

      <Section
        title="Card, Panel, Surface, ImageCard, AspectRatio, Marquee, Separator & Empty"
        description="Flat borderless 0px surfaces with 3px accent stripes, media cards, tickers, and empty states."
      >
        <View class="w-full flex-row flex-wrap gap-3">
          <Card class="flex-1 min-w-[220px]" accentBar>
            <CardHeader>
              <CardTitle title="people hub" />
              <CardDescription description="Connected accounts" />
              <CardAction>
                <Badge label="live" variant="accent" />
              </CardAction>
            </CardHeader>
            <CardContent>
              <Body text="Zero drop-shadows; 3px accent stripe anchors the card." />
            </CardContent>
            <CardFooter>
              <Button label="sync" size="sm" variant="primary" onPress={() => toast("Synced")} />
            </CardFooter>
          </Card>

          <Panel variant="outline" title="metro panel" accentBar class="flex-1 min-w-[220px]">
            <Surface level="inset" class="p-3">
              <Body text="Nested Surface inset inside Panel." />
            </Surface>
          </Panel>

          <ImageCard
            class="flex-1 min-w-[220px]"
            caption="Seattle Skyline"
            subtitle="Camera Roll · 16:9"
            accentBar
          />
        </View>
        <AspectRatio ratio={16 / 9} class="max-w-[260px] border border-border bg-inset items-center justify-center">
          <Caption text="16:9 AspectRatio container" />
        </AspectRatio>
        <Marquee items={["WINDOWS PHONE 8.1", "TRUE OLED BLACK", "SEAMLESS LIVE TILES", "NSH-WPUI"]} />
        <Separator />
        <Empty>
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Icon name="mail" size={28} />
            </EmptyMedia>
            <EmptyTitle title="no messages here" />
            <EmptyDescription description="pull down or tap compose to start a thread." />
          </EmptyHeader>
          <EmptyContent>
            <Button label="compose" size="sm" variant="primary" />
          </EmptyContent>
        </Empty>
      </Section>

      <Section
        title={`WindowsLogo & WindowsIcons Catalog (${totalIcons} total)`}
        description="Perspective-tilted 4-pane WindowsLogo and all 1,260+ official WindowsPhone 76x76 SVG icons via WpIcons."
      >
        <Row>
          <View class="items-center gap-1 border border-border bg-background p-3">
            <WindowsLogo size={20} />
            <Caption text="20px" />
          </View>
          <View class="items-center gap-1 border border-border bg-background p-3">
            <WindowsLogo size={32} />
            <Caption text="32px" />
          </View>
          <View class="items-center gap-1 border border-border bg-background p-3">
            <WindowsLogo size={48} />
            <Caption text="48px" />
          </View>
          <View class="flex-1 min-w-[220px]">
            <Input
              placeholder="Search WindowsIcons (e.g. battery, camera, mail)..."
              value={iconQuery()}
              onChange={({ value }) => iconQuery.set(value)}
            />
          </View>
        </Row>
        <Status
          text={
            iconQuery().trim()
              ? `WpIcons.search("${iconQuery().trim()}") -> ${WpIcons.search(iconQuery().trim()).length} matches (showing ${visibleIcons().length})`
              : `WpIcons.count() = ${totalIcons} · showing ${visibleIcons().length} featured`
          }
        />
        <View class="flex-row flex-wrap gap-2">
          {visibleIcons().map((name) => (
            <View class="w-[88px] items-center gap-1 border border-border bg-background p-2">
              <Icon name={name} size={22} />
              <Caption text={name} />
            </View>
          ))}
        </View>
      </Section>
    </Demos>
  );
}
