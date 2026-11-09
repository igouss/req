//! What a run says, and on which stream.
//!
//! Findings and errors go to stderr. The verdict line and any machine-readable verdict go to
//! stdout. Nothing a mint prints on stdout names an id it did not issue, because "what did
//! this run change" is the one question the listing exists to answer.
//!
//! Ledger: R3, R30, R48.

use std::path::Path;

use req_core::{MintPlan, MintedDocument};
use similar::TextDiff;

/// What the run found, once every stream has been decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// The verdict, for stdout.
    pub stdout: String,
    /// The findings, for stderr.
    pub stderr: String,
    /// `0` clean, `1` findings.
    pub code: u8,
}

impl Outcome {
    /// A clean run that says `verdict`.
    pub fn clean(verdict: String) -> Self {
        Self {
            stdout: verdict,
            stderr: String::new(),
            code: 0,
        }
    }
}

/// The word for a count, so a verdict line does not say "1 documents".
fn plural(count: usize, singular: &str) -> String {
    if count == 1 {
        format!("{count} {singular}")
    } else {
        format!("{count} {singular}s")
    }
}

/// What a mint changed: every document it rewrote, and every id it issued.
///
/// A run that issued nothing lists nothing — in particular it never echoes an id that was
/// already there, which is what makes "this changed nothing" readable at a glance.
pub fn minted(plan: &MintPlan) -> String {
    let listing: Vec<String> = plan
        .documents()
        .iter()
        .map(|document: &MintedDocument| {
            let ids: Vec<String> = document
                .minted()
                .iter()
                .map(|id: &req_core::Id| format!("  {id}\n"))
                .collect();
            format!("{}\n{}", document.path(), ids.concat())
        })
        .collect();
    format!(
        "{}req: mint — {} in {}\n",
        listing.concat(),
        plural(plan.minted_ids().len(), "id"),
        plural(plan.documents().len(), "document")
    )
}

/// What an init did: whether it created the registry, and every id it recorded.
pub fn initialised(registry: &str, created: bool, recorded: &[String]) -> String {
    let listing: String = recorded
        .iter()
        .map(|id: &String| format!("  {id}\n"))
        .collect::<Vec<String>>()
        .concat();
    let what: &str = if created { "created" } else { "already there" };
    format!(
        "{listing}req: init — {registry} {what}, {} recorded\n",
        plural(recorded.len(), "id")
    )
}

/// What a generate wrote.
pub fn generated(out: &Path, documents: usize) -> String {
    format!(
        "req: generate — {} projected to {}\n",
        plural(documents, "document"),
        out.display()
    )
}

/// A check that agrees.
pub fn agrees(out: &Path) -> String {
    format!("req: check clean — {} is the projection\n", out.display())
}

/// A check that does not.
pub fn drifted(out: &Path) -> String {
    format!(
        "req: check findings — {} is not the projection\n",
        out.display()
    )
}

/// The unified diff between the committed bytes and the generated ones.
///
/// Drift is decided in the domain, as byte inequality. How the difference *looks* is
/// presentation, which is why the diff lives out here.
pub fn diff(committed: &[u8], generated: &[u8], out: &Path) -> String {
    let left: std::borrow::Cow<'_, str> = String::from_utf8_lossy(committed);
    let right: std::borrow::Cow<'_, str> = String::from_utf8_lossy(generated);
    let rendered: String = TextDiff::from_lines(left.as_ref(), right.as_ref())
        .unified_diff()
        .header(&format!("{} (committed)", out.display()), "req generate")
        .to_string();
    format!("req: {} has drifted from the documents\n{rendered}", out.display())
}

#[cfg(test)]
mod tests {
    use super::{agrees, diff, drifted, generated, minted, plural, Outcome};
    use req_core::MintPlan;
    use std::path::Path;

    /// R3 — a run that minted nothing names no id, so "nothing changed" is readable at a
    /// glance rather than inferred from a listing of things that did not change.
    #[test]
    fn a_run_that_minted_nothing_lists_nothing() {
        // zero: the empty plan.
        let listing: String = minted(&MintPlan::default());
        assert!(listing.contains("0 ids in 0 documents"), "{listing}");
        assert!(!listing.contains('`'), "{listing}");
    }

    /// A verdict line counts in words a reader can trust: one document is never "1 documents".
    #[test]
    fn a_count_is_worded_for_its_number() {
        // zero: the plural.
        assert_eq!(plural(0, "id"), "0 ids");
        // one: the singular.
        assert_eq!(plural(1, "id"), "1 id");
        // many: the plural again.
        assert_eq!(plural(2, "id"), "2 ids");
    }

    /// R48 — the diff names both sides of the drift, so the reader sees what moved without
    /// running a second command.
    #[test]
    fn a_diff_names_the_line_that_moved_on_both_sides() {
        // one: a single differing row.
        let rendered: String = diff(
            b"format: 1\n  req-x-8cda.9,req-x-8cda\n",
            b"format: 1\n  req-x-8cda.1,req-x-8cda\n",
            Path::new("requirements.toon"),
        );
        assert!(rendered.contains("req-x-8cda.9"), "{rendered}");
        assert!(rendered.contains("req-x-8cda.1"), "{rendered}");
        assert!(rendered.contains("requirements.toon"), "{rendered}");
    }

    /// R30 — a verdict line always names the file the run was about.
    #[test]
    fn every_verdict_line_names_its_file() {
        // many: the three lines a projecting mode can print.
        let out: &Path = Path::new("requirements.toon");
        assert!(generated(out, 1).contains("requirements.toon"));
        assert!(agrees(out).contains("requirements.toon"));
        assert!(drifted(out).contains("requirements.toon"));
    }

    /// R30 — a clean outcome says nothing on stderr, because stderr is where findings live.
    #[test]
    fn a_clean_outcome_leaves_stderr_empty() {
        // one: any clean verdict.
        let outcome: Outcome = Outcome::clean("req: clean\n".to_owned());
        assert_eq!(outcome.stderr, "");
        assert_eq!(outcome.code, 0);
    }
}
