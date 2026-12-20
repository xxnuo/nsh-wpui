import { marked, type Token, type Tokens } from "marked";
import type { ReactNode } from "react";
import type { UiStrings } from "../i18n";
import { navigate, parseRoute, routeHref } from "../router";
import { CodeBlock, DualCodeBlock, type CodeTab } from "./CodeBlock";

export interface TocEntry {
  id: string;
  text: string;
  level: number;
}

function slugify(text: string): string {
  return text
    .toLowerCase()
    .trim()
    .replace(/[`~!@#$%^&*()+={}[\]|\\:;"'<>,.?/]/g, "")
    .replace(/\s+/g, "-")
    .replace(/-+/g, "-")
    .replace(/^-|-$/g, "");
}

function stripInlineText(tokens?: Token[]): string {
  if (!tokens) return "";
  return tokens
    .map((tok) => {
      if ("tokens" in tok && Array.isArray(tok.tokens)) {
        return stripInlineText(tok.tokens);
      }
      if ("text" in tok && typeof tok.text === "string") {
        return tok.text;
      }
      return "";
    })
    .join("");
}

export function extractToc(markdown: string): TocEntry[] {
  const tokens = marked.lexer(markdown);
  const used = new Map<string, number>();
  const toc: TocEntry[] = [];
  for (const tok of tokens) {
    if (tok.type === "heading" && (tok.depth === 2 || tok.depth === 3)) {
      const text = stripInlineText(tok.tokens).trim() || tok.text;
      const base = slugify(text) || `section-${toc.length + 1}`;
      const seen = used.get(base) ?? 0;
      used.set(base, seen + 1);
      const id = seen === 0 ? base : `${base}-${seen}`;
      toc.push({ id, text, level: tok.depth });
    }
  }
  return toc;
}

function isRustLang(lang?: string): boolean {
  const l = (lang ?? "").trim().toLowerCase();
  return l === "rust" || l === "rs";
}

function isTsxLang(lang?: string): boolean {
  const l = (lang ?? "").trim().toLowerCase();
  return l === "tsx" || l === "ts" || l === "typescript" || l === "jsx";
}

function renderInline(tokens: Token[] | undefined, keyPrefix: string): ReactNode[] {
  if (!tokens) return [];
  return tokens.map((tok, idx) => {
    const key = `${keyPrefix}-${idx}`;
    switch (tok.type) {
      case "text": {
        const t = tok as Tokens.Text;
        return t.tokens ? <span key={key}>{renderInline(t.tokens, key)}</span> : t.text;
      }
      case "strong":
        return <strong key={key}>{renderInline((tok as Tokens.Strong).tokens, key)}</strong>;
      case "em":
        return <em key={key}>{renderInline((tok as Tokens.Em).tokens, key)}</em>;
      case "del":
        return <del key={key}>{renderInline((tok as Tokens.Del).tokens, key)}</del>;
      case "codespan":
        return (
          <code key={key} className="inline-code">
            {(tok as Tokens.Codespan).text}
          </code>
        );
      case "br":
        return <br key={key} />;
      case "escape":
        return (tok as Tokens.Escape).text;
      case "link": {
        const link = tok as Tokens.Link;
        const href = link.href ?? "";
        const isExternal = /^https?:\/\//i.test(href);
        if (!isExternal && href.startsWith("/")) {
          const parsed = parseRoute(href);
          return (
            <a
              key={key}
              href={routeHref(parsed)}
              className="md-link"
              onClick={(e) => {
                e.preventDefault();
                navigate(parsed);
              }}
            >
              {renderInline(link.tokens, key)}
            </a>
          );
        }
        return (
          <a
            key={key}
            href={href}
            className="md-link"
            target={isExternal ? "_blank" : undefined}
            rel={isExternal ? "noopener noreferrer" : undefined}
          >
            {renderInline(link.tokens, key)}
          </a>
        );
      }
      case "image": {
        const img = tok as Tokens.Image;
        return <img key={key} src={img.href} alt={img.text} className="md-img" />;
      }
      default:
        return "raw" in tok ? String(tok.raw) : null;
    }
  });
}

function parseCalloutKind(tokens: Token[]): {
  kind: "note" | "tip" | "important" | "warning" | "caution" | null;
  tokens: Token[];
} {
  const first = tokens[0];
  if (first && first.type === "paragraph" && "tokens" in first && Array.isArray(first.tokens)) {
    const rawText = first.text ?? "";
    const match = rawText.match(/^\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*\n?/i);
    if (match) {
      const kind = match[1].toLowerCase() as "note" | "tip" | "important" | "warning" | "caution";
      const remainder = rawText.slice(match[0].length);
      const nextTokens = [...tokens];
      if (remainder.trim()) {
        nextTokens[0] = {
          ...first,
          text: remainder,
          raw: remainder,
          tokens: marked.Lexer.lexInline(remainder),
        };
      } else {
        nextTokens.shift();
      }
      return { kind, tokens: nextTokens };
    }
  }
  return { kind: null, tokens };
}

interface MarkdownViewProps {
  markdown: string;
  strings: UiStrings;
  preferredCodeLang: string;
  onPreferredCodeLangChange: (lang: string) => void;
}

export function MarkdownView({
  markdown,
  strings,
  preferredCodeLang,
  onPreferredCodeLangChange,
}: MarkdownViewProps) {
  const tokens = marked.lexer(markdown);
  const usedIds = new Map<string, number>();

  const nextId = (rawText: string) => {
    const base = slugify(rawText) || "section";
    const seen = usedIds.get(base) ?? 0;
    usedIds.set(base, seen + 1);
    return seen === 0 ? base : `${base}-${seen}`;
  };

  const renderBlocks = (blocks: Token[], keyPrefix: string): ReactNode[] => {
    const out: ReactNode[] = [];
    let i = 0;

    while (i < blocks.length) {
      const tok = blocks[i];
      const key = `${keyPrefix}-${i}`;

      // Group adjacent rust + tsx fenced blocks into a dual-tab Metro code switcher.
      // marked.lexer emits `space` tokens between fenced blocks separated by blank lines.
      if (tok.type === "code") {
        const current = tok as Tokens.Code;
        let nextIdx = i + 1;
        while (nextIdx < blocks.length && blocks[nextIdx].type === "space") {
          nextIdx++;
        }
        const nextTok = blocks[nextIdx];
        const nextCode = nextTok?.type === "code" ? (nextTok as Tokens.Code) : null;
        if (
          nextCode &&
          ((isRustLang(current.lang) && isTsxLang(nextCode.lang)) ||
            (isTsxLang(current.lang) && isRustLang(nextCode.lang)))
        ) {
          const rustFirst = isRustLang(current.lang);
          const tabs: CodeTab[] = rustFirst
            ? [
                { id: "rust", label: "RUST", lang: "rust", code: current.text },
                { id: "tsx", label: "TSX", lang: nextCode.lang || "tsx", code: nextCode.text },
              ]
            : [
                { id: "rust", label: "RUST", lang: "rust", code: nextCode.text },
                { id: "tsx", label: "TSX", lang: current.lang || "tsx", code: current.text },
              ];
          out.push(
            <DualCodeBlock
              key={key}
              tabs={tabs}
              strings={strings}
              preferredTab={preferredCodeLang}
              onSelectTab={onPreferredCodeLangChange}
            />,
          );
          i = nextIdx + 1;
          continue;
        }
        out.push(
          <CodeBlock key={key} code={current.text} lang={current.lang || "text"} strings={strings} />,
        );
        i++;
        continue;
      }

      switch (tok.type) {
        case "space":
          break;
        case "heading": {
          const h = tok as Tokens.Heading;
          const plain = stripInlineText(h.tokens).trim() || h.text;
          const id = nextId(plain);
          const content = (
            <>
              <span>{renderInline(h.tokens, key)}</span>
              {h.depth >= 2 && (
                <a href={`#${id}`} className="heading-anchor" aria-label={`Link to ${plain}`}>
                  #
                </a>
              )}
            </>
          );
          if (h.depth === 1) out.push(<h1 key={key} id={id} className="md-h1">{content}</h1>);
          else if (h.depth === 2) out.push(<h2 key={key} id={id} className="md-h2">{content}</h2>);
          else if (h.depth === 3) out.push(<h3 key={key} id={id} className="md-h3">{content}</h3>);
          else out.push(<h4 key={key} id={id} className="md-h4">{content}</h4>);
          break;
        }
        case "paragraph":
          out.push(
            <p key={key} className="md-p">
              {renderInline((tok as Tokens.Paragraph).tokens, key)}
            </p>,
          );
          break;
        case "blockquote": {
          const bq = tok as Tokens.Blockquote;
          const { kind, tokens: inner } = parseCalloutKind(bq.tokens);
          out.push(
            <blockquote key={key} className={`md-callout ${kind ? `is-${kind}` : ""}`}>
              {kind && <div className="md-callout-label">{kind.toUpperCase()}</div>}
              {renderBlocks(inner, key)}
            </blockquote>,
          );
          break;
        }
        case "list": {
          const list = tok as Tokens.List;
          const Tag = list.ordered ? "ol" : "ul";
          out.push(
            <Tag key={key} className="md-list">
              {list.items.map((item, idx) => (
                <li key={`${key}-li-${idx}`} className="md-li">
                  {item.task && (
                    <input
                      type="checkbox"
                      checked={Boolean(item.checked)}
                      readOnly
                      className="md-task-check"
                    />
                  )}
                  {renderBlocks(item.tokens, `${key}-li-${idx}`)}
                </li>
              ))}
            </Tag>,
          );
          break;
        }
        case "table": {
          const table = tok as Tokens.Table;
          out.push(
            <div key={key} className="md-table-wrap">
              <table className="md-table">
                <thead>
                  <tr>
                    {table.header.map((cell, ci) => (
                      <th
                        key={`${key}-th-${ci}`}
                        style={{ textAlign: table.align[ci] ?? undefined }}
                      >
                        {renderInline(cell.tokens, `${key}-th-${ci}`)}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {table.rows.map((row, ri) => (
                    <tr key={`${key}-tr-${ri}`}>
                      {row.map((cell, ci) => (
                        <td
                          key={`${key}-td-${ri}-${ci}`}
                          style={{ textAlign: table.align[ci] ?? undefined }}
                        >
                          {renderInline(cell.tokens, `${key}-td-${ri}-${ci}`)}
                        </td>
                      ))}
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>,
          );
          break;
        }
        case "hr":
          out.push(<hr key={key} className="md-hr" />);
          break;
        case "text": {
          const t = tok as Tokens.Text;
          out.push(
            <span key={key}>{t.tokens ? renderInline(t.tokens, key) : t.text}</span>,
          );
          break;
        }
        default:
          break;
      }

      i++;
    }

    return out;
  };

  return <article className="md-article">{renderBlocks(tokens, "root")}</article>;
}
