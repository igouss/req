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
    check, generate, plan_mint, CheckVerdict, MintPlan, MintSeed, MintedDocument, ReqError,
    SourceDoc, SourceSet,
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
    let set: SourceSet = sources(root, invocation.glob.as_deref())?;
    let plan: MintPlan = plan_mint(&set, MintSeed::at(now))?;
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
    let set: SourceSet = sources(root, invocation.glob.as_deref())?;
    let out: PathBuf = out_path(root, invocation)?;
    let committed: Vec<u8> =
        std::fs::read(&out).map_err(|_| Failure::MissingProjection(out.clone()))?;
    let verdict: CheckVerdict = check(&set, &committed)?;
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
        Mode::Mint => run_mint(root, invocation, now),
        Mode::Generate => run_generate(root, invocation),
        Mode::Check => run_check(root, invocation),
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        reason = "test code — a terse panic on a broken invariant beats Result plumbing"
    )]

    use super::{execute, Failure};
    use crate::cli::{Format, Invocation, Mode};
    use crate::report::Outcome;
    use chrono::{DateTime, Utc};
    use std::path::{Path, PathBuf};

    /// The instant every run in this module happens at.
    fn instant() -> DateTime<Utc> {
        "2026-07-10T12:34:56.789012345Z"
            .parse::<DateTime<Utc>>()
            .expect("a fixed instant")
    }

    /// A scratch directory of this test's own, holding `files`.
    fn scratch(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("run")
            .join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("the root");
        for (path, text) in files {
            let target: PathBuf = root.join(path);
            std::fs::create_dir_all(target.parent().expect("a parent")).expect("a directory");
            std::fs::write(&target, text).expect("a file");
        }
        root
    }

    /// An invocation of `mode`, with `out` where the mode needs one.
    fn invocation(mode: Mode, out: Option<&str>, format: Format) -> Invocation {
        Invocation {
            mode,
            glob: None,
            out: out.map(PathBuf::from),
            format,
        }
    }

    /// A document holding `body` under the `req-x` namespace.
    fn document(body: &str) -> String {
        format!("---\nprefix: req-x\n---\n\n{body}")
    }

    /// R49 — a missing committed projection is a tool error. A first run that quietly wrote
    /// one would make `check` unable to fail on the day it matters most.
    #[test]
    fn a_missing_committed_projection_is_a_failure_and_writes_nothing() {
        // zero: the file is not there at all.
        let root: PathBuf = scratch(
            "missing-projection",
            &[("a.req.md", &document("## `req-x-8cda` A requirement\n"))],
        );
        let failed: Result<Outcome, Failure> = execute(
            &root,
            &invocation(Mode::Check, Some("requirements.toon"), Format::Text),
            instant(),
        );
        assert!(matches!(failed, Err(Failure::MissingProjection(_))));
        assert!(!root.join("requirements.toon").exists());
    }

    /// R5 — a committed projection that agrees is clean, and one that does not is a finding
    /// with the difference on stderr.
    #[test]
    fn check_reports_agreement_and_drift_without_writing() {
        // one: a projection that agrees.
        let agreeing: PathBuf = scratch(
            "check-clean",
            &[
                ("a.req.md", &document("## `req-x-8cda` A requirement\n")),
                (
                    "requirements.toon",
                    "format: 1\nrequirements[1]{id,verification}:\n  req-x-8cda,test\ncriteria[0]{id,requirement}:\ncriteria_exempt[0]{id,requirement,reason}:\n",
                ),
            ],
        );
        let clean: Outcome = execute(
            &agreeing,
            &invocation(Mode::Check, Some("requirements.toon"), Format::Text),
            instant(),
        )
        .expect("a verdict");
        assert_eq!(clean.code, 0);
        assert_eq!(clean.stderr, "");
        // The verdict line has to say which of the two answers this was. A line that read
        // "findings" on a clean run would be a false red, and its mirror image a false green.
        assert!(clean.stdout.contains("check clean"), "{}", clean.stdout);

        // many: a projection naming a different id drifts, and both ids reach stderr.
        let drifting: PathBuf = scratch(
            "check-drift",
            &[
                ("a.req.md", &document("## `req-x-8cda` A requirement\n")),
                (
                    "requirements.toon",
                    "format: 1\nrequirements[1]{id,verification}:\n  req-x-9zzz,test\ncriteria[0]{id,requirement}:\ncriteria_exempt[0]{id,requirement,reason}:\n",
                ),
            ],
        );
        let drift: Outcome = execute(
            &drifting,
            &invocation(Mode::Check, Some("requirements.toon"), Format::Text),
            instant(),
        )
        .expect("a verdict");
        assert_eq!(drift.code, 1);
        assert!(drift.stdout.contains("check findings"), "{}", drift.stdout);
        assert!(drift.stderr.contains("req-x-9zzz"), "{}", drift.stderr);
        assert!(drift.stderr.contains("req-x-8cda"), "{}", drift.stderr);
    }

    /// R34, R42 — a refusing document set leaves every document exactly as it was.
    #[test]
    fn a_refusing_mint_writes_no_document_at_all() {
        // many: one document that would mint cleanly, beside one that cannot.
        let first: String = document("## A requirement\n");
        let second: String = document(
            "## `req-x-q11c` Another\n\n### Acceptance\n\n1. `req-x-q11c.1` One.\n",
        );
        let root: PathBuf = scratch(
            "mint-refuses",
            &[("a.req.md", &first), ("b.req.md", &second)],
        );
        let refused: Result<Outcome, Failure> =
            execute(&root, &invocation(Mode::Mint, None, Format::Text), instant());
        assert!(matches!(refused, Err(Failure::Domain(_))));
        assert_eq!(std::fs::read_to_string(root.join("a.req.md")).ok(), Some(first));
        assert_eq!(std::fs::read_to_string(root.join("b.req.md")).ok(), Some(second));
    }

    /// R6 — the run reads the default set below the invocation directory, and writes the
    /// projection where `--out` says relative to it.
    #[test]
    fn a_generate_writes_its_projection_under_the_invocation_directory() {
        // many: a nested document is read, a non-`.req.md` file is not.
        let root: PathBuf = scratch(
            "generate",
            &[
                ("a.req.md", &document("## `req-x-8cda` A requirement\n")),
                ("sub/b.req.md", &document("## `req-x-q11c` Another\n")),
                ("notes.md", &document("## `req-x-zzz9` Invisible\n")),
            ],
        );
        let outcome: Outcome = execute(
            &root,
            &invocation(Mode::Generate, Some("requirements.toon"), Format::Text),
            instant(),
        )
        .expect("a verdict");
        assert_eq!(outcome.code, 0);
        let written: String =
            std::fs::read_to_string(root.join("requirements.toon")).expect("a projection");
        assert!(written.contains("req-x-8cda,test"), "{written}");
        assert!(written.contains("req-x-q11c,test"), "{written}");
        assert!(!written.contains("req-x-zzz9"), "{written}");
    }

    /// R30 — the machine-readable verdict carries the mode and the exit code, whichever mode
    /// produced it.
    #[test]
    fn the_json_verdict_names_its_mode_and_exit_code() {
        // one: a mint that issued one id.
        let root: PathBuf = scratch("json", &[("a.req.md", &document("## A requirement\n"))]);
        let outcome: Outcome =
            execute(&root, &invocation(Mode::Mint, None, Format::Json), instant())
                .expect("a verdict");
        assert!(outcome.stdout.contains("\"mode\":\"mint\""), "{}", outcome.stdout);
        assert!(outcome.stdout.contains("\"exit\":0"), "{}", outcome.stdout);
    }
}
