# Test plan — `req` v1 (mint / generate / check)

Design: `../../01-design/output/design.md`. Frozen spec: `SPEC.md`. Base: `HEAD`.

Every row of the design's `R1..R54` ledger is `host-test`; **there is no operator-witness row,
so the witness-only list is empty.** Nothing was dropped.

## 1. Where the tests live, and why there

| Layer | File | What it is for |
|-------|------|----------------|
| acceptance | `features/*.feature` (59 scenarios) | what an operator sees: the real `req` binary, run in a scratch directory of its own, with that directory as the working directory (the default glob is defined against the *invocation* directory, and passing a `--root` would test a flag the spec forbids) |
| step vocabulary | `tests/cucumber.rs` | 24 steps, all driving the process; a minted heading is asserted to carry a `hashid::Id`, never "some backticked text" — reimplementing the id grammar in a test would let the test agree with a wrong implementation |
| domain laws | `req-core/tests/domain_api.rs` | the sharp questions the CLI cannot ask, because the shell owns the clock and these can hold the instant still |
| properties | `req-core/tests/properties.rs` | the four rules that hold for *every* document, not for one |
| type-level | `req-core/doctests/mint_once.md` (via `req-core/src/lib.rs`) | mint-once, stated as a `compile_fail` / must-compile **pair** |
| house standards | `tests/standards.rs` | the ledger rows that are true of the tree rather than of a run |

New dev-dependency: `hashid` on the `req` package (workspace path dep, already in the lock).
Nothing else was added.

## 2. The ledger, row by row

`red now?` is the honest state of that row's test against the current tree (an unimplemented
`main()` that exits 2 and an empty `req-core`).

| Id | Test(s) | Kind | Red now? |
|----|---------|------|----------|
| R1 | mint: *One unminted requirement gains an id…*, *Many unminted requirements across many documents…* | gherkin | yes |
| R2 | mint: *A document with nothing to mint…*, *A second mint run…*; properties: `an_addressed_document_mints_nothing`; doctest pair | gherkin + property + doctest | yes |
| R3 | mint: *mint prints what it minted, on stdout*, *A run that mints nothing lists no id* | gherkin | yes |
| R4 | generate: *Two consecutive runs are byte-identical* | gherkin | yes |
| R5 | check: *…agrees is clean*, *One mutated id…*, *Two mutated rows…*; `check_agrees_when_the_committed_bytes_are_the_generated_bytes`, `check_reports_drift_when_one_byte_differs` | gherkin + unit | yes |
| R6 | cli: five scenarios (no match / one / many + nested / non-`.req.md` / no upward search) | gherkin | yes |
| R7 | generate: *The normative fixture produces the normative projection, byte for byte* | gherkin | yes |
| R8 | document: *A prefix that hashid will not parse is refused*; refuse: *…no prefix in its frontmatter* | gherkin | yes |
| R9 | refuse: *A dot in the prefix is refused…* | gherkin | yes |
| R10 | mint: *One unminted requirement…*; document: *A code span that is not the first inline element…*, *A heading that is not an `##` heading…* | gherkin | yes |
| R11 | document: *no attribute*, *one attribute*, *both attributes*, *A key-looking line after a blank line is prose*; refuse: *An attribute key outside the closed set…* | gherkin | yes |
| R12 | refuse: *A verification value outside the closed set…* | gherkin | yes |
| R13 | refuse: *exempt with no reason*, *exempt with an empty reason*, *not exempt but carries a reason* | gherkin | yes |
| R14 | generate: *…normative fixture…*, *Changing prose changes nothing…*; document: *A key-looking line after a blank line is prose* | gherkin | yes |
| R15 | refuse: *A relative marker on a criterion…*, *A criterion two levels deep…*; document: *Every cited criterion id is literally present in the source* | gherkin | yes |
| R16 | mint: *The first criterion…takes child number one*, *A second criterion takes the number after…* | gherkin | yes |
| R17 | refuse: *An ordered acceptance list is refused, and the error explains why* | gherkin | yes |
| R18 | `a_minted_id_is_a_hashid_value`; mint: *Many unminted requirements…* (the step parses every leading code span with `hashid::Id`) | unit + gherkin | yes |
| R19 | doctest pair `MintOnceIsUnrepresentable`; mint: *A second mint run…*; properties: `an_addressed_document_mints_nothing` | doctest + gherkin + property | yes |
| R20 | `a_narrowed_mint_never_reissues_an_id_that_is_live_elsewhere`; mint: *A narrowed glob never issues an id that is live in an unmatched document* | unit + gherkin | yes |
| R21 | mint: child number *one* / *two* / *four after .1 and .3* | gherkin | yes |
| R22 | refuse: *Two requirements sharing an id inside one document*, *Two documents sharing an id* | gherkin | yes |
| R23 | refuse: *A criterion under the wrong parent…naming both parents* | gherkin | yes |
| R24 | generate: every exact-projection scenario; `generating_from_zero_documents_emits_three_empty_tables` | gherkin + unit | yes |
| R25 | generate: *Shuffling the requirements…*, *Child numbers order numerically, so .2 precedes .10*; properties: `the_projection_does_not_depend_on_document_order`, `every_id_reaches_the_projection_exactly_once` | gherkin + property | yes |
| R26 | generate: the exact-projection scenarios at 0, 1 and 2 rows per table | gherkin | yes |
| R27 | generate: *no requirement*, *no acceptance list*, *no exempt requirement*, *Many rows in every table* | gherkin | yes |
| R28 | generate: *A reason with no special character…*, *…a comma and a quote…doubled*; properties: `a_reason_is_always_quoted_and_its_quotes_are_doubled` | gherkin + property | yes |
| R29 | generate: *Two consecutive runs…*, *Changing prose changes nothing…* | gherkin | yes |
| R30 | cli: *unknown flag*, *json verdict of a clean generate*, *json verdict of a mint*; check: *json verdict for drift*; refuse: *A refusal in mint writes nothing…* | gherkin | yes |
| R31 | refuse: nine of the ten classes; `the_taxonomy_absorbs_an_exhausted_id_space` for the tenth | gherkin + unit | yes |
| R32 | `the_domain_exports_its_three_use_cases` (red); every test in `req-core/tests/` is a call of a pure function over values (red); `the_domain_crate_names_no_effect` (green pin) | unit | yes |
| R33 | `crate_roots_forbid_unsafe_code` (red); `the_licence_is_dual_and_present` (green pin) | unit | yes |
| R34 | mint: *A set whose second document refuses leaves the first byte-unchanged*, *A set with nothing wrong in it writes every document* | gherkin | yes |
| R35 | `the_domain_carries_labelled_colocated_unit_tests` (red); `the_acceptance_suite_cannot_pass_by_skipping` (green pin) | unit | yes |
| R36 | `every_scenario_carries_a_tag`, `every_acceptance_id_is_cited_by_a_test` | unit | **no — drift pin** |
| R37 | `the_readme_states_what_a_green_run_certifies` | unit | **no — drift pin** |
| R38 | mint: *One unminted requirement gains an id while the minted one stays byte-identical* | gherkin | yes |
| R39 | doctest pair `MintOnceIsUnrepresentable` | doctest | yes |
| R40 | `a_narrowed_mint_never_reissues_an_id_that_is_live_elsewhere` | unit | yes |
| R41 | mint: *A retired child number is never reused* (`.1` + `.3` ⇒ `.4`, and no `.2`) | gherkin | yes |
| R42 | mint: *A set whose second document refuses leaves the first byte-unchanged* | gherkin | yes |
| R43 | generate: *The normative fixture produces the normative projection, byte for byte* | gherkin | yes |
| R44 | generate: *Two consecutive runs are byte-identical* | gherkin | yes |
| R45 | generate: *Shuffling the requirements in the source does not move a single byte* | gherkin | yes |
| R46 | generate: *A reason with no special character is still quoted*, *…comma and a quote…* | gherkin | yes |
| R47 | generate: *A document with no exempt requirement still emits the exempt table* | gherkin | yes |
| R48 | check: *One mutated id is a finding, named in the diff on stderr* | gherkin | yes |
| R49 | check: *A missing committed projection is a tool error, not a first run* | gherkin | yes |
| R50 | refuse: *Two requirements sharing an id…*, *Two documents sharing an id…* | gherkin | yes |
| R51 | refuse: *A criterion under the wrong parent is refused, naming both parents* | gherkin | yes |
| R52 | refuse: *An ordered acceptance list is refused, and the error explains why* | gherkin | yes |
| R53 | refuse: *An exempt requirement with no reason is refused* | gherkin | yes |
| R54 | refuse: *A dot in the prefix is refused, because a dot separates the hierarchy* | gherkin | yes |

### The two rows that are green today, and why that is the honest answer

- **R37** — the design says outright: *"already present in `README.md`; a test pins the
  sentences so they cannot drift."* The row asks for a pin, and a pin over satisfied text is
  green the day it is written. Making it red would mean deleting the README's sentences to
  watch a test fail, which proves nothing and damages the tree.
- **R36** — same shape: the rule is *every* scenario carries the citation, and the scenarios
  arrive tagged in this commit. The test earns its keep on the 60th scenario, not this one.
  It is non-vacuous: it asserts `SPEC.md` declares exactly 17 acceptance ids before checking
  that each is cited, so an extractor that silently found none fails.

Both are guards, not behaviour. Every other row — 52 of 54 — is red now.

## 3. Zero / one / many

Two counts as many.

| Collection or repetition | zero | one | many |
|--------------------------|------|-----|------|
| documents in the matched set | cli: *No matching document projects three empty tables*; `generating_from_zero_documents_emits_three_empty_tables` | cli: *One matching document…* | cli: *Many matching documents…including nested ones* |
| requirements in a document | generate: *A document with no requirement…* | generate: *…no exempt requirement…* | generate: *Many rows in every table* |
| criteria under a requirement | generate: *A requirement with no acceptance list…* | generate: *…no exempt requirement…* | generate: *Many rows in every table*; document: *Every cited criterion id…* |
| attributes under a heading | document: *A requirement with no attribute…* | document: *…one attribute…* | document: *…both attributes…* |
| unminted items in a run | mint: *A document with nothing to mint…* | mint: *One unminted requirement gains an id…* | mint: *Many unminted requirements across many documents…* |
| documents a mint writes | refuse: *A refusal in mint writes nothing…* | mint: *mint prints what it minted…* | mint: *A set with nothing wrong in it writes every document* |
| child numbers already taken | mint: *The first criterion…takes child number one* | mint: *A second criterion takes the number after…* | mint: *A retired child number is never reused* |
| `criteria` rows | generate: *A requirement with no acceptance list…* | generate: *…no exempt requirement…* | generate: *Many rows in every table*; *Child numbers order numerically* |
| `criteria_exempt` rows | generate: *A document with no exempt requirement…* | generate: *A reason with no special character…* | generate: *Many rows in every table* |
| drifted rows in `check` | check: *A committed projection that agrees is clean* | check: *One mutated id…* | check: *Two mutated rows are both named* |
| ids in the mint registry | properties `1..4` and `2..5` set sizes; `a_narrowed_mint…` (empty registry, then one live id) | as above | as above |

## 4. The doctest pair, and why it is not vacuous

A `compile_fail` doctest passes for *any* compile error, including "this module does not
exist" — on an empty crate it is a free green. So mint-once is stated as a **pair** in
`req-core/doctests/mint_once.md`: the same three names (`assign_id`, `UnmintedRequirement`,
`MintedRequirement`) in a block that must compile and a block that must not. Today the
must-compile block fails, so the pair is red. Once the domain exists, the must-compile block
proves the names resolve, and the only remaining reason for the second block to fail is the
one it claims: there is no path from a `MintedRequirement` to an `UnmintedRequirement`.

## 5. Red evidence

Observed against `HEAD` + this commit's tests, unimplemented domain and shell.

`cargo test` (workspace) stops at the domain compile error — the driving port the design
names does not exist yet, which is the correct red for a TDD stage:

```
error[E0432]: unresolved imports `req_core::check`, `req_core::generate`, `req_core::plan_mint`,
  `req_core::CheckVerdict`, `req_core::MintPlan`, `req_core::MintSeed`, `req_core::ReqError`,
  `req_core::SourceDoc`, `req_core::SourceSet`
  --> req-core/tests/domain_api.rs:20:5
error: could not compile `req-core` (test "domain_api") due to 1 previous error
error: could not compile `req-core` (test "properties") due to 1 previous error
```

Because a compile error hides everything behind it, each target was also run on its own.

`cargo test -p req --test cucumber` — every scenario fails on an assertion, not on a missing
step. 159 of 218 steps pass (the `Given`s and `When`s do real work), and **no step is
skipped**, which `fail_on_skipped()` would have turned into a failure anyway:

```
[Summary]
59 scenarios (59 failed)
218 steps (159 passed, 59 failed)
```

A representative failure — the tool answers, and the answer is wrong:

```
  Scenario: A committed projection that agrees is clean
   ✔  Given a document "a.req.md" containing:
   ✔  And a file "requirements.toon" containing:
   ✔  When I run req "check --out requirements.toon"
   ✘  Then the exit code is 0
      Step panicked. Captured output: assertion `left == right` failed: exit code
      --- stderr ---
      req: not implemented — see SPEC.md
        left: Some(2)
       right: Some(0)
```

`cargo test -p req --test standards`:

```
test crate_roots_forbid_unsafe_code ... FAILED          (src/main.rs does not forbid unsafe code)
test the_domain_exports_its_three_use_cases ... FAILED   (no plan_mint use case)
test the_domain_carries_labelled_colocated_unit_tests ... FAILED  (no `// zero:` case in req-core)
test result: FAILED. 6 passed; 3 failed
```

`cargo test -p req-core --doc`:

```
test req-core/src/lib.rs - MintOnceIsUnrepresentable (line 44) - compile fail ... ok
test req-core/src/lib.rs - MintOnceIsUnrepresentable (line 31) ... FAILED
  error[E0432]: unresolved imports `req_core::assign_id`, `req_core::MintedRequirement`,
    `req_core::UnmintedRequirement`
test result: FAILED. 1 passed; 1 failed
```

## 6. What stage 03 is being asked for, in names

The tests pin the design's driving port as concrete API. This is deliberate: from here the
tests are the spec.

- `req_core::{SourceSet, SourceDoc}` — `SourceSet::new(Vec<SourceDoc>)`,
  `SourceDoc::matched(path, text)` / `SourceDoc::unmatched(path, text)`. The matched/unmatched
  split is what makes R20 checkable: the registry is seeded from **all** of them.
- `req_core::MintSeed::at(DateTime<Utc>)` — the instant as a value; only the shell calls
  `Utc::now()`.
- `plan_mint(&SourceSet, MintSeed) -> Result<MintPlan, ReqError>`, with
  `MintPlan::minted_ids() -> &[hashid::Id]`.
- `generate(&SourceSet) -> Result<Vec<u8>, ReqError>`.
- `check(&SourceSet, &[u8]) -> Result<CheckVerdict, ReqError>`, with
  `CheckVerdict::has_drift() -> bool`.
- `assign_id(UnmintedRequirement, hashid::Id) -> MintedRequirement` — the mint-once seam.
- `ReqError: From<hashid::IdError>`, `Display` naming the offending construct.
- The shell: exit 0/1/2, findings and errors on stderr, verdict line and `--format json`
  (`"mode"`, `"exit"`) on stdout, `#![forbid(unsafe_code)]` in both crate roots, and colocated
  unit tests labelled `// zero:` `// one:` `// many:` in `req-core/src`.

Decisions taken here that the spec left open, and the reading behind them:

1. **Zero matched documents is a clean run over an empty projection** (`format: 1` plus three
   `[0]` tables), not a refusal. PROJECTION says both criteria tables are always emitted and
   `[0]` when empty; EXIT reserves 2 for *"no conforming projection can be written"*, and this
   one can be. A refusal would also make "no requirements written down yet" unrepresentable,
   which contradicts WHAT A GREEN RUN CERTIFIES ("it cannot see a requirement nobody wrote
   down"). Not raised as a steer: every reading of the spec settles it the same way.
2. **`--format json` carries `"mode"` and `"exit"`** — design §4.2 names those fields; the
   tests pin only those two, and leave the payload shape to stage 03.

## 7. Audit

| Check | Result |
|-------|--------|
| coverage | all 54 ledger rows have a test; 52 are red now, R36 and R37 are drift-pins the design itself declares already satisfied (§2) — no operator-witness rows exist, so nothing is witness-only, and nothing was dropped — pass |
| zero-one-many | eleven collections tabulated in §3, each with an empty, a single and a two-or-more case — pass |
| red-first | the suite fails now and for the right reason: the domain port is absent (compile-red), 59 of 59 scenarios fail on assertions with zero skipped steps, three standards tests fail on their stated rule, and the doctest pair is red on its must-compile half — demonstrably non-vacuous, and the one scenario that could pass against the stub (`A refusal in mint writes nothing`) was strengthened until it could not — pass |
| complexity | no `for`, `while`, `loop`, `if` or `match` in any test or step body (`grep -nE "^\s*(for \|while \|loop\b\|if \|match )"` over all four test files is empty); iteration is iterator combinators inside named helpers. The one branch in the tree is the pre-existing `let … else` in `feature_files_present`, which is the runner's guard against an empty `features/`, not a test body — pass |
