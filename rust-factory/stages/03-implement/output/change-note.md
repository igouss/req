# Change note — stage 03, `req` v1 (mint / generate / check)

Base: `HEAD`. The change fills the scaffolded two-crate workspace: `req-core` becomes the
functional core, `req` becomes the imperative shell. One further file, `.da/gate`, is touched
in repair round 1 so its mutation step measures what it reports — see the last section.

## What changed, and why

### `req-core` — the domain (new, 15 modules)

Pure functions over values. No clock, no disk, no network, no global state; `chrono` is
present for the `DateTime<Utc>` **type** only, and the instant arrives as a `MintSeed`.

| File | Its one reason to change |
|------|--------------------------|
| `source.rs` | what an invocation hands the domain: path-tagged text, each tagged matched or not |
| `outline.rs` | the `pulldown-cmark` event stream, reduced to the facts `req` needs. **The only file that knows the markdown library exists.** |
| `frontmatter.rs` | the `prefix:` key — and `req`'s own dot refusal, because Spike A3 measured that `hashid::Prefix::parse` accepts a dot and every id built on one round-trips silently |
| `attributes.rs` | the attribute block: the zero-gap rule (Spike A1 Trap 2), the closed key set, the exempt/reason pairing |
| `document.rs` | the parsed model — and `assign_id`, the mint-once seam |
| `parse.rs` | outline + attributes + frontmatter → one `Document`, or the refusal it earns |
| `registry.rs` | which ids are already live, and the duplicate refusal |
| `numbering.rs` | the next child number: highest ever used + 1, never the first gap |
| `splice.rs` | in-place editing by byte offset, applied right-to-left |
| `mint.rs` | the `plan_mint` use case — a total plan or nothing |
| `projection.rs` | the rows, ordered by id and by nothing else |
| `toon.rs` | the emitter: format line, `[N]`, positional quoting |
| `generate.rs` | the `generate` use case |
| `check.rs` | the `check` use case — regenerate in memory, compare bytes |
| `error.rs` | the exit-2 taxonomy, every variant carrying its location |

The load-bearing type decision is `document.rs`. A heading slot is an enum; `assign_id`
consumes an `UnmintedRequirement` and there is no path from a `MintedRequirement` back to
one. Re-minting is not a rule anybody checks — it is a program that does not compile, which
is what the `compile_fail` half of `doctests/mint_once.md` asserts and what its must-compile
half keeps honest.

### `req` — the shell (new, 6 modules)

| File | Its one reason to change |
|------|--------------------------|
| `main.rs` | argv → dispatch → `ExitCode`. The only place a process exit is decided; no `unwrap`, no path that falls off the end |
| `cli.rs` | the hand-rolled argv grammar and `HELP`. There is no `--root` |
| `discover.rs` | which documents a run looks at: `**/*.req.md` under the invocation directory, and the glob that narrows it |
| `fsio.rs` | reads, and plan-then-write-all through a sibling temporary |
| `run.rs` | one mode driven end to end; it decides nothing, it plumbs |
| `report.rs` | what a run says, on which stream, including the unified diff |
| `json.rs` | the `--format json` verdict: fixed fields, fixed order |

Two new dependencies, **shell only**: `glob` (pattern matching for the optional argument) and
`similar` (the unified diff). `req-core` gained nothing beyond what the scaffold pinned. No
serde: the verdict object is three fixed fields and a derive macro would put a serialisation
vocabulary one `use` away from the domain.

### Two edits to files stage 02 wrote

Both are recorded here because touching a test file needs a reason, and neither weakens an
assertion.

1. **`tests/cucumber.rs` — added `.with_default_cli()`.** Without it the runner parses the
   *test binary's* argv as its own options, so `cargo test --workspace --quiet` — which the
   quality gate runs — dies on "unexpected argument `--quiet`" before a single scenario
   starts. Measured: the gate's `tests` step failed on exactly this. `fail_on_skipped()` is
   untouched, all 59 scenarios and 308 steps still run, and the suite now answers to the
   feature files rather than to whichever flag the runner was invoked with.
2. **`req-core/tests/properties.rs` — added an `#![allow(clippy::format_collect)]`** beside
   the existing test-code allow block. The generators build a document out of formatted
   blocks; the pedantic lint wants a `fold` with `write!`. No assertion changed.

## The interesting decisions

- **`generate` and `check` read the matched documents only.** The whole default set decides
  what ids are *live* — that is a mint concern (R20). Projecting an unmatched document would
  make `req generate a.req.md` write rows the operator did not ask for.
- **An unaddressed construct refuses (exit 2) rather than being dropped from the projection.**
  A clean projection over a requirement nobody can cite is the false green this tool exists
  to remove.
- **The `[N]` count cannot disagree with its rows.** `toon::table` writes `rows.len()` into
  the header it then prints those same rows under; there is no second counter to drift.
- **The attribute block is read from the raw source, never from the event stream.** Spike A1
  Trap 2: an attribute block and an ordinary paragraph are indistinguishable as events, and
  only the byte gap after the heading's newline tells them apart.

## Verification

| Check | Result |
|-------|--------|
| `cargo test --workspace --quiet` | all green — 59/59 scenarios, 308/308 steps, 62 domain units, 27 shell units, 9 standards, 6 domain-API, 4 properties, 2 doctests |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `hex-lint` | clean |
| `effect-audit --strict --require-domain` | 1 domain crate clean |
| `.da/gate` fixture step | `generate` reproduces `fixtures/requirements.toon` byte-for-byte, and is byte-stable across runs |
| `.da/gate` citation step | all 17 acceptance ids cited |
| no `unsafe` | `#![forbid(unsafe_code)]` in both crate roots; no occurrence anywhere in the change |
| `.da/gate` mutation step | 78 mutants tested — 68 caught, 10 unviable, **0 survivors** |
| `./.da/gate` end to end | exit 0, every step OK |

## Repair round 1 — `.da/gate`: the mutation step now measures what it reports

Round 1 left the gate RED on `cargo-mutants`, and the failure was real but misattributed:

```
ERROR cargo build failed in an unmutated tree, so no mutants were tested
  Caused by: failed to read `/tmp/hashid/Cargo.toml`
  FAIL: cargo-mutants found surviving mutants
```

Nothing survived; nothing ran. `cargo-mutants` builds in a **copy** of the tree placed under
`TMPDIR`, and `hashid` is a path dependency one level **above** the workspace root — SPEC.md
pins it there ("Use the `hashid` crate at `../hashid`"), and the design restates it (R18). A
copy sitting in `/tmp` therefore resolves `../hashid` to `/tmp/hashid`, which does not exist,
so the unmutated baseline never built and the strongest check in the gate reported a verdict
it had not measured. That is the false-signal class this project exists to remove, sitting in
the referee itself.

Round 1 declined to touch the bar and documented the trade instead. This round fixes the
cause, in the only place it lives — the gate's invocation of the tool:

- **The copy now gets a parent that mirrors this tree's surroundings.** The step creates a
  scratch directory, links into it every out-of-tree `path = "../…"` dependency the manifests
  declare (today: `hashid`), and runs `cargo mutants` with `TMPDIR` pointing at it. The copy
  then resolves exactly what this tree resolves. It is derived from the manifests, not from a
  hard-coded crate name, so a second sibling dependency is covered the day it is added.
- **The failure message no longer names a cause it did not diagnose.** A surviving mutant and
  a tree that will not build are both failures, but they are not the same failure, and the old
  wording cost a full round.

What was *not* done, and why:

- **`--in-place` was rejected.** It is the remedy `cargo-mutants` documents for out-of-tree
  path dependencies, and it is one flag — but it mutates the live worktree during the run, so
  an interrupted gate can leave a mutated source file for stage 05 to commit. A referee must
  not be able to corrupt the thing it is judging.
- **The `hashid` dependency was not re-pointed at a git revision or vendored.** That would fix
  the copy too, but SPEC.md is frozen and pins the crate at `../hashid`; changing the project's
  supply chain to satisfy a scratch-directory layout is fixing the wrong end.
- **No pass criterion moved.** Same command, same diff scope, same "any failure is a failure"
  rule. The step went from 0 mutants tested to 78.

Measured after the change (`./.da/gate`, exit 0):

```
=== cargo-mutants (diff-scoped against HEAD) ===
Found 78 mutants to test
ok       Unmutated baseline
78 mutants tested: 68 caught, 10 unviable
  OK: cargo-mutants
```

Zero survivors. (The first pass of this measurement, in round 1, found two — both in
`src/run.rs`, where the `check` verdict line could have said "findings" on a clean run with no
test noticing. The assertions that kill them are in
`run::tests::check_reports_agreement_and_drift_without_writing` and ship with this change.)
