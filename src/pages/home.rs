use dioxus::prelude::*;
use orangui::{Decode, Replay};

use crate::components::heatmap::Heatmap;
use crate::components::page_meta::PageMeta;
use crate::components::project_row::{Level, ProjectRow};
use crate::{Route, data, stats};

pub(crate) const LOGO_ASCII: &str = include_str!("../../assets/scotty.txt");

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

/// The three projects that carry the page, by slug.
const SHOWN: [&str; 3] = ["zwipe", "steller", "heron"];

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
            // Keyed on the replay count so the decode runs again on a click.
            for run in [replay] {
                // The name for crawlers and screen readers, which would
                // otherwise read the block glyphs.
                h1 { key: "logo{run}", class: "logo",
                    span { class: "sr-only", "Scotty Fermo" }
                    span { "aria-hidden": "true", Decode { text: LOGO_ASCII } }
                }
            }
            p { "Software engineer at Halo Software. C# at work, Rust on my own time." }
            if has_year {
                Heatmap {}
            }
            for project in SHOWN.iter().filter_map(|slug| data::find_project(slug)) {
                ProjectRow {
                    key: "{project.slug}",
                    slug: project.slug,
                    name: project.name,
                    summary: project.summary,
                    level: Level::H2,
                }
            }
            p {
                Link { to: Route::Projects {}, "All projects" }
            }
            p {
                "I spent four years building request-management systems for cities, universities and big tech, and wrote the CLI tools that turned multi-week data migrations into one command. On my own time I build storage and protocol code in Rust."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shown_project_exists() {
        for slug in SHOWN {
            assert!(data::find_project(slug).is_some(), "no project {slug}");
        }
    }
}
