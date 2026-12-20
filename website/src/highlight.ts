export type TokenKind =
  | "plain"
  | "keyword"
  | "type"
  | "string"
  | "number"
  | "comment"
  | "attr"
  | "punctuation";

export interface HighlightToken {
  kind: TokenKind;
  text: string;
}

const RUST_KEYWORDS = new Set([
  "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
  "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
  "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
  "trait", "true", "type", "unsafe", "use", "where", "while",
]);

const TS_KEYWORDS = new Set([
  "as", "async", "await", "break", "case", "catch", "class", "const", "continue", "default",
  "else", "enum", "export", "extends", "false", "finally", "for", "from", "function", "if",
  "import", "in", "interface", "let", "new", "null", "of", "return", "static", "switch",
  "this", "throw", "true", "try", "type", "typeof", "undefined", "var", "void", "while",
]);

const SHELL_KEYWORDS = new Set([
  "bash", "cd", "curl", "echo", "export", "false", "fi", "for", "if", "in", "node", "nsh",
  "pnpm", "rm", "set", "sh", "sudo", "test", "then", "true", "cargo", "git",
]);

function normalizeLang(lang: string): "rust" | "ts" | "json" | "toml" | "sh" | "plain" {
  const lower = lang.trim().toLowerCase();
  if (lower === "rust" || lower === "rs") return "rust";
  if (
    lower === "tsx" ||
    lower === "ts" ||
    lower === "typescript" ||
    lower === "jsx" ||
    lower === "js" ||
    lower === "javascript"
  ) {
    return "ts";
  }
  if (lower === "json" || lower === "jsonc") return "json";
  if (lower === "toml") return "toml";
  if (lower === "sh" || lower === "bash" || lower === "shell" || lower === "zsh") return "sh";
  return "plain";
}

export function tokenizeCode(code: string, rawLang: string): HighlightToken[] {
  const lang = normalizeLang(rawLang);
  if (lang === "plain") {
    return [{ kind: "plain", text: code }];
  }

  const tokens: HighlightToken[] = [];
  let i = 0;
  const n = code.length;

  const push = (kind: TokenKind, text: string) => {
    if (!text) return;
    const prev = tokens[tokens.length - 1];
    if (prev && prev.kind === kind) {
      prev.text += text;
    } else {
      tokens.push({ kind, text });
    }
  };

  while (i < n) {
    const ch = code[i];
    const next = code[i + 1];

    // Comments
    if ((lang === "rust" || lang === "ts" || lang === "json") && ch === "/" && next === "/") {
      const end = code.indexOf("\n", i);
      const stop = end === -1 ? n : end;
      push("comment", code.slice(i, stop));
      i = stop;
      continue;
    }
    if ((lang === "rust" || lang === "ts") && ch === "/" && next === "*") {
      const end = code.indexOf("*/", i + 2);
      const stop = end === -1 ? n : end + 2;
      push("comment", code.slice(i, stop));
      i = stop;
      continue;
    }
    if ((lang === "toml" || lang === "sh") && ch === "#") {
      const end = code.indexOf("\n", i);
      const stop = end === -1 ? n : end;
      push("comment", code.slice(i, stop));
      i = stop;
      continue;
    }

    // Rust attributes #[...]
    if (lang === "rust" && ch === "#" && (next === "[" || next === "!")) {
      const end = code.indexOf("]", i);
      const stop = end === -1 ? n : end + 1;
      push("attr", code.slice(i, stop));
      i = stop;
      continue;
    }

    // Strings
    if (ch === '"' || ch === "'" || (lang === "ts" && ch === "`")) {
      // Avoid Rust lifetime like 'static or 'a
      if (lang === "rust" && ch === "'" && i + 1 < n && /[a-zA-Z_]/.test(code[i + 1])) {
        if (code[i + 2] !== "'") {
          let j = i + 1;
          while (j < n && /[a-zA-Z0-9_]/.test(code[j])) j++;
          push("attr", code.slice(i, j));
          i = j;
          continue;
        }
      }
      const quote = ch;
      let j = i + 1;
      while (j < n) {
        if (code[j] === "\\") {
          j += 2;
          continue;
        }
        if (code[j] === quote) {
          j++;
          break;
        }
        j++;
      }
      push("string", code.slice(i, j));
      i = j;
      continue;
    }

    // TOML section headers [dependencies]
    if (lang === "toml" && ch === "[" && (i === 0 || code[i - 1] === "\n")) {
      const end = code.indexOf("]", i);
      const stop = end === -1 ? n : end + 1;
      push("type", code.slice(i, stop));
      i = stop;
      continue;
    }

    // Numbers
    if (/[0-9]/.test(ch) && (i === 0 || !/[a-zA-Z0-9_]/.test(code[i - 1]))) {
      let j = i + 1;
      while (j < n && /[0-9a-fA-FxXbBoO._]/.test(code[j])) j++;
      push("number", code.slice(i, j));
      i = j;
      continue;
    }

    // Identifiers / keywords / types
    if (/[a-zA-Z_$]/.test(ch)) {
      let j = i + 1;
      while (j < n && /[a-zA-Z0-9_$-]/.test(code[j])) {
        if (code[j] === "-" && lang !== "sh") break;
        j++;
      }
      const word = code.slice(i, j);
      if (lang === "rust" && RUST_KEYWORDS.has(word)) {
        push("keyword", word);
      } else if (lang === "ts" && TS_KEYWORDS.has(word)) {
        push("keyword", word);
      } else if (lang === "json" && (word === "true" || word === "false" || word === "null")) {
        push("keyword", word);
      } else if (lang === "toml" && (word === "true" || word === "false")) {
        push("keyword", word);
      } else if (lang === "sh" && SHELL_KEYWORDS.has(word)) {
        push("keyword", word);
      } else if (/^[A-Z][a-zA-Z0-9_]*$/.test(word) && lang !== "sh") {
        push("type", word);
      } else if (lang === "json" && code[j] === '"') {
        push("plain", word);
      } else {
        push("plain", word);
      }
      i = j;
      continue;
    }

    if (/[{}()[\]<>:;,.=!?+\-*/&|]/.test(ch)) {
      push("punctuation", ch);
      i++;
      continue;
    }

    push("plain", ch);
    i++;
  }

  return tokens;
}
