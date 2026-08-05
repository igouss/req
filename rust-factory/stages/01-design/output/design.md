# Design — `req` v1 (mint / generate / check)

Frozen spec: `SPEC.md` at the worktree root. Base: the scaffolded two-crate workspace
(`req` shell + `req-core` domain) already in the tree. This design fills the scaffold; it
does not fight it.

Spike findings (`SPIKES.md`) are treated as measured constraints: splice-by-byte-offset
minting (A1), hand-rolled TOON emitter (A2), `req`-owned dot refusal (A3).

---

## 1. Requirement ledger

Every spec requirement and every acceptance criterion has a row. Stage 02 tests against
this table; stage 03 must fulfil every row. All rows are `host-test`: this tool is a pure
CLI over local files — nothing needs hardware, a live endpoint, or an operator's senses.
`R39` is proven at compile time (a `compile_fail` doctest is still a `cargo test`).

| Id | Source | Statement | ECB | Verify |
|----|--------|-----------|-----|--------|
| R1 | MODES/mint | `req mint [<glob>]` assigns ids to unminted requirements and criteria, editing documents in place | control | host-test |
| R2 | MODES/mint | mint never overwrites an existing id | entity | host-test |
| R3 | MODES/mint | mint prints what it minted | boundary | host-test |
| R4 | MODES/generate | `req generate [<glob>] --out <path>` writes the projection; deterministic and byte-stable across consecutive runs | control | host-test |
| R5 | MODES/check | `req check [<glob>] --out <path>` regenerates in memory, byte-compares against the committed file, exit 1 with a unified diff on drift | control | host-test |
| R6 | MODES/default-glob | default glob is `**/*.req.md` under the invocation directory; no `--root`, no upward search | boundary | host-test |
| R7 | DOC/fixture | `fixtures/order-intake.req.md` is normative: it must produce `fixtures/requirements.toon` byte-for-byte | control | host-test |
| R8 | DOC/frontmatter | YAML frontmatter carries `prefix:`, which must be accepted by `hashid::Prefix::parse` | entity | host-test |
| R9 | DOC/frontmatter | a prefix containing `.` is exit 2 — a check `req` carries itself (Spike A3: `Prefix::parse` accepts a dot) | entity | host-test |
| R10 | DOC/requirement | a requirement is an `##` heading; its first inline element is a code span holding its id; a heading without one is unminted | entity | host-test |
| R11 | DOC/attributes | attributes are `key: value` lines immediately under the heading (zero source gap, per Spike A1 Trap 2); the key set is closed | entity | host-test |
| R12 | DOC/attributes | `verification:` is `test` (the default) or `exempt`; any other value is exit 2 | entity | host-test |
| R13 | DOC/attributes | `verification-reason:` is required and non-empty when `verification: exempt`; forbidden otherwise; violations are exit 2 | entity | host-test |
| R14 | DOC/prose | prose between the attributes and `### Acceptance` is elaboration and is never projected | entity | host-test |
| R15 | DOC/acceptance | each acceptance item's first inline element is a code span holding the criterion's full absolute id (parent id plus one child segment); relative markers are forbidden — the cited string is literally present in the source | entity | host-test |
| R16 | DOC/acceptance | an acceptance item with no leading code span is unminted and mint assigns the next child number | entity | host-test |
| R17 | DOC/acceptance | an ordered list under `### Acceptance` is exit 2, and the error explains that an ordinal renumbers on insert while the number is part of an id | entity | host-test |
| R18 | IDS/hashid | ids are minted and parsed with the `hashid` crate at `../hashid`; `req` never reimplements id arithmetic | entity | host-test |
| R19 | IDS/mint-once | mint once, never re-mint — made unrepresentable: the mint operation accepts only a requirement/criterion value that carries no id | entity | host-test |
| R20 | IDS/registry | uniqueness is decided against every id in the full default document set, never against a narrowed glob | control | host-test |
| R21 | IDS/child-path | criterion ids use `hashid` `child_path`: parent id, `.`, next unused integer; numbers are never reused (`.1` + `.3` present ⇒ next is `.4`, i.e. max + 1) | entity | host-test |
| R22 | IDS/duplicate | two requirements sharing an id is exit 2 | control | host-test |
| R23 | IDS/parent | a criterion whose `Id::parent()` is not its enclosing requirement is exit 2 — position and id are one authority with a checked redundancy | entity | host-test |
| R24 | PROJ/format | `format: 1` is the first line of the projection | entity | host-test |
| R25 | PROJ/order | row order is derived from the ids alone, ascending by `hashid` ordering (prefix, hash, child path numerically — `.2` before `.10`); produced by a sort, never by parse order | entity | host-test |
| R26 | PROJ/counts | `[N]` markers equal the row count of their table | entity | host-test |
| R27 | PROJ/tables | `criteria` holds the required set; `criteria_exempt` holds declared-but-not-required; a criterion is exempt iff its requirement is; both tables are always emitted, `[0]` when empty | entity | host-test |
| R28 | PROJ/quoting | quoting is positional: `reason` is always `"`-quoted with inner `"` doubled and newlines rejected at parse; every other field is never quoted | entity | host-test |
| R29 | PROJ/stability | the projection carries no timestamps, paths, titles, or counts — nothing that changes when prose changes | entity | host-test |
| R30 | EXIT/streams | exit 0 clean, 1 findings (drift), 2 tool error; findings and errors go to stderr; the verdict line and any `--format json` go to stdout; a crash must never read as clean | boundary | host-test |
| R31 | EXIT/taxonomy | exit 2 is reserved for "no conforming projection can be written": unparseable document, duplicate id, malformed id, wrong parent, depth ≥ 2, ordered acceptance list, `.` in prefix, exempt without reason, non-exempt with reason, `hashid` `Exhausted` | boundary | host-test |
| R32 | ARCH/core | functional core, thin shell: parsing, minting arithmetic, ordering, and TOON emission are pure functions over values; the shell does file reads, in-place edits, and writes | entity | host-test |
| R33 | ARCH/standards | `#![forbid(unsafe_code)]`, stable Rust, dual MIT/Apache, explicit type annotations including lambda parameters | boundary | host-test |
| R34 | ARCH/write-safety | a multi-document mint is all-or-nothing: compute every edit, then write; a partial mint is a defect | control | host-test |
| R35 | ACCEPTANCE/testing | `features/*.feature` (cucumber 0.21) run from one `#[tokio::test]` with `.fail_on_skipped()`; colocated unit tests at cyclomatic complexity 1 with `// zero:` `// one:` `// many:` labels | boundary | host-test |
| R36 | ACCEPTANCE/tags | every scenario is tagged with the acceptance id it covers (`@req.acc.…`) — the citation `../binding-contract` reads | boundary | host-test |
| R37 | CERTIFIES | the README states, in the spec's words, exactly what a green run certifies and what it does not (already present in `README.md`; a test pins the sentences so they cannot drift) | boundary | host-test |
| R38 | req.acc.mint.assigns_only_to_unminted | one minted + one unminted requirement: the minted id is byte-identical after the run, the unminted one has an id | control | host-test |
| R39 | req.acc.mint.refuses_to_overwrite | the mint operation cannot be called with an id-bearing requirement — demonstrated at the type level (`compile_fail` doctest), not by a runtime check | entity | host-test |
| R40 | req.acc.mint.registry_is_the_full_set | minting under a narrowed glob never issues an id live in an unmatched document | control | host-test |
| R41 | req.acc.mint.child_numbers_are_not_reused | a document with `.1` and `.3` present and one unminted criterion yields `.4` | entity | host-test |
| R42 | req.acc.mint.is_all_or_nothing | a document set where the second document is unparseable leaves the first byte-unchanged and exits 2 | control | host-test |
| R43 | req.acc.generate.matches_fixture | `fixtures/order-intake.req.md` produces `fixtures/requirements.toon` byte-for-byte | control | host-test |
| R44 | req.acc.generate.is_byte_stable | two consecutive runs are byte-identical | control | host-test |
| R45 | req.acc.generate.order_is_derived | shuffling requirement order in the source produces an identical projection | entity | host-test |
| R46 | req.acc.generate.reason_is_always_quoted | a reason with no special character is still quoted; one containing a comma and a `"` round-trips with the `"` doubled | entity | host-test |
| R47 | req.acc.generate.empty_tables_are_emitted | a document with no exempt requirement still emits `criteria_exempt[0]{id,requirement,reason}:` | entity | host-test |
| R48 | req.acc.check.detects_drift | mutating one id in the committed projection exits 1 with a diff naming it | control | host-test |
| R49 | req.acc.check.missing_projection_is_error | a missing committed projection is exit 2, never a silent first run | boundary | host-test |
| R50 | req.acc.refuse.duplicate_id | exit 2 naming the duplicated id and its locations | control | host-test |
| R51 | req.acc.refuse.wrong_parent | exit 2 naming the criterion, its enclosing requirement, and its actual parent | entity | host-test |
| R52 | req.acc.refuse.ordered_acceptance_list | exit 2 naming the list location and explaining the ordinal-renumbering hazard | entity | host-test |
| R53 | req.acc.refuse.exempt_without_reason | exit 2 naming the requirement missing its reason | entity | host-test |
| R54 | req.acc.refuse.dot_in_prefix | exit 2 naming the offending prefix and its file | entity | host-test |

### Seen and dispositioned, not dropped

- **Consumer obligations** (PROJECTION: "a consumer reading an unrecognised `format:` value
  must refuse"; "a consumer must verify `[N]`") bind consumers of the file, not `req`.
  `req` never parses TOON — `check` byte-compares (R5), per NON-GOALS "no checking". The
  producer half of both clauses is R24 and R26.
- **NON-GOALS** are build constraints, not requirements: no lint, no monotonicity/`init`,
  no suppression beyond `verification: exempt`, no `emit-rust`, no git reads, no rendering,
  no checking. The design adds none of them and no extension points for them.

## 2. ECB shape, ports, adapters

### Entities (req-core, pure values and rules)

- `Document`, `Requirement`, `Criterion`, `Verification` — the parsed model. The
  load-bearing type: a heading slot is an enum, `Slot::Minted(MintedRequirement)` |
  `Slot::Unminted(UnmintedRequirement)` (criteria likewise). `MintedRequirement` carries
  `hashid::Id` and offers no way to replace it; the mint functions accept only the
  `Unminted*` types. Re-minting is unrepresentable (R2, R19, R39).
- Parsing: `pulldown-cmark` event stream with `into_offset_iter()` and
  `ENABLE_YAML_STYLE_METADATA_BLOCKS`; attribute blocks read from the raw source slice by
  the zero-gap rule (Spike A1 Trap 2). A pure function `&str -> Result<Document, ReqError>`.
- Mint arithmetic: child numbering (max existing + 1, R21), splice-edit computation
  (right-to-left over source offsets, Spike A1), all per-document as pure data.
- Projection: `Projection` value built from documents; ordering is a sort on
  `hashid::Id`'s derived `Ord` (Spike A3 confirms numeric child ordering) — never document
  order (R25).
- TOON emission: a hand-rolled ~25-line emitter (Spike A2 killed both crates); positional
  quoting hard-coded (R28).
- `ReqError`: the exit-2 taxonomy as variants, each carrying file and location (R31).

### Controls (req-core, pure use cases over values)

- `plan_mint(sources: &SourceSet, seed: MintSeed) -> Result<MintPlan, ReqError>` —
  parses every document in the full default set, builds the id registry from all of them
  plus the matched set (R20), detects duplicates (R22), computes every edit for the
  matched subset, and returns a complete plan or an error. Nothing is written here (R34).
- `generate(sources: &SourceSet) -> Result<Vec<u8>, ReqError>` — parse, validate,
  project, emit. Deterministic by construction: no clock, no randomness, order from ids.
- `check(sources: &SourceSet, committed: &[u8]) -> Result<CheckVerdict, ReqError>` —
  runs `generate` in memory and byte-compares. `CheckVerdict` carries both byte strings;
  drift is inequality.

### Ports (the seams the domain owns)

- **`hashid::IdRegistry`** — the uniqueness port (owned by the `hashid` domain library).
  Adapter: `InMemoryIds`, seeded by `plan_mint` from every id in the full default document
  set. Test adapter: `FnRegistry` (already in `hashid`).
- **The driving port is the use-case API itself**: `plan_mint` / `generate` / `check`
  take values (`SourceSet` = path-tagged strings, `MintSeed` = `DateTime<Utc>` instant)
  and return values (`MintPlan`, bytes, `CheckVerdict`). The CLI shell is the driving
  adapter: it turns argv, the filesystem, and the clock into those values and turns the
  results back into writes and exit codes.
- **Deliberately no `Clock` or `Filesystem` trait in the domain.** Every use case is
  batch-shaped (read all → pure compute → write all), so a capability trait in the core
  would smuggle in effect access the spec's ARCHITECTURE clause forbids. The instant is a
  value the shell supplies; `req-core` keeps `chrono` without the `clock` feature.

### Boundaries (the `req` binary crate, thin shell)

- argv parsing (hand-rolled, `const HELP`, no clap — house convention), mode dispatch,
  exit-code mapping: `ReqError` → 2, drift → 1, clean → 0; `main() -> ExitCode` with every
  error path mapped, so a crash never reads as clean (R30).
- glob discovery: default `**/*.req.md` under the invocation directory only (R6).
- file reads; **plan-then-write**: writes happen only after `plan_mint` returns a total
  plan, each file via temp-file + rename (R34, R42).
- reporting: minted listing to stdout (R3), findings/errors to stderr, unified diff
  rendered from `CheckVerdict` (dep: `similar`, shell-only), `--format json` verdict
  object to stdout (dep: `serde_json`, shell-only, fixed field order).

## 3. Crate and module layout

```
req/                          composition root — the imperative shell (boundary)
├── src/main.rs               argv → dispatch → ExitCode; the only process-exit site
├── src/cli.rs                hand-rolled arg parser + HELP; unknown flag → exit 2
├── src/discover.rs           glob walk (default **/*.req.md, invocation dir, no upward search)
├── src/fsio.rs               reads; plan-then-write-all; temp+rename per file
├── src/report.rs             verdict line, minted listing, unified diff, --format json
└── req-core/                 the domain — pure functions over values
    ├── src/lib.rs            re-exports; core/shell split documented
    ├── src/source.rs         SourceSet, SourceDoc (path-tagged text values)
    ├── src/document.rs       Document, Slot{Minted,Unminted}, Criterion, Verification
    ├── src/parse.rs          event-stream walk, offsets, frontmatter prefix (+ dot refusal)
    ├── src/attributes.rs     raw-source attribute block; closed key set
    ├── src/numbering.rs      next-child arithmetic (max+1, never reuse)
    ├── src/splice.rs         byte-splice edits, right-to-left plan
    ├── src/mint.rs           plan_mint control: full-set registry, duplicates, total plan
    ├── src/projection.rs     Projection value; id-derived ordering
    ├── src/toon.rs           the emitter: format line, [N], positional quoting
    ├── src/check.rs          check control: regenerate + byte-compare → CheckVerdict
    └── src/error.rs          ReqError = the exit-2 taxonomy, with locations
```

Dependency direction (all inward):

```
main.rs / cli / discover / fsio / report        (boundary, effects)
        ↓
req-core controls: mint, check, generate        (pure use cases)
        ↓
req-core entities: document, parse, numbering,
splice, projection, toon, error                 (pure values and rules)
        ↓
hashid · pulldown-cmark · chrono(no clock) · thiserror   (pure libraries)
```

New dependencies this change adds: `similar` and `serde_json` (shell only), a glob walker
(`glob` crate, shell only). `req-core` gains nothing beyond what the scaffold pinned.

## 4. Decisions the spec left to this stage

1. **Unknown attribute key is exit 2.** A `key: value` line in attribute position with a
   key outside the closed set refuses (unparseable-document class). Rationale: a typo like
   `verifcation: exempt` silently demoted to prose would move a requirement into the
   required set — a false green, the class this tool exists to remove.
2. **`--format json`** is accepted by all three modes and emits one stable verdict object
   to stdout (`mode`, `verdict`, `exit`, mode-specific payload: minted ids, drift flag).
   Built in the shell with fixed field order; the domain stays serde-free.
3. **Mint seed**: `IdRequest::new(heading_title, now, registry.len())`, no creator — the
   timestamp is the disambiguator and the shell is the only caller of `Utc::now()`.
   `IdError::Exhausted` maps to exit 2 (R31); unit-testable via a saturated `FnRegistry`.
4. **Registry composition**: ids from the full default document set ∪ the matched set
   (covers a user glob that matches a file outside `**/*.req.md`).
5. **Unified diff lives in the shell.** Drift is decided in the domain (byte inequality);
   rendering the diff is presentation, so `similar` stays out of `req-core`.
6. **Newline in `reason`** cannot survive parsing (attributes are single source lines) but
   the validator still rejects explicitly, so the emitter's precondition is stated, not
   assumed (R28).
7. **Depth ≥ 2** — a criterion code span whose child path has more than one segment is a
   malformed id under R15/R31 and refuses with its location.

## 5. Fit with the existing architecture

The scaffold already encodes the load-bearing structure: two crates with `hex-arch` roles
(`domain` / `composition-root`), `default-members` gating both, `chrono` clock-feature
split, cucumber runner refusing an empty `features/`, and the spiked dependency pins. This
design adds modules inside that structure and adds no dependency to the domain crate. One
deviation from `../specs/CONVENTIONS.md` ("self-contained crate, empty `[workspace]`") is
pre-existing and deliberate: the two-crate split is what makes `effect-audit
--strict --require-domain` audit a real domain crate (SPIKES, "What the scaffold already
encodes"); SPEC wins over CONVENTIONS, and the spec's ARCHITECTURE clause demands exactly
this split. Not a violation — called out here so no stage "fixes" it back.

## 6. Audit

| Check | Result |
|-------|--------|
| coverage | 37 spec-requirement rows (R1–R37) spanning every MODES/DOCUMENT/IDS/PROJECTION/EXIT/ARCHITECTURE/ACCEPTANCE-preamble/CERTIFIES clause + all 17 acceptance ids (R38–R54); the two consumer-side clauses are dispositioned explicitly, not dropped — pass |
| verification | every row `host-test`, honestly: a local CLI over files; the one type-level claim (R39) is a `compile_fail` doctest, still host-run — no row dodges a test — pass |
| direction | shell → controls → entities → pure libraries; `req-core` imports no I/O, no clock feature, no serde, no diff/glob crates — pass |
| fit | builds inside the scaffolded workspace; the one CONVENTIONS deviation is pre-existing, spec-mandated, and called out (§5) — pass |
| purity | the instant, the file contents, and the committed bytes all enter the core as values; writes, clock, argv, and process exit live only in the shell — pass |
