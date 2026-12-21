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
const FORMAT: u32 = 2;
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
        "id,verification,digest",
        &projection.requirements,
        |row: &RequirementRow| format!("{},{},{}", row.id, row.verification, row.digest),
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

#[cfg(test)]
mod tests {
    #![allow(
        clippy::expect_used,
        reason = "test code — a terse panic on a broken invariant beats Result plumbing"
    )]

    use super::{emit, quoted};
    use crate::document::Document;
    use crate::parse;
    use crate::projection::{project, Projection};
    use crate::source::SourceDoc;

    /// The TOON of `body`, projected under the `req-x` namespace.
    fn toon(body: &str) -> String {
        let document: Document = parse::document(&SourceDoc::matched(
            "a.req.md",
            format!("---\nprefix: req-x\n---\n\n{body}"),
        ))
        .expect("a parseable document");
        let projection: Projection =
            project(std::slice::from_ref(&document)).expect("a projection");
        String::from_utf8(emit(&projection)).expect("utf-8")
    }

    /// R24, R26, R27 — the format line is first, and all three tables are always emitted with
    /// a count that equals their rows.
    #[test]
    fn every_table_is_emitted_with_its_row_count() {
        // zero: nothing at all still writes three empty tables.
        assert_eq!(
            toon("# A title\n"),
            "format: 2\nrequirements[0]{id,verification,digest}:\ncriteria[0]{id,requirement,digest}:\ncriteria_exempt[0]{id,requirement,digest,reason}:\n"
        );
        // one: a single requirement row.
        assert_eq!(
            toon("## `req-x-8cda` A requirement\n"),
            "format: 2\nrequirements[1]{id,verification,digest}:\n  req-x-8cda,test,b277e79ed07d8137\ncriteria[0]{id,requirement,digest}:\ncriteria_exempt[0]{id,requirement,digest,reason}:\n"
        );
        // many: two criteria under it, counted as two.
        assert_eq!(
            toon("## `req-x-8cda` A requirement\n\n### Acceptance\n\n- `req-x-8cda.1` One.\n- `req-x-8cda.2` Two.\n"),
            "format: 2\nrequirements[1]{id,verification,digest}:\n  req-x-8cda,test,b277e79ed07d8137\ncriteria[2]{id,requirement,digest}:\n  req-x-8cda.1,req-x-8cda,70277bfc409b5021\n  req-x-8cda.2,req-x-8cda,1eb32d1ee4458814\ncriteria_exempt[0]{id,requirement,digest,reason}:\n"
        );
    }

    /// R28 — quoting is positional. A reason is quoted because of the column it sits in, never
    /// because of what it holds.
    #[test]
    fn a_reason_is_quoted_because_of_where_it_sits() {
        // one: a reason with nothing special in it is still quoted.
        assert!(toon(
            "## `req-x-q11c` A requirement\nverification: exempt\nverification-reason: audited\n\n### Acceptance\n\n- `req-x-q11c.1` One.\n"
        )
        .contains("req-x-q11c.1,req-x-q11c,70277bfc409b5021,\"audited\""));
    }

    /// R28 — an inner quote is doubled, not escaped, and a comma needs no special handling
    /// once the field is quoted.
    #[test]
    fn an_inner_quote_is_doubled() {
        // zero: nothing to double.
        assert_eq!(quoted("audited"), "\"audited\"");
        // one: a single inner quote.
        assert_eq!(quoted("the \"quarterly\" audit"), "\"the \"\"quarterly\"\" audit\"");
        // many: a comma alongside two quotes.
        assert_eq!(quoted("a, \"b\""), "\"a, \"\"b\"\"\"");
    }
}
