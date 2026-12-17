// Visual acceptance screenshots for independent review against Windows-Phone-Design.
// Run on Linux host:
//   mkdir -p ../../.tmp/shots && nsh test --target linux Screenshots.test.tsx
// Headless `nsh test` skips cleanly when `app.screenshot()` rejects.
import { open, test } from "nsh/test";

const dir = "../../.tmp/shots";

test("capture 10 Windows Phone UI gallery screenshots", async () => {
  const app = await open("App.tsx", {
    width: 1000,
    height: 860,
    platform: "linux",
    colorScheme: "dark",
  });
  if (!(await app.screenshot().then(() => true, () => false))) return;

  await app.waitFor("text:WPUI Controls");
  await app.press("text:WPUI Controls");
  await app.waitFor("text:StartScreen & AppList");
  await app.wait(300);

  // 1. Dark + Cyan: WpShell + StatusBar + StartScreen Live Tiles + ApplicationBar + SystemNavBar
  await app.screenshot(`${dir}/01-dark-cyan-start-shell.png`);

  // 2. Dark + Cyan: AppList A-Z JumpList launcher
  await app.press("role:button[all apps (a-z)]");
  await app.waitFor("text:Alarms >> nth=0");
  await app.wait(300);
  await app.screenshot(`${dir}/02-dark-cyan-applist.png`);
  await app.press("role:button[start grid]");
  await app.wait(200);

  // 3. Dark + Cyan: Pivot Actions & Display + WindowsIcons
  await app.press("text:actions >> nth=0");
  await app.waitFor("text:Buttons & IconButton");
  await app.wait(300);
  await app.screenshot(`${dir}/03-dark-cyan-actions-display.png`);

  // 4. Dark + Cyan: Inputs, ToggleSwitch, Slider, Rating, ColorPicker, ListPicker/DatePicker
  await app.press("text:inputs");
  await app.waitFor("text:Choices: Checkbox, Switch (ToggleSwitch), RadioGroup, Slider & Rating");
  await app.wait(300);
  await app.screenshot(`${dir}/04-dark-cyan-inputs-choices.png`);

  // 5. Dark + Cyan: JumpList, Table, Messaging Bubble, Charts
  await app.press("text:data");
  await app.waitFor("text:LongListSelector / JumpList, ListItem, Item* & DescriptionList");
  await app.wait(300);
  await app.screenshot(`${dir}/05-dark-cyan-navigation-data.png`);

  // 6. Dark + Cyan: ActionCenter pull-down drawer with Quick Actions + notifications
  await app.press("role:button[actions]");
  await app.waitFor("text:Windows Phone Design Review");
  await app.wait(350);
  await app.screenshot(`${dir}/06-dark-cyan-action-center.png`);
  await app.press("label:Close Action Center");
  await app.wait(250);

  // 7. Dark + Cyan: TaskSwitcher multitasking cards
  await app.press("label:More options");
  await app.waitFor("text:open task switcher");
  await app.press("text:open task switcher");
  await app.waitFor("text:RUNNING APPS");
  await app.wait(350);
  await app.screenshot(`${dir}/07-dark-cyan-task-switcher.png`);
  await app.press("role:button[Start Hub]");
  await app.wait(250);

  // 8. Dark + Cyan: LockScreen clock & notification summary
  await app.press("role:button[lock] >> nth=0");
  await app.waitFor("text:Design Sync · 11:00 Studio B");
  await app.wait(350);
  await app.screenshot(`${dir}/08-dark-cyan-lock-screen.png`);
  await app.press("role:button[Unlock]");
  await app.wait(250);

  // 9. Dark + Cyan: Overlays (Shell top ErrorBar + expanded ApplicationBar + open MessageBox)
  await app.press("text:overlays");
  await app.waitFor("text:MessageBox (AlertDialog), Dialog, Sheet (SettingsFlyout) & Drawer");
  await app.wait(250);
  await app.press("text:toggle shell top errorbar");
  await app.waitFor("text:Simulated Win8 top ErrorBar: Tap close or retry.");
  await app.press("label:More options");
  await app.waitFor("text:reset gallery state");
  await app.press("role:button[open messagebox]");
  await app.waitFor("text:Delete message thread?");
  await app.wait(350);
  await app.screenshot(`${dir}/09-dark-cyan-overlays-messagebox.png`);
  await app.press("role:button[cancel]");
  await app.press("label:More options");
  await app.press("text:toggle shell top errorbar");
  await app.wait(200);

  // 10. Light #FFFFFF theme + Emerald #008A00 WP8 Accent
  await app.press("text:inputs");
  await app.waitFor("text:20 Official WP8 Accent Colors & ColorPicker");
  await app.press("role:button[emerald] >> nth=0");
  await app.press("role:button[light] >> nth=0");
  await app.waitFor("role:button[dark]");
  await app.wait(350);
  await app.screenshot(`${dir}/10-light-emerald-pivot.png`);
}, 120000);
