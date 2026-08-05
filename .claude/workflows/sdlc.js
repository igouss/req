// sdlc — the directory algorithm as one deterministic pipeline.
//
// Model split (the reason this file exists):
//   fable  — design, design review, the gate run, the adversarial review.  Judgement.
//   opus   — tests, implement, repair, commit.                             Construction.
//
// The stage contracts in <runDir>/stages/*/CONTEXT.md are authoritative. This script routes;
// it never restates a contract. Change a stage's rules there, not here.
//
// This script IS the engine. The da-run skill ships engine/bin/run and a gate.sh dispatcher;
// neither is present in this tree (the skill folder is empty), so:
//   - the gate dispatcher rule (.da/gate > default-gate.sh, fail closed on non-executable)
//     is carried in the gate prompt below. This repo now has a .da/gate, so the dispatcher
//     takes its FIRST branch and the generic fallback never runs;
//   - "seal" becomes "git add -N ." in the implement stage, which is what the gate's diff
//     scoping actually needs — untracked files are invisible to git diff <base>.
// If bin/run later lands, delete both workarounds and call it.
//
// Workflow scripts are plain JavaScript. The house rule about explicit type annotations is a
// Rust rule; TypeScript syntax fails to parse here. The schemas below carry the types instead.

export const meta = {
  name: 'sdlc',
  description: 'Directory-algorithm SDLC run — design and verification on fable, tests/implement/commit on opus',
  // One literal, no concatenation: the loader parses `meta` statically and rejects any
  // expression node, so a `+` here fails the whole script with "meta must be a pure literal".
  whenToUse: 'Advancing a frozen spec into a verified, committed Rust change through the rust-factory stages. Pass args: {spec, worktree, runDir, baseCommit, maxRepairRounds, attempts, adversarialAgents}.',
  phases: [
    { title: 'Design', detail: 'ECB design + R1..Rn requirement ledger from the spec', model: 'fable' },
    { title: 'Design review', detail: 'adversarial read of the ledger against the spec', model: 'fable' },
    { title: 'Tests', detail: 'red Gherkin / property / unit tests from the ledger', model: 'opus' },
    { title: 'Implement', detail: 'make the tests green inside the quality floor; repair rounds land here', model: 'opus' },
    { title: 'Gate', detail: 'the mechanical gate, verbatim; no repair inside it', model: 'fable' },
    { title: 'Adversarial review', detail: 'one verdict per scenario plus a holistic pass', model: 'fable' },
    { title: 'Commit', detail: 'one scoped commit on the run branch', model: 'opus' },
  ],
}

// ---------------------------------------------------------------- configuration

const JUDGE = 'fable' // design + every verification dispatch
const BUILD = 'opus'  // tests, implement, repair, commit

const a = args || {}
const RUN_DIR = a.runDir || 'rust-factory'
const SPEC = a.spec || 'SPEC.md'
const WORKTREE = a.worktree || '.'
const BASE = a.baseCommit || 'HEAD'
const MAX_REPAIRS = a.maxRepairRounds === undefined ? 2 : a.maxRepairRounds
const DESIGN_REVISIONS = a.designRevisions === undefined ? 1 : a.designRevisions
const ATTEMPTS = a.attempts || 1
const ADVERSARIAL_AGENTS = a.adversarialAgents || 3
// Parallel attempts run in isolated worktrees, so the winning code is NOT in the main tree.
// Each attempt drops a patch here (outside every worktree) and a graft agent applies the winner.
const PATCH_DIR = a.patchDir || '/tmp/da-attempts'

const OUT = (stageDir) => `${RUN_DIR}/stages/${stageDir}/output`
const CONTRACT = (stageDir) => `${RUN_DIR}/stages/${stageDir}/CONTEXT.md`

// ---------------------------------------------------------------- schemas

const STEER = {
  type: ['string', 'null'],
  description:
    'Set ONLY on a load-bearing ambiguity you must not guess: the text you wrote to output/STEER-REQUEST.md. ' +
    'Null otherwise. Setting this parks the whole run for the operator.',
}

const DESIGN_SCHEMA = {
  type: 'object',
  additionalProperties: false,
  required: ['artifact_path', 'ledger', 'ports', 'audit_passed', 'steer_request'],
  properties: {
    artifact_path: { type: 'string' },
    ledger: {
      type: 'array',
      items: {
        type: 'object',
        additionalProperties: false,
        required: ['id', 'source_id', 'statement', 'ecb_role', 'verification_mode'],
        properties: {
          id: { type: 'string', description: 'R1..Rn' },
          source_id: { type: 'string', description: 'the acceptance id or spec anchor this row comes from' },
          statement: { type: 'string' },
          ecb_role: { enum: ['entity', 'control', 'boundary'] },
          verification_mode: { enum: ['host-test', 'operator-witness'] },
        },
      },
    },
    ports: { type: 'array', items: { type: 'string' } },
    audit_passed: { type: 'boolean', description: 'coverage, verification, direction, fit, purity all pass' },
    steer_request: STEER,
  },
}

const DESIGN_REVIEW_SCHEMA = {
  type: 'object',
  additionalProperties: false,
  required: ['verdict', 'findings'],
  properties: {
    verdict: { enum: ['pass', 'revise'] },
    findings: {
      type: 'array',
      items: {
        type: 'object',
        additionalProperties: false,
        required: ['check', 'detail', 'evidence'],
        properties: {
          check: { enum: ['coverage', 'verification', 'direction', 'fit', 'purity'] },
          detail: { type: 'string' },
          evidence: { type: 'string', description: 'the spec line or ledger row that proves it' },
        },
      },
    },
  },
}

const TESTS_SCHEMA = {
  type: 'object',
  additionalProperties: false,
  required: ['artifact_path', 'scenarios', 'witness_only', 'red_evidence', 'audit_passed', 'steer_request'],
  properties: {
    artifact_path: { type: 'string' },
    scenarios: {
      type: 'array',
      items: {
        type: 'object',
        additionalProperties: false,
        required: ['id', 'ledger_id', 'kind', 'file', 'tag'],
        properties: {
          id: { type: 'string', description: 'R<n>-<case> style, e.g. R3-zero' },
          ledger_id: { type: 'string' },
          kind: { enum: ['gherkin', 'property', 'unit'] },
          file: { type: 'string' },
          tag: { type: 'string', description: 'the acceptance id tagged on the scenario' },
        },
      },
    },
    witness_only: { type: 'array', items: { type: 'string' }, description: 'ledger ids left to the operator, with their manual check' },
    red_evidence: { type: 'string', description: 'quoted failing output proving the suite is red for the right reason' },
    audit_passed: { type: 'boolean' },
    steer_request: STEER,
  },
}

const IMPLEMENT_SCHEMA = {
  type: 'object',
  additionalProperties: false,
  required: ['completeness', 'files_touched', 'audit_passed', 'steer_request'],
  properties: {
    completeness: {
      type: 'array',
      items: {
        type: 'object',
        additionalProperties: false,
        required: ['ledger_id', 'status', 'evidence'],
        properties: {
          ledger_id: { type: 'string' },
          status: { enum: ['fulfilled', 'partial', 'missing'] },
          evidence: { type: 'string', description: 'file:line, or the now-green test' },
        },
      },
    },
    files_touched: { type: 'array', items: { type: 'string' } },
    audit_passed: { type: 'boolean' },
    steer_request: STEER,
  },
}

// An isolated attempt owes one extra thing: the patch that carries its work out of its worktree.
const ATTEMPT_SCHEMA = {
  type: 'object',
  additionalProperties: false,
  required: ['completeness', 'files_touched', 'audit_passed', 'steer_request', 'patch_path', 'worktree_path'],
  properties: {
    ...IMPLEMENT_SCHEMA.properties,
    patch_path: { type: 'string', description: 'absolute path of the patch this attempt wrote' },
    worktree_path: { type: 'string', description: 'absolute path of the isolated worktree it built in' },
  },
}

const JUDGE_SCHEMA = {
  type: 'object',
  additionalProperties: false,
  required: ['winner_index', 'reason', 'grafts'],
  properties: {
    winner_index: { type: 'integer' },
    reason: { type: 'string' },
    grafts: { type: 'array', items: { type: 'string' }, description: 'ideas worth taking from the losing attempts' },
  },
}

const GATE_SCHEMA = {
  type: 'object',
  additionalProperties: false,
  required: ['verdict', 'exit_code', 'gate_ran', 'gate_sha256', 'failing_steps', 'skipped_steps', 'mutation_base', 'report_path'],
  properties: {
    verdict: { enum: ['GATE GREEN', 'GATE RED'] },
    exit_code: { type: 'integer' },
    gate_ran: { type: 'string', description: 'path of the gate script that actually ran' },
    gate_sha256: { type: 'string' },
    failing_steps: { type: 'array', items: { type: 'string' } },
    skipped_steps: { type: 'array', items: { type: 'string' }, description: 'a SKIP is reported, never hidden' },
    mutation_base: { type: 'string', description: 'the base cargo-mutants scoped its diff to, or "n/a"' },
    report_path: { type: 'string' },
  },
}

const ATOMIZE_SCHEMA = {
  type: 'object',
  additionalProperties: false,
  required: ['scenarios'],
  properties: {
    scenarios: {
      type: 'array',
      items: {
        type: 'object',
        additionalProperties: false,
        required: ['id', 'file', 'given', 'when', 'then'],
        properties: {
          id: { type: 'string', description: "the test plan's scenario id for this case, reused verbatim" },
          file: { type: 'string' },
          given: { type: 'string' },
          when: { type: 'string' },
          then: { type: 'string' },
        },
      },
    },
  },
}

const VERDICTS_SCHEMA = {
  type: 'object',
  additionalProperties: false,
  required: ['verdicts'],
  properties: {
    verdicts: {
      type: 'array',
      items: {
        type: 'object',
        additionalProperties: false,
        required: ['id', 'violated', 'defect_class', 'evidence'],
        properties: {
          id: { type: 'string' },
          violated: { type: 'boolean' },
          defect_class: {
            type: 'string',
            description: 'none | vacuous-assertion | wrong-behaviour | missing-case | test-weakened | spec-drift',
          },
          evidence: { type: 'string', description: 'file:line in the implementation or the test' },
        },
      },
    },
  },
}

const HOLISTIC_SCHEMA = {
  type: 'object',
  additionalProperties: false,
  required: ['verdict', 'reason', 'gaps'],
  properties: {
    verdict: { enum: ['fully', 'partial', 'no'] },
    reason: { type: 'string' },
    gaps: { type: 'array', items: { type: 'string' } },
  },
}

const COMMIT_SCHEMA = {
  type: 'object',
  additionalProperties: false,
  required: ['sha', 'subject', 'record_path'],
  properties: {
    sha: { type: 'string' },
    subject: { type: 'string', description: 'scope: imperative, lowercase' },
    record_path: { type: 'string' },
  },
}

// ---------------------------------------------------------------- helpers

const preamble =
  `You are one stage of the directory algorithm.\n` +
  `Working directory: ${WORKTREE} (the target project worktree, on the run branch).\n` +
  `Run folder: ${RUN_DIR}\n` +
  `Frozen spec: ${SPEC}\n` +
  `Base commit for every diff: ${BASE}\n\n` +
  `Read your stage contract and follow it exactly. Load ONLY what its Inputs table names — ` +
  `loading more context makes the output worse. The house standards live in ${RUN_DIR}/references/ ` +
  `and are the only authority on how to build; never copy another stage's output as a template.\n\n` +
  `Steering: on a load-bearing ambiguity you must not guess, follow ${RUN_DIR}/references/steering.md — ` +
  `write output/STEER-REQUEST.md, stop, and return it in steer_request. Do not invent an answer.\n`

function parked(stage, note) {
  log(`PARKED at ${stage} — operator steering required`)
  return { status: 'parked', stage, steer_request: note }
}

function died(stage) {
  log(`FAILED at ${stage} — the agent returned nothing`)
  return { status: 'failed', stage }
}

function chunk(items, buckets) {
  const size = Math.max(1, Math.ceil(items.length / buckets))
  const out = []
  let i = 0
  while (i < items.length) {
    out.push(items.slice(i, i + size))
    i = i + size
  }
  return out
}

// ---------------------------------------------------------------- 01 design (fable)

phase('Design')

async function runDesign(revisionNote) {
  return agent(
    `${preamble}\nYour contract: ${CONTRACT('01-design')}\n\n` +
      `Produce the ECB design for this change. The R1..Rn requirement ledger is the completeness ` +
      `backbone of the whole run: every spec requirement AND every acceptance criterion gets a row, ` +
      `an ECB role, and an honest verification mode. A row dropped here is invisible downstream — ` +
      `that is the false green this pipeline exists to prevent.\n\n` +
      `Write ${OUT('01-design')}/design.md, then run the contract's Audit and revise until it passes.\n` +
      (revisionNote ? `\nThe review rejected the previous design. Fix exactly these findings:\n${revisionNote}\n` : ''),
    { label: revisionNote ? 'design:revise' : 'design', phase: 'Design', model: JUDGE, effort: 'high', schema: DESIGN_SCHEMA },
  )
}

let design = await runDesign(null)
if (!design) return died('design')
if (design.steer_request) return parked('design', design.steer_request)

phase('Design review')

let revisionsLeft = DESIGN_REVISIONS
while (true) {
  const review = await agent(
    `${preamble}\nYou are the design reviewer. You did not write this design — attack it.\n\n` +
      `Read ${SPEC}, ${OUT('01-design')}/design.md and ${RUN_DIR}/references/architecture.md.\n` +
      `Apply the Audit table in ${CONTRACT('01-design')} as a checklist and answer one question per row:\n` +
      `  coverage     — enumerate the spec's requirements and acceptance criteria yourself, then diff that\n` +
      `                 list against the ledger. Name every id that is missing.\n` +
      `  verification — is any host-testable row labelled operator-witness to dodge a test?\n` +
      `  direction    — does the domain import a framework, or any I/O?\n` +
      `  fit          — does the design match the code that exists, or a code base it wishes existed?\n` +
      `  purity       — does a clock, disk, network or global sit in the core?\n\n` +
      `Return verdict "revise" if any check fails. Every finding needs evidence: a spec line or a ledger row. ` +
      `Do not soften a finding because the design is otherwise good.`,
    { label: 'design-review', phase: 'Design review', model: JUDGE, effort: 'high', schema: DESIGN_REVIEW_SCHEMA },
  )
  if (!review) return died('design-review')
  if (review.verdict === 'pass') {
    log(`design accepted — ${design.ledger.length} ledger rows`)
    break
  }
  if (revisionsLeft <= 0) {
    log(`design still rejected after ${DESIGN_REVISIONS} revision(s) — stopping before the build`)
    return { status: 'blocked', stage: 'design-review', findings: review.findings }
  }
  revisionsLeft = revisionsLeft - 1
  const note = review.findings.map((f) => `- [${f.check}] ${f.detail} (${f.evidence})`).join('\n')
  design = await runDesign(note)
  if (!design) return died('design:revise')
  if (design.steer_request) return parked('design:revise', design.steer_request)
}

// ---------------------------------------------------------------- 02 tests (opus)

phase('Tests')

const tests = await agent(
  `${preamble}\nYour contract: ${CONTRACT('02-tests')}\n\n` +
    `Walk the ledger in ${OUT('01-design')}/design.md row by row. Every host-test row gets a failing ` +
    `scenario or property; every operator-witness row is recorded witness-only with the manual check — ` +
    `never silently dropped. Cover zero / one / many for every collection and repetition; two counts as many.\n\n` +
    `Tag every scenario with the acceptance id it covers. That tag is the citation the binding checker reads; ` +
    `an untagged scenario proves nothing about the spec.\n\n` +
    `Run the suite and confirm it is RED for the right reason — not vacuous, not unrelated compile noise. ` +
    `Quote that output in red_evidence.\n\n` +
    `Write the tests into the worktree and the plan to ${OUT('02-tests')}/test-plan.md, then run the Audit.`,
  { label: 'tests', phase: 'Tests', model: BUILD, effort: 'high', schema: TESTS_SCHEMA },
)
if (!tests) return died('tests')
if (tests.steer_request) return parked('tests', tests.steer_request)
log(`${tests.scenarios.length} scenarios red, ${tests.witness_only.length} witness-only`)

// ---------------------------------------------------------------- 03 implement (opus)

phase('Implement')

const implementPrompt =
  `${preamble}\nYour contract: ${CONTRACT('03-implement')}\n\n` +
  `The tests are the spec now — do not read the spec's prose for behaviour, and never weaken or ` +
  `delete a test to reach green.\n\n` +
  `Before you claim done, walk the design ledger against git diff ${BASE}. Every row must be reflected: ` +
  `host-test rows proven by a now-green test, operator-witness rows present in code even though the gate ` +
  `cannot see them. A gate that goes green on a subset of the ledger is not done.\n\n` +
  `Finish with git add -N . in the worktree (intent-to-add; do NOT stage content and do NOT commit). ` +
  `Untracked files are invisible to git diff ${BASE}, so the gate's diff-scoped steps — cargo-mutants ` +
  `above all — would silently skip every new file and report a green that mutated nothing. ` +
  `Measured: with intent-to-add the new files appear in git diff ${BASE} with their full content.\n\n` +
  `Write ${OUT('03-implement')}/completeness.md and ${OUT('03-implement')}/change-note.md, then run the Audit.`

let implement
if (ATTEMPTS > 1) {
  log(`parallel-attempts strategy: ${ATTEMPTS} independent implementations, judged on references/rust-standards.md`)
  const attempts = await parallel(
    Array.from({ length: ATTEMPTS }, (unused, i) => () =>
      agent(`${implementPrompt}\n\nYou are attempt ${i + 1} of ${ATTEMPTS}, working in your OWN isolated ` +
        `worktree. Solve it your way; do not converge on an obvious shape because it is obvious.\n\n` +
        `Your worktree is thrown away after this stage, so your work only survives as a patch. Finish with:\n` +
        `  mkdir -p ${PATCH_DIR}\n` +
        `  git add -A && git diff --cached ${BASE} > ${PATCH_DIR}/attempt-${i + 1}.patch\n` +
        `Verify the patch is non-empty and return its absolute path. An empty patch is a lost attempt.`,
        { label: `implement:attempt-${i + 1}`, phase: 'Implement', model: BUILD, effort: 'high', isolation: 'worktree', schema: ATTEMPT_SCHEMA }),
    ),
  )
  const live = attempts.filter(Boolean)
  if (!live.length) return died('implement')
  if (live.length < ATTEMPTS) log(`${ATTEMPTS - live.length} of ${ATTEMPTS} attempts died; judging the ${live.length} that survived`)
  const judged = await agent(
    `${preamble}\nYou are the parallel-attempts judge.\n\n` +
      `Score these ${live.length} implementations against ${RUN_DIR}/references/rust-standards.md and the ` +
      `design ledger. Read each attempt's patch, not just its self-report — an attempt grading its own work ` +
      `is not evidence. Completeness first (zero partial, zero missing rows), then purity of the core, then ` +
      `single responsibility per file. Pick a winner by index (0-based, indexing the list below) and name ` +
      `what is worth grafting from the losers.\n\nAttempts:\n${JSON.stringify(live, null, 2)}`,
    { label: 'implement:judge', phase: 'Implement', model: JUDGE, effort: 'high', schema: JUDGE_SCHEMA },
  )
  if (!judged) return died('implement:judge')
  const winner = live[judged.winner_index] || live[0]
  log(`attempt patch ${winner.patch_path} wins — ${judged.reason}`)
  // The winner's worktree is disposable; land its patch in the real tree before anything verifies it.
  implement = await agent(
    `${implementPrompt}\n\nYou are the graft step. A parallel attempt won; its code is in a disposable ` +
      `worktree and the real tree is still untouched. Land it:\n` +
      `  1. git apply ${winner.patch_path} in ${WORKTREE}. If it does not apply cleanly, resolve by hand ` +
      `     against the design and the tests — never by dropping a hunk.\n` +
      `  2. Apply these grafts from the losing attempts where they genuinely improve the result:\n` +
      `${judged.grafts.map((g) => `     - ${g}`).join('\n') || '     (none)'}\n` +
      `  3. Re-verify the whole design ledger against git diff ${BASE} in the real tree, then git add -A.\n` +
      `Report completeness for the tree as it now stands, not for the attempt you copied from.`,
    { label: 'implement:graft', phase: 'Implement', model: BUILD, effort: 'high', schema: IMPLEMENT_SCHEMA },
  )
} else {
  implement = await agent(implementPrompt, {
    label: 'implement', phase: 'Implement', model: BUILD, effort: 'high', schema: IMPLEMENT_SCHEMA,
  })
}
if (!implement) return died('implement')
if (implement.steer_request) return parked('implement', implement.steer_request)

const shortfall = implement.completeness.filter((r) => r.status !== 'fulfilled')
if (shortfall.length) {
  log(`implement reports ${shortfall.length} unfulfilled ledger row(s) — the gate will run anyway, and the report will say so`)
}

// ---------------------------------------------------------------- 04 verify (fable) + repair (opus)

const gatePrompt =
  `${preamble}\nYour contract: ${CONTRACT('04-verify')}\n\n` +
  `You run the gate. You do NOT fix anything: no source edit, no test edit, no retry with a softer command. ` +
  `A verifier that repairs is a verifier that cannot be trusted.\n\n` +
  `Dispatcher rule (the skill's gate.sh is absent from this tree; carry it out yourself, from ${WORKTREE}):\n` +
  `  1. ${WORKTREE}/.da/gate present AND executable  -> run it; the project owns its bar.\n` +
  `  2. present but NOT executable                   -> FAIL CLOSED. Verdict GATE RED, reason recorded.\n` +
  `     Never fall back silently.\n` +
  `  3. absent                                       -> run ${RUN_DIR}/stages/04-verify/default-gate.sh\n` +
  `     with the worktree as the current directory.\n\n` +
  `Record which gate ran and its sha256, so the report is tamper-evident. Capture stdout and stderr ` +
  `VERBATIM into ${OUT('04-verify')}/gate-report.md — never summarise a failure away. List every step that ` +
  `reported SKIP; a skipped tool is not a pass. The default gate scopes cargo-mutants to git diff against ` +
  `../run.json's base-commit and falls back to HEAD~ when that file is absent (it is absent here) — report ` +
  `the base it actually used, so a wrong scope is visible rather than silent.\n\n` +
  `Render the canonical verdict: exit 0 is GATE GREEN, anything else is GATE RED.`

let gate
let adversarial
let round = 0

while (true) {
  phase('Gate')
  gate = await agent(gatePrompt, { label: `gate:round-${round + 1}`, phase: 'Gate', model: JUDGE, schema: GATE_SCHEMA })
  if (!gate) return died('verify')
  if (gate.skipped_steps.length) log(`gate skipped: ${gate.skipped_steps.join(', ')}`)

  if (gate.verdict === 'GATE RED') {
    if (round >= MAX_REPAIRS) {
      log(`GATE RED after ${round} repair round(s) — stopping. Nothing is committed.`)
      return { status: 'blocked', stage: 'verify', gate, reason: 'repair budget exhausted on a red gate' }
    }
    round = round + 1
    const repaired = await agent(
      `${implementPrompt}\n\nThis is repair round ${round}. The gate is RED. Fix the cause, not the symptom, ` +
        `and never by weakening a test.\n\nFailing steps:\n${gate.failing_steps.join('\n')}\n\n` +
        `Full report: ${gate.report_path}`,
      { label: `repair:gate-round-${round}`, phase: 'Implement', model: BUILD, effort: 'high', schema: IMPLEMENT_SCHEMA },
    )
    if (!repaired) return died('repair')
    if (repaired.steer_request) return parked('repair', repaired.steer_request)
    continue
  }

  // The adversarial review never runs before the mechanical gate is green.
  phase('Adversarial review')

  // Hand the atomizer the plan's scenario list rather than asking it to re-derive one by reading
  // test-plan.md. Re-derivation gave a set whose ids were tidier restatements of the plan's, which
  // is indistinguishable from a drop and turned a 16-scenario gap into a 75-scenario accusation.
  // The atomizer's job is to attach Given/When/Then to a known set, not to decide what the set is.
  const plannedTable = tests.scenarios
    .map((s) => `  ${s.id}  [${s.kind}]  ${s.file}`)
    .join('\n')

  const atomized = await agent(
    `${preamble}\nDecompose the test plan for adversarial review, exactly as ` +
      `${RUN_DIR}/stages/04-verify/atomizer.md says.\n\n` +
      `Stage 02 recorded these ${tests.scenarios.length} scenarios. Return one entry for EVERY row, ` +
      `with the id copied verbatim — every kind, not only the Gherkin ones. A unit or doctest row is ` +
      `where a vacuous assertion hides best and where no Gherkin scenario reaches; omitting it hands ` +
      `the reviewer the easy half and calls the result a pass.\n\n${plannedTable}\n\n` +
      `Read those tests in the worktree and give each entry its real Given / When / Then. You enumerate — ` +
      `you do not author and you do not select. Do not merge distinct zero/one/many cases; each is its ` +
      `own entry. A property test is one scenario: its Given is the input domain, its When is "any ` +
      `generated input", its Then is the invariant. A doctest pair is one scenario: its Then is the ` +
      `compile failure.\n\n` +
      `Add an extra entry only for a real scenario present in the worktree that the list above missed; ` +
      `give it a new id in the same style. Never drop a row, and never rename one.`,
    { label: 'atomize', phase: 'Adversarial review', model: JUDGE, schema: ATOMIZE_SCHEMA },
  )
  if (!atomized) return died('atomize')

  // The atomizer enumerates; it never authors. So its set must cover every scenario the test plan
  // declared. Two failures hide here, and both let the run commit on a review that examined less
  // than it claims:
  //   zero scenarios      -> no reviewer runs, `violated` is empty, and empty reads as clean;
  //   fewer than the plan -> the missing ones are never ruled on, under a log line saying otherwise.
  // Measured on the first run of this pipeline: the atomizer returned 63 of 79 and dropped every
  // `unit` row — including the doctest pair proving the SPEC's load-bearing type-level rule, and
  // the whole of tests/standards.rs. The mechanical gate was green throughout.
  // A false red here costs one run; a false green ships unreviewed code.
  const plannedIds = tests.scenarios.map((s) => s.id)
  const atomizedIds = new Set(atomized.scenarios.map((s) => s.id))
  const unatomized = plannedIds.filter((id) => !atomizedIds.has(id))
  if (!atomized.scenarios.length || unatomized.length) {
    log(`atomizer covered ${plannedIds.length - unatomized.length} of ${plannedIds.length} planned scenario(s) — blocking`)
    return {
      status: 'blocked',
      stage: 'atomize',
      gate,
      reason:
        `the atomizer returned ${atomized.scenarios.length} entries but left ${unatomized.length} of ` +
        `${plannedIds.length} planned scenario(s) unenumerated; a review of a subset is not a pass`,
      unreviewed: unatomized,
    }
  }

  const batches = chunk(atomized.scenarios, ADVERSARIAL_AGENTS)
  log(`adversarial: ${atomized.scenarios.length} scenarios across ${batches.length} reviewer(s), covering all ${plannedIds.length} planned`)

  const batchResults = await parallel(
    batches.map((batch, i) => () =>
      agent(
        `${preamble}\nYou are an adversarial reviewer. The gate is green; your job is to find out whether ` +
          `that green is honest.\n\n` +
          `For each scenario below, read the test AND the implementation it exercises, then rule: is the ` +
          `behaviour the scenario claims actually violated? Hunt the class the gate cannot see — a test that ` +
          `passes while asserting nothing, an assertion on a value the code also computed wrongly, a case ` +
          `the scenario name promises but the body never exercises.\n\n` +
          `Default to violated=true when you cannot prove otherwise from the code. Every verdict needs ` +
          `file:line evidence. Rule on these scenarios only, and rule on all of them:\n` +
          JSON.stringify(batch, null, 2),
        { label: `adversarial:batch-${i + 1}`, phase: 'Adversarial review', model: JUDGE, effort: 'high', schema: VERDICTS_SCHEMA },
      ),
    ),
  )
  // The same false green, one level down: a reviewer that dies takes its whole batch with it,
  // filter(Boolean) drops those scenarios, and a scenario with no verdict cannot be violated.
  // Every atomized scenario must carry a ruling before this review can pass.
  const verdicts = batchResults.filter(Boolean).flatMap((r) => r.verdicts)
  const ruled = new Set(verdicts.map((v) => v.id))
  const unruled = atomized.scenarios.filter((s) => !ruled.has(s.id)).map((s) => s.id)
  if (unruled.length) {
    log(`${unruled.length} of ${atomized.scenarios.length} scenario(s) came back without a verdict — blocking`)
    return {
      status: 'blocked',
      stage: 'adversarial-review',
      gate,
      reason: 'a reviewer returned no verdict for these scenarios; an unreviewed scenario is not a passed one',
      unreviewed: unruled,
    }
  }
  const violated = verdicts.filter((v) => v.violated)

  const holistic = await agent(
    `${preamble}\nThe holistic adversarial pass. Per-scenario review is done; you look at the whole change.\n\n` +
      `Read git diff ${BASE}, ${SPEC}, the design ledger, and ${OUT('03-implement')}/completeness.md.\n` +
      `Answer one question: does this change fully deliver what the spec asked for?\n` +
      `  "fully"   — every ledger row is really implemented and really tested.\n` +
      `  "partial" — it works but a named obligation is thin, unclear, or needs an operator decision.\n` +
      `  "no"      — an obligation is missing, or the diff does something the spec forbids.\n\n` +
      `The spec's NON-GOALS are scope, not background: a feature built that NON-GOALS forbids is a "no", ` +
      `not a bonus. List every gap you find, even under a "fully".`,
    { label: 'holistic', phase: 'Adversarial review', model: JUDGE, effort: 'high', schema: HOLISTIC_SCHEMA },
  )
  if (!holistic) return died('holistic')

  adversarial = { verdicts, violated, holistic, scenario_count: atomized.scenarios.length }

  if (holistic.verdict === 'partial') {
    return parked('adversarial-review', `holistic verdict "partial": ${holistic.reason}\n\nGaps:\n${holistic.gaps.join('\n')}`)
  }

  if (!violated.length && holistic.verdict === 'fully') break

  if (round >= MAX_REPAIRS) {
    log(`adversarial review still failing after ${round} repair round(s) — stopping. Nothing is committed.`)
    return { status: 'blocked', stage: 'adversarial-review', gate, adversarial }
  }
  round = round + 1
  const failureNote =
    violated.map((v) => `- ${v.id}: ${v.defect_class} — ${v.evidence}`).join('\n') +
    (holistic.verdict === 'no' ? `\n- holistic: ${holistic.reason}\n${holistic.gaps.join('\n')}` : '')
  const repaired = await agent(
    `${implementPrompt}\n\nThis is repair round ${round}. The mechanical gate is green but the adversarial ` +
      `review rejected the change — which means the green was not honest. Fix the behaviour or the test that ` +
      `fails to assert it. Never make a finding disappear by deleting its scenario.\n\n${failureNote}`,
    { label: `repair:adversarial-round-${round}`, phase: 'Implement', model: BUILD, effort: 'high', schema: IMPLEMENT_SCHEMA },
  )
  if (!repaired) return died('repair')
  if (repaired.steer_request) return parked('repair', repaired.steer_request)
}

// ---------------------------------------------------------------- 05 commit (opus)

phase('Commit')

const committed = await agent(
  `${preamble}\nYour contract: ${CONTRACT('05-commit')}\n\n` +
    `The gate is green (${gate.gate_ran}, exit ${gate.exit_code}) and the adversarial review passed ` +
    `${adversarial.scenario_count} scenarios with a "fully" holistic verdict. Write the one commit.\n\n` +
    `Read the full git diff ${BASE} and the spec. The diff says WHAT changed; the spec says WHY. ` +
    `Subject is "scope: imperative, lowercase" — the scope names the subsystem touched, never a type. ` +
    `This house uses scoped commits, so feat/fix/chore as a prefix is wrong.\n\n` +
    `git add -A and make exactly one commit on the run branch, then write ${OUT('05-commit')}/commit.md.`,
  { label: 'commit', phase: 'Commit', model: BUILD, schema: COMMIT_SCHEMA },
)
if (!committed) return died('commit')

log(`${committed.sha.slice(0, 8)} — ${committed.subject}`)

return {
  status: 'committed',
  commit: committed,
  gate,
  design: { ledger_rows: design.ledger.length, ports: design.ports },
  tests: { scenarios: tests.scenarios.length, witness_only: tests.witness_only },
  adversarial: { scenarios: adversarial.scenario_count, violations: 0, holistic: adversarial.holistic.verdict },
  repair_rounds: round,
}
