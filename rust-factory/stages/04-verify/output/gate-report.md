# Gate report — stage 04-verify

## Verdict

**GATE GREEN** (exit code 0)

## Gate identity

| Field | Value |
|-------|-------|
| Gate that ran | `./.da/gate` (project-owned; dispatcher case 1: present and executable) |
| sha256 | `6fc6d2831d0eaa5a60eb08d8ece3f9bf590670d15a01d408102e7d45d0426b36` |
| sha256 verified | before the run and again after it — identical, so the bar did not change under the verdict |
| Invoked from | `/home/elendal/code/tools/req` (the worktree, as the gate requires) |
| Worktree HEAD | `8c6da5b1f4b6b371d87d691775075f13f2b11bf3` (unchanged across the run) |
| Mutation base | `HEAD` — this gate takes its base from `DA_BASE` (set explicitly to `HEAD` for this run, which is also the gate's default); `../run.json` is not consulted by this gate by design. The log line "diff-scoped against HEAD" confirms the base actually used, and it matches the pipeline's stated base commit. |
| Exit code | 0 |

The skill's `gate.sh` dispatcher is absent from this tree; the dispatcher logic was carried
out by the verify stage itself, per the stage instructions. `.da/gate` was found present and
executable, so the project's own bar ran — no fallback to `default-gate.sh`.

Note: a previous gate report in this folder recorded GATE RED from an earlier version of
`.da/gate` (sha256 `e7e69495…`), whose cargo-mutants baseline could not build because the
copied tree lost the out-of-tree `../hashid` path dependency. The current gate (sha256
`6fc6d283…`) mirrors out-of-tree path dependencies into a scratch `TMPDIR` so the copy
resolves what the worktree resolves. This run shows that fix working: the baseline built and
all mutants were actually tested. The verifier changed nothing — the gate was already in this
state when this stage started.

## Step results

| Step | Result |
|------|--------|
| required tools (cargo, hex-lint, effect-audit, cargo-mutants) | OK — all four present |
| tests (`cargo test --workspace --quiet`) | OK — 27 + 1 (59 cucumber scenarios, 308 steps) + 9 + 62 + 6 + 4 + 2 passed, 0 failed |
| clippy (`-D warnings`) | OK |
| hex-lint (crate-role edges) | OK — 2 workspace packages, 0 active violations |
| effect-audit (functional-core purity) | OK — 1 domain crate clean |
| fixture is normative (byte-for-byte + byte-stability) | OK |
| acceptance ids cited by scenario tag | OK — all 17 cited |
| cargo-mutants (diff-scoped against HEAD) | OK — baseline built; 78 mutants tested: 68 caught, 10 unviable, 0 missed |

## Skipped steps

None. No step reported SKIP. The one SKIP branch this gate has (empty diff against the base —
nothing to mutate) did not trigger: the diff against HEAD was non-empty and 78 mutants were
found and tested.

## Distrust check on the green

Exit 0 is the convenient result, so it was verified rather than trusted:

- the cargo-mutants step shows `ok Unmutated baseline` followed by
  `78 mutants tested: 68 caught, 10 unviable` — a real measurement (68 + 10 = 78, zero
  missed), not the earlier run's unmeasured verdict;
- a scan of the full log for `FAIL`, `SKIP`, `ERROR`, `missed` found no failure and no skip;
- the gate file's sha256 was identical before and after the run;
- worktree HEAD was identical before and after the run.

## Verbatim gate output (stdout + stderr, unedited)

The final `EXIT_CODE=0` line was appended by the capture wrapper
(`echo "EXIT_CODE=$?"`), not printed by the gate itself; the gate prints no verdict line by
design — the dispatcher renders it.

```text
=== required tools ===
  OK: cargo
  OK: hex-lint
  OK: effect-audit
  OK: cargo-mutants

=== tests ===

running 27 tests
...........................
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s


running 1 test
Feature: check — the committed projection is compared, never repaired
  Scenario: A committed projection that agrees is clean
   ✔  Given a document "a.req.md" containing:
   ✔  And a file "requirements.toon" containing:
   ✔  When I run req "check --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And stderr is empty
   ✔  And stdout is not empty
   ✔  And "requirements.toon" is byte-unchanged
  Scenario: One mutated id is a finding, named in the diff on stderr
   ✔  Given a document "a.req.md" containing:
   ✔  And a file "requirements.toon" containing:
   ✔  When I run req "check --out requirements.toon"
   ✔  Then the exit code is 1
   ✔  And stderr contains "req-x-8cda.9"
   ✔  And stderr contains "req-x-8cda.1"
   ✔  And "requirements.toon" is byte-unchanged
  Scenario: Two mutated rows are both named
   ✔  Given a document "a.req.md" containing:
   ✔  And a file "requirements.toon" containing:
   ✔  When I run req "check --out requirements.toon"
   ✔  Then the exit code is 1
   ✔  And stderr contains "req-x-8cda.7"
   ✔  And stderr contains "req-x-8cda.8"
  Scenario: A missing committed projection is a tool error, not a first run
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "check --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "requirements.toon"
   ✔  And "requirements.toon" does not exist
  Scenario: The json verdict for drift goes to stdout while the diff goes to stderr
   ✔  Given a document "a.req.md" containing:
   ✔  And a file "requirements.toon" containing:
   ✔  When I run req "check --out requirements.toon --format json"
   ✔  Then the exit code is 1
   ✔  And stdout has the json field "mode" with value "check"
   ✔  And stdout has the json number "exit" with value 1
   ✔  And stderr contains "req-x-9zzz"
Feature: the shell — which files are read, and which stream carries what
  Scenario: No matching document projects three empty tables
   ✔  Given a file "notes.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" is:
  Scenario: One matching document at the invocation directory is read
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" contains "req-x-8cda,test"
  Scenario: Many matching documents are read, including nested ones
   ✔  Given a document "a.req.md" containing:
   ✔  And a document "sub/b.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" contains "req-x-8cda,test"
   ✔  And "requirements.toon" contains "req-x-q11c,test"
  Scenario: A file that is not a `.req.md` is invisible
   ✔  Given a document "a.req.md" containing:
   ✔  And a file "notes.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" does not contain "req-x-q11c"
  Scenario: There is no upward search out of the invocation directory
   ✔  Given a document "a.req.md" containing:
   ✔  And a document "sub/b.req.md" containing:
   ✔  And the working directory is "sub"
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "sub/requirements.toon" contains "req-x-q11c,test"
   ✔  And "sub/requirements.toon" does not contain "req-x-8cda"
  Scenario: An unknown flag is a tool error and says nothing on stdout
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --root . --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stdout is empty
   ✔  And stderr contains "--root"
   ✔  And "requirements.toon" does not exist
  Scenario: The json verdict of a clean generate goes to stdout
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon --format json"
   ✔  Then the exit code is 0
   ✔  And stdout has the json field "mode" with value "generate"
   ✔  And stdout has the json number "exit" with value 0
   ✔  And stderr is empty
  Scenario: The json verdict of a mint goes to stdout
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "mint --format json"
   ✔  Then the exit code is 0
   ✔  And stdout has the json field "mode" with value "mint"
   ✔  And stdout has the json number "exit" with value 0
   ✔  And stderr is empty
  Scenario: A mint run with no matching document is clean and silent on stderr
   ✔  Given a file "notes.md" containing:
   ✔  When I run req "mint"
   ✔  Then the exit code is 0
   ✔  And stderr is empty
Feature: the document — what counts as a requirement, and what is only prose
  Scenario: A requirement with no attribute is verified by test
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" contains "req-x-8cda,test"
  Scenario: A requirement with one attribute states the default explicitly
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" contains "req-x-8cda,test"
  Scenario: A requirement with both attributes is exempt with its reason
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" contains "req-x-q11c,exempt"
  Scenario: A key-looking line after a blank line is prose, not an attribute
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" contains "req-x-8cda,test"
   ✔  And "requirements.toon" contains "criteria_exempt[0]{id,requirement,reason}:"
  Scenario: A code span that is not the first inline element leaves the heading unminted
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "mint"
   ✔  Then the exit code is 0
   ✔  And every requirement in "a.req.md" carries an id
   ✔  And "a.req.md" contains "`submitted`"
  Scenario: A heading that is not an `##` heading is not a requirement
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" is:
  Scenario: A prefix that hashid will not parse is refused
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "Order Intake"
  Scenario: Every cited criterion id is literally present in the source
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "a.req.md" contains "req-x-8cda.1"
   ✔  And "a.req.md" contains "req-x-8cda.2"
   ✔  And "requirements.toon" contains "req-x-8cda.1,req-x-8cda"
Feature: generate — the projection is a function of the ids alone
  Scenario: The normative fixture produces the normative projection, byte for byte
   ✔  Given the normative fixture at "order-intake.req.md"
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" matches the normative projection
  Scenario: Two consecutive runs are byte-identical
   ✔  Given the normative fixture at "order-intake.req.md"
   ✔  When I run req "generate --out requirements.toon"
   ✔  And I remember "requirements.toon"
   ✔  And I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" is byte-identical to what I remembered
  Scenario: Shuffling the requirements in the source does not move a single byte
   ✔  Given a document "one.req.md" containing:
   ✔  And a document "two.req.md" containing:
   ✔  When I run req "generate one.req.md --out first.toon"
   ✔  And I run req "generate two.req.md --out second.toon"
   ✔  Then the exit code is 0
   ✔  And "first.toon" is byte-identical to "second.toon"
   ✔  And "first.toon" is:
  Scenario: Child numbers order numerically, so .2 precedes .10
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" is:
  Scenario: A document with no requirement still emits three empty tables
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" is:
  Scenario: A requirement with no acceptance list emits an empty criteria table
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" is:
  Scenario: A document with no exempt requirement still emits the exempt table
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" is:
  Scenario: Many rows in every table, each count equal to its rows
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" is:
  Scenario: A reason with no special character is still quoted
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" is:
  Scenario: A reason holding a comma and a quote round-trips with the quote doubled
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 0
   ✔  And "requirements.toon" is:
  Scenario: Changing prose changes nothing in the projection
   ✔  Given a document "one.req.md" containing:
   ✔  And a document "two.req.md" containing:
   ✔  When I run req "generate one.req.md --out first.toon"
   ✔  And I run req "generate two.req.md --out second.toon"
   ✔  Then the exit code is 0
   ✔  And "first.toon" is byte-identical to "second.toon"
Feature: mint — an address for everything that has none, exactly once
  Scenario: One unminted requirement gains an id while the minted one stays byte-identical
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "mint"
   ✔  Then the exit code is 0
   ✔  And "a.req.md" contains "## `req-x-8cda` — The system shall accept a submitted order"
   ✔  And every requirement in "a.req.md" carries an id
  Scenario: Many unminted requirements across many documents are all addressed
   ✔  Given a document "a.req.md" containing:
   ✔  And a document "b.req.md" containing:
   ✔  When I run req "mint"
   ✔  Then the exit code is 0
   ✔  And every requirement in "a.req.md" carries an id
   ✔  And every requirement in "b.req.md" carries an id
   ✔  And "a.req.md" carries 2 distinct ids
   ✔  And "b.req.md" carries 1 distinct ids
  Scenario: A document with nothing to mint is left byte-unchanged
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "mint"
   ✔  Then the exit code is 0
   ✔  And "a.req.md" is byte-unchanged
  Scenario: A second mint run changes nothing the first run wrote
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "mint"
   ✔  And I remember "a.req.md"
   ✔  And I run req "mint"
   ✔  Then the exit code is 0
   ✔  And "a.req.md" is byte-identical to what I remembered
  Scenario: mint prints what it minted, on stdout
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "mint"
   ✔  Then the exit code is 0
   ✔  And stdout contains "a.req.md"
   ✔  And stderr is empty
  Scenario: A run that mints nothing lists no id
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "mint"
   ✔  Then the exit code is 0
   ✔  And stdout does not contain "req-x-8cda"
   ✔  And stderr is empty
  Scenario: The first criterion of a requirement takes child number one
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "mint"
   ✔  Then the exit code is 0
   ✔  And "a.req.md" contains "`req-x-8cda.1`"
   ✔  And every acceptance criterion in "a.req.md" carries an id
  Scenario: A second criterion takes the number after the one already there
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "mint"
   ✔  Then the exit code is 0
   ✔  And "a.req.md" contains "`req-x-8cda.2`"
   ✔  And every acceptance criterion in "a.req.md" carries an id
  Scenario: A retired child number is never reused
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "mint"
   ✔  Then the exit code is 0
   ✔  And "a.req.md" contains "`req-x-8cda.4`"
   ✔  And "a.req.md" does not contain "`req-x-8cda.2`"
   ✔  And every acceptance criterion in "a.req.md" carries an id
  Scenario: A narrowed glob never issues an id that is live in an unmatched document
   ✔  Given a document "a.req.md" containing:
   ✔  And a document "b.req.md" containing:
   ✔  When I run req "mint a.req.md"
   ✔  Then the exit code is 0
   ✔  And "b.req.md" is byte-unchanged
   ✔  And "a.req.md" does not contain "req-x-8cda"
   ✔  And every requirement in "a.req.md" carries an id
  Scenario: A set whose second document refuses leaves the first byte-unchanged
   ✔  Given a document "a.req.md" containing:
   ✔  And a document "b.req.md" containing:
   ✔  When I run req "mint"
   ✔  Then the exit code is 2
   ✔  And "a.req.md" is byte-unchanged
   ✔  And "b.req.md" is byte-unchanged
   ✔  And stderr contains "b.req.md"
  Scenario: A set with nothing wrong in it writes every document
   ✔  Given a document "a.req.md" containing:
   ✔  And a document "b.req.md" containing:
   ✔  When I run req "mint"
   ✔  Then the exit code is 0
   ✔  And every requirement in "a.req.md" carries an id
   ✔  And every requirement in "b.req.md" carries an id
Feature: refusal — exit 2 when no conforming projection can be written
  Scenario: A dot in the prefix is refused, because a dot separates the hierarchy
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "req.x"
   ✔  And stderr contains "a.req.md"
   ✔  And stdout is empty
   ✔  And "requirements.toon" does not exist
  Scenario: Two requirements sharing an id inside one document are refused
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "req-x-8cda"
   ✔  And stderr contains "a.req.md"
   ✔  And "requirements.toon" does not exist
  Scenario: Two documents sharing an id are refused, and both are named
   ✔  Given a document "a.req.md" containing:
   ✔  And a document "b.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "req-x-8cda"
   ✔  And stderr contains "a.req.md"
   ✔  And stderr contains "b.req.md"
  Scenario: A criterion under the wrong parent is refused, naming both parents
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "req-x-9zzz.1"
   ✔  And stderr contains "req-x-9zzz"
   ✔  And stderr contains "req-x-8cda"
  Scenario: A relative marker on a criterion is refused, because the id must be greppable
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "a.req.md"
  Scenario: A criterion two levels deep is refused
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "req-x-8cda.1.2"
  Scenario: An ordered acceptance list is refused, and the error explains why
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "a.req.md"
   ✔  And stderr contains "renumber"
  Scenario: An exempt requirement with no reason is refused
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "req-x-q11c"
   ✔  And stderr contains "verification-reason"
  Scenario: An exempt requirement with an empty reason is refused
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "req-x-q11c"
  Scenario: A requirement that is not exempt but carries a reason is refused
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "req-x-8cda"
   ✔  And stderr contains "verification-reason"
  Scenario: A verification value outside the closed set is refused, naming the value
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "manual"
  Scenario: An attribute key outside the closed set is refused, naming the key
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "verifcation"
  Scenario: A document with no prefix in its frontmatter is unparseable
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "generate --out requirements.toon"
   ✔  Then the exit code is 2
   ✔  And stderr contains "prefix"
   ✔  And stderr contains "a.req.md"
  Scenario: A refusal in mint writes nothing and reports nothing on stdout
   ✔  Given a document "a.req.md" containing:
   ✔  When I run req "mint"
   ✔  Then the exit code is 2
   ✔  And stdout is empty
   ✔  And stderr contains "req.x"
   ✔  And "a.req.md" is byte-unchanged
[Summary]
6 features
59 scenarios (59 passed)
308 steps (308 passed)
.
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.60s


running 9 tests
.........
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s


running 62 tests
..............................................................
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s


running 6 tests
......
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 4 tests
....
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s


running 2 tests
..
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s

  OK: tests

=== clippy ===
  OK: clippy

=== hex-lint (crate-role edges) ===
hex-lint: clean (2 workspace packages, 0 active violation(s) all sanctioned by 0 exception(s))
  OK: hex-lint (crate-role edges)

=== effect-audit (functional-core purity) ===
effect-audit: 1 domain crate(s) clean — functional core holds.
  OK: effect-audit (functional-core purity)

=== fixture is normative ===
  OK: generate reproduces fixtures/requirements.toon byte-for-byte
  OK: two consecutive generate runs are byte-identical

=== acceptance ids are cited by a scenario tag ===
  OK: all 17 acceptance ids are cited

=== cargo-mutants (diff-scoped against HEAD) ===
Found 78 mutants to test
ok       Unmutated baseline
78 mutants tested: 68 caught, 10 unviable
  OK: cargo-mutants

EXIT_CODE=0
```
