import { useState } from "react";
import { CodeBlock } from "../components/CodeBlock";
import { GalleryFrame } from "../components/GalleryFrame";
import { ExternalIcon, TileGlyph } from "../components/Icons";
import type { UiStrings } from "../i18n";
import { BASE_URL, navigate } from "../router";

interface HomePageProps {
  strings: UiStrings;
}

const CARGO_SNIPPET = `[dependencies]
nsh-wpui = { git = "https://github.com/xxnuo/nsh-wpui" }
nsh-core = "0.12.0"`;

const NSH_SNIPPET = `nsh add github:xxnuo/nsh-wpui`;

type HomeViewport = "phone" | "tablet";

export function HomePage({ strings }: HomePageProps) {
  const [viewport, setViewport] = useState<HomeViewport>("phone");

  return (
    <div className="home-page">
      <section className="panorama-hero">
        <div className="panorama-main">
          <div className="kicker">{strings.heroKicker}</div>
          <h1 className="hero-title">{strings.heroTitle}</h1>
          <p className="hero-lead">{strings.heroLead}</p>
          <div className="hero-actions">
            <button
              type="button"
              className="metro-btn is-primary"
              onClick={() => navigate({ name: "gallery" })}
            >
              {strings.ctaGallery}
            </button>
            <button
              type="button"
              className="metro-btn"
              onClick={() => navigate({ name: "docs" })}
            >
              {strings.ctaDocs}
            </button>
            <button
              type="button"
              className="metro-btn"
              onClick={() => navigate({ name: "themes" })}
            >
              {strings.ctaThemes}
            </button>
            <a
              className="metro-btn"
              href="https://github.com/xxnuo/nsh-wpui"
              target="_blank"
              rel="noopener noreferrer"
            >
              <span>{strings.ctaGithub}</span>
              <ExternalIcon size={13} />
            </a>
          </div>
        </div>
        <div className="panorama-peek" aria-hidden="true">
          <div className="panorama-peek-title">{strings.peekTitle}</div>
          <div className="panorama-peek-stat">
            <span className="stat-num">53</span>
            <span className="stat-label">{strings.peekControlFamilies}</span>
          </div>
          <div className="panorama-peek-stat">
            <span className="stat-num">21</span>
            <span className="stat-label">{strings.peekBuiltinApps}</span>
          </div>
          <div className="panorama-peek-stat">
            <span className="stat-num">1,263</span>
            <span className="stat-label">{strings.peekIcons}</span>
          </div>
          <div className="panorama-peek-stat">
            <span className="stat-num">20</span>
            <span className="stat-label">{strings.peekAccents}</span>
          </div>
        </div>
      </section>

      <section className="metro-section">
        <h2 className="section-heading">{strings.featuresTitle}</h2>
        <div className="live-tile-grid">
          <button
            type="button"
            className="live-tile is-accent is-wide"
            onClick={() => navigate({ name: "docs" })}
          >
            <div className="live-tile-top">
              <TileGlyph kind="docs" size={30} />
              <span className="live-tile-count">42</span>
            </div>
            <div className="live-tile-copy">
              <div className="live-tile-title">{strings.tileDocs}</div>
              <div className="live-tile-desc">{strings.tileDocsDesc}</div>
            </div>
          </button>

          <button
            type="button"
            className="live-tile is-surface"
            onClick={() => navigate({ name: "gallery" })}
          >
            <div className="live-tile-top">
              <TileGlyph kind="components" size={28} />
              <span className="live-tile-count">53</span>
            </div>
            <div className="live-tile-copy">
              <div className="live-tile-title">{strings.tileCatalog}</div>
              <div className="live-tile-desc">{strings.tileCatalogDesc}</div>
            </div>
          </button>

          <button
            type="button"
            className="live-tile is-surface"
            onClick={() => navigate({ name: "themes" })}
          >
            <div className="live-tile-top">
              <TileGlyph kind="themes" size={28} />
              <span className="live-tile-count">30</span>
            </div>
            <div className="live-tile-copy">
              <div className="live-tile-title">{strings.tileThemes}</div>
              <div className="live-tile-desc">{strings.tileThemesDesc}</div>
            </div>
          </button>

          <button
            type="button"
            className="live-tile is-surface is-wide"
            onClick={() => navigate({ name: "gallery", category: "os" })}
          >
            <div className="live-tile-top">
              <TileGlyph kind="os" size={30} />
              <span className="live-tile-count">21</span>
            </div>
            <div className="live-tile-copy">
              <div className="live-tile-title">{strings.tileOs}</div>
              <div className="live-tile-desc">{strings.tileOsDesc}</div>
            </div>
          </button>

          <button
            type="button"
            className="live-tile is-surface"
            onClick={() => navigate({ name: "docs", section: "guides", slug: "i18n" })}
          >
            <div className="live-tile-top">
              <TileGlyph kind="i18n" size={28} />
              <span className="live-tile-badge">EN / 中文</span>
            </div>
            <div className="live-tile-copy">
              <div className="live-tile-title">{strings.tileI18n}</div>
              <div className="live-tile-desc">{strings.tileI18nDesc}</div>
            </div>
          </button>

          <a
            className="live-tile is-accent"
            href={`${BASE_URL}llms.txt`}
            target="_blank"
            rel="noopener noreferrer"
          >
            <div className="live-tile-top">
              <TileGlyph kind="llms" size={28} />
              <ExternalIcon size={16} />
            </div>
            <div className="live-tile-copy">
              <div className="live-tile-title">{strings.tileLlms}</div>
              <div className="live-tile-desc">{strings.tileLlmsDesc}</div>
            </div>
          </a>
        </div>
      </section>

      <section className="metro-section">
        <h2 className="section-heading">{strings.installTitle}</h2>
        <p className="section-lead">{strings.installLead}</p>
        <div className="install-grid">
          <CodeBlock code={NSH_SNIPPET} lang="sh" label="TSX / NSH CLI" strings={strings} />
          <CodeBlock code={CARGO_SNIPPET} lang="toml" label="RUST / CARGO.TOML" strings={strings} />
        </div>
      </section>

      <section className="metro-section">
        <div className="section-bar">
          <div>
            <h2 className="section-heading">{strings.livePreviewTitle}</h2>
            <p className="section-lead">{strings.livePreviewLead}</p>
          </div>
          <div className="segmented-controls" role="group" aria-label="Viewport presets">
            <button
              type="button"
              className={`seg-btn ${viewport === "phone" ? "is-active" : ""}`}
              onClick={() => setViewport("phone")}
            >
              {strings.viewportPhone}
            </button>
            <button
              type="button"
              className={`seg-btn ${viewport === "tablet" ? "is-active" : ""}`}
              onClick={() => setViewport("tablet")}
            >
              {strings.viewportTablet}
            </button>
            <button
              type="button"
              className="seg-btn"
              onClick={() => navigate({ name: "gallery" })}
            >
              {strings.fullscreenGallery}
            </button>
          </div>
        </div>

        <div className="home-gallery-stage">
          {viewport === "phone" ? (
            <GalleryFrame strings={strings} width={420} height={820} lumiaBezel />
          ) : (
            <GalleryFrame strings={strings} width={768} height={900} />
          )}
        </div>
      </section>
    </div>
  );
}
