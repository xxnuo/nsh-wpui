import { describe, expect, test } from "nsh/test";
import { open } from "nsh/test";
import { WpFeedback, WpIcons, WpKernel } from "nsh-wpui";

async function openGallery() {
  const app = await open("../App.tsx", { width: 1000, height: 860, platform: "linux", clock: {} });
  await app.waitFor("text:WPUI Controls");
  await app.press("text:WPUI Controls");
  await app.waitFor("text:StartScreen & AppList");
  return app;
}

describe("nsh-wpui gallery catalog", () => {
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
    await app.press("text:clear all");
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

    // SystemNavBar Search (Cortana) & Start keys
    await app.press("label:Search");
    await app.waitFor("text:cortana");
    await app.press("label:Close Cortana");
    await app.waitFor("text:cortana", { state: "gone" });
    await app.press("label:Start");
    await app.waitFor("label:All apps");
    await app.press("text:WPUI Controls");
    await app.waitFor("text:Buttons & IconButton");

    // LockScreen lock & unlock
    await app.press("role:button[lock] >> nth=0");
    await app.waitFor("text:Design Sync · 11:00 Studio B");
    await app.press("role:button[Unlock]");
    await app.waitFor("text:Design Sync · 11:00 Studio B", { state: "gone" });
  });

  test("R1 Controls: MediaPlayer, InkPresenter, Map, CameraViewfinder, Lens, SemanticZoom, SlideInAnimationGroup & MetroGridHelper", async () => {
    const app = await openGallery();

    // SemanticZoom & SlideInAnimationGroup on Start tab
    await app.press("role:button[zoom out (overview)]");
    await app.waitFor("text:SemanticZoom state: zoomed-out overview");
    await app.press("role:button[zoom in (details)]");
    await app.waitFor("text:SemanticZoom state: zoomed-in detail");
    await app.press("role:button[replay slide-in]");

    // Shells tab: StatusBar full glyphs & MetroGridHelper toggle
    await app.press("text:shells");
    await app.waitFor("role:button[MetroGridHelper: OFF]");
    await app.press("role:button[MetroGridHelper: OFF]");
    await app.waitFor("role:button[MetroGridHelper: ON]");
    await app.press("label:More options >> nth=1");
    await app.waitFor("text:toggle metro grid helper");
    await app.press("text:toggle metro grid helper");
    await app.waitFor("role:button[MetroGridHelper: OFF]");
    await app.press("role:button[net: LTE]");
    await app.waitFor("role:button[net: H+]");

    // Media tab: MediaPlayer, InkPresenter, Map, CameraViewfinder, Lens & WpKernel UI
    await app.press("text:media");
    await app.waitFor("text:MediaPlayer (Zune Audio & Video)");
    expect(app.shows("text:InkPresenter (Handwriting & Sketch)")).toBe(true);
    expect(app.shows("text:Map (Metro Layers, Pushpins & Routes)")).toBe(true);
    expect(app.shows("text:CameraViewfinder & Lens (Lumia Pro Arc Dials)")).toBe(true);

    // MediaPlayer play/mode toggle & Lens selection
    await app.press("role:button[mode: audio]");
    await app.waitFor("role:button[mode: video]");
    await app.press("text:Noir Mono");
    await app.waitFor("text:Active lens filter: mono · Pro=true");

    // Map layer switch
    await app.press("role:button[dark]");
    await app.waitFor("text:Map layer=dark · zoom=12 · selected=needle");

    // WpKernel UI inspector
    await app.press("role:button[launch calculator in kernel]");
    await app.waitFor("text:CALCULATOR");
    await app.press("label:Back (hold for Task Switcher)");
    await app.waitFor("role:button[write vfs note]");
    await app.press("role:button[write vfs note]");
    await app.waitFor("text:VFS: wrote /Documents/gallery-note.txt");
  });

  test("R1-R3 Native Modules & Data: WpIcons (1260+), WpKernel, WpFeedback, ListView reorder & Soft Input", async () => {
    // Native module contracts
    expect(WpIcons.count()).toBeGreaterThanOrEqual(1260);
    expect(WpIcons.search("battery").length).toBeGreaterThan(0);

    expect(WpKernel.apps().length).toBeGreaterThanOrEqual(20);
    expect(WpKernel.installedApps().length).toBeGreaterThan(0);
    WpKernel.launch("settings");
    expect(WpKernel.running().some((r) => r.id === "settings")).toBe(true);
    WpKernel.goHome();
    WpKernel.setSetting("h24", "true");
    expect(WpKernel.getSetting("h24")).toBe("true");
    WpKernel.vfsWrite("/Documents/test-check.txt", "text/plain", "hello kernel");
    expect(WpKernel.vfsRead("/Documents/test-check.txt")).toBe("hello kernel");
    expect(WpKernel.vfsUsage().total).toBeGreaterThan(0);

    WpFeedback.setEnabled(true, true);
    WpFeedback.playSound("tap");
    WpFeedback.playDtmf("5");
    WpFeedback.haptic("selection");

    const app = await openGallery();

    // Actions tab: WindowsLogo & WpIcons search UI
    await app.press("text:actions >> nth=0");
    await app.waitFor(`text:WpIcons.count() = ${WpIcons.count()} · showing 60 featured`);
    await app.type("text:Search WindowsIcons (e.g. battery, camera, mail)...", "battery");
    await app.waitUntil(() => !app.shows("text:home") && app.shows("text:battery"));

    // Data tab: ListView reorderMode
    await app.press("text:data");
    await app.waitFor("text:ListView (ReorderMode & Selection)");
    await app.press("label:Move Pinned Start Tile down");
    await app.waitFor("text:ListView order: Weather Forecast | Pinned Start Tile | Zune Music Queue | Calendar Agenda · Last reorder=0->1");

    // Inputs tab: WordFlowKeyboard, PhoneDialerPad, PinPad & WpFeedback
    await app.press("text:inputs");
    await app.waitFor("text:Soft Keyboards & WpFeedback (WordFlowKeyboard, PhoneDialerPad, PinPad)");
    await app.press("role:button[feedback: tap sound]");
    await app.press("role:button[feedback: haptic]");
  });

  test("R2-R3 Overlays, All 9 Contract Pickers & WpOsShell Preview", async () => {
    const app = await openGallery();
    await app.press("text:overlays");
    await app.waitFor("text:Global System HUD & Overlays (R2)");

    // VolumeOverlay
    await app.press("role:button[open VolumeOverlay]");
    await app.waitFor("label:Dismiss volume overlay");
    await app.press("label:Expand volume controls");
    await app.press("label:Dismiss volume overlay");
    await app.waitFor("label:Dismiss volume overlay", { state: "gone" });

    // CortanaOverlay
    await app.press("role:button[open CortanaOverlay]");
    await app.waitFor("label:Close Cortana");
    await app.press("label:Close Cortana");
    await app.waitFor("label:Close Cortana", { state: "gone" });

    // OobeWizard
    await app.press("role:button[open OobeWizard]");
    await app.waitFor("label:Skip setup");
    await app.press("label:Skip setup");
    await app.waitFor("label:Skip setup", { state: "gone" });

    // PowerOffCurtain
    await app.press("role:button[open PowerOffCurtain]");
    await app.waitFor("text:slide down to power off");
    await app.press("role:button[cancel]");
    await app.waitFor("text:slide down to power off", { state: "gone" });

    // IncomingCallBanner -> Answer -> PhoneCallScreen -> End call
    await app.press("role:button[open IncomingCallBanner]");
    await app.waitFor("role:button[answer]");
    await app.press("role:button[answer]");
    await app.waitFor("role:button[end call]");
    await app.press("role:button[end call]");
    await app.waitFor("role:button[end call]", { state: "gone" });

    // All 9 Contract Pickers
    await app.press("role:button[FileOpenPicker]");
    await app.waitFor("text:wp8-notes.wdoc");
    await app.press("text:wp8-notes.wdoc");
    await app.press("role:button[confirm]");
    await app.waitFor("text:Last picker result: FileOpen: wp8-notes.wdoc");

    await app.press("role:button[FileSavePicker]");
    await app.waitFor("role:button[confirm]");
    await app.press("role:button[confirm]");
    await app.waitFor("text:Last picker result: FileSave: /Documents/report.wdoc");

    await app.press("role:button[FolderPicker]");
    await app.waitFor("role:button[confirm]");
    await app.press("role:button[confirm]");
    await app.waitFor("text:Last picker result: Folder: /");

    await app.press("role:button[SharePicker]");
    await app.waitFor("role:button[cancel]");
    await app.press("role:button[cancel]");
    await app.waitFor("role:button[cancel]", { state: "gone" });

    await app.press("role:button[OpenWithPicker]");
    await app.waitFor("role:button[cancel]");
    await app.press("role:button[cancel]");
    await app.waitFor("role:button[cancel]", { state: "gone" });

    await app.press("role:button[PhotoChooser]");
    await app.waitFor("text:Space Needle Sunset");
    await app.press("text:Space Needle Sunset");
    await app.press("role:button[confirm]");
    await app.waitFor("text:Last picker result: Photo: Space Needle Sunset");

    await app.press("role:button[ContactPicker]");
    await app.waitFor("text:Alex Mercer");
    await app.press("text:Alex Mercer");
    await app.press("role:button[confirm]");
    await app.waitFor("text:Last picker result: Contact: Alex Mercer");

    await app.press("role:button[PhoneNumberChooser]");
    await app.waitFor("text:Mina Sato");
    await app.press("text:Mina Sato");
    await app.press("role:button[confirm]");
    await app.waitFor("text:Last picker result: Phone: Mina Sato (+1 425-555-0199)");

    await app.press("role:button[RingtoneChooser]");
    await app.waitFor("text:Metro Pulse");
    await app.press("text:Metro Pulse");
    await app.press("role:button[confirm]");
    await app.waitFor("text:Last picker result: Ringtone: pulse");

    // Launch WpOsShell preview & exit
    await app.press("text:start >> nth=0");
    await app.waitFor("role:button[return to wp8.1 start]");
    await app.press("role:button[return to wp8.1 start]");
    await app.waitFor("label:All apps");
    await app.press("label:Open Controls Catalog");
    await app.waitFor("text:StartScreen & AppList");
  });
});
