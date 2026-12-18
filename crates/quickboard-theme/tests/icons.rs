//! Every lucide icon the app imports maps to an embedded Hugeicon, and every
//! embedded SVG parses.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use quickboard_theme::icons::{picker_icon, HUGEICONS_VERSION, PICKER};
use quickboard_theme::Icon;

fn src_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk(&path, out);
        } else if path.extension().is_some_and(|e| e == "ts" || e == "tsx") {
            out.push(path);
        }
    }
}

/// Value names in `import { A, B as C, type D } from "lucide-react"` (type-only imports skipped).
fn lucide_imports(source: &str) -> Vec<String> {
    let mut names = Vec::new();
    for (at, _) in source.match_indices("import") {
        if at > 0 && source.as_bytes()[at - 1] != b'\n' {
            continue;
        }
        let stmt = &source[at + "import".len()..];
        let Some(from) = stmt.find("from") else {
            continue;
        };
        let spec = stmt[from + 4..].trim_start();
        let is_lucide = spec.starts_with("\"lucide-react\"") || spec.starts_with("'lucide-react'");
        let clause = &stmt[..from];
        if !is_lucide || clause.trim_start().starts_with("type ") {
            continue;
        }
        if let (Some(open), Some(close)) = (clause.find('{'), clause.find('}')) {
            for item in clause[open + 1..close].split(',') {
                let item = item.trim();
                if !item.is_empty() && !item.starts_with("type ") {
                    names.push(item.split(" as ").next().unwrap().trim().to_owned());
                }
            }
        }
    }
    names
}

#[test]
fn every_lucide_icon_in_src_maps_to_a_hugeicon() {
    let dir = src_dir();
    if !dir.exists() {
        eprintln!("src/ is gone (React frontend retired); nothing to check");
        return;
    }
    let mut files = Vec::new();
    walk(&dir, &mut files);
    let used: BTreeSet<String> = files
        .iter()
        .flat_map(|f| lucide_imports(&fs::read_to_string(f).unwrap()))
        .collect();
    assert!(
        used.len() >= 60,
        "found only {} lucide icons; parser broken?",
        used.len()
    );
    let missing: Vec<_> = used
        .iter()
        .filter(|n| Icon::from_lucide(n).is_none())
        .collect();
    assert!(
        missing.is_empty(),
        "lucide icons without a Hugeicon: {missing:?}"
    );
    let extra: Vec<_> = Icon::all()
        .filter(|i| !used.contains(i.lucide()))
        .map(Icon::lucide)
        .collect();
    assert!(
        extra.is_empty(),
        "mapped icons src/ no longer uses: {extra:?}"
    );
}

#[test]
fn table_is_consistent() {
    assert_eq!(HUGEICONS_VERSION, "4.5.0");
    let all: Vec<Icon> = Icon::all().collect();
    let distinct: BTreeSet<&str> = all.iter().map(|i| i.lucide()).collect();
    assert_eq!(distinct.len(), all.len());
    for icon in &all {
        assert_eq!(Icon::from_lucide(icon.lucide()), Some(*icon));
        assert!(icon.hugeicon().ends_with("Icon"));
    }
    for (name, icon) in PICKER {
        assert_eq!(picker_icon(name), Some(icon));
    }
    let weak: Vec<_> = all
        .iter()
        .filter(|i| i.weak_match())
        .map(|i| i.lucide())
        .collect();
    assert_eq!(weak, ["Clipboard", "Fingerprint", "Inbox", "Lock"]);
}

// ── A minimal SVG checker: well-formed XML of self-closing shapes inside one
// <svg>, with valid path data. Enough for the generator's fixed output shape.

fn attrs(tag: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = tag;
    while let Some(eq) = rest.find("=\"") {
        let name = rest[..eq]
            .trim()
            .rsplit(char::is_whitespace)
            .next()
            .unwrap()
            .to_owned();
        let after = &rest[eq + 2..];
        let close = after.find('"').expect("unterminated attribute");
        assert!(
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == ':')
        );
        out.push((name, after[..close].to_owned()));
        rest = &after[close + 1..];
    }
    assert!(
        rest.trim().is_empty() || rest.trim() == "/",
        "junk after attributes: {rest:?}"
    );
    out
}

/// Checks SVG path data: commands with the right number of numeric arguments.
fn check_path(d: &str) {
    let arity = |c: char| match c.to_ascii_uppercase() {
        'M' | 'L' | 'T' => 2,
        'H' | 'V' => 1,
        'C' => 6,
        'S' | 'Q' => 4,
        'A' => 7,
        'Z' => 0,
        _ => panic!("bad path command {c:?} in {d:?}"),
    };
    let bytes = d.as_bytes();
    let mut i = 0;
    let mut cmd: Option<char> = None;
    let mut args = 0usize;
    let flush = |cmd: Option<char>, args: usize| {
        if let Some(c) = cmd {
            let n = arity(c);
            assert!(
                if n == 0 {
                    args == 0
                } else {
                    args > 0 && args.is_multiple_of(n)
                },
                "{c} has {args} args in {d:?}"
            );
        }
    };
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_ascii_whitespace() || c == ',' {
            i += 1;
        } else if c.is_ascii_alphabetic() {
            flush(cmd, args);
            arity(c);
            if cmd.is_none() {
                assert!(c == 'M' || c == 'm', "path must start with a moveto: {d:?}");
            }
            cmd = Some(c);
            args = 0;
            i += 1;
        } else {
            let start = i;
            if bytes[i] == b'-' || bytes[i] == b'+' {
                i += 1;
            }
            let mut dot = false;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || (bytes[i] == b'.' && !dot)) {
                dot |= bytes[i] == b'.';
                i += 1;
            }
            if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
                i += 1;
                if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
                    i += 1;
                }
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
            d[start..i]
                .parse::<f64>()
                .unwrap_or_else(|_| panic!("bad number {:?} in {d:?}", &d[start..i]));
            assert!(cmd.is_some(), "number before any command in {d:?}");
            args += 1;
        }
    }
    flush(cmd, args);
}

fn check_svg(name: &str, svg: &str) {
    let open_end = svg
        .find('>')
        .unwrap_or_else(|| panic!("{name}: no root tag"));
    let root = &svg[..open_end];
    let root = root
        .strip_prefix("<svg ")
        .unwrap_or_else(|| panic!("{name}: root is not <svg>"));
    let root_attrs = attrs(root);
    let get = |k: &str| {
        root_attrs
            .iter()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.as_str())
    };
    assert_eq!(get("xmlns"), Some("http://www.w3.org/2000/svg"), "{name}");
    assert_eq!(get("viewBox"), Some("0 0 24 24"), "{name}");
    assert_eq!(get("fill"), Some("none"), "{name}");
    let body = svg[open_end + 1..]
        .strip_suffix("</svg>")
        .unwrap_or_else(|| panic!("{name}: no </svg>"));
    let mut rest = body;
    let mut shapes = 0;
    while !rest.is_empty() {
        assert!(rest.starts_with('<'), "{name}: text outside tags: {rest:?}");
        let end = rest
            .find("/>")
            .unwrap_or_else(|| panic!("{name}: unclosed element"));
        let tag = &rest[1..end];
        assert!(
            !tag.contains('<') && !tag.contains('>'),
            "{name}: nested or broken tag {tag:?}"
        );
        let (el, at) = tag.split_once(' ').unwrap_or((tag, ""));
        assert!(
            ["path", "circle", "rect", "line", "polyline", "polygon", "ellipse"].contains(&el),
            "{name}: <{el}>"
        );
        let a = attrs(at);
        for (k, v) in &a {
            if k == "d" {
                check_path(v);
            } else if k == "stroke-width" {
                let w: f64 = v.parse().unwrap();
                assert!(w > 0.0 && w <= 3.0, "{name}: stroke-width {w}");
            } else if [
                "cx", "cy", "r", "rx", "ry", "x", "y", "x1", "y1", "x2", "y2", "width", "height",
            ]
            .contains(&k.as_str())
            {
                v.parse::<f64>()
                    .unwrap_or_else(|_| panic!("{name}: {k}={v:?}"));
            }
        }
        if el == "path" {
            assert!(a.iter().any(|(k, _)| k == "d"), "{name}: path without d");
        }
        shapes += 1;
        rest = &rest[end + 2..];
    }
    assert!(shapes > 0, "{name}: empty svg");
    assert!(svg.contains("currentColor"), "{name}: not tintable");
}

#[test]
fn every_svg_parses() {
    for icon in Icon::all() {
        check_svg(icon.lucide(), icon.svg());
        assert!(!icon.svg_colored("#1f2024").contains("currentColor"));
    }
}

#[test]
fn path_checker_rejects_garbage() {
    assert!(std::panic::catch_unwind(|| check_path("M1 2 L3")).is_err());
    assert!(std::panic::catch_unwind(|| check_path("L1 2")).is_err());
    assert!(std::panic::catch_unwind(|| check_path("M1 2 X3 4")).is_err());
    check_path("M5 15H12C15.7712 15 17.6569 15 18.8284 13.8284C20 12.6569 20 10.7712 20 7V4");
    check_path("M2 2a1 1 0 1 0 2 2Z");
}
