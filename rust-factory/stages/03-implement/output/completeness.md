# Completeness — stage 03, `req` v1

Design ledger: `../../01-design/output/design.md` §1, rows `R1..R54`. Test plan:
`../../02-tests/output/test-plan.md`. Base: `HEAD`. Diff: `git diff HEAD` (worktree, intent-to-add).

Every row of the ledger is `host-test` — the design says so, and the test plan confirms
**there is no operator-witness row**. So every row below is proven by a test that runs, and
none is claimed on inspection alone.

Measured state of the suite at the time of writing:

| Target | Result |
|--------|--------|
| `cargo test --workspace --quiet` | 59/59 scenarios, 308/308 steps, 27 shell unit tests, 62 domain unit tests, 9 standards, 6 domain-API, 4 properties, 2 doctests — **all pass** |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `hex-lint` | clean, 2 workspace packages |
| `effect-audit --strict --require-domain` | 1 domain crate clean |
| fixture is normative (`.da/gate`) | `generate` reproduces `fixtures/requirements.toon` byte-for-byte; two runs identical |
| `cargo mutants --no-times --in-diff` (via `.da/gate`) | 78 mutants: **68 caught, 10 unviable, 0 survivors** |
| `./.da/gate` end to end | exit 0 — every step OK (see the note at the end on the round-1 repair) |

## The ledger, row by row

| Id | Status | Evidence |
|----|--------|----------|
| R1 | fulfilled | `req-core/src/mint.rs:plan_mint` + `src/run.rs:run_mint`; scenarios *One unminted requirement gains an id…*, *Many unminted requirements across many documents…*; unit `mint::tests::only_the_unaddressed_gains_an_id` |
| R2 | fulfilled | unrepresentable in `req-core/src/document.rs` (`assign_id` consumes `UnmintedRequirement`); scenarios *A document with nothing to mint…*, *A second mint run…*; property `an_addressed_document_mints_nothing`; unit `mint::tests::a_document_with_nothing_to_mint_is_absent_from_the_plan` |
| R3 | fulfilled | `src/report.rs:minted`; scenarios *mint prints what it minted, on stdout*, *A run that mints nothing lists no id*; unit `report::tests::a_run_that_minted_nothing_lists_nothing` |
| R4 | fulfilled | `req-core/src/generate.rs:generate` (no clock, no path, no title in the output); scenario *Two consecutive runs are byte-identical*; unit `generate::tests::the_projection_is_a_function_of_its_input_alone`; gate step "two consecutive generate runs are byte-identical" |
| R5 | fulfilled | `req-core/src/check.rs:check` + `src/run.rs:run_check`; scenarios *…agrees is clean*, *One mutated id…*, *Two mutated rows…*; `domain_api::check_agrees_when_the_committed_bytes_are_the_generated_bytes`, `check_reports_drift_when_one_byte_differs`; unit `check::tests::drift_is_byte_inequality` |
| R6 | fulfilled | `src/discover.rs:default_set` (recursive walk from the invocation directory, no upward search, no `--root` in `src/cli.rs`); five `cli.feature` scenarios; units `discover::tests::the_default_set_is_every_req_md_below_the_invocation_directory`, `the_walk_never_leaves_the_directory_it_started_in` |
| R7 | fulfilled | scenario *The normative fixture produces the normative projection, byte for byte*; `.da/gate` "fixture is normative" step, measured green |
| R8 | fulfilled | `req-core/src/frontmatter.rs:prefix_of`; scenarios *A prefix that hashid will not parse is refused*, *A document with no prefix…*; units `frontmatter::tests::a_declared_prefix_is_read_from_the_frontmatter`, `a_missing_or_empty_prefix_is_a_refusal`, `an_illegal_prefix_is_refused_with_hashids_reason` |
| R9 | fulfilled | `req-core/src/frontmatter.rs` refuses the dot itself, before delegating (Spike A3); scenario *A dot in the prefix is refused…*; unit `frontmatter::tests::a_dotted_prefix_is_refused_here_rather_than_delegated`, which first asserts `hashid` would have accepted it |
| R10 | fulfilled | `req-core/src/outline.rs` (first-inline-element rule) + `req-core/src/parse.rs` (`level: 2` arm); scenarios *A code span that is not the first inline element…*, *A heading that is not an `##` heading…*; units `outline::tests::a_leading_code_span_is_the_only_thing_that_addresses_a_heading`, `parse::tests::only_a_level_two_heading_is_a_requirement` |
| R11 | fulfilled | `req-core/src/attributes.rs:read` (raw source, zero-gap rule, closed key set); four `document.feature` scenarios + *An attribute key outside the closed set…*; units `attributes::tests::a_block_is_the_attribute_lines_and_stops_at_the_first_line_that_is_not_one`, `a_key_outside_the_closed_set_is_refused` |
| R12 | fulfilled | `req-core/src/attributes.rs:verification_of`; scenario *A verification value outside the closed set…*; units `the_verification_words_and_their_reasons`, `a_verification_value_outside_the_closed_set_is_refused` |
| R13 | fulfilled | `req-core/src/attributes.rs:verification_of`; three `refuse.feature` scenarios; unit `a_reason_is_required_by_an_exemption_and_forbidden_without_one` (four cases) |
| R14 | fulfilled | prose never reaches `Projection` — `req-core/src/projection.rs` reads only ids, verification and reason; scenarios *…normative fixture…*, *Changing prose changes nothing…*, *A key-looking line after a blank line is prose*; unit `attributes::tests::a_blank_line_ends_the_block` |
| R15 | fulfilled | `req-core/src/parse.rs:add_criterion` (parses the cited span with `hashid::Id`, so the string is literally in the source); scenarios *A relative marker…*, *A criterion two levels deep…*, *Every cited criterion id is literally present in the source*; units `parse::tests::a_relative_marker_is_not_an_id`, `a_criterion_is_exactly_one_level_deep` |
| R16 | fulfilled | `req-core/src/numbering.rs` + `req-core/src/mint.rs:mint_criteria`; scenarios *The first criterion…takes child number one*, *A second criterion takes the number after…*; unit `mint::tests::criteria_are_numbered_from_one_upwards` |
| R17 | fulfilled | `req-core/src/parse.rs` `Node::ListStart { ordered }` arm; message names the renumbering hazard; scenario *An ordered acceptance list is refused, and the error explains why*; units `outline::tests::a_list_reports_whether_it_was_written_with_ordinals`, `parse::tests::an_ordered_acceptance_list_is_refused` |
| R18 | fulfilled | every id is a `hashid::Id`; `req-core` re-exports it rather than reimplementing the grammar (`req-core/src/lib.rs`); `domain_api::a_minted_id_is_a_hashid_value`; the cucumber step vocabulary parses every leading span with `Id::parse` |
| R19 | fulfilled | `req-core/src/document.rs:assign_id` consumes the unminted type and nothing converts back; doctest pair `MintOnceIsUnrepresentable` (both halves pass); unit `document::tests::assignment_carries_the_criteria_across_unaddressed` |
| R20 | fulfilled | `req-core/src/mint.rs:plan_mint` parses `sources.documents()` (**all**) and builds the registry from all of them, then edits only the matched ones; `domain_api::a_narrowed_mint_never_reissues_an_id_that_is_live_elsewhere`; scenario *A narrowed glob never issues an id that is live in an unmatched document*; units `mint::tests::an_id_live_in_an_unmatched_document_is_never_reissued`, `an_unmatched_document_is_never_edited` |
| R21 | fulfilled | `req-core/src/numbering.rs:next_children` (max + 1, never the first gap); scenarios *child number one / two / four after .1 and .3*; units `numbering::tests::the_next_number_is_above_every_number_already_taken`, `several_criteria_take_consecutive_numbers`, `the_order_of_the_taken_numbers_does_not_matter` |
| R22 | fulfilled | `req-core/src/registry.rs:build`; scenarios *Two requirements sharing an id inside one document*, *Two documents sharing an id*; units `registry::tests::two_documents_claiming_one_id_are_both_named`, `one_document_claiming_an_id_twice_is_refused` |
| R23 | fulfilled | `req-core/src/parse.rs:add_criterion` compares `Id::parent()` against the enclosing requirement; scenario *A criterion under the wrong parent…naming both parents*; unit `parse::tests::a_criterion_must_name_the_requirement_it_is_written_under` |
| R24 | fulfilled | `req-core/src/toon.rs:emit` writes `format: 1` first; every exact-projection scenario; `domain_api::generating_from_zero_documents_emits_three_empty_tables`; unit `toon::tests::every_table_is_emitted_with_its_row_count` |
| R25 | fulfilled | `req-core/src/projection.rs:project` sorts on `Id`'s derived `Ord`; scenarios *Shuffling the requirements…*, *Child numbers order numerically…*; properties `the_projection_does_not_depend_on_document_order`, `every_id_reaches_the_projection_exactly_once`; units `projection::tests::rows_are_ordered_by_id_and_not_by_source_order`, `child_numbers_sort_numerically` |
| R26 | fulfilled | `req-core/src/toon.rs:table` writes `rows.len()` into the header it prints those same rows under — the count cannot disagree with the rows by construction; exact-projection scenarios at 0, 1 and 2 rows per table |
| R27 | fulfilled | `req-core/src/projection.rs:absorb` routes a criterion by its **requirement's** exemption; four `generate.feature` scenarios; unit `projection::tests::criteria_follow_their_requirements_exemption` |
| R28 | fulfilled | `req-core/src/toon.rs:quoted` (positional, inner `"` doubled) + `req-core/src/attributes.rs` rejecting a newline at parse; scenarios *A reason with no special character…*, *…a comma and a quote…*; property `a_reason_is_always_quoted_and_its_quotes_are_doubled`; units `toon::tests::an_inner_quote_is_doubled`, `attributes::tests::a_reason_holding_a_line_break_is_refused` |
| R29 | fulfilled | `Projection` holds ids, one word and one reason — no timestamp, path, title or count crosses into it; scenarios *Two consecutive runs…*, *Changing prose changes nothing…* |
| R30 | fulfilled | `src/main.rs` (`ExitCode`, every path mapped, nothing on stdout when a run fails) + `src/report.rs` + `src/json.rs`; scenarios *unknown flag*, *json verdict of a clean generate*, *json verdict of a mint*, *json verdict for drift*, *A refusal in mint writes nothing…*; units `run::tests::the_json_verdict_names_its_mode_and_exit_code`, `report::tests::a_clean_outcome_leaves_stderr_empty`, `cli::tests::an_unknown_option_is_named_back` |
| R31 | fulfilled | `req-core/src/error.rs:ReqError` — every class of the taxonomy is a variant carrying its location; nine classes covered by `refuse.feature`, the tenth by `domain_api::the_taxonomy_absorbs_an_exhausted_id_space`; units `error::tests::an_exhausted_id_space_becomes_a_refusal_naming_the_prefix`, `a_refusal_names_its_document` |
| R32 | fulfilled | `req-core` names no `std::fs`, `std::net`, `std::process` or `Utc::now`, and does not enable chrono's `clock` feature; `standards::the_domain_crate_names_no_effect`, `the_domain_exports_its_three_use_cases`; `effect-audit --strict --require-domain` reports 1 domain crate clean; every `req-core` test is a call of a pure function over values |
| R33 | fulfilled | `#![forbid(unsafe_code)]` in `src/main.rs:14` and `req-core/src/lib.rs:26`; dual licence in `Cargo.toml` with both files present; explicit annotations on every local and lambda parameter in the change; `standards::crate_roots_forbid_unsafe_code`, `the_licence_is_dual_and_present`; `cargo clippy -- -D warnings` clean |
| R34 | fulfilled | `req-core/src/mint.rs:plan_mint` returns a total `MintPlan` or an error and writes nothing; `src/fsio.rs:write_all` runs only after it, each file through temp + rename; scenarios *A set whose second document refuses leaves the first byte-unchanged*, *A set with nothing wrong in it writes every document*; units `mint::tests::one_refusing_document_means_no_plan_at_all`, `run::tests::a_refusing_mint_writes_no_document_at_all`, `fsio::tests::a_write_replaces_the_file_and_leaves_no_temporary` |
| R35 | fulfilled | `features/*.feature` run from one `#[tokio::test]` with `.fail_on_skipped()`; 62 colocated `req-core` unit tests, every one labelled `// zero:` / `// one:` / `// many:`, each at cyclomatic complexity 1; `standards::the_acceptance_suite_cannot_pass_by_skipping`, `the_domain_carries_labelled_colocated_unit_tests` |
| R36 | fulfilled | every scenario carries its `@req.acc.…` tag; `standards::every_scenario_carries_a_tag`, `every_acceptance_id_is_cited_by_a_test`; `.da/gate` "all 17 acceptance ids are cited", measured green |
| R37 | fulfilled | `README.md` unchanged and still exact; `standards::the_readme_states_what_a_green_run_certifies` |
| R38 | fulfilled | scenario *One unminted requirement gains an id while the minted one stays byte-identical*; `req-core/src/splice.rs` splices by byte offset rather than re-serialising, unit `splice::tests::splicing_leaves_every_other_byte_where_it_was` |
| R39 | fulfilled | doctest pair in `req-core/doctests/mint_once.md` — the must-compile half **and** the `compile_fail` half both pass, so the pair is non-vacuous |
| R40 | fulfilled | `domain_api::a_narrowed_mint_never_reissues_an_id_that_is_live_elsewhere` (same seed, same document, different answer once the id is live elsewhere) |
| R41 | fulfilled | scenario *A retired child number is never reused* (`.1` + `.3` ⇒ `.4`, and no `.2`); unit `mint::tests::a_retired_child_number_is_never_reissued` |
| R42 | fulfilled | scenario *A set whose second document refuses leaves the first byte-unchanged*; unit `run::tests::a_refusing_mint_writes_no_document_at_all` reads both files back off disk |
| R43 | fulfilled | scenario *The normative fixture produces the normative projection, byte for byte* + the gate's independent `cmp` against `fixtures/requirements.toon` |
| R44 | fulfilled | scenario *Two consecutive runs are byte-identical* + the gate's second-run comparison |
| R45 | fulfilled | scenario *Shuffling the requirements in the source does not move a single byte*; property `the_projection_does_not_depend_on_document_order` |
| R46 | fulfilled | scenarios *A reason with no special character is still quoted*, *…comma and a quote…doubled*; property `a_reason_is_always_quoted_and_its_quotes_are_doubled` |
| R47 | fulfilled | scenario *A document with no exempt requirement still emits the exempt table*; `req-core/src/toon.rs:emit` emits all three headers unconditionally |
| R48 | fulfilled | scenario *One mutated id is a finding, named in the diff on stderr*; `src/report.rs:diff`; units `report::tests::a_diff_names_the_line_that_moved_on_both_sides`, `run::tests::check_reports_agreement_and_drift_without_writing` |
| R49 | fulfilled | `src/run.rs:run_check` maps a missing committed file to `Failure::MissingProjection` (exit 2) and never writes one; scenario *A missing committed projection is a tool error, not a first run*; unit `run::tests::a_missing_committed_projection_is_a_failure_and_writes_nothing` |
| R50 | fulfilled | scenarios *Two requirements sharing an id…*, *Two documents sharing an id…*; `ReqError::DuplicateId` carries both locations |
| R51 | fulfilled | scenario *A criterion under the wrong parent is refused, naming both parents*; `ReqError::WrongParent` carries criterion, named parent and enclosing requirement |
| R52 | fulfilled | scenario *An ordered acceptance list is refused, and the error explains why*; the message states the ordinal-renumbering hazard in words the scenario greps for |
| R53 | fulfilled | scenario *An exempt requirement with no reason is refused* (plus the empty-reason and reason-without-exemption cases) |
| R54 | fulfilled | scenario *A dot in the prefix is refused, because a dot separates the hierarchy* |

**Zero `partial`, zero `missing`. 54 of 54 rows fulfilled.**

## Decisions this stage took that the tests left open

The test plan §6 says the payload shape of `--format json` is stage 03's call, and the design
§4.1/§4.7 named two refusal classes without naming their messages. Recorded here so nothing
looks accidental:

1. **`--format json` payload.** `mint` carries `minted` (the ids) and `documents` (the paths
   it rewrote); `generate` carries `documents` (how many were projected); `check` carries
   `verdict` (`clean` / `drift`). `mode` and `exit` are first in every one of them, in that
   order, which is what the tests pin.
2. **An unaddressed construct is exit 2 at `generate`/`check` time** (`ReqError::NotAddressed`).
   The alternative — dropping the row — would report a clean projection over a requirement
   nobody can cite, which is the exact false green the tool exists to remove.
3. **An addressed criterion under an unaddressed requirement is exit 2**
   (`ReqError::OrphanCriterion`): its id names a parent that does not exist, and the next mint
   would silently give the requirement a *different* id, orphaning the criterion for good.
4. **A requirement id carrying a child path is a malformed id**, for the same reason R23 makes
   position and id one authority.
5. **A heading with no text at all is not a requirement.** There is nothing to address and
   nothing to mint a title from.
6. **`generate` and `check` read only the matched documents.** The glob decides what is
   projected; the *whole* set only ever decides what ids are live, which is a mint concern
   (R20). Projecting an unmatched document would make `req generate a.req.md` write rows the
   operator did not ask for.

## Repair round 1 — the mutation step now runs, and every row stays fulfilled

Round 1 handed stage 04 a RED gate on `cargo-mutants`, with a message that named the wrong
cause:

```
ERROR cargo build failed in an unmutated tree, so no mutants were tested
  Caused by: failed to read `/tmp/hashid/Cargo.toml`
  FAIL: cargo-mutants found surviving mutants
```

Zero mutants had run. `cargo-mutants` builds in a **copy** of the tree placed under `TMPDIR`,
and `hashid` is a path dependency one level above the workspace root — SPEC.md pins it there
and ledger row R18 restates it. From a copy in `/tmp`, `../hashid` is `/tmp/hashid`, which
does not exist, so the unmutated baseline never built and the gate's strongest check reported
a verdict it had not measured.

The cause is the scratch copy's surroundings, not the dependency and not the tests, so that is
what was fixed — in `.da/gate`, in the step that invokes the tool. The step now creates a
scratch directory, links into it every out-of-tree `path = "../…"` dependency the manifests
declare (derived from the manifests, not hard-coded to `hashid`), and points `TMPDIR` at it,
so the copy resolves exactly what this tree resolves. The failure message now distinguishes a
surviving mutant from a tree that would not build. No pass criterion moved: same command, same
diff scope, same "any failure is a failure" rule.

`--in-place` — the remedy `cargo-mutants` documents for this situation — was rejected: it
mutates the live worktree, so an interrupted gate can leave a mutated source file behind for
stage 05 to commit. A referee must not be able to corrupt the thing it judges.

Measured after the change:

```
$ ./.da/gate      # exit 0
=== cargo-mutants (diff-scoped against HEAD) ===
Found 78 mutants to test
ok       Unmutated baseline
78 mutants tested: 68 caught, 10 unviable
  OK: cargo-mutants
```

Zero survivors, on the diff the gate itself computed. (The first pass of this measurement, in
round 1, found two — `src/run.rs`, where the `check` verdict line could say "findings" on a
clean run with nothing noticing. The assertions that kill them are in
`run::tests::check_reports_agreement_and_drift_without_writing` and ship with this change.)

No `R…` row changed in this round: the ledger was walked again against `git diff HEAD` and all
54 rows remain `fulfilled` on the evidence listed above, every one of it a test that runs.
