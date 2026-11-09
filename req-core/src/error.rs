//! The exit-2 taxonomy: every way a conforming projection can fail to exist.
//!
//! Exit 2 is reserved for "no conforming projection can be written". Each variant names the
//! offending construct **and** where it is, because a refusal a reader cannot locate is a
//! refusal they will route around.
//!
//! Ledger: R31.

use hashid::IdError;
use thiserror::Error;

/// Why no conforming projection can be written.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ReqError {
    /// The frontmatter carries no `prefix:` key, so no id in the document has a namespace.
    #[error("{path}: the frontmatter carries no `prefix:` key")]
    MissingPrefix {
        /// The document that lacks the key.
        path: String,
    },

    /// The prefix contains `.`, which `hashid` accepts and which would silently split an id
    /// from its child path. `req` refuses it on its own account (Spike A3).
    #[error(
        "{path}: prefix `{prefix}` contains `.`, and a `.` is what separates a criterion \
         from its requirement"
    )]
    DottedPrefix {
        /// The document that declares it.
        path: String,
        /// The offending prefix, verbatim.
        prefix: String,
    },

    /// `hashid::Prefix::parse` refused the declared prefix.
    #[error("{path}: prefix `{prefix}` is not a usable id prefix: {reason}")]
    UnparseablePrefix {
        /// The document that declares it.
        path: String,
        /// The offending prefix, verbatim.
        prefix: String,
        /// What `hashid` said about it.
        reason: String,
    },

    /// A leading code span claims to be an id and is not one.
    #[error("{path}: `{text}` is not a well-formed id: {reason}")]
    MalformedId {
        /// The document it sits in.
        path: String,
        /// The offending text, verbatim.
        text: String,
        /// Which rule it broke.
        reason: String,
    },

    /// Two constructs claim the same id. Whichever one a citation meant, it now resolves to
    /// the wrong thing half the time.
    #[error("duplicate id `{id}`: declared in {first}, and again in {second}")]
    DuplicateId {
        /// The id both constructs claim.
        id: String,
        /// Where it was seen first.
        first: String,
        /// Where it was seen again.
        second: String,
    },

    /// A criterion's id names a parent it is not written under. Position and id are one
    /// authority with a checked redundancy, and this is the check.
    #[error(
        "{path}: criterion `{criterion}` names parent `{parent}`, but it is written under \
         requirement `{requirement}`"
    )]
    WrongParent {
        /// The document it sits in.
        path: String,
        /// The criterion, as written.
        criterion: String,
        /// The parent its id names.
        parent: String,
        /// The requirement it is actually written under.
        requirement: String,
    },

    /// A criterion id is not exactly one level below its requirement.
    #[error(
        "{path}: criterion `{criterion}` is {depth} levels deep; a criterion is exactly one \
         level below its requirement"
    )]
    CriterionDepth {
        /// The document it sits in.
        path: String,
        /// The criterion, as written.
        criterion: String,
        /// How deep its child path actually goes.
        depth: usize,
    },

    /// A criterion carries an id while the requirement above it carries none, so the parent
    /// its id names does not exist yet.
    #[error(
        "{path}: criterion `{criterion}` carries an id, but the requirement above it \
         ({requirement}) carries none"
    )]
    OrphanCriterion {
        /// The document it sits in.
        path: String,
        /// The criterion, as written.
        criterion: String,
        /// The heading text of the unaddressed requirement above it.
        requirement: String,
    },

    /// The acceptance list is ordered. An ordinal renumbers when an item is inserted, and the
    /// number is part of the id — so every citation below the insertion point would dangle.
    #[error(
        "{path}: the acceptance list under `{requirement}` is ordered; an ordinal renumbers \
         when an item is inserted, and that number is part of the criterion's id"
    )]
    OrderedAcceptanceList {
        /// The document it sits in.
        path: String,
        /// The requirement whose acceptance list is ordered.
        requirement: String,
    },

    /// `verification: exempt` without a reason. The exemption channel exists to be read, and
    /// an unexplained exemption is a hole nobody can review.
    #[error(
        "{path}: requirement `{requirement}` is `verification: exempt` but carries no \
         non-empty `verification-reason:`"
    )]
    ExemptWithoutReason {
        /// The document it sits in.
        path: String,
        /// The requirement, by id or by title.
        requirement: String,
    },

    /// A `verification-reason:` on a requirement that is not exempt.
    #[error(
        "{path}: requirement `{requirement}` carries a `verification-reason:` but is not \
         `verification: exempt`"
    )]
    ReasonWithoutExemption {
        /// The document it sits in.
        path: String,
        /// The requirement, by id or by title.
        requirement: String,
    },

    /// A `verification:` value outside the closed set.
    #[error("{path}: `verification: {value}` is outside the closed set `test` and `exempt`")]
    UnknownVerification {
        /// The document it sits in.
        path: String,
        /// The offending value, verbatim.
        value: String,
    },

    /// An attribute key outside the closed set. A typo silently demoted to prose would move a
    /// requirement into the required set without anybody deciding to.
    #[error(
        "{path}: `{key}:` is not a requirement attribute; the keys are `verification` and \
         `verification-reason`"
    )]
    UnknownAttribute {
        /// The document it sits in.
        path: String,
        /// The offending key, verbatim.
        key: String,
    },

    /// A `verification-reason:` holding a newline. The emitter quotes a reason without
    /// escaping line breaks, so its precondition is stated here rather than assumed.
    #[error("{path}: the `verification-reason:` of `{requirement}` contains a line break")]
    ReasonHoldsNewline {
        /// The document it sits in.
        path: String,
        /// The requirement, by id or by title.
        requirement: String,
    },

    /// A requirement or criterion carries no id, so it has no address to project.
    #[error("{path}: `{construct}` carries no id; run `req mint` before projecting")]
    NotAddressed {
        /// The document it sits in.
        path: String,
        /// The construct, by title or by item text.
        construct: String,
    },

    /// A registry record holds an unresolved merge: two branches issued the same id.
    #[error(
        "the id registry holds an unresolved merge conflict on `{id}`: two branches issued \
         it. Keep the record of the branch whose construct keeps `{id}`, strip the id from the \
         other construct, and run `req mint` to give that one a fresh id"
    )]
    RegistryConflict {
        /// The id both branches issued.
        id: String,
    },

    /// A registry record that does not record the id it is named by.
    #[error("the id registry record `{record}` is malformed: {reason}")]
    MalformedRecord {
        /// The record's file name.
        record: String,
        /// What is wrong with it.
        reason: String,
    },

    /// A document declares an id the registry does not hold.
    #[error(
        "{path}: `{id}` is not in the id registry. If a merge lost its record, restore the \
         record; if the id was written by hand, run `req init` to record it"
    )]
    Unrecorded {
        /// The id.
        id: String,
        /// The document that declares it.
        path: String,
    },

    /// `hashid` could not mint. The ladder ran out rather than hand back a taken id.
    #[error("no id could be minted: {0}")]
    IdSpace(#[from] IdError),
}

#[cfg(test)]
mod tests {
    use super::ReqError;
    use hashid::IdError;

    /// R31 — an exhausted id space is a refusal that names its prefix, not a panic.
    #[test]
    fn an_exhausted_id_space_becomes_a_refusal_naming_the_prefix() {
        // one: the single foreign error the taxonomy absorbs.
        let refusal: ReqError = ReqError::from(IdError::Exhausted {
            prefix: "req-x".to_owned(),
            attempts: 4096,
        });
        assert!(format!("{refusal}").contains("req-x"));
    }

    /// Every refusal names the document it came from, because a refusal a reader cannot
    /// locate is a refusal they will route around.
    #[test]
    fn a_refusal_names_its_document() {
        // zero: no location to lose — the id-space refusal is the only pathless variant.
        // one: a single-document refusal.
        let dotted: ReqError = ReqError::DottedPrefix {
            path: "a.req.md".to_owned(),
            prefix: "req.x".to_owned(),
        };
        assert!(format!("{dotted}").contains("a.req.md"));
        assert!(format!("{dotted}").contains("req.x"));
        // many: a refusal spanning two documents names both.
        let duplicate: ReqError = ReqError::DuplicateId {
            id: "req-x-8cda".to_owned(),
            first: "a.req.md".to_owned(),
            second: "b.req.md".to_owned(),
        };
        let rendered: String = format!("{duplicate}");
        assert!(rendered.contains("a.req.md"));
        assert!(rendered.contains("b.req.md"));
        assert!(rendered.contains("req-x-8cda"));
    }
}
