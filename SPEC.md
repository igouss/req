# SPEC — req (v1, smallest useful)

Authoritative specification for an implementing agent. **What, not how** — you are expected to
choose the implementation. Where this file and `../specs/CONVENTIONS.md` conflict, this file
wins.

---

## WHY THIS EXISTS — read before narrowing it

Measured over `~/code/tools` on 2026-08-04: across the three shipped tools carrying an
authoritative SPEC there are **~41 acceptance obligations, of which 7 are addressable.**
`contract-manifest` numbers its acceptance items 1–7; `schema-regime-check` and
`tolerant-reader-audit` write theirs as one run-on prose paragraph each.

Where addresses existed, the author cited **7 of 7 by hand, with no tool.** Where they did not,
**0 of ~34** — not from negligence, but because *nothing can cite what has no name.*

So this tool does not check anything. It **mints addresses** and **projects them into a
machine-readable file**. The checking is a separate tool (`../binding-contract`). Build the
addressing first; a gate over an unaddressed corpus certifies almost nothing.

Three earlier attempts specified far more than this and were rejected on ~200 adversarial
findings — none of which touched the arithmetic, all of which touched suppression, adoption,
floors, and rules about prose. `../binding-contract/evidence/` holds the measurements. **Do not
re-add what is in NON-GOALS.**

## MODES — exactly four

- **`req init`** (also spelled `req --init`) — create the id registry if there is none, and
  record every id the documents already declare. Never removes a record; a second run records
  nothing and rewrites nothing. Takes no glob: it always records the full set.
- **`req mint [<glob>]`** — assign ids to requirements and criteria that have none, editing
  documents in place. **Never overwrites an existing id.** Prints what it minted.
- **`req generate [<glob>] --out <path>`** — write the projection. Deterministic and
  byte-stable: two consecutive runs produce identical bytes.
- **`req check [<glob>] --out <path>`** — regenerate in memory and byte-compare against the
  committed file. Exit 1 with a unified diff on drift.

Default glob: `**/*.req.md` under the invocation directory. No `--root`, no upward search.

## THE ID REGISTRY

Agents mint in separate workspaces (branches, worktrees) and merge to main. The documents alone
cannot make that safe: they forget an id whose construct was deleted, and they cannot see an id
issued on another branch. So every id ever issued is recorded in a registry, committed with the
documents. See `docs/adr/0001-persisted-id-registry.md`.

- **Location.** `.req/ids/` under the invocation directory. Fixed, for the reason there is no
  `--root`.
- **One file per id**, named by the id, holding exactly:

  ```
  id: req-x-8cda.2
  document: a.req.md
  minted: 2026-07-10T12:34:56.789012345Z
  ```

  `minted` is the instant `mint` issued it, to the nanosecond, or `before-registry` for an id
  `init` adopted from a document. A record is written once and never rewritten.
- **Merging.** Distinct ids are distinct files, so two branches that issue different ids merge
  with no conflict. Two branches that issue the same id write two different files at one path
  (the instants differ), so git reports an add/add conflict on that record. Two branches that
  both adopt the same pre-existing id write identical bytes and merge cleanly.
- **Audit before acting.** `mint` and `check` read the registry first and refuse (exit 2):
  with no registry; when a record holds merge-conflict markers; when a record does not hold the
  id it is named by; when a document declares an id the registry does not record. `mint` issues
  nothing until the collection is sound — the operator resolves the duplicate first.
- **Retired ids stay retired.** Uniqueness and child numbering are decided against the
  documents **and** the registry: a criterion deleted from its document keeps its number.
- `generate` does not read the registry. The projection is the documents' set, and nothing from
  the registry is projected.

## THE DOCUMENT

A `.req.md` file. See `fixtures/order-intake.req.md`, which is normative — an implementation
must parse it and produce `fixtures/requirements.toon` byte-for-byte.

- **Header.** YAML frontmatter carrying `prefix:`, which must be accepted by
  `hashid::Prefix::parse`. A prefix containing `.` is exit 2: `.` separates the hierarchy.
- **A requirement** is an `##` heading. Its first inline element is a code span holding its id;
  a heading whose first element is not a code span is **unminted** and `mint` assigns one.
- **Attributes** are `key: value` lines immediately under the heading. Closed set:
  - `kind:` — `requirement` (default), `invariant`, `property`, or `decision`.
  - `verification:` — `test` (default) or `exempt`.
  - `verification-reason:` — **required and non-empty** when `verification: exempt`; forbidden
    otherwise.
  - `claim:` — `none` (default), `benchmark`, `slo`, `statistical`, `bounded_model`, `proof`, or
    `invariant`.
- **Prose** between the attributes and `### Acceptance` is elaboration. It is never projected.
- **A statement** is what a requirement or a criterion says: the plain text of the `##`
  heading, or of the acceptance item, after its id. Plain text is the text runs with the
  markup dropped — emphasis markers, the backticks of a code span, the target of a link. An
  item's statement is everything written inside the item, a nested list included. The
  projection carries a digest of each statement and never the statement.
- **`### Acceptance`** opens an unordered list. Each item's first inline element is a code span
  holding the criterion's **full absolute id** — parent id plus one child segment. Relative
  markers are forbidden: the cited string must be literally present in the source, greppable.
  An item with no leading code span is unminted and `mint` assigns the next child number.
- An **ordered list** under `### Acceptance` is exit 2. An ordinal renumbers on insert and the
  number here is part of an id. Say that in the error.

## IDS

Use the `hashid` crate at `../hashid` (already built; read its README and features).

- **Mint once. Never re-mint.** Make it unrepresentable rather than forbidden: the mint
  operation accepts only a requirement carrying no id. This is the load-bearing rule — an id
  is **not recomputable from its text** (the seed is title + description + creator + timestamp
  + nonce), so a regenerated document would change every id and dangle every citation at once.
- Uniqueness is decided against **every id in the full default document set and every id the
  registry records**, never against a narrowed glob. A narrowed `mint` that builds its registry from matched files only can issue
  an id already live elsewhere.
- Criterion ids use `hashid`'s native `child_path`: parent id, `.`, next unused integer.
  **Numbers are never reused** — a retired `.3` stays retired and the next criterion takes `.4`,
  whether `.3` is still in the document or only in the registry.
- Two requirements sharing an id is exit 2. A criterion whose `Id::parent()` is not its
  enclosing requirement is exit 2 — position and id are one authority with a checked redundancy.

## THE PROJECTION

TOON. `fixtures/requirements.toon` is normative.

```
format: 3
requirements[2]{id,kind,verification,claim,digest}:
  req-order-8cda,requirement,test,none,f57d4fa9a8eed582
  req-order-q11c,requirement,exempt,none,7a146bf033bbecf5
criteria[2]{id,requirement,digest}:
  req-order-8cda.1,req-order-8cda,f4d0fbd0769c0b12
  req-order-8cda.2,req-order-8cda,3cae1a23af45c57c
criteria_exempt[1]{id,requirement,digest,reason}:
  req-order-q11c.1,req-order-q11c,70d93a7b2e1b310a,"asserted by the quarterly retention audit; no test can wait seven years"
```

- `format: 3` is the first line. A consumer reading an unrecognised value must refuse.
  Format 2 omitted `kind` and `claim`; Format 1 also omitted `digest`.
- **`digest` is the fingerprint of the row's statement.** Collapse every run of whitespace in
  the statement to one space, trim both ends, take SHA-256 of the UTF-8 bytes, and write the
  first eight bytes as sixteen lowercase hex characters. A reworded statement moves its own
  digest and no other byte; re-wrapping it, marking a word for emphasis, or rewriting the
  elaboration moves nothing. The id says *which* obligation; the digest says *which wording*
  of it a reader last saw. See `docs/adr/0002-statement-digest.md`.
- **Row order is derived from the ids alone**, ascending by `hashid`'s ordering
  (prefix, then hash, then child path numerically — so `.2` precedes `.10`). Never document
  order. An implementation must produce the order from a sort, not from the parse.
- `[N]` markers must equal the row count. A consumer must verify this.
- **`criteria` holds the required set. `criteria_exempt` holds declared-but-not-required.** A
  criterion is exempt iff its requirement is. Both tables are always emitted, `[0]` when empty.
- **Quoting is positional, not conditional.** `reason` is free text and is **always** quoted
  with `"`, inner `"` doubled, newlines rejected at parse. Every other field is a token (an id,
  a closed-set word or a digest) and is **never** quoted. `reason` is the last field of its
  row, so every field before it can be split on `,`. This removes any dependence on a
  minimal-quoting rule an implementation would have to infer.
- No timestamps, no paths, no titles, no counts. Nothing that changes when elaboration
  changes. *Amended 2026-12-21 by the operator:* this line read "when prose changes". A
  statement is prose too, and a projection blind to it stayed green when a criterion was
  edited to mean the opposite. The digest is the one thing that follows a statement.

## EXIT CODES

`0` clean · `1` findings (drift) · `2` tool error. Findings and errors to stderr; the verdict
line and any `--format json` to stdout. **A crash must never read as clean.**

Exit 2 is reserved for *"no conforming projection can be written"*: an unparseable document, a
duplicate id, a malformed id, a criterion under the wrong parent, depth ≥ 2, an ordered
acceptance list, a `.` in the prefix, an exempt requirement with no reason, a non-exempt
requirement carrying one, `hashid` returning `Exhausted`, or — for `mint` and `check` — a
missing registry, a registry record holding an unresolved merge conflict, a malformed record,
or a declared id the registry does not record.

## ARCHITECTURE

Per `../specs/CONVENTIONS.md`. Functional core, thin shell: parsing, minting arithmetic,
ordering and TOON emission are pure functions over values; the shell does file reads, in-place
edits and writes. `#![forbid(unsafe_code)]`, stable Rust, dual MIT/Apache, explicit type
annotations including on lambda parameters.

**Write safety.** `mint` edits the operator's source files in place, in an environment where
agent swarms run. A multi-document mint is all-or-nothing: compute every edit, then write.
A partial mint that leaves half a document minted is a defect.

## ACCEPTANCE

Addressable, because this document is the thing it is specifying.

- `req.acc.mint.assigns_only_to_unminted` — a document with one minted and one unminted
  requirement: the minted id is byte-identical after the run, the unminted one has an id.
- `req.acc.mint.refuses_to_overwrite` — the mint operation cannot be called with an
  id-bearing requirement. Demonstrate at the **type level**, not by a runtime check.
- `req.acc.mint.registry_is_the_full_set` — minting under a narrowed glob never issues an id
  live in an unmatched document.
- `req.acc.mint.child_numbers_are_not_reused` — a document with `.1` and `.3` present and one
  unminted criterion yields `.4`.
- `req.acc.mint.is_all_or_nothing` — a document set where the second document is unparseable
  leaves the **first byte-unchanged** and exits 2.
- `req.acc.generate.matches_fixture` — `fixtures/order-intake.req.md` produces
  `fixtures/requirements.toon` byte-for-byte.
- `req.acc.generate.is_byte_stable` — two consecutive runs are byte-identical.
- `req.acc.generate.order_is_derived` — shuffling requirement order in the source produces an
  identical projection.
- `req.acc.generate.reason_is_always_quoted` — a reason with no special character is still
  quoted; one containing a comma and a `"` round-trips with the `"` doubled.
- `req.acc.generate.empty_tables_are_emitted` — a document with no exempt requirement still
  emits `criteria_exempt[0]{id,requirement,digest,reason}:`.
- `req.acc.generate.digest_follows_the_statement` — two documents that differ in the wording
  of one requirement or one criterion produce projections that differ in that row's digest
  and in no other byte.
- `req.acc.generate.digest_ignores_layout` — re-wrapping a statement, marking a word in it
  for emphasis, or rewriting the elaboration produces an identical projection.
- `req.acc.check.detects_drift` — mutating one id in the committed projection exits 1 with a
  diff naming it.
- `req.acc.check.detects_reworded_statement` — a criterion reworded after the projection was
  committed exits 1 with a diff showing its id with the old digest and the new one.
- `req.acc.check.missing_projection_is_error` — exit 2, never a silent first run.
- `req.acc.init.creates_registry` — `init` in a workspace with no registry creates
  `.req/ids/` and records every id the documents declare, editing no document.
- `req.acc.init.is_idempotent` — a second `init` records nothing and rewrites no record,
  including one for an id no document declares any more.
- `req.acc.registry.required` — `mint` and `check` with no registry exit 2 naming `req init`,
  and write nothing.
- `req.acc.mint.records_every_id` — every id a `mint` issues has its record after the run.
- `req.acc.mint.retired_ids_stay_retired` — a criterion number only the registry remembers is
  never issued again.
- `req.acc.refuse.unrecorded_id` — a document id the registry does not record: `mint` and
  `check` exit 2 naming the id and its document, and `mint` writes nothing.
- `req.acc.refuse.registry_conflict` — a record holding merge-conflict markers: exit 2 naming
  the id, before anything is written.
- `req.acc.merge.distinct_ids_merge_cleanly` — two branches minting different ids merge with
  no git conflict, and the merged tree checks clean.
- `req.acc.merge.same_id_conflicts` — two branches minting the same id conflict on that id's
  record, and `req` refuses until the conflict is resolved.
- `req.acc.refuse.duplicate_id` · `req.acc.refuse.wrong_parent` ·
  `req.acc.refuse.ordered_acceptance_list` · `req.acc.refuse.exempt_without_reason` ·
  `req.acc.refuse.dot_in_prefix` — each exit 2 naming the offending construct and its location.

Testing: `features/*.feature` (cucumber 0.21) from one `#[tokio::test]` with `.fail_on_skipped()`,
plus external behavioral and property tests under `tests/` using whichever testing approach fits
each invariant (no forced colocated unit-test or `zero/one/many` label format).

**Tag every scenario with the acceptance id it covers** (`@req.acc.mint.refuses_to_overwrite`).
That tag is the citation `../binding-contract` reads. Writing this spec without them would
reproduce the defect the tool exists to remove.

## NON-GOALS — measured and rejected, or deliberately deferred

Each names its extension point. **Do not build these.**

- **No lint of any kind.** Content rules do not gate: three independent attempts produced three
  negatives (`../binding-contract/evidence/`). Weak-word detection **false-reds this author's
  own corpus** on `normally`; four "content" rules reduce to token-counting and are defeated by
  wrapping one noun in backticks. Extension point: a separate advisory tool emitting a located
  list, never an exit code.
- **No monotonicity check.** `id-set-regression` plus a derived floor was specified and
  defeated two ways: the floor **shrinks to agree with a truncated corpus**, and
  `rm requirements.toon && req init` resets the baseline. Extension point: a version-control
  read, once someone proves it works under a shallow CI checkout — all six workflows in this
  tree use `actions/checkout@v4` with no `fetch-depth`. *Amended 2026-11-08 by the operator:*
  `init` now exists, but it creates the id registry, not a floor. Deleting the registry and
  re-running `init` still forgets retired ids — the same reset class — and `req` cannot see it
  without a git read; the deletion is visible in review as a removed `.req/ids/` file.
- **No suppression beyond `verification: exempt`.** No baseline, no `allow:`, no waiver file, no
  `--update-*`. One channel, and it is the one SFF-08/09 mandate. It reopens exactly one attack
  — the author writes their own pardon — which is unavoidable and cheapest, because the count
  and location stay checkable even though the reason does not. Two rules for validating reason
  strings were measured and both failed.
- **No `emit-rust`, no enum, no `linkme`.** A distributed slice collects only within one binary;
  this house spreads citations across several test binaries and `.feature` files that link
  nothing. Extension point: the dangling half is a real compile-time win if someone solves the
  unbound half honestly.
- **No git reads, no `files(R)`, no change-locality, no commit trailers.**
- **No gate on a digest, and no record of a reviewed one.** `req` writes the digest and
  compares bytes; it keeps no list of accepted digests and no `--update`. A reworded
  statement is ordinary drift: regenerate, commit, and the changed token is in the review.
  Deciding that a binding is suspect because its digest moved is `../binding-contract`'s job.
- **No rendering, prioritisation, approval workflow, versioning, renumbering, deeper nesting,
  or reading `../specs/*.SPEC.md`.** *Amended 2026-12-21:* the statement digest is not a
  version. Nothing counts revisions, and an id never carries one. *Amended 2026-11-08:* merging is in scope only as far as
  the registry's layout makes git's own merge detect a duplicate id; `req` runs no merge.
- **No checking.** `req` never reports a binding. That is `trace-audit`'s job, and
  `../binding-contract/skills/binding-audit` does it today.

## WHAT A GREEN RUN CERTIFIES

Exactly this: **every requirement and criterion in the matched documents has a unique, stable,
resolvable address, and the committed projection is that set.** For `check`, also: every id
the documents declare is recorded in the id registry, and the registry holds no unresolved
merge conflict.

It does **not** certify that the requirements are good, that they are complete, that anything
implements them, or that any test covers them. It cannot see a requirement nobody wrote down.
Say all of that in the README, in those words.

The digest adds one fact and no judgement: the committed projection names the wording of each
statement as it stands in the documents. It says that a statement changed. It does not say
whether the change matters, or whether the tests that cite the id still hold.
