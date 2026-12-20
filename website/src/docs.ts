import type { Locale } from "./i18n";

export type DocSection = "guides" | "components";

export interface DocMetaEntry {
  slug: string;
  enTitle?: string;
  zhTitle?: string;
  galleryCategory?: string;
}

export interface DocMetaFile {
  guides?: DocMetaEntry[];
  components?: DocMetaEntry[];
}

export interface DocPage {
  locale: Locale;
  section: DocSection;
  slug: string;
  title: string;
  description: string;
  order: number;
  galleryCategory?: string;
  body: string;
  searchText: string;
}

const rawDocModules = import.meta.glob("../../docs/{en,zh}/{guides,components}/*.md", {
  query: "?raw",
  eager: true,
}) as Record<string, string | { default: string }>;

const metaModules = import.meta.glob("../../docs/meta.json", {
  eager: true,
}) as Record<string, DocMetaFile | { default: DocMetaFile }>;

function unwrapModule<T>(mod: T | { default: T }): T {
  if (mod && typeof mod === "object" && "default" in mod) {
    return (mod as { default: T }).default;
  }
  return mod as T;
}

function unquoteYaml(value: string): string {
  const trimmed = value.trim();
  if (
    (trimmed.startsWith('"') && trimmed.endsWith('"')) ||
    (trimmed.startsWith("'") && trimmed.endsWith("'"))
  ) {
    return trimmed.slice(1, -1).replace(/\\"/g, '"').replace(/\\'/g, "'");
  }
  return trimmed;
}

function parseFrontmatter(raw: string): {
  meta: Record<string, string>;
  body: string;
} {
  const normalized = raw.replace(/\r\n/g, "\n");
  if (!normalized.startsWith("---\n")) {
    return { meta: {}, body: normalized };
  }
  const endIdx = normalized.indexOf("\n---", 4);
  if (endIdx === -1) {
    return { meta: {}, body: normalized };
  }
  const header = normalized.slice(4, endIdx);
  const restStart = normalized.indexOf("\n", endIdx + 4);
  const body = restStart === -1 ? "" : normalized.slice(restStart + 1);
  const meta: Record<string, string> = {};
  for (const line of header.split("\n")) {
    const colon = line.indexOf(":");
    if (colon === -1) continue;
    const key = line.slice(0, colon).trim();
    const val = line.slice(colon + 1);
    if (key) {
      meta[key] = unquoteYaml(val);
    }
  }
  return { meta, body: body.trimStart() };
}

function extractTitleFallback(body: string, slug: string): string {
  const h1 = body.match(/^#\s+(.+)$/m);
  if (h1) return h1[1].trim();
  return slug
    .split("-")
    .map((part) => (part ? part[0].toUpperCase() + part.slice(1) : ""))
    .join(" ");
}

function stripMarkdownForSearch(md: string): string {
  return md
    .replace(/```[\s\S]*?```/g, " ")
    .replace(/`([^`]+)`/g, "$1")
    .replace(/[#>*_~[\]()]/g, " ")
    .replace(/\s+/g, " ")
    .trim()
    .toLowerCase();
}

const docMeta: DocMetaFile = (() => {
  const first = Object.values(metaModules)[0];
  return first ? unwrapModule(first) : {};
})();

const allDocs: DocPage[] = (() => {
  const list: DocPage[] = [];
  for (const [path, mod] of Object.entries(rawDocModules)) {
    const match = path.match(/docs\/(en|zh)\/(guides|components)\/([^/]+)\.md$/);
    if (!match) continue;
    const locale = match[1] as Locale;
    const section = match[2] as DocSection;
    const slug = match[3];
    const raw = unwrapModule(mod);
    if (typeof raw !== "string") continue;
    const { meta, body } = parseFrontmatter(raw);
    const title = meta.title || extractTitleFallback(body, slug);
    const description = meta.description || "";
    const order = Number.parseInt(meta.order ?? "999", 10);
    list.push({
      locale,
      section,
      slug,
      title,
      description,
      order: Number.isFinite(order) ? order : 999,
      galleryCategory: meta.galleryCategory || undefined,
      body,
      searchText: `${title} ${description} ${slug} ${stripMarkdownForSearch(body)}`.toLowerCase(),
    });
  }
  return list;
})();

const docsByKey = new Map<string, DocPage>();
for (const doc of allDocs) {
  docsByKey.set(`${doc.locale}:${doc.section}:${doc.slug}`, doc);
}

function sectionMetaOrder(section: DocSection): Map<string, number> {
  const map = new Map<string, number>();
  const entries = section === "guides" ? docMeta.guides : docMeta.components;
  if (Array.isArray(entries)) {
    entries.forEach((entry, idx) => map.set(entry.slug, idx));
  }
  return map;
}

const guideOrder = sectionMetaOrder("guides");
const componentOrder = sectionMetaOrder("components");

function metaTitleFor(section: DocSection, slug: string, locale: Locale): string | undefined {
  const entries = section === "guides" ? docMeta.guides : docMeta.components;
  const found = entries?.find((e) => e.slug === slug);
  if (!found) return undefined;
  return locale === "zh" ? found.zhTitle || found.enTitle : found.enTitle || found.zhTitle;
}

function metaGalleryCategory(section: DocSection, slug: string): string | undefined {
  const entries = section === "guides" ? docMeta.guides : docMeta.components;
  return entries?.find((e) => e.slug === slug)?.galleryCategory;
}

export interface SidebarItem {
  section: DocSection;
  slug: string;
  title: string;
  description: string;
  galleryCategory?: string;
}

export function getDocsCount(): number {
  return allDocs.length;
}

export function getSidebarItems(section: DocSection, locale: Locale): SidebarItem[] {
  const slugs = new Set<string>();
  for (const doc of allDocs) {
    if (doc.section === section) slugs.add(doc.slug);
  }
  const orderMap = section === "guides" ? guideOrder : componentOrder;
  const items: Array<SidebarItem & { sortOrder: number; metaIdx: number }> = [];

  for (const slug of slugs) {
    const localized = docsByKey.get(`${locale}:${section}:${slug}`);
    const fallback = docsByKey.get(`${locale === "zh" ? "en" : "zh"}:${section}:${slug}`);
    const doc = localized ?? fallback;
    if (!doc) continue;
    items.push({
      section,
      slug,
      title: metaTitleFor(section, slug, locale) ?? doc.title,
      description: doc.description,
      galleryCategory: doc.galleryCategory ?? metaGalleryCategory(section, slug),
      sortOrder: doc.order,
      metaIdx: orderMap.get(slug) ?? 9999,
    });
  }

  items.sort((a, b) => {
    if (a.metaIdx !== b.metaIdx) return a.metaIdx - b.metaIdx;
    if (a.sortOrder !== b.sortOrder) return a.sortOrder - b.sortOrder;
    return a.slug.localeCompare(b.slug);
  });

  return items.map(({ sortOrder: _s, metaIdx: _m, ...item }) => item);
}

export function getOrderedDocs(locale: Locale): SidebarItem[] {
  return [...getSidebarItems("guides", locale), ...getSidebarItems("components", locale)];
}

export function findDoc(
  section: DocSection,
  slug: string,
  locale: Locale,
): { doc: DocPage; isFallback: boolean } | null {
  const exact = docsByKey.get(`${locale}:${section}:${slug}`);
  if (exact) {
    return {
      doc: {
        ...exact,
        galleryCategory: exact.galleryCategory ?? metaGalleryCategory(section, slug),
      },
      isFallback: false,
    };
  }
  const altLocale: Locale = locale === "zh" ? "en" : "zh";
  const alt = docsByKey.get(`${altLocale}:${section}:${slug}`);
  if (alt) {
    return {
      doc: {
        ...alt,
        galleryCategory: alt.galleryCategory ?? metaGalleryCategory(section, slug),
      },
      isFallback: true,
    };
  }
  return null;
}

export function getDefaultDoc(locale: Locale): { section: DocSection; slug: string } | null {
  const ordered = getOrderedDocs(locale);
  if (ordered.length === 0) return null;
  return { section: ordered[0].section, slug: ordered[0].slug };
}

export function searchDocs(query: string, locale: Locale, limit = 16): DocPage[] {
  const q = query.trim().toLowerCase();
  const preferred = getOrderedDocs(locale)
    .map((item) => findDoc(item.section, item.slug, locale)?.doc)
    .filter((d): d is DocPage => Boolean(d));

  if (!q) return preferred.slice(0, limit);

  const terms = q.split(/\s+/).filter(Boolean);
  const scored: Array<{ doc: DocPage; score: number }> = [];

  for (const doc of preferred) {
    const titleLower = doc.title.toLowerCase();
    const descLower = doc.description.toLowerCase();
    const slugLower = doc.slug.toLowerCase();
    if (!terms.every((t) => doc.searchText.includes(t))) continue;

    let score = 0;
    for (const t of terms) {
      if (titleLower === t || slugLower === t) score += 100;
      else if (titleLower.includes(t)) score += 40;
      if (slugLower.includes(t)) score += 25;
      if (descLower.includes(t)) score += 15;
      score += 5;
    }
    scored.push({ doc, score });
  }

  scored.sort((a, b) => b.score - a.score);
  return scored.slice(0, limit).map((s) => s.doc);
}
