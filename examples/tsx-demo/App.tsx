import { mount, Scroll, signal, View } from "nsh";
import {
  AppBarButton,
  ApplicationBar,
  Badge,
  Body,
  Button,
  Caption,
  ChatBubble,
  ColorSlider,
  ColorSpectrumPicker,
  CustomMessageBox,
  DatePicker,
  GestureListener,
  HeaderedContentControl,
  HeaderedItemsControl,
  HubTile,
  ImageTile,
  LockScreenPreview,
  MessagePrompt,
  OpacityToggleButton,
  PasswordInputPrompt,
  PhoneTextBox,
  Pivot,
  PivotItem,
  Progress,
  PropertyGrid,
  Pushpin,
  RectangularButton,
  Select,
  Slider,
  Subtitle,
  SuperSlider,
  Switch,
  Tile,
  TileGrid,
  TimePicker,
  Title,
  ToastPrompt,
  Toaster,
  UserLocationMarker,
  WpDateTimeText,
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
  const superVal = signal(40);
  const hueVal = signal(195);
  const favOn = signal(true);
  const customBoxOpen = signal(false);
  const customBoxResult = signal("none");
  const msgPromptOpen = signal(false);
  const pwdPromptOpen = signal(false);
  const toastPromptOpen = signal(false);
  const statusMsg = signal("Lumia 930");
  const gestureText = signal("idle");
  const lastPropChange = signal("none");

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

          <PivotItem value="toolkit" header="toolkit">
            <Scroll class="flex-1">
              <View class="gap-4 pb-6">
                <Subtitle text="WPToolkit & Coding4Fun" />
                <PhoneTextBox
                  label="quick post"
                  hint="what's new?"
                  value={statusMsg()}
                  actionIcon="send"
                  lengthIndicatorVisible
                  displayedMaxLength={140}
                  onChange={({ value }) => statusMsg.set(value)}
                />
                <ChatBubble
                  bubbleDirection="upperLeft"
                  useAccent={false}
                  title="Alex"
                  text="All WPToolkit & Coding4Fun controls run in TSX too."
                />
                <ChatBubble
                  bubbleDirection="lowerRight"
                  useAccent
                  text="Verified with native Rust + TSX parity!"
                />
                <SuperSlider
                  title="Volume boost"
                  value={superVal()}
                  min={0}
                  max={100}
                  stepFrequency={10}
                  unit="%"
                  onChanged={({ value }) => superVal.set(value)}
                />
                <ColorSlider
                  hue={hueVal()}
                  isColorVisible
                  onHueChanged={({ hue }) => hueVal.set(hue)}
                />
                <ColorSpectrumPicker
                  hue={hueVal()}
                  saturation={0.85}
                  brightness={0.9}
                  heightPx={130}
                />
                <View class="flex-row flex-wrap items-center gap-3">
                  <OpacityToggleButton
                    icon="star"
                    label="favorite"
                    checked={favOn()}
                    onChanged={({ checked }) => favOn.set(checked)}
                  />
                  <RectangularButton
                    icon="pin"
                    label="pin"
                    accent={favOn()}
                    onClicked={() => toast("Pinned via RectangularButton")}
                  />
                  <Pushpin
                    label="Space Needle"
                    sublabel="Seattle, WA"
                    useAccent
                    onClicked={() => toast("Pushpin tapped")}
                  />
                  <UserLocationMarker accuracyPx={24} heading={45} />
                </View>
                <Caption
                  text={`Favorite: ${favOn() ? "On" : "Off"} · CustomBox: ${customBoxResult()}`}
                />
                <View class="flex-row flex-wrap gap-2">
                  <Button
                    label="CustomMessageBox"
                    variant="primary"
                    onPress={() => customBoxOpen.set(true)}
                  />
                  <Button label="MessagePrompt" onPress={() => msgPromptOpen.set(true)} />
                  <Button label="PasswordPrompt" onPress={() => pwdPromptOpen.set(true)} />
                  <Button label="ToastPrompt" onPress={() => toastPromptOpen.set(true)} />
                </View>
                <HeaderedContentControl header="HeaderedContentControl">
                  <WpDateTimeText
                    epochSecs={1776420000}
                    nowSecs={1776423600}
                    format="hourly"
                    accent
                  />
                </HeaderedContentControl>
                <HeaderedItemsControl
                  header="HeaderedItemsControl"
                  items={["Windows Phone Toolkit", "Coding4Fun Toolkit", "Cimbalino Toolkit"]}
                />
                <GestureListener
                  onTap={() => gestureText.set("Tap")}
                  onDoubleTap={() => gestureText.set("DoubleTap")}
                >
                  <Caption text={`Gesture: ${gestureText()}`} />
                </GestureListener>
                <View class="flex-row flex-wrap gap-3">
                  <HubTile
                    title="Mail"
                    notification="3 unread"
                    displayNotification
                    icon="mail"
                    tileSize="small"
                    accent="cyan"
                  />
                  <ImageTile
                    title="People"
                    rows={2}
                    columns={2}
                    sizePx={99}
                    animation="fade"
                    items={[
                      { title: "AM", accent: "cyan" },
                      { title: "MS", accent: "emerald" },
                      { title: "KL", accent: "magenta" },
                      { title: "WP", accent: "amber" },
                    ]}
                  />
                </View>
                <PropertyGrid
                  entries={[
                    {
                      group: "Device",
                      name: "Bluetooth",
                      value: "true",
                      kind: "bool",
                      options: [],
                      writable: true,
                    },
                    {
                      group: "Device",
                      name: "Theme",
                      value: "Dark",
                      kind: "enum",
                      options: ["Dark", "Light"],
                      writable: true,
                    },
                  ]}
                  onChanged={({ change }) => lastPropChange.set(`${change.name}=${change.value}`)}
                />
                <Caption text={`PropertyGrid: ${lastPropChange()}`} />
                <LockScreenPreview
                  timeText="10:24"
                  dateText="Friday, April 17"
                  notificationTitle="Design Review"
                  phoneCount={1}
                  messageCount={2}
                  mailCount={3}
                  widthPx={200}
                />
              </View>
            </Scroll>
          </PivotItem>
        </Pivot>
      </View>
      <CustomMessageBox
        open={customBoxOpen()}
        title="WPTOOLKIT"
        caption="sync offline maps?"
        message="Download Seattle vector tiles over Wi-Fi."
        isCheckBoxVisible
        checkBoxContent="Remember my choice"
        leftButtonContent="download"
        rightButtonContent="cancel"
        onDismissed={({ result }) => customBoxResult.set(result)}
        onOpenChanged={({ open }) => customBoxOpen.set(open)}
      />
      <MessagePrompt
        open={msgPromptOpen()}
        title="message prompt"
        body="Coding4Fun modal prompt in TSX."
        isCancelVisible
        onOpenChanged={({ open }) => msgPromptOpen.set(open)}
      />
      <PasswordInputPrompt
        open={pwdPromptOpen()}
        title="enter passcode"
        message="Unlock device settings."
        onOpenChanged={({ open }) => pwdPromptOpen.set(open)}
      />
      <ToastPrompt
        open={toastPromptOpen()}
        title="Coding4Fun"
        message="ToastPrompt banner from TSX!"
        icon="mail"
        textOrientation="horizontal"
        onOpenChanged={({ open }) => toastPromptOpen.set(open)}
      />
      <Toaster />
    </WpShell>
  );
}

mount(() => <App />);
