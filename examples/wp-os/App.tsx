import { mount, signal, View } from "nsh";
import { WpOsShell } from "nsh-wpui";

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
    </View>
  );
}

mount(() => <App />);
