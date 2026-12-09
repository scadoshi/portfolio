#[derive(Debug)]
pub(crate) struct Project {
    pub name: &'static str,
    pub slug: &'static str,
    pub headline: &'static str,
    pub repo_url: &'static str,
    pub summary: &'static str,
    pub media: &'static [MediaItem],
    /// A few plain sentences under the intro.
    pub facts: &'static [&'static str],
    pub snippets: &'static [Snippet],
    /// The project's own site or best single page, when it has one.
    pub site: Option<Link>,
    /// Play Store listing, when the app is out there.
    pub play_url: Option<&'static str>,
    /// App Store listing, when the app is out (rendered as an action pill
    /// after the repo).
    pub store_url: Option<&'static str>,
    /// An on-site privacy policy page, when a store listing needs one
    /// (rendered as an action pill next to the repo).
    pub privacy_path: Option<&'static str>,
    /// An on-site release history, for an app with nothing to serve one to
    /// (rendered as an action pill after the privacy policy).
    pub changelog_path: Option<&'static str>,
}

use dioxus::prelude::*;

#[derive(Clone, PartialEq, Debug)]
pub(crate) struct MediaItem {
    pub src: Asset,
    pub alt: &'static str,
    pub caption: Option<&'static str>,
    /// A video's frame size in pixels, which reserves its box before the
    /// first frame arrives.
    pub width: u32,
    /// See `width`.
    pub height: u32,
}

#[derive(Debug)]
pub(crate) struct Snippet {
    pub title: &'static str,
    /// The tree-sitter grammar build.rs highlights the code with, "rust" or
    /// "csharp" (see `language` in build/highlight.rs). Any other value fails
    /// the build.
    pub lang: &'static str,
    pub code: &'static str,
    pub description: &'static str,
    /// Where the lines came from in the repository, when they are real ones.
    pub source: Option<Link>,
}

/// A link with the words it shows: a snippet's permalink, a project's site.
#[derive(Debug)]
pub(crate) struct Link {
    pub label: &'static str,
    pub url: &'static str,
}

const CAIRN: Project = Project {
    name: "Cairn",
    slug: "cairn",
    headline: "Lifetime rep counter for iOS. Local SQLite, no server, no account. Nine months of my own training data.",
    repo_url: "https://github.com/scadoshi/cairn",
    summary: "A counter for things you do every day, with goals and pace. It lives on the phone: local SQLite, no server, no account.",
    media: &[
        MediaItem {
            src: asset!("/assets/projects/cairn/1_home.mp4"),
            alt: "Tapping +5 and +10 on the pull-ups counter until its goal tag reads goal met",
            caption: Some("Tap to count, in fives or tens"),
            width: 540,
            height: 1110,
        },
        MediaItem {
            src: asset!("/assets/projects/cairn/2_create.mp4"),
            alt: "Creating a burpees counter and setting its goal to 50 a day",
            caption: Some("Make a counter with a daily goal"),
            width: 540,
            height: 1110,
        },
        MediaItem {
            src: asset!("/assets/projects/cairn/3_details.mp4"),
            alt: "One counter's page: a year heatmap, totals and projection, goal pace, a 60-day trend and bests",
            caption: Some("A year of one counter, from the heatmap down to its bests"),
            width: 540,
            height: 1110,
        },
    ],
    facts: &[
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
            source: None,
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
            source: None,
        },
    ],
    site: None,
    store_url: Some(crate::pages::changelog::CAIRN_APP_STORE_URL),
    play_url: None,
    privacy_path: Some(crate::pages::privacy::CAIRN_PRIVACY_PATH),
    changelog_path: Some(crate::pages::changelog::CAIRN_CHANGELOG_PATH),
};

/// The shelves the work sits on. Each is a block on `/projects`, and every
/// project is on exactly one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Section {
    Products,
    Systems,
    Tooling,
    Experiments,
}

impl Section {
    /// Index order.
    pub(crate) const ALL: [Self; 4] = [
        Self::Products,
        Self::Systems,
        Self::Tooling,
        Self::Experiments,
    ];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Products => "Products",
            Self::Systems => "Systems",
            Self::Tooling => "Tooling",
            Self::Experiments => "Experiments",
        }
    }

    /// The section's projects, in the order they are shown.
    pub(crate) fn projects(self) -> &'static [Project] {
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

/// Every project on the site, section by section.
pub(crate) fn all_projects() -> impl Iterator<Item = &'static Project> {
    Section::ALL.into_iter().flat_map(Section::projects)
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
    // Section pages folded into the one Projects page.
    moved("/projects/products/", "/projects/"),
    moved("/projects/systems/", "/projects/"),
    moved("/projects/tooling/", "/projects/"),
    moved("/projects/experiments/", "/projects/"),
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
    headline: "A Magic: The Gathering deck builder. Swipe right to add a card, left to skip it. I built it alone, in Rust, from the server to the app.",
    repo_url: "https://github.com/scadoshi/zwipe",
    summary: "Magic: The Gathering deck builder, live on the App Store and Google Play. One Rust codebase, server to app.",
    media: &[],
    site: Some(Link {
        label: "zwipe.net",
        url: "https://zwipe.net",
    }),
    store_url: Some("https://apps.apple.com/us/app/zwipe-tcg/id6761341603"),
    play_url: Some("https://play.google.com/store/apps/details?id=com.scadoshi.zwipe"),
    privacy_path: None,
    changelog_path: None,
    facts: &[
        "One Rust codebase builds the server, the iOS and Android apps, and the website.",
        "Search runs over 120,000+ card printings in Postgres.",
        "The swipe gesture is 11 files of my own code, no gesture library.",
    ],
    snippets: &[
        Snippet {
            title: "Swipe detection",
            lang: "rust",
            code: r"// A flick (speed path) only counts after this much travel; low values
// let a millimeter twitch commit a swipe the user meant to abort.
const DISTANCE_THRESHOLD_FOR_SPEED_TO_BE_VALID: f64 = 32.0;

let (Some(distance_from_start), Some(speed)) =
    (self.distance_from_start_point(), self.speed())
else {
    return;
};

if distance_from_start > config.distance_threshold
    || (distance_from_start > DISTANCE_THRESHOLD_FOR_SPEED_TO_BE_VALID
        && (speed > config.speed_threshold || self.is_down_flick()))
{
    // ... Left or Right on the X axis, Up or Down on the Y axis,
    // from the sign of the delta, if config allows that direction
}",
            description: "A swipe counts if you drag far enough, or flick fast after a short drag. The 32px floor stops a twitch from committing a card.",
            source: Some(Link {
                label: "state.rs, lines 196 to 217",
                url: "https://github.com/scadoshi/zwipe/blob/19b47ef6f8922461068884c4178e2d179709ef5d/zwiper/src/lib/inbound/components/interactions/swipe/state.rs#L196-L217",
            }),
        },
        Snippet {
            title: "Synergy ordering",
            lang: "rust",
            code: r"pub fn into_scores(self) -> HashMap<String, f64> {
    const SCORELESS_FLOOR: f64 = -10.0;
    let mut scores: HashMap<String, f64> = HashMap::new();
    for card in self.lists.into_iter().flat_map(|l| l.cards) {
        let score = card.synergy.unwrap_or(SCORELESS_FLOOR);
        scores
            .entry(card.name.to_lowercase())
            .and_modify(|s| *s = s.max(score))
            .or_insert(score);
    }
    scores
}",
            description: "Synergy scores arrive in several lists. I keep each card's best score, and a card with no score gets a floor that still ranks it above cards with no signal at all.",
            source: Some(Link {
                label: "synergy.rs, lines 78 to 89",
                url: "https://github.com/scadoshi/zwipe/blob/19b47ef6f8922461068884c4178e2d179709ef5d/zwipe-core/src/domain/card/models/synergy.rs#L78-L89",
            }),
        },
    ],
};

const ORANGUI: Project = Project {
    name: "Orangui",
    slug: "orangui",
    headline: "The Rust UI kit under Zwipe, Cairn and this site, with 50 color themes.",
    repo_url: "https://github.com/scadoshi/orangui",
    summary: "The UI kit my apps and this site share.",
    media: &[],
    facts: &[],
    snippets: &[],
    site: None,
    store_url: None,
    play_url: None,
    privacy_path: None,
    changelog_path: None,
};

const HALO_ACTION_IMPORTER: Project = Project {
    name: "Halo Action Importer",
    slug: "halo-action-importer",
    headline: "Production bulk import tool. Millions of records, resilient retry, incremental caching.",
    repo_url: "https://github.com/scadoshi/halo_action_importer",
    summary: "Bulk-imports actions into Halo from CSV and Excel. Cut client migrations from weeks to days.",
    media: &[
        MediaItem {
            src: asset!("/assets/projects/halo-action-importer/full_run.mp4"),
            alt: "Full import run with batching and only-parse validation",
            caption: Some(
                "Full run: batching across multiple sizes and only-parse mode validating inbound data",
            ),
            width: 1844,
            height: 1134,
        },
        MediaItem {
            src: asset!("/assets/projects/halo-action-importer/showing_imported_actions.mp4"),
            alt: "Imported actions resulting from the run",
            caption: Some("Resulting actions imported into Halo"),
            width: 1624,
            height: 1062,
        },
        MediaItem {
            src: asset!("/assets/projects/halo-action-importer/logging_and_cache.mp4"),
            alt: "Per-run log directory and cache files",
            caption: Some("Per-run log directory and the two-tier cache"),
            width: 1624,
            height: 1062,
        },
    ],
    facts: &[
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
            source: None,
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
            source: None,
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
            source: None,
        },
    ],
    site: None,
    store_url: None,
    play_url: None,
    privacy_path: None,
    changelog_path: None,
};

const HALO_CUSTOM_FIELD_BUILDER: Project = Project {
    name: "Halo Custom Field Builder",
    slug: "halo-custom-field-builder",
    headline: "Shipped CLI tool. Bulk-creating custom fields across Halo Software products with cross-platform binaries.",
    repo_url: "https://github.com/scadoshi/halo_custom_field_builder",
    summary: "Bulk-creates custom fields from CSV. Cut configuration from hours to minutes.",
    media: &[
        MediaItem {
            src: asset!("/assets/projects/halo-custom-field-builder/full_process.mp4"),
            alt: "Full process: debug mode, regular mode, CSV used, and logs rendered",
            caption: Some("Full process: debug mode, regular mode, CSV used, and logs rendered"),
            width: 1624,
            height: 1062,
        },
        MediaItem {
            src: asset!("/assets/projects/halo-custom-field-builder/build_field_by_hand.mp4"),
            alt: "Manually creating a custom field",
            caption: Some("Manually creating a custom field"),
            width: 1624,
            height: 1062,
        },
    ],
    facts: &[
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
            source: None,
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
            source: None,
        },
    ],
    site: None,
    store_url: None,
    play_url: None,
    privacy_path: None,
    changelog_path: None,
};

const MARVIN: Project = Project {
    name: "Marvin",
    slug: "marvin",
    headline: "CLI chatbot on Rig framework. Streaming, tool use, web search, context management.",
    repo_url: "https://github.com/scadoshi/marvin",
    summary: "A Claude chatbot in Rust on Rig. I found a bug in Rig and reported it with a fix.",
    media: &[
        MediaItem {
            src: asset!("/assets/projects/marvin/help_cmd_std_chat.mp4"),
            alt: "Help command and a standard chat exchange",
            caption: Some("/help and a standard chat exchange"),
            width: 1580,
            height: 1018,
        },
        MediaItem {
            src: asset!("/assets/projects/marvin/commands.mp4"),
            alt: "Slash command tour",
            caption: Some("Slash command tour"),
            width: 1624,
            height: 1062,
        },
        MediaItem {
            src: asset!("/assets/projects/marvin/import_chat_math_tool_call.mp4"),
            alt: "Importing a chat and a math tool call",
            caption: Some("Importing a chat and a math tool call"),
            width: 1624,
            height: 1062,
        },
        MediaItem {
            src: asset!("/assets/projects/marvin/tavily_web_tool_calls.mp4"),
            alt: "Tavily web search tool calls",
            caption: Some("Tavily web search tool calls"),
            width: 1624,
            height: 1062,
        },
        MediaItem {
            src: asset!("/assets/projects/marvin/model_switch_mid_chat.mp4"),
            alt: "Switching Anthropic models mid-chat",
            caption: Some("Switching Anthropic models mid-chat"),
            width: 1624,
            height: 1062,
        },
    ],
    facts: &[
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
            source: None,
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
            source: None,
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
            source: None,
        },
    ],
    site: None,
    store_url: None,
    play_url: None,
    privacy_path: None,
    changelog_path: None,
};

const CHICKADEE: Project = Project {
    name: "Chickadee",
    slug: "chickadee",
    headline: "A learning LSM-tree key-value store, built from the Bitcask paper up. WAL, SSTables, bloom filters, compaction, and a TCP server on top.",
    repo_url: "https://github.com/scadoshi/chickadee",
    summary: "A key-value store grown from the Bitcask paper into a small LSM tree, in six phases.",
    media: &[
        MediaItem {
            src: asset!("/assets/projects/chickadee/01-cli-basics.mp4"),
            alt: "CLI REPL: set, get, and a delete that writes a tombstone",
            caption: Some("Set, get, and a delete that writes a tombstone rather than erasing"),
            width: 1624,
            height: 978,
        },
        MediaItem {
            src: asset!("/assets/projects/chickadee/02-wal-on-disk.mp4"),
            alt: "Hex dump of the write-ahead log showing headers, magic bytes, keys and values",
            caption: Some(
                "The WAL in hex: a 10-byte header per entry, and CD marking every boundary",
            ),
            width: 1624,
            height: 978,
        },
        MediaItem {
            src: asset!("/assets/projects/chickadee/03-durability.mp4"),
            alt: "Process killed and restarted, with keys rebuilt by replaying the log",
            caption: Some("Kill the process and the memtable dies with it. The log rebuilds it"),
            width: 1624,
            height: 978,
        },
        MediaItem {
            src: asset!("/assets/projects/chickadee/04-corruption-recovery.mp4"),
            alt: "One byte flipped in the log; the bad entry is dropped and later entries survive",
            caption: Some("One flipped byte: the bad entry is dropped, everything after it lives"),
            width: 1624,
            height: 978,
        },
        MediaItem {
            src: asset!("/assets/projects/chickadee/05-concurrent-clients.mp4"),
            alt: "Two TCP clients reading and writing the same store on separate threads",
            caption: Some("Two connections, two threads, one store"),
            width: 1624,
            height: 978,
        },
    ],
    facts: &[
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
            source: None,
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
            source: None,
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
            source: None,
        },
    ],
    site: None,
    store_url: None,
    play_url: None,
    privacy_path: None,
    changelog_path: None,
};

const HERON: Project = Project {
    name: "Heron",
    slug: "heron",
    headline: "The server behind the numbers on this site. It reads GitHub, counts lines and tests itself, and keeps the answers in Steller.",
    repo_url: "https://github.com/scadoshi/heron",
    summary: "The service behind this site's numbers, running on Steller. It found a bug in Steller on its first day.",
    media: &[],
    site: Some(Link {
        label: "api.scadoshi.dev/stats",
        url: "https://api.scadoshi.dev/stats",
    }),
    store_url: None,
    play_url: None,
    privacy_path: None,
    changelog_path: None,
    facts: &[
        "Nothing is measured on a request. A timer re-counts a repository only when GitHub says it was pushed to.",
        "If Steller is down it serves from memory, and a dead cache is left alone for 30 seconds so one hung connection can't stall every request.",
        "It found a bug in Steller on its first day, 2026-09-29.",
    ],
    snippets: &[
        Snippet {
            title: "When to measure",
            lang: "rust",
            code: r"async fn sweep(&self) -> Sweep {
    let _one_at_a_time = self.sweeping.lock().await;
    let mut sweep = Sweep::default();
    for repo in self.repos.iter() {
        let key = CacheKey::for_counts(repo);
        let cached = snapshot::read(&self.cache, &key).await;
        let pushed_at = self.pushed_at(repo).await;
        if !needs_measuring(cached.as_ref(), pushed_at) {
            sweep.skipped.push(repo.clone());
            continue;
        }
        // ... measure it, and keep the old value if measuring fails",
            description: "A timer runs this sweep. It re-counts a repository only when nothing is cached for it or GitHub says it was pushed to after the last count. The rule is one small function, needs_measuring.",
            source: Some(Link {
                label: "services.rs, lines 109 to 119 (the rule is lines 42 to 49)",
                url: "https://github.com/scadoshi/heron/blob/762ce4fe8b50d835217158e2ce7e229f82ce835d/src/lib/domain/counts/services.rs#L109-L119",
            }),
        },
        Snippet {
            title: "The cache fallback",
            lang: "rust",
            code: r"async fn get(&self, key: &CacheKey) -> Result<Option<Vec<u8>>, CacheError> {
    if self.primary_resting() {
        return self.secondary.get(key).await;
    }
    // ... keys newer in the secondary are read from it first
    match self.primary.get(key).await {
        Ok(Some(value)) => {
            self.primary_answered();
            self.copy_to_secondary(key, &value).await;
            return Ok(Some(value));
        }
        Ok(None) => self.primary_answered(),
        Err(error) => self.primary_failed(&error),
    }
    self.secondary.get(key).await
}",
            description: "A read asks Steller first. If it is down or has nothing, it falls back to memory, and a failed Steller is skipped for 30 seconds.",
            source: Some(Link {
                label: "layered.rs, lines 174 to 200",
                url: "https://github.com/scadoshi/heron/blob/762ce4fe8b50d835217158e2ce7e229f82ce835d/src/lib/outbound/cache/layered.rs#L174-L200",
            }),
        },
    ],
};

const STELLER: Project = Project {
    name: "Steller",
    slug: "steller",
    headline: "A key-value store in Rust that speaks Redis's wire protocol, so a real redis-cli connects to it. I benchmarked it against Redis 8.",
    repo_url: "https://github.com/scadoshi/steller",
    summary: "A key-value store in Rust that speaks Redis's protocol. redis-cli connects to it, and I benchmarked it against Redis 8.",
    media: &[],
    site: Some(Link {
        label: "Benchmarks",
        url: "https://github.com/scadoshi/steller/blob/e3798455f51f9316f456ba8e5e2c41ba39898798/BENCHMARKS.md",
    }),
    store_url: None,
    play_url: None,
    privacy_path: None,
    changelog_path: None,
    facts: &[
        "The protocol parser is mine: no protocol library, no async runtime.",
        "It survives a restart by replaying a log of the commands clients sent.",
        "Ahead of Redis 8 up to about 32 clients and behind past that, because one mutex guards the map.",
    ],
    snippets: &[
        Snippet {
            title: "Parsing a frame",
            lang: "rust",
            code: r"pub fn parse_one(bytes: &[u8]) -> Result<(Frame, &[u8]), FrameError> {
    let Some((header, bytes)) = bytes.split_crlf() else {
        return Err(FrameError::Incomplete);
    };
    let Some((sigil, len_bytes)) = header.split_first() else {
        return Err(FrameError::Malformed);
    };
    if len_bytes.is_empty() {
        return Err(FrameError::Malformed);
    }
    let len = std::str::from_utf8(len_bytes)
        .map_err(ParseLengthError::from)?
        .parse::<usize>()
        .map_err(ParseLengthError::from)?;
    match sigil {
        b'*' => Frame::parse_array(bytes, len),
        b'$' => Frame::parse_bulk_string(bytes, len),
        _ => Err(FrameError::UnknownSigil),
    }",
            description: "A frame is a header line and a length. If the bytes haven't all arrived, the parser says Incomplete instead of guessing, and hands back what's left over without copying it.",
            source: Some(Link {
                label: "frame.rs, lines 80 to 98",
                url: "https://github.com/scadoshi/steller/blob/e3798455f51f9316f456ba8e5e2c41ba39898798/src/lib/resp/frame.rs#L80-L98",
            }),
        },
        Snippet {
            title: "Reading the socket",
            lang: "rust",
            code: r"pub fn read_frame(&mut self) -> Result<Option<Frame>, ReadHalfError> {
    loop {
        match self.reader.parse_frame() {
            Ok(frame) => return Ok(Some(frame)),
            Err(FrameError::Incomplete) => {
                if self.reader.read()? == 0 {
                    return Ok(None);
                }
            }
            Err(e) => {
            // ... reply -ERR to the client and keep going
            }
        }
    }
}",
            description: "The session reads from the socket only when the parser says Incomplete. A frame it can't parse gets an error reply, and the connection stays open.",
            source: Some(Link {
                label: "session.rs, lines 182 to 197",
                url: "https://github.com/scadoshi/steller/blob/e3798455f51f9316f456ba8e5e2c41ba39898798/src/lib/inbound/session.rs#L182-L197",
            }),
        },
    ],
};

const UPSEE: Project = Project {
    name: "Upsee",
    slug: "upsee",
    headline: "Counts pull-ups from a webcam in real time, with the pose-estimation model running on the machine, not in the cloud.",
    repo_url: "https://github.com/scadoshi/upsee",
    summary: "Counts pull-ups from a webcam with pose estimation, on-device, in Rust.",
    media: &[MediaItem {
        src: asset!("/assets/projects/upsee/upsee-demo.mp4"),
        alt: "Upsee counting pullups in real time from webcam input",
        caption: Some("Real-time pose estimation and rep counting via on-device MoveNet inference"),
        width: 800,
        height: 450,
    }],
    facts: &[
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
            source: None,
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
            source: None,
        },
    ],
    site: None,
    store_url: None,
    play_url: None,
    privacy_path: None,
    changelog_path: None,
};

const GOTCHA: Project = Project {
    name: "Gotcha",
    slug: "gotcha",
    headline: "A desk lock for macOS and Linux: it takes over the keyboard and mouse and photographs anyone who touches them.",
    repo_url: "https://github.com/scadoshi/gotcha",
    summary: "Locks the keyboard and mouse and photographs whoever touches them.",
    media: &[MediaItem {
        src: asset!("/assets/projects/gotcha/demo.mp4"),
        alt: "Keyboard and mouse input triggering intruder captures",
        caption: Some("Keyboard and mouse input triggering intruder captures"),
        width: 1132,
        height: 736,
    }],
    facts: &[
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
            source: None,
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
            source: None,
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
            source: None,
        },
    ],
    site: None,
    store_url: None,
    play_url: None,
    privacy_path: None,
    changelog_path: None,
};

const RUSTMAS: Project = Project {
    name: "Rustmas",
    slug: "rustmas",
    headline: "Advent of Code tooling in Rust. Fetches inputs, runs solutions, checks them against an independent solver, submits for stars.",
    repo_url: "https://github.com/scadoshi/rustmas",
    summary: "Advent of Code tooling in Rust: downloads inputs, runs solutions, checks and submits answers.",
    media: &[
        MediaItem {
            src: asset!("/assets/projects/rustmas/01-run-a-day.mp4"),
            alt: "Running one day's solution, showing both answers and their timings",
            caption: Some("One day, both parts, and what each one cost. Offline, from cache"),
            width: 1624,
            height: 978,
        },
        MediaItem {
            src: asset!("/assets/projects/rustmas/02-independent-solver.mp4"),
            alt: "The same day validated against an independent solver, both parts marked correct",
            caption: Some(
                "Someone else's implementation, used as a regression check. No account needed",
            ),
            width: 1624,
            height: 978,
        },
        MediaItem {
            src: asset!("/assets/projects/rustmas/03-every-year-at-once.mp4"),
            alt: "Every written solution across eleven years running in under half a second",
            caption: Some(
                "Drop the filters and it runs everything, skipping unwritten days before they download",
            ),
            width: 1624,
            height: 978,
        },
        MediaItem {
            src: asset!("/assets/projects/rustmas/04-the-cache.mp4"),
            alt: "The cache on disk: puzzle text, input, and a SHA-256 of the cookie that fetched it",
            caption: Some(
                "The cache keeps the whole puzzle, plus a hash of the cookie that fetched the input",
            ),
            width: 1624,
            height: 978,
        },
    ],
    facts: &[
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
            source: None,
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
            source: None,
        },
    ],
    site: None,
    store_url: None,
    play_url: None,
    privacy_path: None,
    changelog_path: None,
};

const SHARPMAS: Project = Project {
    name: "Sharpmas",
    slug: "sharpmas",
    headline: "Advent of Code tooling in C#, rebuilt from the Rust original down to the output format.",
    repo_url: "https://github.com/scadoshi/sharpmas",
    summary: "The same tooling rebuilt in C#.",
    media: &[
        MediaItem {
            src: asset!("/assets/projects/sharpmas/01-run-a-day.mp4"),
            alt: "The C# port running one day's solution with the same output shape as Rustmas",
            caption: Some(
                "Same subcommands, same filters, same output. Different language under it",
            ),
            width: 1624,
            height: 978,
        },
        MediaItem {
            src: asset!("/assets/projects/sharpmas/02-independent-solver.mp4"),
            alt: "Answers validated against the independent solver, both parts marked correct",
            caption: Some("The same check against the same independent solver"),
            width: 1624,
            height: 978,
        },
        MediaItem {
            src: asset!("/assets/projects/sharpmas/03-sum-types-in-csharp.mp4"),
            alt: "An abstract record with a private constructor and sealed nested cases",
            caption: Some(
                "What C# has instead of an enum: a private constructor closing the set of cases",
            ),
            width: 1624,
            height: 978,
        },
        MediaItem {
            src: asset!("/assets/projects/sharpmas/04-same-tool-two-languages.mp4"),
            alt: "Rustmas and Sharpmas side by side running the same command on the same puzzle",
            caption: Some(
                "Side by side on the same puzzle. Same answers, same verdicts, honest timings",
            ),
            width: 1624,
            height: 978,
        },
    ],
    facts: &[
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
            source: None,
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
            source: None,
        },
    ],
    site: None,
    store_url: None,
    play_url: None,
    privacy_path: None,
    changelog_path: None,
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
                let (width, height) = (item.width, item.height);
                let path = item.src.bundled().absolute_source_path().to_owned();
                let bytes = std::fs::read(&path).unwrap();
                assert_eq!(mp4_size(&bytes), Some((width, height)), "{path}");
                checked += 1_u32;
            }
        }
        assert_eq!(checked, 28, "every video on the site");
    }

    /// public/sitemap.xml is hand-maintained, so it drifts. It already has:
    /// cairn landed in 3c17f1c and never made it into the file. Compare it
    /// against the routes SSG actually renders.
    ///
    /// `/404` is the one route SSG renders that belongs nowhere near here: it
    /// is prerendered for deploy.yml to ship as 404.html, and it carries
    /// noindex. `static_routes()` in main.rs appends it, this does not.
    /// A project's headline is its page's meta description, which a search
    /// result cuts off past 160 characters.
    #[test]
    fn every_meta_description_fits_a_search_result() {
        for description in all_projects().map(|p| p.headline) {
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
            .chain(all_projects().map(|p| format!("/projects/{}/", p.slug)))
            .collect()
    }

    #[test]
    fn the_old_section_pages_lead_to_projects() {
        for section in Section::ALL {
            let old = format!("/projects/{}/", section.name().to_lowercase());
            assert_eq!(moved_to(&old), Some("/projects/"), "{old}");
        }
    }

    #[test]
    fn project_addresses_reach_their_own_pages() {
        for project in all_projects() {
            let route = format!("/projects/{}", project.slug).parse::<crate::Route>();
            assert!(
                matches!(route, Ok(crate::Route::ProjectDetail { ref slug }) if slug == project.slug),
                "/projects/{} is not its project page",
                project.slug
            );
        }
    }

    /// A project on two sections would be listed twice on the index; one on
    /// none would have a page nothing links to.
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
