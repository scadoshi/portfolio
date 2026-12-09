use dioxus::prelude::*;

use crate::components::page_meta::PageMeta;
use crate::components::project_row::{Level, ProjectRow};
use crate::data::Section;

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
                        ProjectRow {
                            key: "{project.slug}",
                            slug: project.slug,
                            name: project.name,
                            summary: project.summary,
                            level: Level::H3,
                        }
                    }
                }
            }
        }
    }
}
