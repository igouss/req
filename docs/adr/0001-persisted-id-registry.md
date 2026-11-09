# ADR 0001 — a persisted id registry, one file per id

Status: accepted, 2026-11-08.

## Weakest part at the time

Uniqueness and child numbering were decided from the current text of the `.req.md` documents
alone (`declared::build`, `numbering::next_children` over the children present). That set
forgets two things:

- **Ids that left the documents.** Delete `.3` from `.1, .2, .3` and the next mint issued `.3`
  again, so an old citation of `.3` silently named a different criterion.
- **Ids on another branch.** Agents mint in separate workspaces. Two of them could issue the
  same root hash (3 base36 characters at small population) or the same next child number, and
  nothing noticed until both documents met on main.

## Forces in conflict

- Agents must mint without coordinating, and their work must merge through git.
- A duplicate must be caught **before** more ids are minted on top of it (operator).
- Same id from two branches should be a git conflict; different ids must merge cleanly.
- SPEC NON-GOALS rejected `init` and merging, because a derived floor could be reset by
  deleting a file and re-running `init`.

## Move

A committed registry at `.req/ids/`, one file per id, named by the id, holding the id, the
declaring document and the mint instant (or `before-registry` for an adopted id).

- Distinct ids → distinct paths → git merges them without a conflict. A single sorted file was
  rejected: two branches inserting adjacent lines conflict even for distinct ids (a false red),
  and `merge=union` collapses two identical id lines into one, which hides the duplicate (a
  false green).
- Same id → same path, different bytes (the instants differ) → git add/add conflict.
  `req` refuses a record holding conflict markers (`ReqError::RegistryConflict`).
- Adoption writes a constant instead of a time, so two branches that both run `init` over the
  same pre-existing ids write identical bytes and merge cleanly.
- `mint` and `check` refuse with no registry, and refuse a declared id with no record
  (`ReqError::Unrecorded`), so a merge that lost a record cannot reach main.
- Live ids = declared ∪ recorded, so retired hashes and child numbers are never reissued.
- No port: there is one registry and no second adapter (cm-xrl).

## What it preserves

The documents stay the source of every address; the projection is unchanged and `generate`
does not read the registry; mint-once is still a type-level property; a mint is still
all-or-nothing on the documents. Records are written before documents: a record without its
construct is a harmless retired id, while a construct without its record is a refusal on the
next run.

## Assumptions (trusted boundary)

- git reports an add/add conflict when two branches add one path with different bytes, and
  merges cleanly when the bytes are equal. Tested against real git:
  `features/registry.feature`, `@req.acc.merge.*`.
- Two mints of one id in different workspaces run at different nanoseconds. Equal instants
  would merge silently; the documents' duplicate check (`ReqError::DuplicateId`) remains the
  backstop.

## What would reverse it

- `rm -r .req && req init` still forgets retired ids. That is the reset the NON-GOALS named;
  `req` cannot see it without a git read. If a shallow-checkout-safe git read becomes
  available, a check that the registry never shrinks would close it.
- If the record count grows past what a directory handles comfortably, shard by hash prefix;
  the one-path-per-id property is what must survive.

## Operator decision

2026-11-08, verbatim:

> add a default new default backend for req, the format should be easy to merge from git
> branches, add --init command line for the projects that use it to create the database in
> their workspace, update commandline, the idea is that AI agents work in workspaces, they need
> to generate id's and use features req provides, and them merge them and ensure that IDs
> minted are merged to main, req should also verify that no dups in collection and warn user to
> fix this issue before miniting new ids.

Answers to the clarifying questions, verbatim:

> SPEC change: "Approve (Recommended)" — amend MODES and NON-GOALS, add new acceptance ids, and
> write an ADR naming the force.
>
> Line format: "when to branches merge same id, we should idelly have a conflict to merge."
>
> Init: "really don't care about init vs --init debate, it creates a new id registry if one does
> not exist, this backend would be a default one."
>
> On dups: "Refuse, exit 2 (Recommended)".

This approves: amending SPEC.md MODES, IDS, EXIT CODES, ACCEPTANCE, NON-GOALS and WHAT A GREEN
RUN CERTIFIES; adding the scenario step that seeds a registry to existing mint/check
scenarios; raising the acceptance-id count pinned in `tests/standards.rs` from 17 to 26.
Nothing else is approved.

**Flagged assumption, not decided by the operator:** with no registry, `mint` and `check`
refuse (exit 2, "run `req init`") rather than fall back to the documents alone. A silent
fallback would mint ids no other branch can see. Reverse by operator decision only.
