import { useState } from "react";
import { GalleryFrame } from "../components/GalleryFrame";
import { ExternalIcon } from "../components/Icons";
import type { UiStrings } from "../i18n";
import { BASE_URL } from "../router";

interface GalleryPageProps {
  strings: UiStrings;
  category?: string;
}

type StudioPreset = "phone" | "landscape" | "fill";

export function GalleryPage({ strings, category }: GalleryPageProps) {
  const [preset, setPreset] = useState<StudioPreset>("phone");
  const rawUrl = `${BASE_URL}gallery/index.html`;

  const shortcuts = [
    { keys: "Alt+Left / Alt+Right", desc: strings.shortcutBackForward },
    { keys: "Ctrl+T", desc: strings.shortcutTheme },
    { keys: "Ctrl+L", desc: strings.shortcutLang },
    { keys: "Ctrl+G", desc: strings.shortcutGrid },
    { keys: "Esc", desc: strings.shortcutEsc },
  ];

  return (
    <div className="studio-page">
      <div className="studio-header">
        <div>
          <div className="kicker">{strings.galleryKicker}</div>
          <h1 className="page-title">{strings.galleryHeading}</h1>
        </div>
        <div className="studio-toolbar">
          <div className="segmented-controls" role="group" aria-label="Viewport presets">
            <button
              type="button"
              className={`seg-btn ${preset === "phone" ? "is-active" : ""}`}
              onClick={() => setPreset("phone")}
            >
              {strings.viewportPhone}
            </button>
            <button
              type="button"
              className={`seg-btn ${preset === "landscape" ? "is-active" : ""}`}
              onClick={() => setPreset("landscape")}
            >
              {strings.viewportLandscape}
            </button>
            <button
              type="button"
              className={`seg-btn ${preset === "fill" ? "is-active" : ""}`}
              onClick={() => setPreset("fill")}
            >
              {strings.viewportFill}
            </button>
          </div>
          <a
            href={rawUrl}
            target="_blank"
            rel="noopener noreferrer"
            className="metro-btn"
          >
            <span>{strings.openRawGallery}</span>
            <ExternalIcon size={13} />
          </a>
        </div>
      </div>

      <div className={`studio-stage ${preset === "fill" ? "is-fill" : ""}`}>
        {preset === "phone" && (
          <GalleryFrame
            strings={strings}
            width={420}
            height={820}
            lumiaBezel
            category={category}
          />
        )}
        {preset === "landscape" && (
          <GalleryFrame
            strings={strings}
            width={820}
            height={420}
            category={category}
          />
        )}
        {preset === "fill" && (
          <GalleryFrame
            strings={strings}
            width="100%"
            height="calc(100vh - 210px)"
            category={category}
          />
        )}
      </div>

      <section className="shortcuts-strip">
        <div className="kicker">{strings.shortcutsTitle}</div>
        <div className="shortcuts-grid">
          {shortcuts.map((s) => (
            <div key={s.keys} className="shortcut-item">
              <span className="kbd">{s.keys}</span>
              <span className="shortcut-desc">{s.desc}</span>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
