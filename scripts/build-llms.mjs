#!/usr/bin/env node
// Generates llms.txt (concise index) and llms-full.txt (concatenated reference)
// for coding agents using zero external npm dependencies.
// Usage: node scripts/build-llms.mjs [out-dir]

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const SITE_BASE = "https://xxnuo.github.io/nsh-wpui/";
const SCRIPT_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(SCRIPT_DIR, "..");
const outDir = path.resolve(REPO_ROOT, process.argv[2] ?? "website/public");

function readIfExists(filePath) {
  try {
    return fs.readFileSync(filePath, "utf8");
  } catch (err) {
    if (err && err.code === "ENOENT") return null;
    throw err;
  }
}

function unquoteYaml(value) {
  const trimmed = value.trim();
  if (
    (trimmed.startsWith('"') && trimmed.endsWith('"')) ||
    (trimmed.startsWith("'") && trimmed.endsWith("'"))
  ) {
    return trimmed.slice(1, -1).replace(/\\"/g, '"').replace(/\\\\/g, "\\");
  }
  return trimmed;
}

function parseFrontmatter(raw) {
  const normalized = raw.replace(/\r\n/g, "\n");
  if (!normalized.startsWith("---\n")) {
    return { meta: {}, body: normalized.trim() };
  }
  const endIdx = normalized.indexOf("\n---\n", 4);
  if (endIdx === -1) {
    return { meta: {}, body: normalized.trim() };
  }
  const header = normalized.slice(4, endIdx);
  const body = normalized.slice(endIdx + 5).trim();
  const meta = {};
  for (const line of header.split("\n")) {
    const colonIdx = line.indexOf(":");
    if (colonIdx === -1) continue;
    const key = line.slice(0, colonIdx).trim();
    const val = unquoteYaml(line.slice(colonIdx + 1));
    if (key === "order") {
      const n = Number(val);
      meta.order = Number.isFinite(n) ? n : 9999;
    } else {
      meta[key] = val;
    }
  }
  return { meta, body };
}

function loadSection(relDir, section) {
  const absDir = path.join(REPO_ROOT, relDir);
  if (!fs.existsSync(absDir)) return [];
  const entries = fs
    .readdirSync(absDir, { withFileTypes: true })
    .filter((d) => d.isFile() && d.name.endsWith(".md"))
    .map((d) => {
      const slug = d.name.slice(0, -3);
      const raw = fs.readFileSync(path.join(absDir, d.name), "utf8");
      const { meta, body } = parseFrontmatter(raw);
      return {
        section,
        slug,
        title: meta.title || slug,
        description: meta.description || "",
        order: typeof meta.order === "number" ? meta.order : 9999,
        galleryCategory: meta.galleryCategory || null,
        url: `${SITE_BASE}docs/${section}/${slug}`,
        body,
      };
    });
  entries.sort((a, b) => a.order - b.order || a.slug.localeCompare(b.slug));
  return entries;
}

function buildIndex(guides, components, hasReadme, hasControls) {
  const lines = [
    "# nsh-wpui",
    "",
    "> Windows Phone (Metro & Modern UI) component library and whole-system operating system shell for NSH (Rust-first + TSX bindings). True OLED Dark (`#000000`) & Light (`#FFFFFF`), 20 official WP8 accents + 10 WP7 accents, 0px sharp corners, 2px borders, 1,263-variant WindowsIcons catalog, and 105 control families including a 21-app WpOsShell backed by AppKernel.",
    "",
    "## Key Links",
    "",
    `- [Documentation & Theme Studio](${SITE_BASE}): Interactive docs, accent previewer, and live phone bezel.`,
    `- [Live WASM Gallery](${SITE_BASE}gallery): Interactive Windows Phone (Metro & Modern UI) controls catalog, Panorama Hub, and 21-app OS shell.`,
    `- [Theme Studio](${SITE_BASE}themes): All 20 WP8 accents, 10 WP7 accents, custom hex preview, and exportable wpui.json.`,
    `- [Full LLM Reference](${SITE_BASE}llms-full.txt): Single concatenated Markdown reference containing README, CONTROLS matrix, all guides, and all component references.`,
    "- [GitHub Repository](https://github.com/xxnuo/nsh-wpui): Source code, examples, and issue tracker.",
  ];

  if (hasReadme || hasControls) {
    lines.push("", "## Overview", "");
    if (hasReadme) {
      lines.push(`- [README](${SITE_BASE}llms-full.txt#readme): Quick start snippets for Rust and TSX.`);
    }
    if (hasControls) {
      lines.push(`- [Control Matrix (CONTROLS.md)](${SITE_BASE}llms-full.txt#controls-matrix): Complete 105-row parity checklist across Rust, TSX, and Gallery.`);
    }
  }

  if (guides.length > 0) {
    lines.push("", "## Guides", "");
    for (const g of guides) {
      const desc = g.description ? `: ${g.description}` : "";
      lines.push(`- [${g.title}](${g.url})${desc}`);
    }
  }

  if (components.length > 0) {
    lines.push("", "## Components", "");
    for (const c of components) {
      const desc = c.description ? `: ${c.description}` : "";
      lines.push(`- [${c.title}](${c.url})${desc}`);
    }
  }

  lines.push("");
  return lines.join("\n");
}

function buildFull(readme, controls, guides, components) {
  const parts = [
    "# nsh-wpui — Complete Reference",
    "",
    `Source: https://github.com/xxnuo/nsh-wpui`,
    `Docs: ${SITE_BASE}`,
    `Gallery: ${SITE_BASE}gallery`,
    "",
  ];

  if (readme) {
    parts.push("---", "", "<a id=\"readme\"></a>", "", readme.trim(), "");
  }

  if (controls) {
    parts.push("---", "", "<a id=\"controls-matrix\"></a>", "", controls.trim(), "");
  }

  if (guides.length > 0) {
    parts.push("---", "", "# Guides", "");
    for (const g of guides) {
      parts.push(`## ${g.title}`, "");
      if (g.description) parts.push(`> ${g.description}`, "");
      parts.push(`Canonical URL: ${g.url}`, "", g.body, "");
    }
  }

  if (components.length > 0) {
    parts.push("---", "", "# Components", "");
    for (const c of components) {
      parts.push(`## ${c.title}`, "");
      if (c.description) parts.push(`> ${c.description}`, "");
      parts.push(`Canonical URL: ${c.url}`, "", c.body, "");
    }
  }

  return parts.join("\n");
}

const readme = readIfExists(path.join(REPO_ROOT, "README.md"));
const controls = readIfExists(path.join(REPO_ROOT, "CONTROLS.md"));
const guides = loadSection("docs/en/guides", "guides");
const components = loadSection("docs/en/components", "components");

const llmsTxt = buildIndex(guides, components, readme !== null, controls !== null);
const llmsFullTxt = buildFull(readme, controls, guides, components);

fs.mkdirSync(outDir, { recursive: true });
const indexPath = path.join(outDir, "llms.txt");
const fullPath = path.join(outDir, "llms-full.txt");
fs.writeFileSync(indexPath, llmsTxt, "utf8");
fs.writeFileSync(fullPath, llmsFullTxt, "utf8");

console.log(
  `build-llms: wrote ${path.relative(REPO_ROOT, indexPath)} (${llmsTxt.length} bytes) and ${path.relative(REPO_ROOT, fullPath)} (${llmsFullTxt.length} bytes) [${guides.length} guides, ${components.length} components]`
);
