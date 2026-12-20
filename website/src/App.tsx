import { useEffect, useMemo, useRef, useState } from "react";
import { CloseIcon, MenuIcon, MoonIcon, SearchIcon, SunIcon } from "./components/Icons";
import { SearchModal } from "./components/SearchModal";
import { getStrings, type Locale } from "./i18n";
import { DocsPage } from "./pages/DocsPage";
import { GalleryPage } from "./pages/GalleryPage";
import { HomePage } from "./pages/HomePage";
import { ThemesPage } from "./pages/ThemesPage";
import { BASE_URL, navigate, parseRoute, type Route, routeHref } from "./router";
import {
  type AccentState,
  applyThemeToDocument,
  DEFAULT_ACCENT,
  onAccentFor,
  type ThemeMode,
  WP8_ACCENTS,
} from "./theme";

const STORAGE_MODE = "nsh-wpui:mode";
const STORAGE_ACCENT = "nsh-wpui:accent";
const STORAGE_LOCALE = "nsh-wpui:locale";
const STORAGE_CODE_LANG = "nsh-wpui:code-lang";

function readInitialMode(): ThemeMode {
  try {
    const saved = localStorage.getItem(STORAGE_MODE);
    return saved === "light" ? "light" : "dark";
  } catch {
    return "dark";
  }
}

function readInitialAccent(): AccentState {
  try {
    const raw = localStorage.getItem(STORAGE_ACCENT);
    if (raw) {
      const parsed = JSON.parse(raw) as AccentState;
      if (parsed && typeof parsed.hex === "string" && typeof parsed.name === "string") {
        return parsed;
      }
    }
  } catch {
    // ignore storage errors
  }
  return {
    source: "wp8",
    name: DEFAULT_ACCENT.name,
    hex: DEFAULT_ACCENT.hex,
    enumVariant: DEFAULT_ACCENT.enumVariant,
  };
}

function readInitialLocale(): Locale {
  try {
    const saved = localStorage.getItem(STORAGE_LOCALE);
    if (saved === "zh" || saved === "en") return saved;
  } catch {
    // ignore
  }
  return navigator.language.toLowerCase().startsWith("zh") ? "zh" : "en";
}

function readInitialCodeLang(): string {
  try {
    const saved = localStorage.getItem(STORAGE_CODE_LANG);
    return saved === "tsx" ? "tsx" : "rust";
  } catch {
    return "rust";
  }
}

export function App() {
  const [route, setRoute] = useState<Route>(() =>
    parseRoute(window.location.pathname, window.location.search),
  );
  const [mode, setMode] = useState<ThemeMode>(readInitialMode);
  const [accent, setAccent] = useState<AccentState>(readInitialAccent);
  const [locale, setLocale] = useState<Locale>(readInitialLocale);
  const [preferredCodeLang, setPreferredCodeLang] = useState<string>(readInitialCodeLang);
  const [searchOpen, setSearchOpen] = useState(false);
  const [swatchOpen, setSwatchOpen] = useState(false);
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false);

  const swatchRef = useRef<HTMLDivElement>(null);
  const strings = useMemo(() => getStrings(locale), [locale]);

  useEffect(() => {
    applyThemeToDocument(mode, accent.hex);
    try {
      localStorage.setItem(STORAGE_MODE, mode);
      localStorage.setItem(STORAGE_ACCENT, JSON.stringify(accent));
    } catch {
      // ignore
    }
  }, [mode, accent]);

  useEffect(() => {
    document.documentElement.lang = locale;
    try {
      localStorage.setItem(STORAGE_LOCALE, locale);
    } catch {
      // ignore
    }
  }, [locale]);

  useEffect(() => {
    try {
      localStorage.setItem(STORAGE_CODE_LANG, preferredCodeLang);
    } catch {
      // ignore
    }
  }, [preferredCodeLang]);

  useEffect(() => {
    const onPopState = () => {
      setRoute(parseRoute(window.location.pathname, window.location.search));
      setMobileMenuOpen(false);
    };
    window.addEventListener("popstate", onPopState);
    return () => window.removeEventListener("popstate", onPopState);
  }, []);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setSearchOpen((prev) => !prev);
        return;
      }
      if (e.key === "Escape") {
        setSwatchOpen(false);
        setSearchOpen(false);
        setMobileMenuOpen(false);
        return;
      }
      const target = e.target as HTMLElement | null;
      const isEditable =
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.tagName === "SELECT" ||
          target.isContentEditable);
      if (!isEditable && !e.ctrlKey && !e.metaKey && !e.altKey && e.key === "/") {
        e.preventDefault();
        setSearchOpen(true);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  useEffect(() => {
    if (!swatchOpen) return;
    const onClickOutside = (e: MouseEvent) => {
      if (swatchRef.current && !swatchRef.current.contains(e.target as Node)) {
        setSwatchOpen(false);
      }
    };
    window.addEventListener("mousedown", onClickOutside);
    return () => window.removeEventListener("mousedown", onClickOutside);
  }, [swatchOpen]);

  const navItems: Array<{ label: string; target: Route; key: Route["name"] }> = [
    { label: strings.navHome, target: { name: "home" }, key: "home" },
    { label: strings.navGallery, target: { name: "gallery" }, key: "gallery" },
    { label: strings.navDocs, target: { name: "docs" }, key: "docs" },
    { label: strings.navThemes, target: { name: "themes" }, key: "themes" },
  ];

  return (
    <div className="site-shell">
      <header className="top-bar">
        <div className="top-bar-inner">
          <div className="top-bar-left">
            <a
              href={routeHref({ name: "home" })}
              className="brand"
              onClick={(e) => {
                e.preventDefault();
                navigate({ name: "home" });
              }}
            >
              <span className="brand-square" aria-hidden="true" />
              <span className="brand-name">nsh-wpui</span>
            </a>

            <nav className="top-nav" aria-label="Primary">
              {navItems.map((item) => (
                <a
                  key={item.key}
                  href={routeHref(item.target)}
                  className={`nav-link ${route.name === item.key ? "is-active" : ""}`}
                  onClick={(e) => {
                    e.preventDefault();
                    navigate(item.target);
                  }}
                >
                  {item.label}
                </a>
              ))}
            </nav>
          </div>

          <div className="top-bar-right">
            <button
              type="button"
              className="search-trigger"
              onClick={() => setSearchOpen(true)}
              aria-label={strings.searchTrigger}
            >
              <SearchIcon size={14} />
              <span className="search-trigger-label">{strings.searchTrigger}</span>
              <span className="search-trigger-kbd">Ctrl+K</span>
            </button>

            <div className="swatch-picker" ref={swatchRef}>
              <button
                type="button"
                className="icon-btn swatch-trigger"
                onClick={() => setSwatchOpen((prev) => !prev)}
                aria-label={strings.accentPickerTitle}
                aria-expanded={swatchOpen}
                title={`${strings.accentPickerTitle}: ${accent.name}`}
              >
                <span
                  className="swatch-dot"
                  style={{ backgroundColor: accent.hex }}
                />
              </button>

              {swatchOpen && (
                <div className="swatch-popover" role="menu" aria-label={strings.accentPickerTitle}>
                  <div className="docs-nav-heading">{strings.accentPickerTitle}</div>
                  <div className="swatch-popover-grid">
                    {WP8_ACCENTS.map((preset) => {
                      const isActive =
                        accent.source === "wp8" && accent.name === preset.name;
                      return (
                        <button
                          key={preset.name}
                          type="button"
                          className={`swatch-mini ${isActive ? "is-active" : ""}`}
                          style={{
                            backgroundColor: preset.hex,
                            color: onAccentFor(preset.hex),
                          }}
                          title={`${preset.label} (${preset.hex})`}
                          aria-label={`${preset.label} (${preset.hex})`}
                          onClick={() => {
                            setAccent({
                              source: "wp8",
                              name: preset.name,
                              hex: preset.hex,
                              enumVariant: preset.enumVariant,
                            });
                            setSwatchOpen(false);
                          }}
                        />
                      );
                    })}
                  </div>
                  <button
                    type="button"
                    className="swatch-studio-link"
                    onClick={() => {
                      setSwatchOpen(false);
                      navigate({ name: "themes" });
                    }}
                  >
                    {strings.ctaThemes}
                  </button>
                </div>
              )}
            </div>

            <button
              type="button"
              className="icon-btn"
              onClick={() => setMode((m) => (m === "dark" ? "light" : "dark"))}
              aria-label={mode === "dark" ? strings.themeLight : strings.themeDark}
              title={mode === "dark" ? strings.themeLight : strings.themeDark}
            >
              {mode === "dark" ? <SunIcon size={16} /> : <MoonIcon size={16} />}
            </button>

            <button
              type="button"
              className="lang-btn"
              onClick={() => setLocale((l) => (l === "en" ? "zh" : "en"))}
              aria-label="Switch language"
            >
              {locale === "en" ? "中文" : "EN"}
            </button>

            <button
              type="button"
              className="icon-btn mobile-menu-btn"
              onClick={() => setMobileMenuOpen((prev) => !prev)}
              aria-label="Toggle navigation"
            >
              {mobileMenuOpen ? <CloseIcon size={18} /> : <MenuIcon size={18} />}
            </button>
          </div>
        </div>

        {mobileMenuOpen && (
          <nav className="mobile-nav" aria-label="Mobile navigation">
            {navItems.map((item) => (
              <a
                key={item.key}
                href={routeHref(item.target)}
                className={`mobile-nav-link ${route.name === item.key ? "is-active" : ""}`}
                onClick={(e) => {
                  e.preventDefault();
                  navigate(item.target);
                }}
              >
                {item.label}
              </a>
            ))}
          </nav>
        )}
      </header>

      <div className="site-content">
        {route.name === "home" && <HomePage strings={strings} />}
        {route.name === "gallery" && (
          <GalleryPage strings={strings} category={route.category} />
        )}
        {route.name === "docs" && (
          <DocsPage
            section={route.section}
            slug={route.slug}
            locale={locale}
            strings={strings}
            preferredCodeLang={preferredCodeLang}
            onPreferredCodeLangChange={setPreferredCodeLang}
          />
        )}
        {route.name === "themes" && (
          <ThemesPage
            mode={mode}
            onModeChange={setMode}
            accent={accent}
            onAccentChange={setAccent}
            strings={strings}
          />
        )}
      </div>

      <footer className="site-footer">
        <div className="site-footer-inner">
          <div className="footer-left">
            <span className="footer-brand">nsh-wpui</span>
            <span className="footer-meta">{strings.footerMeta}</span>
          </div>
          <div className="footer-links">
            <a href={`${BASE_URL}llms.txt`} target="_blank" rel="noopener noreferrer">
              {strings.llmsIndex}
            </a>
            <a href={`${BASE_URL}llms-full.txt`} target="_blank" rel="noopener noreferrer">
              llms-full.txt
            </a>
            <a
              href="https://github.com/xxnuo/nsh-wpui"
              target="_blank"
              rel="noopener noreferrer"
            >
              GitHub
            </a>
          </div>
        </div>
      </footer>

      <SearchModal
        open={searchOpen}
        onClose={() => setSearchOpen(false)}
        locale={locale}
        strings={strings}
      />
    </div>
  );
}
