//! The portfolio first pass, held by the source: every clickable is a kit button, link or key; no
//! line between sections but the decided ones; no size, corner or spacing typed off the kit's
//! scales; no underlined link; and no local copy of a kit component.
//!
//! The checks are `#[ignore]`d while their failures are the pass's work list. Run them with
//! `cargo test --test kit_first_pass -- --ignored`. A failure is a gap to fix at its source, or a
//! decided exception that belongs in [`NAMED_ALLOWS`] with the decision it rests on.

#![expect(
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "a test guard: walks source text by byte offsets it finds itself"
)]

use std::fs;
use std::path::{Path, PathBuf};

/// The portfolio's own sheet.
const CSS: &str = include_str!("../assets/main.css");

/// The kit sheets the site inlines, in the order `main.rs` puts them in the head.
fn kit_css() -> String {
    [
        orangui::THEMES_CSS,
        orangui::COMPONENTS_CSS,
        orangui::SITE_CSS,
    ]
    .concat()
}

/// Classes of the kit's own buttons, links and keys. A clickable that carries a class carries
/// one of these. Each must still be styled by the kit (checked), so the list can't rot.
const KIT_CLICKABLE: [&str; 18] = [
    "btn",
    "btn-xs",
    "btn-action",
    "chip",
    "info-button",
    "link-btn",
    "nav-cta",
    "nav-brand",
    "nav-icon",
    "nav-dropdown-item",
    "panel-action",
    "release-card-link",
    "row-link",
    "gallery-nav",
    "hint-close",
    "alert-dialog-cancel",
    "alert-dialog-action",
    "alert-dialog-action-danger",
];

/// Kit controls the site's sheet may place but not repaint.
const KIT_CONTROL: [&str; 21] = [
    "btn",
    "btn-xs",
    "btn-action",
    "btn-icon",
    "chip",
    "stat-chip",
    "tag",
    "info-button",
    "hint-key",
    "link-btn",
    "nav-cta",
    "nav-cta-icon",
    "nav-icon",
    "nav-brand",
    "nav-dropdown-item",
    "panel-action",
    "release-card-link",
    "gallery-nav",
    "chart-tip",
    "collapse-all",
    "alert-dialog-action",
];

/// A kit component's root class, written by hand on an element, and the component to use. `a`
/// and `button` limit the entry to that tag (`Link { class: "link-btn" }` routes inside the site,
/// which `LinkButton` can't).
const KIT_ROOTS: [(&str, &str, &str); 11] = [
    ("*", "feed", "Feed"),
    ("*", "feed-section", "FeedSection"),
    ("*", "page-header", "PageHeader"),
    ("*", "release-card", "ReleaseCard"),
    ("*", "chart-tip", "ChartTip"),
    ("*", "hint-key", "HintKey"),
    ("*", "panel-head", "Panel"),
    ("*", "gallery-footer", "GalleryFooter"),
    ("a", "link-btn", "LinkButton"),
    ("a", "nav-cta", "NavCtaIcon"),
    ("button", "info-button", "InfoButton"),
];

/// Local components named as a kit component, and the kit one. A local one that doesn't render
/// the kit's is a copy of it. The tuple below fails to compile if the kit drops a name.
const KIT_NAMES: [&str; 6] = [
    "Heatmap",
    "PageMeta",
    "Feed",
    "FeedSection",
    "LinkButton",
    "Panel",
];

#[expect(
    dead_code,
    reason = "only compiled, so a renamed kit component breaks the build"
)]
fn kit_names_exist() {
    let _ = (
        orangui::Heatmap,
        orangui::PageMeta,
        orangui::Feed,
        orangui::FeedSection,
        orangui::LinkButton,
        orangui::Panel,
    );
}

/// Components that draw a section of the kit's feed, so the kit's rule goes between two of them.
const KIT_SECTIONS: [&str; 2] = ["FeedSection", "FeedChannel"];

/// Rules that draw a border but no line between sections, each with why. An entry that no longer
/// draws one fails, so the list only shrinks.
const NOT_A_RULE: [(&str, &str); 2] = [
    (".skip-link", "the skip link's focus box, shown only on Tab"),
    (".phone", "the phone mockup's bezel on the Orangui page"),
];

/// Properties that space things apart: the kit's `--space-1..7` set them.
const SPACING_PROPS: [&str; 15] = [
    "padding",
    "padding-left",
    "padding-right",
    "padding-top",
    "padding-bottom",
    "padding-inline",
    "padding-block",
    "margin",
    "margin-left",
    "margin-right",
    "margin-top",
    "margin-bottom",
    "gap",
    "row-gap",
    "column-gap",
];

/// The type scale (house-style Look) in rem: 21, 18, 16, 14 and 12px.
const TYPE_SCALE: [f64; 5] = [1.3125, 1.125, 1.0, 0.875, 0.75];

/// The spacing scale in rem: `--space-1..7`.
const SPACE_SCALE: [f64; 7] = [0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0];

/// Whether every hand-typed length in `value` is one of `scale`'s steps (px read at 16 to the rem).
fn on_scale(value: &str, scale: &[f64]) -> bool {
    literal_lengths(value).iter().all(|(figure, unit)| {
        let rem = if *unit == "px" {
            figure / 16.0
        } else {
            *figure
        };
        figure.abs() < f64::EPSILON || scale.iter().any(|step| (step - rem).abs() < 1e-6)
    })
}

/// Properties that size or corner a control. The kit's button scale sets them.
const SIZE_PROPS: [&str; 4] = ["width", "height", "min-width", "min-height"];

/// Rules whose corner is no container, chip or button, each with why: the scope
/// `tests/one_radius.rs` already keeps out. An entry that sets no radius now fails.
const NOT_A_CONTROL_CORNER: [(&str, &str); 6] = [
    (".phone", "the phone mockup's bezel"),
    (".phone::after", "the phone mockup's notch"),
    (".phone-viewport", "the phone mockup's glass"),
    (
        ".theme-wrapper .phone-screen .settings-list",
        "the kit's settings list scaled down inside the phone",
    ),
    (".flow ul.facts li::before", "a list bullet, a round dot"),
    (
        ".footer-built-repo:focus-visible",
        "a text link's focus ring, which follows its text",
    ),
];

/// Rules that size something other than a control's box, each with why.
const NOT_A_CONTROL_SIZE: [(&str, &str); 1] = [(
    ":is(button, [role=\"button\"], .chip, a.tag, a.nav-cta, a.panel-action, a.nav-brand)::after",
    "the 44px touch target around every control",
)];

/// The radii a rule may set: the kit's panel and chip radii.
const RADII: [&str; 2] = ["var(--panel-radius)", "var(--chip-radius)"];

/// Properties that paint a control: the kit's fill, shadow and corner.
const PAINT_PROPS: [&str; 6] = [
    "background",
    "background-color",
    "box-shadow",
    "border-radius",
    "corner-shape",
    "filter",
];

/// Tags and components an rsx element can open with.
const TAGS: [&str; 40] = [
    "a",
    "article",
    "button",
    "circle",
    "code",
    "div",
    "footer",
    "form",
    "g",
    "h1",
    "h2",
    "h3",
    "h4",
    "header",
    "hr",
    "img",
    "input",
    "label",
    "li",
    "line",
    "main",
    "nav",
    "ol",
    "p",
    "path",
    "pre",
    "rect",
    "section",
    "span",
    "svg",
    "table",
    "td",
    "text",
    "tr",
    "ul",
    "Link",
    "FeedSection",
    "FeedChannel",
    "KitSection",
    "Feed",
];

/// Guard items decided as kept: (check, the item as the check reports it with its line number
/// dropped, why, the decision it rests on). An entry matches only that item, and one that no
/// longer matches anything fails, so the list only shrinks.
const NAMED_ALLOWS: [(&str, &str, &str, &str); 20] = [
    (
        TYPE,
        "main.css .home .intro { font-size: 1.25rem }",
        "Home's one intro paragraph at 20px",
        "portfolio/decisions.md composer calls (Scotty 2026-12-20): Home text sizes stay per the A5 mock",
    ),
    (
        TYPE,
        "main.css .home .prow .project-row p { font-size: 1.0625rem }",
        "Home's project lines at 17px",
        "portfolio/decisions.md composer calls (Scotty 2026-12-20): Home text sizes stay per the A5 mock",
    ),
    (
        TYPE,
        "main.css .home .prow .project-row h2 { font-size: 2rem }",
        "Home's project names at 2rem",
        "portfolio/decisions.md lead 198 (2026-12-19): names stay 2rem, 1.75rem at 390, as on the passed mock",
    ),
    (
        TYPE,
        "main.css .home .prow .project-row h2 { font-size: 1.75rem }",
        "Home's project names at 1.75rem on a phone",
        "portfolio/decisions.md lead 198 (2026-12-19): names stay 2rem, 1.75rem at 390, as on the passed mock",
    ),
    (
        LINES,
        "main.css .nav-wrapper { border-bottom: 1px solid var(--border-secondary) }",
        "the full-bleed line under the header",
        "house-rules Header separation picked (Scotty 2026-12-10)",
    ),
    (
        LINES,
        "main.css .content:has(.home) + .site-footer::before { a 1px painted line }",
        "Home's full-bleed line above the footer, closing its feed",
        "portfolio/decisions.md Home A5 (Scotty 2026-12-10)",
    ),
    (
        LINES,
        "src/pages/home.rs: the kit draws a line between its 2 or more feed sections",
        "Home's full-bleed lines between its sections",
        "portfolio/decisions.md Home A5 (Scotty 2026-12-10)",
    ),
    (
        LINES,
        "src/pages/contribute.rs: the kit draws a line between its 2 or more feed sections",
        "the lines between Contribute's FeedChannel channels, which P1 keeps",
        "ui-decisions portfolio/first-pass/p-calls.md line 38, After lead 236 (composer 2026-12-21)",
    ),
    (
        "clickables",
        "src/main.rs <a class=\"skip-link\">",
        "the skip link, shown only on Tab; the kit has none yet",
        "ui-decisions portfolio/first-pass/p-calls.md line 8, P4 (composer 2026-12-20)",
    ),
    (
        "local copies",
        "main.css .skip-link { border-radius: var(--chip-radius) }: paints the site's own .skip-link, not a kit control",
        "the skip link's corner, shown only on Tab; the kit has none yet",
        "ui-decisions portfolio/first-pass/p-calls.md line 8, P4 (composer 2026-12-20)",
    ),
    (
        "local copies",
        "main.css .skip-link { background: var(--bg-primary) }: paints the site's own .skip-link, not a kit control",
        "the skip link's fill, shown only on Tab; the kit has none yet",
        "ui-decisions portfolio/first-pass/p-calls.md line 8, P4 (composer 2026-12-20)",
    ),
    (
        "clickables",
        "src/components/benchmark.rs <rect class=\"bench-hit\">",
        "the Steller chart's hit areas, chart interaction rather than a control",
        "ui-decisions portfolio/first-pass/p-calls.md line 6, P2 (composer 2026-12-20)",
    ),
    (
        "clickables",
        "src/components/orangui_showcase.rs <rect class=\"commits-hit\">",
        "the Orangui page chart's hit areas, chart interaction rather than a control",
        "ui-decisions portfolio/first-pass/p-calls.md line 6, P2 (composer 2026-12-20)",
    ),
    (
        SPACING,
        "main.css .hand-slot { margin-left: -105px } (off the scale)",
        "the hand's card overlap: half a 210px card, so the fan centers on the slot",
        "ui-decisions portfolio/first-pass/p-calls.md line 20, P5 (composer 2026-12-20)",
    ),
    (
        SPACING,
        "main.css .hand-slot { margin-left: -75px } (off the scale)",
        "the hand's card overlap on a phone: half a 150px card",
        "ui-decisions portfolio/first-pass/p-calls.md line 20, P5 (composer 2026-12-20)",
    ),
    (
        SPACING,
        "main.css .chart-scroll { padding-top: 2.25rem } (off the scale)",
        "room inside the sideways-scrolling chart for the hover tip over its top row",
        "ui-decisions portfolio/first-pass/p-calls.md line 20, P5 (composer 2026-12-20)",
    ),
    (
        SPACING,
        "main.css .chart-scroll { margin-top: -2.25rem } (off the scale)",
        "gives the tip's room back to the page, so the chart sits where it would without it",
        "ui-decisions portfolio/first-pass/p-calls.md line 20, P5 (composer 2026-12-20)",
    ),
    (
        TYPE,
        "main.css .orangutan-frame { font-size: clamp(0.28rem, 0.74vw, 0.68rem) }",
        "the orangutan art's fluid size: brand art scaled to its window, not text",
        "ui-decisions portfolio/first-pass/p-calls.md line 20, After lead 229 (composer 2026-12-20)",
    ),
    (
        "local copies",
        "src/components/heatmap.rs fn Heatmap is a local copy of orangui::Heatmap",
        "the site's small, quiet heatmap on the kit's HeatGrid, date only; the kit's Heatmap carries zwipe's readout",
        "ui-decisions portfolio/first-pass/p-calls.md line 10, P6 (composer 2026-12-20)",
    ),
    (
        "local copies",
        "src/components/orangui_phone.rs <header class=\"page-header\"> draws the kit's PageHeader by hand",
        "the phone mock's header keeps the page to one h1; the kit's PageHeader always renders an h1",
        "ui-decisions portfolio/first-pass/p-calls.md line 39, After lead 236 (composer 2026-12-21)",
    ),
];

/// The checks a [`NAMED_ALLOWS`] entry names.
const LINES: &str = "lines";
const SPACING: &str = "spacing";
const TYPE: &str = "type";

/// A reported item with its `:line` dropped, as [`NAMED_ALLOWS`] names it.
fn without_line(item: &str) -> String {
    for ext in [".rs:", ".css:"] {
        if let Some(at) = item.find(ext) {
            let cut = at + ext.len();
            let digits = item[cut..].chars().take_while(char::is_ascii_digit).count();
            if digits > 0 {
                return format!("{}{}", &item[..cut - 1], &item[cut + digits..]);
            }
        }
    }
    item.to_owned()
}

/// `found` less the items `check`'s named allows keep, plus each of its allows that matched
/// nothing.
fn unallowed(check: &str, found: Vec<String>) -> Vec<String> {
    let allows: Vec<&str> = NAMED_ALLOWS
        .iter()
        .filter(|(c, ..)| *c == check)
        .map(|(_, item, ..)| *item)
        .collect();
    let mut used = Vec::new();
    let mut left: Vec<String> = found
        .into_iter()
        .filter(|f| {
            let item = without_line(f);
            let hit = allows.iter().any(|a| *a == item);
            if hit {
                used.push(item);
            }
            !hit
        })
        .collect();
    for stale in allows.iter().filter(|a| !used.iter().any(|u| u == *a)) {
        left.push(format!(
            "{stale} is a named allow for {check} but is not reported now: drop it from NAMED_ALLOWS"
        ));
    }
    left
}

/// A source file with its code split from its strings and comments.
struct Source {
    path: String,
    text: String,
    /// The text with every comment and every string's contents blanked to spaces, so braces and
    /// names in it are code. Byte offsets match `text`.
    code: String,
    /// The byte range of each string literal's contents.
    strings: Vec<(usize, usize)>,
}

impl Source {
    fn line(&self, at: usize) -> usize {
        self.text[..at].matches('\n').count() + 1
    }

    /// The words of every string literal between `from` and `to`, format holes dropped.
    fn words(&self, from: usize, to: usize) -> Vec<String> {
        self.strings
            .iter()
            .filter(|(s, e)| *s >= from && *e <= to)
            .flat_map(|(s, e)| {
                self.text[*s..*e]
                    .split_whitespace()
                    .filter(|w| !w.contains('{'))
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

/// Splits `text` into code and strings: comments and string contents become spaces in the code.
/// Raw strings, byte strings and char literals are told apart from lifetimes.
fn split(text: &str) -> (String, Vec<(usize, usize)>) {
    let b = text.as_bytes();
    let mut code = b.to_vec();
    let mut strings = Vec::new();
    let mut i = 0;
    let blank = |code: &mut Vec<u8>, from: usize, to: usize| {
        for c in code.iter_mut().take(to).skip(from) {
            if *c != b'\n' {
                *c = b' ';
            }
        }
    };
    while i < b.len() {
        let rest = &b[i..];
        if rest.starts_with(b"//") {
            let end = rest
                .iter()
                .position(|c| *c == b'\n')
                .map_or(b.len(), |e| i + e);
            blank(&mut code, i, end);
            i = end;
        } else if rest.starts_with(b"/*") {
            let end = text[i + 2..].find("*/").map_or(b.len(), |e| i + 2 + e + 2);
            blank(&mut code, i, end);
            i = end;
        } else if (rest.starts_with(b"r\"") || rest.starts_with(b"r#"))
            && (i == 0 || !b[i - 1].is_ascii_alphanumeric() && b[i - 1] != b'_')
        {
            let hashes = rest[1..].iter().take_while(|c| **c == b'#').count();
            if rest.get(1 + hashes) != Some(&b'"') {
                i += 1;
                continue;
            }
            let open = i + 2 + hashes;
            let close = format!("\"{}", "#".repeat(hashes));
            let end = text[open..].find(&close).map_or(b.len(), |e| open + e);
            blank(&mut code, open, end);
            strings.push((open, end));
            i = end + close.len();
        } else if rest[0] == b'"' {
            let open = i + 1;
            let mut j = open;
            while j < b.len() && b[j] != b'"' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            let end = j.min(b.len());
            blank(&mut code, open, end);
            strings.push((open, end));
            i = end + 1;
        } else if rest[0] == b'\'' {
            // A char literal is ' then one char or an escape then '; anything else is a lifetime.
            let len = if rest.get(1) == Some(&b'\\') {
                rest[2..].iter().position(|c| *c == b'\'').map(|p| p + 3)
            } else {
                text[i + 1..]
                    .chars()
                    .next()
                    .map(char::len_utf8)
                    .filter(|n| rest.get(1 + n) == Some(&b'\''))
                    .map(|n| n + 2)
            };
            match len {
                Some(n) => {
                    blank(&mut code, i + 1, i + n - 1);
                    i += n;
                }
                None => i += 1,
            }
        } else {
            i += 1;
        }
    }
    (String::from_utf8_lossy(&code).into_owned(), strings)
}

/// Every Rust file under `src/`, its `#[cfg(test)] mod` cut off.
fn ui_sources() -> Vec<Source> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.join("src");
    let mut files = Vec::new();
    collect(&root, &mut files);
    assert!(
        files.len() > 10,
        "only {} sources under {}: the guard would pass on nothing",
        files.len(),
        root.display()
    );
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let full = fs::read_to_string(&path).unwrap_or_default();
            let text = full
                .find("\n#[cfg(test)]\nmod ")
                .map_or(full.as_str(), |at| &full[..at])
                .to_owned();
            let (code, strings) = split(&text);
            let path = path
                .strip_prefix(manifest)
                .unwrap_or(&path)
                .display()
                .to_string();
            Source {
                path,
                text,
                code,
                strings,
            }
        })
        .collect()
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// One rsx element: its tag, where its `{` sits, and its own attributes (not its children's).
struct Element {
    tag: String,
    open: usize,
    attrs: Vec<(String, usize, usize)>,
}

impl Element {
    fn attr(&self, name: &str) -> Option<(usize, usize)> {
        self.attrs
            .iter()
            .find(|(n, _, _)| n == name)
            .map(|(_, s, e)| (*s, *e))
    }
}

/// The byte just past the `}` that closes the `{` at `open`.
fn close_of(code: &[u8], open: usize) -> usize {
    let mut depth = 0usize;
    for (at, c) in code.iter().enumerate().skip(open) {
        match c {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return at + 1;
                }
            }
            _ => {}
        }
    }
    code.len()
}

/// Every rsx element in `src`: a tag name followed by `{`, standing where an element can.
fn elements(src: &Source) -> Vec<Element> {
    let code = src.code.as_bytes();
    let mut out = Vec::new();
    for (open, _) in src.code.match_indices('{') {
        let head = src.code[..open].trim_end();
        let start = head
            .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .map_or(0, |p| p + 1);
        let tag = &head[start..];
        if !TAGS.contains(&tag) {
            continue;
        }
        let before = head[..start].trim_end();
        if !(before.is_empty()
            || before.ends_with('{')
            || before.ends_with('}')
            || before.ends_with(',')
            || before.ends_with(')')
            || before.ends_with('"'))
        {
            continue;
        }
        let end = close_of(code, open);
        out.push(Element {
            tag: tag.to_owned(),
            open,
            attrs: attrs(&src.code, open + 1, end.saturating_sub(1)),
        });
    }
    out
}

/// The `name: value` pairs at the top level of an element's body.
fn attrs(code: &str, from: usize, to: usize) -> Vec<(String, usize, usize)> {
    let b = code.as_bytes();
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut at = from;
    while at < to {
        match b[at] {
            b'{' | b'(' | b'[' => depth += 1,
            b'}' | b')' | b']' => depth -= 1,
            b':' if depth == 0 && b.get(at + 1) != Some(&b':') && b[at - 1] != b':' => {
                let head = code[from..at].trim_end();
                let start = head
                    .rfind(|c: char| {
                        !(c.is_ascii_alphanumeric() || c == '_' || c == '"' || c == '-')
                    })
                    .map_or(0, |p| p + 1);
                let name = head[start..].trim_matches('"').to_owned();
                let mut d = 0i32;
                let mut end = at + 1;
                while end < to {
                    match b[end] {
                        b'{' | b'(' | b'[' => d += 1,
                        b'}' | b')' | b']' => d -= 1,
                        b',' if d == 0 => break,
                        _ => {}
                    }
                    end += 1;
                }
                out.push((name, at + 1, end));
                at = end;
                continue;
            }
            _ => {}
        }
        at += 1;
    }
    out
}

/// The classes an element can wear, each once (both arms of a `class: if`).
fn classes(src: &Source, el: &Element) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let Some((from, to)) = el.attr("class") else {
        return out;
    };
    for word in src.words(from, to) {
        if !out.contains(&word) {
            out.push(word);
        }
    }
    out
}

fn clickable(src: &Source, el: &Element) -> bool {
    matches!(el.tag.as_str(), "button" | "a" | "Link")
        || el.attr("onclick").is_some()
        || el
            .attr("role")
            .is_some_and(|(s, e)| src.words(s, e).iter().any(|w| w == "button"))
}

/// Whether `selector` names the class `class` (as `.class`, not as part of a longer name).
fn names_class(selector: &str, class: &str) -> bool {
    let needle = format!(".{class}");
    selector.match_indices(&needle).any(|(at, _)| {
        selector[at + needle.len()..]
            .chars()
            .next()
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
    })
}

/// Every class a stylesheet's selectors name.
fn sheet_classes(css: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for rule in rules(css) {
        for (at, _) in rule.selector.match_indices('.') {
            let name: String = rule.selector[at + 1..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if !name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit()) {
                out.push(name);
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The figures of each hand-typed length (a px, rem or em number) in a value, with their unit.
fn literal_lengths(value: &str) -> Vec<(f64, &'static str)> {
    let mut out = Vec::new();
    let b = value.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let starts = (b[i].is_ascii_digit() || b[i] == b'.')
            && (i == 0
                || !(b[i - 1].is_ascii_alphanumeric()
                    || b[i - 1] == b'-' && i > 1 && b[i - 2].is_ascii_alphanumeric()));
        if !starts {
            i += 1;
            continue;
        }
        let end = value[i..]
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .map_or(value.len(), |e| i + e);
        let figure: f64 = value[i..end].parse().unwrap_or(0.0);
        let unit = ["rem", "px", "em"]
            .into_iter()
            .find(|u| value[end..].starts_with(u))
            .filter(|u| {
                value[end + u.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| !c.is_ascii_alphanumeric())
            });
        if let Some(unit) = unit {
            out.push((figure, unit));
        }
        i = end.max(i + 1);
    }
    out
}

/// A length typed by hand that a scale should name: nonzero, not a hairline (0.15rem or 2px and
/// under, the kit's own exception), and not in `em`, which follows its own text.
fn off_scale_length(value: &str) -> bool {
    literal_lengths(value).iter().any(|(figure, unit)| {
        let hairline = match *unit {
            "rem" => *figure <= 0.15,
            "px" => *figure <= 2.0,
            _ => true,
        };
        *figure > 0.0 && !hairline
    })
}

/// One style rule of a sheet: its selector, its body and the line its selector ends on.
struct Rule {
    selector: String,
    body: String,
    line: usize,
}

/// `css` without its comments, the same length so offsets and lines still line up.
fn without_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        let end = rest[start..]
            .find("*/")
            .map_or(rest.len(), |e| start + e + 2);
        out.extend(
            rest[start..end]
                .chars()
                .map(|c| if c == '\n' { '\n' } else { ' ' }),
        );
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// Every style rule in `css`, at-rules looked inside.
fn rules(css: &str) -> Vec<Rule> {
    let css = without_comments(css);
    let mut out = Vec::new();
    let mut heads: Vec<(String, usize)> = Vec::new();
    let mut start = 0;
    for (at, c) in css.char_indices() {
        match c {
            '{' => {
                let line = css[..at].matches('\n').count() + 1;
                heads.push((css[start..at].trim().to_owned(), line));
                start = at + 1;
            }
            '}' => {
                if let Some((head, line)) = heads.pop()
                    && !head.starts_with('@')
                {
                    out.push(Rule {
                        selector: head.split_whitespace().collect::<Vec<_>>().join(" "),
                        body: css[start..at].to_owned(),
                        line,
                    });
                }
                start = at + 1;
            }
            _ => {}
        }
    }
    out
}

/// The declarations of a rule as (property, value), whitespace squeezed.
fn declarations(rule: &Rule) -> Vec<(String, String)> {
    rule.body
        .split(';')
        .filter_map(|d| {
            let (name, value) = d.split_once(':')?;
            let name = name.trim();
            if name.is_empty() || name.contains('{') {
                return None;
            }
            let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
            Some((name.to_owned(), value))
        })
        .collect()
}

fn draws_a_line(property: &str, value: &str) -> bool {
    let border = property.starts_with("border")
        && !matches!(
            property,
            "border-radius" | "border-collapse" | "border-spacing" | "border-color"
        )
        && ["solid", "dashed", "dotted", "double"]
            .iter()
            .any(|s| value.contains(s))
        && !value.contains("transparent");
    let shadow_line = property == "box-shadow" && value.contains("inset") && value.contains("1px");
    border || shadow_line
}

/// A rule that paints a 1px-high box: a line drawn as a background.
fn paints_a_line(rule: &Rule) -> bool {
    let decls = declarations(rule);
    let has = |p: &str, v: &str| decls.iter().any(|(n, val)| n == p && val == v);
    has("height", "1px")
        && decls
            .iter()
            .any(|(n, v)| n.starts_with("background") && v != "none" && v != "transparent")
}

/// Every class a clickable or the kit's controls wear, the site's own and the kit's.
fn control_classes() -> Vec<String> {
    let mut controls: Vec<String> = KIT_CONTROL.iter().map(|c| (*c).to_owned()).collect();
    for src in ui_sources() {
        for el in elements(&src) {
            if clickable(&src, &el) {
                controls.extend(classes(&src, &el));
            }
        }
    }
    controls.retain(|c| !matches!(c.as_str(), "on" | "active" | "selected" | "lit" | "held"));
    controls.sort();
    controls.dedup();
    controls
}

/// The innermost `{` that encloses byte `at`.
fn enclosing_open(code: &str, at: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in code[..at].char_indices().rev() {
        match c {
            '}' => depth += 1,
            '{' if depth == 0 => return Some(i),
            '{' => depth -= 1,
            _ => {}
        }
    }
    None
}

fn report(what: &str, rule: &str, found: &[String]) {
    assert!(
        found.is_empty(),
        "{} {what} ({rule}):\n{}",
        found.len(),
        found.join("\n")
    );
}

#[test]
#[ignore = "the first pass's work list: run with --ignored"]
fn every_clickable_is_a_kit_button_link_or_key() {
    let kit = sheet_classes(&kit_css());
    let mut found = Vec::new();
    for class in KIT_CLICKABLE {
        if !kit.iter().any(|k| k == class) {
            found.push(format!(
                "KIT_CLICKABLE lists .{class}, which the kit no longer styles"
            ));
        }
    }
    for src in ui_sources() {
        for el in elements(&src) {
            if !clickable(&src, &el) {
                continue;
            }
            let class = classes(&src, &el);
            let text_link =
                matches!(el.tag.as_str(), "a" | "Link") && class.iter().all(|c| c == "active");
            let kit_class = class.iter().any(|c| KIT_CLICKABLE.contains(&c.as_str()));
            if !(text_link || kit_class) {
                found.push(format!(
                    "{}:{} <{} class=\"{}\">",
                    src.path,
                    src.line(el.open),
                    el.tag,
                    class.join(" ")
                ));
            }
        }
    }
    report(
        "clickables that are not a kit button, link or key",
        "a plain text link, or orangui's Button, IconButton, Chip, InfoButton, LinkButton or NavCtaIcon",
        &unallowed("clickables", found),
    );
}

#[test]
#[ignore = "the first pass's work list: run with --ignored"]
fn no_line_between_sections_but_the_decided_ones() {
    let mut found = Vec::new();
    let mut unused: Vec<&str> = NOT_A_RULE.iter().map(|(s, _)| *s).collect();
    for rule in rules(CSS) {
        let mut lines: Vec<String> = declarations(&rule)
            .into_iter()
            .filter(|(p, v)| draws_a_line(p, v))
            .map(|(p, v)| format!("{p}: {v}"))
            .collect();
        if paints_a_line(&rule) {
            lines.push("a 1px painted line".to_owned());
        }
        for line in lines {
            if NOT_A_RULE.iter().any(|(s, _)| *s == rule.selector) {
                unused.retain(|s| *s != rule.selector);
                continue;
            }
            found.push(format!(
                "main.css:{} {} {{ {line} }}",
                rule.line, rule.selector
            ));
        }
    }
    let sources = ui_sources();
    // A local component whose root is a kit feed section draws the kit's line too.
    let mut section_tags: Vec<String> = KIT_SECTIONS.iter().map(|s| (*s).to_owned()).collect();
    for src in &sources {
        for (at, _) in src.code.match_indices("#[component]") {
            let Some(open) = src.code[at..].find('{').map(|o| at + o) else {
                continue;
            };
            let name = src.code[at..open]
                .split("fn ")
                .nth(1)
                .and_then(|s| s.split('(').next())
                .unwrap_or_default()
                .trim()
                .to_owned();
            let end = close_of(src.code.as_bytes(), open);
            let roots_a_section = elements(src).iter().any(|el| {
                el.open > open
                    && el.open < end
                    && (KIT_SECTIONS.contains(&el.tag.as_str())
                        || classes(src, el).iter().any(|c| c == "feed-section"))
            });
            if roots_a_section && !name.is_empty() {
                section_tags.push(name);
            }
        }
    }
    for src in &sources {
        let els = elements(src);
        let mut sections = 0;
        for el in &els {
            let styled = el
                .attr("style")
                .is_some_and(|(s, e)| src.words(s, e).join(" ").contains("border"));
            if el.tag == "hr" || styled {
                found.push(format!(
                    "{}:{} <{}> draws a line",
                    src.path,
                    src.line(el.open),
                    el.tag
                ));
            }
            let is_section = section_tags.contains(&el.tag)
                || classes(src, el).iter().any(|c| c == "feed-section");
            if is_section {
                let in_loop = enclosing_open(&src.code, el.open).is_some_and(|o| {
                    let head = src.code[..o].trim_end();
                    let stmt = head.rsplit(['{', '}']).next().unwrap_or_default();
                    stmt.trim_start().starts_with("for ")
                });
                sections += if in_loop { 2 } else { 1 };
            }
        }
        if sections >= 2 {
            found.push(format!(
                "{}: the kit draws a line between its 2 or more feed sections",
                src.path
            ));
        }
    }
    for stale in unused {
        found.push(format!(
            "{stale} is listed in NOT_A_RULE but draws no border now: drop it from the list"
        ));
    }
    report(
        "lines between sections",
        "house-style Look: a heading and spacing part sections; full-bleed lines only under the header and on Home (A5)",
        &unallowed(LINES, found),
    );
}

#[test]
#[ignore = "the first pass's work list: run with --ignored"]
fn spacing_names_a_step_of_the_kit_scale() {
    let mut found = Vec::new();
    for rule in rules(CSS) {
        for (property, value) in declarations(&rule) {
            if SPACING_PROPS.contains(&property.as_str()) && off_scale_length(&value) {
                let kind = if on_scale(&value, &SPACE_SCALE) {
                    "a step typed as a figure"
                } else {
                    "off the scale"
                };
                found.push(format!(
                    "main.css:{} {} {{ {property}: {value} }} ({kind})",
                    rule.line, rule.selector
                ));
            }
        }
    }
    report(
        "spacings typed by hand",
        "every padding, margin and gap names var(--space-1..7): 4, 8, 12, 16, 24, 32, 48px",
        &unallowed(SPACING, found),
    );
}

#[test]
#[ignore = "the first pass's work list: run with --ignored"]
fn type_sizes_sit_on_the_type_scale() {
    let mut found = Vec::new();
    for rule in rules(CSS) {
        for (property, value) in declarations(&rule) {
            if property != "font-size" || value.contains("var(") {
                continue;
            }
            if !on_scale(&value, &TYPE_SCALE) {
                found.push(format!(
                    "main.css:{} {} {{ font-size: {value} }}",
                    rule.line, rule.selector
                ));
            }
        }
    }
    report(
        "type sizes off the scale",
        "house-style Look: h1 21px, h2 18px, h3 16px, body 14px, small 12px",
        &unallowed(TYPE, found),
    );
}

#[test]
#[ignore = "the first pass's work list: run with --ignored"]
fn no_control_is_sized_or_cornered_by_hand() {
    let controls = control_classes();
    let mut found = Vec::new();
    let mut unused: Vec<&str> = NOT_A_CONTROL_CORNER
        .iter()
        .chain(NOT_A_CONTROL_SIZE.iter())
        .map(|(s, _)| *s)
        .collect();
    for rule in rules(CSS) {
        let control = controls.iter().find(|c| names_class(&rule.selector, c));
        let corner_kept = NOT_A_CONTROL_CORNER
            .iter()
            .any(|(s, _)| *s == rule.selector);
        let size_kept = NOT_A_CONTROL_SIZE.iter().any(|(s, _)| *s == rule.selector);
        for (property, value) in declarations(&rule) {
            let corner = property == "border-radius" && !RADII.contains(&value.as_str());
            let size = SIZE_PROPS.contains(&property.as_str()) && off_scale_length(&value);
            if (corner && corner_kept) || (size && size_kept) {
                unused.retain(|s| *s != rule.selector);
                continue;
            }
            if corner {
                found.push(format!(
                    "main.css:{} {} {{ border-radius: {value} }} (a corner off the kit's radii)",
                    rule.line, rule.selector
                ));
            } else if let Some(control) = control
                && size
            {
                found.push(format!(
                    "main.css:{} {} {{ {property}: {value} }} (.{control})",
                    rule.line, rule.selector
                ));
            }
        }
    }
    for stale in unused {
        found.push(format!(
            "{stale} is kept as no control but no longer sizes or corners one: drop it from the list"
        ));
    }
    report(
        "control sizes or corners typed by hand",
        "the kit's button scale sets them: --control-sm/md/lg, --panel-radius and --chip-radius",
        &found,
    );
}

#[test]
#[ignore = "the first pass's work list: run with --ignored"]
fn no_link_is_underlined() {
    let mut found = Vec::new();
    for rule in rules(CSS) {
        for (property, value) in declarations(&rule) {
            if property.starts_with("text-decoration") && value.contains("underline") {
                found.push(format!(
                    "main.css:{} {} {{ {property}: {value} }}",
                    rule.line, rule.selector
                ));
            }
        }
    }
    for src in ui_sources() {
        for el in elements(&src) {
            let underlined = el
                .attr("style")
                .is_some_and(|(s, e)| src.words(s, e).join(" ").contains("underline"));
            if underlined {
                found.push(format!(
                    "{}:{} <{}> underlines",
                    src.path,
                    src.line(el.open),
                    el.tag
                ));
            }
        }
    }
    report(
        "underlined links",
        "house-style Look: links are accent text with a subtle hover, never underlined",
        &found,
    );
}

#[test]
#[ignore = "the first pass's work list: run with --ignored"]
fn the_site_keeps_no_local_copy_of_a_kit_component() {
    let kit = sheet_classes(&kit_css());
    let mut found = Vec::new();
    for src in ui_sources() {
        let els = elements(&src);
        for el in &els {
            let class = classes(&src, el);
            for (tag, root, component) in KIT_ROOTS {
                if (tag == "*" || tag == el.tag) && class.iter().any(|c| c == root) {
                    found.push(format!(
                        "{}:{} <{} class=\"{}\"> draws the kit's {component} by hand",
                        src.path,
                        src.line(el.open),
                        el.tag,
                        class.join(" ")
                    ));
                }
            }
        }
        for (at, _) in src.code.match_indices("#[component]") {
            let Some(open) = src.code[at..].find('{').map(|o| at + o) else {
                continue;
            };
            let name = src.code[at..open]
                .split("fn ")
                .nth(1)
                .and_then(|s| s.split('(').next())
                .unwrap_or_default()
                .trim()
                .to_owned();
            let end = close_of(src.code.as_bytes(), open);
            let calls_kit = src.code[open..end].contains(&format!("{name} {{"))
                || src.code[open..end].contains(&format!("orangui::{name}"));
            if KIT_NAMES.contains(&name.as_str()) && !calls_kit {
                found.push(format!(
                    "{}:{} fn {name} is a local copy of orangui::{name}",
                    src.path,
                    src.line(at)
                ));
            }
        }
    }
    let local: Vec<String> = control_classes()
        .into_iter()
        .filter(|c| !kit.contains(c))
        .collect();
    for rule in rules(CSS) {
        let own = local.iter().find(|c| names_class(&rule.selector, c));
        let kit_control = KIT_CONTROL.iter().find(|c| names_class(&rule.selector, c));
        for (property, value) in declarations(&rule) {
            if !PAINT_PROPS.contains(&property.as_str()) {
                continue;
            }
            if let Some(own) = own {
                found.push(format!(
                    "main.css:{} {} {{ {property}: {value} }}: paints the site's own .{own}, not a kit control",
                    rule.line, rule.selector
                ));
            } else if let Some(kit_control) = kit_control {
                found.push(format!(
                    "main.css:{} {} {{ {property}: {value} }}: repaints the kit's .{kit_control}",
                    rule.line, rule.selector
                ));
            }
        }
    }
    report(
        "local copies of kit components",
        "use orangui's component and its own look",
        &unallowed("local copies", found),
    );
}

#[test]
fn the_splitter_tells_code_from_strings_and_comments() {
    let text = "let a = \"{x}\"; // {\n/* } */ let c = '{'; fn f<'a>() {} r#\"}\"#";
    let (code, strings) = split(text);
    assert_eq!(code.matches('{').count(), 1, "{code}");
    assert_eq!(code.matches('}').count(), 1, "{code}");
    assert_eq!(strings.len(), 2, "{strings:?}");
    assert_eq!(code.len(), text.len());
}

#[test]
fn the_guard_sees_planted_violations() {
    let text = "rsx! { div { class: \"row\", onclick: move |_| {}, span { \"x\" } } button { class: \"own\", \"+1\" } a { href: \"/\", \"text\" } Link { to: Route::Home {}, class: \"project-row\", \"x\" } for s in all { FeedSection { \"y\" } } }".to_owned();
    let (code, strings) = split(&text);
    let src = Source {
        path: "plant.rs".to_owned(),
        text,
        code,
        strings,
    };
    let els = elements(&src);
    let tags: Vec<&str> = els.iter().map(|e| e.tag.as_str()).collect();
    assert_eq!(tags, ["div", "span", "button", "a", "Link", "FeedSection"]);
    assert!(clickable(&src, &els[0]) && !clickable(&src, &els[1]) && clickable(&src, &els[2]));
    assert_eq!(classes(&src, &els[4]), ["project-row"]);
    let open = enclosing_open(&src.code, els[5].open).unwrap_or_default();
    assert!(src.code[..open].trim_end().ends_with("in all"));
    assert!(draws_a_line(
        "border-bottom",
        "1px solid var(--border-secondary)"
    ));
    assert!(!draws_a_line("border", "0"));
    assert!(off_scale_length("0.5rem 0.9rem"));
    assert!(off_scale_length("calc(10px * var(--corner-scale, 1))"));
    assert!(!off_scale_length("var(--space-2)"));
    assert!(!off_scale_length("0 0 .15rem"));
    assert!(!off_scale_length("0.3em"));
    assert!(!off_scale_length("-1px"));
    assert!(!off_scale_length("var(--space-2) calc(var(--x) - 1px)"));
    assert!(on_scale(".75rem", &TYPE_SCALE) && on_scale("12px", &TYPE_SCALE));
    assert!(!on_scale("0.85rem", &TYPE_SCALE) && !on_scale("11px", &TYPE_SCALE));
    assert!(on_scale("0 0 .75rem", &SPACE_SCALE) && !on_scale("0.5rem 0.9rem", &SPACE_SCALE));
    assert!(names_class(".kit-row .btn-xs", "btn-xs") && !names_class(".btn-xs-x", "btn-xs"));
    let rule = Rule {
        selector: ".x::before".to_owned(),
        body: "height: 1px; background: var(--border-secondary)".to_owned(),
        line: 1,
    };
    assert!(paints_a_line(&rule));
    assert_eq!(without_line("main.css:12 .a { b }"), "main.css .a { b }");
    assert_eq!(without_line("src/a.rs:9 x"), "src/a.rs x");
}
