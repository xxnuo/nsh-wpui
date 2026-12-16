import { signal, View } from "nsh";
import {
  type AppListItem,
  AppList,
  Badge,
  Body,
  Button,
  Caption,
  NavigationFrame,
  Panorama,
  PanoramaSection,
  StartScreen,
  type StartScreenView,
  type StartTileItem,
  type StartTileSize,
  ThemeScope,
  Tile,
  TileGrid,
  Title,
  type WpAccent,
  type WpTransition,
  toast,
} from "nsh-wpui";
import { Demos, Row, Section, Status } from "./Section";

const INITIAL_TILES: StartTileItem[] = [
  { id: "people", title: "People", size: "wide", icon: "people", count: 14, accent: "cobalt" },
  { id: "mail", title: "Outlook Mail", size: "medium", icon: "mail", count: 3, accent: "cyan" },
  { id: "messages", title: "Messaging", size: "medium", icon: "message", count: 2, accent: "emerald" },
  { id: "phone", title: "Phone", size: "small", icon: "phone", count: 1, accent: "green" },
  { id: "music", title: "Music + Video", size: "small", icon: "music", accent: "orange" },
  { id: "calendar", title: "Calendar", size: "medium", icon: "calendar", accent: "violet" },
  { id: "photos", title: "Photos", size: "wide", icon: "image", accent: "magenta" },
  { id: "store", title: "Store", size: "small", icon: "grid", count: 5, accent: "amber" },
  { id: "settings", title: "Settings", size: "small", icon: "settings", accent: "steel" },
];

const INITIAL_APPS: AppListItem[] = [
  { id: "alarms", name: "Alarms", icon: "clock", pinned: false, accent: "teal" },
  { id: "calendar", name: "Calendar", icon: "calendar", pinned: true, accent: "violet" },
  { id: "camera", name: "Camera", icon: "camera", pinned: false, accent: "indigo" },
  { id: "files", name: "Files", icon: "folder", pinned: false, accent: "amber" },
  { id: "mail", name: "Outlook Mail", icon: "mail", pinned: true, accent: "cyan" },
  { id: "maps", name: "Maps", icon: "globe", pinned: false, accent: "cobalt" },
  { id: "messages", name: "Messaging", icon: "message", pinned: true, accent: "emerald" },
  { id: "music", name: "Music + Video", icon: "music", pinned: true, accent: "orange" },
  { id: "people", name: "People", icon: "people", pinned: true, accent: "cobalt" },
  { id: "phone", name: "Phone", icon: "phone", pinned: true, accent: "green" },
  { id: "photos", name: "Photos", icon: "image", pinned: true, accent: "magenta" },
  { id: "settings", name: "Settings", icon: "settings", pinned: true, accent: "steel" },
  { id: "store", name: "Store", icon: "grid", pinned: true, accent: "amber" },
  { id: "weather", name: "Weather", icon: "sun", pinned: false, accent: "cyan" },
];

function nextSize(s: StartTileSize | undefined): StartTileSize {
  if (s === "small") return "medium";
  if (s === "medium") return "wide";
  return "small";
}

export function StartShellPage(props: { onJumpPivot: (tab: string) => void; onOpenActionCenter: () => void; onLock: () => void }) {
  const startView = signal<StartScreenView>("start");
  const tiles = signal<StartTileItem[]>(INITIAL_TILES);
  const apps = signal<AppListItem[]>(INITIAL_APPS);
  const lastLaunch = signal("none");
  const navRoute = signal("hub");
  const navTransition = signal<WpTransition>("turnstile");
  const flipped = signal(false);

  const launch = (id: string) => {
    lastLaunch.set(id);
    if (id === "settings") {
      props.onJumpPivot("inputs");
    } else if (id === "messages") {
      props.onJumpPivot("data");
    } else if (id === "store") {
      props.onJumpPivot("actions");
    } else {
      toast({ title: `Launched ${id}`, description: "Opened from Windows Phone Start", kind: "info" });
    }
  };

  return (
    <Demos>
      <Section
        title="StartScreen & AppList"
        description="WP8 Start Screen Live Tiles (customize to resize 1x1/2x2/4x2 or unpin) and swipe/toggle into the A-Z AppList launcher."
      >
        <Row>
          <Button
            label="start grid"
            variant={startView() === "start" ? "primary" : "default"}
            onPress={() => startView.set("start")}
          />
          <Button
            label="all apps (a-z)"
            variant={startView() === "appList" ? "primary" : "default"}
            onPress={() => startView.set("appList")}
          />
          <Button label="action center" onPress={props.onOpenActionCenter} />
          <Button label="lock screen" onPress={props.onLock} />
        </Row>
        <View class="h-[520px] w-full border-2 border-control-border bg-background">
          <StartScreen
            view={startView()}
            tiles={tiles()}
            apps={apps()}
            onViewChange={({ view }) => startView.set(view)}
            onLaunch={({ id }) => launch(id)}
            onUnpin={({ id }) => {
              tiles.update((list) => list.filter((t) => t.id !== id));
              apps.update((list) => list.map((a) => (a.id === id ? { ...a, pinned: false } : a)));
            }}
            onResize={({ id }) => {
              tiles.update((list) =>
                list.map((t) => (t.id === id ? { ...t, size: nextSize(t.size) } : t)),
              );
            }}
            onPin={({ id }) => {
              const found = apps().find((a) => a.id === id);
              if (!found) return;
              const already = tiles().some((t) => t.id === id);
              if (!already) {
                tiles.update((list) => [
                  ...list,
                  { id: found.id, title: found.name, size: "medium", icon: found.icon ?? "grid", accent: found.accent },
                ]);
              }
              apps.update((list) => list.map((a) => (a.id === id ? { ...a, pinned: true } : a)));
              startView.set("start");
            }}
          />
        </View>
        <Status text={`Last launched app: ${lastLaunch()} (${tiles().length} pinned tiles)`} />
      </Section>

      <Section
        title="Live Tiles (Flip, Peek, Cycle, Iconic)"
        description="1x1 Small, 2x2 Medium, and 4x2 Wide tiles with Tilt press feedback and back-face cycling."
      >
        <Row>
          <Button label={flipped() ? "show front face" : "flip live tile"} onPress={() => flipped.update((v) => !v)} />
        </Row>
        <TileGrid columns={4}>
          <Tile
            title="People"
            size="medium"
            mode="flip"
            icon="people"
            count={14}
            flipped={flipped()}
            backTitle="Recent Update"
            backContent="3 contacts online now"
            accent="cobalt"
            onPress={() => toast("People Hub")}
          />
          <Tile
            title="Weather"
            size="wide"
            mode="peek"
            icon="sun"
            count={22}
            subtitle="Seattle · Clear"
            backTitle="Forecast"
            backContent="High 24C · Low 14C · Wind 8 km/h"
            accent="cyan"
            autoCycle
          />
          <Tile
            title="Gallery"
            size="medium"
            mode="cycle"
            icon="image"
            subtitle="Camera Roll"
            backTitle="128 photos"
            backContent="Synced to OneDrive"
            accent="magenta"
            autoCycle
          />
          <Tile title="Store" size="small" mode="iconic" icon="grid" count={5} accent="emerald" />
          <Tile title="Alarms" size="small" mode="static" icon="clock" accent="orange" />
        </TileGrid>
      </Section>

      <Section
        title="NavigationFrame Backstack & Transitions"
        description="Push/pop route transitions with Turnstile, Continuum, Swivel, and Slide choreography."
      >
        <Row>
          {(["turnstile", "continuum", "swivel", "slide"] as WpTransition[]).map((tr) => (
            <Button
              label={tr}
              variant={navTransition() === tr ? "primary" : "default"}
              onPress={() => navTransition.set(tr)}
            />
          ))}
        </Row>
        <View class="h-[180px] border-2 border-border bg-background p-4">
          <NavigationFrame
            route={navRoute()}
            transition={navTransition()}
            onNavigate={({ route }) => navRoute.set(route)}
          >
            <View class="flex-1 justify-between">
              <View class="gap-1">
                <Caption text={`ROUTE: ${navRoute().toUpperCase()} (${navTransition()})`} />
                <Title text={navRoute() === "hub" ? "start hub" : navRoute() === "details" ? "item details" : "deep settings"} />
                <Body text="Hardware Back key or button below pops the route stack with authentic WP motion." />
              </View>
              <Row>
                <Button
                  label="push details"
                  variant="primary"
                  onPress={() => navRoute.set(navRoute() === "hub" ? "details" : "settings")}
                />
                <Button
                  label="pop back"
                  disabled={navRoute() === "hub"}
                  onPress={() => navRoute.set(navRoute() === "settings" ? "details" : "hub")}
                />
              </Row>
            </View>
          </NavigationFrame>
        </View>
      </Section>

      <Section
        title="Panorama Hub"
        description="Oversized 72pt Light title with horizontally peeking 88-90% sections."
      >
        <View class="h-[260px] w-full border border-border">
          <Panorama title="people">
            <PanoramaSection header="recent">
              <View class="gap-2">
                <Body text="Alex Mercer — Just arrived in Seattle" />
                <Body text="Mina Sato — Pinned new album" />
                <Body text="Liam Chen — Shared route note" />
              </View>
            </PanoramaSection>
            <PanoramaSection header="rooms">
              <View class="gap-2">
                <Badge label="4 active" variant="accent" />
                <Body text="Family Room · Work Sync · Design" />
              </View>
            </PanoramaSection>
            <PanoramaSection header="me">
              <Body text="Online · Cyan WP8 Accent" />
            </PanoramaSection>
          </Panorama>
        </View>
      </Section>

      <Section
        title="ThemeScope Subtree Override"
        description="Scoped Light + Emerald subtree inside a Dark + Cyan root without mutating global tokens."
      >
        <ThemeScope mode="light" accent="emerald">
          <View class="gap-3 border-2 border-control-border p-4">
            <Title text="scoped light emerald" />
            <Body text="Buttons, switches, and tiles inside ThemeScope inherit local mode and accent." />
            <Row>
              <Button label="scoped primary" variant="primary" />
              <Button label="scoped outline" />
              <Badge label="emerald" variant="accent" />
            </Row>
          </View>
        </ThemeScope>
      </Section>

      <Section title="Standalone AppList Preview" description="Searchable A-Z grouped launcher.">
        <View class="h-[260px] border border-border">
          <AppList apps={apps().slice(0, 6)} onLaunch={({ id }) => launch(id)} />
        </View>
      </Section>
    </Demos>
  );
}
