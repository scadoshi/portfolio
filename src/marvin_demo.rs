//! The scenes of the Marvin page's demo: a question Claude needs a tool for, a slash command and a
//! compaction, beside the lines of Marvin that run them. The chat, its summary and its token counts
//! are made up. What the lines come to, the product, the history and the word count are worked out
//! here the way Marvin does it. Everything on show is a function of time.

use std::sync::LazyLock;

use crate::components::demo_motion::Stretch;
use crate::components::demo_player::{Cue, EASE, Heading, Script};
use crate::demo::Excerpt;

/// The loop that reads a line and acts on it.
static RUN: Excerpt = Excerpt {
    file: "runner.rs",
    lang: "rust",
    code: "loop {
    ui::horizontal_line();
    if chat.input().is_none() {
        chat.read_input(&mut std::io::stdin().lock());
    }
    match chat.input() {
        // ...
        ChatInput::ShowTokenUsage => chat.show_token_usage(),
        // ...
        ChatInput::CompactContext => chat.compact_context().await?,
        // ...
        ChatInput::SendMessage(message) => {
            // ...
            chat.stream(Message::user(message)).await;
        }
    }
}",
};

/// A message on its way to Claude and the reply on its way back.
static STREAM: Excerpt = Excerpt {
    file: "chat/mod.rs",
    lang: "rust",
    code: r#"pub(crate) async fn stream(&mut self, message: impl Into<Message>) {
    // ...
    self.add_to_chat_history(message.clone());
    let mut stream = self.agent.stream_chat(message, history).await;
    while let Some(result) = stream.next().await {
        match result {
            Ok(MultiTurnStreamItem::FinalResponse(final_response)) => {
                self.history
                    .push(Message::assistant(final_response.response()));
            }
            // ...
                print!("{}", text.text());
            }
            // ...
        }
    }
}"#,
};

/// The tool Claude asks for.
static MULTIPLY: Excerpt = Excerpt {
    file: "agent_tools/math/multiply.rs",
    lang: "rust",
    code: r#"pub(crate) struct MultiplyArgs {
    // ...
    pub lhs: i64,
    // ...
    pub rhs: i64,
}
// ...
    const NAME: &'static str = "multiply";
// ...
    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        args.lhs
            .checked_mul(args.rhs)
            .ok_or_else(|| ToolFailure(String::from("overflow")).into_tool_error())
    }"#,
};

/// What a line comes to.
static PARSE: Excerpt = Excerpt {
    file: "chat/input.rs",
    lang: "rust",
    code: r#"fn from(value: T) -> Self {
    let message = value.as_ref().trim();
    let value = message.to_lowercase();
    // ...
    } else if value == "/tokens" {
        Self::ShowTokenUsage
    // ...
    } else if value == "/compact" {
        Self::CompactContext
    } else if value.is_empty() {
        Self::None
    } else {
        Self::SendMessage(message.to_owned())
    }
}"#,
};

/// What `/tokens` runs.
static TOKENS: Excerpt = Excerpt {
    file: "user_commands/show_token_usage.rs",
    lang: "rust",
    code: r#"pub(crate) fn show_token_usage(&mut self) {
    self.clear_input();
    ui::horizontal_line();
    println!(
        "Total Input Tokens Used: {}",
        formatted(self.total_input_tokens_used())
    );
    println!(
        "Total Output Tokens Used: {}",
        formatted(self.total_output_tokens_used())
    );
}"#,
};

/// What `/compact` runs.
static COMPACT: Excerpt = Excerpt {
    file: "user_commands/compact_context.rs",
    lang: "rust",
    code: r#"pub(crate) async fn compact_context(&mut self) -> anyhow::Result<()> {
    ui::horizontal_line();
    self.clear_input();
    // ...
    let response = self.send(Message::user(prompt)).await?;
    self.clear_chat_history();
    self.add_to_chat_history(Message::assistant(response.clone()));
    println!(
        "Compaction completed in {} words",
        response.split_whitespace().count()
    );
    Ok(())
}"#,
};

/// The most lines any of these has.
pub(crate) const LINES: usize = 17;

/// What Marvin makes of a line, its own `ChatInput`.
#[derive(Clone, Debug, PartialEq, Eq)]
enum ChatInput {
    ExitProcess,
    ShowChatHistory,
    SaveChatHistory,
    ImportChatHistory(u16),
    ShowTokenUsage,
    ClearContext,
    SwitchModel,
    ShowHelpMessage,
    ShowContextSummary,
    CompactContext,
    SendMessage(String),
    None,
}

impl From<&str> for ChatInput {
    fn from(value: &str) -> Self {
        let message = value.trim();
        let value = message.to_lowercase();
        if let Some(id) = value
            .strip_prefix("/import ")
            .and_then(|id| id.trim().parse::<u16>().ok())
        {
            return Self::ImportChatHistory(id);
        }
        match value.as_str() {
            "/exit" => Self::ExitProcess,
            "/history" => Self::ShowChatHistory,
            "/save" => Self::SaveChatHistory,
            "/tokens" => Self::ShowTokenUsage,
            "/clear" => Self::ClearContext,
            "/model" => Self::SwitchModel,
            "/help" => Self::ShowHelpMessage,
            "/summarize" => Self::ShowContextSummary,
            "/compact" => Self::CompactContext,
            "" => Self::None,
            _ => Self::SendMessage(message.to_owned()),
        }
    }
}

/// The numbers Claude passes to `multiply`.
pub(crate) const LHS: i64 = 36;
/// The second of them.
pub(crate) const RHS: i64 = 24;
/// The command typed in the second scene.
pub(crate) const COMMAND: &str = "/tokens";
/// What Claude makes of the whole chat.
pub(crate) const SUMMARY: &str = "The user has 36 shelves that hold 24 jars each. Five stay empty, so 744 jars go out in 62 boxes of 12.";

/// What `multiply` answers: the product, or the failure it reports when that overflows.
pub(crate) fn product(lhs: i64, rhs: i64) -> String {
    lhs.checked_mul(rhs)
        .map_or_else(|| "overflow".to_string(), |product| product.to_string())
}

/// The name Marvin has for what `line` asks for.
pub(crate) fn command(line: &str) -> String {
    format!("{:?}", ChatInput::from(line))
}

/// `count` with a comma between each group of three digits.
pub(crate) fn formatted(count: u32) -> String {
    let mut text = count.to_string();
    for at in (1..text.len()).rev().skip(2).step_by(3) {
        text.insert(at, ',');
    }
    text
}

/// Who a message is from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Speaker {
    You,
    Claude,
}

/// A message in the history, by who sent it and how many tokens it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Message {
    from: Speaker,
    tokens: u32,
}

const fn you(tokens: u32) -> Message {
    Message {
        from: Speaker::You,
        tokens,
    }
}

const fn claude(tokens: u32) -> Message {
    Message {
        from: Speaker::Claude,
        tokens,
    }
}

/// The ten questions and answers between the first scenes and the compaction. The terminal shows
/// the last two.
static MANY: [Message; 20] = [
    you(22),
    claude(336),
    you(31),
    claude(309),
    you(18),
    claude(352),
    you(27),
    claude(341),
    you(24),
    claude(318),
    you(35),
    claude(330),
    you(19),
    claude(338),
    you(26),
    claude(334),
    you(14),
    claude(13),
    you(12),
    claude(13),
];

/// What a step does to the history as it starts.
#[derive(Clone, Copy, Debug)]
enum Change {
    Nothing,
    Push(&'static [Message]),
    Clear,
}

/// A line the terminal gets.
#[derive(Clone, Copy, Debug)]
enum Print {
    /// A line across, `ui::horizontal_line`.
    Rule,
    /// What you type.
    Typed(&'static str),
    /// What Marvin or Claude says.
    Said(&'static str),
    /// Claude's answer with what `multiply` gave it.
    Product,
    /// The first of the two totals `/tokens` prints.
    InputTokens,
    /// The second.
    OutputTokens,
    /// How long the summary is.
    Compacted,
}

impl Print {
    fn text(self) -> String {
        match self {
            Self::Rule => "-".repeat(50),
            Self::Typed(text) | Self::Said(text) => text.to_string(),
            Self::Product => format!(
                "{LHS} shelves of {RHS} jars hold {} jars.",
                product(LHS, RHS)
            ),
            Self::InputTokens => format!("Total Input Tokens Used: {}", formatted(4216)),
            Self::OutputTokens => format!("Total Output Tokens Used: {}", formatted(97)),
            Self::Compacted => format!(
                "Compaction completed in {} words",
                SUMMARY.split_whitespace().count()
            ),
        }
    }

    fn kind(self) -> Kind {
        match self {
            Self::Rule => Kind::Rule,
            Self::Typed(_) => Kind::Typed,
            Self::Said(_)
            | Self::Product
            | Self::InputTokens
            | Self::OutputTokens
            | Self::Compacted => Kind::Said,
        }
    }
}

/// How a terminal line arrives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// All at once.
    Rule,
    /// A letter at a time.
    Typed,
    /// A word at a time, as a reply streams in.
    Said,
}

/// A line of the terminal.
#[derive(Clone, Debug)]
pub(crate) struct Line {
    pub kind: Kind,
    /// Its text in the pieces it arrives in.
    pub pieces: Vec<String>,
    /// When the first piece arrives, in milliseconds on the timeline.
    pub at: u32,
}

impl Line {
    fn new(print: Print, at: u32) -> Self {
        let text = print.text();
        let kind = print.kind();
        let pieces = match kind {
            Kind::Rule => vec![text],
            Kind::Typed => text.chars().map(String::from).collect(),
            Kind::Said => text.split_inclusive(' ').map(String::from).collect(),
        };
        Self { kind, pieces, at }
    }

    /// The time from one piece to the next, in milliseconds.
    const fn pace(&self) -> u32 {
        match self.kind {
            Kind::Rule => 150,
            Kind::Typed => 32,
            Kind::Said => 110,
        }
    }

    /// When the piece at `index` arrives, and with one past the last when the next line may.
    pub(crate) fn arrives(&self, index: usize) -> u32 {
        let index = u32::try_from(index).unwrap_or(u32::MAX);
        self.at.saturating_add(index.saturating_mul(self.pace()))
    }
}

/// One step of a scene.
#[derive(Debug)]
pub(crate) struct Step {
    /// The part of the timeline it plays.
    pub stretch: Stretch,
    /// What is said while it plays.
    pub words: &'static str,
    /// The function on show.
    pub code: &'static Excerpt,
    /// The lines that run, by how they start, each from so many milliseconds into the step.
    lines: &'static [(u32, &'static str)],
    /// What the terminal gets.
    prints: &'static [Print],
    change: Change,
    /// How much of the trip beside the terminal is filled in: what goes in, then what comes out.
    trip: usize,
}

impl Step {
    /// The index of the line that runs at `time`, in milliseconds.
    pub(crate) fn line(&self, time: f64) -> Option<usize> {
        let since = time - f64::from(self.stretch.from);
        let last = self
            .lines
            .iter()
            .rev()
            .find(|(from, _)| f64::from(*from) <= since)
            .or_else(|| self.lines.first());
        last.and_then(|(_, line)| self.code.line(line, 0))
    }
}

struct Scene {
    heading: Heading,
    steps: &'static [Step],
}

static SCENES: [Scene; 3] = [
    Scene {
        heading: Heading {
            name: "A question",
            summary: "Claude asks for the math, and Rust does it.",
        },
        steps: &[
            Step {
                stretch: Stretch { from: 0, to: 1300 },
                words: "Marvin waits for a line.",
                code: &RUN,
                lines: &[(0, "chat.read_input")],
                prints: &[
                    Print::Said("Type a message and click enter to submit"),
                    Print::Rule,
                ],
                change: Change::Nothing,
                trip: 0,
            },
            Step {
                stretch: Stretch {
                    from: 1300,
                    to: 3700,
                },
                words: "You type a question.",
                code: &RUN,
                lines: &[(0, "chat.read_input")],
                prints: &[Print::Typed("How many jars fit on 36 shelves of 24?")],
                change: Change::Nothing,
                trip: 0,
            },
            Step {
                stretch: Stretch {
                    from: 3700,
                    to: 5600,
                },
                words: "It goes to Claude with the history so far.",
                code: &STREAM,
                lines: &[(0, "let mut stream")],
                prints: &[Print::Rule],
                change: Change::Push(&[you(14)]),
                trip: 0,
            },
            Step {
                stretch: Stretch {
                    from: 5600,
                    to: 7500,
                },
                words: "The answer prints as it arrives.",
                code: &STREAM,
                lines: &[(0, "print!")],
                prints: &[Print::Said("I'll multiply those.")],
                change: Change::Nothing,
                trip: 0,
            },
            Step {
                stretch: Stretch {
                    from: 7500,
                    to: 9700,
                },
                words: "Claude asks for the multiply tool.",
                code: &MULTIPLY,
                lines: &[(0, "const NAME")],
                prints: &[],
                change: Change::Nothing,
                trip: 1,
            },
            Step {
                stretch: Stretch {
                    from: 9700,
                    to: 11900,
                },
                words: "A Rust function does the math.",
                code: &MULTIPLY,
                lines: &[(0, ".checked_mul")],
                prints: &[],
                change: Change::Nothing,
                trip: 2,
            },
            Step {
                stretch: Stretch {
                    from: 11900,
                    to: 14200,
                },
                words: "The answer goes on with the result.",
                code: &STREAM,
                lines: &[(0, "print!")],
                prints: &[Print::Product],
                change: Change::Nothing,
                trip: 2,
            },
            Step {
                stretch: Stretch {
                    from: 14200,
                    to: 16200,
                },
                words: "The finished reply joins the history.",
                code: &STREAM,
                lines: &[(0, ".push(")],
                prints: &[Print::Rule],
                change: Change::Push(&[claude(14)]),
                trip: 2,
            },
        ],
    },
    Scene {
        heading: Heading {
            name: "A command",
            summary: "A slash command runs a method of its own.",
        },
        steps: &[
            Step {
                stretch: Stretch {
                    from: 16200,
                    to: 18100,
                },
                words: "A line can also be a command.",
                code: &PARSE,
                lines: &[(0, "} else if value == \"/tokens\"")],
                prints: &[Print::Typed(COMMAND)],
                change: Change::Nothing,
                trip: 1,
            },
            Step {
                stretch: Stretch {
                    from: 18100,
                    to: 20000,
                },
                words: "Each command has its own name in the code.",
                code: &PARSE,
                lines: &[(0, "Self::ShowTokenUsage")],
                prints: &[],
                change: Change::Nothing,
                trip: 2,
            },
            Step {
                stretch: Stretch {
                    from: 20000,
                    to: 21900,
                },
                words: "That name picks the method to run.",
                code: &RUN,
                lines: &[(0, "ChatInput::ShowTokenUsage")],
                prints: &[],
                change: Change::Nothing,
                trip: 2,
            },
            Step {
                stretch: Stretch {
                    from: 21900,
                    to: 24500,
                },
                words: "It prints the totals without asking Claude.",
                code: &TOKENS,
                lines: &[
                    (0, "ui::horizontal_line"),
                    (150, "formatted(self.total_input"),
                    (700, "formatted(self.total_output"),
                ],
                prints: &[
                    Print::Rule,
                    Print::InputTokens,
                    Print::OutputTokens,
                    Print::Rule,
                ],
                change: Change::Nothing,
                trip: 2,
            },
        ],
    },
    Scene {
        heading: Heading {
            name: "A long chat",
            summary: "A long chat folds into one short message.",
        },
        steps: &[
            Step {
                stretch: Stretch {
                    from: 24500,
                    to: 28900,
                },
                words: "Many messages later, the chat is long.",
                code: &STREAM,
                lines: &[(0, ".push(")],
                prints: &[
                    Print::Typed("And if 5 shelves stay empty?"),
                    Print::Rule,
                    Print::Said("31 shelves hold 744 jars."),
                    Print::Rule,
                    Print::Typed("How many boxes of 12 is that?"),
                    Print::Rule,
                    Print::Said("744 jars fill 62 boxes."),
                    Print::Rule,
                ],
                change: Change::Push(&MANY),
                trip: 0,
            },
            Step {
                stretch: Stretch {
                    from: 28900,
                    to: 30800,
                },
                words: "You type `/compact`.",
                code: &RUN,
                lines: &[(0, "ChatInput::CompactContext")],
                prints: &[Print::Typed("/compact")],
                change: Change::Nothing,
                trip: 0,
            },
            Step {
                stretch: Stretch {
                    from: 30800,
                    to: 33800,
                },
                words: "Claude sums up the whole chat.",
                code: &COMPACT,
                lines: &[(0, "let response")],
                prints: &[Print::Rule],
                change: Change::Push(&[you(32), claude(38)]),
                trip: 1,
            },
            Step {
                stretch: Stretch {
                    from: 33800,
                    to: 35800,
                },
                words: "The old messages are cleared.",
                code: &COMPACT,
                lines: &[(0, "self.clear_chat_history")],
                prints: &[],
                change: Change::Clear,
                trip: 1,
            },
            Step {
                stretch: Stretch {
                    from: 35800,
                    to: 38000,
                },
                words: "The summary goes back in, alone.",
                code: &COMPACT,
                lines: &[(0, "self.add_to_chat_history")],
                prints: &[],
                change: Change::Push(&[claude(38)]),
                trip: 1,
            },
            Step {
                stretch: Stretch {
                    from: 38000,
                    to: 40600,
                },
                words: "The next question carries far less with it.",
                code: &COMPACT,
                lines: &[(0, "response.split_whitespace")],
                prints: &[Print::Compacted, Print::Rule],
                change: Change::Nothing,
                trip: 1,
            },
        ],
    },
];

/// Every step in the order they play.
fn steps() -> impl DoubleEndedIterator<Item = &'static Step> {
    SCENES.iter().flat_map(|scene| scene.steps)
}

/// The terminal's lines, first to last.
static TERMINAL: LazyLock<Vec<Line>> = LazyLock::new(|| {
    let mut lines = Vec::new();
    for step in steps() {
        let mut at = step.stretch.from;
        for &print in step.prints {
            let line = Line::new(print, at);
            at = line.arrives(line.pieces.len());
            lines.push(line);
        }
    }
    lines
});

/// The lines the terminal has at `time`, in milliseconds.
pub(crate) fn printed(time: f64) -> impl Iterator<Item = &'static Line> {
    TERMINAL
        .iter()
        .take_while(move |line| f64::from(line.at) < time)
}

/// What Marvin holds of the chat at a time, and what it held just before.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct History {
    before: Vec<Message>,
    now: Vec<Message>,
    /// When the one became the other, in milliseconds.
    since: u32,
}

/// A place in the history: whose message is in it, and how much of it shows, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Slot {
    pub from: Speaker,
    pub shown: f64,
}

/// How many places the history has on the page, as many as it ever holds.
pub(crate) const SLOTS: usize = 24;

/// How long after the last one the next new message shows, in milliseconds.
const STAGGER: u32 = 50;
/// How long a message takes to come or go, in milliseconds.
const ARRIVE: f64 = 280.0;
/// How long the counts take to run to a new number, in milliseconds.
const ROLL: f64 = 600.0;

/// `part` of the way from 0 to 1, fast at first.
pub(crate) fn ease_out(part: f64) -> f64 {
    1.0 - (1.0 - part.clamp(0.0, 1.0)).powi(3)
}

fn tokens(messages: &[Message]) -> u32 {
    messages.iter().map(|message| message.tokens).sum()
}

fn count(messages: &[Message]) -> u32 {
    u32::try_from(messages.len()).unwrap_or(u32::MAX)
}

impl History {
    /// The history at `time`, in milliseconds.
    pub(crate) fn at(time: f64) -> Self {
        let mut history = Self::default();
        for step in steps().take_while(|step| f64::from(step.stretch.from) < time) {
            history.before.clone_from(&history.now);
            history.since = step.stretch.from;
            match step.change {
                Change::Nothing => {}
                Change::Push(messages) => history.now.extend(messages),
                Change::Clear => history.now.clear(),
            }
        }
        history
    }

    /// The place at `index` at `time`; `None` while nothing was ever in it.
    pub(crate) fn slot(&self, index: usize, time: f64) -> Option<Slot> {
        let since = time - f64::from(self.since);
        match (self.before.get(index), self.now.get(index)) {
            (Some(_), Some(now)) => Some(Slot {
                from: now.from,
                shown: 1.0,
            }),
            (None, Some(now)) => {
                let place = index.saturating_sub(self.before.len());
                let place = u32::try_from(place).unwrap_or_default();
                let wait = f64::from(place.saturating_mul(STAGGER));
                Some(Slot {
                    from: now.from,
                    shown: ease_out((since - wait) / ARRIVE),
                })
            }
            (Some(before), None) => Some(Slot {
                from: before.from,
                shown: 1.0 - ease_out(since / ARRIVE),
            }),
            (None, None) => None,
        }
    }

    /// The number of messages at `time`, on its way from what it was.
    pub(crate) fn messages(&self, time: f64) -> u32 {
        self.roll(count, time)
    }

    /// The number of tokens in them.
    pub(crate) fn tokens(&self, time: f64) -> u32 {
        self.roll(tokens, time)
    }

    fn roll(&self, of: fn(&[Message]) -> u32, time: f64) -> u32 {
        let from = f64::from(of(&self.before));
        let to = f64::from(of(&self.now));
        let part = ease_out((time - f64::from(self.since)) / ROLL);
        whole((to - from).mul_add(part, from))
    }
}

/// `number` to the nearest whole one.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a cast from a float stops at the ends of the range, and there is no From for it"
)]
fn whole(number: f64) -> u32 {
    number.round() as u32
}

/// The most tokens the history ever takes.
pub(crate) static FULL: LazyLock<u32> = LazyLock::new(|| {
    let ends = steps().map(|step| tokens(&History::at(step.stretch.to.into()).now));
    ends.max().unwrap_or_default()
});

/// How much of a scene's trip shows at a time, each from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Trip {
    /// The trip itself. Together the three always have all of it.
    pub shown: f64,
    /// What goes in.
    pub first: f64,
    /// What comes out.
    pub second: f64,
}

impl Trip {
    /// The trip of `scene` at `time`, in milliseconds.
    pub(crate) fn at(scene: usize, time: f64) -> Self {
        /// How long one trip takes to turn into the next, in milliseconds.
        const TURN: f64 = 260.0;
        /// How long a part takes to come in, in milliseconds.
        const FILL: f64 = 320.0;
        let steps = |scene: usize| SCENES.get(scene).map_or(&[][..], |scene| scene.steps);
        let since = |from: Option<u32>, takes| {
            from.map_or(0.0, |from| ease_out((time - f64::from(from)) / takes))
        };
        let opens = |scene| steps(scene).first().map(|step| step.stretch.from);
        let filled = |parts| {
            let step = steps(scene).iter().find(|step| step.trip >= parts);
            since(step.map(|step| step.stretch.from), FILL)
        };
        let is_first = scene == 0;
        let arrived = if is_first {
            1.0
        } else {
            since(opens(scene), TURN)
        };
        Self {
            shown: arrived - since(opens(scene.saturating_add(1)), TURN),
            first: filled(1),
            second: filled(2),
        }
    }
}

/// The demo's script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Marvin {}

impl Marvin {
    /// A step of a scene, each counted from 0.
    pub(crate) fn step(scene: usize, step: usize) -> Option<&'static Step> {
        SCENES.get(scene)?.steps.get(step)
    }

    /// Everything that is said.
    pub(crate) fn words() -> Vec<String> {
        steps().map(|step| step.words.to_string()).collect()
    }
}

impl Script for Marvin {
    /// The time picks the line.
    const PLACES_CODE: bool = true;
    const RESUMES: bool = true;

    fn scene(index: usize) -> Option<Heading> {
        SCENES.get(index).map(|scene| scene.heading)
    }

    fn cue(scene: usize, step: usize) -> Option<Cue> {
        let step = Self::step(scene, step)?;
        let moving = step.stretch.length();
        Some(Cue {
            code: step.code,
            line: step.line(step.stretch.to.into()),
            moving,
            // The time to read it is in its stretch.
            reading: moving.saturating_sub(EASE),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::process::Command;

    use super::*;
    use crate::components::code_block;

    /// Each excerpt with the file it quotes, kept whole in `tests/marvin`, and that file's git blob
    /// id in Marvin's repository at 8bc7cab.
    const SOURCES: [(&Excerpt, &str, &str); 6] = [
        (
            &RUN,
            "runner.rs.txt",
            "9bd467bd127be6087288a12f3d7a091c66b00a8f",
        ),
        (
            &STREAM,
            "mod.rs.txt",
            "af816c7d1a7ebe18a28e25f46082947a66ca357d",
        ),
        (
            &MULTIPLY,
            "multiply.rs.txt",
            "4076a4ee17da6ceda1814197f704b52119b18fcf",
        ),
        (
            &PARSE,
            "input.rs.txt",
            "116425fbf5c5ff51955f1fcf0c5a545e4581288f",
        ),
        (
            &TOKENS,
            "show_token_usage.rs.txt",
            "da7c07f13a50720282ed54a4685a66f15f15c9f1",
        ),
        (
            &COMPACT,
            "compact_context.rs.txt",
            "b3b1a399376e4de45f2ab3492036cc4f7e0e747b",
        ),
    ];

    /// Whether `quoted` is `source` with the same indent taken off every line.
    fn quotes(source: &[&str], quoted: &[&str]) -> bool {
        let Some(indent) = source[0].strip_suffix(quoted[0]) else {
            return false;
        };
        indent.trim().is_empty()
            && source.iter().zip(quoted).all(|(source, quoted)| {
                source.is_empty() && quoted.is_empty()
                    || source.strip_prefix(indent) == Some(*quoted)
            })
    }

    #[test]
    fn every_line_on_show_is_in_the_source_it_quotes() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/marvin");
        for (excerpt, file, _) in SOURCES {
            let source = std::fs::read_to_string(dir.join(file)).unwrap();
            let source: Vec<&str> = source.lines().collect();
            let quoted: Vec<&str> = excerpt.code.lines().collect();
            let mut from = 0;
            for run in quoted.split(|line| line.trim_start().starts_with("// ...")) {
                let found = source[from..]
                    .windows(run.len())
                    .position(|lines| quotes(lines, run));
                let Some(found) = found else {
                    panic!("not in {file} in this order:\n{}", run.join("\n"));
                };
                from += found + run.len();
            }
        }
    }

    #[test]
    fn the_sources_are_the_files_marvin_s_history_holds() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/marvin");
        for (_, file, blob) in SOURCES {
            let output = Command::new("git")
                .args(["hash-object", "--no-filters"])
                .arg(dir.join(file))
                .output()
                .unwrap();
            let id = String::from_utf8(output.stdout).unwrap();
            assert_eq!(id.trim(), blob, "{file}");
        }
    }

    #[test]
    fn every_excerpt_is_highlighted_line_for_line_and_fits() {
        let counts = SOURCES.map(|(excerpt, ..)| excerpt.code.lines().count());
        assert_eq!(counts.into_iter().max(), Some(LINES));
        for (excerpt, ..) in SOURCES {
            let html = code_block::highlighted(excerpt.code).unwrap();
            assert_eq!(html.split('\n').count(), excerpt.code.lines().count());
        }
    }

    // These six, down to `formatted_groups_by_three_from_the_right`, are Marvin's own cases.

    #[test]
    fn each_command_parses_case_insensitively_and_trimmed() {
        let cases = [
            ("/exit", ChatInput::ExitProcess),
            ("/history", ChatInput::ShowChatHistory),
            ("/save", ChatInput::SaveChatHistory),
            ("/tokens", ChatInput::ShowTokenUsage),
            ("/clear", ChatInput::ClearContext),
            ("/model", ChatInput::SwitchModel),
            ("/help", ChatInput::ShowHelpMessage),
            ("/summarize", ChatInput::ShowContextSummary),
            ("/compact", ChatInput::CompactContext),
            ("/import 7", ChatInput::ImportChatHistory(7)),
        ];
        for (command, want) in cases {
            assert_eq!(ChatInput::from(command), want, "{command}");
            let shouted = format!("  {}\n", command.to_uppercase());
            assert_eq!(ChatInput::from(shouted.as_str()), want, "{shouted:?}");
        }
    }

    #[test]
    fn blank_input_is_none() {
        assert_eq!(ChatInput::from(""), ChatInput::None);
        assert_eq!(ChatInput::from("  \n"), ChatInput::None);
    }

    #[test]
    fn an_import_without_one_id_alone_is_a_message() {
        for message in [
            "/import",
            "how do I /import 3 files",
            "/importer 3",
            "/import 3 4",
        ] {
            let want = ChatInput::SendMessage(message.to_string());
            assert_eq!(ChatInput::from(message), want);
        }
    }

    #[test]
    fn a_message_keeps_its_case() {
        let message = "Explain Rust's Arc<T> to Scotty";
        let want = ChatInput::SendMessage(message.to_string());
        assert_eq!(ChatInput::from(message), want);
    }

    #[test]
    fn anything_else_is_a_trimmed_message() {
        let want = ChatInput::SendMessage("hello there".to_string());
        assert_eq!(ChatInput::from("  hello there\n"), want);
    }

    #[test]
    fn formatted_groups_by_three_from_the_right() {
        for (count, want) in [
            (0, "0"),
            (999, "999"),
            (1_000, "1,000"),
            (12_345, "12,345"),
            (1_000_000, "1,000,000"),
            (234_567_890, "234,567,890"),
        ] {
            assert_eq!(formatted(count), want);
        }
    }

    #[test]
    fn multiply_gives_the_product_or_says_it_overflows() {
        assert_eq!(product(LHS, RHS), "864");
        assert_eq!(product(i64::MAX, 2), "overflow");
    }

    #[test]
    fn what_claude_says_of_the_jars_is_right() {
        assert_eq!((LHS - 5) * RHS, 744);
        assert_eq!(744 / 12, 62);
        assert_eq!(744 % 12, 0);
        assert_eq!(Print::Compacted.text(), "Compaction completed in 23 words");
    }

    /// Every time a step ends, in milliseconds.
    fn ends() -> Vec<f64> {
        steps().map(|step| step.stretch.to.into()).collect()
    }

    #[test]
    fn the_steps_play_the_timeline_without_a_gap() {
        let mut end = 0;
        for step in steps() {
            assert_eq!(step.stretch.from, end, "{}", step.words);
            end = step.stretch.to;
        }
    }

    #[test]
    fn the_lines_that_run_are_in_the_code_and_go_down_it() {
        for step in steps() {
            let find = |&(_, line): &(u32, &str)| step.code.line(line, 0).unwrap();
            let lines: Vec<usize> = step.lines.iter().map(find).collect();
            assert!(!lines.is_empty() && lines.is_sorted(), "{}", step.words);
            assert_eq!(
                step.line(step.stretch.to.into()),
                lines.last().copied(),
                "{}",
                step.words
            );
        }
    }

    #[test]
    fn a_typed_command_lights_the_line_it_is_read_as() {
        let lit = |scene, step| Marvin::step(scene, step).unwrap().lines[0].1;
        let tokens = command(COMMAND);
        assert_eq!(lit(1, 1), format!("Self::{tokens}"));
        assert_eq!(lit(1, 2), format!("ChatInput::{tokens}"));
        assert_eq!(lit(2, 1), format!("ChatInput::{}", command("/compact")));
    }

    #[test]
    fn everything_a_step_prints_is_there_by_its_end() {
        /// What the last piece takes to come in, with a moment to read it.
        const REST: u32 = 200;
        for step in steps() {
            let mut lines = TERMINAL.iter().filter(|line| {
                (step.stretch.from..step.stretch.to).contains(&line.at) && !step.prints.is_empty()
            });
            let last = lines.next_back();
            let done = last.map_or(0, |line| line.arrives(line.pieces.len() - 1));
            assert!(done + REST <= step.stretch.to, "{}", step.words);
        }
        assert_eq!(
            TERMINAL.len(),
            steps().map(|step| step.prints.len()).sum::<usize>()
        );
    }

    #[test]
    fn the_history_holds_what_was_sent_and_the_counts_say_so() {
        let counts = ends().into_iter().map(|time| {
            let history = History::at(time);
            let shown = (0..SLOTS)
                .filter_map(|index| history.slot(index, time))
                .filter(|slot| slot.shown > 0.99)
                .count();
            assert_eq!(shown, history.now.len(), "at {time}");
            (history.messages(time), history.tokens(time))
        });
        let want = [
            (0, 0),
            (0, 0),
            (1, 14),
            (1, 14),
            (1, 14),
            (1, 14),
            (1, 14),
            (2, 28),
            (2, 28),
            (2, 28),
            (2, 28),
            (2, 28),
            (22, 2940),
            (22, 2940),
            (24, 3010),
            (0, 0),
            (1, 38),
            (1, 38),
        ];
        assert_eq!(counts.collect::<Vec<_>>(), want);
        assert_eq!(*FULL, 3010);
    }

    #[test]
    fn messages_take_turns_until_the_chat_is_cleared() {
        let history = History::at(33_000.0).now;
        assert_eq!(history.len(), SLOTS);
        for (i, message) in history.iter().enumerate() {
            let want = if i % 2 == 0 {
                Speaker::You
            } else {
                Speaker::Claude
            };
            assert_eq!(message.from, want, "{i}");
        }
        assert_eq!(History::at(38_000.0).now[0].from, Speaker::Claude);
    }

    #[test]
    fn one_trip_turns_into_the_next_at_full_strength() {
        for time in (0..40_600).step_by(20).map(f64::from) {
            let trips = [0, 1, 2].map(|scene| Trip::at(scene, time));
            let whole: f64 = trips.iter().map(|trip| trip.shown).sum();
            assert!((whole - 1.0).abs() < 1e-9, "at {time}");
        }
        for (scene, time) in [(0, 16_200.0), (1, 24_500.0)] {
            let trip = Trip::at(scene, time);
            assert!(trip.shown > 0.99 && trip.first > 0.99 && trip.second > 0.99);
        }
        assert!(Trip::at(2, 40_600.0).shown > 0.99);
    }
}
