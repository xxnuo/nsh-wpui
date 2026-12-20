import { useMemo, useState } from "react";
import { tokenizeCode } from "../highlight";
import type { UiStrings } from "../i18n";
import { CheckIcon, CopyIcon } from "./Icons";

interface CodeBlockProps {
  code: string;
  lang?: string;
  label?: string;
  strings: UiStrings;
}

export function HighlightedPre({ code, lang = "" }: { code: string; lang?: string }) {
  const tokens = useMemo(() => tokenizeCode(code, lang), [code, lang]);
  return (
    <pre className="code-pre">
      <code>
        {tokens.map((tok, idx) =>
          tok.kind === "plain" ? (
            <span key={idx}>{tok.text}</span>
          ) : (
            <span key={idx} className={`tok-${tok.kind}`}>
              {tok.text}
            </span>
          ),
        )}
      </code>
    </pre>
  );
}

function useCopy(text: string) {
  const [copied, setCopied] = useState(false);
  const onCopy = () => {
    navigator.clipboard?.writeText(text).catch(() => {});
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1600);
  };
  return { copied, onCopy };
}

export function CodeBlock({ code, lang = "text", label, strings }: CodeBlockProps) {
  const { copied, onCopy } = useCopy(code);
  const displayLabel = label ?? (lang || "text").toUpperCase();

  return (
    <div className="code-frame">
      <div className="code-header">
        <span className="code-lang">{displayLabel}</span>
        <button
          type="button"
          className="code-copy-btn"
          onClick={onCopy}
          aria-label={strings.copy}
        >
          {copied ? <CheckIcon size={13} /> : <CopyIcon size={13} />}
          <span>{copied ? strings.copied : strings.copy}</span>
        </button>
      </div>
      <HighlightedPre code={code} lang={lang} />
    </div>
  );
}

export interface CodeTab {
  id: string;
  label: string;
  lang: string;
  code: string;
}

export function DualCodeBlock({
  tabs,
  strings,
  preferredTab,
  onSelectTab,
}: {
  tabs: CodeTab[];
  strings: UiStrings;
  preferredTab?: string;
  onSelectTab?: (id: string) => void;
}) {
  const [localTab, setLocalTab] = useState(tabs[0]?.id ?? "");
  const activeId =
    preferredTab && tabs.some((t) => t.id === preferredTab)
      ? preferredTab
      : tabs.some((t) => t.id === localTab)
        ? localTab
        : tabs[0]?.id ?? "";
  const active = tabs.find((t) => t.id === activeId) ?? tabs[0];
  const { copied, onCopy } = useCopy(active?.code ?? "");

  if (!active) return null;

  return (
    <div className="code-frame">
      <div className="code-header code-header-tabs">
        <div className="code-tabs" role="tablist">
          {tabs.map((tab) => {
            const isActive = tab.id === active.id;
            return (
              <button
                key={tab.id}
                type="button"
                role="tab"
                aria-selected={isActive}
                className={`code-tab ${isActive ? "is-active" : ""}`}
                onClick={() => {
                  setLocalTab(tab.id);
                  onSelectTab?.(tab.id);
                }}
              >
                {tab.label}
              </button>
            );
          })}
        </div>
        <button
          type="button"
          className="code-copy-btn"
          onClick={onCopy}
          aria-label={strings.copy}
        >
          {copied ? <CheckIcon size={13} /> : <CopyIcon size={13} />}
          <span>{copied ? strings.copied : strings.copy}</span>
        </button>
      </div>
      <HighlightedPre code={active.code} lang={active.lang} />
    </div>
  );
}
