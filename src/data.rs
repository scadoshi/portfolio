#[derive(Debug)]
pub struct Project {
    pub name: &'static str,
    pub slug: &'static str,
    pub headline: &'static str,
    pub category: &'static str,
    pub repo_url: &'static str,
    pub summary: &'static str,
    pub card_bullets: &'static [&'static str],
    pub impact_metric: &'static str,
    pub objective: &'static str,
    pub tags: &'static [&'static str],
    pub media: &'static [MediaItem],
    pub approach: &'static [&'static str],
    pub snippets: &'static [Snippet],
    pub obstacles: &'static [&'static str],
    pub progress: &'static str,
    pub impact: &'static str,
    pub status: ProjectStatus,
    /// Live-site URL, when the project has one (rendered as an action pill).
    pub site_url: Option<&'static str>,
    /// App Store listing, when the app is out (rendered as an action pill
    /// after the repo).
    pub store_url: Option<&'static str>,
    /// An on-site privacy policy page, when a store listing needs one
    /// (rendered as an action pill next to the repo).
    pub privacy_path: Option<&'static str>,
    /// An on-site release history, for an app with nothing to serve one to
    /// (rendered as an action pill after the privacy policy).
    pub changelog_path: Option<&'static str>,
    /// What a learning build deliberately leaves out, shown under the
    /// objective so the scope is stated before anyone has to infer it.
    pub scope: Option<&'static str>,
}

use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MediaKind {
    Image,
    /// A video and its frame size in pixels, which reserves its box before
    /// the first frame arrives.
    Video {
        width: u32,
        height: u32,
    },
}

#[derive(Clone, PartialEq, Debug)]
pub struct MediaItem {
    pub src: Asset,
    pub alt: &'static str,
    pub caption: Option<&'static str>,
    pub kind: MediaKind,
}

#[derive(Clone, Copy, Debug)]
pub enum ProjectStatus {
    Done,
    Doing,
}

impl ProjectStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Done => "Done",
            Self::Doing => "Doing",
        }
    }
    /// Maps to the shared status pill; the label ("Done"/"Doing") is passed
    /// separately so the pill keeps our wording, not the component's default.
    pub fn banner_status(self) -> orangui::BannerStatus {
        match self {
            Self::Done => orangui::BannerStatus::Done,
            Self::Doing => orangui::BannerStatus::Doing,
        }
    }
}

#[derive(Debug)]
pub struct Snippet {
    pub title: &'static str,
    /// The tree-sitter grammar build.rs highlights the code with, "rust" or
    /// "csharp" (see `language` in build/highlight.rs). Any other value fails
    /// the build.
    pub lang: &'static str,
    pub code: &'static str,
    pub description: &'static str,
}

const CAIRN: Project = Project {
    name: "Cairn",
    slug: "cairn",
    headline: "Lifetime rep counter for iOS. Local SQLite, no server, no account. Nine months of my own training data.",
    category: "Mobile App",
    repo_url: "https://github.com/scadoshi/cairn",
    summary: "A counter for things you do every day. It keeps the lifetime total plus the rates that make a total mean something.",
    card_bullets: &[
        "Rust + Dioxus 0.7, single crate, hexagonal: the domain has no UI, no SQLite, no clock",
        "Local SQLite with a seven-step migration ladder; no server and nothing to sign into",
        "Goals per day, week or year, with pace and a tag counting down the day's share",
        "Events are the source of truth; daily totals are derived and rebuilt",
    ],
    impact_metric: "98,300 reps from nine months of imported history",
    objective: "Count the things I actually do, forever, without an account or a subscription. A lifetime total is only interesting next to the rates around it: this year, per day, where I stand against a goal, what today still owes. Everything lives on the phone.",
    tags: &["dioxus", "hexagonal"],
    media: &[
        MediaItem {
            src: asset!("/assets/projects/cairn/1_home.mp4"),
            alt: "Tapping +5 and +10 on the pull-ups counter until its goal tag reads goal met",
            caption: Some("Tap to count, in fives or tens"),
            kind: MediaKind::Video {
                width: 540,
                height: 1110,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/cairn/2_create.mp4"),
            alt: "Creating a burpees counter and setting its goal to 50 a day",
            caption: Some("Make a counter with a daily goal"),
            kind: MediaKind::Video {
                width: 540,
                height: 1110,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/cairn/3_details.mp4"),
            alt: "One counter's page: a year heatmap, totals and projection, goal pace, a 60-day trend and bests",
            caption: Some("A year of one counter, from the heatmap down to its bests"),
            kind: MediaKind::Video {
                width: 540,
                height: 1110,
            },
        },
    ],
    approach: &[
        "Hexagonal in one crate. The domain never touches Dioxus, rusqlite or the clock: today is an argument, which is what makes the stats testable and what will let them run on a watch",
        "Events are the source of truth and daily totals are derived, so changing when a day starts rebuilds history instead of losing it",
        "The hourly quote is a pure function of the clock hour, so there is no cache to invalidate. The stride through the list is coprime with its length, so all 72 appear before any repeat",
        "Every deploy backs the phone up first, because it holds taps that exist nowhere else",
    ],
    snippets: &[
        Snippet {
            title: "The quote with no state",
            lang: "rust",
            code: r"/// The quote for the hour that `at` falls in.
pub fn for_time<Tz: TimeZone>(at: &DateTime<Tz>) -> Option<&'static Quote> {
    at_hour(at.timestamp().div_euclid(3600))
}

pub fn at_hour(hours: i64) -> Option<&'static Quote> {
    let len = QUOTES.len();
    // The empty check is load-bearing, not defensive: rem_euclid(0) is a
    // divide by zero, which took the whole screen down while this list was
    // still being filled in.
    if len == 0 {
        return None;
    }
    let slot = usize::try_from(hours.rem_euclid(i64::try_from(len).ok()?)).ok()?;
    QUOTES.get(slot.wrapping_mul(STEP) % len)
}",
            description: "Whole hours since the epoch, so it turns over on the hour rather than an hour after launch. Nothing is written down, so nothing can drift. The comment is there because I shipped the divide by zero to my own phone.",
        },
        Snippet {
            title: "The test the suite was missing",
            lang: "rust",
            code: r#"/// Every other store test starts from `in_memory()`, which is version 0,
/// so all five rungs always run and the version guards are never
/// exercised. That leaves the path a real phone takes, an existing
/// database being upgraded, with no coverage at all: changing
/// `if version < 5` to `if version < 4` used to pass the whole suite
/// while breaking every install that already had data.
#[test]
fn opens_a_database_left_at_every_older_version() {
    let ladder = [SCHEMA_V1, SCHEMA_V2, SCHEMA_V3, SCHEMA_V4, SCHEMA_V5, SCHEMA_V6, SCHEMA_V7];
    for version in 1..=SCHEMA_VERSION {
        let steps = &ladder[..usize::try_from(version).unwrap()];
        let s = SqliteStore::open(&aged_db(&dir, version, steps))
            .unwrap_or_else(|e| panic!("v{version} database would not open: {e}"));
        let list = s.list_counters()
            .unwrap_or_else(|e| panic!("v{version} database would not read: {e}"));
        assert_eq!(list.len(), 1, "v{version} lost the existing counter");
    }
}"#,
            description: "Found by mutation testing rather than by reading. Two one-character changes to the migration ladder passed all 64 tests while breaking every existing install, because nothing ever opened a database that already had a version.",
        },
    ],
    obstacles: &[
        "The home screen died on launch. I read context inside the loop over counters, so the first render ran zero hooks and the second ran three, and Dioxus treats a changed hook count as fatal. `dx check` catches it, but it had been red on an unrelated call for weeks",
        "`-delta.min(n)` negates the comparison rather than `delta`, so every subtraction became an addition. It lasted about a minute on my phone",
        "Most famous quotes are misattributed. \"You don't stop running because you get old\" is Jack Kirk, not McDougall, and Tyson never said \"punched in the mouth\". A third of the candidates were rejected",
    ],
    progress: "Live on the [App Store](https://apps.apple.com/us/app/cairn-counter/id6824349629). On my phone since 22 September 2026, with nine months of imported history: 225 days, 9,914 taps, 98,300 reps. Counters, goals with pace, trend charts, streaks, CSV export and the hourly quote are in.",
    impact: "The thing I open every day, which is the only real test of a personal tool. It also taught me to distrust a green suite: mutation testing found three assertions that could not fail.",
    site_url: None,
    store_url: Some(crate::pages::changelog::CAIRN_APP_STORE_URL),
    privacy_path: Some(crate::pages::privacy::CAIRN_PRIVACY_PATH),
    changelog_path: Some(crate::pages::changelog::CAIRN_CHANGELOG_PATH),
    scope: None,
    status: ProjectStatus::Doing,
};

/// The shelves the work sits on. Each has a dropdown in the nav and a block on
/// `/projects`, and every project is on exactly one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    Products,
    Systems,
    Tooling,
    Experiments,
}

impl Section {
    /// Nav and index order.
    pub const ALL: [Self; 4] = [
        Self::Products,
        Self::Systems,
        Self::Tooling,
        Self::Experiments,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Products => "Products",
            Self::Systems => "Systems",
            Self::Tooling => "Tooling",
            Self::Experiments => "Experiments",
        }
    }

    /// The block's id on `/projects`.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Products => "products",
            Self::Systems => "systems",
            Self::Tooling => "tooling",
            Self::Experiments => "experiments",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Self::Products => "Shipped products: one on both app stores, one I open every day.",
            Self::Systems => {
                "Learning builds of the layers under a backend: a key-value store on disk, one in memory, and a live service built on the in-memory one."
            }
            Self::Tooling => {
                "Tools that remove a chore: the UI kit my apps and this site share, data migrations for Halo Software clients, and Advent of Code plumbing in two languages."
            }
            Self::Experiments => {
                "Short projects in a domain I wanted to understand: an AI agent, pose estimation, raw input devices."
            }
        }
    }

    /// The section's projects, in the order they are shown.
    pub fn projects(self) -> &'static [Project] {
        match self {
            Self::Products => &[ZWIPE, CAIRN],
            Self::Systems => &[STELLER, CHICKADEE, HERON],
            Self::Tooling => &[
                ORANGUI,
                HALO_ACTION_IMPORTER,
                HALO_CUSTOM_FIELD_BUILDER,
                RUSTMAS,
                SHARPMAS,
            ],
            Self::Experiments => &[MARVIN, UPSEE, GOTCHA],
        }
    }
}

/// A section is a route segment (`/projects/<section>`). Parsing fails for
/// anything else, which is what lets the router fall through to a project.
impl std::str::FromStr for Section {
    type Err = UnknownSection;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|section| section.slug() == s)
            .ok_or(UnknownSection)
    }
}

impl std::fmt::Display for Section {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.slug())
    }
}

/// A path segment that names no section.
#[derive(Debug)]
pub struct UnknownSection;

impl std::fmt::Display for UnknownSection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("not a section")
    }
}

/// The home page's cards for the left column, under About, picked by hand
/// from any section, in this order.
pub(crate) fn featured_left() -> &'static [Project] {
    &[ZWIPE, CHICKADEE]
}

/// The home page's cards for the right column, above How I Use AI. Steller and
/// heron sit together; they are one story.
pub(crate) fn featured_right() -> &'static [Project] {
    &[STELLER, HERON]
}

/// Every project on the site, section by section.
pub(crate) fn all_projects() -> impl Iterator<Item = &'static Project> {
    Section::ALL.into_iter().flat_map(Section::projects)
}

/// The section a project sits on.
pub(crate) fn section_of(slug: &str) -> Option<Section> {
    Section::ALL
        .into_iter()
        .find(|section| section.projects().iter().any(|p| p.slug == slug))
}

/// An old address whose page moved, and where that page is.
pub(crate) struct Moved {
    pub from: &'static str,
    pub to: &'static str,
}

const fn moved(from: &'static str, to: &'static str) -> Moved {
    Moved { from, to }
}

/// Every address that has moved. Each `from` is prerendered as a page that sends
/// the visitor on to `to`, since GitHub Pages cannot answer with a redirect.
pub(crate) const MOVED: &[Moved] = &[
    // Renames.
    moved("/side-quests/diprotodon/", "/projects/steller/"),
    moved("/side-quests/nighthawk/", "/projects/chickadee/"),
    // Side quests folded into the sections, October 2026.
    moved("/side-quests/", "/projects/"),
    moved("/side-quests/cairn/", "/projects/cairn/"),
    moved("/side-quests/chickadee/", "/projects/chickadee/"),
    moved("/side-quests/gotcha/", "/projects/gotcha/"),
    moved(
        "/side-quests/halo-action-importer/",
        "/projects/halo-action-importer/",
    ),
    moved(
        "/side-quests/halo-custom-field-builder/",
        "/projects/halo-custom-field-builder/",
    ),
    moved("/side-quests/heron/", "/projects/heron/"),
    moved("/side-quests/marvin/", "/projects/marvin/"),
    moved("/side-quests/rustmas/", "/projects/rustmas/"),
    moved("/side-quests/sharpmas/", "/projects/sharpmas/"),
    moved("/side-quests/steller/", "/projects/steller/"),
    moved("/side-quests/upsee/", "/projects/upsee/"),
];

/// Where the page at `path` went, if it moved.
pub(crate) fn moved_to(path: &str) -> Option<&'static str> {
    MOVED
        .iter()
        .find(|moved| moved.from.trim_end_matches('/') == path.trim_end_matches('/'))
        .map(|moved| moved.to)
}

pub(crate) fn find_project(slug: &str) -> Option<&'static Project> {
    all_projects().find(|p| p.slug == slug)
}

const ZWIPE: Project = Project {
    name: "Zwipe",
    slug: "zwipe",
    headline: "Full-stack MTG deck builder. Axum backend, Dioxus frontend, PostgreSQL, 120k+ printings.",
    category: "Full-Stack Application",
    repo_url: "https://github.com/scadoshi/zwipe",
    summary: "Mobile-first Magic: The Gathering deck builder with swipe-based navigation.",
    card_bullets: &[
        "iOS and Android apps from one Rust codebase",
        "Its own server and database, with fast search across 120,000+ card printings",
        "The build rejects any code that could crash on bad data",
    ],
    impact_metric: "1,200+ users on the App Store, Google Play, and zwipe.net.",
    objective: "Build a full-stack MTG deck builder with swipe-based navigation as a single-language Rust project. Eight workspace crates: zwipe-core (shared domain), zerver (Axum API, plus a zervice background-sync binary), zwiper (Dioxus mobile app), zwiper-web (the web app at app.zwipe.net), zwipe-client (the typed API client every client calls), zwipe-ui (the screen logic, Dioxus-free so web, desktop and terminal clients draw the same screens), components (the Magic UI, over [Orangui](https://github.com/scadoshi/orangui), the UI kit in its own repo), zite (the public site: guides, changelog, shared deck pages). Full commander support: partners, backgrounds, oathbreaker. See the [architecture](https://zwipe.net/about/) and [demo](https://zwipe.net). Live on the App Store and Google Play.",
    tags: &["ios", "android", "hexagonal"],
    media: &[
        MediaItem {
            src: asset!("/assets/projects/zwipe/1_swipe.mp4"),
            alt: "Swiping cards right to add them to a deck and left to skip them",
            caption: Some("Swipe right to add a card, left to skip it"),
            kind: MediaKind::Video {
                width: 540,
                height: 1110,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/zwipe/2_stats.mp4"),
            alt: "Scrolling a deck's stats: price, mana curve and colors",
            caption: Some("Price and mana curve for the deck you're building"),
            kind: MediaKind::Video {
                width: 540,
                height: 1110,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/zwipe/3_playstyle.mp4"),
            alt: "The Playstyle screen: most-played colors, Oracle tags and suggested commanders",
            caption: Some("The colors and Oracle tags you play most, and commanders that fit them"),
            kind: MediaKind::Video {
                width: 540,
                height: 1110,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/zwipe/4_activity.mp4"),
            alt: "The Activity screen: swipe and search history, card roles and most skipped cards",
            caption: Some("Your swipes and searches over the year, and the cards you skip most"),
            kind: MediaKind::Video {
                width: 540,
                height: 1110,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/zwipe/5_deck.mp4"),
            alt: "A deck's Cards page: the commander and MVPs in a strip up top, then the cards grouped by type",
            caption: Some("Your deck: commander and MVPs up top, every card a tap away"),
            kind: MediaKind::Video {
                width: 540,
                height: 1110,
            },
        },
    ],
    approach: &[
        "One Rust codebase compiles to native iOS and Android through Dioxus. No JS bridge, no separate frontend repo",
        "A shared domain crate backs both the Axum API and the app, so the filter UI and the server's SQL search are built from the same query builder and cannot drift apart",
        "Argon2id, single-use rotating refresh tokens, and a Password type that is consumed on hash so plaintext has nowhere to leak to",
        "Every API call is described once, method and path and response type together, and one generic function sends them all. The app and the site cannot disagree about what an endpoint looks like",
        "CI promotes every configured clippy rule to an error, unwrap among them. Nightly Postgres backups to R2",
    ],
    snippets: &[
        Snippet {
            title: "One Search Predicate, Two Front Doors",
            lang: "rust",
            code: r#"// CardCriteria: the shared predicate core (~60 fields) with matches()
// CardQuery:    criteria + Limit + offset + sort, the server's SQL path
// Cards:        a Vec<Card> already in hand, criteria only, no pagination

let builder = CardQueryBuilder::with_name_contains("dragon");

// Server path: a bounded query POSTed to the API, compiled to SQL
// against the latest_cards materialized view
let query: CardQuery = builder.build()?;

// Device path: filter a loaded deck locally with the same predicate,
// no round-trip
let shown: Vec<Card> = Cards::from(deck_cards)
    .matching(&builder.build_criteria()?)
    .sorted(CardSortKey::Cmc, true)
    .into();

// Grouping stays an extension trait on Vec<Card>: fixed-order labeled
// buckets, and CardRole grouping is multi-bucket (one card, many roles)
let groups = deck_cards.group_by(GroupByOption::CardType);"#,
            description: "One predicate core, two front doors. The server compiles it to SQL, the app runs it in memory, and the same builder emits either, so the filter UI cannot drift from the API.",
        },
        Snippet {
            title: "Swipe Gesture Engine",
            lang: "rust",
            code: r"// The gesture logic lives once, in a trait. Touch and mouse adapt to it.
trait OnSwipe {
    fn onswipestart(&mut self, point: ClientPoint);
    fn onswipemove(&mut self, point: ClientPoint);
    fn onswipeend(&mut self, point: ClientPoint, config: &SwipeConfig);
}

// A swipe registers on distance OR velocity, and the axis locks on the
// first movement so a diagonal drag cannot fire two directions.
if distance > config.distance_threshold
    || (distance > 10.0 && speed > config.speed_threshold)
{
    match self.traversing_axis {
        Some(Axis::X) if delta.x < 0.0 => self.latest_swipe = Some(Dir::Left),
        Some(Axis::X) if delta.x > 0.0 => self.latest_swipe = Some(Dir::Right),
        _ => {}
    }
}",
            description: "Built across 11 files with no gesture library. Axis locking and a velocity threshold are what make quick flicks register without diagonal drags firing twice.",
        },
        Snippet {
            title: "87-Column Upsert Automation",
            lang: "rust",
            code: r#"// One constant holds all 87 field names; everything else derives from it,
// so a new Scryfall column never has to be added in five places.
const FIELDS: &str = "arena_id id lang mtgo_id oracle_id cmc ...";

// Traits give QueryBuilder the card-shaped methods, so the whole
// 87-column upsert is one chain.
QueryBuilder::new("INSERT INTO scryfall_data (")
    .push(scryfall_data_fields())
    .push(") VALUES ")
    .bind_cards(scryfall_data)
    .push(bulk_upsert_conflict_fields())
    .push(" RETURNING *;")

// Five strategies compose, each adding one capability: chunk and skip
// unchanged, diff against the DB, chunk within the parameter limit, one
// statement per chunk, then single-card fallback."#,
            description: "Postgres caps a statement at 65,535 parameters, which at 87 fields a card means chunking. The single-card fallback is what stops one bad record taking 100k others with it.",
        },
    ],
    obstacles: &[
        "ScryfallData has 87 fields, and hexagonal architecture wants a separate database type. Maintaining 87 fields twice felt untenable solo, so the domain type carried a feature-gated sqlx derive for a while. That bend has since been unbent: a real database type lives in the outbound layer and converts inward",
        "Postgres caps a statement at 65,535 parameters, and 87 fields per card means batching. Zwipe uses half the limit, which works out to 376 cards a batch. Five upsert strategies compose to handle it, with card-by-card fallback so one bad record never blocks 100k others",
        "Search over 120k printings returned the same card once per printing, and substring search crawled. A materialized view pre-deduplicates to one row per name with trigram indexes, refreshed nightly",
    ],
    progress: "Live on the [App Store](https://apps.apple.com/us/app/zwipe-tcg/id6761341603), [Google Play](https://play.google.com/store/apps/details?id=com.scadoshi.zwipe), and [zwipe.net](https://zwipe.net), with regular releases since launch. Full deck management, swipe-based building, the commander system (partners, backgrounds, oathbreaker), synergy-ranked card suggestions, deck sharing via public links, draw-odds and price/land targets, card roles, maybeboard/sideboard, import/export, and 50 themes. Dependencies scanned weekly against the RustSec advisory database; nightly backups.",
    impact: "Built and run alone, end to end: the server, the database, both app stores and the website, shipped on a regular release cadence from one Rust codebase.",
    site_url: Some("https://zwipe.net"),
    store_url: None,
    privacy_path: None,
    changelog_path: None,
    scope: None,
    status: ProjectStatus::Doing,
};

const ORANGUI: Project = Project {
    name: "Orangui",
    slug: "orangui",
    headline: "The Rust UI kit under Zwipe, Cairn and this site, with 50 color themes.",
    category: "UI Kit",
    repo_url: "https://github.com/scadoshi/orangui",
    summary: "The components my apps and this site share, moved out of Zwipe's repo.",
    card_bullets: &[
        "One Dioxus crate that knows none of the apps using it",
        "50 themes, dark and light, each color tested for contrast",
        "A test keeps the success, warning and error colors for outcomes",
    ],
    impact_metric: "Swapped under this site, no visible change",
    objective: "This site and Cairn already used Zwipe's components, but they lived in Zwipe's repo, so a style fix here meant a Zwipe deploy and a re-pin. One corner radius took five. Give the kit its own repo.",
    tags: &["dioxus", "css", "themes"],
    media: &[],
    approach: &[],
    snippets: &[],
    obstacles: &[],
    progress: "Split out on 12 October 2026. This site, Zwipe and Cairn all run on it.",
    impact: "Fixing a style on this site no longer means shipping Zwipe. A shared fix lands once, and each host takes it when it re-pins.",
    site_url: None,
    store_url: None,
    privacy_path: None,
    changelog_path: None,
    scope: None,
    status: ProjectStatus::Doing,
};

const HALO_ACTION_IMPORTER: Project = Project {
    name: "Halo Action Importer",
    slug: "halo-action-importer",
    headline: "Production bulk import tool. Millions of records, resilient retry, incremental caching.",
    category: "Production Data Tooling",
    repo_url: "https://github.com/scadoshi/halo_action_importer",
    summary: "CLI for bulk importing actions into the Halo Software suite from CSV and Excel.",
    card_bullets: &[
        "Runs unattended for hours against an unreliable API, handling various failures",
        "Per-failure handling: one token refresh on a 401, bounded report retries, posts never sent twice",
        "Two-tier cache survives restarts and concurrent writes via fs2 file locks",
    ],
    impact_metric: "Weeks of manual work, automated.",
    objective: "Bulk-import millions of records into Halo Software from CSV and Excel against a production API. Must survive every real failure mode: network errors, token expiry, missing tickets, partial batch failures, inconsistent data formats across client exports.",
    tags: &["cli", "csv", "excel"],
    media: &[
        MediaItem {
            src: asset!("/assets/projects/halo-action-importer/full_run.mp4"),
            alt: "Full import run with batching and only-parse validation",
            caption: Some(
                "Full run: batching across multiple sizes and only-parse mode validating inbound data",
            ),
            kind: MediaKind::Video {
                width: 1844,
                height: 1134,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/halo-action-importer/showing_imported_actions.mp4"),
            alt: "Imported actions resulting from the run",
            caption: Some("Resulting actions imported into Halo"),
            kind: MediaKind::Video {
                width: 1624,
                height: 1062,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/halo-action-importer/logging_and_cache.mp4"),
            alt: "Per-run log directory and cache files",
            caption: Some("Per-run log directory and the two-tier cache"),
            kind: MediaKind::Video {
                width: 1624,
                height: 1062,
            },
        },
    ],
    approach: &[
        "Recovery is per failure mode rather than blanket retry. A 401 refreshes the token once. A report that times out is tried again a minute later, up to three times. A post is never resent, since Halo may have stored it anyway, so its batch goes to retry.csv. A missing ticket is skipped for the rest of the run, and a bad row is set aside without taking the batch with it",
        "When a batch fails, actions are regrouped by ticket and retried per group. That salvages the most imports and names exactly which tickets do not exist",
        "Deduplication moved from a Halo report, to a split across resources, to a local cache of roughly 8M existing action IDs pulled straight from the database. Each stage was the previous one falling over",
    ],
    snippets: &[
        Snippet {
            title: "Resilience Pattern",
            lang: "rust",
            code: r"// Every failure mode has a specific recovery strategy
401 Unauthorized       → refresh the token once, try again
504 or drop, report    → try again a minute later, three tries
504 or drop, post      → never resent; the batch goes to retry.csv
Missing ticket (404)   → skip its actions for the rest of the run
Row that will not parse → count it failed, write it to unparsed.csv",
            description: "No blanket retry. Each failure mode gets the recovery that fits it, and nothing is posted twice.",
        },
        Snippet {
            title: "Retry Strategy Evolution",
            lang: "rust",
            code: r"// v1: Binary search to find bad ticket in failed batch
//     O(log(batch_size) * failures): too many API calls
//
// v2: Ticket-grouped retry (current)
//     Group actions by ticket_id, retry each group
//     O(unique_tickets): maximizes successful imports
//     Missing tickets marked permanently failed
fn retry_by_ticket_group(batch: Vec<Action>) -> Result<Stats> {
    let groups = batch.group_by(|a| a.ticket_id);
    for (ticket_id, actions) in groups {
        match import_group(&actions).await {
            Ok(_) => stats.success += actions.len(),
            Err(e) if e.is_missing_ticket() => {
                cache.mark_missing(ticket_id);
                stats.skipped += actions.len();
            }
            Err(e) => return Err(e),
        }
    }
}",
            description: "The commit history shows this progression. Binary search was clever but wrong. Ticket-grouped retry is simpler and more efficient.",
        },
        Snippet {
            title: "Cache Evolution",
            lang: "rust",
            code: r"// v1: Single report endpoint
//     Fetch all existing IDs from Halo before each run
//     Worked fine at ~100k IDs. Timed out at ~1M+
//
// v2: Split across multiple report resources
//     Each resource serves a subset of IDs
//     Cache per-resource to avoid refetching
//     Still hit timeouts as dataset grew to millions
//
// v3: Manual cache from direct database query (current)
//     Query Halo DB for all ~8M existing action IDs
//     Store locally, merge with per-run imported IDs
//     The cache is the default; --sync-from-halo refreshes it
fn read_cached_ids() -> CacheData {
    let mut action_ids = HashSet::new();
    // JSON cache: resource-grouped existing IDs
    // Text cache: imported IDs (append-only per run)
    // Both locked with fs2 for concurrent access
}",
            description: "The biggest obstacle was remembering work already done. Each stage worked until the dataset outgrew it. I was the only one importing so a local cache was safe as the source of truth.",
        },
    ],
    obstacles: &[
        "Dedup at scale. A single report worked at ~100k IDs and timed out as the data grew; splitting it bought time and then timed out too. The answer was a direct DB query for all ~8M IDs, safe only because I was the sole importer",
        "Binary search was the wrong abstraction for batch failures. Too many API calls for what ticket-grouped retry does more simply",
    ],
    progress: "Used in production for client data migrations.",
    impact: "Cut client migrations from weeks to days. Runs unattended for hours against millions of records, recovering on its own from expired logins, report timeouts and missing tickets, and setting aside anything it cannot safely resend.",
    site_url: None,
    store_url: None,
    privacy_path: None,
    changelog_path: None,
    scope: None,
    status: ProjectStatus::Done,
};

const HALO_CUSTOM_FIELD_BUILDER: Project = Project {
    name: "Halo Custom Field Builder",
    slug: "halo-custom-field-builder",
    headline: "Shipped CLI tool. Bulk-creating custom fields across Halo Software products with cross-platform binaries.",
    category: "Production Data Tooling",
    repo_url: "https://github.com/scadoshi/halo_custom_field_builder",
    summary: "CLI that bulk-creates custom fields across Halo Software products from CSV definitions.",
    card_bullets: &[
        "Type-safe domain modeling: invalid data rejected before any API call",
        "OAuth 2.0 with cached tokens; 30-second expiry buffer prevents edge-case 401s",
        "Cross-platform binaries via GitHub Actions matrix (Windows, macOS Intel + ARM, Linux)",
    ],
    impact_metric: "Hours to minutes, used in real client implementations.",
    objective: "Read custom field definitions from CSV and create them across Halo Software products via the API. Must support all 8 field types, handle auth, respect rate limits, ship as cross-platform binaries.",
    tags: &["oauth2", "csv"],
    media: &[
        MediaItem {
            src: asset!("/assets/projects/halo-custom-field-builder/full_process.mp4"),
            alt: "Full process: debug mode, regular mode, CSV used, and logs rendered",
            caption: Some("Full process: debug mode, regular mode, CSV used, and logs rendered"),
            kind: MediaKind::Video {
                width: 1624,
                height: 1062,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/halo-custom-field-builder/build_field_by_hand.mp4"),
            alt: "Manually creating a custom field",
            caption: Some("Manually creating a custom field"),
            kind: MediaKind::Video {
                width: 1624,
                height: 1062,
            },
        },
    ],
    approach: &[
        "Name, Label and FieldType validate at construction, so a malformed field is rejected before anything reaches the API",
        "The OAuth token is cached and checked before every request, with a 30-second expiry buffer, so a long run or a pause in debug mode renews it rather than failing with a 401",
        "Import mode runs straight through; debug mode walks field by field with process, skip or quit, which is what made it usable against real client data",
    ],
    snippets: &[
        Snippet {
            title: "Layered Architecture",
            lang: "rust",
            code: r"// bin/main.rs: orchestration only
// lib/: all logic lives here
//
// inbound/
//   readers.rs     CSV parsing, header-position detection
//   screens.rs     Interactive TUI (import mode, debug mode)
//
// domain/
//   models/        CustomField, Name, Label, FieldType (8 variants)
//   import_result  Per-field success and failure tracking
//   logging        Dual output (terminal + file), auto-cleanup
//
// outbound/
//   auth/client    OAuth 2.0, the token cached and renewed before each request
//   auth/token     Expiry check with 30-second buffer
//   field_client   API calls with rate limiting
//   http_custom_field  Domain-to-API type mapping via From impl",
            description: "Same inbound/domain/outbound pattern used in Zwipe. Each layer has a clear responsibility. Domain types know nothing about CSV or HTTP. The bin crate just wires the layers together.",
        },
        Snippet {
            title: "Domain Validation",
            lang: "rust",
            code: r"// Newtypes with validation at construction
struct Name(String);  // max 64, alphanumeric + underscore only
struct Label(String); // max 256 characters

// 8 field types, some with sub-type enums
enum FieldType {
    Text { input_type: TextInputType },        // 7 input variants
    SingleSelect { input_type: SingleSelectInputType, selection_options: Vec<String> },
    Date { input_type: DateInputType },         // 2 input variants
    Memo, MultiSelect { selection_options: Vec<String> },
    Time, Checkbox, Rich,
}

// Domain → API mapping via From trait
impl From<&CustomField> for HttpCustomField {
    fn from(value: &CustomField) -> Self {
        // Validated domain type maps to Halo's expected JSON shape
        // type_id, input_type_id, selection_options all derived from FieldType
    }
}",
            description: "Invalid data is rejected at parse time with specific error messages (row number + field name). By the time a CustomField reaches the API client, it is guaranteed valid.",
        },
    ],
    obstacles: &[
        "Selection options contain commas, and Halo's API separates options by comma. Options get stripped before joining",
        "Real client CSVs do not keep columns in the expected order, so parsing goes by header position rather than index, and errors name the row and the field",
    ],
    progress: "Shipped. Tagged v1.0.0 with cross-platform releases via GitHub Actions. Used in production for client implementations.",
    impact: "Reduced enterprise configuration time from hours to minutes. Ships as tagged cross-platform binaries, so an implementer runs it without a Rust toolchain.",
    site_url: None,
    store_url: None,
    privacy_path: None,
    changelog_path: None,
    scope: None,
    status: ProjectStatus::Done,
};

const MARVIN: Project = Project {
    name: "Marvin",
    slug: "marvin",
    headline: "CLI chatbot on Rig framework. Streaming, tool use, web search, context management.",
    category: "AI Tooling",
    repo_url: "https://github.com/scadoshi/marvin",
    summary: "Interactive CLI chatbot built on Rig with Claude. A Rust agent-plumbing learning project.",
    card_bullets: &[
        "Streaming responses; 4 Tavily web tools with Arc-shared client; math tools",
        "Chat persistence with session IDs; token tracking; context compaction",
        "Dynamic model discovery from Anthropic's API",
        "Found deprecated model constants in Rig and sent a PR across 17 files",
    ],
    impact_metric: "Found and reported an upstream bug, with a proposed fix",
    objective: "Learn the [Rig](https://github.com/0xPlaygrounds/rig) AI framework by building a real CLI chatbot on [Anthropic's Claude](https://www.anthropic.com/claude). Each feature should teach something new about Rig or Rust, prioritizing learning over shipping.",
    tags: &["rig", "claude"],
    media: &[
        MediaItem {
            src: asset!("/assets/projects/marvin/help_cmd_std_chat.mp4"),
            alt: "Help command and a standard chat exchange",
            caption: Some("/help and a standard chat exchange"),
            kind: MediaKind::Video {
                width: 1580,
                height: 1018,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/marvin/commands.mp4"),
            alt: "Slash command tour",
            caption: Some("Slash command tour"),
            kind: MediaKind::Video {
                width: 1624,
                height: 1062,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/marvin/import_chat_math_tool_call.mp4"),
            alt: "Importing a chat and a math tool call",
            caption: Some("Importing a chat and a math tool call"),
            kind: MediaKind::Video {
                width: 1624,
                height: 1062,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/marvin/tavily_web_tool_calls.mp4"),
            alt: "Tavily web search tool calls",
            caption: Some("Tavily web search tool calls"),
            kind: MediaKind::Video {
                width: 1624,
                height: 1062,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/marvin/model_switch_mid_chat.mp4"),
            alt: "Switching Anthropic models mid-chat",
            caption: Some("Switching Anthropic models mid-chat"),
            kind: MediaKind::Video {
                width: 1624,
                height: 1062,
            },
        },
    ],
    approach: &[
        "Found a live bug in [Rig](https://github.com/0xPlaygrounds/rig): hardcoded model constants had gone stale and were 404ing the API. Filed [issue #1370](https://github.com/0xPlaygrounds/rig/issues/1370) with a stopgap PR, and argued in the thread that constants pinned to someone else's source of truth are the wrong primitive. Marvin fetches the model list at runtime instead",
        "Each slash command is a method on Chat in its own file, routed through one ChatInput enum. It started as one file and grew module boundaries as it earned them",
        "schemars derives the JSON schema for each tool from the Rust types, so the definitions cannot drift from the code",
    ],
    snippets: &[
        Snippet {
            title: "Tool Architecture",
            lang: "rust",
            code: r#"#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub(crate) struct SearchArgs {
    #[schemars(description = "The search query to execute")]
    pub query: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(description = "Search category")]
    pub topic: Option<Topic>,
    // ...16 more optional Tavily parameters
}

impl Tool for Search {
    const NAME: &'static str = "search_web";
    type Args = SearchArgs;
    type Output = Value;
    type Error = ToolError;

    async fn definition(&self, _prompt: String) -> ToolDefinition {
        ToolDefinition {
            name: Self::NAME.to_string(),
            description: "Search the web for current information using Tavily API".to_string(),
            parameters: schema_for!(SearchArgs).into(),
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        self.client.request(SEARCH_PATH, args, "Search").await
    }
}"#,
            description: "schemars derives each tool's JSON Schema from its Rust type, so the definition can't drift from the code. All four web tools share one Arc<TavilyClient> and one request method that checks the status before it parses the body.",
        },
        Snippet {
            title: "Command Dispatch",
            lang: "rust",
            code: r"// Every line parses into a ChatInput. Commands match case-insensitively;
// a message goes to the model as typed.
match chat.input() {
    ChatInput::ClearContext => chat.clear_context(),
    ChatInput::SwitchModel => chat.switch_model(&mut std::io::stdin().lock()),
    ChatInput::CompactContext => chat.compact_context().await?,
    ChatInput::ExitProcess => {
        chat.exit_process()?;
        break;
    }
    ChatInput::SendMessage(message) => {
        let message = message.to_owned();
        chat.clear_input();
        chat.stream(Message::user(message)).await;
    }
    // ...one arm per slash command
}",
            description: "Adding a command is a variant, a line in the parser, and a method on Chat in its own file under user_commands/. /model reads from any BufRead, so its tests feed it lines instead of a terminal.",
        },
        Snippet {
            title: "Dynamic Model Discovery",
            lang: "rust",
            code: r#"pub(crate) async fn fetch_models(base_url: &str, api_key: &str) -> anyhow::Result<Vec<ModelInfo>> {
    let response = Client::new()
        .get(format!("{base_url}/v1/models?limit={MODELS_PAGE_LIMIT}"))
        .header("anthropic-version", "2023-06-01")
        .header("X-Api-Key", api_key)
        .send()
        .await?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await?;
        anyhow::bail!("listing models failed with {status}: {body}");
    }
    let body = response.json::<serde_json::Value>().await?;
    let models_response: ModelsResponse = serde_json::from_value(body)?;
    Ok(models_response.data)
}"#,
            description: "Rig's hardcoded constants drift the moment Anthropic ships a model; that's the bug behind issue #1370. Marvin asks Anthropic what exists at startup and numbers the list, and /model picks from the same list mid-chat.",
        },
    ],
    obstacles: &[
        "Streaming output appeared in chunks until it turned out print!() without a newline needs a manual flush()",
        "Tavily rejects null for optional fields, which serde sends by default. #[serde(skip_serializing_if)] fixed it",
        "A later audit found every message reaching the model twice: Marvin added it to the history, then Rig appended it again. A local test server that records the real request now pins it, along with a full tool round trip",
    ],
    progress: "Active. Streaming, tools, persistence, and context management all working. Roadmap: RAG with local files, persistent memory, MCP server integration.",
    impact: "A learning project that found a bug in the framework it was built on. Reported it to Rig with a proposed fix, argued for a better pattern in the thread, and shipped that pattern in Marvin rather than waiting for upstream.",
    site_url: None,
    store_url: None,
    privacy_path: None,
    changelog_path: None,
    scope: None,
    status: ProjectStatus::Done,
};

const CHICKADEE: Project = Project {
    name: "Chickadee",
    slug: "chickadee",
    headline: "A learning LSM-tree key-value store, built from the Bitcask paper up. WAL, SSTables, bloom filters, compaction, and a TCP server on top.",
    category: "Database Internals",
    repo_url: "https://github.com/scadoshi/chickadee",
    summary: "Key-value store that started from the Bitcask paper and grew, phase by phase, into a small LSM tree. Built to learn the ideas LevelDB and RocksDB are made of, not to compete with them.",
    card_bullets: &[
        "A network server: each client gets its own thread, and one lock guards the store",
        "Every write is logged and synced to disk before it lands, so a crash loses nothing",
        "Sorted files on disk with bloom filters, so looking up a missing key rarely touches the disk",
        "Merges old files to reclaim space, and survives a corrupted byte by skipping just that entry",
    ],
    impact_metric: "6 phases, from paper to a server clients connect to",
    objective: "Build a key-value database incrementally from the Bitcask paper (https://riak.com/assets/bitcask-intro.pdf) toward the LSM-tree architecture that powers LevelDB, RocksDB, and Cassandra. Each phase adds a real layer: durability, sorted storage, probabilistic search, compaction, crash recovery, networking, concurrency.",
    tags: &["bitcask", "crc32"],
    media: &[
        MediaItem {
            src: asset!("/assets/projects/chickadee/01-cli-basics.mp4"),
            alt: "CLI REPL: set, get, and a delete that writes a tombstone",
            caption: Some("Set, get, and a delete that writes a tombstone rather than erasing"),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/chickadee/02-wal-on-disk.mp4"),
            alt: "Hex dump of the write-ahead log showing headers, magic bytes, keys and values",
            caption: Some(
                "The WAL in hex: a 10-byte header per entry, and CD marking every boundary",
            ),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/chickadee/03-durability.mp4"),
            alt: "Process killed and restarted, with keys rebuilt by replaying the log",
            caption: Some("Kill the process and the memtable dies with it. The log rebuilds it"),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/chickadee/04-corruption-recovery.mp4"),
            alt: "One byte flipped in the log; the bad entry is dropped and later entries survive",
            caption: Some("One flipped byte: the bad entry is dropped, everything after it lives"),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/chickadee/05-concurrent-clients.mp4"),
            alt: "Two TCP clients reading and writing the same store on separate threads",
            caption: Some("Two connections, two threads, one store"),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
    ],
    approach: &[
        "Built phase by phase from the Bitcask paper up to a full LSM-tree: WAL, memtable, SSTables, bloom filters, k-way compaction, then a TCP server on top",
        "Every entry carries a 10-byte header with magic bytes and a CRC32. When a checksum fails the reader scans byte-by-byte to the next magic marker, so corruption costs one entry instead of the file",
        "Bloom filters sit in each SSTable as a footer. Kirsch-Mitzenmacher double hashing, two xxh3 seeds, about 1% false positives, which keeps negative lookups off the disk",
        "Compaction merges every SSTable at once rather than pairwise, and drops tombstones that have outlived what they were hiding",
    ],
    snippets: &[
        Snippet {
            title: "Corruption Recovery",
            lang: "rust",
            code: r"// 10-byte header: [magic: 0x4443 (2B)][crc32 (4B)][len (4B)]
// If magic or checksum fails, scan forward byte-by-byte
fn header_read_next(&mut self) -> anyhow::Result<Option<Entry>> {
    loop {
        match try_read_header(&mut self.reader) {
            Ok(entry) => return Ok(Some(entry)),
            Err(CorruptionType::NotEnoughBytes) => return Ok(None), // EOF
            Err(CorruptionType::MagicBytesMismatch) => {
                // Advance 1 byte past the bad position, retry
                self.reader.seek(SeekFrom::Current(-(HEADER_SIZE as i64 - 1)))?;
            }
            Err(CorruptionType::ChecksumMismatch) => {
                // CRC32 doesn't match, skip this entry
                self.reader.seek(SeekFrom::Current(-(HEADER_SIZE as i64 - 1)))?;
            }
            Err(CorruptionType::ParseError) => {
                // Magic+CRC valid but wincode parse failed, skip entry
            }
        }
    }
}",
            description: "A crash mid-write can leave partial data in the WAL. Instead of failing on startup, the reader scans past garbage to find the next valid entry. Four distinct corruption types so callers know exactly what went wrong.",
        },
        Snippet {
            title: "Bloom Filter",
            lang: "rust",
            code: r"// Kirsch-Mitzenmacher: two xxh3 seeds, k=7, ~1% false positive rate
fn positions(key: &[u8], bit_count: usize) -> impl Iterator<Item = usize> {
    let h1 = xxh3::hash64_with_seed(key, 0);
    let h2 = xxh3::hash64_with_seed(key, 1);
    (0..7).map(move |i| {
        (h1.wrapping_add((i as u64).wrapping_mul(h2)) % bit_count as u64) as usize
    })
}

impl BloomFilter {
    pub fn insert(&mut self, key: &[u8]) {
        for pos in positions(key, self.bit_count) {
            self[pos / 8] |= 1 << (pos % 8);
        }
    }
    // any bit unset → definitely absent; all set → probably present
    pub fn may_contain(&self, key: &[u8]) -> bool {
        positions(key, self.bit_count).all(|pos| self[pos / 8] & 1 << (pos % 8) != 0)
    }
}

// blanket impl: any R: Read + Seek gains read_bloom_filter() automatically
impl<R: Read + Seek> BloomFilterReader for R {
    fn read_bloom_filter(&mut self) -> anyhow::Result<Option<BloomFilter>> { ... }
}",
            description: "insert() and may_contain() are symmetric: same positions(), opposite bit operations. Two hash seeds replace k separate functions. The blanket impl makes the trait the extension point: no wrapper, just import it.",
        },
        Snippet {
            title: "K-Way Merge: compact()",
            lang: "rust",
            code: r"// Every SSTable is merged at once rather than pairwise. Each holds a
// cursor, and each pass takes the globally smallest key across all of them.
loop {
    sstables.retain(|(entry, _)| entry.is_some());
    let Some(min) = /* smallest key across all active cursors */ else { break };

    for (entry, sstable) in &mut sstables {
        let Some(entry_ref) = entry.as_ref() else { continue };
        let is_participant = entry_ref.key() == min;
        // Newest file wins: seen_keys means a later version already landed.
        if is_participant && !seen_keys.contains(min.as_str()) {
            seen_keys.insert(min.clone());
            if let Entry::Set { .. } = entry_ref {
                memtable.process(entry_ref.clone())?;
            }
            // A tombstone is marked seen and dropped. It has done its job.
        }
        if is_participant { *entry = sstable.read_next_entry()?; }
    }
}",
            description: "Files are read newest-to-oldest, so the first version of a key wins and the rest are skipped. Tombstones get recorded and then dropped, which is what stops them accumulating forever.",
        },
    ],
    obstacles: &[
        "Tombstone resurrection. Splitting Entry into separate WAL and SSTable types assumed SSTables only ever held writes, so deleting a flushed key cleared the memtable while the SSTable still had the original. The key came back on the next read. One Entry enum now threads tombstones through every layer",
        "flush_count has to be read from the existing SSTable count at startup rather than starting at zero, or a restart compacts on the wrong schedule",
    ],
    progress: "Complete. All 6 phases done, with TCP integration tests alongside the unit tests.",
    impact: "Started from a paper and ended with a store you can connect to. Each layer was built to understand why the production engines have it.",
    site_url: None,
    store_url: None,
    privacy_path: None,
    changelog_path: None,
    scope: Some(
        "A learning build, not an engine. One lock guards the whole store, every write is fsynced on its own, and compaction rewrites every SSTable at once rather than by level. There are no levels and no compression. Each of those is a later phase in the real engines, and leaving them out kept every layer small enough to get right.",
    ),
    status: ProjectStatus::Done,
};

const HERON: Project = Project {
    name: "Heron",
    slug: "heron",
    headline: "My personal server. Every number on this site is its answer: commits from GitHub, lines, tests and lints it measures itself, cached in Steller.",
    category: "Live Service",
    repo_url: "https://github.com/scadoshi/heron",
    summary: "Serves every number on this site, measuring the ones GitHub does not have, cached in Steller.",
    card_bullets: &[
        "Rust web service (Axum) whose core logic runs without HTTP, GitHub or the clock, so it tests in isolation",
        "Counts lines, tests and lints in each repository after every push",
        "Caches in Steller, and falls back to memory when Steller is down",
        "Talks to Steller through a Redis protocol client written by hand",
    ],
    impact_metric: "Found a bug in Steller on its first day live",
    objective: "Give Steller a real job. Thirteen small JSON values would fit in a HashMap, and Heron runs on one if asked. It runs on Steller because Steller's best bugs were found by running it, never by its tests.",
    tags: &["axum", "resp", "systemd"],
    media: &[],
    approach: &[
        "A snapshot carries its own freshness and the cache keeps it longer than that. When GitHub is down there is still something to serve, marked stale",
        "The cache cannot fail a request. A failed read is a miss, a failed write is logged, and the error type has no variant for either",
        "Repo names are a validated type. A path traversal or a smuggled header cannot be built, so no adapter has to check for one",
        "Nothing is measured on request. A sweep on a timer compares GitHub's pushed_at with the last measurement and downloads only what moved, so a repository nobody touches is never fetched twice",
    ],
    snippets: &[
        Snippet {
            title: "After a rejection, hang up",
            lang: "rust",
            code: r#"fn keep_unless_rejected(
    slot: &mut Option<Connection>,
    connection: Connection,
    reply: Reply,
) -> Result<Reply, CacheError> {
    match reply {
        Reply::Error(message) => Err(CacheError(anyhow::anyhow!(
            "steller rejected the command: {}",
            String::from_utf8_lossy(&message)
        ))),
        reply => {
            *slot = Some(connection);
            Ok(reply)
        }
    }
}"#,
            description: "The connection goes back in its slot only after a good reply. A rejected command leaves answers behind, and the next command would read one as its own.",
        },
        Snippet {
            title: "Three caches, one type",
            lang: "rust",
            code: r"let Services { stats, health, counts, calendar } = match config.cache_backend {
    CacheBackend::Memory => services(
        github,
        tarball,
        MemoryCache::new(),
        settings,
        counts_settings,
        calendar_settings,
    ),
    CacheBackend::Steller(address) => services(
        github,
        tarball,
        StellerCache::new(address)?,
        settings,
        counts_settings,
        calendar_settings,
    ),
    CacheBackend::Layered(address) => services(
        github,
        tarball,
        LayeredCache::new(StellerCache::new(address)?, MemoryCache::new(), retain),
        settings,
        counts_settings,
        calendar_settings,
    ),
};",
            description: "Each arm builds the four services over a different cache type and hands back the same struct of Arc<dyn Erased…Service>. The backend is an environment variable.",
        },
        Snippet {
            title: "When to measure again",
            lang: "rust",
            code: r"fn needs_measuring(cached: Option<&Snapshot<Counts>>, pushed_at: Option<DateTime<Utc>>) -> bool {
    match cached {
        None => true,
        Some(snapshot) => pushed_at.is_some_and(|pushed_at| pushed_at > snapshot.fetched_at),
    }
}",
            description: "The whole policy. GitHub already says when a repository was last pushed to, and the stats cache already holds that, so the sweep needs no clock of its own. A measurement with no known push behind it stands.",
        },
    ],
    obstacles: &[
        "Steller rejected any command that reached it in more than one read. A 14-byte PING showed it on the production box, and it is fixed. It answered the leftovers too, so Heron still hangs up after any rejection",
        "Every unit test passed with the fallback empty. After a restart the snapshots came from Steller and nothing copied them into memory. Stopping Steller for real is what showed it",
        "GitHub computes commit activity on demand and answers 202 until it is done, then lets it go cold again inside the fifteen minutes between refreshes. Nine of twelve repositories never got past the 202. The first ask starts the job, so Heron now asks twice, three seconds apart",
        "The kernel killed it at its own 128M memory limit several times a day, and systemd had it back in five seconds, so only the uptime monitors saw it. A 36 MB tarball sat in memory twice and was unpacked into /tmp, which PrivateTmp makes RAM charged to the same limit. It streams to disk now, under mimalloc, and idles near 20 MB instead of 100",
    ],
    progress: "Live at api.scadoshi.dev on its own Hetzner box, behind a Cloudflare Tunnel, with Steller beside it. This page asks it after loading; the hero and every card are its answer. The first sweep measured all twelve repositories in seven seconds.",
    impact: "Steller has a production workload, and a bug report it would not have had otherwise.",
    site_url: Some("https://api.scadoshi.dev/stats"),
    store_url: None,
    privacy_path: None,
    changelog_path: None,
    scope: None,
    status: ProjectStatus::Doing,
};

const STELLER: Project = Project {
    name: "Steller",
    slug: "steller",
    headline: "A learning Redis in Rust. Hand-written RESP wire protocol, real redis-cli clients connect.",
    category: "Network Protocols & Systems",
    repo_url: "https://github.com/scadoshi/steller",
    summary: "An in-memory key-value server that speaks Redis's wire protocol, so a real redis-cli connects to it.",
    card_bullets: &[
        "Speaks Redis's wire protocol through a parser written by hand: no protocol library, no async runtime",
        "Survives restarts by replaying a log of the exact commands clients sent",
        "Publish/subscribe messaging, delivered on each client's own thread",
        "Faster than Redis 8 under 32 clients, slower past it, both measured",
    ],
    impact_metric: "Benchmarked against Redis 8",
    objective: "Build a Redis-compatible KV server by hand, layer by layer, so the muscle survives the project. TCP, RESP framing, command dispatch, in-memory KV with TTL, durable persistence (snapshot + AOF) behind a hexagonal port, graceful shutdown, pub/sub fan-out. All written without reaching for a protocol crate.",
    tags: &["no-async", "aof", "pub-sub"],
    media: &[
        MediaItem {
            src: asset!("/assets/projects/steller/01-basics.mp4"),
            alt: "redis-cli connecting to Steller: PING, SET, GET, EXISTS, DEL",
            caption: Some("A real redis-cli connects and never notices it isn't Redis"),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/steller/02-ttl-and-set-options.mp4"),
            alt: "SET with EX and PX options, and a key expiring on its own",
            caption: Some("SET options on millisecond deadlines, and a PX key expiring live"),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/steller/03-pubsub.mp4"),
            alt: "Two clients: one subscribed, one publishing, with the push delivered out of band",
            caption: Some(
                "Pub/sub without async: the push lands while the subscriber's reader is blocked",
            ),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/steller/04-persistence-across-restart.mp4"),
            alt: "Server shut down and restarted, with the value and its TTL both surviving",
            caption: Some("Restart: the value survives and the TTL comes back lower, not reset"),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/steller/05-error-handling.mp4"),
            alt: "Three malformed commands answered with errors, session still serving",
            caption: Some("Bad input gets an error and the session keeps going"),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
    ],
    approach: &[
        "The parser is the framer. parse_one returns the frame plus whatever bytes are left over, and Incomplete is a real error variant rather than an Option, because the read loop leans on the difference between \"need more\" and \"malformed\"",
        "The AOF is the wire protocol. Every mutation is logged as the exact RESP bytes a client would have sent, so replay reuses Frame::parse_one and Command::try_from instead of a second decoder that could drift",
        "Units are newtypes. Seconds and Milliseconds are distinct types, and Seconds only survives between the parser reading a token and converting it. That caught a live bug where replay was multiplying every deadline by 1000 on each restart",
        "Pub/sub with no async. Each session splits into a reader and a writer thread, so a published message lands on a subscriber while its own reader is still blocked on the socket",
        "Blocking accept, woken on shutdown by a self-connect. The stdin thread flips the flag with Release, then opens one throwaway connection to the listener's own address; the accept loop loads with Acquire as it comes in, drops it, and exits. An idle server costs nothing and a new connection is picked up at once. The non-blocking loop with a 50ms sleep it replaced put 49ms on every connection's first request, which the first benchmark run made visible",
    ],
    snippets: &[
        Snippet {
            title: "Parser-as-Framer",
            lang: "rust",
            code: r"pub fn parse_one(bytes: &[u8]) -> Result<(Frame, &[u8]), FrameError> {
    let (header, rest) = bytes.split_crlf().ok_or(FrameError::Incomplete)?;
    let (sigil, len_bytes) = header.split_first().ok_or(FrameError::Malformed)?;
    let len: usize = std::str::from_utf8(len_bytes)?.parse()?;
    match sigil {
        b'$' => Self::parse_bulk_string(rest, len),
        b'*' => Self::parse_array(rest, len),
        _ => Err(FrameError::UnknownSigil),
    }
}",
            description: "Returns the frame plus whatever bytes were left over. Incomplete is an error variant rather than an Option because the read loop has to tell \"need more\" from \"malformed\".",
        },
        Snippet {
            title: "The Log Is the Wire Protocol",
            lang: "rust",
            code: r#"impl From<WriteCommand> for Frame {
    fn from(value: WriteCommand) -> Self {
        match value {
            WC::Set { key, value, expires_at } => {
                let mut parts = vec![
                    Frame::BulkString(b"SET".to_vec()),
                    Frame::BulkString(key),
                    Frame::BulkString(value),
                ];
                // PXAT, not EXAT. The millisecond verb is the one the parser
                // reads back without converting. The seconds verb would hand
                // replay a millisecond value and multiply it by 1000 again.
                if let Some(at) = expires_at {
                    parts.push(Frame::BulkString(b"PXAT".to_vec()));
                    parts.push(Frame::BulkString(at.get().to_string().into_bytes()));
                }
                Frame::Array(parts)
            }
            // ...DEL, PEXPIREAT, PERSIST
        }
    }
}"#,
            description: "Mutations are logged as the exact bytes a client would have sent, so replay reuses the inbound parser. Which means the encoder has to pick verbs that read back unchanged. This one nearly shipped wrong.",
        },
        Snippet {
            title: "Pub/Sub Fan-Out",
            lang: "rust",
            code: r"// The push is serialized once, then the bytes go into each subscriber's
// mpsc: the same channel their writer thread already drains to the socket.
pub fn publish(&self, message: Vec<u8>, channel: &[u8]) -> Result<u32, ChannelsError> {
    let mut reached = 0;
    let mut guard = self.channels.lock().map_err(|_| ChannelsError::MutexPoisoned)?;
    if let Some(subs) = guard.get_mut(channel) {
        // retain() fans out and prunes dead sessions in one pass
        subs.retain(|_id, tx| match tx.send(message.clone()) {
            Ok(()) => { reached += 1; true }
            Err(_) => false,
        });
    }
    Ok(reached)
}",
            description: "No thread per subscriber. The session's own writer thread is the subscriber output.",
        },
        Snippet {
            title: "Drain, Then Truncate",
            lang: "rust",
            code: r"pub fn clear(&self) -> Result<(), AofError> {
    let mut guard = self.writer.lock().map_err(|_| AofError::MutexPoisoned)?;
    guard.flush()?;
    guard.get_ref().set_len(0)?;
    Ok(())
}",
            description: "Compaction empties the log once a snapshot holds everything in it. The first version opened a second, non-append handle to truncate and then dropped the old BufWriter, whose pending bytes flushed at the stale cursor into the emptied file. The OS filled the gap with zeros and replay refused the file. Drain first, and never let a second handle exist.",
        },
    ],
    obstacles: &[
        "Self-deadlock on the TTL read path. The expiry lookup held the mutex guard and then called self.remove() on the expired branch. std mutexes are not reentrant, so the thread hung forever. Guards live to the end of scope, not the end of the statement",
        "A read-before-parse bug in the frame loop. TCP coalesces writes, so one read can deliver two frames; reading first meant the second sat in the buffer unseen until EOF. Parse first, read only on Incomplete",
        "The server could not restart after the first benchmark run. Compaction truncated the log through a second, non-append handle before draining the old BufWriter, so up to 8 KiB of pending bytes landed at a stale offset in an empty file and the OS filled the gap with zeros: 8,992,628 NULs, then 7,372 bytes of real frames. Replay read byte 0 and refused, correctly. It only fires past 8 KiB of writes between snapshots, so no manual session could have hit it. Fixed, with a regression test that fails on the old body",
    ],
    progress: "Done through M6: RESP, TTLs, snapshot and AOF persistence, graceful shutdown, pub/sub, and SET options on millisecond deadlines. Benchmarked against Redis 8 in September 2026; the first run found a compaction bug and a 49ms accept stall, both fixed. In production behind Heron since 2026-09-29, which found a framing bug on its first day, fixed the next. A code review in October found four more: PING with a message came back unframed, the log was not flushed before a write returned, snapshots were not synced to disk, and PERSIST could revive an expired key.",
    impact: "The in-memory counterpart to Chickadee's on-disk store. Small on purpose, but measured against Redis and run behind Heron, which is where its best bugs came from.",
    site_url: None,
    store_url: None,
    privacy_path: None,
    changelog_path: None,
    scope: Some(
        "A Redis subset, not a Redis. Strings only, so no lists, hashes or sets, and no transactions or replication. One mutex guards the map and each connection gets its own thread, which is why it wins at low client counts and falls behind Redis past 32. The benchmark shows exactly where.",
    ),
    status: ProjectStatus::Done,
};

const UPSEE: Project = Project {
    name: "Upsee",
    slug: "upsee",
    headline: "Counts pull-ups from a webcam in real time, with the pose-estimation model running on the machine, not in the cloud.",
    category: "ML Inference",
    repo_url: "https://github.com/scadoshi/upsee",
    summary: "Real-time pullup counter using webcam + MoveNet pose estimation. Runs entirely on-device.",
    card_bullets: &[
        "tract ONNX runtime for inference; no cloud dependency",
        "Counter, milestones and crop bounds are pure functions with tests",
        "Skips low-confidence frames and leaves a dead zone between up and down, so jitter doesn't add false reps",
        "Webcam frame to rep count, no Python",
    ],
    impact_metric: "On-device ML, no cloud",
    objective: "Build an end-to-end ML inference pipeline in Rust that counts pullups in real time from a webcam, using the MoveNet pose estimation model (https://huggingface.co/qualcomm/Movenet). No cloud inference: everything runs on-device via the tract ONNX runtime (https://github.com/sonos/tract).",
    tags: &["on-device", "nokhwa"],
    media: &[MediaItem {
        src: asset!("/assets/projects/upsee/upsee-demo.mp4"),
        alt: "Upsee counting pullups in real time from webcam input",
        caption: Some("Real-time pose estimation and rep counting via on-device MoveNet inference"),
        kind: MediaKind::Video {
            width: 800,
            height: 450,
        },
    }],
    approach: &[
        "tract is the Rust-native inference path. Three calls take an ONNX file to runnable: model_for_path, into_optimized, into_runnable. No Python, no cloud",
        "square_bounds picks the centered square and the frame is cropped to it before the resize. Skipping the distortion measurably improved keypoint confidence",
        "Scores are averaged across four keypoints and frames below 0.4 are skipped, so the counter never acts on a bad read",
        "A hysteresis state machine separates up from down by a dead zone, which is what stops jitter from false-counting",
    ],
    snippets: &[
        Snippet {
            title: "Inference Pipeline",
            lang: "rust",
            code: r"// Load and optimize the MoveNet ONNX model
let model = tract_onnx::onnx()
    .model_for_path(MODEL_PATH)?
    .into_optimized()?
    .into_runnable()?;

// Per frame: crop to the centered square, resize to 192x192
let (x, y, side) = domain::square_bounds(frame.width(), frame.height());
let square = imageops::crop_imm(frame, x, y, side, side).to_image();
let resized = imageops::resize(&square, 192, 192, FilterType::Triangle);

// The pixels arrive 192x192x3; MoveNet wants 1x3x192x192, scaled 0-1
let pixels = Array3::from_shape_vec((192, 192, 3), resized.into_raw())?;
let tensor: Tensor = pixels
    .permuted_axes([2, 0, 1])
    .insert_axis(Axis(0))
    .mapv(|value| f32::from(value) / 255.0)
    .as_standard_layout()
    .into_owned()
    .into();

// Output: [1, 1, 17, 3], 17 keypoints of (y, x, confidence)
let output = model.run(tvec!(tensor.into()))?;",
            description: "Three calls load the model. Each frame is cropped square, resized, and its raw pixels reshaped into the channels-first tensor MoveNet expects, with no casts or indexing.",
        },
        Snippet {
            title: "Hysteresis State Machine",
            lang: "rust",
            code: r"/// Feeds one frame's pose. Returns the new total when this frame
/// completes a rep. A frame under the confidence floor changes nothing.
pub(crate) fn observe(&mut self, pose: &Pose) -> Option<u32> {
    if pose.confidence() < self.thresholds.min_confidence {
        return None;
    }
    let hang = pose.hang();
    match self.phase {
        Phase::Down if hang < self.thresholds.up => {
            self.phase = Phase::Up;
            self.reps = self.reps.saturating_add(1);
            Some(self.reps)
        }
        Phase::Up if hang > self.thresholds.down => {
            self.phase = Phase::Down;
            None
        }
        _ => None,
    }
}",
            description: "Two thresholds with a gap between them (0.05 and 0.15 by default), so a wobble at either end never counts twice. The test for that feeds five hangs inside the gap and asserts nothing flips.",
        },
    ],
    obstacles: &[
        "Single threshold caused false counts from keypoint jitter. Hysteresis with separate UP/DOWN thresholds and a dead zone solved it",
        "Quantized MoveNet model (w8a16) is incompatible with tract: the QuantizeLinear op is unsupported. Used the full-precision float model instead",
        "tract documentation is sparse compared to Python ML libraries. Required reading source, ONNX model metadata, and tract examples to get the pipeline working",
    ],
    progress: "Working prototype. Counts pullups in real time from webcam; the counter is a pure function with tests, the camera and model are adapters. Roadmap: threshold tuning, temporal smoothing, Raspberry Pi deployment, multi-threaded capture + inference.",
    impact: "ML inference in Rust without Python or cloud dependencies, from webcam frame to rep count.",
    site_url: None,
    store_url: None,
    privacy_path: None,
    changelog_path: None,
    scope: None,
    status: ProjectStatus::Done,
};

const GOTCHA: Project = Project {
    name: "Gotcha",
    slug: "gotcha",
    headline: "A desk lock for macOS and Linux: it takes over the keyboard and mouse and photographs anyone who touches them.",
    category: "Systems Programming",
    repo_url: "https://github.com/scadoshi/gotcha",
    summary: "Locks the keyboard and mouse, takes a webcam photo of anyone who touches them, and unlocks only when the secret is typed: test, or whatever --password names.",
    card_bullets: &[
        "Linux: raw evdev with nix::poll for selective device grabbing",
        "macOS: a Core Graphics event tap that drops every keyboard and mouse event",
        "The secret matcher and the shutter are pure and tested; the platforms feed them",
        "One binary, two platforms",
    ],
    impact_metric: "2 platforms, one binary",
    objective: "A desk lock that takes over the keyboard and mouse, photographs anyone who touches them, and unlocks only with a secret key sequence. Same goal on macOS and Linux, through two very different ways of reading input.",
    tags: &["evdev", "core-graphics"],
    media: &[MediaItem {
        src: asset!("/assets/projects/gotcha/demo.mp4"),
        alt: "Keyboard and mouse input triggering intruder captures",
        caption: Some("Keyboard and mouse input triggering intruder captures"),
        kind: MediaKind::Video {
            width: 1132,
            height: 736,
        },
    }],
    approach: &[
        "cfg(target_os) switches between platform modules, with the platform-only dependencies scoped in Cargo.toml so neither target pulls the other's crates",
        "Linux enumerates /dev/input/event*, filters by capability, grabs each device and polls with nix::poll. macOS installs a Core Graphics event tap on its own thread and run loop and answers Drop for every keyboard and mouse event, while the camera shoots on the main thread",
        "The decisions live in domain.rs: Unlock matches key presses against a secret sequence, Shutter allows one shot per second, file_name stamps the photo. Each takes the key or the time as an argument, so the tests never touch a device or a camera",
    ],
    snippets: &[
        Snippet {
            title: "Platform Divergence",
            lang: "rust",
            code: r"// Same goal, completely different implementations:
//
// | Concern        | macOS                     | Linux                      |
// |----------------|---------------------------|----------------------------|
// | Grab mechanism | CGEventTap, drops events  | evdev device.grab() each   |
// | Event loop     | CFRunLoop on its thread   | nix::poll across FDs       |
// | Permissions    | Accessibility API approval| input group membership     |
// | Shutdown       | stop the run loop         | device.ungrab() on all     |
//
// Capability-based heuristics for device identification:
// is_probably_keyboard() = EV_REPEAT + KEY_A + KEY_ENTER + KEY_SPACE
// is_probably_mouse()    = REL_X + REL_Y relative axes",
            description: "The same feature requires fundamentally different system APIs on each platform. Conditional compilation keeps both behind a shared interface.",
        },
        Snippet {
            title: "Trait Extensions on Third-Party Types",
            lang: "rust",
            code: r"// Identify trait on evdev::Device: capability-based heuristics
impl Identify for Device {
    fn is_probably_keyboard(&self) -> bool {
        self.supported_events().contains(EventType::REPEAT)
            && self.supported_keys().is_some_and(|keys| {
                keys.contains(KEY_A) && keys.contains(KEY_ENTER)
            })
    }
    fn is_probably_mouse(&self) -> bool {
        self.supported_relative_axes().is_some_and(|axes| {
            axes.contains(REL_X) && axes.contains(REL_Y)
        })
    }
}",
            description: "Linux doesn't label devices as 'keyboard' or 'mouse', so you detect them by what they can do. A trait on the third-party type keeps that heuristic in one place.",
        },
        Snippet {
            title: "The secret, matched blind",
            lang: "rust",
            code: r"/// Feeds one key press. True when the last presses spell the secret.
pub fn press(&mut self, key: K) -> bool {
    if self.recent.len() == self.secret.len() {
        self.recent.pop_front();
    }
    self.recent.push_back(key);
    let unlocked = self.recent.iter().eq(self.secret.iter());
    if unlocked {
        self.recent.clear();
    }
    unlocked
}",
            description: "A rolling window of the last N presses compared to the secret, so A A A B still unlocks A A B. Generic over the key type: each platform passes its own, and nothing maps into a shared enum.",
        },
    ],
    obstacles: &[
        "rdev grabs every evdev device on Linux, including Bluetooth controllers and network adapters, which disconnects them. Only visible at runtime. Dropped to raw evdev and grab by capability instead",
        "rdev stopped blocking input on macOS: it drops an event by rewriting its type and passing it on, which current macOS ignores. Replaced it with a Core Graphics event tap that returns null, the documented way, and stops its run loop on unlock",
        "The camera library crashed the process on a Mac whose camera offers several formats at one resolution, pairing one format with another's frame rate. Vendored the macOS bindings with a two-line fix",
    ],
    progress: "Working on both macOS and Linux, tested on two Macs. Grabs input, takes timestamped photos, and unlocks when the secret is typed (test, or --password). Both platforms release cleanly. The decisions are in a domain module with tests; the platforms only own the devices.",
    impact: "Systems-level programming across platforms. Drops to raw OS interfaces (evdev, nix::poll, Core Graphics event taps) when higher-level libraries don't fit, and patches a dependency when its bug is the problem. Custom traits on third-party types, so each platform's quirks stay behind one interface.",
    site_url: None,
    store_url: None,
    privacy_path: None,
    changelog_path: None,
    scope: None,
    status: ProjectStatus::Done,
};

const RUSTMAS: Project = Project {
    name: "Rustmas",
    slug: "rustmas",
    headline: "Advent of Code tooling in Rust. Fetches inputs, runs solutions, checks them against an independent solver, submits for stars.",
    category: "Developer Tooling",
    repo_url: "https://github.com/scadoshi/rustmas",
    summary: "Advent of Code tooling in Rust. One binary that downloads puzzle inputs, runs your solutions, validates the answers against an independent solver, and submits them.",
    card_bullets: &[
        "The core logic has no network, file or command-line code in it, so it tests on its own",
        "Two HTTP clients, since only one of them needs your session cookie",
        "An invalid year or day can't be constructed, so it can't reach the website",
        "Checks each answer against an independent solver before submitting, since a wrong answer costs a cooldown",
    ],
    impact_metric: "Never submits an answer the solver rejected",
    objective: "Build the tooling around Advent of Code rather than just the puzzles: fetch an input, run a day, and know whether the answer is right before spending a submission. Wrong answers to adventofcode.com cost an escalating cooldown, so the tool checks every answer against an independent solver (https://github.com/fornwall/advent-of-code) first and only sends what that solver agrees with.",
    tags: &["cli", "http"],
    media: &[
        MediaItem {
            src: asset!("/assets/projects/rustmas/01-run-a-day.mp4"),
            alt: "Running one day's solution, showing both answers and their timings",
            caption: Some("One day, both parts, and what each one cost. Offline, from cache"),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/rustmas/02-independent-solver.mp4"),
            alt: "The same day validated against an independent solver, both parts marked correct",
            caption: Some(
                "Someone else's implementation, used as a regression check. No account needed",
            ),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/rustmas/03-every-year-at-once.mp4"),
            alt: "Every written solution across eleven years running in under half a second",
            caption: Some(
                "Drop the filters and it runs everything, skipping unwritten days before they download",
            ),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/rustmas/04-the-cache.mp4"),
            alt: "The cache on disk: puzzle text, input, and a SHA-256 of the cookie that fetched it",
            caption: Some(
                "The cache keeps the whole puzzle, plus a hash of the cookie that fetched the input",
            ),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
    ],
    approach: &[
        "The two clients are named for who they talk to, not which one is official. AocClient carries the session cookie and grades each part exactly once. SolverClient needs no account and answers the same question every time, which is what makes it a regression check rather than a one-shot",
        "Dispatch hands back a function pointer instead of calling it. The registry can be asked whether a day exists without holding its input, so a run over every year skips unwritten days before downloading anything for them",
        "Year and Day are newtypes with private fields, and Day::new takes a built Year rather than a raw number, so a day cannot exist without a validated year behind it",
    ],
    snippets: &[
        Snippet {
            title: "The Day Registry",
            lang: "rust",
            code: r"// One arm per day. Returns the solver rather than calling it.
fn solver_for(year: i32, day: i32) -> Option<Solver> {
    Some(match (year, day) {
        (2015, 1) => solve::run_day::<year_2015::day_01::Puzzle>,
        (2016, 1) => solve::run_day::<year_2016::day_01::Puzzle>,
        _ => return None,
    })
}

// The trait each day implements. Sized on purpose: new returns Self,
// so it could never go through a vtable, and the match above already
// knows every concrete type.
pub trait Solution: Sized {
    fn new(input: impl AsRef<str>) -> anyhow::Result<Self>;
    fn part_one(&self) -> anyhow::Result<Answer>;
    fn part_two(&self) -> anyhow::Result<Answer>;
}",
            description: "Handing back a function pointer means the registry can answer \"is this day written\" without an input in hand, so a run over every year downloads nothing for days nobody has solved.",
        },
        Snippet {
            title: "Merging the Two Verdicts",
            lang: "rust",
            code: r#"// AOC's word supersedes the solver's.
let notes: String = match (&self.solver_verdict, &self.aoc_verdict) {
    (_, Some(AocVerdict::Correct)) => "new star".to_string(),
    (_, Some(AocVerdict::AlreadySolved)) => "starred".to_string(),
    (Some(v), Some(s)) => format!("{v}, {s}"),
    (Some(v), None) => v.to_string(),
    (None, Some(s)) => s.to_string(),
    (None, None) => String::new(),
};

// year 2015 day 1 in 12.707us (3.291us parsing)
//   part one: 138 (correct) [7.125us]
//   part two: 1771 (new star) [2.291us]"#,
            description: "AlreadySolved reads like a rejection but it is the site confirming the star exists, which is why it renders as starred rather than as a complaint.",
        },
    ],
    obstacles: &[
        "Swapping the session cookie silently invalidated every cached input. 2015 day 1 answered 280 one day and 138 the next, and only the changed answers gave it away. Inputs now carry a SHA-256 of the cookie that fetched them",
        "A local cache of confirmed answers was designed in detail and then dropped. The argument for it was that AOC grades each part exactly once, so a cache looked like the only durable record. The site is stateful and reports AlreadySolved, so the fact called irreplaceable was always one request away",
    ],
    progress: "Feature complete. fetch, solve, --validate and --submit all work against both services, and both service contracts are recorded in context/references.md from live probing rather than guesswork. I've solved 90+ days across 2015 to 2025, and the 49 moved into rustmas so far all re-validate after a full style pass.",
    impact: "A finished tool with its reasoning written down, including the options that were rejected and why. The design notes are what made the C# rebuild (Sharpmas) a language exercise rather than a redesign.",
    site_url: None,
    store_url: None,
    privacy_path: None,
    changelog_path: None,
    scope: None,
    status: ProjectStatus::Done,
};

const SHARPMAS: Project = Project {
    name: "Sharpmas",
    slug: "sharpmas",
    headline: "Advent of Code tooling in C#, rebuilt from the Rust original down to the output format.",
    category: "Cross-Language Port",
    repo_url: "https://github.com/scadoshi/sharpmas",
    summary: "The same Advent of Code tooling, rebuilt in C#. The design was already settled, so every decision left was a question about the language.",
    card_bullets: &[
        "Static abstract interface members where Rust has associated functions",
        "Closed record hierarchies stand in for Rust enums",
        "AnswerResult carries a failure, since C# has no Result",
        "Same design as Rustmas, in C#",
    ],
    impact_metric: "One design across two languages",
    objective: "Learn C# by rebuilding a finished Rust tool rather than by reading about it. Rustmas (https://github.com/scadoshi/rustmas) already settled what the tool should do and recorded why, so nothing here is a design question. Every open question is a language question: what is the C# idiom for this, and where is there honestly no analogue.",
    tags: &["dotnet", "cli"],
    media: &[
        MediaItem {
            src: asset!("/assets/projects/sharpmas/01-run-a-day.mp4"),
            alt: "The C# port running one day's solution with the same output shape as Rustmas",
            caption: Some(
                "Same subcommands, same filters, same output. Different language under it",
            ),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/sharpmas/02-independent-solver.mp4"),
            alt: "Answers validated against the independent solver, both parts marked correct",
            caption: Some("The same check against the same independent solver"),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/sharpmas/03-sum-types-in-csharp.mp4"),
            alt: "An abstract record with a private constructor and sealed nested cases",
            caption: Some(
                "What C# has instead of an enum: a private constructor closing the set of cases",
            ),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
        MediaItem {
            src: asset!("/assets/projects/sharpmas/04-same-tool-two-languages.mp4"),
            alt: "Rustmas and Sharpmas side by side running the same command on the same puzzle",
            caption: Some(
                "Side by side on the same puzzle. Same answers, same verdicts, honest timings",
            ),
            kind: MediaKind::Video {
                width: 1624,
                height: 978,
            },
        },
    ],
    approach: &[
        "ISolution<TSelf> with a static abstract Parse. Rust's trait has an associated function returning Self, and C#'s static abstract interface members are the nearest thing. A static member has nothing to dispatch on, so the runner is generic for that reason alone",
        "Where Rust has an enum, C# gets an abstract record with sealed nested leaves and a private base constructor, since only a nested type can reach a private constructor. That is as near as C# gets to a sum type nothing outside can extend",
        "AnswerResult stands in for Result. A failure is held rather than thrown out of the run, so one broken part does not hide the other's answer",
    ],
    snippets: &[
        Snippet {
            title: "The Same Contract in C#",
            lang: "csharp",
            code: r"// Rust: an associated function returning Self.
//   fn new(input: impl AsRef<str>) -> anyhow::Result<Self>;
//
// C#: a static abstract interface member, reachable only through a
// type parameter, since a static member has no receiver.
public interface ISolution<TSelf>
    where TSelf : ISolution<TSelf>
{
    public static abstract TSelf Parse(string input);
    public Answer PartOne();
    public Answer PartTwo();
}

// Which is why the runner is generic rather than taking an interface.
public static async Task<Solved> Solve<T>(
    SolverClient client, bool validate, string input, Day day
) where T : ISolution<T>
{
    var solution = T.Parse(input);   // only reachable via T
    ...
}",
            description: "The closest C# gets to Rust's trait. The consequence is structural: nothing can hold an ISolution and call Parse on it, so every caller down to the registry has to know the concrete type, exactly as the Rust side does through monomorphized generics.",
        },
        Snippet {
            title: "Closing the Set of Cases",
            lang: "csharp",
            code: r#"public abstract record Answer
{
    // Private, so the set of cases is closed: only nested types
    // can reach it.
    private Answer() { }

    public sealed record Value(string Data) : Answer;   // submittable
    public sealed record Visual(string Art) : Answer;   // art, not an answer
    public sealed record None : Answer;                 // day 25 part two
    public sealed record Unwritten : Answer;            // nobody wrote it yet

    public sealed override string ToString() => this switch
    {
        Value(string data) => $"{data}",
        Visual(string art) => $"\n{art}\n",
        None => "(none)",
        Unwritten => "(unwritten)",
        // Rust's compiler proves this unreachable. C#'s does not.
        _ => throw new UnreachableException($"unhandled: {GetType().Name}"),
    };
}"#,
            description: "The private constructor closes the hierarchy so no case can be added outside this file. The last arm is the honest part: C# cannot prove the switch exhaustive, so the impossible case still gets written down.",
        },
    ],
    obstacles: &[
        "Enumerable.Range takes a count, not an end. It cost two bugs while porting the day filter, both caught by tests mirrored from Rustmas before anything ran, and one of them had already been recorded weeks earlier in the same repo's journal",
        "Porting a settled design makes it easy to transliterate Rust into C# that compiles and reads badly. The guard messages are the example that stuck: matching Rust's phrasing would have meant fighting the analyzer for a worse message than the framework already produces",
    ],
    progress: "The tool is finished and matches Rustmas feature for feature with no build warnings. The last catch-up landed on 2026-08-23: the eager Filter type, Answer.Unwritten, the day 25 gate, and all four hierarchies closed. Two days are solved so far, 2015 day 1 and 2016 day 1, with every answer confirmed by the solver and matching Rustmas. What is left is solutions and the shared helpers they will want.",
    impact: "A cross-language port carried end to end, with both sides public and comparable file by file. The design was fixed going in, so what the repo records is where the two languages actually diverge, and where C# has no good answer at all.",
    site_url: None,
    store_url: None,
    privacy_path: None,
    changelog_path: None,
    scope: None,
    status: ProjectStatus::Done,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The display size in an mp4's video track header: the first `tkhd` box
    /// with a nonzero width, its width and height as 16.16 fixed point.
    fn mp4_size(bytes: &[u8]) -> Option<(u32, u32)> {
        let read = |i: usize| -> Option<u32> {
            let word: [u8; 4] = bytes.get(i..i.checked_add(4)?)?.try_into().ok()?;
            Some(u32::from_be_bytes(word) >> 16)
        };
        let mut from = 0;
        while let Some(at) = bytes.get(from..)?.windows(4).position(|w| w == b"tkhd") {
            let body = from.checked_add(at)?.checked_add(4)?;
            // Version 1 widens the three times and the duration to 8 bytes.
            let skip = if *bytes.get(body)? == 1 { 88 } else { 76 };
            let size_at = body.checked_add(skip)?;
            let (width, height) = (read(size_at)?, read(size_at.checked_add(4)?)?);
            if width > 0 {
                return Some((width, height));
            }
            from = body;
        }
        None
    }

    /// A video's reserved box is its file's own frame size, so swapping one
    /// file for another without updating its size fails here.
    #[test]
    fn every_video_reserves_its_files_size() {
        let mut checked = 0;
        for project in Section::ALL.iter().flat_map(|s| s.projects()) {
            for item in project.media {
                let MediaKind::Video { width, height } = item.kind else {
                    continue;
                };
                let path = item.src.bundled().absolute_source_path().to_owned();
                let bytes = std::fs::read(&path).unwrap();
                assert_eq!(mp4_size(&bytes), Some((width, height)), "{path}");
                checked += 1_u32;
            }
        }
        assert_eq!(checked, 38, "every video on the site");
    }

    /// public/sitemap.xml is hand-maintained, so it drifts. It already has:
    /// cairn landed in 3c17f1c and never made it into the file. Compare it
    /// against the routes SSG actually renders.
    ///
    /// `/404` is the one route SSG renders that belongs nowhere near here: it
    /// is prerendered for deploy.yml to ship as 404.html, and it carries
    /// noindex. `static_routes()` in main.rs appends it, this does not.
    /// A section's blurb and a project's headline are their pages' meta
    /// descriptions, which a search result cuts off past 160 characters.
    #[test]
    fn every_meta_description_fits_a_search_result() {
        let descriptions = Section::ALL
            .map(Section::blurb)
            .into_iter()
            .chain(all_projects().map(|p| p.headline));
        for description in descriptions {
            let length = description.chars().count();
            assert!(length < 160, "{length} characters: {description}");
        }
    }

    #[test]
    fn sitemap_lists_every_prerendered_route() {
        let sitemap = include_str!("../public/sitemap.xml");
        let mut listed: Vec<&str> = sitemap
            .split("<loc>https://scottyfermo.com")
            .skip(1)
            .filter_map(|s| s.split_once("</loc>").map(|(path, _)| path))
            .collect();
        let mut expected = live_pages();
        listed.sort_unstable();
        expected.sort_unstable();
        assert_eq!(listed, expected);
    }

    /// Every page the site serves, by path. The old side-quest index is a
    /// static route that only ever redirects, so it is not one.
    fn live_pages() -> Vec<String> {
        crate::Route::static_routes()
            .iter()
            .map(ToString::to_string)
            .filter(|path| moved_to(path).is_none())
            .chain(Section::ALL.map(|s| format!("/projects/{s}/")))
            .chain(all_projects().map(|p| format!("/projects/{}/", p.slug)))
            .collect()
    }

    /// Sections and projects share `/projects/<segment>`; the section route
    /// comes first and only parses the four names.
    #[test]
    fn section_and_project_addresses_reach_their_own_pages() {
        for section in Section::ALL {
            let route = format!("/projects/{section}").parse::<crate::Route>();
            assert!(
                matches!(route, Ok(crate::Route::SectionPage { section: s }) if s == section),
                "/projects/{section} is not its section page"
            );
        }
        for project in all_projects() {
            let route = format!("/projects/{}", project.slug).parse::<crate::Route>();
            assert!(
                matches!(route, Ok(crate::Route::ProjectDetail { ref slug }) if slug == project.slug),
                "/projects/{} is not its project page",
                project.slug
            );
        }
    }

    /// zwipe.net serves every page at its address with a trailing slash, so a link without one
    /// costs a redirect.
    #[test]
    fn zwipe_site_page_links_end_in_a_slash() {
        let source = include_str!("data.rs");
        let site = ["https://zwipe.net", "/"].concat();
        let mut checked = 0;
        for (at, _) in source.match_indices(&site) {
            let rest = source.get(at..).unwrap_or_default();
            let end = rest.find([')', '"', ' ', '`']).unwrap_or(rest.len());
            let link = rest.get(..end).unwrap_or_default();
            if link.len() > site.len() {
                assert!(link.ends_with('/'), "{link}");
                checked += 1;
            }
        }
        assert!(checked > 0, "no zwipe.net page links found");
    }

    /// A project named like a section would be unreachable behind it.
    #[test]
    fn no_project_slug_is_a_section_name() {
        for project in all_projects() {
            assert!(
                project.slug.parse::<Section>().is_err(),
                "{} is also a section",
                project.slug
            );
        }
    }

    /// A project on two sections would get two nav entries and two cards on
    /// the index; one on none would have a page nothing links to.
    #[test]
    fn every_project_is_on_exactly_one_section() {
        let mut slugs: Vec<&str> = all_projects().map(|p| p.slug).collect();
        let total = slugs.len();
        slugs.sort_unstable();
        slugs.dedup();
        assert_eq!(slugs.len(), total, "a project is on two sections");
        assert!(Section::ALL.iter().all(|s| !s.projects().is_empty()));
    }

    #[test]
    fn every_featured_project_is_on_a_section() {
        for project in featured_left().iter().chain(featured_right()) {
            assert!(
                all_projects().any(|p| p.slug == project.slug),
                "{} is featured but on no section",
                project.slug
            );
        }
    }

    #[test]
    fn every_moved_address_leads_to_a_live_page() {
        let live = live_pages();
        for moved in MOVED {
            assert!(
                live.iter().any(|page| page == moved.to),
                "{} leads to {}, which is not a page",
                moved.from,
                moved.to
            );
        }
    }

    /// A live page at a moved address would be served in place of the redirect.
    #[test]
    fn no_moved_address_is_also_a_live_page() {
        let live = live_pages();
        for moved in MOVED {
            assert!(
                !live.iter().any(|page| page == moved.from),
                "{} is both moved and live",
                moved.from
            );
        }
    }

    /// A moved address that fell through to the catch-all would render the 404
    /// page rather than the redirect.
    #[test]
    fn every_moved_address_parses_as_a_route() {
        for moved in MOVED {
            for path in [moved.from, moved.to] {
                let route = path.parse::<crate::Route>();
                assert!(
                    matches!(route, Ok(ref r) if !matches!(r, crate::Route::NotFound { .. })),
                    "{path} does not reach a page"
                );
            }
        }
    }
}
