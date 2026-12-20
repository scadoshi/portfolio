use dioxus::prelude::*;
use orangui::{Feed, FeedSection, NavCtaIcon, use_collapse_set};

use crate::Route;
use crate::components::changelog::{
    ChangelogCards, ChangelogChips, ChangelogCollapseAll, use_selection,
};
use crate::components::cta::APP_STORE;
use crate::components::page_meta::PageMeta;

/// Cairn's release history. Linked from the cairn project page.
pub(crate) const CAIRN_CHANGELOG_PATH: &str = "/projects/cairn/changelog/";

/// Cairn's store listing. Linked here and from the cairn page.
pub(crate) const CAIRN_APP_STORE_URL: &str =
    "https://apps.apple.com/us/app/cairn-counter/id6824349629";

/// Cairn's changelog page: the title and store links, the chip filter and the release cards.
#[component]
pub fn CairnChangelog() -> Element {
    let selected = use_selection();
    // Every release starts open; a header or Collapse all shuts them.
    let collapse = use_collapse_set();

    rsx! {
        PageMeta {
            title: "Cairn changelog",
            description: "Every Cairn release, newest first: what changed in each version of the app.",
            path: CAIRN_CHANGELOG_PATH,
        }
        div { class: "index-page content-enter",
            Feed {
                FeedSection { eyebrow: "Cairn",
                    // Page hero, so the title is this page's h1 (see detail.rs).
                    h1 { "Changelog" }
                    p { "Every release, newest first." }
                    ChangelogChips { selected }
                    div { class: "link-row",
                        Link {
                            to: Route::ProjectDetail { slug: "cairn".to_string() },
                            class: "link-btn",
                            "About Cairn"
                        }
                        NavCtaIcon {
                            href: CAIRN_APP_STORE_URL,
                            label: "App Store",
                            path: APP_STORE,
                        }
                        ChangelogCollapseAll { selected, set: collapse }
                    }
                    // One section, so no line sits between the controls and
                    // the releases; the releases part by their gap.
                    ChangelogCards { selected, collapse }
                }
            }
        }
    }
}
