# Atomizer — how this flow decomposes its test plan for adversarial review

Decompose the test plan into independently-verifiable scenarios. You **enumerate**; you do
not author, and you do not select.

- **Every scenario the test plan declared gets an entry — every kind, not only the Gherkin
  ones.** `references/testing.md` mandates Gherkin *and* property *and* colocated unit tests,
  so a plan legitimately carries all three, plus doctests where a rule is proven at the type
  level. A unit test is where a vacuous assertion hides most easily and where no Gherkin
  scenario reaches; skipping those hands the reviewer the easy half and reports a pass.
- A property test counts as one scenario: its Given is the input domain, its When is "any
  generated input", its Then is the invariant.
- A doctest pair counts as one scenario: its Given is the type, its When is the call that must
  not compile, its Then is the compile failure.
- Do not merge distinct zero/one/many cases into one entry; each is its own scenario (two
  counts as many, and gets its own line).
- Do not invent a scenario that is in neither the test plan nor the worktree's tests. Finding
  a real scenario the plan failed to record is useful — add it.

## Ids

**Copy the test plan's scenario id verbatim.** The id is `R<n>-<case>` style (e.g. `R3-zero`)
so a verdict traces back to the requirement ledger, but its exact text is the plan's to choose,
not yours to improve.

The engine checks your set against the plan by id. A re-derived id — the same scenario under a
shorter or tidier name — is indistinguishable from a dropped scenario, and blocks the run.
