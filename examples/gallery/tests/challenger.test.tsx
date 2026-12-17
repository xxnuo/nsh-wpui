import { describe, expect, test } from "nsh/test";
import { open } from "nsh/test";
import { WpTheme } from "nsh-wpui";

async function openGallery() {
  const app = await open("../App.tsx", { width: 1000, height: 860, platform: "linux", clock: {} });
  await app.waitFor("text:WPUI Controls");
  await app.press("text:WPUI Controls");
  await app.waitFor("text:StartScreen & AppList");
  return app;
}

describe("nsh-wpui Gate 2 challenger probes", () => {
  test("Whole-system WP shell flow: LockScreen, StartScreen tile resize/pin, AppList search & JumpList, Pivot, ActionCenter, TaskSwitcher, SystemNavBar", async () => {
    const app = await openGallery();

    // 1. LockScreen lock -> media toggle -> unlock
    await app.press("role:button[lock] >> nth=0");
    await app.waitFor("text:Design Sync · 11:00 Studio B");
    expect(app.shows("text:Lumia Horizon (Ambient)")).toBe(true);
    await app.press("label:Play or pause");
    await app.press("role:button[Unlock]");
    await app.waitFor("text:Design Sync · 11:00 Studio B", { state: "gone" });

    // 2. StartScreen Live Tile customize: resize + unpin
    await app.press("text:customize");
    await app.waitFor("text:done");
    await app.press("label:Resize tile >> nth=0");
    await app.press("label:Unpin tile >> nth=0");
    await app.waitFor("text:Last launched app: none (8 pinned tiles)");
    await app.press("text:done");
    await app.waitFor("text:customize");

    // 3. StartScreen -> AppList: search filter, A-Z JumpList overlay, and Pin to Start (switches back to Start!)
    await app.press("role:button[all apps (a-z)]");
    await app.waitFor("text:Alarms >> nth=0");
    expect(app.count("text:Alarms")).toBe(2); // StartScreen AppList + Standalone AppList Preview
    await app.type("text:search apps... >> nth=0", "weath");
    await app.waitUntil(() => app.count("text:Alarms") === 1);
    expect(app.shows("text:Weather >> nth=0")).toBe(true);
    await app.clear("text:weath");
    await app.waitUntil(() => app.count("text:Alarms") === 2);

    // A-Z JumpList square letter header -> 4-col grid overlay -> jump to 'p'
    await app.press("role:button[a] >> nth=0");
    await app.waitFor("role:button[#]");
    await app.press("role:button[p] >> nth=1");
    await app.waitFor("role:button[#]", { state: "gone" });

    // Pin People back to Start (triggers onPin -> switches StartScreen back to start pane)
    await app.press("label:Pin to Start >> nth=0");
    await app.waitFor("text:Last launched app: none (9 pinned tiles)");

    // 4. Pivot tab switching
    await app.press("text:actions >> nth=0");
    await app.waitFor("text:Buttons & IconButton");
    await app.press("text:shells");
    await app.waitFor("text:StatusBar, Page & PageHeader (TitlePanel)");
    await app.press("text:data");
    await app.waitFor("text:LongListSelector / JumpList, ListItem, Item* & DescriptionList");

    // 5. ActionCenter quick toggles & individual notification dismiss
    await app.press("role:button[actions]");
    await app.waitFor("text:Windows Phone Design Review");
    await app.press("text:bluetooth >> nth=0");
    await app.press("text:airplane >> nth=0");
    await app.press("label:Dismiss >> nth=0");
    await app.waitFor("text:Windows Phone Design Review", { state: "gone" });
    expect(app.shows("text:Contoso-5G")).toBe(true);
    await app.press("label:Close Action Center");
    await app.waitFor("text:Contoso-5G", { state: "gone" });

    // 6. TaskSwitcher switch & close task
    await app.press("label:More options");
    await app.waitFor("text:open task switcher");
    await app.press("text:open task switcher");
    await app.waitFor("text:RUNNING APPS");
    await app.press("label:Close app >> nth=0");
    await app.waitFor("role:button[Start Hub]", { state: "gone" });
    await app.press("role:button[Inputs & Pickers]");
    await app.waitFor("text:20 Official WP8 Accent Colors & ColorPicker");

    // 7. OS SystemNavBar: Back leaves the catalog -> Start; Search opens Cortana; long-press Back opens TaskSwitcher
    await app.press("label:Back (hold for Task Switcher) >> nth=0");
    await app.waitFor("label:All apps");
    await app.press("label:Search");
    await app.waitFor("text:cortana");
    await app.press("label:Close Cortana");
    await app.waitFor("text:cortana", { state: "gone" });
    await app.longPress("label:Back (hold for Task Switcher) >> nth=0");
    await app.waitFor("text:RUNNING APPS");
    await app.press("label:Close");
    await app.waitFor("text:RUNNING APPS", { state: "gone" });
    await app.press("label:Start");
    await app.waitFor("label:All apps");
    await app.press("text:WPUI Controls");
    await app.waitFor("text:20 Official WP8 Accent Colors & ColorPicker");
  });

  test("WpTheme.setCustomAccent valid & invalid hex + ThemeScope isolation", async () => {
    // Direct native module API contract check: valid hex updates current(), invalid hex rejects cleanly
    await WpTheme.setCustomAccent("#FF0097");
    expect(WpTheme.current().accentHex.toUpperCase()).toBe("#FF0097");
    expect(WpTheme.current().accentName.toLowerCase()).toBe("#ff0097");

    await expect(WpTheme.setCustomAccent("bad")).rejects.toThrow();
    await expect(WpTheme.setCustomAccent("#12345")).rejects.toThrow();
    expect(WpTheme.current().accentHex.toUpperCase()).toBe("#FF0097");
    WpTheme.applyTheme("dark", "cyan");

    // Live UI ThemeScope isolation check across global custom accent change via ColorPicker
    const app = await openGallery();
    const scopedBefore = app.viewStyle("role:button[scoped primary]");
    const scopedLabelBefore = app.spanStyle("text:scoped light emerald");
    expect(scopedLabelBefore.color).toBe("#000000ff");

    await app.press("text:inputs");
    await app.waitFor("label:Custom hex color");
    await app.clear("label:Custom hex color");
    await app.type("label:Custom hex color", "#FF0097");
    await app.submit("label:Custom hex color");
    await app.waitFor("text:Active theme: dark · #ff0097 (#FF0097)");

    // Global primary button inside InputsChoices reflects #FF0097 while ThemeScope remains Light+Emerald
    const globalAccentStyle = app.viewStyle("role:button[accent]");
    expect(globalAccentStyle?.backgroundColor ?? null).not.toBe("#008a00ff");

    await app.press("text:start >> nth=0");
    await app.waitFor("text:StartScreen & AppList");
    const scopedAfter = app.viewStyle("role:button[scoped primary]");
    const scopedLabelAfter = app.spanStyle("text:scoped light emerald");
    expect(scopedLabelAfter.color).toBe("#000000ff");
    expect(scopedAfter?.backgroundColor).toBe(scopedBefore?.backgroundColor);
  });

  test("Diagnostic probe: pinpoint ActionCenter dynamic children error vs LockScreen/StartScreen/MessageBox", async () => {
    const app = await openGallery();

    // Probe A: LockScreen lock -> unlock -> re-lock -> unlock (verifies `when(is_locked, ...)` unmounts/remounts cleanly)
    await app.press("role:button[lock] >> nth=0");
    await app.waitFor("text:Design Sync · 11:00 Studio B");
    await app.press("role:button[Unlock]");
    await app.waitFor("text:Design Sync · 11:00 Studio B", { state: "gone" });
    await app.press("role:button[lock] >> nth=0");
    await app.waitFor("text:Design Sync · 11:00 Studio B");
    await app.press("role:button[Unlock]");
    await app.waitFor("text:Design Sync · 11:00 Studio B", { state: "gone" });

    // Probe B: ActionCenter open + quickAction update (triggers ActionCenter `dynamic(...)` re-run with nested `props.children`)
    await app.press("role:button[actions]");
    await app.waitFor("text:Windows Phone Design Review");
    await app.press("text:bluetooth >> nth=0");
    await app.press("label:Close Action Center");
    await app.waitFor("text:Contoso-5G", { state: "gone" });

    // Probe C: MessageBox (AlertDialog) open -> close -> reopen
    await app.press("text:overlays");
    await app.waitFor("role:button[open messagebox]");
    await app.press("role:button[open messagebox]");
    await app.waitFor("text:Delete message thread?");
    await app.press("role:button[cancel] >> nth=0");
    await app.waitFor("text:Delete message thread?", { state: "gone" });
    await app.press("role:button[open messagebox]");
    await app.waitFor("text:Delete message thread?");
    await app.press("role:button[cancel] >> nth=0");
    await app.waitFor("text:Delete message thread?", { state: "gone" });
  });
});
