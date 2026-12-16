import { signal, Text, View } from "nsh";
import {
  Accordion,
  AccordionItem,
  AccordionPanel,
  AccordionTrigger,
  AreaChart,
  Attachment,
  AttachmentAction,
  AttachmentActions,
  AttachmentContent,
  AttachmentDescription,
  AttachmentGroup,
  AttachmentMedia,
  AttachmentTitle,
  Badge,
  BarChart,
  Body,
  Bubble,
  BubbleContent,
  BubbleGroup,
  BubbleReactions,
  Button,
  Caption,
  Carousel,
  CarouselContent,
  CarouselItem,
  CarouselNext,
  CarouselPrevious,
  ChartContainer,
  ChartLegendContent,
  ChartTooltipContent,
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
  DataTable,
  DescriptionDetails,
  DescriptionItem,
  DescriptionList,
  DescriptionTerm,
  DirectionProvider,
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemFooter,
  ItemGroup,
  ItemHeader,
  ItemMedia,
  ItemSeparator,
  ItemTitle,
  JumpList,
  JumpListGroup,
  LineChart,
  ListItem,
  ListView,
  type ListViewItem,
  Marker,
  MarkerContent,
  MarkerIcon,
  Message,
  MessageAvatar,
  MessageContent,
  MessageFooter,
  MessageGroup,
  MessageHeader,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
  MessageScrollerProvider,
  MessageScrollerViewport,
  PieChart,
  ResizablePanel,
  ResizablePanelGroup,
  ScrollArea,
  Scrollbar,
  Table,
  TableBody,
  TableCaption,
  TableCell,
  TableFooter,
  TableHead,
  TableHeader,
  TableRow,
  Tree,
  type TreeItem,
  toast,
} from "nsh-wpui";
import { Demos, Row, Section, Status } from "./Section";

const MONTHS = [
  { label: "Jan", value: 186 },
  { label: "Feb", value: 305 },
  { label: "Mar", value: 237 },
  { label: "Apr", value: 148 },
  { label: "May", value: 264 },
  { label: "Jun", value: 312 },
];

const MOBILE_SERIES = [{ name: "Mobile", values: [92, 210, 145, 198, 174, 240] }];

const CHART_ROWS = MONTHS.map((m, idx) => ({
  desktop: m.value,
  mobile: MOBILE_SERIES[0].values[idx],
}));

const PIE_DATA = [
  { label: "WP8.1", value: 42 },
  { label: "Desktop", value: 31 },
  { label: "Tablet", value: 17 },
  { label: "Other", value: 10 },
];

const TREE_ITEMS: TreeItem[] = [
  {
    id: "root",
    label: "WindowsPhone",
    icon: "folder",
    children: [
      { id: "shell", label: "WpShell.rs", icon: "file" },
      { id: "tiles", label: "LiveTiles.rs", icon: "grid" },
    ],
  },
  {
    id: "themes",
    label: "Themes",
    icon: "settings",
    children: [{ id: "wpui", label: "wpui.json", icon: "file" }],
  },
];

const TABLE_COLS = [
  { key: "app", title: "App", sortable: true },
  { key: "size", title: "Size (MB)", numeric: true, sortable: true },
  { key: "status", title: "Status" },
];

const TABLE_ROWS = [
  { id: "1", app: "Outlook Mail", size: 42, status: "Pinned" },
  { id: "2", app: "People Hub", size: 28, status: "Pinned" },
  { id: "3", app: "Here Maps", size: 184, status: "Installed" },
  { id: "4", app: "Music + Video", size: 64, status: "Pinned" },
];

const INITIAL_LIST_VIEW: ListViewItem[] = [
  { id: "lv-1", title: "Pinned Start Tile", subtitle: "Primary hub shortcut", meta: "1st", icon: "pin" },
  { id: "lv-2", title: "Weather Forecast", subtitle: "Seattle · 22C Clear", meta: "2nd", icon: "sun" },
  { id: "lv-3", title: "Zune Music Queue", subtitle: "Lumia Horizon", meta: "3rd", icon: "music" },
  { id: "lv-4", title: "Calendar Agenda", subtitle: "Design Sync 11:00", meta: "4th", icon: "calendar" },
];

export function DataMessagingPage() {
  const selectedRow = signal<string | null>("1");
  const expandedTree = signal<string[]>(["root"]);
  const selectedTree = signal<string | null>("shell");
  const accVal = signal<string[]>(["item-1"]);
  const collOpen = signal(false);
  const lvItems = signal<ListViewItem[]>(INITIAL_LIST_VIEW);
  const lvReorder = signal(true);
  const lvSelected = signal<string[]>(["lv-1"]);
  const lastReorder = signal("none");

  return (
    <Demos>
      <Section
        title="LongListSelector / JumpList, ListItem, Item* & DescriptionList"
        description="Accent-bordered square A-Z JumpList headers (tap any letter square to open the 4-col grid overlay) and Metro list items."
      >
        <View class="h-[260px] w-full overflow-hidden border border-border">
          <JumpList onJump={({ key }) => toast(`Jumped to '${key}'`)}>
            <JumpListGroup letter="a" title="A">
              <ListItem title="Alarms & Clock" subtitle="07:00 weekdays" onPress={() => toast("Alarms")} />
              <ListItem title="Alex Mercer" subtitle="Mobile · Seattle" />
            </JumpListGroup>
            <JumpListGroup letter="m" title="M">
              <ListItem title="Messaging" subtitle="2 unread threads" />
              <ListItem title="Mina Sato" subtitle="Available" />
            </JumpListGroup>
          </JumpList>
        </View>

        <ItemGroup>
          <Item>
            <ItemMedia>
              <Badge label="WP" variant="accent" />
            </ItemMedia>
            <ItemContent>
              <ItemHeader>
                <Caption text="SYSTEM" />
              </ItemHeader>
              <ItemTitle title="Backup & Sync" />
              <ItemDescription description="App list + settings synced 4m ago." />
              <ItemFooter>
                <Caption text="OneDrive" />
              </ItemFooter>
            </ItemContent>
            <ItemActions>
              <Button label="sync" size="sm" />
            </ItemActions>
          </Item>
          <ItemSeparator />
          <Item>
            <ItemContent>
              <ItemTitle title="Cellular + SIM" />
              <ItemDescription description="LTE active · 4 bars" />
            </ItemContent>
          </Item>
        </ItemGroup>

        <DescriptionList>
          <DescriptionItem>
            <DescriptionTerm>
              <Text>OS Build</Text>
            </DescriptionTerm>
            <DescriptionDetails>
              <Text>Windows Phone 8.1 Update 2 (8.10.15148)</Text>
            </DescriptionDetails>
          </DescriptionItem>
          <DescriptionItem>
            <DescriptionTerm>
              <Text>Theme</Text>
            </DescriptionTerm>
            <DescriptionDetails>
              <Text>True OLED Dark + Official WP8 Accents</Text>
            </DescriptionDetails>
          </DescriptionItem>
        </DescriptionList>
      </Section>

      <Section
        title="Table, DataTable & Tree"
        description="Borderless Metro tables with tabular numbers, sorting, row selection, and hierarchical Tree."
      >
        <Table>
          <TableCaption text="Pinned Start Tiles" />
          <TableHeader>
            <TableRow>
              <TableHead title="Tile" />
              <TableHead title="Footprint" />
              <TableHead title="Count" numeric />
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow>
              <TableCell text="People" />
              <TableCell text="Wide 4x2" />
              <TableCell text="14" numeric />
            </TableRow>
            <TableRow>
              <TableCell text="Mail" />
              <TableCell text="Medium 2x2" />
              <TableCell text="3" numeric />
            </TableRow>
          </TableBody>
          <TableFooter>
            <TableRow>
              <TableCell text="Total" />
              <TableCell text="2 tiles" />
              <TableCell text="17" numeric />
            </TableRow>
          </TableFooter>
        </Table>

        <DataTable
          columns={TABLE_COLS}
          rows={TABLE_ROWS}
          selected={selectedRow()}
          onSelectedChange={({ selected }) => selectedRow.set(selected)}
        />

        <Tree
          items={TREE_ITEMS}
          expanded={expandedTree()}
          selected={selectedTree()}
          onExpandedChange={({ expanded }) => expandedTree.set(expanded)}
          onSelectedChange={({ selected }) => selectedTree.set(selected)}
        />
        <Status text={`DataTable selected=${selectedRow() ?? "none"} · Tree=${selectedTree() ?? "none"}`} />
      </Section>

      <Section
        title="Accordion, Collapsible, Carousel (FlipView), Resizable & ScrollArea"
        description="2px-bordered Metro expanders, FlipView slide carousel, split resizer, and slim scrollbar."
      >
        <Accordion value={accVal()} onChange={({ value }) => accVal.set(value)}>
          <AccordionItem value="item-1">
            <AccordionTrigger>
              <Body text="Why 0px radius?" />
            </AccordionTrigger>
            <AccordionPanel>
              <Body text="Authentic Metro design draws attention to typography and content rather than chrome." />
            </AccordionPanel>
          </AccordionItem>
          <AccordionItem value="item-2">
            <AccordionTrigger>
              <Body text="What is Reverse-Video press?" />
            </AccordionTrigger>
            <AccordionPanel>
              <Body text="Pressing a Metro button swaps foreground and contrast/accent fills with Tilt sink." />
            </AccordionPanel>
          </AccordionItem>
        </Accordion>

        <Collapsible open={collOpen()} onOpenChange={({ open }) => collOpen.set(open)}>
          <CollapsibleTrigger label="Toggle diagnostic details" />
          <CollapsibleContent>
            <Body text="Motion easing: logarithmic ease-out (0.1, 0.9, 0.2, 1.0)." />
          </CollapsibleContent>
        </Collapsible>

        <Carousel class="max-w-[420px]">
          <CarouselContent>
            <CarouselItem>
              <View class="h-[100px] items-center justify-center bg-wp-accent text-on-accent p-4">
                <Body text="FlipView Slide 1 — Start Hub" />
              </View>
            </CarouselItem>
            <CarouselItem>
              <View class="h-[100px] items-center justify-center bg-surface border border-border p-4">
                <Body text="FlipView Slide 2 — Live Tiles" />
              </View>
            </CarouselItem>
          </CarouselContent>
          <Row>
            <CarouselPrevious />
            <CarouselNext />
          </Row>
        </Carousel>

        <View class="h-[120px] border border-border">
          <ResizablePanelGroup layout="horizontal">
            <ResizablePanel size={40} minSize={20}>
              <View class="p-3">
                <Body text="Left ResizablePanel" />
              </View>
            </ResizablePanel>
            <ResizablePanel size={60} minSize={20}>
              <ScrollArea class="h-full p-3">
                <Body text="Right ResizablePanel with ScrollArea + Scrollbar." />
                <Scrollbar />
              </ScrollArea>
            </ResizablePanel>
          </ResizablePanelGroup>
        </View>
      </Section>

      <Section
        title="WP8 Messaging & Chat (Message*, Bubble*, Attachment*, Marker*, DirectionProvider)"
        description="Sharp corner-tailed accent/chrome WP8 speech bubbles, timeline markers, attachments, and MessageScroller."
      >
        <DirectionProvider direction="ltr">
          <MessageScrollerProvider>
            <MessageScroller class="h-[280px] border border-border bg-background p-3">
              <MessageScrollerViewport>
                <MessageScrollerContent>
                  <MessageScrollerItem>
                    <Marker variant="separator">
                      <MarkerIcon icon="clock" />
                      <MarkerContent>
                        <Caption text="TODAY · 10:15" />
                      </MarkerContent>
                    </Marker>
                  </MessageScrollerItem>

                  <MessageScrollerItem>
                    <MessageGroup>
                      <Message align="start">
                        <MessageAvatar>
                          <Badge label="MS" variant="accent" />
                        </MessageAvatar>
                        <MessageContent>
                          <MessageHeader text="Mina Sato" />
                          <BubbleGroup>
                            <Bubble align="start" variant="secondary">
                              <BubbleContent text="Are we shipping the WP8.1 shell demo today?" />
                              <BubbleReactions>
                                <Badge label="+1" variant="accent" />
                              </BubbleReactions>
                            </Bubble>
                          </BubbleGroup>
                          <MessageFooter text="10:16" />
                        </MessageContent>
                      </Message>
                    </MessageGroup>
                  </MessageScrollerItem>

                  <MessageScrollerItem>
                    <Message align="end">
                      <MessageContent>
                        <Bubble align="end" variant="default">
                          <BubbleContent text="Yes! WpShell, ActionCenter, and StartScreen are live." />
                        </Bubble>
                        <AttachmentGroup>
                          <Attachment orientation="horizontal">
                            <AttachmentMedia variant="icon" icon="file" />
                            <AttachmentContent>
                              <AttachmentTitle text="wpui-spec.md" />
                              <AttachmentDescription text="48 KB · Ready" />
                            </AttachmentContent>
                            <AttachmentActions>
                              <AttachmentAction icon="download" accessibilityLabel="Download" onPress={() => toast("Downloaded")} />
                            </AttachmentActions>
                          </Attachment>
                        </AttachmentGroup>
                        <MessageFooter text="Delivered · 10:18" />
                      </MessageContent>
                    </Message>
                  </MessageScrollerItem>
                </MessageScrollerContent>
              </MessageScrollerViewport>
              <MessageScrollerButton direction="end" />
            </MessageScroller>
          </MessageScrollerProvider>
        </DirectionProvider>
      </Section>

      <Section
        title="Charts (LineChart, AreaChart, BarChart, PieChart, ChartContainer)"
        description="Accent + 5-color Metro series charts with interactive keyboard/pointer tooltips and legends."
      >
        <View class="max-w-[560px] gap-4">
          <LineChart data={MONTHS} name="Desktop" series={MOBILE_SERIES} curve="natural" height={150} />
          <AreaChart data={MONTHS} name="Desktop" height={140} />
          <BarChart data={MONTHS} name="Desktop" series={MOBILE_SERIES} stacked height={140} />
          <PieChart data={PIE_DATA} donut={0.55} size={150} />
          <ChartContainer
            config={[
              { key: "desktop", label: "Desktop", color: "chart-1" },
              { key: "mobile", label: "Mobile", color: "chart-2" },
            ]}
            data={CHART_ROWS}
            labels={MONTHS.map((m) => m.label)}
            xAxisLabels={MONTHS.map((m) => m.label)}
            grid={[0, 150, 300]}
            legend
            tooltip
          />
          <View class="gap-2 border border-border bg-background p-3">
            <ChartTooltipContent
              label="June"
              items={[
                { name: "Desktop", value: 312, color: "chart-1" },
                { name: "Mobile", value: 240, color: "chart-2" },
              ]}
            />
            <ChartLegendContent
              items={[
                { key: "desktop", label: "Desktop", color: "chart-1" },
                { key: "mobile", label: "Mobile", color: "chart-2" },
              ]}
            />
          </View>
        </View>
      </Section>

      <Section
        title="ListView (ReorderMode & Selection)"
        description="Official WP8.1 ListView with drag-to-reorder handles, accessible Move Up/Down, and single/multi selection."
      >
        <ListView
          items={lvItems()}
          reorderMode={lvReorder()}
          showReorderToggle
          selectionMode="single"
          selectedIds={lvSelected()}
          onReorderModeChange={({ reorderMode }) => lvReorder.set(reorderMode)}
          onSelectionChange={({ selected }) => lvSelected.set(selected)}
          onReorder={({ from, to, items }) => {
            lvItems.set(items);
            lastReorder.set(`${from}->${to}`);
          }}
        />
        <Status
          text={`ListView order: ${lvItems().map((x) => x.title).join(" | ")} · Last reorder=${lastReorder()}`}
        />
      </Section>
    </Demos>
  );
}
