//! Reads, and plan-then-write-all writes.
//!
//! A mint edits the operator's own files. Every edit is computed before the first byte is
//! written, and each file is written through a sibling temporary that is then renamed, so a
//! reader never sees half a document. The domain hands this file a plan that is already
//! total; there is nothing here that can decide to write part of one.
//!
//! Ledger: R30, R34, R42.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The suffix of the temporary a write goes through before it is renamed into place.
const PENDING: &str = ".req-pending";

/// Read every document at `paths`, relative to `root`.
///
/// # Errors
///
/// Whatever the filesystem says about a file it cannot read, or a document that is not UTF-8.
pub fn read_all(root: &Path, paths: &[PathBuf]) -> io::Result<Vec<(PathBuf, String)>> {
    paths
        .iter()
        .map(|path: &PathBuf| {
            fs::read_to_string(root.join(path)).map(|text: String| (path.clone(), text))
        })
        .collect()
}

/// The id registry, relative to the invocation directory. Fixed, for the reason there is no
/// `--root`: which registry a run consulted must have one answer.
pub const REGISTRY: &str = ".req/ids";

/// Every record file in the registry under `root`, by name, or `None` when there is no
/// registry. A name starting with `.` is tooling (`.gitkeep`, an editor's swap file), not a
/// record.
///
/// # Errors
///
/// Whatever the filesystem says about a registry it cannot list or a record it cannot read.
pub fn read_registry(root: &Path) -> io::Result<Option<Vec<(String, String)>>> {
    let directory: PathBuf = root.join(REGISTRY);
    if !directory.is_dir() {
        return Ok(None);
    }
    let mut records: Vec<(String, String)> = Vec::new();
    for entry in fs::read_dir(&directory)? {
        let entry: fs::DirEntry = entry?;
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name.ends_with(PENDING) {
            continue;
        }
        records.push((name, fs::read_to_string(entry.path())?));
    }
    records.sort();
    Ok(Some(records))
}

/// Write `bytes` to `path`, through a sibling temporary.
///
/// # Errors
///
/// Whatever the filesystem says about a file it cannot write or rename.
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut pending: PathBuf = path.to_path_buf();
    let name: String = path
        .file_name()
        .map_or_else(String::new, |name: &std::ffi::OsStr| {
            name.to_string_lossy().into_owned()
        });
    pending.set_file_name(format!("{name}{PENDING}"));
    fs::write(&pending, bytes)?;
    fs::rename(&pending, path)
}

/// Write every document of a mint plan.
///
/// # Errors
///
/// Whatever the filesystem says about a file it cannot write.
pub fn write_all(root: &Path, documents: &[(PathBuf, String)]) -> io::Result<()> {
    documents
        .iter()
        .try_for_each(|(path, text): &(PathBuf, String)| {
            write(&root.join(path), text.as_bytes())
        })
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        reason = "test code — a terse panic on a broken invariant beats Result plumbing"
    )]

    use super::{read_all, read_registry, write, write_all};
    use std::path::{Path, PathBuf};
    use tempfile::TempDir;

    /// Fixed fixture directory under `tests/fixtures/`.
    fn fixture(rel: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(rel)
    }

    /// R30 — a read is a read of every named document, or it is an error naming the one that
    /// failed. There is no half-read set.
    #[test]
    fn a_read_takes_every_named_document_or_none() {
        let root: PathBuf = fixture("discover/one");
        assert_eq!(read_all(&root, &[]).map(|it: Vec<_>| it.len()).ok(), Some(0));
        assert_eq!(
            read_all(&root, &[PathBuf::from("a.req.md")])
                .map(|it: Vec<(PathBuf, String)>| it.len())
                .ok(),
            Some(1)
        );
        assert!(read_all(
            &root,
            &[PathBuf::from("a.req.md"), PathBuf::from("missing.req.md")]
        )
        .is_err());
    }

    /// R34 — a write goes through a temporary and leaves nothing behind.
    #[test]
    fn a_write_replaces_the_file_and_leaves_no_temporary() {
        let dir: TempDir = TempDir::new().expect("a tempdir");
        let target: PathBuf = dir.path().join("a.req.md");
        write(&target, b"first").expect("a write");
        assert_eq!(std::fs::read_to_string(&target).ok(), Some("first".to_owned()));
        write(&target, b"second").expect("a second write");
        assert_eq!(std::fs::read_to_string(&target).ok(), Some("second".to_owned()));
        let leftovers: usize = std::fs::read_dir(dir.path())
            .expect("a listing")
            .filter_map(Result::ok)
            .filter(|entry: &std::fs::DirEntry| {
                entry.file_name().to_string_lossy().contains("pending")
            })
            .count();
        assert_eq!(leftovers, 0);
    }

    /// R34 — every document of a plan is written, and each one lands whole.
    #[test]
    fn every_document_of_a_plan_is_written() {
        let dir: TempDir = TempDir::new().expect("a tempdir");
        write_all(dir.path(), &[]).expect("an empty plan");
        assert_eq!(
            std::fs::read_dir(dir.path()).expect("a listing").count(),
            0
        );
        write_all(
            dir.path(),
            &[
                (PathBuf::from("a.req.md"), "first".to_owned()),
                (PathBuf::from("b.req.md"), "second".to_owned()),
            ],
        )
        .expect("a plan");
        assert_eq!(
            std::fs::read_to_string(dir.path().join("a.req.md")).ok(),
            Some("first".to_owned())
        );
        assert_eq!(
            std::fs::read_to_string(dir.path().join("b.req.md")).ok(),
            Some("second".to_owned())
        );
    }

    /// The registry is absent, or it is every record in it — never a dotfile or a write that
    /// was still pending.
    #[test]
    fn the_registry_is_its_records_and_nothing_else() {
        assert_eq!(read_registry(&fixture("empty_notes")).ok(), Some(None));
        assert_eq!(
            read_registry(&fixture("fsio/empty_registry")).ok(),
            Some(Some(Vec::new()))
        );
        let names: Vec<String> = read_registry(&fixture("fsio/populated_registry"))
            .expect("a listing")
            .unwrap_or_default()
            .into_iter()
            .map(|(name, _): (String, String)| name)
            .collect();
        assert_eq!(names, vec!["req-x-8cda".to_owned(), "req-x-q11c".to_owned()]);
    }
}
