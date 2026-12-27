//! Highlights the code snippets in `src/data.rs` and the Home page's excerpt
//! in `src/home_rows.rs` and the demos' in `src/action_importer_demo.rs`, `src/advent_demo.rs`, `src/chickadee_crash.rs`,
//! `src/chickadee_demo.rs`, `src/field_builder_demo.rs`, `src/gotcha_demo.rs`,
//! `src/heron_demo.rs`, `src/marvin_demo.rs`, `src/steller_demo.rs`, `src/upsee_demo.rs` and
//! `src/zwipe_demo.rs`, and writes them to `$OUT_DIR/highlighted.rs`, which `CodeBlock` includes.

use std::fmt::Write;

#[path = "build/highlight.rs"]
mod highlight;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=src/data.rs");
    println!("cargo::rerun-if-changed=src/home_rows.rs");
    println!("cargo::rerun-if-changed=src/action_importer_demo.rs");
    println!("cargo::rerun-if-changed=src/advent_demo.rs");
    println!("cargo::rerun-if-changed=src/chickadee_crash.rs");
    println!("cargo::rerun-if-changed=src/chickadee_demo.rs");
    println!("cargo::rerun-if-changed=src/field_builder_demo.rs");
    println!("cargo::rerun-if-changed=src/gotcha_demo.rs");
    println!("cargo::rerun-if-changed=src/heron_demo.rs");
    println!("cargo::rerun-if-changed=src/marvin_demo.rs");
    println!("cargo::rerun-if-changed=src/steller_demo.rs");
    println!("cargo::rerun-if-changed=src/upsee_demo.rs");
    println!("cargo::rerun-if-changed=src/zwipe_demo.rs");
    println!("cargo::rerun-if-changed=build/highlight.rs");

    let mut snippets = Vec::new();
    for path in [
        "src/data.rs",
        "src/home_rows.rs",
        "src/action_importer_demo.rs",
        "src/advent_demo.rs",
        "src/chickadee_crash.rs",
        "src/chickadee_demo.rs",
        "src/field_builder_demo.rs",
        "src/gotcha_demo.rs",
        "src/heron_demo.rs",
        "src/marvin_demo.rs",
        "src/steller_demo.rs",
        "src/upsee_demo.rs",
        "src/zwipe_demo.rs",
    ] {
        let source = std::fs::read_to_string(path).map_err(|e| format!("read {path}: {e}"))?;
        snippets.extend(highlight::snippets(&source).map_err(|e| format!("parse {path}: {e}"))?);
    }

    let mut out = String::from(
        "/// Each snippet's trimmed code and its highlighted HTML.\npub(crate) static HIGHLIGHTED: &[(&str, &str)] = &[\n",
    );
    for snippet in snippets {
        let code = snippet.code.trim();
        let html = highlight::highlight(&snippet.lang, code)
            .map_err(|e| format!("highlight a {} snippet: {e}", snippet.lang))?;
        writeln!(out, "    ({code:?}, {html:?}),")?;
    }
    out.push_str("];\n");

    let dir =
        std::env::var("OUT_DIR").map_err(|e| format!("OUT_DIR is set for build scripts: {e}"))?;
    std::fs::write(std::path::Path::new(&dir).join("highlighted.rs"), out)
        .map_err(|e| format!("write highlighted.rs: {e}"))?;
    Ok(())
}
