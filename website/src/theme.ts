export type ThemeMode = "dark" | "light";
export type AccentSource = "wp8" | "wp7" | "custom";

export interface AccentPreset {
  name: string;
  label: string;
  hex: string;
  enumVariant: string;
  source: "wp8" | "wp7";
}

/** Exact 20 official Windows Phone 8 accents from src/theme.rs. */
export const WP8_ACCENTS: AccentPreset[] = [
  { name: "lime", label: "Lime", hex: "#A4C400", enumVariant: "Lime", source: "wp8" },
  { name: "green", label: "Green", hex: "#60A917", enumVariant: "Green", source: "wp8" },
  { name: "emerald", label: "Emerald", hex: "#008A00", enumVariant: "Emerald", source: "wp8" },
  { name: "teal", label: "Teal", hex: "#00ABA9", enumVariant: "Teal", source: "wp8" },
  { name: "cyan", label: "Cyan", hex: "#1BA1E2", enumVariant: "Cyan", source: "wp8" },
  { name: "cobalt", label: "Cobalt", hex: "#0050EF", enumVariant: "Cobalt", source: "wp8" },
  { name: "indigo", label: "Indigo", hex: "#6A00FF", enumVariant: "Indigo", source: "wp8" },
  { name: "violet", label: "Violet", hex: "#AA00FF", enumVariant: "Violet", source: "wp8" },
  { name: "pink", label: "Pink", hex: "#F472D0", enumVariant: "Pink", source: "wp8" },
  { name: "magenta", label: "Magenta", hex: "#D80073", enumVariant: "Magenta", source: "wp8" },
  { name: "crimson", label: "Crimson", hex: "#A20025", enumVariant: "Crimson", source: "wp8" },
  { name: "red", label: "Red", hex: "#E51400", enumVariant: "Red", source: "wp8" },
  { name: "orange", label: "Orange", hex: "#FA6800", enumVariant: "Orange", source: "wp8" },
  { name: "amber", label: "Amber", hex: "#F0A30A", enumVariant: "Amber", source: "wp8" },
  { name: "yellow", label: "Yellow", hex: "#E3C800", enumVariant: "Yellow", source: "wp8" },
  { name: "brown", label: "Brown", hex: "#825A2C", enumVariant: "Brown", source: "wp8" },
  { name: "olive", label: "Olive", hex: "#6D8764", enumVariant: "Olive", source: "wp8" },
  { name: "steel", label: "Steel", hex: "#647687", enumVariant: "Steel", source: "wp8" },
  { name: "mauve", label: "Mauve", hex: "#76608A", enumVariant: "Mauve", source: "wp8" },
  { name: "taupe", label: "Taupe", hex: "#87794E", enumVariant: "Taupe", source: "wp8" },
];

/** Exact 10 classic Windows Phone 7 accents from src/theme.rs. */
export const WP7_ACCENTS: AccentPreset[] = [
  { name: "purple", label: "Purple", hex: "#A200FF", enumVariant: "Purple", source: "wp7" },
  { name: "lime", label: "Lime", hex: "#8CBF26", enumVariant: "Lime", source: "wp7" },
  { name: "blue", label: "Blue", hex: "#1BA1E2", enumVariant: "Blue", source: "wp7" },
  { name: "teal", label: "Teal", hex: "#00ABA9", enumVariant: "Teal", source: "wp7" },
  { name: "green", label: "Green", hex: "#339933", enumVariant: "Green", source: "wp7" },
  { name: "orange", label: "Orange", hex: "#F09609", enumVariant: "Orange", source: "wp7" },
  { name: "magenta", label: "Magenta", hex: "#FF0097", enumVariant: "Magenta", source: "wp7" },
  { name: "pink", label: "Pink", hex: "#E671B8", enumVariant: "Pink", source: "wp7" },
  { name: "red", label: "Red", hex: "#E51400", enumVariant: "Red", source: "wp7" },
  { name: "brown", label: "Brown", hex: "#996600", enumVariant: "Brown", source: "wp7" },
];

export const DEFAULT_ACCENT = WP8_ACCENTS[4]; // Cyan #1BA1E2

export interface AccentState {
  source: AccentSource;
  name: string;
  hex: string;
  enumVariant?: string;
}

export function normalizeHex(input: string): string | null {
  const trimmed = input.trim();
  if (!/^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/.test(trimmed)) {
    return null;
  }
  const digits = trimmed.slice(1);
  if (digits.length === 3) {
    return `#${digits[0]}${digits[0]}${digits[1]}${digits[1]}${digits[2]}${digits[2]}`.toUpperCase();
  }
  return `#${digits.toUpperCase()}`;
}

function hexToRgb(hex: string): [number, number, number] {
  const clean = normalizeHex(hex) ?? "#1BA1E2";
  const value = parseInt(clean.slice(1), 16);
  return [(value >> 16) & 255, (value >> 8) & 255, value & 255];
}

function rgbToHex(r: number, g: number, b: number): string {
  const clamp = (v: number) => Math.max(0, Math.min(255, Math.round(v)));
  return `#${clamp(r).toString(16).padStart(2, "0")}${clamp(g).toString(16).padStart(2, "0")}${clamp(b).toString(16).padStart(2, "0")}`;
}

function channelLuminance(c: number): number {
  const s = c / 255;
  return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
}

/** WCAG 2.1 relative luminance matching src/theme.rs. */
export function relativeLuminance(hex: string): number {
  const [r, g, b] = hexToRgb(hex);
  return 0.2126 * channelLuminance(r) + 0.7152 * channelLuminance(g) + 0.0722 * channelLuminance(b);
}

/** WCAG 2.1 contrast ratio (1..21). */
export function contrastRatio(a: string, b: string): number {
  const la = relativeLuminance(a);
  const lb = relativeLuminance(b);
  const lighter = Math.max(la, lb);
  const darker = Math.min(la, lb);
  return (lighter + 0.05) / (darker + 0.05);
}

/** Matches on_accent_for in src/theme.rs: #000000 when luminance > 0.35 else #FFFFFF. */
export function onAccentFor(hex: string): string {
  return relativeLuminance(hex) > 0.35 ? "#000000" : "#FFFFFF";
}

/** Matches derive_accent_dark in src/theme.rs (-25% sRGB). */
export function deriveAccentDark(hex: string): string {
  const [r, g, b] = hexToRgb(hex);
  return rgbToHex(r * 0.75, g * 0.75, b * 0.75);
}

/** Matches derive_accent_light in src/theme.rs (+30% tint toward white). */
export function deriveAccentLight(hex: string): string {
  const [r, g, b] = hexToRgb(hex);
  return rgbToHex(r + (255 - r) * 0.3, g + (255 - g) * 0.3, b + (255 - b) * 0.3);
}

const FONT_BODY =
  "Segoe WP, Open Sans, Segoe UI, system-ui, PingFang SC, Microsoft YaHei UI, Microsoft YaHei, sans-serif, Noto Sans CJK SC, Noto Sans, Liberation Sans";
const FONT_MONO =
  "JetBrains Mono, Cascadia Code, Fira Code, Noto Sans Mono, DejaVu Sans Mono, monospace";

function buildPalette(mode: ThemeMode, accentHex: string): Record<string, string> {
  const accent = (normalizeHex(accentHex) ?? "#1BA1E2").toLowerCase();
  const accentDark = deriveAccentDark(accent).toLowerCase();
  const accentLight = deriveAccentLight(accent).toLowerCase();
  const onAccent = onAccentFor(accent).toLowerCase();

  if (mode === "light") {
    return {
      background: "#ffffff",
      foreground: "#000000",
      card: "#f2f2f2",
      "card-foreground": "#000000",
      popover: "#e6e6e6",
      "popover-foreground": "#000000",
      primary: accent,
      "primary-foreground": onAccent,
      secondary: "#f2f2f2",
      "secondary-foreground": "#000000",
      muted: "#e2e2e2",
      "muted-foreground": "#0000009e",
      accent,
      "accent-foreground": onAccent,
      destructive: "#e51400",
      border: "#00000033",
      input: "#000000",
      ring: accent,
      "chart-1": accent,
      "chart-2": "#008a00",
      "chart-3": "#fa6800",
      "chart-4": "#6a00ff",
      "chart-5": "#d80073",
      sidebar: "#e6e6e6",
      "sidebar-foreground": "#000000",
      "sidebar-primary": accent,
      "sidebar-primary-foreground": onAccent,
      "sidebar-accent": "#f2f2f2",
      "sidebar-accent-foreground": "#000000",
      "sidebar-border": "#00000033",
      "sidebar-ring": accent,
      surface: "#f2f2f2",
      inset: "#e2e2e2",
      chrome: "#e6e6e6",
      subtle: "#0000009e",
      dim: "#00000057",
      disabled: "#00000066",
      "contrast-bg": "#000000",
      "contrast-fg": "#ffffff",
      "wp-accent": accent,
      "wp-accent-dark": accentDark,
      "wp-accent-light": accentLight,
      "on-accent": onAccent,
      "control-border": "#000000",
      "input-bg": "#ffffff",
      "input-idle": "#00000014",
      "input-idle-border": "#0000009e",
      "input-fg": "#000000",
      danger: "#e51400",
      warning: "#f09609",
      success: "#339933",
      info: "#1ba1e2",
      scrim: "#ffffffb8",
    };
  }

  return {
    background: "#000000",
    foreground: "#ffffff",
    card: "#1a1a1a",
    "card-foreground": "#ffffff",
    popover: "#1f1f1f",
    "popover-foreground": "#ffffff",
    primary: accent,
    "primary-foreground": onAccent,
    secondary: "#1a1a1a",
    "secondary-foreground": "#ffffff",
    muted: "#282828",
    "muted-foreground": "#ffffffad",
    accent,
    "accent-foreground": onAccent,
    destructive: "#e51400",
    border: "#ffffff38",
    input: "#ffffff",
    ring: accent,
    "chart-1": accent,
    "chart-2": "#60a917",
    "chart-3": "#fa6800",
    "chart-4": "#aa00ff",
    "chart-5": "#f0a30a",
    sidebar: "#1f1f1f",
    "sidebar-foreground": "#ffffff",
    "sidebar-primary": accent,
    "sidebar-primary-foreground": onAccent,
    "sidebar-accent": "#1a1a1a",
    "sidebar-accent-foreground": "#ffffff",
    "sidebar-border": "#ffffff38",
    "sidebar-ring": accent,
    surface: "#1a1a1a",
    inset: "#282828",
    chrome: "#1f1f1f",
    subtle: "#ffffffad",
    dim: "#ffffff5c",
    disabled: "#ffffff66",
    "contrast-bg": "#ffffff",
    "contrast-fg": "#000000",
    "wp-accent": accent,
    "wp-accent-dark": accentDark,
    "wp-accent-light": accentLight,
    "on-accent": onAccent,
    "control-border": "#ffffff",
    "input-bg": "#ffffff",
    "input-idle": "#ffffffd6",
    "input-idle-border": "#00000000",
    "input-fg": "#000000",
    danger: "#e51400",
    warning: "#f09609",
    success: "#339933",
    info: "#1ba1e2",
    scrim: "#000000ad",
  };
}

/** Generates themes/wpui.json matching Theme::theme_json in src/theme.rs. */
export function generateThemeJson(accentHex: string): string {
  const payload = {
    name: "Windows Phone UI",
    cssVars: {
      theme: {
        radius: "0rem",
        "font-sans": FONT_BODY,
        "font-mono": FONT_MONO,
      },
      light: buildPalette("light", accentHex),
      dark: buildPalette("dark", accentHex),
    },
  };
  return JSON.stringify(payload, null, 2);
}

export function generateRustSnippet(mode: ThemeMode, accent: AccentState): string {
  const modeEnum = mode === "dark" ? "ThemeMode::Dark" : "ThemeMode::Light";
  if (accent.source === "wp8" && accent.enumVariant) {
    return `use nsh_wpui::{self as wp, ThemeMode, WpAccent};

#[component]
pub fn App() -> impl IntoElement {
    wp::init_with(${modeEnum}, WpAccent::${accent.enumVariant});

    wp::wp_shell()
        .safe_area(true)
        .child(/* ... */)
}`;
  }
  if (accent.source === "wp7" && accent.enumVariant) {
    return `use nsh_wpui::{Theme, ThemeMode, Wp7Accent};

#[component]
pub fn App() -> impl IntoElement {
    Theme::with_wp7_accent(${modeEnum}, Wp7Accent::${accent.enumVariant}).apply();

    nsh_wpui::wp_shell()
        .safe_area(true)
        .child(/* ... */)
}`;
  }
  return `use nsh_wpui::{Theme, ThemeMode};

#[component]
pub fn App() -> impl IntoElement {
    Theme::with_accent_hex(${modeEnum}, "${accent.hex}")
        .expect("valid hex accent")
        .apply();

    nsh_wpui::wp_shell()
        .safe_area(true)
        .child(/* ... */)
}`;
}

export function generateTsxSnippet(mode: ThemeMode, accent: AccentState): string {
  if (accent.source === "wp8") {
    return `import { mount } from "nsh";
import { WpShell, WpTheme } from "nsh-wpui";

export function App() {
  WpTheme.applyTheme("${mode}", "${accent.name}");

  return <WpShell safeArea>{/* ... */}</WpShell>;
}

mount(() => <App />);`;
  }
  return `import { mount } from "nsh";
import { WpShell, WpTheme } from "nsh-wpui";

export function App() {
  WpTheme.setMode("${mode}");
  WpTheme.setCustomAccent("${accent.hex}");

  return <WpShell safeArea>{/* ... */}</WpShell>;
}

mount(() => <App />);`;
}

export function applyThemeToDocument(mode: ThemeMode, accentHex: string): void {
  const root = document.documentElement;
  const normalized = normalizeHex(accentHex) ?? "#1BA1E2";
  root.setAttribute("data-theme", mode);
  root.style.setProperty("--wp-accent", normalized);
  root.style.setProperty("--wp-accent-dark", deriveAccentDark(normalized));
  root.style.setProperty("--wp-accent-light", deriveAccentLight(normalized));
  root.style.setProperty("--wp-on-accent", onAccentFor(normalized));
}
