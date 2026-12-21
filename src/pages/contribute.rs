use dioxus::prelude::*;
use orangui::{Feed, FeedSection, LinkButton};

use crate::components::page_meta::PageMeta;

/// One way to give: how often it recurs, a line on it, and where it goes.
struct Channel {
    name: &'static str,
    cadence: &'static str,
    line: &'static str,
    href: &'static str,
}

const CHANNELS: [Channel; 3] = [
    Channel {
        name: "Stripe",
        cadence: "One-time",
        line: "Pay what you want. No account required.",
        href: "https://buy.stripe.com/5kQdRa5tUeNm9pd8BY9Zm00",
    },
    Channel {
        name: "Buy Me a Coffee",
        cadence: "One-time",
        line: "Quick one-off support through Buy Me a Coffee.",
        href: "https://buymeacoffee.com/scadoshi",
    },
    Channel {
        name: "GitHub Sponsors",
        cadence: "Monthly",
        line: "Recurring monthly support via GitHub Sponsors.",
        href: "https://github.com/sponsors/scadoshi",
    },
];

/// The page asking for support: an intro, then each channel as its cadence,
/// a line, and a button named for the service.
#[component]
pub fn Contribute() -> Element {
    rsx! {
        PageMeta {
            title: "Contribute",
            description: "Support continued open-source Rust development from Scotty Fermo via Stripe, Buy Me a Coffee, or GitHub Sponsors.",
            path: "/contribute/",
        }
        div { class: "index-page content-enter",
            Feed {
                // One section, so no line sits between the channels; they
                // part by their gap.
                FeedSection {
                    h1 { "Contribute" }
                    p { "I build open-source Rust tools. If my work has been useful, consider supporting continued development." }
                    div { class: "contribute-channels",
                        for channel in CHANNELS {
                            div { key: "{channel.name}",
                                p { class: "feed-eyebrow", "{channel.cadence}" }
                                p { "{channel.line}" }
                                LinkButton { href: channel.href, "{channel.name}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_channel_is_a_distinct_https_link() {
        let mut names: Vec<&str> = CHANNELS.iter().map(|c| c.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), CHANNELS.len(), "a service appears twice");
        for channel in CHANNELS {
            assert!(channel.href.starts_with("https://"), "{}", channel.name);
        }
    }
}
