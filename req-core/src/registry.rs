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
