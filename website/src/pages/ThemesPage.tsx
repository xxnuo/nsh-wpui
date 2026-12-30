import { useEffect, useMemo, useState } from "react";
import { DualCodeBlock, type CodeTab } from "../components/CodeBlock";
import { AppBarCircleGlyph } from "../components/Icons";
import type { UiStrings } from "../i18n";
import {
  type AccentState,
  contrastRatio,
  deriveAccentDark,
  deriveAccentLight,
  generateRustSnippet,
  generateThemeJson,
  generateTsxSnippet,
  normalizeHex,
  onAccentFor,
  type ThemeMode,
  WP7_ACCENTS,
  WP8_ACCENTS,
} from "../theme";

interface ThemesPageProps {
  mode: ThemeMode;
  onModeChange: (mode: ThemeMode) => void;
  accent: AccentState;
  onAccentChange: (accent: AccentState) => void;
  strings: UiStrings;
}

export function ThemesPage({
  mode,
  onModeChange,
  accent,
  onAccentChange,
  strings,
}: ThemesPageProps) {
  const [hexDraft, setHexDraft] = useState(accent.hex);
  const [hexError, setHexError] = useState(false);

  useEffect(() => {
    setHexDraft(accent.hex);
    setHexError(false);
  }, [accent.hex]);
  const [pivotTab, setPivotTab] = useState<"controls" | "tiles" | "appbar">("controls");
  const [wifiOn, setWifiOn] = useState(true);
  const [btOn, setBtOn] = useState(false);
  const [deviceName, setDeviceName] = useState("Lumia 930");
  const [exportTab, setExportTab] = useState("json");

  const bgHex = mode === "dark" ? "#000000" : "#FFFFFF";
  const fgHex = mode === "dark" ? "#FFFFFF" : "#000000";
  const onAccentHex = onAccentFor(accent.hex);
  const accentDarkHex = deriveAccentDark(accent.hex);
  const accentLightHex = deriveAccentLight(accent.hex);
  const contrastOnAccent = contrastRatio(onAccentHex, accent.hex);
  const contrastVsBg = contrastRatio(accent.hex, bgHex);

  const exportTabs: CodeTab[] = useMemo(
    () => [
      {
        id: "json",
        label: "themes/wpui.json",
        lang: "json",
        code: generateThemeJson(accent.hex),
      },
      {
        id: "rust",
        label: "RUST",
        lang: "rust",
        code: generateRustSnippet(mode, accent),
      },
      {
        id: "tsx",
        label: "TSX",
        lang: "tsx",
        code: generateTsxSnippet(mode, accent),
      },
    ],
    [mode, accent],
  );

  const applyCustomHex = () => {
    const normalized = normalizeHex(hexDraft);
    if (!normalized) {
      setHexError(true);
      return;
    }
    setHexError(false);
    setHexDraft(normalized);
    onAccentChange({
      source: "custom",
      name: normalized.toLowerCase(),
      hex: normalized,
    });
  };

  return (
    <div className="themes-page">
      <header className="themes-header">
        <div>
          <div className="kicker">{strings.themesKicker}</div>
          <h1 className="page-title">{strings.themesTitle}</h1>
          <p className="section-lead">{strings.themesLead}</p>
        </div>
        <div className="segmented-controls" role="group" aria-label="Theme mode">
          <button
            type="button"
            className={`seg-btn ${mode === "dark" ? "is-active" : ""}`}
            onClick={() => onModeChange("dark")}
          >
            {strings.themeDark} (#000000)
          </button>
          <button
            type="button"
            className={`seg-btn ${mode === "light" ? "is-active" : ""}`}
            onClick={() => onModeChange("light")}
          >
            {strings.themeLight} (#FFFFFF)
          </button>
        </div>
      </header>

      <div className="themes-grid">
        <section className="themes-panel">
          <div className="panel-group">
            <div className="docs-nav-heading">{strings.wp8Accents}</div>
            <div className="swatch-grid">
              {WP8_ACCENTS.map((preset) => {
                const isActive = accent.source === "wp8" && accent.name === preset.name;
                return (
                  <button
                    key={preset.name}
                    type="button"
                    className={`swatch-tile ${isActive ? "is-active" : ""}`}
                    onClick={() => {
                      setHexDraft(preset.hex);
                      setHexError(false);
                      onAccentChange({
                        source: "wp8",
                        name: preset.name,
                        hex: preset.hex,
                        enumVariant: preset.enumVariant,
                      });
                    }}
                    style={{ backgroundColor: preset.hex, color: onAccentFor(preset.hex) }}
                  >
                    <span className="swatch-name">{preset.label}</span>
                    <span className="swatch-hex">{preset.hex}</span>
                  </button>
                );
              })}
            </div>
          </div>

          <div className="panel-group">
            <div className="docs-nav-heading">{strings.wp7Accents}</div>
            <div className="swatch-grid is-compact">
              {WP7_ACCENTS.map((preset) => {
                const isActive = accent.source === "wp7" && accent.name === preset.name;
                return (
                  <button
                    key={preset.name}
                    type="button"
                    className={`swatch-tile ${isActive ? "is-active" : ""}`}
                    onClick={() => {
                      setHexDraft(preset.hex);
                      setHexError(false);
                      onAccentChange({
                        source: "wp7",
                        name: preset.name,
                        hex: preset.hex,
                        enumVariant: preset.enumVariant,
                      });
                    }}
                    style={{ backgroundColor: preset.hex, color: onAccentFor(preset.hex) }}
                  >
                    <span className="swatch-name">{preset.label}</span>
                    <span className="swatch-hex">{preset.hex}</span>
                  </button>
                );
              })}
            </div>
          </div>

          <div className="panel-group">
            <div className="docs-nav-heading">{strings.customHex}</div>
            <div className="custom-hex-row">
              <input
                type="color"
                value={normalizeHex(hexDraft) ?? accent.hex}
                onChange={(e) => {
                  const upper = e.target.value.toUpperCase();
                  setHexDraft(upper);
                  setHexError(false);
                  onAccentChange({
                    source: "custom",
                    name: upper.toLowerCase(),
                    hex: upper,
                  });
                }}
                className="custom-color-input"
                aria-label={strings.customHex}
              />
              <input
                type="text"
                value={hexDraft}
                onChange={(e) => {
                  setHexDraft(e.target.value);
                  setHexError(false);
                }}
                onKeyDown={(e) => {
                  if (e.key === "Enter") applyCustomHex();
                }}
                placeholder="#1BA1E2"
                className={`docs-filter-input ${hexError ? "is-error" : ""}`}
              />
              <button type="button" className="metro-btn is-primary" onClick={applyCustomHex}>
                {strings.apply}
              </button>
            </div>
            {hexError && <div className="hex-error">{strings.invalidHex}</div>}
          </div>

          <div className="panel-group">
            <div className="docs-nav-heading">{strings.themesContrast}</div>
            <div className="contrast-grid">
              <div className="contrast-card">
                <span className="contrast-label">{strings.themesActiveMode}</span>
                <span className="contrast-val">
                  {mode.toUpperCase()} ({bgHex})
                </span>
              </div>
              <div className="contrast-card">
                <span className="contrast-label">{strings.themesActiveAccent}</span>
                <span className="contrast-val">
                  {accent.name} ({accent.hex})
                </span>
              </div>
              <div className="contrast-card">
                <span className="contrast-label">{strings.themesOnAccentContrast}</span>
                <span className="contrast-val">
                  {contrastOnAccent.toFixed(2)}:1 ({onAccentHex})
                </span>
              </div>
              <div className="contrast-card">
                <span className="contrast-label">{strings.themesVsBg}</span>
                <span className="contrast-val">
                  {contrastVsBg.toFixed(2)}:1 ({fgHex})
                </span>
              </div>
            </div>
            <div className="derived-row">
              <div
                className="derived-chip"
                style={{ backgroundColor: accentDarkHex, color: onAccentFor(accentDarkHex) }}
              >
                <span>accent-dark</span>
                <span>{accentDarkHex.toUpperCase()}</span>
              </div>
              <div
                className="derived-chip"
                style={{ backgroundColor: accent.hex, color: onAccentHex }}
              >
                <span>wp-accent</span>
                <span>{accent.hex}</span>
              </div>
              <div
                className="derived-chip"
                style={{ backgroundColor: accentLightHex, color: onAccentFor(accentLightHex) }}
              >
                <span>accent-light</span>
                <span>{accentLightHex.toUpperCase()}</span>
              </div>
            </div>
            <div className="wp-semantic-grid">
              <div className="wp-semantic-chip" style={{ backgroundColor: "#E51400" }}>
                <span>danger</span>
                <span>#E51400</span>
              </div>
              <div
                className="wp-semantic-chip"
                style={{ backgroundColor: "#F09609", color: "#000000" }}
              >
                <span>warning</span>
                <span>#F09609</span>
              </div>
              <div className="wp-semantic-chip" style={{ backgroundColor: "#339933" }}>
                <span>success</span>
                <span>#339933</span>
              </div>
              <div className="wp-semantic-chip" style={{ backgroundColor: "#1BA1E2" }}>
                <span>info</span>
                <span>#1BA1E2</span>
              </div>
            </div>
          </div>
        </section>

        <section className="themes-preview-col">
          <div className="docs-nav-heading">{strings.themesPreview}</div>
          <div className="wp-mock-phone">
            <div className="wp-mock-status">
              <span>12:48</span>
              <span>LTE · 92%</span>
            </div>
            <div className="wp-mock-body">
              <div className="kicker">WINDOWS PHONE 7/8 · METRO UI</div>
              <div className="wp-mock-pivot" role="tablist">
                {(["controls", "tiles", "appbar"] as const).map((tab) => (
                  <button
                    key={tab}
                    type="button"
                    role="tab"
                    aria-selected={pivotTab === tab}
                    className={`wp-pivot-tab ${pivotTab === tab ? "is-active" : ""}`}
                    onClick={() => setPivotTab(tab)}
                  >
                    {tab}
                  </button>
                ))}
              </div>

              {pivotTab === "controls" && (
                <div className="wp-mock-stack">
                  <button
                    type="button"
                    className="wp-toggle-row"
                    onClick={() => setWifiOn((v) => !v)}
                    aria-pressed={wifiOn}
                  >
                    <div>
                      <div className="wp-toggle-header">Wi-Fi</div>
                      <div className="wp-toggle-state">{wifiOn ? "On" : "Off"}</div>
                    </div>
                    <div className={`wp-toggle-track ${wifiOn ? "is-on" : ""}`}>
                      <span className="wp-toggle-thumb" />
                    </div>
                  </button>

                  <button
                    type="button"
                    className="wp-toggle-row"
                    onClick={() => setBtOn((v) => !v)}
                    aria-pressed={btOn}
                  >
                    <div>
                      <div className="wp-toggle-header">Bluetooth</div>
                      <div className="wp-toggle-state">{btOn ? "On" : "Off"}</div>
                    </div>
                    <div className={`wp-toggle-track ${btOn ? "is-on" : ""}`}>
                      <span className="wp-toggle-thumb" />
                    </div>
                  </button>

                  <div className="wp-mock-field">
                    <label className="wp-mock-field-label" htmlFor="wp-mock-device-name">
                      device name
                    </label>
                    <input
                      id="wp-mock-device-name"
                      type="text"
                      className="wp-mock-input"
                      value={deviceName}
                      onChange={(e) => setDeviceName(e.target.value)}
                      placeholder="enter device name"
                    />
                  </div>

                  <div className="wp-mock-buttons">
                    <button type="button" className="metro-btn is-primary">
                      save
                    </button>
                    <button type="button" className="metro-btn">
                      cancel
                    </button>
                    <button type="button" className="metro-btn" disabled>
                      disabled
                    </button>
                  </div>
                </div>
              )}

              {pivotTab === "tiles" && (
                <div className="wp-mock-tiles">
                  <div className="wp-mini-tile is-accent">
                    <span className="wp-mini-count">7</span>
                    <span className="wp-mini-label">Mail</span>
                  </div>
                  <div className="wp-mini-tile is-accent">
                    <span className="wp-mini-count">12</span>
                    <span className="wp-mini-label">Messages</span>
                  </div>
                  <div className="wp-mini-tile is-accent is-wide">
                    <span className="wp-mini-sub">Lumia Studio · {accent.name}</span>
                    <span className="wp-mini-label">Calendar</span>
                  </div>
                </div>
              )}

              {pivotTab === "appbar" && (
                <div className="wp-mock-stack">
                  <p className="wp-mock-note">
                    Authentic 2px stroke ApplicationBar buttons paired with semantic surface chrome.
                  </p>
                  <div className="wp-mock-bar-inline">
                    <AppBarCircleGlyph kind="save" />
                    <AppBarCircleGlyph kind="theme" />
                    <AppBarCircleGlyph kind="lock" />
                    <AppBarCircleGlyph kind="search" />
                  </div>
                </div>
              )}
            </div>

            <div className="wp-mock-appbar">
              <div className="wp-appbar-icons">
                <span className="wp-appbar-btn">
                  <AppBarCircleGlyph kind="save" />
                </span>
                <span className="wp-appbar-btn">
                  <AppBarCircleGlyph kind="theme" />
                </span>
                <span className="wp-appbar-btn">
                  <AppBarCircleGlyph kind="lock" />
                </span>
              </div>
              <span className="wp-appbar-dots" aria-hidden="true">
                ...
              </span>
            </div>
          </div>
        </section>
      </div>

      <section className="metro-section">
        <h2 className="section-heading">{strings.themesExport}</h2>
        <DualCodeBlock
          tabs={exportTabs}
          strings={strings}
          preferredTab={exportTab}
          onSelectTab={setExportTab}
        />
      </section>
    </div>
  );
}
