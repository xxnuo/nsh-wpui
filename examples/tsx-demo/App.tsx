import { mount, Scroll, signal, View } from "nsh";
import {
  AppBarButton,
  ApplicationBar,
  Badge,
  Body,
  Button,
  Caption,
  DatePicker,
  Pivot,
  PivotItem,
  Progress,
  Select,
  Slider,
  Subtitle,
  Switch,
  Tile,
  TileGrid,
  TimePicker,
  Title,
  Toaster,
  type WpAccent,
  WpShell,
  WpTheme,
  toast,
} from "nsh-wpui";

const TIMEOUT_OPTIONS = [
  { value: "30s", label: "30 seconds" },
  { value: "1m", label: "1 minute" },
  { value: "5m", label: "5 minutes" },
  { value: "never", label: "never" },
];

const ACCENTS: WpAccent[] = ["cyan", "emerald", "cobalt", "magenta", "amber", "crimson"];

export function App() {
  WpTheme.applyTheme("dark", "cyan");

  const dark = signal(true);
  const accentIdx = signal(0);
  const wifi = signal(true);
  const bluetooth = signal(false);
  const brightness = signal(72);
  const timeout = signal<string | undefined>("1m");
  const date = signal("2026-04-17");
  const time = signal("09:30");
  const lastTile = signal("tap any tile");

  const toggleTheme = () => {
    const next = !dark();
    dark.set(next);
    WpTheme.setMode(next ? "dark" : "light");
  };

  const cycleAccent = () => {
    const next = (accentIdx() + 1) % ACCENTS.length;
    accentIdx.set(next);
    WpTheme.setAccent(ACCENTS[next]);
    toast(`Accent: ${ACCENTS[next]}`);
  };

  return (
    <WpShell
      safeArea
      statusBar
      time="10:24"
      applicationBar={
        <ApplicationBar mode="default">
          <AppBarButton label="theme" icon="moon" onPress={toggleTheme} />
          <AppBarButton label="accent" icon="star" onPress={cycleAccent} />
        </ApplicationBar>
      }
    >
      <View class="flex-1 px-4 pt-3">
        <Pivot title="NSH-WPUI · TSX DEMO" defaultActive="controls">
          <PivotItem value="controls" header="controls">
            <Scroll class="flex-1">
              <View class="gap-4 pb-6">
                <Title text="switches & slider" />
                <Switch
                  label="Wi-Fi"
                  checked={wifi()}
                  onChange={({ checked }) => wifi.set(checked)}
                  showStateLabel
                />
                <Switch
                  label="Bluetooth"
                  checked={bluetooth()}
                  onChange={({ checked }) => bluetooth.set(checked)}
                  showStateLabel
                />
                <Slider
                  min={0}
                  max={100}
                  value={brightness()}
                  onChange={({ value }) =>
                    brightness.set(typeof value === "number" ? value : value[0])
                  }
                />
                <Caption
                  text={`Wi-Fi: ${wifi() ? "On" : "Off"} · Brightness: ${Math.round(brightness())}%`}
                />
                <Progress value={brightness()} />
                <View class="flex-row flex-wrap items-center gap-3">
                  <Button label="save" variant="primary" onPress={() => toast("Saved from TSX")} />
                  <Button label="accent" onPress={cycleAccent} />
                  <Badge label={ACCENTS[accentIdx()]} variant="accent" />
                </View>
              </View>
            </Scroll>
          </PivotItem>

          <PivotItem value="pickers" header="pickers">
            <Scroll class="flex-1">
              <View class="gap-4 pb-6">
                <Subtitle text="WP8.1 pickers" />
                <Select
                  label="screen timeout"
                  items={TIMEOUT_OPTIONS}
                  value={timeout()}
                  onChange={({ value }) => timeout.set(value ?? undefined)}
                />
                <DatePicker
                  label="date"
                  value={date()}
                  onChange={({ value }) => date.set(String(value))}
                />
                <TimePicker
                  label="alarm"
                  value={time()}
                  onChange={({ value }) => time.set(String(value))}
                />
                <Caption text={`Timeout: ${timeout() ?? "none"} · ${date()} ${time()}`} />
              </View>
            </Scroll>
          </PivotItem>

          <PivotItem value="tiles" header="tiles">
            <Scroll class="flex-1">
              <View class="gap-4 pb-6">
                <Body text="Standalone Metro live tiles with zero shell nesting." />
                <TileGrid columns={2}>
                  <Tile
                    title="Mail"
                    icon="mail"
                    count={3}
                    accent="cyan"
                    onPress={() => lastTile.set("Mail")}
                  />
                  <Tile
                    title="People"
                    icon="people"
                    accent="emerald"
                    onPress={() => lastTile.set("People")}
                  />
                  <Tile
                    title="Calendar"
                    subtitle="14:00 Review"
                    icon="calendar"
                    size="wide"
                    accent="cobalt"
                    onPress={() => lastTile.set("Calendar")}
                  />
                </TileGrid>
                <Caption text={`Last pressed: ${lastTile()}`} />
              </View>
            </Scroll>
          </PivotItem>
        </Pivot>
      </View>
      <Toaster />
    </WpShell>
  );
}

mount(() => <App />);
