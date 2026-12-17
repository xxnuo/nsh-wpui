import { signal, View } from "nsh";
import {
  AppBarButton,
  AppBarMenuItem,
  ApplicationBar,
  Badge,
  Body,
  Breadcrumb,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
  Button,
  Caption,
  ListItem,
  MasterDetails,
  Menubar,
  MenubarCheckboxItem,
  MenubarContent,
  MenubarItem,
  MenubarMenu,
  MenubarSeparator,
  NavigationMenu,
  NavigationMenuContent,
  NavigationMenuItem,
  NavigationMenuLink,
  NavigationMenuList,
  type NetworkType,
  Page,
  PageHeader,
  Pagination,
  PaginationContent,
  PaginationEllipsis,
  PaginationItem,
  PaginationLink,
  PaginationNext,
  PaginationPrevious,
  Pivot,
  PivotItem,
  Sidebar,
  SidebarFooter,
  SidebarHeader,
  SidebarItem,
  SidebarSection,
  SidebarTrigger,
  StatusBar,
  Stepper,
  StepperItem,
  SystemNavBar,
  Tab,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
  Title,
  TitleBar,
  WindowsLogo,
  toast,
} from "nsh-wpui";
import { Demos, Row, Section, Status } from "./Section";

const NETWORK_TYPES: NetworkType[] = ["lte", "h+", "hspa", "3g", "edge", "none"];

export function NavigationShellsPage(props: {
  gridHelper: boolean;
  onToggleGridHelper: () => void;
  oneHanded: boolean;
  onToggleOneHanded: () => void;
}) {
  const tab = signal("overview");
  const segTab = signal("all");
  const sideVal = signal("general");
  const sideOpen = signal(true);
  const selectedContact = signal("Alex Mercer");
  const detailOpen = signal(true);
  const pageNum = signal(2);
  const step = signal(2);
  const pivotTab = signal("inbox");
  const appBarMode = signal<"default" | "mini">("default");
  const wrapLines = signal(true);
  const trayBusy = signal(false);

  // Full StatusBar glyph toggles
  const netIdx = signal(0);
  const airplane = signal(false);
  const roaming = signal(false);
  const bluetooth = signal(true);
  const batterySaver = signal(false);
  const vibrate = signal(true);
  const silent = signal(false);
  const quietHours = signal(false);
  const drivingMode = signal(false);
  const locationActive = signal(true);
  const mediaPlaying = signal(true);

  const networkType = () => NETWORK_TYPES[netIdx() % NETWORK_TYPES.length];

  return (
    <Demos>
      <Section
        title="StatusBar, Page & PageHeader (TitlePanel)"
        description="Full WP8.1 SystemTray glyphs (network type, airplane, roaming, BT, battery saver, vibrate, quiet hours, driving, GPS, music) + MetroGridHelper & One-Handed mode."
      >
        <Row>
          <Button
            label={trayBusy() ? "stop tray progress" : "run tray progress"}
            size="sm"
            onPress={() => trayBusy.update((v) => !v)}
          />
          <Button
            label={`net: ${networkType().toUpperCase()}`}
            size="sm"
            onPress={() => netIdx.update((i) => (i + 1) % NETWORK_TYPES.length)}
          />
          <Button label={`airplane: ${airplane()}`} size="sm" onPress={() => airplane.update((v) => !v)} />
          <Button label={`roaming: ${roaming()}`} size="sm" onPress={() => roaming.update((v) => !v)} />
          <Button label={`bt: ${bluetooth()}`} size="sm" onPress={() => bluetooth.update((v) => !v)} />
          <Button label={`saver: ${batterySaver()}`} size="sm" onPress={() => batterySaver.update((v) => !v)} />
          <Button label={`vibrate: ${vibrate()}`} size="sm" onPress={() => vibrate.update((v) => !v)} />
          <Button label={`silent: ${silent()}`} size="sm" onPress={() => silent.update((v) => !v)} />
          <Button label={`quiet: ${quietHours()}`} size="sm" onPress={() => quietHours.update((v) => !v)} />
          <Button label={`driving: ${drivingMode()}`} size="sm" onPress={() => drivingMode.update((v) => !v)} />
          <Button label={`gps: ${locationActive()}`} size="sm" onPress={() => locationActive.update((v) => !v)} />
          <Button label={`media: ${mediaPlaying()}`} size="sm" onPress={() => mediaPlaying.update((v) => !v)} />
        </Row>
        <Row>
          <Button
            label={props.gridHelper ? "MetroGridHelper: ON" : "MetroGridHelper: OFF"}
            variant={props.gridHelper ? "primary" : "default"}
            size="sm"
            onPress={props.onToggleGridHelper}
          />
          <Button
            label={props.oneHanded ? "One-Handed: ON" : "One-Handed: OFF"}
            variant={props.oneHanded ? "primary" : "default"}
            size="sm"
            onPress={props.onToggleOneHanded}
          />
          <WindowsLogo size={20} />
        </Row>
        <View class="border border-border bg-background">
          <StatusBar
            networkType={networkType()}
            signal={4}
            wifi
            airplane={airplane()}
            roaming={roaming()}
            bluetooth={bluetooth()}
            batterySaver={batterySaver()}
            vibrate={vibrate()}
            silent={silent()}
            quietHours={quietHours()}
            drivingMode={drivingMode()}
            locationActive={locationActive()}
            mediaPlaying={mediaPlaying()}
            battery={92}
            charging
            indeterminateProgress={trayBusy()}
            progressText={trayBusy() ? "Syncing..." : null}
            onTap={() => toast("StatusBar tapped -> opens ActionCenter in WpShell")}
          />
          <Page>
            <PageHeader appTitle="WINDOWS PHONE" title="settings" padded={false} />
            <View class="pb-4">
              <Body text="24pt horizontal page margins with flush-left Metro alignment." />
            </View>
          </Page>
        </View>
      </Section>

      <Section
        title="Pivot & ApplicationBar + SystemNavBar"
        description="46pt Light Pivot headers, 64pt/29pt PhoneChromeBrush ApplicationBar with circular 40pt buttons, and SystemNavBar Back/Start/Search keys."
      >
        <Row>
          <Button
            label={`AppBar: ${appBarMode()}`}
            onPress={() => appBarMode.set(appBarMode() === "default" ? "mini" : "default")}
          />
        </Row>
        <View class="w-full border border-border bg-background">
          <Pivot title="OUTLOOK MAIL" active={pivotTab()} onChange={({ active }) => pivotTab.set(active)}>
            <PivotItem header="all" value="inbox">
              <Body text="All mail messages appear here with directional slide transition." />
            </PivotItem>
            <PivotItem header="unread" value="unread">
              <Body text="3 unread messages from Design & Platform." />
            </PivotItem>
            <PivotItem header="flagged" value="flagged">
              <Body text="No flagged items." />
            </PivotItem>
          </Pivot>
          <ApplicationBar mode={appBarMode()}>
            <AppBarButton icon="add" label="new" onPress={() => toast("Compose")} />
            <AppBarButton icon="refresh" label="sync" onPress={() => toast("Syncing")} />
            <AppBarButton icon="search" label="search" onPress={() => toast("Search")} />
            <AppBarMenuItem label="mark all as read" onPress={() => toast("Marked read")} />
            <AppBarMenuItem label="folder settings" onPress={() => toast("Folder settings")} />
          </ApplicationBar>
          <SystemNavBar
            onBack={() => toast("Hardware Back")}
            onStart={() => toast("Hardware Start")}
            onSearch={() => toast("Hardware Search")}
            onTaskSwitcher={() => toast("Back long-press -> TaskSwitcher")}
          />
        </View>
      </Section>

      <Section
        title="Tabs (Underline & Segmented)"
        description="Sharp 0px Metro Tabs with TabsList/TabsTrigger/TabsContent and Tab shorthand."
      >
        <Tabs value={tab()} onChange={({ value }) => tab.set(value)}>
          <TabsList>
            <TabsTrigger value="overview" label="overview" />
            <TabsTrigger value="specs" label="specs" />
            <TabsTrigger value="tokens" label="tokens" />
          </TabsList>
          <TabsContent value="overview">
            <Body text="Underline TabsContent panel." />
          </TabsContent>
          <TabsContent value="specs">
            <Body text="2px accent active indicator." />
          </TabsContent>
          <TabsContent value="tokens">
            <Body text="True OLED #000000 / #FFFFFF." />
          </TabsContent>
        </Tabs>

        <Tabs variant="segmented" size="sm" value={segTab()} onChange={({ value }) => segTab.set(value)}>
          <Tab value="all" label="all" />
          <Tab value="apps" label="apps" />
          <Tab value="games" label="games" />
        </Tabs>
      </Section>

      <Section
        title="Sidebar (SplitView), TitleBar & MasterDetails"
        description="Desktop TitleBar, collapsible WP8.1/UWP SplitView Sidebar, and responsive MasterDetails."
      >
        <View class="w-full border border-border bg-background">
          <TitleBar title="Windows Phone Workspace" icon="grid">
            <Badge label="v0.1" variant="accent" />
          </TitleBar>
          <View class="h-[220px] flex-row">
            <Sidebar
              open={sideOpen()}
              value={sideVal()}
              onChange={({ value }) => sideVal.set(value)}
              onOpenChange={({ open }) => sideOpen.set(open)}
              header={
                <Row>
                  <SidebarTrigger />
                  <Caption text="SPLITVIEW" />
                </Row>
              }
              footer={<Caption text="v8.1" />}
            >
              <SidebarSection title="system">
                <SidebarItem value="general" label="General" icon="settings" />
                <SidebarItem value="network" label="Network" icon="wifi" />
              </SidebarSection>
            </Sidebar>
            <View class="flex-1 p-4">
              <Title text={sideVal()} />
              <Body text="SplitView Sidebar pane." />
            </View>
          </View>
        </View>

        <View class="h-[200px] w-full border border-border bg-background">
          <MasterDetails
            detailOpen={detailOpen()}
            onDetailOpenChange={({ open }) => detailOpen.set(open)}
            detailTitle={selectedContact()}
            master={
              <View class="gap-1 p-2">
                {["Alex Mercer", "Mina Sato", "Liam Chen"].map((name) => (
                  <ListItem
                    title={name}
                    subtitle="Active now"
                    selected={selectedContact() === name}
                    onPress={() => {
                      selectedContact.set(name);
                      detailOpen.set(true);
                    }}
                  />
                ))}
              </View>
            }
            detail={
              <View class="p-4 gap-2">
                <Title text={selectedContact()} />
                <Body text="Responsive MasterDetails pane (<720px stacked, >=720px split)." />
              </View>
            }
          />
        </View>
      </Section>

      <Section
        title="Breadcrumb, Pagination, Stepper, Menubar & NavigationMenu"
        description="Metro navigation bars, step wizard, paginator, and top menu bars."
      >
        <Breadcrumb>
          <BreadcrumbList>
            <BreadcrumbItem>
              <BreadcrumbLink label="Start" onPress={() => toast("Start")} />
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbEllipsis />
            </BreadcrumbItem>
            <BreadcrumbSeparator />
            <BreadcrumbItem>
              <BreadcrumbPage label="Theme & Accent" />
            </BreadcrumbItem>
          </BreadcrumbList>
        </Breadcrumb>

        <Pagination page={pageNum()} totalPages={7} onChange={({ page }) => pageNum.set(page)}>
          <PaginationContent>
            <PaginationItem>
              <PaginationPrevious />
            </PaginationItem>
            <PaginationItem>
              <PaginationLink page={1} />
            </PaginationItem>
            <PaginationItem>
              <PaginationLink page={2} active={pageNum() === 2} />
            </PaginationItem>
            <PaginationItem>
              <PaginationEllipsis />
            </PaginationItem>
            <PaginationItem>
              <PaginationLink page={7} />
            </PaginationItem>
            <PaginationItem>
              <PaginationNext />
            </PaginationItem>
          </PaginationContent>
        </Pagination>

        <Stepper step={step()} selectable onChange={({ step: s }) => step.set(s)}>
          <StepperItem step={1} description="Sign in">
            <Body text="Microsoft Account" />
          </StepperItem>
          <StepperItem step={2} description="Accent & Theme">
            <Body text="Personalize Start" />
          </StepperItem>
          <StepperItem step={3} description="Restore Backup">
            <Body text="OneDrive Sync" />
          </StepperItem>
        </Stepper>

        <Row>
          <Menubar>
            <MenubarMenu label="File">
              <MenubarContent>
                <MenubarItem label="New Tile" icon="add" onSelect={() => toast("New Tile")} />
                <MenubarCheckboxItem
                  label="Word Wrap"
                  checked={wrapLines()}
                  onCheckedChange={({ checked }) => wrapLines.set(checked)}
                />
                <MenubarSeparator />
                <MenubarItem label="Exit" variant="destructive" onSelect={() => toast("Exit")} />
              </MenubarContent>
            </MenubarMenu>
          </Menubar>

          <NavigationMenu>
            <NavigationMenuList>
              <NavigationMenuItem label="Controls">
                <NavigationMenuContent>
                  <NavigationMenuLink active onSelect={() => toast("Shells selected")}>
                    <Body text="WpShell & NavigationFrame" />
                  </NavigationMenuLink>
                </NavigationMenuContent>
              </NavigationMenuItem>
            </NavigationMenuList>
          </NavigationMenu>
        </Row>
        <Status text={`Page ${pageNum()} · Step ${step()} · WordWrap=${wrapLines()}`} />
      </Section>
    </Demos>
  );
}
