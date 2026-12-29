//! The site footer: the copyright and the Contribute link in one centered row,
//! then the note on how the site is built, whose links stay links. The social
//! icon squares are the header's alone.

use dioxus::prelude::*;
use orangui::icons::ExternalArrow;

use crate::Route;
use crate::data::ORANGUI_REPO;

/// The site footer, drawn under every page.
#[component]
pub fn Footer() -> Element {
    rsx! {
        footer { class: "site-footer",
            div { class: "footer-row",
                p { class: "footer-copy", "\u{00a9} 2026 Scotty Fermo" }
                // A kit nav link, so on its own page it is lit as the nav's
                // current link is.
                ul { class: "nav-links",
                    li {
                        Link { to: Route::Contribute {}, active_class: "active", "Contribute" }
                    }
                }
            }
            p { class: "site-footer-note",
                a {
                    class: "footer-built-repo",
                    href: "https://github.com/scadoshi/portfolio",
                    "This site"
                    ExternalArrow {}
                }
                " is Rust, compiled to WebAssembly with Dioxus. Its buttons, menus and {orangui::ALLOWED_THEMES.len()} themes are "
                a { href: ORANGUI_REPO,
                    "Orangui"
                    ExternalArrow {}
                }
                ", the kit it shares with Zwipe and Cairn. Its numbers come live from "
                a { href: "https://github.com/scadoshi/heron",
                    "Heron"
                    ExternalArrow {}
                }
                // The last three words hold together, so no line is a lone word.
                ", counted from each repository after every push, with Heron's last answer built in as\u{a0}a\u{a0}fallback."
            }
        }
    }
}
