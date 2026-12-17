import { describe, expect, open, test } from "nsh/test";

describe("nsh-wpui TSX demo", () => {
  test("renders Pivot tabs, toggles Switch, switches to pickers & tiles", async () => {
    const app = await open("../App.tsx", { width: 420, height: 820, platform: "linux", clock: {} });

    await app.waitFor("text:NSH-WPUI · TSX DEMO");
    await app.waitFor("text:switches & slider");
    expect(app.shows("text:Wi-Fi: On · Brightness: 72%")).toBe(true);

    // Toggle Bluetooth switch
    await app.press("role:switch[Bluetooth]");
    // Switch to pickers tab
    await app.press("text:pickers >> nth=0");
    await app.waitFor("text:WP8.1 pickers");
    expect(app.shows("text:screen timeout")).toBe(true);

    // Switch to tiles tab and press a tile
    await app.press("text:tiles >> nth=0");
    await app.waitFor("text:Standalone Metro live tiles with zero shell nesting.");
    await app.press("text:Mail >> nth=0");
    await app.waitFor("text:Last pressed: Mail");

    // Switch to toolkit tab and verify WPToolkit & Coding4Fun TSX controls
    await app.press("text:toolkit >> nth=0");
    await app.waitFor("text:WPToolkit & Coding4Fun");
    await app.waitFor("text:All WPToolkit & Coding4Fun controls run in TSX too.");
    expect(app.shows("text:Volume boost")).toBe(true);
    await app.press("role:button[favorite]");
    await app.waitFor("text:Favorite: Off · CustomBox: none");
    await app.press("role:button[CustomMessageBox]");
    await app.waitFor("text:sync offline maps?");
    await app.press("role:button[download]");
    await app.waitFor("text:Favorite: Off · CustomBox: leftButton");
  });
});
