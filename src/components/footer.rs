//! The site footer: the copyright and the calls to action (the icon squares
//! and the Contribute link, as the kit's nav links) in one centered row, as
//! zwipe.net's footer has them, then the note on how the site is built, whose
//! links stay links.

use dioxus::prelude::*;
use orangui::NavCtaIcon;
use orangui::icons::ExternalArrow;

use crate::Route;
use crate::components::cta::CTAS;

/// The site footer, drawn under every page.
#[component]
pub fn Footer() -> Element {
    rsx! {
        footer { class: "site-footer",
            div { class: "footer-row",
                p { class: "footer-copy", "\u{00a9} 2026 Scotty Fermo" }
                // The kit's nav links: the squares sit as the nav's do, and
                // Contribute on its own page is lit as the nav's current link.
                ul { class: "nav-links",
                    for cta in CTAS {
                        li { key: "{cta.label}",
                            NavCtaIcon { href: cta.href, label: cta.label, path: cta.path }
                        }
                    }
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
                " is Rust, compiled to WebAssembly with Dioxus. Its numbers come live from "
                a { href: "https://github.com/scadoshi/heron",
                    "Heron"
                    ExternalArrow {}
                }
                ", counted from each repository after every push, with Heron's last answer built in as a fallback."
            }
        }
    }
}
