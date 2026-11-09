//! The id registry: every id ever issued in a workspace, one record per id.
//!
//! The documents say which ids are live *now*. They forget an id whose construct was deleted,
//! and they cannot see an id minted on another branch. The registry remembers both, so a
//! retired id is never reissued and two branches that issued the same id meet as a merge
//! conflict instead of as two constructs silently sharing one address.
//!
//! One record per id, named by the id, is what makes that conflict happen: distinct ids are
//! distinct records and merge without a conflict, while the same id issued twice is two
//! different records at one name. Each record carries the instant it was minted, so two
//! issues of one id never hold equal bytes and the merge cannot quietly keep one of them.
//!
//! See `docs/adr/0001-persisted-id-registry.md`.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, SecondsFormat, Utc};
use hashid::Id;

use crate::error::ReqError;

/// The word a record carries in place of an instant when `init` adopted an id that was already
/// in a document. It is a constant, not the time of adoption, so two branches that adopt the
/// same id write the same bytes and merge cleanly.
const BEFORE_REGISTRY: &str = "before-registry";

/// The lines git writes into a file it could not merge.
const CONFLICT_MARKERS: [&str; 3] = ["<<<<<<<", "=======", ">>>>>>>"];

/// One record file as the shell read it.
#[derive(Debug, Clone)]
pub struct RecordFile {
    /// The file's name, which is the id it records.
    name: String,
    /// The file's text, verbatim.
    text: String,
}

impl RecordFile {
    /// A record file the shell read.
    pub fn new(name: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            text: text.into(),
        }
    }
}

/// When an id entered the registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Issued {
    /// `mint` issued it at this instant.
    Minted(DateTime<Utc>),
    /// It was already in a document when `init` created the registry.
    BeforeRegistry,
}

/// One id's record, to be written once and never rewritten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// The id.
    id: Id,
    /// The document that declared it when it was recorded.
    document: String,
    /// When it was issued.
    issued: Issued,
}

impl Record {
    /// A record of `id`, declared in `document`.
    #[must_use]
    pub fn new(id: Id, document: impl Into<String>, issued: Issued) -> Self {
        Self {
            id,
            document: document.into(),
            issued,
        }
    }

    /// The id it records.
    #[must_use]
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The name of the file that holds it.
    #[must_use]
    pub fn file_name(&self) -> String {
        self.id.to_string()
    }

    /// The file's text.
    #[must_use]
    pub fn text(&self) -> String {
        let issued: String = match self.issued {
            Issued::Minted(at) => at.to_rfc3339_opts(SecondsFormat::Nanos, true),
            Issued::BeforeRegistry => BEFORE_REGISTRY.to_owned(),
        };
        format!(
            "id: {}\ndocument: {}\nminted: {issued}\n",
            self.id, self.document
        )
    }
}

/// Every id the registry records.
#[derive(Debug, Clone, Default)]
pub struct Registry {
    /// The recorded ids.
    ids: BTreeSet<Id>,
}

/// The id one record file holds, or the refusal it earns.
fn recorded_id(file: &RecordFile) -> Result<Id, ReqError> {
    if file
        .text
        .lines()
        .any(|line: &str| CONFLICT_MARKERS.iter().any(|marker: &&str| line.starts_with(marker)))
    {
        return Err(ReqError::RegistryConflict {
            id: file.name.clone(),
        });
    }
    let malformed = |reason: &str| -> ReqError {
        ReqError::MalformedRecord {
            record: file.name.clone(),
            reason: reason.to_owned(),
        }
    };
    let written: &str = file
        .text
        .lines()
        .next()
        .and_then(|line: &str| line.strip_prefix("id: "))
        .ok_or_else(|| malformed("its first line is not `id: <id>`"))?;
    if written != file.name {
        return Err(malformed("the id it holds is not the id it is named by"));
    }
    Id::parse(written).map_err(|error: hashid::IdError| malformed(&error.to_string()))
}

impl Registry {
    /// The registry the record files describe.
    ///
    /// # Errors
    ///
    /// [`ReqError::RegistryConflict`] for a record holding an unresolved merge, and
    /// [`ReqError::MalformedRecord`] for one that does not record the id it is named by.
    pub fn read(files: &[RecordFile]) -> Result<Self, ReqError> {
        Ok(Self {
            ids: files
                .iter()
                .map(recorded_id)
                .collect::<Result<BTreeSet<Id>, ReqError>>()?,
        })
    }

    /// Is `id` recorded?
    #[must_use]
    pub fn contains(&self, id: &Id) -> bool {
        self.ids.contains(id)
    }

    /// How many ids are recorded.
    #[must_use]
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    /// Does it record nothing?
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }
}

/// Every id that may not be issued again: the ids the documents declare and the ids the
/// registry records.
///
/// # Errors
///
/// [`ReqError::Unrecorded`] for a declared id the registry does not hold. It came from a merge
/// that lost its record, or from a hand, and a mint against a registry missing it could issue
/// it on another branch.
pub(crate) fn live(
    declared: &BTreeMap<Id, String>,
    registry: &Registry,
) -> Result<BTreeSet<Id>, ReqError> {
    if let Some((id, path)) = declared
        .iter()
        .find(|&(id, _): &(&Id, &String)| !registry.contains(id))
    {
        return Err(ReqError::Unrecorded {
            id: id.to_string(),
            path: path.clone(),
        });
    }
    Ok(declared.keys().chain(&registry.ids).cloned().collect())
}

/// A record for every declared id the registry does not hold yet.
pub(crate) fn adopt(declared: &BTreeMap<Id, String>, registry: &Registry) -> Vec<Record> {
    declared
        .iter()
        .filter(|&(id, _): &(&Id, &String)| !registry.contains(id))
        .map(|(id, path): (&Id, &String)| Record::new(id.clone(), path, Issued::BeforeRegistry))
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        reason = "test code — a terse panic on a broken invariant beats Result plumbing"
    )]

    use super::{adopt, live, Issued, Record, RecordFile, Registry};
    use crate::error::ReqError;
    use chrono::{DateTime, Utc};
    use hashid::Id;
    use std::collections::{BTreeMap, BTreeSet};

    /// The id `text` spells.
    fn id(text: &str) -> Id {
        Id::parse(text).expect("an id")
    }

    /// The record file `record` would be written as.
    fn file_of(record: &Record) -> RecordFile {
        RecordFile::new(record.file_name(), record.text())
    }

    /// The declared set holding `ids`, each in `a.req.md`.
    fn declared(ids: &[&str]) -> BTreeMap<Id, String> {
        ids.iter()
            .map(|text: &&str| (id(text), "a.req.md".to_owned()))
            .collect()
    }

    /// The registry recording `ids`.
    fn recording(ids: &[&str]) -> Registry {
        let files: Vec<RecordFile> = ids
            .iter()
            .map(|text: &&str| file_of(&Record::new(id(text), "a.req.md", Issued::BeforeRegistry)))
            .collect();
        Registry::read(&files).expect("a registry")
    }

    /// A record reads back as the id it was written for.
    #[test]
    fn a_written_record_reads_back_as_its_id() {
        // zero: no record files is an empty registry.
        assert!(Registry::read(&[]).expect("a registry").is_empty());
        // one: a minted record.
        let at: DateTime<Utc> = "2026-07-10T12:34:56.789012345Z"
            .parse::<DateTime<Utc>>()
            .expect("an instant");
        let minted: Record = Record::new(id("req-x-8cda.2"), "a.req.md", Issued::Minted(at));
        let one: Registry = Registry::read(&[file_of(&minted)]).expect("a registry");
        assert!(one.contains(&id("req-x-8cda.2")));
        // many: three records, three ids.
        assert_eq!(recording(&["req-x-8cda", "req-x-8cda.1", "req-x-q11c"]).len(), 3);
    }

    /// Two issues of one id never write equal bytes, so a merge of them conflicts; two
    /// adoptions of one id always do, so a merge of them is clean.
    #[test]
    fn only_a_minted_record_carries_its_instant() {
        let at: DateTime<Utc> = "2026-07-10T12:34:56.789012345Z"
            .parse::<DateTime<Utc>>()
            .expect("an instant");
        let later: DateTime<Utc> = "2026-07-10T12:34:56.789012346Z"
            .parse::<DateTime<Utc>>()
            .expect("an instant");
        let first: Record = Record::new(id("req-x-8cda"), "a.req.md", Issued::Minted(at));
        let second: Record = Record::new(id("req-x-8cda"), "a.req.md", Issued::Minted(later));
        assert_ne!(first.text(), second.text());
        assert_eq!(
            first.text(),
            "id: req-x-8cda\ndocument: a.req.md\nminted: 2026-07-10T12:34:56.789012345Z\n"
        );
        let adopted: Record = Record::new(id("req-x-8cda"), "a.req.md", Issued::BeforeRegistry);
        assert_eq!(
            adopted.text(),
            "id: req-x-8cda\ndocument: a.req.md\nminted: before-registry\n"
        );
    }

    /// A record git could not merge is a refusal naming the id, whichever marker it holds.
    #[test]
    fn a_record_holding_a_merge_conflict_is_refused() {
        // one: the full shape git writes.
        let conflicted: RecordFile = RecordFile::new(
            "req-x-8cda.2",
            "<<<<<<< HEAD\nid: req-x-8cda.2\nminted: 2026-07-10T12:00:00Z\n=======\nid: req-x-8cda.2\nminted: 2026-07-10T13:00:00Z\n>>>>>>> right\n",
        );
        let refusal: String = Registry::read(&[conflicted])
            .err()
            .map(|error: ReqError| error.to_string())
            .unwrap_or_default();
        assert!(refusal.contains("req-x-8cda.2"), "{refusal}");
        assert!(refusal.contains("conflict"), "{refusal}");
        // many: a lone closing marker is still a conflict.
        let tail: RecordFile = RecordFile::new("req-x-8cda", "id: req-x-8cda\n>>>>>>> right\n");
        assert!(matches!(
            Registry::read(&[tail]),
            Err(ReqError::RegistryConflict { .. })
        ));
    }

    /// A record must hold the id it is named by, and that id must be an id.
    #[test]
    fn a_record_that_does_not_hold_its_own_id_is_refused() {
        // zero: an empty file.
        assert!(matches!(
            Registry::read(&[RecordFile::new("req-x-8cda", "")]),
            Err(ReqError::MalformedRecord { .. })
        ));
        // one: a record naming another id.
        assert!(matches!(
            Registry::read(&[RecordFile::new("req-x-8cda", "id: req-x-q11c\n")]),
            Err(ReqError::MalformedRecord { .. })
        ));
        // many: a file named by something that is not an id.
        assert!(matches!(
            Registry::read(&[RecordFile::new("notes", "id: notes\n")]),
            Err(ReqError::MalformedRecord { .. })
        ));
    }

    /// The live set is what the documents declare plus what the registry remembers.
    #[test]
    fn the_live_set_includes_every_retired_id() {
        // zero: nothing declared, nothing recorded.
        assert_eq!(
            live(&declared(&[]), &recording(&[])).ok(),
            Some(BTreeSet::new())
        );
        // one: an id recorded and no longer declared stays live.
        let retired: BTreeSet<Id> =
            live(&declared(&[]), &recording(&["req-x-8cda.3"])).expect("a live set");
        assert!(retired.contains(&id("req-x-8cda.3")));
        // many: declared and recorded ids together.
        let many: BTreeSet<Id> = live(
            &declared(&["req-x-8cda", "req-x-8cda.1"]),
            &recording(&["req-x-8cda", "req-x-8cda.1", "req-x-8cda.2"]),
        )
        .expect("a live set");
        assert_eq!(many.len(), 3);
    }

    /// A declared id the registry does not hold is a refusal naming it and its document.
    #[test]
    fn a_declared_id_with_no_record_is_refused() {
        // one: one recorded, one not.
        let refusal: String = live(
            &declared(&["req-x-8cda", "req-x-q11c"]),
            &recording(&["req-x-8cda"]),
        )
        .err()
        .map(|error: ReqError| error.to_string())
        .unwrap_or_default();
        assert!(refusal.contains("req-x-q11c"), "{refusal}");
        assert!(refusal.contains("a.req.md"), "{refusal}");
        assert!(!refusal.contains("req-x-8cda"), "{refusal}");
    }

    /// Adoption records exactly the declared ids the registry lacks.
    #[test]
    fn adoption_records_only_what_is_missing() {
        // zero: everything already recorded.
        assert_eq!(adopt(&declared(&["req-x-8cda"]), &recording(&["req-x-8cda"])).len(), 0);
        // one: one missing.
        let one: Vec<Record> = adopt(&declared(&["req-x-8cda"]), &recording(&[]));
        assert_eq!(
            one,
            vec![Record::new(id("req-x-8cda"), "a.req.md", Issued::BeforeRegistry)]
        );
        // many: two missing beside one recorded.
        assert_eq!(
            adopt(
                &declared(&["req-x-8cda", "req-x-8cda.1", "req-x-q11c"]),
                &recording(&["req-x-8cda"])
            )
            .len(),
            2
        );
    }
}
