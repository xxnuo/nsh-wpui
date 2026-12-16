//! Ensures `src/ui/`, `src/foundation/`, `src/kernel/`, and `src/apps/`
//! contain zero hardcoded color literals.

use std::{fs, path::Path};

const LITERALS: &[&str] = &[
    "rgb(",
    "rgba(",
    "hsl(",
    "hsla(",
    "oklch(",
    "oklab(",
    "lab(",
    "lch(",
    "Hsla {",
    "Rgba {",
    "Color::parse",
    "Color(0x",
];

fn hex_literal(line: &str) -> bool {
    line.match_indices('#').any(|(i, _)| {
        let digits = line[i + 1..]
            .chars()
            .take_while(char::is_ascii_hexdigit)
            .count();
        matches!(digits, 3 | 4 | 6 | 8)
            && !line[i + 1 + digits..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

fn scan_dir(dir: &Path, found: &mut Vec<String>) {
    if !dir.exists() {
        return;
    }
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            scan_dir(&path, found);
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        for (n, line) in source.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if LITERALS.iter().any(|l| code.contains(l)) || hex_literal(code) {
                found.push(format!("{}:{}: {}", path.display(), n + 1, line.trim()));
            }
        }
    }
}

#[test]
fn library_modules_have_no_color_literals() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    scan_dir(&root.join("src/ui"), &mut found);
    scan_dir(&root.join("src/foundation"), &mut found);
    scan_dir(&root.join("src/kernel"), &mut found);
    scan_dir(&root.join("src/apps"), &mut found);
    assert!(
        found.is_empty(),
        "hardcoded color literals found:\n{}",
        found.join("\n")
    );
}

#[test]
fn detector_catches_hex_but_ignores_attributes() {
    assert!(hex_literal(r##"bg("#1ba1e2")"##));
    assert!(hex_literal("#fff"));
    assert!(!hex_literal("#[component]"));
    assert!(!hex_literal("r####\"<path/>\"####"));
}
