export type Route =
  | { name: "home" }
  | { name: "gallery"; category?: string }
  | { name: "docs"; section?: "guides" | "components"; slug?: string }
  | { name: "themes" };

export const BASE_URL: string = import.meta.env.BASE_URL.endsWith("/")
  ? import.meta.env.BASE_URL
  : `${import.meta.env.BASE_URL}/`;

const BASE_NO_SLASH = BASE_URL === "/" ? "" : BASE_URL.slice(0, -1);

export function stripBase(pathname: string): string {
  let clean = pathname;
  if (BASE_NO_SLASH && clean.startsWith(BASE_NO_SLASH)) {
    clean = clean.slice(BASE_NO_SLASH.length) || "/";
  }
  if (!clean.startsWith("/")) {
    clean = `/${clean}`;
  }
  if (clean.length > 1 && clean.endsWith("/")) {
    clean = clean.replace(/\/+$/, "");
  }
  return clean || "/";
}

export function withBase(routePath: string): string {
  const normalized = routePath.startsWith("/") ? routePath : `/${routePath}`;
  if (normalized === "/") {
    return BASE_URL;
  }
  return `${BASE_NO_SLASH}${normalized}`;
}

export function parseRoute(pathname: string, search = ""): Route {
  const rel = stripBase(pathname);
  if (rel === "/" || rel === "/index.html") {
    return { name: "home" };
  }
  if (rel === "/gallery") {
    const params = new URLSearchParams(search);
    const category = params.get("category") ?? undefined;
    return { name: "gallery", category };
  }
  if (rel === "/themes") {
    return { name: "themes" };
  }
  if (rel === "/docs") {
    return { name: "docs" };
  }
  const match = rel.match(/^\/docs\/(guides|components)\/([^/]+)$/);
  if (match) {
    return {
      name: "docs",
      section: match[1] as "guides" | "components",
      slug: decodeURIComponent(match[2]),
    };
  }
  if (rel === "/docs/guides" || rel === "/docs/components") {
    return {
      name: "docs",
      section: rel.endsWith("guides") ? "guides" : "components",
    };
  }
  return { name: "home" };
}

export function routeHref(route: Route): string {
  switch (route.name) {
    case "home":
      return withBase("/");
    case "gallery":
      return route.category
        ? `${withBase("/gallery")}?category=${encodeURIComponent(route.category)}`
        : withBase("/gallery");
    case "themes":
      return withBase("/themes");
    case "docs":
      if (route.section && route.slug) {
        return withBase(`/docs/${route.section}/${encodeURIComponent(route.slug)}`);
      }
      return withBase("/docs");
  }
}

export function navigate(route: Route, replace = false): void {
  const target = routeHref(route);
  if (replace) {
    window.history.replaceState(null, "", target);
  } else {
    window.history.pushState(null, "", target);
  }
  window.dispatchEvent(new PopStateEvent("popstate"));
  window.scrollTo({ top: 0, behavior: "auto" });
}
