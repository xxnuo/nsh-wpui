import { mount, Scroll, signal, View } from "nsh";
import {
  ActionCenter,
  AppBarButton,
  AppBarMenuItem,
  ApplicationBar,
  ErrorBar,
  type LockBadge,
  LockScreen,
  type NotificationItem,
  Pivot,
  PivotItem,
  type QuickActionItem,
  type TaskCard,
  TaskSwitcher,
  ToasterOutlet,
  type WpAccent,
  WpShell,
  WpTheme,
  toast,
} from "nsh-wpui";
import {
  ActionsDisplayPage,
  DataMessagingPage,
  InputsChoicesPage,
  NavigationShellsPage,
  OverlaysFeedbackPage,
  StartShellPage,
} from "./pages";

const ACCENT_CYCLE: WpAccent[] = ["cyan", "emerald", "magenta", "amber", "cobalt", "crimson", "violet", "orange"];

const INITIAL_NOTIFICATIONS: NotificationItem[] = [
  { id: "n1", app: "OUTLOOK MAIL", title: "Windows Phone Design Review", body: "Updated Metro specs & WindowsIcons ready.", time: "10:18", icon: "mail" },
  { id: "n2", app: "MESSAGING", title: "Mina Sato", body: "Are we shipping the WP8.1 shell demo today?", time: "10:16", icon: "message" },
  { id: "n3", app: "STORE", title: "3 app updates installed", body: "Here Maps, Photos, Podcasts", time: "09:42", icon: "download" },
];

const INITIAL_TASKS: TaskCard[] = [
  { id: "start", title: "Start Hub", subtitle: "Live Tiles & AppList", icon: "home", active: true, accent: "cyan" },
  { id: "actions", title: "Actions & Display", subtitle: "Buttons, Type Ramp, WindowsIcons", icon: "grid", accent: "cobalt" },
  { id: "inputs", title: "Inputs & Pickers", subtitle: "ListPicker, DatePicker, 20 Accents", icon: "edit", accent: "emerald" },
  { id: "data", title: "Data & Messaging", subtitle: "JumpList, Messaging, Charts", icon: "message", accent: "magenta" },
];

const LOCK_BADGES: LockBadge[] = [
  { icon: "mail", count: 3, label: "Unread mail" },
  { icon: "message", count: 2, label: "Unread messages" },
  { icon: "phone", count: 1, label: "Missed call" },
];

export function App() {
  WpTheme.applyTheme("dark", "cyan");

  const activePivot = signal("start");
  const acOpen = signal(false);
  const locked = signal(false);
  const tsOpen = signal(false);
  const errorOpen = signal(false);
  const trayBusy = signal(false);
  const appBarMode = signal<"default" | "mini">("default");
  const mode = signal<"dark" | "light">("dark");
  const accentIdx = signal(0);
  const mediaPlaying = signal(true);

  const quickActions = signal<QuickActionItem[]>([
    { id: "wifi", label: "wi-fi", icon: "wifi", active: true, detail: "Contoso-5G" },
    { id: "bt", label: "bluetooth", icon: "share", active: false, detail: "Off" },
    { id: "plane", label: "airplane", icon: "alert", active: false, detail: "Off" },
    { id: "sync", label: "syncing", icon: "refresh", active: false, detail: "Idle" },
    { id: "theme", label: "theme", icon: "moon", active: true, detail: "Dark" },
  ]);

  const notifications = signal<NotificationItem[]>(INITIAL_NOTIFICATIONS);
  const tasks = signal<TaskCard[]>(INITIAL_TASKS);

  const toggleTheme = () => {
    const next = mode() === "dark" ? "light" : "dark";
    mode.set(next);
    WpTheme.setMode(next);
    quickActions.update((list) =>
      list.map((qa) => (qa.id === "theme" ? { ...qa, active: next === "dark", detail: next === "dark" ? "Dark" : "Light" } : qa)),
    );
  };

  const cycleAccent = () => {
    const nextIdx = (accentIdx() + 1) % ACCENT_CYCLE.length;
    accentIdx.set(nextIdx);
    const nextAccent = ACCENT_CYCLE[nextIdx];
    WpTheme.setAccent(nextAccent);
    toast({ title: `Accent: ${nextAccent}`, kind: "info" });
  };

  const resetAll = () => {
    mode.set("dark");
    accentIdx.set(0);
    WpTheme.applyTheme("dark", "cyan");
    activePivot.set("start");
    notifications.set(INITIAL_NOTIFICATIONS);
    tasks.set(INITIAL_TASKS);
    errorOpen.set(false);
    trayBusy.set(false);
    toast({ title: "Gallery state reset", kind: "success" });
  };

  return (
    <WpShell
      indeterminateProgress={trayBusy()}
      progressText={trayBusy() ? "Syncing..." : null}
      canGoBack={activePivot() !== "start"}
      actionCenterOpen={acOpen()}
      onActionCenterOpenChange={({ open }) => acOpen.set(open)}
      locked={locked()}
      onLockedChange={({ locked: next }) => locked.set(next)}
      taskSwitcherOpen={tsOpen()}
      onTaskSwitcherOpenChange={({ open }) => tsOpen.set(open)}
      onBack={() => {
        if (activePivot() !== "start") activePivot.set("start");
      }}
      onStart={() => activePivot.set("start")}
      onSearch={() => activePivot.set("inputs")}
      actionCenter={
        <ActionCenter
          open={acOpen()}
          onOpenChange={({ open }) => acOpen.set(open)}
          quickActions={quickActions()}
          notifications={notifications()}
          batteryPercent={88}
          charging
          onQuickAction={({ id }) => {
            if (id === "theme") {
              toggleTheme();
              return;
            }
            if (id === "sync") {
              trayBusy.update((v) => !v);
            }
            quickActions.update((list) =>
              list.map((qa) => (qa.id === id ? { ...qa, active: !qa.active } : qa)),
            );
          }}
          onNotificationPress={({ id }) => {
            toast(`Opened notification ${id}`);
            acOpen.set(false);
          }}
          onNotificationDismiss={({ id }) => {
            notifications.update((list) => list.filter((n) => n.id !== id));
          }}
          onClearAll={() => notifications.set([])}
        />
      }
      lockScreen={
        <LockScreen
          locked={locked()}
          onLockedChange={({ locked: next }) => locked.set(next)}
          detail="Design Sync · 11:00 Studio B"
          badges={LOCK_BADGES}
          mediaTitle="Lumia Horizon (Ambient)"
          mediaArtist="Zune Pass"
          mediaPlaying={mediaPlaying()}
          onMediaToggle={() => mediaPlaying.update((v) => !v)}
          onMediaNext={() => toast("Next track")}
          onMediaPrev={() => toast("Previous track")}
        />
      }
      taskSwitcher={
        <TaskSwitcher
          open={tsOpen()}
          onOpenChange={({ open }) => tsOpen.set(open)}
          tasks={tasks()}
          onSelect={({ id }) => {
            activePivot.set(id);
            tasks.update((list) => list.map((t) => ({ ...t, active: t.id === id })));
          }}
          onCloseTask={({ id }) => {
            tasks.update((list) => list.filter((t) => t.id !== id));
          }}
        />
      }
      applicationBar={
        <ApplicationBar mode={appBarMode()}>
          <AppBarButton
            icon={mode() === "dark" ? "sun" : "moon"}
            label={mode() === "dark" ? "light" : "dark"}
            onPress={toggleTheme}
          />
          <AppBarButton icon="star" label="accent" onPress={cycleAccent} />
          <AppBarButton icon="bell" label="actions" onPress={() => acOpen.update((v) => !v)} />
          <AppBarButton icon="lock" label="lock" onPress={() => locked.set(true)} />
          <AppBarMenuItem
            label={mode() === "dark" ? "switch to light theme" : "switch to dark theme"}
            onPress={toggleTheme}
          />
          <AppBarMenuItem label="cycle wp8 accent" onPress={cycleAccent} />
          <AppBarMenuItem label="open action center" onPress={() => acOpen.set(true)} />
          <AppBarMenuItem label="open task switcher" onPress={() => tsOpen.set(true)} />
          <AppBarMenuItem
            label={appBarMode() === "default" ? "mini application bar" : "default application bar"}
            onPress={() => appBarMode.set(appBarMode() === "default" ? "mini" : "default")}
          />
          <AppBarMenuItem label="toggle error bar" onPress={() => errorOpen.update((v) => !v)} />
          <AppBarMenuItem label="reset gallery state" onPress={resetAll} />
        </ApplicationBar>
      }
    >
      <View class="flex-1 bg-background">
        <ToasterOutlet />
        <ErrorBar
          open={errorOpen()}
          tone="warning"
          message="Simulated Win8 top ErrorBar: Tap close or retry."
          actionLabel="retry"
          onAction={() => {
            errorOpen.set(false);
            toast({ title: "Recovered", kind: "success" });
          }}
          onOpenChange={({ open }) => errorOpen.set(open)}
        />
        <Scroll class="flex-1" testID="gallery-scroll">
          <Pivot
            title="NSH-WPUI · WINDOWS PHONE"
            active={activePivot()}
            onChange={({ active }) => activePivot.set(active)}
          >
            <PivotItem header="start" value="start">
              <StartShellPage
                onJumpPivot={(tab) => activePivot.set(tab)}
                onOpenActionCenter={() => acOpen.set(true)}
                onLock={() => locked.set(true)}
              />
            </PivotItem>
            <PivotItem header="actions" value="actions">
              <ActionsDisplayPage />
            </PivotItem>
            <PivotItem header="inputs" value="inputs">
              <InputsChoicesPage />
            </PivotItem>
            <PivotItem header="shells" value="shells">
              <NavigationShellsPage />
            </PivotItem>
            <PivotItem header="data" value="data">
              <DataMessagingPage />
            </PivotItem>
            <PivotItem header="overlays" value="overlays">
              <OverlaysFeedbackPage
                onOpenActionCenter={() => acOpen.set(true)}
                onOpenTaskSwitcher={() => tsOpen.set(true)}
                onLock={() => locked.set(true)}
                onToggleErrorBar={() => errorOpen.update((v) => !v)}
              />
            </PivotItem>
          </Pivot>
        </Scroll>
      </View>
    </WpShell>
  );
}

mount(() => <App />);
