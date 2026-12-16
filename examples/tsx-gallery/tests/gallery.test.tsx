import { describe, expect, test } from "nsh/test";
import { open } from "nsh/test";

async function openGallery() {
  const app = await open("../App.tsx", { width: 1000, height: 860, platform: "linux", clock: {} });
  await app.waitFor("text:StartScreen & AppList");
  return app;
}

describe("nsh-wpui tsx-gallery", () => {
  test("StartScreen, AppList, Live Tiles, NavigationFrame & ThemeScope", async () => {
    const app = await openGallery();

    // Live Tile flip
    await app.press("role:button[flip live tile]");
    await app.waitFor("text:show front face");
    await app.waitFor("text:Recent Update");

    // StartScreen -> AppList (A-Z) and launch Alarms
    await app.press("role:button[all apps (a-z)]");
    await app.waitFor("text:Alarms");
    await app.press("text:Alarms >> nth=0");
    await app.waitFor("text:Last launched app: alarms (9 pinned tiles)");

    // NavigationFrame push & pop
    await app.press("role:button[push details]");
    await app.waitFor("text:ROUTE: DETAILS (turnstile)");
    await app.press("role:button[pop back]");
    await app.waitFor("text:ROUTE: HUB (turnstile)");

    // ThemeScope subtree stays mounted with Light + Emerald look inside Dark + Cyan root
    expect(app.shows("text:scoped light emerald")).toBe(true);
    expect(app.shows("role:button[scoped primary]")).toBe(true);
  });

  test("Actions & Display: Button, Toggle, ToggleGroup, FilterChip & disabled state", async () => {
    const app = await openGallery();
    await app.press("text:actions >> nth=0");
    await app.waitFor("text:Buttons & IconButton");

    await app.press("role:button[default]");
    await app.press("role:button[primary]");
    await app.waitFor("text:Button activations: 2");
    expect(app.enabled("role:button[disabled]")).toBe(false);

    await app.press("role:button[U]");
    await app.waitFor("text:Layout: tile · Marks: underline");

    await app.press("role:button[list]");
    await app.waitFor("text:Layout: list · Marks: underline");

    // FilterChip uncontrolled/controlled toggle & Checkbox/Switch regressions
    await app.press("text:pinned");
    await app.press("text:pinned");
    expect(app.shows("text:pinned")).toBe(true);
  });

  test("Inputs & Choices: Checkbox, Switch, RadioGroup, Rating, ListPicker & Theme/Accent switching", async () => {
    const app = await openGallery();
    await app.press("text:inputs");
    await app.waitFor("text:Choices: Checkbox, Switch (ToggleSwitch), RadioGroup, Slider & Rating");

    await app.press("role:checkbox[Sync notifications across devices]");
    await app.press("role:switch[Wi-Fi networking]");
    await app.press("role:radio[Silent]");
    await app.press("label:5 of 5 stars");
    await app.waitFor("text:Checkbox=false · Switch=false · Ring=silent · Vol=68 · Stars=5");

    // InputGroupPasswordToggle toggles Show/Hide password
    await app.press("label:Show password >> nth=1");
    await app.waitFor("label:Hide password");
    await app.press("label:Hide password");
    await app.waitFor("label:Show password >> nth=1");

    // Form Submit via Input Enter inside <Form>
    await app.submit("text:cortana >> nth=2");
    await app.waitFor("text:Form saved");

    // Inline ListPicker (<=5 items)
    await app.press("role:combobox[Inline ListPicker (<=5 items)]");
    await app.waitFor("role:option[Light]");
    await app.press("role:option[Light]");
    await app.waitFor("role:option[System Default]", { state: "gone" });

    // Full-screen ListPicker (>5 items)
    await app.press("role:combobox[Full-screen ListPicker (>5 items)]");
    await app.waitFor("text:FULL-SCREEN LISTPICKER (>5 ITEMS)");
    await app.press("text:Emerald");
    await app.waitFor("text:FULL-SCREEN LISTPICKER (>5 ITEMS)", { state: "gone" });

    // Runtime Light/Dark & WP8 Accent switching via ColorPicker + ApplicationBar
    await app.press("role:button[emerald] >> nth=0");
    await app.wait(50);
    await app.press("role:button[light] >> nth=0");
    await app.waitFor("role:button[dark]");
    await app.press("role:button[dark] >> nth=0");
    await app.waitFor("role:button[light]");
  });

  test("Navigation, Data & Overlays: Tabs, Accordion, MessageBox, ActionCenter, TaskSwitcher, LockScreen & SystemNavBar", async () => {
    const app = await openGallery();

    // Shells pivot
    await app.press("text:shells");
    await app.waitFor("text:StatusBar, Page & PageHeader (TitlePanel)");
    await app.press("role:tab[specs]");
    await app.waitFor("text:2px accent active indicator.");

    // Data pivot
    await app.press("text:data");
    await app.waitFor("text:LongListSelector / JumpList, ListItem, Item* & DescriptionList");
    await app.press("text:What is Reverse-Video press?");
    await app.waitFor("text:Pressing a Metro button swaps foreground and contrast/accent fills with Tilt sink.");

    // Overlays pivot + MessageBox
    await app.press("text:overlays");
    await app.waitFor("text:MessageBox (AlertDialog), Dialog, Sheet (SettingsFlyout) & Drawer");
    await app.press("role:button[open messagebox]");
    await app.waitFor("text:Delete message thread?");
    await app.press("role:button[delete] >> nth=0");
    await app.waitFor("text:Last overlay action: Thread deleted · Sort=name");

    // ActionCenter via ApplicationBar + controlled quickActions toggle
    await app.press("role:button[actions]");
    await app.waitFor("text:Windows Phone Design Review");
    await app.press("text:bluetooth >> nth=1");
    await app.press("text:CLEAR ALL");
    await app.waitFor("text:no new notifications");
    await app.press("label:Close Action Center");
    await app.waitFor("text:no new notifications", { state: "gone" });

    // TaskSwitcher via ApplicationBar menu drawer
    await app.press("label:More options");
    await app.waitFor("text:open task switcher");
    await app.press("text:open task switcher");
    await app.waitFor("text:RUNNING APPS");
    await app.press("role:button[Actions & Display]");
    await app.waitFor("text:Buttons & IconButton");

    // SystemNavBar Search & Start keys
    await app.press("role:button[Search]");
    await app.waitFor("text:20 Official WP8 Accent Colors & ColorPicker");
    await app.press("role:button[Start]");
    await app.waitFor("text:StartScreen & AppList");

    // LockScreen lock & unlock
    await app.press("role:button[lock] >> nth=0");
    await app.waitFor("text:Design Sync · 11:00 Studio B");
    await app.press("role:button[Unlock]");
    await app.waitFor("text:Design Sync · 11:00 Studio B", { state: "gone" });
  });
});
