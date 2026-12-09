//! Catch-all 404 page. Not prerendered: the segments are dynamic, so
//! `static_routes()` skips it.

use dioxus::prelude::*;
use orangui::{Feed, FeedSection};

use crate::components::page_meta::PageMeta;

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    rsx! {
        PageMeta {
            title: "Page not found",
            description: "Nothing lives at this address.",
            path: "/404",
        }
        // Keep dead paths out of search results.
        document::Meta { name: "robots", content: "noindex" }
        // Deliberately a dead end, the nav is right there.
        div { class: "index-page content-enter",
            Feed {
                FeedSection {
                    h1 { "Page not found" }
                    p {
                        "Nothing lives at this address. It may have moved with a site update, or the link may be incomplete."
                    }
                }
            }
        }
    }
}
