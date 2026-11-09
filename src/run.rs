//! One mode, driven end to end: read the documents, call the use case, write the result.
//!
//! This is the whole of the shell's application logic. It reads and writes, and it decides
//! nothing: what an id is, what order rows take, whether the committed file has drifted — all
//! of that comes back from `req-core` as a value.
//!
//! Ledger: R5, R6, R30, R34, R49.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use req_core::{
    check, generate, plan_init, plan_mint, CheckVerdict, MintPlan, MintSeed, MintedDocument,
    Record, RecordFile, Registry, ReqError, SourceDoc, SourceSet,
};

use crate::cli::{Format, Invocation, Mode, UsageError};
use crate::discover::{self, Selection};
use crate::fsio;
use crate::json::{self, Field};
use crate::report::{self, Outcome};

/// Why a run could not reach a verdict. Every one of these is exit 2: no conforming
/// projection can be written, and a crash must never read as clean.
#[derive(Debug)]
pub enum Failure {
    /// The invocation could not be understood.
    Usage(UsageError),
    /// The glob is not a glob.
    BadGlob(String),
    /// The filesystem refused.
    Io(String),
    /// The committed projection is not there. This is never a silent first run: a missing
    /// file and an out-of-date file are different answers, and only one of them is drift.
    MissingProjection(PathBuf),
    /// There is no id registry. Minting without one would issue ids no other branch can see,
    /// so this is never a silent first run either.
    NoRegistry,
    /// The documents earned a refusal.
    Domain(ReqError),
}

impl std::fmt::Display for Failure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::Usage(ref error) => write!(formatter, "{error}"),
            Self::BadGlob(ref error) => write!(formatter, "that is not a glob: {error}"),
            Self::Io(ref error) => write!(formatter, "{error}"),
            Self::MissingProjection(ref path) => write!(
                formatter,
                "{} does not exist; `check` compares against a committed projection and \
                 never writes one",
                path.display()
            ),
            Self::NoRegistry => write!(
                formatter,
                "there is no id registry at {}; run `req init` here first",
                fsio::REGISTRY
            ),
            Self::Domain(ref error) => write!(formatter, "{error}"),
        }
    }
}

impl From<ReqError> for Failure {
    fn from(error: ReqError) -> Self {
        Self::Domain(error)
    }
}

impl From<std::io::Error> for Failure {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

/// Read the default document set, tagging each document with whether the glob selected it.
fn sources(root: &Path, glob: Option<&str>) -> Result<SourceSet, Failure> {
    let selection: Selection = Selection::new(glob)
        .map_err(|error: glob::PatternError| Failure::BadGlob(error.to_string()))?;
    let paths: Vec<PathBuf> = discover::default_set(root)?;
    let documents: Vec<SourceDoc> = fsio::read_all(root, &paths)?
        .into_iter()
        .map(|(path, text): (PathBuf, String)| {
            let name: String = path.to_string_lossy().into_owned();
            if selection.matches(&path) {
                SourceDoc::matched(name, text)
            } else {
                SourceDoc::unmatched(name, text)
            }
        })
        .collect();
    Ok(SourceSet::new(documents))
}

/// The registry under `root`, or `None` when there is none.
fn registry(root: &Path) -> Result<Option<Registry>, Failure> {
    let Some(files) = fsio::read_registry(root)? else {
        return Ok(None);
    };
    let records: Vec<RecordFile> = files
        .into_iter()
        .map(|(name, text): (String, String)| RecordFile::new(name, text))
        .collect();
    Ok(Some(Registry::read(&records)?))
}

/// The registry under `root`, which `mint` and `check` cannot run without.
fn required_registry(root: &Path) -> Result<Registry, Failure> {
    registry(root)?.ok_or(Failure::NoRegistry)
}

/// Where each record is written, and what it holds.
fn record_writes(records: &[Record]) -> Vec<(PathBuf, String)> {
    records
        .iter()
        .map(|record: &Record| {
            (
                Path::new(fsio::REGISTRY).join(record.file_name()),
                record.text(),
            )
        })
        .collect()
}

/// `init`: create the registry if there is none, and record every id it lacks.
fn run_init(root: &Path, invocation: &Invocation) -> Result<Outcome, Failure> {
    let set: SourceSet = sources(root, None)?;
    let existing: Option<Registry> = registry(root)?;
    let created: bool = existing.is_none();
    let records: Vec<Record> = plan_init(&set, &existing.unwrap_or_default())?;
    std::fs::create_dir_all(root.join(fsio::REGISTRY))?;
    fsio::write_all(root, &record_writes(&records))?;
    let recorded: Vec<String> = records
        .iter()
        .map(|record: &Record| record.id().to_string())
        .collect();
    let verdict: String = match invocation.format {
        Format::Text => report::initialised(fsio::REGISTRY, created, &recorded),
        Format::Json => json::object(&[
            Field::Text("mode", Mode::Init.word().to_owned()),
            Field::Number("exit", 0),
            Field::Text("registry", fsio::REGISTRY.to_owned()),
            Field::List("recorded", recorded),
        ]),
    };
    Ok(Outcome::clean(verdict))
}

/// The path `--out` names, resolved against the invocation directory.
fn out_path(root: &Path, invocation: &Invocation) -> Result<PathBuf, Failure> {
    invocation
        .out
        .as_ref()
        .map(|path: &PathBuf| root.join(path))
        .ok_or(Failure::Usage(UsageError::MissingOut(invocation.mode)))
}

/// `mint`: plan every edit, then write every document the plan holds.
fn run_mint(
    root: &Path,
    invocation: &Invocation,
    now: DateTime<Utc>,
) -> Result<Outcome, Failure> {
    let registry: Registry = required_registry(root)?;
    let set: SourceSet = sources(root, invocation.glob.as_deref())?;
    let plan: MintPlan = plan_mint(&set, &registry, MintSeed::at(now))?;
    fsio::write_all(root, &record_writes(plan.records()))?;
    let edits: Vec<(PathBuf, String)> = plan
        .documents()
        .iter()
        .map(|document: &MintedDocument| {
            (PathBuf::from(document.path()), document.text().to_owned())
        })
        .collect();
    fsio::write_all(root, &edits)?;
    let verdict: String = match invocation.format {
        Format::Text => report::minted(&plan),
        Format::Json => json::object(&[
            Field::Text("mode", Mode::Mint.word().to_owned()),
            Field::Number("exit", 0),
            Field::List(
                "minted",
                plan.minted_ids().iter().map(ToString::to_string).collect(),
            ),
            Field::List(
                "documents",
                plan.documents()
                    .iter()
                    .map(|document: &MintedDocument| document.path().to_owned())
                    .collect(),
            ),
        ]),
    };
    Ok(Outcome::clean(verdict))
}

/// `generate`: project the matched documents and write the result.
fn run_generate(root: &Path, invocation: &Invocation) -> Result<Outcome, Failure> {
    let set: SourceSet = sources(root, invocation.glob.as_deref())?;
    let out: PathBuf = out_path(root, invocation)?;
    let bytes: Vec<u8> = generate(&set)?;
    fsio::write(&out, &bytes)?;
    let projected: usize = set.matched().count();
    let verdict: String = match invocation.format {
        Format::Text => report::generated(&out, projected),
        Format::Json => json::object(&[
            Field::Text("mode", Mode::Generate.word().to_owned()),
            Field::Number("exit", 0),
            Field::Number("documents", i64::try_from(projected).unwrap_or(i64::MAX)),
        ]),
    };
    Ok(Outcome::clean(verdict))
}

/// `check`: regenerate in memory and compare. Writes nothing, ever.
fn run_check(root: &Path, invocation: &Invocation) -> Result<Outcome, Failure> {
    let registry: Registry = required_registry(root)?;
    let set: SourceSet = sources(root, invocation.glob.as_deref())?;
    let out: PathBuf = out_path(root, invocation)?;
    let committed: Vec<u8> =
        std::fs::read(&out).map_err(|_| Failure::MissingProjection(out.clone()))?;
    let verdict: CheckVerdict = check(&set, &registry, &committed)?;
    let code: u8 = u8::from(verdict.has_drift());
    let stdout: String = match invocation.format {
        Format::Text if verdict.has_drift() => report::drifted(&out),
        Format::Text => report::agrees(&out),
        Format::Json => json::object(&[
            Field::Text("mode", Mode::Check.word().to_owned()),
            Field::Number("exit", i64::from(code)),
            Field::Text(
                "verdict",
                if verdict.has_drift() { "drift" } else { "clean" }.to_owned(),
            ),
        ]),
    };
    let stderr: String = if verdict.has_drift() {
        report::diff(verdict.committed(), verdict.generated(), &out)
    } else {
        String::new()
    };
    Ok(Outcome {
        stdout,
        stderr,
        code,
    })
}

/// Run one invocation from `root`, at the instant `now`.
///
/// # Errors
///
/// [`Failure`] whenever no conforming projection can be written, or the filesystem refuses.
pub fn execute(
    root: &Path,
    invocation: &Invocation,
    now: DateTime<Utc>,
) -> Result<Outcome, Failure> {
    match invocation.mode {
        Mode::Init => run_init(root, invocation),
        Mode::Mint => run_mint(root, invocation, now),
        Mode::Generate => run_generate(root, invocation),
        Mode::Check => run_check(root, invocation),
    }
}

#[cfg(test)]
mod tests;
