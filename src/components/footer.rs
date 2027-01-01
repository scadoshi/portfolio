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
    // The first client render repeats the prerendered page's year, or hydration
    // breaks. The reader's clock has its say only after mount.
    let built = use_server_cached(current_year);
    let mut year = use_signal(|| built);
    use_effect(move || year.set(copyright_year(built, current_year())));
    rsx! {
        footer { class: "site-footer",
            div { class: "footer-row",
                p { class: "footer-copy", "\u{00a9} {year} Scotty Fermo" }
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

/// This year by the reader's clock, in their time zone.
#[cfg(target_arch = "wasm32")]
fn current_year() -> u32 {
    js_sys::Date::new_0().get_full_year()
}

/// This year by the build machine's clock, in UTC.
#[cfg(not(target_arch = "wasm32"))]
fn current_year() -> u32 {
    time::OffsetDateTime::now_utc().year().unsigned_abs()
}

/// The year the copyright shows: the reader's, or the build's when the reader's
/// clock is behind it.
fn copyright_year(built: u32, reader: u32) -> u32 {
    built.max(reader)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copyright_follows_the_readers_year() {
        assert_eq!(copyright_year(2027, 2027), 2027, "the year of the build");
        assert_eq!(copyright_year(2027, 2028), 2028, "the next January");
        assert_eq!(copyright_year(2027, 2040), 2040, "years without a build");
    }

    #[test]
    fn a_clock_behind_the_build_shows_the_builds_year() {
        assert_eq!(copyright_year(2027, 2026), 2027, "a year slow");
        assert_eq!(copyright_year(2027, 1970), 2027, "a clock that was reset");
    }

    #[test]
    fn the_build_machine_knows_its_year() {
        assert!(current_year() >= 2027, "got {}", current_year());
    }
}
