use dioxus::prelude::*;
use orangui::icons::ExternalArrow;
use orangui::{LinkButton, NavCtaIcon};

use crate::components::benchmark::Benchmark;
use crate::components::code_block::CodeBlock;
use crate::components::cta::{APP_STORE, GITHUB, GOOGLE_PLAY};
use crate::components::fleet::Fleet;
use crate::components::gallery::ProjectGallery;
use crate::components::hand::Hand;
use crate::components::linked_text::LinkedText;
use crate::components::orangui_showcase::{OranguiShowcase, OrangutanShowcase};
use crate::components::page_meta::PageMeta;
use crate::data::{self, Project};
use crate::pages::moved::Moved;

/// What sits beside the intro, by project: Zwipe's cards, Steller's benchmark
/// against Redis, Heron's live counts. The rest have none.
fn visual(project: &Project) -> Option<Element> {
    match project.slug {
        "zwipe" => Some(rsx! { Hand {} }),
        "steller" => Some(rsx! { Benchmark {} }),
        "heron" => Some(rsx! { Fleet {} }),
        _ => None,
    }
}

/// The links under the intro: the words first, then the logo squares.
fn links(project: &Project) -> Element {
    rsx! {
        div { class: "link-row",
            if let Some(site) = &project.site {
                LinkButton { href: site.url, "{site.label}" }
            }
            if let Some(path) = project.privacy_path {
                Link { to: path, class: "link-btn", "Privacy policy" }
            }
            if let Some(path) = project.changelog_path {
                Link { to: path, class: "link-btn", "Changelog" }
            }
            NavCtaIcon { href: project.repo_url, label: "GitHub", path: GITHUB }
            if let Some(url) = project.store_url {
                NavCtaIcon { href: url, label: "App Store", path: APP_STORE }
            }
            if let Some(url) = project.play_url {
                NavCtaIcon { href: url, label: "Google Play", path: GOOGLE_PLAY }
            }
        }
    }
}

/// The project page: the name, what it is and a few facts beside a visual,
/// then the real code behind it.
fn detail_view(project: &'static Project, path: String) -> Element {
    rsx! {
        PageMeta {
            title: project.name.to_string(),
            description: project.headline.to_string(),
            path,
        }
        div { class: "project-detail flow content-enter",
            div { class: "project-top",
                if let Some(visual) = visual(project) {
                    div { class: "project-visual", {visual} }
                }
                div { class: "project-text",
                    h1 { "{project.name}" }
                    p { "{project.headline}" }
                    ul { class: "facts",
                        for fact in project.facts {
                            li { LinkedText { text: fact.to_string() } }
                        }
                    }
                    {links(project)}
                }
            }
            if project.slug == "orangui" {
                OrangutanShowcase {}
                OranguiShowcase {}
            }
            if !project.media.is_empty() {
                ProjectGallery { items: project.media }
            }
            div { class: "excerpts",
            for snippet in project.snippets {
                section { key: "{project.slug}-{snippet.title}", class: "excerpt",
                    h2 { "{snippet.title}" }
                    p { "{snippet.description}" }
                    CodeBlock { code: snippet.code.to_string(), lang: snippet.lang.to_string() }
                    if let Some(source) = &snippet.source {
                        p { class: "flow-note",
                            a { href: source.url, "{source.label}" ExternalArrow {} }
                        }
                    }
                }
            }
            }
        }
    }
}

/// Project page at `/projects/:slug`. A renamed project's old slug renders
/// the redirect to its new one.
#[component]
pub fn ProjectDetail(slug: String) -> Element {
    if let Some(to) = data::moved_to(&format!("/projects/{slug}")) {
        return rsx! { Moved { to } };
    }
    let Some(project) = data::find_project(&slug) else {
        return rsx! {
            document::Title { "Project not found | Scotty Fermo" }
            div { class: "not-found",
                h1 { "Project not found" }
                p { "No project matches \"{slug}\"." }
            }
        };
    };
    detail_view(project, format!("/projects/{}/", project.slug))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_visual_belongs_to_a_project_and_the_rest_have_none() {
        let mut with: Vec<&str> = data::all_projects()
            .filter(|project| visual(project).is_some())
            .map(|project| project.slug)
            .collect();
        with.sort_unstable();
        assert_eq!(with, ["heron", "steller", "zwipe"]);
    }
}
