//! The TOON emitter, written straight to the projection's rules.
//!
//! Spike A2 measured both candidate crates against the normative fixture: one drops the quotes
//! on `reason`, the other sorts keys alphabetically and reorders the fields inside a row.
//! Quoting here is **positional** — `reason` is always quoted, every other field never — which
//! is precisely the rule a general encoder will not follow, and precisely why it exists: no
//! reader has to infer a minimal-quoting rule to know what a field means.
//!
//! Ledger: R24, R26, R28, R29.

use crate::projection::{CriterionRow, ExemptRow, Projection, RequirementRow};

/// The projection format this emitter writes. A reader that does not know this value must
/// refuse the file rather than guess at it.
const FORMAT: u32 = 3;
/// The indent every table row carries.
const ROW: &str = "  ";

/// `value` as a quoted field: wrapped in `"`, with every inner `"` doubled.
fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

/// A table header: its name, its row count, and its field names.
fn header(name: &str, rows: usize, fields: &str) -> String {
    format!("{name}[{rows}]{{{fields}}}:\n")
}

/// One table: its header, then one line per row.
fn table<Row>(name: &str, fields: &str, rows: &[Row], line: impl Fn(&Row) -> String) -> String {
    let body: Vec<String> = rows
        .iter()
        .map(|row: &Row| format!("{ROW}{}\n", line(row)))
        .collect();
    format!("{}{}", header(name, rows.len(), fields), body.concat())
}

/// Emit `projection` as TOON.
pub(crate) fn emit(projection: &Projection) -> Vec<u8> {
    let requirements: String = table(
        "requirements",
        "id,kind,verification,claim,digest",
        &projection.requirements,
        |row: &RequirementRow| {
            format!(
                "{},{},{},{},{}",
                row.id, row.kind, row.verification, row.claim, row.digest
            )
        },
    );
    let criteria: String = table(
        "criteria",
        "id,requirement,digest",
        &projection.criteria,
        |row: &CriterionRow| format!("{},{},{}", row.id, row.requirement, row.digest),
    );
    let exempt: String = table(
        "criteria_exempt",
        "id,requirement,digest,reason",
        &projection.criteria_exempt,
        |row: &ExemptRow| {
            format!(
                "{},{},{},{}",
                row.id,
                row.requirement,
                row.digest,
                quoted(&row.reason)
            )
        },
    );
    format!("format: {FORMAT}\n{requirements}{criteria}{exempt}").into_bytes()
}
