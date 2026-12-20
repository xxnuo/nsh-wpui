import { useEffect, useState } from "react";
import type { UiStrings } from "../i18n";
import { BASE_URL } from "../router";
import { BackArrowIcon, SearchIcon, WindowsIcon } from "./Icons";

export type GalleryStatus = "checking" | "available" | "missing";

export function useGalleryAvailability(): { status: GalleryStatus; url: string } {
  const url = `${BASE_URL}gallery/index.html`;
  const [status, setStatus] = useState<GalleryStatus>("checking");

  useEffect(() => {
    let cancelled = false;
    fetch(url, { method: "GET", cache: "no-store" })
      .then(async (res) => {
        if (!res.ok) return false;
        const text = await res.text();
        // Guard against Vite dev / SPA 404 fallback returning our own index.html.
        if (text.includes("data-nsh-wpui-site") || text.includes('name="nsh-wpui-site"')) {
          return false;
        }
        return text.includes("<html") || text.includes("<!doctype") || text.includes("<!DOCTYPE");
      })
      .then((ok) => {
        if (!cancelled) setStatus(ok ? "available" : "missing");
      })
      .catch(() => {
        if (!cancelled) setStatus("missing");
      });

    return () => {
      cancelled = true;
    };
  }, [url]);

  return { status, url };
}

interface GalleryFrameProps {
  strings: UiStrings;
  width?: number | "100%";
  height?: number | string;
  lumiaBezel?: boolean;
  category?: string;
}

export function GalleryFrame({
  strings,
  width = 420,
  height = 820,
  lumiaBezel = false,
  category,
}: GalleryFrameProps) {
  const { status, url } = useGalleryAvailability();
  const src = category ? `${url}?category=${encodeURIComponent(category)}` : url;

  const screenContent =
    status === "available" ? (
      <iframe
        src={src}
        title="nsh-wpui Live WASM Gallery"
        className="gallery-iframe"
        allow="clipboard-read; clipboard-write"
      />
    ) : status === "checking" ? (
      <div className="gallery-fallback">
        <div className="perf-bar" aria-hidden="true">
          <span />
          <span />
          <span />
          <span />
          <span />
        </div>
        <p className="gallery-fallback-body">{strings.livePreviewTitle}...</p>
      </div>
    ) : (
      <div className="gallery-fallback">
        <div className="gallery-fallback-stripe" />
        <h3 className="gallery-fallback-title">{strings.galleryFallbackTitle}</h3>
        <p className="gallery-fallback-body">{strings.galleryFallbackBody}</p>
        <code className="gallery-fallback-cmd">{strings.galleryFallbackCmd}</code>
      </div>
    );

  const frameStyle = {
    width: width === "100%" ? "100%" : `min(100%, ${width}px)`,
    height: typeof height === "number" ? `${height}px` : height,
  };

  if (lumiaBezel) {
    return (
      <div className="lumia-bezel" style={{ maxWidth: width === "100%" ? "100%" : `${width + 28}px` }}>
        <div className="lumia-earpiece" aria-hidden="true">
          <span className="lumia-speaker" />
          <span className="lumia-sensor" />
        </div>
        <div className="lumia-screen" style={{ height: typeof height === "number" ? `${height}px` : height }}>
          {screenContent}
        </div>
        <div className="lumia-cap-bar" aria-hidden="true">
          <span>
            <BackArrowIcon size={18} />
          </span>
          <span>
            <WindowsIcon size={18} />
          </span>
          <span>
            <SearchIcon size={17} />
          </span>
        </div>
      </div>
    );
  }

  return (
    <div className="gallery-viewport-box" style={frameStyle}>
      {screenContent}
    </div>
  );
}
