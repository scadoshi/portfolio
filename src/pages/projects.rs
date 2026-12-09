use dioxus::prelude::*;

use crate::Route;
use crate::components::page_meta::PageMeta;
use crate::data::Section;

/// Every project, grouped under plain section headings: the name on its own
/// line, then what it is.
#[component]
pub fn Projects() -> Element {
    rsx! {
        PageMeta {
            title: "Projects",
            description: "Every project: shipped products, learning builds of backend systems, work tooling, and experiments.",
            path: "/projects/",
        }
        div { class: "index-page flow content-enter",
            h1 { "Projects" }
            for section in Section::ALL {
                section { key: "{section.name()}",
                    h2 { "{section.name()}" }
                    for project in section.projects() {
                        Link {
                            key: "{project.slug}",
                            to: Route::ProjectDetail { slug: project.slug.to_string() },
                            class: "project-row",
                            h3 { "{project.name}" }
                            p { "{project.summary}" }
                        }
                    }
                }
            }
        }
    }
}
