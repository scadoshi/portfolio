use dioxus::prelude::*;
use orangui::icons::ExternalArrow;
use orangui::{Feed, FeedSection};

use crate::components::benchmark::Benchmark;
use crate::components::code_block;
use crate::components::hand::Hand;
use crate::components::heatmap::Heatmap;
use crate::components::page_meta::PageMeta;
use crate::components::splash::Splash;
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
    // Only the changed lines: a third of the splash is too narrow for the
    // context around them.
    let lines: Vec<(Mark, Option<&'static str>, &'static str)> = match html {
        Some(html) => marks
            .zip(html.split('\n'))
            .filter(|(mark, _)| *mark != Mark::Context)
            .map(|(mark, line)| (mark, Some(line), ""))
            .collect(),
        None => marks
            .zip(excerpt.code.lines())
            .filter(|(mark, _)| *mark != Mark::Context)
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

/// The three projects under the splash: a number and a label, the proof, the
/// name, its one line and a button to its page.
const SECTIONS: [(&str, &str); 3] = [
    ("01", "Product"),
    ("02", "Systems"),
    ("03", "Infrastructure"),
];

/// Scotty's current GitHub picture, loaded straight from GitHub.
const AVATAR: &str = "https://github.com/scadoshi.png?size=256";

#[component]
pub fn Home() -> Element {
    let live = use_context::<stats::Live>();
    let has_year = stats::calendar(live.read().as_ref()).is_some();
    rsx! {
        // Title lands at 60 chars with PageMeta's " | Scotty Fermo" suffix;
        // description stays under the ~125-char social-preview cutoff.
        PageMeta {
            title: "Software Engineer: Rust, Full-Stack & Systems",
            description: "Scotty Fermo, software engineer. Rust that runs: a mobile app on both stores, a live server, two key-value stores.",
            path: "/",
        }
        document::Script { r#type: "application/ld+json", "{JSON_LD}" }
        div { class: "index-page flow home",
            Feed {
                FeedSection {
                    Splash {}
                    // The plain title and a heatmap band, the fallback the
                    // renders show beside the splash. Hidden on the page.
                    div { class: "splash-d2", hidden: true,
                        p { class: "logo", "aria-hidden": "true", "{LOGO_ASCII}" }
                        if has_year {
                            Heatmap {}
                        }
                    }
                }
                FeedSection {
                    div { class: "splash-after",
                        div { class: "splash-lead",
                            p { class: "splash-headline", "Rust that runs." }
                            div { class: "splash-role",
                                img {
                                    class: "splash-avatar",
                                    src: AVATAR,
                                    width: "56",
                                    height: "56",
                                    alt: "Scotty Fermo",
                                }
                                p { "{home_rows::ROLE}" }
                            }
                        }
                        div { class: "splash-sections",
                            for (row, (number, label)) in home_rows::ROWS.iter().zip(SECTIONS) {
                                if let Some(project) = data::find_project(row.slug) {
                                    section { key: "{row.slug}", class: "splash-section",
                                        p { class: "splash-label", "{number} / {label}" }
                                        div { class: "proof", {proof(&row.proof)} }
                                        h2 { "{project.name}" }
                                        p { class: "splash-summary", "{project.summary}" }
                                        Link {
                                            to: Route::ProjectDetail { slug: project.slug.to_string() },
                                            class: "link-btn",
                                            "{project.name}"
                                        }
                                    }
                                }
                            }
                        }
                        p { class: "intro", "{home_rows::ABOUT}" }
                        p { class: "splash-all",
                            Link { to: Route::Projects {}, "All projects" }
                        }
                    }
                }
            }
        }
    }
}
