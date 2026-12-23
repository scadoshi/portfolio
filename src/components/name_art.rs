//! Home's heading: the block-letter name, which decodes out of noise the
//! first time Home mounts in a page load. Coming back shows it settled.
//!
//! The name is served blank so it never shows before it decodes; under reduced
//! motion or with no script the sheet draws it settled.

use dioxus::prelude::*;
use orangui::Decode;

/// The name as block glyphs, drawn as text.
const NAME: &str = include_str!("../../assets/scotty.txt");

/// Whether the name has already decoded in this page load.
static PLAYED: GlobalSignal<bool> = Signal::global(|| false);

/// The page's one `h1`: the name in words for readers, in block glyphs for
/// the eye.
#[component]
pub(crate) fn NameArt() -> Element {
    let first = use_hook(|| {
        let first = !*PLAYED.peek();
        if first {
            *PLAYED.write() = true;
        }
        first
    });
    rsx! {
        h1 { class: "home-title",
            span { class: "sr-only", "Scotty Fermo" }
            span { class: "home-name", "aria-hidden": "true", "data-art": NAME,
                if first {
                    Decode { text: NAME }
                } else {
                    "{NAME}"
                }
            }
        }
    }
}
