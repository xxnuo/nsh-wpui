import { cleanup, mount, safeAreaInsets, signal, Text, View } from "nsh";
import {
  OobeWizard,
  type ThemeMode,
  type WpAccent,
  WpIcons,
  WpKernel,
  WpOsShell,
  WpTheme,
} from "nsh-wpui";

function readSettingBool(key: string, fallback: boolean): boolean {
  const raw = WpKernel.getSetting(key);
  if (raw === "true") return true;
  if (raw === "false") return false;
  return fallback;
}

function readSettingMode(): ThemeMode {
  return WpKernel.getSetting("theme") === "light" ? "light" : "dark";
}

function readSettingAccent(): WpAccent {
  return (WpKernel.getSetting("accent") as WpAccent | null) ?? "cyan";
}

function HardwareBezel(props: { lastEvent: () => string; setLastEvent: (v: string) => void }) {
  const insets = safeAreaInsets();
  const bezelOpen = signal(false);
  const oobeOpen = signal(false);
  const kernelReady = signal(false);
  const kernelVersion = signal(0);

  let stopKernel: (() => void) | null = null;
  const timer = setTimeout(() => {
    kernelReady.set(true);
    stopKernel = WpKernel.onChange((ver) => {
      kernelVersion.set(ver);
    });
  }, 0);

  cleanup(() => {
    clearTimeout(timer);
    if (stopKernel) {
      stopKernel();
      stopKernel = null;
    }
  });

  const installedCount = () => {
    if (!kernelReady()) return 22;
    kernelVersion();
    return WpKernel.installedApps().length;
  };
  const runningCount = () => {
    if (!kernelReady()) return 0;
    kernelVersion();
    return WpKernel.running().length;
  };
  const moreTiles = () => {
    if (!kernelReady()) return true;
    kernelVersion();
    return readSettingBool("moreTiles", true);
  };
  const oneHanded = () => {
    if (!kernelReady()) return false;
    kernelVersion();
    return readSettingBool("oneHanded", false);
  };
  const currentMode = () => {
    if (!kernelReady()) return "dark" as ThemeMode;
    kernelVersion();
    return readSettingMode();
  };
  const iconCount = WpIcons.count();

  const toggleColumns = () => {
    const next = !moreTiles();
    WpKernel.setSetting("moreTiles", next ? "true" : "false");
    props.setLastEvent(next ? "6-col tiles" : "4-col tiles");
  };

  const toggleThemeMode = () => {
    const next: ThemeMode = currentMode() === "dark" ? "light" : "dark";
    WpKernel.setSetting("theme", next);
    WpTheme.setMode(next);
    props.setLastEvent(`theme:${next}`);
  };

  const toggleOneHanded = () => {
    const next = !oneHanded();
    WpKernel.setSetting("oneHanded", next ? "true" : "false");
    props.setLastEvent(next ? "one-handed:on" : "one-handed:off");
  };

  return (
    <>
      <View
        class="absolute left-2 z-[86] items-start gap-1"
        style={{ bottom: (insets().bottom ?? 0) + 56 }}
      >
        {bezelOpen() ? (
          <View
            class="bg-chrome border-2 border-control-border p-2 gap-1.5 min-w-[152px] max-w-[210px]"
            testID="hardware-bezel-panel"
          >
            <Text class="text-[10px] text-subtle">
              {`${installedCount()} apps · ${runningCount()} open · ${iconCount} icons`}
            </Text>
            <Text class="text-[10px] text-accent">
              {`state: ${props.lastEvent()}`}
            </Text>

            <View
              role="button"
              focusable={true}
              accessibilityLabel="Launch OOBE"
              class="bg-background border border-border hover:border-accent px-2 py-1.5"
              onPress={() => {
                bezelOpen.set(false);
                oobeOpen.set(true);
              }}
            >
              <Text class="text-[11px] text-foreground">OOBE ("hi there")</Text>
            </View>

            <View
              role="button"
              focusable={true}
              accessibilityLabel="Toggle Tile Columns"
              class="bg-background border border-border hover:border-accent px-2 py-1.5"
              onPress={toggleColumns}
            >
              <Text class="text-[11px] text-foreground">
                {moreTiles() ? "Columns: 6 (toggle 4)" : "Columns: 4 (toggle 6)"}
              </Text>
            </View>

            <View
              role="button"
              focusable={true}
              accessibilityLabel="Toggle Theme Mode"
              class="bg-background border border-border hover:border-accent px-2 py-1.5"
              onPress={toggleThemeMode}
            >
              <Text class="text-[11px] text-foreground">
                {currentMode() === "dark" ? "Mode: Dark (toggle)" : "Mode: Light (toggle)"}
              </Text>
            </View>

            <View
              role="button"
              focusable={true}
              accessibilityLabel="Toggle One Handed Mode"
              class="bg-background border border-border hover:border-accent px-2 py-1.5"
              onPress={toggleOneHanded}
            >
              <Text class="text-[11px] text-foreground">
                {oneHanded() ? "Reachability: On" : "Reachability: Off"}
              </Text>
            </View>
          </View>
        ) : null}

        <View
          role="button"
          focusable={true}
          accessibilityLabel="Toggle Hardware Bezel"
          class="bg-chrome border border-border hover:border-accent px-2 py-1"
          onPress={() => {
            if (!kernelReady()) kernelReady.set(true);
            bezelOpen.update((v) => !v);
          }}
        >
          <Text class="text-[11px] text-foreground">
            {bezelOpen() ? "Bezel -" : "Bezel +"}
          </Text>
        </View>
      </View>

      {oobeOpen() ? (
        <OobeWizard
          open={true}
          initialName={WpKernel.getSetting("ownerName") ?? "Lumia owner"}
          initialAccent={readSettingAccent()}
          initialMode={readSettingMode()}
          onComplete={({ ownerName, mode, accent, location, sounds }) => {
            WpKernel.setSetting("ownerName", ownerName);
            WpKernel.setSetting("theme", mode);
            WpKernel.setSetting("accent", accent);
            WpKernel.setSetting("location", location ? "true" : "false");
            WpKernel.setSetting("sounds", sounds ? "true" : "false");
            WpKernel.setSetting("firstRun", "false");
            WpTheme.applyTheme(mode, accent);
            oobeOpen.set(false);
            props.setLastEvent("oobe-complete");
          }}
          onCancel={() => {
            oobeOpen.set(false);
            props.setLastEvent("oobe-skip");
          }}
        />
      ) : null}
    </>
  );
}

export function App() {
  const lastEvent = signal("ready");

  return (
    <View class="relative flex-1 size-full bg-background overflow-hidden" testID="wpos-root">
      <WpOsShell
        showHardwareStrip={true}
        initialOobe={false}
        onAppLaunch={({ id }) => lastEvent.set(`launch:${id}`)}
        onLockedChange={({ locked }) => lastEvent.set(locked ? "locked" : "unlocked")}
        onPowerOff={() => lastEvent.set("power-off")}
      />
      <HardwareBezel lastEvent={lastEvent} setLastEvent={(v) => lastEvent.set(v)} />
    </View>
  );
}

mount(() => <App />);
