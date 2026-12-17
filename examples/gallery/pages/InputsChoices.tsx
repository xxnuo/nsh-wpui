import { signal, Text, View } from "nsh";
import {
  Body,
  Button,
  Calendar,
  Checkbox,
  ColorPicker,
  Combobox,
  DatePicker,
  type DatePickerValue,
  Field,
  FieldDescription,
  FieldError,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
  Form,
  FormControl,
  FormDescription,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
  Input,
  InputGroup,
  InputGroupAddon,
  InputGroupButton,
  InputGroupInput,
  InputGroupPasswordToggle,
  InputGroupText,
  InputGroupTextarea,
  Label,
  NativeSelect,
  NumberInput,
  OtpInput,
  PasswordBox,
  PhoneDialerPad,
  PinPad,
  Radio,
  RadioGroup,
  Rating,
  Select,
  type SelectItem,
  Slider,
  Switch,
  Textarea,
  type ThemeInfo,
  TimePicker,
  WordFlowKeyboard,
  type WpAccent,
  WpFeedback,
  WpTheme,
  toast,
} from "nsh-wpui";
import { Demos, Row, Section, Status } from "./Section";

const SHORT_LIST: SelectItem[] = [
  { value: "dark", label: "Dark (OLED)" },
  { value: "light", label: "Light" },
  { value: "system", label: "System Default" },
];

const LONG_LIST: SelectItem[] = [
  { value: "cyan", label: "Cyan (WP8 Default)" },
  { value: "cobalt", label: "Cobalt" },
  { value: "emerald", label: "Emerald" },
  { value: "teal", label: "Teal" },
  { value: "lime", label: "Lime" },
  { value: "green", label: "Green" },
  { value: "indigo", label: "Indigo" },
  { value: "violet", label: "Violet" },
  { value: "magenta", label: "Magenta" },
  { value: "crimson", label: "Crimson" },
  { value: "orange", label: "Orange" },
  { value: "amber", label: "Amber" },
];

const WP8_ACCENTS: WpAccent[] = [
  "lime", "green", "emerald", "teal", "cyan",
  "cobalt", "indigo", "violet", "pink", "magenta",
  "crimson", "red", "orange", "amber", "yellow",
  "brown", "olive", "steel", "mauve", "taupe",
];

export function InputsChoicesPage() {
  const checked = signal(true);
  const wifi = signal(true);
  const ringMode = signal("vibrate");
  const volume = signal(68);
  const rating = signal(4);

  const username = signal("cortana");
  const bio = signal("Windows Phone 8.1 Metro workspace");
  const password = signal("lumia1020");
  const port = signal<number | null>(8080);
  const otp = signal("1942");

  const inlineVal = signal<string | null>("dark");
  const fullVal = signal<string | null>("cyan");
  const nativeVal = signal<string | null>("light");
  const comboVal = signal<string[]>(["cyan", "emerald"]);
  const calDay = signal<string | null>("2026-12-16");
  const dateVal = signal<DatePickerValue>("2026-12-16");
  const timeVal = signal("14:30");
  const themeInfo = signal<ThemeInfo>(WpTheme.current());
  const accentHex = signal(themeInfo().accentHex);
  const wfText = signal("hello");
  const dialNumber = signal("425");
  const pinResult = signal("none");
  WpTheme.onChange((info) => {
    themeInfo.set(info);
    accentHex.set(info.accentHex);
  });

  return (
    <Demos>
      <Section
        title="Choices: Checkbox, Switch (ToggleSwitch), RadioGroup, Slider & Rating"
        description="30x30 sharp Checkbox, 76x30 TapSlideToggle Switch, 30x30 circular Radio dots, Slider, and 5-star Rating."
      >
        <View class="w-full gap-3">
          <Checkbox
            label="Sync notifications across devices"
            checked={checked()}
            onChange={({ checked: next }) => checked.set(next)}
          />
          <Switch
            label="Wi-Fi networking"
            checked={wifi()}
            showStateLabel
            onChange={({ checked: next }) => wifi.set(next)}
          />
        </View>
        <RadioGroup value={ringMode()} onChange={({ value }) => ringMode.set(value)}>
          <Radio value="ring" label="Ring + Vibrate" />
          <Radio value="vibrate" label="Vibrate only" />
          <Radio value="silent" label="Silent" />
        </RadioGroup>
        <View class="w-full gap-3">
          <Slider
            label="Media volume"
            value={volume()}
            min={0}
            max={100}
            showValue
            onChange={({ value }) => volume.set(Array.isArray(value) ? value[0] : value)}
          />
          <Row>
            <Label>
              <Text>App rating:</Text>
            </Label>
            <Rating value={rating()} showValue onChange={({ value }) => rating.set(value)} />
          </Row>
        </View>
        <Status
          text={`Checkbox=${checked()} · Switch=${wifi()} · Ring=${ringMode()} · Vol=${volume()} · Stars=${rating()}`}
        />
      </Section>

      <Section
        title="Text Inputs: Input, Textarea, PasswordBox, InputGroup, NumberInput & OtpInput"
        description="High-contrast focused text boxes, hold-to-reveal PasswordBox, InputGroup addons, and segmented OTP boxes."
      >
        <View class="w-full gap-3">
          <Field label="Account name" description="High-contrast WP input field.">
            <Input value={username()} onChange={({ value }) => username.set(value)} />
          </Field>
          <Field label="Passphrase (hold eye to reveal)">
            <PasswordBox value={password()} onChange={({ value }) => password.set(value)} />
          </Field>
          <Field label="InputGroup with prefix & action">
            <InputGroup>
              <InputGroupAddon align="inlineStart">
                <InputGroupText>
                  <Text>https://</Text>
                </InputGroupText>
              </InputGroupAddon>
              <InputGroupInput value={username()} onChange={({ value }) => username.set(value)} />
              <InputGroupPasswordToggle />
              <InputGroupButton onPress={() => toast(`Connecting to ${username()}`)}>
                <Body text="go" />
              </InputGroupButton>
            </InputGroup>
          </Field>
          <Field label="Notes">
            <Textarea rows={2} value={bio()} onChange={({ value }) => bio.set(value)} />
          </Field>
          <Field label="InputGroupTextarea">
            <InputGroup>
              <InputGroupTextarea rows={2} value={bio()} onChange={({ value }) => bio.set(value)} />
            </InputGroup>
          </Field>
          <Row>
            <Field label="Port">
              <NumberInput value={port()} min={1} max={65535} onChange={({ value }) => port.set(value)} />
            </Field>
            <Field label="PIN / OTP">
              <OtpInput length={4} value={otp()} onChange={({ value }) => otp.set(value)} />
            </Field>
          </Row>
        </View>
      </Section>

      <Section
        title="FieldSet & Form Validation"
        description="Structured FieldGroup/FieldSet and reactive Form with validation feedback."
      >
        <Form
          onSubmit={() => toast({ title: "Form saved", kind: "success" })}
        >
          <FieldSet>
            <FieldLegend>
              <Text>device identity</Text>
            </FieldLegend>
            <FieldGroup>
              <FormField name="device" error={username().length < 3 ? "At least 3 characters" : null}>
                <FormItem>
                  <FormLabel>
                    <Text>Device name</Text>
                  </FormLabel>
                  <FormControl>
                    <Input value={username()} onChange={({ value }) => username.set(value)} />
                  </FormControl>
                  <FormDescription>
                    <Text>Visible over Bluetooth and Wi-Fi Direct.</Text>
                  </FormDescription>
                  <FormMessage />
                </FormItem>
              </FormField>
            </FieldGroup>
          </FieldSet>
          <Field>
            <FieldLabel>
              <Text>Error state preview</Text>
            </FieldLabel>
            <Input value="bad" invalid />
            <FieldDescription>
              <Text>3px red left/border indicator</Text>
            </FieldDescription>
            <FieldError errors={["Invalid device identifier."]} />
          </Field>
        </Form>
      </Section>

      <Section
        title="Pickers: Select (ListPicker inline & full-screen), NativeSelect, Combobox, Calendar, DatePicker & TimePicker"
        description="<=5 items open inline; >5 items open full-screen Metro ListPicker overlay. DatePicker & TimePicker open looping 3-column overlays."
      >
        <View class="w-full gap-3">
          <Select
            label="Inline ListPicker (<=5 items)"
            items={SHORT_LIST}
            value={inlineVal()}
            onChange={({ value }) => inlineVal.set(value)}
          />
          <Select
            label="Full-screen ListPicker (>5 items)"
            items={LONG_LIST}
            value={fullVal()}
            onChange={({ value }) => fullVal.set(value)}
          />
          <Field label="NativeSelect">
            <NativeSelect
              options={SHORT_LIST}
              value={nativeVal()}
              onChange={({ value }) => nativeVal.set(value)}
            />
          </Field>
          <Field label="AutoSuggestBox / Combobox">
            <Combobox
              items={LONG_LIST}
              multiple
              value={comboVal()}
              onChange={({ value }) => comboVal.set(value)}
            />
          </Field>
          <Row>
            <DatePicker label="Date" value={dateVal()} onChange={({ value }) => dateVal.set(value)} />
            <TimePicker label="Alarm" value={timeVal()} onChange={({ value }) => timeVal.set(value)} />
          </Row>
        </View>
        <Calendar
          value={calDay()}
          onChange={({ value }) => calDay.set(typeof value === "string" ? value : null)}
        />
        <Status text={`Date=${String(dateVal())} · Time=${timeVal()} · Calendar=${calDay() ?? "none"}`} />
      </Section>

      <Section
        title="20 Official WP8 Accent Colors & ColorPicker"
        description="Tap any official Windows Phone 8 accent tile or use ColorPicker to apply globally at runtime."
      >
        <Row>
          {WP8_ACCENTS.map((accent) => (
            <Button
              label={accent}
              size="sm"
              variant={themeInfo().accentName === accent ? "primary" : "default"}
              onPress={() => {
                WpTheme.setAccent(accent);
              }}
            />
          ))}
        </Row>
        <ColorPicker
          value={accentHex()}
          applyTheme
          showHexInput
          onChange={({ value }) => {
            accentHex.set(value);
            void WpTheme.setCustomAccent(value).catch(() => {});
          }}
        />
        <Body text={`Active theme: ${themeInfo().mode} · ${themeInfo().accentName} (${themeInfo().accentHex})`} />
      </Section>

      <Section
        title="Soft Keyboards & WpFeedback (WordFlowKeyboard, PhoneDialerPad, PinPad)"
        description="WP8.1 Word Flow swipe keyboard with word suggestions, T9 PhoneDialerPad, numeric PinPad, and Metro Sound/Haptics."
      >
        <Row>
          <Button label="feedback: tap sound" size="sm" onPress={() => WpFeedback.playSound("tap")} />
          <Button label="feedback: dtmf 5" size="sm" onPress={() => WpFeedback.playDtmf("5")} />
          <Button label="feedback: haptic" size="sm" onPress={() => WpFeedback.haptic("selection")} />
        </Row>
        <Status text={`WordFlow="${wfText()}" · Dial="${dialNumber()}" · PIN=${pinResult()}`} />
        <View class="w-full gap-4">
          <WordFlowKeyboard
            open
            value={wfText()}
            onChange={({ value }) => wfText.set(value)}
            onSubmit={({ value }) => toast(`WordFlow submitted: ${value}`)}
          />
          <View class="w-full flex-row flex-wrap gap-4">
            <View class="flex-1 min-w-[260px] border border-border bg-background p-3">
              <PhoneDialerPad
                value={dialNumber()}
                onChange={({ value }) => dialNumber.set(value)}
                onCall={({ number }) => toast(`Dialing ${number}`)}
              />
            </View>
            <View class="flex-1 min-w-[260px] border border-border bg-background p-3">
              <PinPad
                title="enter security PIN"
                showCancel={false}
                onSubmit={({ pin }) => {
                  pinResult.set(pin);
                  toast(`PIN entered: ${pin}`);
                }}
              />
            </View>
          </View>
        </View>
      </Section>
    </Demos>
  );
}
