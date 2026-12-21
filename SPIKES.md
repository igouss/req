# Spike findings

Measured before the build started, in a throwaway crate. Each entry answers a question the
design would otherwise have to guess. **Read this before designing the parser, the mint
operation, or the emitter.**

---

## A1 — in-place minting must splice by byte offset

`mint` edits the operator's source files, and `req.acc.mint.assigns_only_to_unminted` requires
an already-minted id to be byte-identical afterwards. That rules out re-serialising the
markdown. Measured with `pulldown-cmark` 0.13:

- `Parser::into_offset_iter()` yields a byte range per event. The range of the **first inline
  event** inside an `##` heading, or inside a list item under `### Acceptance`, is exactly the
  splice point. An `Event::Code` there means "already minted", and its text is the id with the
  backticks already stripped.
- Splice **right-to-left** over the unminted slots so earlier source offsets stay valid while
  writing.
- **`Options::ENABLE_YAML_STYLE_METADATA_BLOCKS`** is required, or the frontmatter is not
  reachable. With it, `Tag::MetadataBlock` gives the raw `---\nprefix: …\n---` slice.

Verified on a fixture holding minted and unminted requirements and criteria: splicing left
every other byte identical, a re-scan found nothing left to mint, and a second mint was a
byte-for-byte no-op.

**Trap 1 — a source offset is not a final offset.** Right-to-left insertion keeps *source*
offsets valid while writing, but in the finished document insertion `i` sits at
`at_i + sum(len_j for j < i)`. Any verification or inverse pass must account for that shift.
The first version of this spike did not, and silently deleted whole sentences.

**Trap 2 — the attribute block is not a markdown construct.** Two `key: value` lines directly
under a heading become **one paragraph joined by a `SoftBreak`**. A blank line before them
produces a paragraph that is *indistinguishable in the event stream*. Only the raw source gap
between the heading's end and the paragraph's start tells them apart — and an ATX heading's
range **includes its trailing newline**, so:

| gap between heading end and paragraph start | meaning |
|---|---|
| `""` | immediately under the heading — an attribute block |
| `"\n"` | a blank line intervened — ordinary prose |

Read the attributes from the raw source slice, line by line. Do not read them from the event
stream.

---

## A2 — hand-roll the TOON emitter; take no dependency

Both candidates were run against `fixtures/requirements.toon`:

| Candidate | Result |
|---|---|
| `serde_toon_format` 0.1.2 | Correct except it **drops the quotes on `reason`** — minimal quoting, where the SPEC demands positional. |
| `toon` 0.1.2 | **Sorts keys alphabetically**, which moves `format: 1` off the first line, and **reorders fields within a row** (`{id,reason,requirement}`). |

A ~25-line emitter written straight to the SPEC's rules reproduces the fixture byte-for-byte.
The SPEC's positional rule — `reason` always quoted, every other field never — exists precisely
so no minimal-quoting rule has to be inferred, and it is the rule a general encoder will not
follow.

---

## A3 — `Prefix::parse` does **not** refuse a dot

The SPEC's two clauses about the prefix are not one check:

> "must be accepted by `hashid::Prefix::parse`" — delegated
> "a prefix containing `.` is exit 2" — **not delegated**

`Prefix::parse("req.order")` returns `Ok`. Worse, the resulting ids round-trip cleanly:
`req.order-4y2.1` parses back to prefix `req.order`, hash `4y2`, child path `[1]`, with a
working `parent()`. **Nothing downstream ever complains.** A design that delegates both clauses
to `Prefix::parse` ships a silently broken namespace — the exact false-green class this tool
exists to remove. `req` must carry its own dot refusal.

Confirmed working, so no defensive work is needed:

- `Id::child(n)` and `Id::parent()` are public and inverse.
- Derived `Ord` reads `prefix`, then `hash`, then `child_path`, and `child_path` is `Vec<u32>`.
  So `.2` sorts before `.10` **numerically**, as the SPEC's ordering rule requires.
- The mint path is `IdGenerator::new(IdConfig::new(prefix))` plus
  `IdRequest::new(title, created_at, population).with_creator(…)` then `generator.mint(&request, &registry)`.
- `IdRegistry` answers `Result<bool, RegistryError>`; `InMemoryIds` is the real adapter and
  `FnRegistry` the test one.
- `IdError::Exhausted { prefix, attempts }` is reachable against a saturated registry — this is
  the branch the SPEC maps to exit 2.
- Hash length is adaptive: 3 characters at population 0 or 1, 8 at a million. The fixture's
  4-character ids are pre-existing and are never recomputed, so this is not a conflict.

---

## What the scaffold already encodes

- The workspace is split in two because the gate demands it: `req-core` carries
  `role = "domain"` and `req` carries `role = "composition-root"`. Before the split,
  `hex-lint` exited 1 and `effect-audit --strict --require-domain` exited 2 — in **every**
  repo in this tree. Plain `effect-audit --strict` exited 0 everywhere while reporting
  "audited nothing", which is an empty green. It now reports "1 domain crate(s) clean".
- `chrono` is in `req-core` **without** the `clock` feature. The domain names the
  `DateTime<Utc>` type; only the shell may call `Utc::now()`.
- `tests/cucumber.rs` refuses to run against an empty `features/` directory. A suite that
  passes because it ran nothing is the same false green.
- `SPEC.md` declared **17** acceptance ids at the time (26 since the id registry, 29 since the statement digest). `.da/gate` fails until every one of them is cited
  by an `@`-tag in `features/`.
