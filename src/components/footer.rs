//! The site footer: the copyright and the calls to action (the icon squares
//! and the Contribute link) in one centered row, as zwipe.net's footer has them, then
//! the note on how the site is built, whose links stay links.

use dioxus::prelude::*;
use orangui::NavCtaIcon;
use orangui::icons::ExternalArrow;

use crate::Route;
use crate::components::cta::CTAS;

/// The site footer, drawn under every page.
#[component]
pub fn Footer() -> Element {
    // Contribute is not offered on its own page.
    let on_contribute = matches!(use_route::<Route>(), Route::Contribute {});
    rsx! {
        footer { class: "site-footer",
            div { class: "footer-row",
                p { class: "footer-copy", "\u{00a9} 2026 Scotty Fermo" }
                div { class: "footer-links",
                for cta in CTAS {
                    NavCtaIcon {
                        key: "{cta.label}",
                        href: cta.href,
                        label: cta.label,
                        path: cta.path,
                    }
                }
                if !on_contribute {
                    Link { to: Route::Contribute {}, "Contribute" }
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
            p { class: "site-footer-note",
                "Card data and images from "
                a { href: "https://scryfall.com",
                    "Scryfall"
                    ExternalArrow {}
                }
                ". Zwipe is unofficial Fan Content permitted under the "
                a { href: "https://company.wizards.com/en/legal/fancontentpolicy",
                    "Fan Content Policy"
                    ExternalArrow {}
                }
                ". Not approved/endorsed by Wizards. Portions of the materials used are property of Wizards of the Coast. \u{00a9}Wizards of the Coast LLC."
            }
        }
    }
}
