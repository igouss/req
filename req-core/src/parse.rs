//! One document's text to one [`Document`] value, or the refusal that says why not.
//!
//! A requirement is an `##` heading. Its address is the code span in its first inline
//! position — anywhere else in the line, a code span is prose. Its criteria are the top-level
//! items of the first list under the `### Acceptance` heading that follows it.
//!
//! Ledger: R10, R11, R14, R15, R17, R23, R31.

use hashid::{Id, IdError, Prefix};

use crate::attributes::{self, Attributes};
use crate::document::{
    ClaimClass, CriterionSlot, Document, MintedCriterion, MintedRequirement, RequirementKind,
    RequirementSlot, UnmintedCriterion, UnmintedRequirement, Verification,
};
use crate::error::ReqError;
use crate::outline::{outline, FirstInline, Node};
use crate::source::SourceDoc;

/// The heading that opens a requirement's acceptance list.
const ACCEPTANCE: &str = "Acceptance";
/// How deep below its requirement a criterion's id sits.
const CRITERION_DEPTH: usize = 1;

/// A requirement under construction: its heading has been read, its criteria have not.
struct Pending {
    /// Its id, once the leading code span has been parsed.
    id: Option<Id>,
    /// The heading's plain text.
    title: String,
    /// What the heading says: its plain text after the id, or all of it when there is none.
    statement: String,
    /// Where the heading's text begins.
    at: usize,
    /// What kind of specification construct it declares.
    kind: RequirementKind,
    /// How it is verified.
    verification: Verification,
    /// Its epistemic claim class.
    claim: ClaimClass,
    /// The criteria read so far, in source order.
    criteria: Vec<CriterionSlot>,
}

/// Parse the id a code span claims to be.
fn id_of(text: &str, path: &str) -> Result<Id, ReqError> {
    Id::parse(text).map_err(|error: IdError| ReqError::MalformedId {
        path: path.to_owned(),
        text: text.to_owned(),
        reason: error.to_string(),
    })
}

/// What a heading or an item says: its plain text past the code span that addresses it.
///
/// The outline unwraps code spans into the text, so an addressed construct's text begins with
/// its own id. The statement is everything after it; the id is the address, not the claim.
fn statement_of<'text>(first: &FirstInline, text: &'text str) -> &'text str {
    first
        .code
        .as_deref()
        .and_then(|span: &str| text.get(span.len()..))
        .unwrap_or(text)
}

/// Read a requirement heading into a [`Pending`].
fn open_requirement(
    source: &str,
    path: &str,
    end: usize,
    first: &FirstInline,
    text: &str,
) -> Result<Pending, ReqError> {
    let id: Option<Id> = first
        .code
        .as_deref()
        .map(|span: &str| id_of(span, path))
        .transpose()?;
    let named: String = id
        .as_ref()
        .map_or_else(|| text.to_owned(), ToString::to_string);
    if id.as_ref().is_some_and(|value: &Id| value.depth() != 0) {
        return Err(ReqError::MalformedId {
            path: path.to_owned(),
            text: named,
            reason: "a requirement id carries no child path".to_owned(),
        });
    }
    let declared: Attributes = attributes::read(source, end, path)?;
    let kind: RequirementKind = attributes::kind_of(&declared, path)?;
    let verification: Verification = attributes::verification_of(&declared, path, &named)?;
    let claim: ClaimClass = attributes::claim_of(&declared, path)?;
    Ok(Pending {
        id,
        title: text.to_owned(),
        statement: statement_of(first, text).to_owned(),
        at: first.at,
        kind,
        verification,
        claim,
        criteria: Vec::new(),
    })
}

/// Read one acceptance item into the requirement it sits under.
fn add_criterion(
    requirement: &mut Pending,
    path: &str,
    first: &FirstInline,
    text: &str,
) -> Result<(), ReqError> {
    let Some(span) = first.code.as_deref() else {
        requirement
            .criteria
            .push(CriterionSlot::Unminted(UnmintedCriterion::new(
                first.at, text,
            )));
        return Ok(());
    };
    let id: Id = id_of(span, path)?;
    if id.depth() != CRITERION_DEPTH {
        return Err(ReqError::CriterionDepth {
            path: path.to_owned(),
            criterion: id.to_string(),
            depth: id.depth(),
        });
    }
    let parent: Id = id
        .parent()
        .ok_or_else(|| ReqError::CriterionDepth {
            path: path.to_owned(),
            criterion: id.to_string(),
            depth: id.depth(),
        })?;
    let Some(ref enclosing) = requirement.id else {
        return Err(ReqError::OrphanCriterion {
            path: path.to_owned(),
            criterion: id.to_string(),
            requirement: requirement.title.clone(),
        });
    };
    if &parent != enclosing {
        return Err(ReqError::WrongParent {
            path: path.to_owned(),
            criterion: id.to_string(),
            parent: parent.to_string(),
            requirement: enclosing.to_string(),
        });
    }
    requirement
        .criteria
        .push(CriterionSlot::Minted(MintedCriterion::new(
            id,
            statement_of(first, text),
        )));
    Ok(())
}

/// Turn a finished [`Pending`] into the slot the document holds.
///
/// An unaddressed requirement's criteria are unaddressed by construction: a criterion under it
/// that carried an id was already refused as an orphan.
fn close_requirement(pending: Pending) -> RequirementSlot {
    if let Some(id) = pending.id {
        return RequirementSlot::Minted(MintedRequirement::new(
            id,
            pending.statement,
            pending.kind,
            pending.verification,
            pending.claim,
            pending.criteria,
        ));
    }
    let criteria: Vec<UnmintedCriterion> = pending
        .criteria
        .into_iter()
        .filter_map(|slot: CriterionSlot| match slot {
            CriterionSlot::Unminted(criterion) => Some(criterion),
            CriterionSlot::Minted(_) => None,
        })
        .collect();
    RequirementSlot::Unminted(UnmintedRequirement::new(
        pending.title,
        pending.at,
        pending.kind,
        pending.verification,
        pending.claim,
        criteria,
    ))
}

/// The state the node walk carries between nodes.
#[derive(Default)]
struct Walk {
    /// The requirement currently open, if any.
    open: Option<Pending>,
    /// Has an `### Acceptance` heading been seen for the open requirement?
    under_acceptance: bool,
    /// How many lists are currently open.
    list_depth: usize,
    /// The depth at which the acceptance list's own items sit.
    acceptance_depth: Option<usize>,
    /// The requirements closed so far, in source order.
    closed: Vec<RequirementSlot>,
}

impl Walk {
    /// Close the open requirement, if there is one.
    fn close(&mut self) {
        if let Some(pending) = self.open.take() {
            self.closed.push(close_requirement(pending));
        }
    }

    /// How the open requirement is named in a refusal.
    fn open_label(&self) -> String {
        self.open.as_ref().map_or_else(String::new, |pending: &Pending| {
            pending
                .id
                .as_ref()
                .map_or_else(|| pending.title.clone(), ToString::to_string)
        })
    }
}

/// Parse one source document.
///
/// # Errors
///
/// Any [`ReqError`] the document's own text earns: a bad prefix, a malformed id, a criterion
/// under the wrong parent, an ordered acceptance list, an unreadable attribute block.
pub fn document(source: &SourceDoc) -> Result<Document, ReqError> {
    let path: &str = source.path();
    let text_of: &str = source.text();
    let nodes: Vec<Node> = outline(text_of);
    let body: String = nodes
        .iter()
        .find_map(|node: &Node| match *node {
            Node::Frontmatter(ref frontmatter) => Some(frontmatter.clone()),
            _ => None,
        })
        .unwrap_or_default();
    let prefix: Prefix = crate::frontmatter::prefix_of(&body, path)?;

    let mut walk: Walk = Walk::default();
    for node in &nodes {
        match *node {
            Node::Heading {
                level: 2,
                end,
                ref first,
                ref text,
            } => {
                walk.close();
                walk.under_acceptance = false;
                walk.acceptance_depth = None;
                walk.open = first
                    .as_ref()
                    .map(|inline: &FirstInline| open_requirement(text_of, path, end, inline, text))
                    .transpose()?;
            }
            Node::Heading { level, ref text, .. } => {
                walk.under_acceptance =
                    level == 3 && text.trim() == ACCEPTANCE && walk.open.is_some();
            }
            Node::ListStart { ordered } => {
                walk.list_depth += 1;
                if walk.under_acceptance && walk.acceptance_depth.is_none() {
                    if ordered {
                        return Err(ReqError::OrderedAcceptanceList {
                            path: path.to_owned(),
                            requirement: walk.open_label(),
                        });
                    }
                    walk.acceptance_depth = Some(walk.list_depth);
                }
            }
            Node::ListEnd => {
                if walk.acceptance_depth == Some(walk.list_depth) {
                    walk.acceptance_depth = None;
                    walk.under_acceptance = false;
                }
                walk.list_depth = walk.list_depth.saturating_sub(1);
            }
            Node::Item {
                first: Some(ref first),
                ref text,
            } if walk.acceptance_depth == Some(walk.list_depth) => {
                if let Some(ref mut pending) = walk.open {
                    add_criterion(pending, path, first, text)?;
                }
            }
            Node::Item { .. } | Node::Frontmatter(_) => {}
        }
    }
    walk.close();

    Ok(Document::new(
        path,
        text_of,
        prefix,
        source.is_matched(),
        walk.closed,
    ))
}
