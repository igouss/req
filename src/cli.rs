//! Argv, parsed by hand.
//!
//! There is no `--root` and there never will be: the default glob is defined against the
//! invocation directory, and a flag that moved it would make "which documents did this run
//! see" a question with two answers. An unknown option is a tool error naming the option, not
//! a warning the operator can scroll past.
//!
//! Ledger: R6, R30.

use std::path::PathBuf;

/// What the operator asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Create the id registry if there is none, and record every id the documents declare.
    Init,
    /// Give an address to everything that has none.
    Mint,
    /// Write the projection.
    Generate,
    /// Compare the projection against the committed file.
    Check,
}

impl Mode {
    /// The word the operator typed, and the word the verdict carries back.
    pub fn word(self) -> &'static str {
        match self {
            Self::Init => "init",
            Self::Mint => "mint",
            Self::Generate => "generate",
            Self::Check => "check",
        }
    }

    /// The mode `word` names, if any.
    fn parse(word: &str) -> Option<Self> {
        match word {
            "init" | "--init" => Some(Self::Init),
            "mint" => Some(Self::Mint),
            "generate" => Some(Self::Generate),
            "check" => Some(Self::Check),
            _ => None,
        }
    }

    /// Does this mode read and write the committed projection?
    fn needs_out(self) -> bool {
        match self {
            Self::Init | Self::Mint => false,
            Self::Generate | Self::Check => true,
        }
    }

    /// Does this mode act on a narrowed set? `init` records the full set, always.
    fn takes_glob(self) -> bool {
        match self {
            Self::Init => false,
            Self::Mint | Self::Generate | Self::Check => true,
        }
    }
}

/// How the verdict is written to stdout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// One line a human reads.
    Text,
    /// One object a machine reads.
    Json,
}

/// One parsed invocation.
#[derive(Debug, Clone)]
pub struct Invocation {
    /// The mode.
    pub mode: Mode,
    /// The pattern narrowing the default set, if the operator gave one.
    pub glob: Option<String>,
    /// The committed projection, for the modes that have one.
    pub out: Option<PathBuf>,
    /// How the verdict is written.
    pub format: Format,
}

/// Why an invocation could not be understood.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageError {
    /// No mode word at all.
    NoMode,
    /// A first word that is not a mode.
    UnknownMode(String),
    /// An option this tool does not have.
    UnknownOption(String),
    /// An option that takes a value and was given none.
    MissingValue(String),
    /// A second positional argument, where only a glob is allowed.
    ExtraArgument(String),
    /// A mode that needs `--out` and was given none.
    MissingOut(Mode),
    /// A `--format` value outside the closed set.
    UnknownFormat(String),
}

impl std::fmt::Display for UsageError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::NoMode => write!(
                formatter,
                "no mode: expected `init`, `mint`, `generate` or `check`"
            ),
            Self::UnknownMode(ref word) => write!(
                formatter,
                "`{word}` is not a mode: expected `init`, `mint`, `generate` or `check`"
            ),
            Self::UnknownOption(ref option) => write!(formatter, "unknown option `{option}`"),
            Self::MissingValue(ref option) => write!(formatter, "`{option}` needs a value"),
            Self::ExtraArgument(ref argument) => write!(
                formatter,
                "unexpected argument `{argument}`: `init` takes no glob, and every other mode \
                 takes at most one"
            ),
            Self::MissingOut(mode) => {
                write!(formatter, "`{}` needs `--out <path>`", mode.word())
            }
            Self::UnknownFormat(ref value) => {
                write!(formatter, "`--format {value}` is outside the closed set `text` and `json`")
            }
        }
    }
}

/// What `req --help` prints.
pub const HELP: &str = "\
req — a stable address for every requirement, and a projection of the set.

USAGE:
    req init                           [--format text|json]
    req mint     [<glob>]              [--format text|json]
    req generate [<glob>] --out <path> [--format text|json]
    req check    [<glob>] --out <path> [--format text|json]

The document set is `**/*.req.md` under the invocation directory. <glob> narrows what
the run acts on; it never narrows what the run knows to be already addressed.

The id registry is `.req/ids/` under the invocation directory: one file per id ever
issued, committed with the documents. `init` creates it and records every id the
documents already carry; it never removes a record, so running it again is safe.
`--init` is accepted as a spelling of `init`. `mint` and `check` refuse without a
registry, and refuse when it holds an unresolved merge conflict or lacks an id a
document declares. Two branches that issue different ids merge cleanly; two that
issue the same id conflict on its record, and `req` refuses until that is resolved.

EXIT CODES:
    0  clean
    1  findings — the committed projection has drifted
    2  tool error — no conforming projection can be written
";

/// The value that follows `option`.
fn value_after<'a>(
    words: &mut impl Iterator<Item = &'a String>,
    option: &str,
) -> Result<&'a String, UsageError> {
    words
        .next()
        .ok_or_else(|| UsageError::MissingValue(option.to_owned()))
}

/// Parse an invocation from the arguments after the program name.
///
/// # Errors
///
/// [`UsageError`] naming the word that could not be understood.
pub fn parse(arguments: &[String]) -> Result<Invocation, UsageError> {
    let mut words: std::slice::Iter<'_, String> = arguments.iter();
    let first: &String = words.next().ok_or(UsageError::NoMode)?;
    let mode: Mode = Mode::parse(first).ok_or_else(|| UsageError::UnknownMode(first.clone()))?;

    let mut glob: Option<String> = None;
    let mut out: Option<PathBuf> = None;
    let mut format: Format = Format::Text;

    while let Some(word) = words.next() {
        match word.as_str() {
            "--out" => out = Some(PathBuf::from(value_after(&mut words, "--out")?)),
            "--format" => {
                format = match value_after(&mut words, "--format")?.as_str() {
                    "text" => Format::Text,
                    "json" => Format::Json,
                    other => return Err(UsageError::UnknownFormat(other.to_owned())),
                }
            }
            option if option.starts_with('-') => {
                return Err(UsageError::UnknownOption(option.to_owned()))
            }
            positional if glob.is_none() && mode.takes_glob() => {
                glob = Some(positional.to_owned());
            }
            extra => return Err(UsageError::ExtraArgument(extra.to_owned())),
        }
    }

    if mode.needs_out() && out.is_none() {
        return Err(UsageError::MissingOut(mode));
    }
    Ok(Invocation {
        mode,
        glob,
        out,
        format,
    })
}

/// Did the operator ask for the help text rather than a run?
pub fn asks_for_help(arguments: &[String]) -> bool {
    arguments
        .iter()
        .any(|word: &String| word == "--help" || word == "-h")
}

#[cfg(test)]
mod tests {
    use super::{asks_for_help, parse, Format, Invocation, Mode, UsageError};
    use std::path::PathBuf;

    /// Parse `words`, split on spaces.
    fn invocation(words: &str) -> Result<Invocation, UsageError> {
        let owned: Vec<String> = words.split_whitespace().map(str::to_owned).collect();
        parse(&owned)
    }

    /// The three modes, and nothing else.
    #[test]
    fn the_mode_is_the_first_word() {
        // zero: nothing at all.
        assert_eq!(invocation("").err(), Some(UsageError::NoMode));
        // one: a mode that needs no `--out`.
        assert_eq!(invocation("mint").map(|it: Invocation| it.mode).ok(), Some(Mode::Mint));
        // one: init, in either spelling, needs none either.
        assert_eq!(invocation("init").map(|it: Invocation| it.mode).ok(), Some(Mode::Init));
        assert_eq!(invocation("--init").map(|it: Invocation| it.mode).ok(), Some(Mode::Init));
        assert_eq!(
            invocation("mint --init").err(),
            Some(UsageError::UnknownOption("--init".to_owned()))
        );
        // many: the two that do.
        assert_eq!(
            invocation("generate --out r.toon").map(|it: Invocation| it.mode).ok(),
            Some(Mode::Generate)
        );
        assert_eq!(
            invocation("check --out r.toon").map(|it: Invocation| it.mode).ok(),
            Some(Mode::Check)
        );
    }

    /// R30 — an option this tool does not have is a tool error naming the option, so the
    /// operator learns what was wrong rather than that something was.
    #[test]
    fn an_unknown_option_is_named_back() {
        // one: the flag the spec forbids.
        let refusal: String = invocation("generate --root . --out r.toon")
            .err()
            .map(|error: UsageError| error.to_string())
            .unwrap_or_default();
        assert!(refusal.contains("--root"), "{refusal}");
    }

    /// A mode that writes or reads the committed projection needs to be told where it is.
    #[test]
    fn generate_and_check_need_an_out_path() {
        // zero: no `--out` at all.
        assert_eq!(
            invocation("generate").err(),
            Some(UsageError::MissingOut(Mode::Generate))
        );
        assert_eq!(
            invocation("check").err(),
            Some(UsageError::MissingOut(Mode::Check))
        );
        // one: `--out` with no value after it.
        assert_eq!(
            invocation("generate --out").err(),
            Some(UsageError::MissingValue("--out".to_owned()))
        );
        // many: mint needs none, and is happy without one.
        assert!(invocation("mint").is_ok());
    }

    /// The one positional argument is the glob.
    #[test]
    fn at_most_one_positional_argument_is_the_glob() {
        // zero: no glob is the whole default set.
        assert_eq!(invocation("mint").map(|it: Invocation| it.glob).ok(), Some(None));
        // one: a glob narrows it.
        assert_eq!(
            invocation("mint a.req.md").map(|it: Invocation| it.glob).ok(),
            Some(Some("a.req.md".to_owned()))
        );
        // one: init takes none, because it always records the full set.
        assert_eq!(
            invocation("init a.req.md").err(),
            Some(UsageError::ExtraArgument("a.req.md".to_owned()))
        );
        // many: a second one is a refusal, because the run would silently use only the first.
        assert_eq!(
            invocation("mint a.req.md b.req.md").err(),
            Some(UsageError::ExtraArgument("b.req.md".to_owned()))
        );
    }

    /// R30 — the verdict format is a closed set.
    #[test]
    fn the_format_is_text_or_json_and_nothing_else() {
        // zero: unstated is text.
        assert_eq!(
            invocation("mint").map(|it: Invocation| it.format).ok(),
            Some(Format::Text)
        );
        // one: json, asked for.
        assert_eq!(
            invocation("mint --format json").map(|it: Invocation| it.format).ok(),
            Some(Format::Json)
        );
        // many: a third value is a refusal naming it.
        assert_eq!(
            invocation("mint --format yaml").err(),
            Some(UsageError::UnknownFormat("yaml".to_owned()))
        );
    }

    /// An unknown first word is a refusal naming the word.
    #[test]
    fn an_unknown_mode_is_named_back() {
        // one: a plausible-looking word that is not a mode.
        assert_eq!(
            invocation("lint").err(),
            Some(UsageError::UnknownMode("lint".to_owned()))
        );
    }

    /// `--out` is remembered as a path, wherever it appears in the line.
    #[test]
    fn the_out_path_is_read_wherever_it_sits() {
        // one: before the glob.
        assert_eq!(
            invocation("generate --out r.toon a.req.md")
                .map(|it: Invocation| it.out)
                .ok(),
            Some(Some(PathBuf::from("r.toon")))
        );
    }

    /// Help is a question, not a run.
    #[test]
    fn help_is_recognised_in_either_spelling() {
        // zero: an ordinary invocation asks nothing.
        assert!(!asks_for_help(&["mint".to_owned()]));
        // one: the long spelling.
        assert!(asks_for_help(&["--help".to_owned()]));
        // many: the short spelling, after a mode.
        assert!(asks_for_help(&["mint".to_owned(), "-h".to_owned()]));
    }
}
