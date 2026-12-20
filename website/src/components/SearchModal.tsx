import { useEffect, useMemo, useRef, useState } from "react";
import { searchDocs } from "../docs";
import type { Locale, UiStrings } from "../i18n";
import { navigate, type Route } from "../router";
import { CloseIcon, SearchIcon } from "./Icons";

interface SearchModalProps {
  open: boolean;
  onClose: () => void;
  locale: Locale;
  strings: UiStrings;
}

interface QuickRoute {
  label: string;
  desc: string;
  route: Route;
}

export function SearchModal({ open, onClose, locale, strings }: SearchModalProps) {
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (open) {
      setQuery("");
      setSelected(0);
      window.setTimeout(() => inputRef.current?.focus(), 10);
    }
  }, [open]);

  const quickRoutes: QuickRoute[] = useMemo(() => {
    const routes: QuickRoute[] = [
      { label: strings.navHome, desc: "Panorama, features & Lumia preview", route: { name: "home" } },
      { label: strings.navGallery, desc: strings.galleryKicker, route: { name: "gallery" } },
      { label: strings.navDocs, desc: strings.docsKicker, route: { name: "docs" } },
      { label: strings.navThemes, desc: strings.themesKicker, route: { name: "themes" } },
    ];
    const q = query.trim().toLowerCase();
    if (!q) return routes;
    return routes.filter(
      (r) => r.label.toLowerCase().includes(q) || r.desc.toLowerCase().includes(q),
    );
  }, [query, strings]);

  const docHits = useMemo(() => searchDocs(query, locale, 12), [query, locale]);

  const flatItems = useMemo(
    () => [
      ...quickRoutes.map((r) => ({ type: "route" as const, route: r.route })),
      ...docHits.map((d) => ({
        type: "doc" as const,
        route: { name: "docs" as const, section: d.section, slug: d.slug },
      })),
    ],
    [quickRoutes, docHits],
  );

  useEffect(() => {
    if (selected >= flatItems.length) {
      setSelected(Math.max(0, flatItems.length - 1));
    }
  }, [flatItems.length, selected]);

  if (!open) return null;

  const commit = (route: Route) => {
    navigate(route);
    onClose();
  };

  return (
    <div
      className="search-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label={strings.searchModalTitle}
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="search-modal">
        <div className="search-modal-head">
          <span className="kicker">{strings.searchModalTitle}</span>
          <button
            type="button"
            className="icon-btn"
            onClick={onClose}
            aria-label={strings.searchEscHint}
          >
            <CloseIcon size={16} />
          </button>
        </div>

        <div className="search-input-row">
          <SearchIcon size={18} />
          <input
            ref={inputRef}
            type="text"
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setSelected(0);
            }}
            onKeyDown={(e) => {
              if (e.key === "Escape") {
                onClose();
              } else if (e.key === "ArrowDown") {
                e.preventDefault();
                setSelected((prev) => Math.min(prev + 1, Math.max(0, flatItems.length - 1)));
              } else if (e.key === "ArrowUp") {
                e.preventDefault();
                setSelected((prev) => Math.max(prev - 1, 0));
              } else if (e.key === "Enter" && flatItems[selected]) {
                e.preventDefault();
                commit(flatItems[selected].route);
              }
            }}
            placeholder={strings.searchPlaceholder}
            className="search-input"
          />
          <span className="kbd">{strings.searchEscHint}</span>
        </div>

        <div className="search-results">
          {quickRoutes.length > 0 && (
            <div className="search-group">
              <div className="search-group-label">{strings.searchRoutes}</div>
              {quickRoutes.map((item, idx) => (
                <button
                  key={item.label}
                  type="button"
                  className={`search-hit ${selected === idx ? "is-selected" : ""}`}
                  onMouseEnter={() => setSelected(idx)}
                  onClick={() => commit(item.route)}
                >
                  <span className="search-hit-title">{item.label}</span>
                  <span className="search-hit-desc">{item.desc}</span>
                </button>
              ))}
            </div>
          )}

          {docHits.length > 0 && (
            <div className="search-group">
              <div className="search-group-label">{strings.searchDocs}</div>
              {docHits.map((doc, idx) => {
                const flatIdx = quickRoutes.length + idx;
                return (
                  <button
                    key={`${doc.locale}:${doc.section}:${doc.slug}`}
                    type="button"
                    className={`search-hit ${selected === flatIdx ? "is-selected" : ""}`}
                    onMouseEnter={() => setSelected(flatIdx)}
                    onClick={() =>
                      commit({ name: "docs", section: doc.section, slug: doc.slug })
                    }
                  >
                    <div className="search-hit-row">
                      <span className="search-hit-title">{doc.title}</span>
                      <span className="search-hit-badge">{doc.section}</span>
                    </div>
                    {doc.description && (
                      <span className="search-hit-desc">{doc.description}</span>
                    )}
                  </button>
                );
              })}
            </div>
          )}

          {flatItems.length === 0 && (
            <div className="search-empty">{strings.searchNoResults}</div>
          )}
        </div>
      </div>
    </div>
  );
}
