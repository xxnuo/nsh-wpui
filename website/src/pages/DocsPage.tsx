import { useEffect, useMemo, useState } from "react";
import { CloseIcon, ExternalIcon, MenuIcon } from "../components/Icons";
import { extractToc, MarkdownView } from "../components/MarkdownView";
import {
  type DocSection,
  findDoc,
  getDefaultDoc,
  getDocsCount,
  getOrderedDocs,
  getSidebarItems,
} from "../docs";
import type { Locale, UiStrings } from "../i18n";
import { navigate } from "../router";

interface DocsPageProps {
  section?: DocSection;
  slug?: string;
  locale: Locale;
  strings: UiStrings;
  preferredCodeLang: string;
  onPreferredCodeLangChange: (lang: string) => void;
}

export function DocsPage({
  section,
  slug,
  locale,
  strings,
  preferredCodeLang,
  onPreferredCodeLangChange,
}: DocsPageProps) {
  const [filter, setFilter] = useState("");
  const [mobileNavOpen, setMobileNavOpen] = useState(false);

  const totalDocs = getDocsCount();
  const guides = useMemo(() => getSidebarItems("guides", locale), [locale]);
  const components = useMemo(() => getSidebarItems("components", locale), [locale]);
  const ordered = useMemo(() => getOrderedDocs(locale), [locale]);

  const defaultDoc = useMemo(() => getDefaultDoc(locale), [locale]);
  const activeSection = section ?? defaultDoc?.section;
  const activeSlug = slug ?? defaultDoc?.slug;

  const resolved = useMemo(() => {
    if (!activeSection || !activeSlug) return null;
    return findDoc(activeSection, activeSlug, locale);
  }, [activeSection, activeSlug, locale]);

  const toc = useMemo(
    () => (resolved ? extractToc(resolved.doc.body) : []),
    [resolved],
  );

  useEffect(() => {
    setMobileNavOpen(false);
  }, [activeSection, activeSlug]);

  const lowerFilter = filter.trim().toLowerCase();
  const filteredGuides = useMemo(
    () =>
      lowerFilter
        ? guides.filter(
            (g) =>
              g.title.toLowerCase().includes(lowerFilter) ||
              g.slug.toLowerCase().includes(lowerFilter) ||
              g.description.toLowerCase().includes(lowerFilter),
          )
        : guides,
    [guides, lowerFilter],
  );

  const filteredComponents = useMemo(
    () =>
      lowerFilter
        ? components.filter(
            (c) =>
              c.title.toLowerCase().includes(lowerFilter) ||
              c.slug.toLowerCase().includes(lowerFilter) ||
              c.description.toLowerCase().includes(lowerFilter),
          )
        : components,
    [components, lowerFilter],
  );

  const activeIndex = useMemo(
    () =>
      activeSection && activeSlug
        ? ordered.findIndex(
            (item) => item.section === activeSection && item.slug === activeSlug,
          )
        : -1,
    [ordered, activeSection, activeSlug],
  );

  const prevDoc = activeIndex > 0 ? ordered[activeIndex - 1] : null;
  const nextDoc =
    activeIndex >= 0 && activeIndex < ordered.length - 1 ? ordered[activeIndex + 1] : null;

  if (totalDocs === 0) {
    return (
      <div className="docs-empty-shell">
        <div className="kicker">{strings.docsKicker}</div>
        <h1 className="page-title">{strings.docsEmptyTitle}</h1>
        <p className="section-lead">{strings.docsEmptyBody}</p>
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
            onClick={() => navigate({ name: "themes" })}
          >
            {strings.ctaThemes}
          </button>
        </div>
      </div>
    );
  }

  return (
    <div className="docs-layout">
      <div className="docs-mobile-bar">
        <button
          type="button"
          className="metro-btn"
          onClick={() => setMobileNavOpen((prev) => !prev)}
        >
          {mobileNavOpen ? <CloseIcon size={15} /> : <MenuIcon size={15} />}
          <span>{strings.docsKicker}</span>
        </button>
        {resolved && <span className="docs-mobile-current">{resolved.doc.title}</span>}
      </div>

      <aside className={`docs-sidebar ${mobileNavOpen ? "is-open" : ""}`}>
        <div className="docs-filter-wrap">
          <input
            type="text"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            placeholder={strings.docsFilter}
            className="docs-filter-input"
            aria-label={strings.docsFilter}
          />
        </div>

        <nav aria-label={strings.docsKicker}>
          {filteredGuides.length > 0 && (
            <div className="docs-nav-group">
              <div className="docs-nav-heading">{strings.docsGuides}</div>
              {filteredGuides.map((item) => {
                const isActive =
                  activeSection === "guides" && activeSlug === item.slug;
                return (
                  <button
                    key={item.slug}
                    type="button"
                    className={`docs-nav-link ${isActive ? "is-active" : ""}`}
                    onClick={() =>
                      navigate({ name: "docs", section: "guides", slug: item.slug })
                    }
                  >
                    {item.title}
                  </button>
                );
              })}
            </div>
          )}

          {filteredComponents.length > 0 && (
            <div className="docs-nav-group">
              <div className="docs-nav-heading">{strings.docsComponents}</div>
              {filteredComponents.map((item) => {
                const isActive =
                  activeSection === "components" && activeSlug === item.slug;
                return (
                  <button
                    key={item.slug}
                    type="button"
                    className={`docs-nav-link ${isActive ? "is-active" : ""}`}
                    onClick={() =>
                      navigate({ name: "docs", section: "components", slug: item.slug })
                    }
                  >
                    {item.title}
                  </button>
                );
              })}
            </div>
          )}

          {filteredGuides.length === 0 && filteredComponents.length === 0 && (
            <div className="docs-no-matches">{strings.docsNoMatches}</div>
          )}
        </nav>
      </aside>

      <main className="docs-main">
        {resolved ? (
          <>
            <header className="docs-article-head">
              <div className="docs-meta-row">
                <span className="kicker">
                  {resolved.doc.section === "guides"
                    ? strings.docsGuides
                    : strings.docsComponents}
                </span>
                <button
                  type="button"
                  className="docs-gallery-link"
                  onClick={() =>
                    navigate({
                      name: "gallery",
                      category: resolved.doc.galleryCategory,
                    })
                  }
                >
                  <span>{strings.docsOpenGallery}</span>
                  <ExternalIcon size={13} />
                </button>
              </div>
              <h1 className="page-title docs-doc-title">{resolved.doc.title}</h1>
              {resolved.doc.description && (
                <p className="docs-doc-desc">{resolved.doc.description}</p>
              )}
              {resolved.isFallback && (
                <div className="docs-fallback-banner">{strings.docsFallbackLocale}</div>
              )}
            </header>

            <MarkdownView
              markdown={resolved.doc.body}
              strings={strings}
              preferredCodeLang={preferredCodeLang}
              onPreferredCodeLangChange={onPreferredCodeLangChange}
            />

            {(prevDoc || nextDoc) && (
              <div className="docs-pager">
                {prevDoc ? (
                  <button
                    type="button"
                    className="pager-tile is-prev"
                    onClick={() =>
                      navigate({
                        name: "docs",
                        section: prevDoc.section,
                        slug: prevDoc.slug,
                      })
                    }
                  >
                    <span className="pager-label">{strings.docsPrev}</span>
                    <span className="pager-title">{prevDoc.title}</span>
                  </button>
                ) : (
                  <div />
                )}
                {nextDoc ? (
                  <button
                    type="button"
                    className="pager-tile is-next"
                    onClick={() =>
                      navigate({
                        name: "docs",
                        section: nextDoc.section,
                        slug: nextDoc.slug,
                      })
                    }
                  >
                    <span className="pager-label">{strings.docsNext}</span>
                    <span className="pager-title">{nextDoc.title}</span>
                  </button>
                ) : (
                  <div />
                )}
              </div>
            )}
          </>
        ) : (
          <div className="docs-no-matches">{strings.docsNoMatches}</div>
        )}
      </main>

      <aside className="docs-toc">
        {toc.length > 0 && (
          <div className="docs-toc-sticky">
            <div className="docs-nav-heading">{strings.docsOnThisPage}</div>
            <ul className="docs-toc-list">
              {toc.map((entry) => (
                <li
                  key={entry.id}
                  className={entry.level === 3 ? "is-sub" : ""}
                >
                  <a href={`#${entry.id}`} className="docs-toc-link">
                    {entry.text}
                  </a>
                </li>
              ))}
            </ul>
          </div>
        )}
      </aside>
    </div>
  );
}
