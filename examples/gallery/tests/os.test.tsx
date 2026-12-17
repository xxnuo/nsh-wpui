import { describe, expect, test } from "nsh/test";
import { open } from "nsh/test";
import { WpIcons, WpKernel } from "nsh-wpui";

async function openWpOs(width = 420, height = 820) {
  const app = await open("../App.tsx", {
    width,
    height,
    platform: "linux",
    clock: {},
  });
  await app.waitFor("label:All apps");
  return app;
}

describe("NSH-WPUI Gallery: Windows Phone 8.1 OS", () => {
  test("Boots into WP8.1 Start Screen with StatusBar, SystemNavBar & Start tiles", async () => {
    const app = await openWpOs();

    // StatusBar & SystemNavBar
    expect(app.shows("label:System status bar")).toBe(true);
    expect(app.shows("label:Start")).toBe(true);
    expect(app.shows("label:Back (hold for Task Switcher)")).toBe(true);
    expect(app.shows("label:Search")).toBe(true);

    // Hardware test strip + collapsible debug panel toggle
    expect(app.shows("label:Volume Up")).toBe(true);
    expect(app.shows("label:Volume Down")).toBe(true);
    expect(app.shows("label:Lock Screen")).toBe(true);
    expect(app.shows("label:Power Off Curtain")).toBe(true);
    expect(app.shows("label:Simulate Incoming Call")).toBe(true);
    expect(app.shows("label:Toggle Metro Grid Helper")).toBe(true);
    expect(app.shows("label:Toggle Debug Panel")).toBe(true);

    // Medium/Wide Start tiles render visible titles
    expect(app.shows("text:People")).toBe(true);
    expect(app.shows("text:Phone")).toBe(true);
    expect(app.shows("text:Messaging")).toBe(true);
    expect(app.shows("text:Outlook Mail")).toBe(true);
    expect(app.shows("text:Calendar")).toBe(true);
    expect(app.shows("text:Weather")).toBe(true);
    expect(app.shows("text:Maps")).toBe(true);

    // Controls Catalog is registered as a built-in app and can be re-launched after Back
    expect(app.shows("text:WPUI Controls")).toBe(true);
    expect(app.shows("label:Open Controls Catalog")).toBe(true);
    for (let i = 0; i < 2; i++) {
      await app.press("text:WPUI Controls");
      await app.waitFor("text:StartScreen & AppList");
      await app.press("label:Back (hold for Task Switcher)");
      await app.waitFor("label:All apps");
    }
  });

  test("Launches built-in apps (Settings, People, Phone, Store, Files, Calculator, IE) & navigates via Back/Start", async () => {
    const app = await openWpOs();

    // 1. People via Start tile -> Back returns to Start
    await app.press("text:People");
    await app.waitFor("text:Alex Rivera");
    await app.press("label:Back (hold for Task Switcher)");
    await app.waitFor("label:All apps");

    // 2. Phone via Start tile -> Start returns to Start
    await app.press("text:Phone");
    await app.waitFor("text:history");
    await app.press("label:Start");
    await app.waitFor("label:All apps");

    // 3. Settings via AppList -> Back returns to AppList
    await app.press("label:All apps");
    await app.waitFor("text:Settings >> nth=0");
    await app.press("text:Settings >> nth=0");
    await app.waitFor("text:start+theme");
    await app.press("label:Back (hold for Task Switcher)");
    await app.waitFor("label:Search apps");

    // 4. Store via AppList -> Start returns to Start
    await app.press("text:Store >> nth=0");
    await app.waitFor("text:spotlight");
    await app.press("label:Start");
    await app.waitFor("label:All apps");

    // 5. Files via AppList -> Back returns to AppList
    await app.press("label:All apps");
    await app.waitFor("text:Files >> nth=0");
    await app.press("text:Files >> nth=0");
    await app.waitFor("text:FILES");
    await app.press("label:Back (hold for Task Switcher)");
    await app.waitFor("label:Search apps");

    // 6. Calculator via AppList (also toggle scientific) -> Back returns to AppList
    await app.press("text:Calculator >> nth=0");
    await app.waitFor("text:CALCULATOR");
    await app.press("role:button[scientific]");
    await app.waitFor("role:button[standard]");
    await app.press("label:Back (hold for Task Switcher)");
    await app.waitFor("label:Search apps");

    // 7. Internet Explorer via AppList (verify bottom address bar) -> Start returns to Start
    await app.press("text:Internet Explorer >> nth=0");
    await app.waitFor("text:INTERNET EXPLORER");
    expect(app.shows("role:button[go]")).toBe(true);
    await app.press("label:Start");
    await app.waitFor("label:All apps");
  });

  test("Exercises StartScreen customize, 4/6-col density, AppList, Cortana, Volume, LockScreen, IncomingCall, OOBE & ActionCenter", async () => {
    const app = await openWpOs();

    // 1. StartScreen customize (long-press tile -> resize -> Back exits customize)
    await app.longPress("text:People");
    await app.waitFor("label:Done customizing Start");
    await app.press("label:Resize tile >> nth=0");
    await app.press("label:Done customizing Start");
    await app.waitFor("label:Done customizing Start", { state: "gone" });

    // 2. StartScreen <-> AppList transition & hardware Back back to Start
    await app.press("label:All apps");
    await app.waitFor("label:Search apps");
    await app.press("label:Back (hold for Task Switcher)");
    await app.waitFor("label:All apps");

    // 3. Settings -> start+theme -> Show more tiles (6-col <-> 4-col density toggle)
    await app.press("label:All apps");
    await app.waitFor("text:Settings >> nth=0");
    await app.press("text:Settings >> nth=0");
    await app.waitFor("text:start+theme");
    await app.press("text:start+theme");
    await app.waitFor("role:switch[Show more tiles]");
    await app.press("role:switch[Show more tiles]");
    await app.press("label:Start");
    await app.waitFor("label:All apps");

    // Verify 4-col reflected in Debug Panel, then restore 6-col via Settings
    await app.press("label:Toggle Debug Panel");
    await app.waitFor("text:Columns: 4 (toggle 6)");
    await app.press("label:Toggle Debug Panel");
    await app.press("label:All apps");
    await app.waitFor("text:Settings >> nth=0");
    await app.press("text:Settings >> nth=0");
    await app.waitFor("text:start+theme");
    await app.press("text:start+theme");
    await app.waitFor("role:switch[Show more tiles]");
    await app.press("role:switch[Show more tiles]");
    await app.press("label:Start");
    await app.waitFor("label:All apps");

    // 4. Debug Panel live WpKernel controls (Columns 6/4, Mode Dark/Light, Reachability On/Off, OOBE)
    await app.press("label:Toggle Debug Panel");
    await app.waitFor("label:Toggle Tile Columns");
    await app.waitFor("text:Columns: 6 (toggle 4)");
    await app.press("label:Toggle Tile Columns");
    await app.waitFor("text:Columns: 4 (toggle 6)");
    await app.press("label:Toggle Tile Columns");
    await app.waitFor("text:Columns: 6 (toggle 4)");

    await app.waitFor("text:Mode: Dark (toggle)");
    await app.press("label:Toggle Theme Mode");
    await app.waitFor("text:Mode: Light (toggle)");
    await app.press("label:Toggle Theme Mode");
    await app.waitFor("text:Mode: Dark (toggle)");

    await app.waitFor("text:Reachability: Off");
    await app.press("label:Toggle One Handed Mode");
    await app.waitFor("text:Reachability: On");
    await app.press("label:Toggle One Handed Mode");
    await app.waitFor("text:Reachability: Off");

    // Launch OOBE from Debug Panel and skip
    await app.waitFor("label:Launch OOBE");
    await app.press("label:Launch OOBE");
    await app.waitFor("text:hi there");
    await app.press("label:Skip setup");
    await app.waitFor("text:hi there", { state: "gone" });

    // 5. CortanaOverlay via SystemNavBar Search key
    await app.press("label:Search");
    await app.waitFor("text:cortana");
    await app.press("label:Close Cortana");
    await app.waitFor("text:cortana", { state: "gone" });

    // 6. VolumeOverlay via hardware strip Volume Up
    await app.press("label:Volume Up");
    await app.waitFor("text:RINGER + NOTIFICATIONS");
    await app.press("label:Dismiss volume overlay");
    await app.waitFor("text:RINGER + NOTIFICATIONS", { state: "gone" });

    // 7. LockScreen lock & unlock via hardware strip
    await app.press("label:Lock Screen");
    await app.waitFor("label:Unlock");
    await app.press("label:Unlock");
    await app.waitFor("label:Unlock", { state: "gone" });

    // 8. IncomingCallBanner -> Answer -> PhoneCallScreen -> End call
    await app.press("label:Simulate Incoming Call");
    await app.waitFor("text:incoming call");
    expect(app.shows("text:Alex Morgan")).toBe(true);
    await app.press("role:button[answer]");
    await app.waitFor("role:button[end call]");
    await app.press("role:button[end call]");
    await app.waitFor("role:button[end call]", { state: "gone" });

    // 9. ActionCenter via StatusBar tap -> Close
    await app.press("label:System status bar");
    await app.waitFor("text:all settings");
    await app.press("label:Close Action Center");
    await app.waitFor("text:all settings", { state: "gone" });

    // 10. MetroGridHelper toggle
    await app.press("label:Toggle Metro Grid Helper");
    await app.press("label:Toggle Metro Grid Helper");
  });

  test("WpKernel & WpIcons state queries work end-to-end", async () => {
    // Direct WpKernel & WpIcons native module verification
    expect(WpKernel.apps().length).toBeGreaterThanOrEqual(22);
    expect(WpKernel.installedApps().length).toBeGreaterThanOrEqual(21);
    expect(WpIcons.count()).toBeGreaterThanOrEqual(1260);
    expect(WpIcons.search("phone").length).toBeGreaterThan(0);

    const docs = WpKernel.vfsList("/Documents");
    expect(docs.length).toBeGreaterThan(0);

    const updated = WpKernel.pushTileUpdate("outlook", {
      count: 7,
      subtitle: "Design Review",
    });
    expect(updated).toBe(true);

    WpKernel.notify({
      id: "wpos-test-notif",
      app: "Outlook Mail",
      title: "WP8.1 Showcase Ready",
      body: "All 21 system apps active",
    });
    expect(WpKernel.notifications().some((n) => n.id === "wpos-test-notif")).toBe(true);
    WpKernel.dismissNotification("wpos-test-notif");

    WpKernel.setSetting("moreTiles", "false");
    expect(WpKernel.getSetting("moreTiles")).toBe("false");
    WpKernel.setSetting("moreTiles", "true");
    expect(WpKernel.getSetting("moreTiles")).toBe("true");

    const launched = WpKernel.launch("calculator", null);
    expect(launched.id).toBe("calculator");
    expect(WpKernel.running().some((r) => r.id === "calculator")).toBe(true);
    expect(WpKernel.goBack()).toBe(true);

    // Live UI Debug Panel reflects kernel state (installed apps + open apps + icon count)
    const app = await openWpOs();
    await app.press("text:People");
    await app.waitFor("text:Alex Rivera");
    await app.press("label:Toggle Debug Panel");
    await app.waitUntil(() => app.texts().some((t) => /\d+ apps · 1 open · \d+ icons/.test(t)));
    await app.waitUntil(() => app.texts().some((t) => /1 open .*fg:people/.test(t)));
  });
});
