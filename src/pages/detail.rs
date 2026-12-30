use dioxus::prelude::*;
use orangui::{LinkButton, NavCtaIcon, icons};

use crate::advent_demo::Lead;
use crate::components::action_importer_demo::ActionImporterDemo;
use crate::components::advent_demo::AdventDemo;
use crate::components::benchmark::Benchmark;
use crate::components::cairn_counter::CairnCounter;
use crate::components::chickadee_demo::ChickadeeDemo;
use crate::components::code_block::CodeBlock;
use crate::components::cta::{APP_STORE, GOOGLE_PLAY};
use crate::components::field_builder_demo::FieldBuilderDemo;
use crate::components::fleet::Fleet;
use crate::components::gotcha_demo::GotchaDemo;
use crate::components::hand::Hand;
use crate::components::hand_viewer::{HandViewer, Raised};
use crate::components::heron_demo::HeronDemo;
use crate::components::linked_text::LinkedText;
use crate::components::marvin_demo::MarvinDemo;
use crate::components::page_meta::PageMeta;
use crate::components::steller_demo::StellerDemo;
use crate::components::upsee_demo::UpseeDemo;
use crate::components::zwipe_demo::ZwipeDemo;
use crate::data::{self, Project};
use crate::pages::moved::Moved;

/// What sits beside the intro, by project: Zwipe's cards, Steller's benchmark
/// against Redis, Heron's live counts. The rest have none.
fn visual(project: &Project) -> Option<Element> {
    match project.slug {
        "zwipe" => Some(rsx! { ZwipeHand {} }),
        "steller" => Some(rsx! { Benchmark {} }),
        "heron" => Some(rsx! { Fleet {} }),
        _ => None,
    }
}

/// Zwipe's hand of cards, which opens them in the page's viewer, as on Home.
#[component]
fn ZwipeHand() -> Element {
    let raised = use_context::<Signal<Raised>>();
    rsx! {
        Hand { raised }
    }
}

/// The demo under the intro: a project's code running on the page, or Cairn's counter to press.
fn demo(project: &Project) -> Element {
    match project.slug {
        "cairn" => rsx! { CairnCounter {} },
        "chickadee" => rsx! { ChickadeeDemo {} },
        "gotcha" => rsx! { GotchaDemo {} },
        "halo-action-importer" => rsx! { ActionImporterDemo {} },
        "halo-custom-field-builder" => rsx! { FieldBuilderDemo {} },
        "heron" => rsx! { HeronDemo {} },
        "marvin" => rsx! { MarvinDemo {} },
        // One component draws both, so a key starts it over when one page becomes the other.
        "rustmas" => rsx! { AdventDemo { key: "{project.slug}", lead: Lead::Rust } },
        "sharpmas" => rsx! { AdventDemo { key: "{project.slug}", lead: Lead::CSharp } },
        "steller" => rsx! { StellerDemo {} },
        "upsee" => rsx! { UpseeDemo {} },
        "zwipe" => rsx! { ZwipeDemo {} },
        _ => rsx! {},
    }
}

/// One link under the intro.
#[derive(Debug, PartialEq, Eq)]
enum Action {
    /// The project's own site, as a button naming it.
    Site(&'static str, &'static str),
    /// A page of this site, as a button.
    Page(&'static str, &'static str),
    /// A logo square: its label, where it goes and its icon path.
    Square(&'static str, &'static str, &'static str),
}

/// The links under the intro in the order they read: the words first, then
/// the logo squares.
fn actions(project: &Project) -> Vec<Action> {
    let mut all = Vec::new();
    if let Some(site) = &project.site {
        all.push(Action::Site(site.label, site.url));
    }
    if let Some(path) = project.privacy_path {
        all.push(Action::Page("Privacy policy", path));
    }
    if let Some(path) = project.changelog_path {
        all.push(Action::Page("Changelog", path));
    }
    all.push(Action::Square("GitHub", project.repo_url, icons::GITHUB));
    if let Some(url) = project.store_url {
        all.push(Action::Square("App Store", url, APP_STORE));
    }
    if let Some(url) = project.play_url {
        all.push(Action::Square("Google Play", url, GOOGLE_PLAY));
    }
    all
}

/// The links under the intro.
fn links(project: &Project) -> Element {
    rsx! {
        div { class: "link-row",
            for action in actions(project) {
                match action {
                    Action::Site(label, url) => rsx! {
                        LinkButton { key: "{label}", href: url, "{label}" }
                    },
                    Action::Page(label, path) => rsx! {
                        Link { key: "{label}", to: path, class: "link-btn", "{label}" }
                    },
                    Action::Square(label, url, path) => rsx! {
                        NavCtaIcon { key: "{label}", href: url, label, path }
                    },
                }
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
            description: project.headline(),
            path,
        }
        div { class: "project-detail flow content-enter",
            div { class: "project-top",
                if let Some(visual) = visual(project) {
                    div { class: "project-visual", {visual} }
                }
                div { class: "project-text",
                    h1 { "{project.name}" }
                    p { "{project.headline()}" }
                    ul { class: "facts",
                        for fact in project.facts {
                            li { LinkedText { text: fact.to_string() } }
                        }
                    }
                    {links(project)}
                }
            }
            {demo(project)}
            if !project.snippets.is_empty() {
                div { class: "excerpts",
                    for snippet in project.snippets {
                        section { key: "{project.slug}-{snippet.title}", class: "excerpt",
                            h2 { "{snippet.title}" }
                            p { "{snippet.description}" }
                            div {
                                CodeBlock { code: snippet.code.to_string(), lang: snippet.lang.to_string() }
                                if let Some(source) = &snippet.source {
                                    div { class: "excerpt-source",
                                        LinkButton { href: source.url, "{source.label}" }
                                    }
                                }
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
    let mut raised = use_context_provider(|| Signal::new(Raised::default()));
    // One project's page becomes another's in place, so a card left up goes with its page.
    use_effect(use_reactive(&slug, move |_| raised.set(Raised::default())));
    if let Some(to) = data::moved_to(&format!("/projects/{slug}")) {
        return rsx! { Moved { to } };
    }
    let Some(project) = data::find_project(&slug) else {
        return rsx! {
            document::Title { "Project not found | Scotty Fermo" }
            // The reading column, as the plain pages; the nav's section menus
            // are the way on, so the page adds no button.
            div { class: "index-page flow content-enter",
                h1 { "Project not found" }
                p { "No project matches \"{slug}\"." }
            }
        };
    };
    rsx! {
        {detail_view(project, format!("/projects/{}/", project.slug))}
        // Outside the page's boxes, which stack on their own and would hold it under the header.
        HandViewer { raised }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(slug: &str) -> Vec<&'static str> {
        let project = data::find_project(slug).expect("a project");
        actions(project)
            .into_iter()
            .map(|action| match action {
                Action::Site(label, _) | Action::Page(label, _) | Action::Square(label, _, _) => {
                    label
                }
            })
            .collect()
    }

    #[test]
    fn two_projects_that_share_a_demo_key_it_by_project() {
        let key = |slug: &str| {
            let project = data::find_project(slug).expect("a project");
            demo(project).expect("a demo").key.clone()
        };
        assert_eq!(key("rustmas").as_deref(), Some("rustmas"));
        assert_eq!(key("sharpmas").as_deref(), Some("sharpmas"));
    }

    #[test]
    fn the_words_come_before_the_logo_squares() {
        assert_eq!(
            labels("zwipe"),
            ["zwipe.net", "GitHub", "App Store", "Google Play"]
        );
        assert_eq!(
            labels("cairn"),
            ["Privacy policy", "Changelog", "GitHub", "App Store"]
        );
        for project in data::all_projects() {
            let all = labels(project.slug);
            let first_square = all
                .iter()
                .position(|label| ["GitHub", "App Store", "Google Play"].contains(label));
            let last_word = all
                .iter()
                .rposition(|label| !["GitHub", "App Store", "Google Play"].contains(label));
            if let (Some(square), Some(word)) = (first_square, last_word) {
                assert!(word < square, "{}: {all:?}", project.slug);
            }
        }
    }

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
