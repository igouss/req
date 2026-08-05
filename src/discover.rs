//! Which documents a run looks at.
//!
//! The default set is `**/*.req.md` under the **invocation** directory. There is no upward
//! search: a run's answer must depend on where the operator stood, and only on that, so a
//! document one directory up is a document this run has never heard of.
//!
//! A glob narrows what the run *acts on*. It never narrows what the run *knows*: the
//! unselected documents come back too, tagged unmatched, because the ids in them are live.
//!
//! Ledger: R6, R20.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use glob::{Pattern, PatternError};

/// The suffix that makes a file a requirements document.
const SUFFIX: &str = ".req.md";

/// Is `entry` a directory this walk descends into?
///
/// Hidden directories are tooling, not documents: `.git`, `.beads` and their kin hold no
/// requirements and walking them would make a run's answer depend on what a tool cached.
fn is_walkable(name: &OsStr) -> bool {
    !name.to_string_lossy().starts_with('.')
}

/// Every `*.req.md` under `directory`, as paths relative to `root`, in sorted order.
fn walk(root: &Path, directory: &Path, found: &mut Vec<PathBuf>) -> io::Result<()> {
    let mut entries: Vec<PathBuf> = fs::read_dir(directory)?
        .filter_map(Result::ok)
        .map(|entry: fs::DirEntry| entry.path())
        .collect();
    entries.sort();
    for path in entries {
        let Some(name) = path.file_name() else {
            continue;
        };
        if path.is_dir() {
            if is_walkable(name) {
                walk(root, &path, found)?;
            }
        } else if name.to_string_lossy().ends_with(SUFFIX) {
            found.push(path.strip_prefix(root).unwrap_or(&path).to_path_buf());
        }
    }
    Ok(())
}

/// Every document of the default set under `root`, relative to it and sorted.
///
/// # Errors
///
/// Whatever `read_dir` says about a directory it cannot list.
pub fn default_set(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found: Vec<PathBuf> = Vec::new();
    walk(root, root, &mut found)?;
    found.sort();
    Ok(found)
}

/// Decides which of the discovered documents an invocation acts on.
pub struct Selection {
    /// The operator's pattern, absent when the whole default set is selected.
    pattern: Option<Pattern>,
}

impl Selection {
    /// A selection from the operator's optional glob.
    ///
    /// # Errors
    ///
    /// [`PatternError`] when the glob is not a glob.
    pub fn new(glob: Option<&str>) -> Result<Self, PatternError> {
        Ok(Self {
            pattern: glob.map(Pattern::new).transpose()?,
        })
    }

    /// Does the invocation act on `path`?
    #[must_use]
    pub fn matches(&self, path: &Path) -> bool {
        self.pattern
            .as_ref()
            .is_none_or(|pattern: &Pattern| pattern.matches_path(path))
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        reason = "test code — a terse panic on a broken invariant beats Result plumbing"
    )]

    use super::{default_set, Selection};
    use std::path::{Path, PathBuf};

    /// A scratch directory of this test's own, holding `files`.
    fn scratch(name: &str, files: &[&str]) -> PathBuf {
        let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("discover")
            .join(name);
        let _ = std::fs::remove_dir_all(&root);
        for file in files {
            let path: PathBuf = root.join(file);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
            std::fs::write(&path, "text").expect("a file");
        }
        std::fs::create_dir_all(&root).expect("the root");
        root
    }

    /// The default set under `root`, as strings.
    fn names(root: &Path) -> Vec<String> {
        default_set(root)
            .expect("a listing")
            .iter()
            .map(|path: &PathBuf| path.to_string_lossy().replace('\\', "/"))
            .collect()
    }

    /// R6 — the default set is every `*.req.md` under the invocation directory, nested ones
    /// included, and nothing else.
    #[test]
    fn the_default_set_is_every_req_md_below_the_invocation_directory() {
        // zero: a directory holding no requirements document.
        assert_eq!(names(&scratch("zero", &["notes.md"])), Vec::<String>::new());
        // one: a single document at the top.
        assert_eq!(
            names(&scratch("one", &["a.req.md", "notes.md"])),
            vec!["a.req.md".to_owned()]
        );
        // many: a nested one counts, and a hidden directory does not.
        assert_eq!(
            names(&scratch(
                "many",
                &["a.req.md", "sub/b.req.md", ".cache/c.req.md"]
            )),
            vec!["a.req.md".to_owned(), "sub/b.req.md".to_owned()]
        );
    }

    /// R6 — there is no upward search: a walk from a subdirectory sees only what is below it.
    #[test]
    fn the_walk_never_leaves_the_directory_it_started_in() {
        // one: the document above the starting point is invisible.
        let root: PathBuf = scratch("upward", &["a.req.md", "sub/b.req.md"]);
        assert_eq!(names(&root.join("sub")), vec!["b.req.md".to_owned()]);
    }

    /// R20 — a glob decides what a run acts on, and an absent glob selects everything.
    #[test]
    fn a_glob_narrows_the_set_and_its_absence_selects_all_of_it() {
        // zero: no glob selects every document.
        let all: Selection = Selection::new(None).expect("a selection");
        assert!(all.matches(Path::new("a.req.md")));
        assert!(all.matches(Path::new("sub/b.req.md")));
        // one: an exact name selects exactly it.
        let one: Selection = Selection::new(Some("a.req.md")).expect("a selection");
        assert!(one.matches(Path::new("a.req.md")));
        assert!(!one.matches(Path::new("b.req.md")));
        // many: a pattern selects a directory's worth.
        let many: Selection = Selection::new(Some("fixtures/*.req.md")).expect("a selection");
        assert!(many.matches(Path::new("fixtures/order-intake.req.md")));
        assert!(!many.matches(Path::new("order-intake.req.md")));
    }
}
