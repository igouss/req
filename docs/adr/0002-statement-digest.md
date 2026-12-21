# ADR 0002 — a digest of each statement in the projection

Status: accepted, 2026-12-21.

## Weakest part at the time

The projection carried ids and nothing that followed what an id names. SPEC said so on
purpose: "Nothing that changes when prose changes." Measured on the normative fixture: change
`req-order-8cda.2` from "is rejected" to "is accepted", run `req check`, and it exits 0. The id
is stable, every test that cites it is still bound, and nothing anywhere is red. The
obligation changed under its address and no tool could see it.

## Forces in conflict

- A change of wording must be visible to a reviewer and to the tool that reads bindings.
- Elaboration must stay free: rewriting the prose under a requirement must not move a byte
  (`req.acc.generate.is_byte_stable`, the fixture's own sentence about it).
- NON-GOALS forbid a lint, a baseline, a waiver file and any `--update-*`. A check that
  compared a statement against a stored copy would need exactly such a store.
- NON-GOALS forbid versioning. Nothing may count revisions or put one in an id.
- The projection is byte-stable and a consumer in any language must be able to read it.

## Move

One more token per row: `digest`, the first eight bytes of SHA-256 over the statement with its
whitespace collapsed, as sixteen lowercase hex characters. The statement is the plain text of
the heading or the acceptance item after its id. `format` becomes `2`.

- No new gate and no store. `check` already compares bytes, so a reworded statement is
  ordinary drift: exit 1 until the projection is regenerated and committed, and then the
  changed token is a one-line diff in the review. The citation side decides what a moved
  digest means; `req` does not.
- The digest is over the statement only. The elaboration, the attribute block, the file path
  and the layout of the line do not reach it.
- Markup does not reach it either. The outline already reduces a heading or an item to its
  text runs, so adding emphasis or a code span changes nothing.
- `reason` stays the last field of its row. Every field before it is a token and splits on
  a comma; the one quoted field is whatever follows.
- The rule is short enough to restate in another language, and the unit tests pin it to the
  standard SHA-256 vectors. The digests in `features/` and `fixtures/requirements.toon` were
  computed by a separate script, not copied from the tool's output.

## What it preserves

Ids, the registry, mint-once and all-or-nothing minting are untouched. Row order is still
derived from the ids alone. `generate` still does not read the registry. Both empty tables
are still emitted. There is still one suppression channel, `verification: exempt`.

## Assumptions (trusted boundary)

- Sixty-four bits are enough. The digest only has to differ between two wordings of one
  statement; it is never used as an identity, and it is never compared across ids.
- A consumer of format 1 refuses format 2, as SPEC already requires of an unrecognised value.
  `../binding-contract` has to learn format 2 before it reads a projection written by this
  version.

## What would reverse it

- If digests churn on edits nobody considers a change of meaning (a fixed typo, a comma), and
  the noise in review costs more than the changes it catches, drop the column and go back to
  format 1's shape under a new format number.
- If the citation side needs to pin a wording, that belongs in the citation
  (`@id` plus the digest it was written against), not in a store kept by `req`.

## Operator decision

2026-12-21, verbatim:

> add the digest of the normative line to the projection

This approves: the `digest` column in all three tables; amending SPEC.md THE DOCUMENT, THE
PROJECTION, ACCEPTANCE, NON-GOALS and WHAT A GREEN RUN CERTIFIES; regenerating
`fixtures/requirements.toon`; raising the acceptance-id count pinned in `tests/standards.rs`
from 26 to 29.

**Flagged assumptions, not decided by the operator.** Reverse by operator decision only.

- `format: 2`, not a silent change to format 1.
- SHA-256 truncated to sixteen hex characters.
- `digest` sits before `reason` in `criteria_exempt`, and last in the other two tables.
- A criterion's statement is the whole item, a nested list included. Leaving part of an item
  out of the digest would hide a change; including it costs at most one diff line.
- A requirement's statement is everything after the id, so the `—` that separates id from
  title in the fixture is part of it. Removing the dash moves the digest.
- The outline now puts a space between the blocks of one item (a second paragraph, a nested
  item). Before, `first` followed by a nested `nested` read as `firstnested`. That text was
  used only to name an unminted criterion in a refusal.
