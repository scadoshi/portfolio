//! The site's outbound calls to action, GitHub, X, LinkedIn and Email, as icon
//! pills: the kit's `nav-cta-icon` with the mark inside and the name as the
//! link's label and tooltip. The nav bar and the footer draw the same list.

use orangui::icons;

/// An outbound link the nav and the footer show as an icon pill.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Cta {
    /// The link's accessible name and tooltip.
    pub label: &'static str,
    /// Where the pill goes; an `https` page or a `mailto`.
    pub href: &'static str,
    /// A filled 24-unit icon path, drawn in the pill's color.
    pub path: &'static str,
}

/// The calls to action, left to right: GitHub, X, LinkedIn, Email. The nav
/// shows them beside the theme picker and the footer under the copyright.
pub(crate) const CTAS: [Cta; 4] = [
    Cta {
        label: "GitHub",
        href: "https://github.com/scadoshi",
        path: icons::GITHUB,
    },
    Cta {
        label: "X",
        href: "https://x.com/scadoshi",
        path: X,
    },
    Cta {
        label: "LinkedIn",
        href: "https://www.linkedin.com/in/scotty-fermo-41a35b141/",
        path: LINKEDIN,
    },
    Cta {
        label: "Email",
        href: "mailto:scottyfermo@hotmail.com",
        path: ENVELOPE,
    },
];

/// The X mark (Simple Icons).
const X: &str = "M18.901 1.153h3.68l-8.04 9.19L24 22.846h-7.406l-5.8-7.584-6.638 7.584H.474l8.6-9.83L0 1.154h7.594l5.243 6.932ZM17.61 20.644h2.039L6.486 3.24H4.298Z";

/// The LinkedIn mark (Simple Icons).
const LINKEDIN: &str = "M20.447 20.452h-3.554v-5.569c0-1.328-.027-3.037-1.852-3.037-1.853 0-2.136 1.445-2.136 2.939v5.667H9.351V9h3.414v1.561h.046c.477-.9 1.637-1.85 3.37-1.85 3.601 0 4.267 2.37 4.267 5.455v6.286zM5.337 7.433c-1.144 0-2.063-.926-2.063-2.065 0-1.138.92-2.063 2.063-2.063 1.14 0 2.064.925 2.064 2.063 0 1.139-.925 2.065-2.064 2.065zm1.782 13.019H3.555V9h3.564v11.452zM22.225 0H1.771C.792 0 0 .774 0 1.729v20.542C0 23.227.792 24 1.771 24h20.451C23.2 24 24 23.227 24 22.271V1.729C24 .774 23.2 0 22.222 0h.003z";

/// A closed envelope: the flap, then the body under the fold.
const ENVELOPE: &str = "M2 5h20v2.4l-10 6.3L2 7.4zM2 9.8l10 6.3 10-6.3V19H2z";

/// The Apple mark, for the App Store link. A filled 24-unit path.
pub(crate) const APP_STORE: &str = "M12.152 6.896c-.948 0-2.415-1.078-3.96-1.04-2.04.027-3.91 1.183-4.961 3.014-2.117 3.675-.546 9.103 1.519 12.09 1.013 1.454 2.208 3.09 3.792 3.039 1.52-.065 2.09-.987 3.935-.987 1.831 0 2.35.987 3.96.948 1.637-.026 2.676-1.48 3.676-2.948 1.156-1.688 1.636-3.325 1.662-3.415-.039-.013-3.182-1.221-3.22-4.857-.026-3.04 2.48-4.494 2.597-4.559-1.429-2.09-3.623-2.324-4.39-2.376-2-.156-3.675 1.09-4.61 1.09zM15.53 3.83c.843-1.012 1.4-2.427 1.245-3.83-1.207.052-2.662.805-3.532 1.818-.78.896-1.454 2.338-1.273 3.714 1.338.104 2.715-.688 3.559-1.701";

/// The Google Play mark, for the Play Store link. A filled 24-unit path.
pub(crate) const GOOGLE_PLAY: &str = "M22.018 13.298l-3.919 2.218-3.515-3.493 3.543-3.521 3.891 2.202a1.49 1.49 0 0 1 0 2.594zM1.337.924a1.486 1.486 0 0 0-.112.568v21.017c0 .217.045.419.124.6l11.155-11.087L1.337.924zm12.207 10.065l3.258-3.238L3.45.195a1.466 1.466 0 0 0-.946-.179l11.04 10.973zm0 2.067l-11 10.933c.298.036.612-.016.906-.183l13.324-7.54-3.23-3.21z";
