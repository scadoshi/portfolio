use dioxus::prelude::*;
use orangui::icons::ExternalArrow;
use orangui::{Decode, Feed, FeedSection, Replay};

use crate::components::benchmark::Benchmark;
use crate::components::code_block;
use crate::components::hand::Hand;
use crate::components::heatmap::Heatmap;
use crate::components::page_meta::PageMeta;
use crate::components::project_row::{Level, ProjectRow};
use crate::home_rows::{self, Excerpt, Mark, Proof};
use crate::{Route, data, stats};

const LOGO_ASCII: &str = include_str!("../../assets/scotty.txt");

/// JSON-LD `Person` markup emitted into `<head>` on the home page. Ties the
/// domain to the GitHub/LinkedIn profiles for rich person results in search.
const JSON_LD: &str = r#"{
  "@context": "https://schema.org",
  "@type": "Person",
  "name": "Scotty Fermo",
  "url": "https://scottyfermo.com",
  "jobTitle": "Software Developer",
  "worksFor": { "@type": "Organization", "name": "Halo Software" },
  "email": "mailto:scottyfermo@hotmail.com",
  "sameAs": [
    "https://github.com/scadoshi",
    "https://www.linkedin.com/in/scotty-fermo-41a35b141/"
  ],
  "knowsAbout": ["Rust", "Full-stack development", "Mobile apps", "Servers", "Key-value stores"]
}"#;

/// One row's proof, set beside its project.
fn proof(proof: &'static Proof) -> Element {
    match proof {
        Proof::Hand => rsx! { Hand {} },
        Proof::Benchmark => rsx! { Benchmark {} },
        Proof::Fix {
            caption,
            function,
            excerpt,
        } => rsx! { Fix { caption: *caption, function: *function, excerpt } },
    }
}

/// A fix as a flat code excerpt: the sentence that sets it up, the lines in
/// the site's own code block with a sign column, and the commit they are from.
#[component]
fn Fix(caption: &'static str, function: &'static str, excerpt: &'static Excerpt) -> Element {
    let html = code_block::highlighted(excerpt.code.trim());
    let marks = excerpt.marks.iter().copied();
    let lines: Vec<(Mark, Option<&'static str>, &'static str)> = match html {
        Some(html) => marks
            .zip(html.split('\n'))
            .map(|(mark, line)| (mark, Some(line), ""))
            .collect(),
        None => marks
            .zip(excerpt.code.lines())
            .map(|(mark, line)| (mark, None, line))
            .collect(),
    };
    rsx! {
        p { class: "fix-caption",
            "{caption} "
            code { "{function}" }
            ":"
        }
        div { class: "code-block",
            pre { class: "code-content",
                code { class: "language-{excerpt.lang}",
                    for (i, (mark, html, plain)) in lines.into_iter().enumerate() {
                        span { key: "{i}", class: "code-line",
                            span { class: mark.class(), "{mark.sign()}" }
                            if let Some(html) = html {
                                span { dangerous_inner_html: html }
                            } else {
                                span { "{plain}" }
                            }
                            "\n"
                        }
                    }
                }
            }
        }
        p { class: "fix-caption",
            a { href: excerpt.source.url,
                "{excerpt.source.label}"
                ExternalArrow {}
            }
        }
    }
}

#[component]
pub fn Home() -> Element {
    let live = use_context::<stats::Live>();
    let has_year = stats::calendar(live.read().as_ref()).is_some();
    let replay = use_context::<Replay>().0();
    rsx! {
        // Title lands at 60 chars with PageMeta's " | Scotty Fermo" suffix;
        // description stays under the ~125-char social-preview cutoff.
        PageMeta {
            title: "Software Engineer: Rust, Full-Stack & Systems",
            description: "Scotty Fermo, software engineer. Rust that runs: a mobile app on both stores, a live server, two key-value stores.",
            path: "/",
        }
        document::Script { r#type: "application/ld+json", "{JSON_LD}" }
        div { class: "index-page flow home content-enter",
            Feed {
                FeedSection {
                    // Keyed on the replay count so the decode runs again on a click.
                    for run in [replay] {
                        // The name for crawlers and screen readers, which would
                        // otherwise read the block glyphs.
                        h1 { key: "logo{run}", class: "logo",
                            span { class: "sr-only", "Scotty Fermo" }
                            span { "aria-hidden": "true", Decode { text: LOGO_ASCII } }
                        }
                    }
                    p { class: "intro", "{home_rows::ROLE} {home_rows::ABOUT}" }
                }
                for row in home_rows::ROWS.iter() {
                    if let Some(project) = data::find_project(row.slug) {
                        FeedSection { key: "{row.slug}",
                            div { class: "prow",
                                ProjectRow {
                                    slug: project.slug,
                                    name: project.name,
                                    summary: project.summary,
                                    level: Level::H2,
                                }
                                div { class: "proof", {proof(&row.proof)} }
                            }
                        }
                    }
                }
                FeedSection {
                    p {
                        Link { to: Route::Projects {}, "All projects" }
                    }
                    if has_year {
                        Heatmap {}
                    }
                }
            }
        }
    }
}
