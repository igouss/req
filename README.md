# req

> Mints stable addresses for requirements and acceptance criteria, and projects them into a
> machine-readable file. **It checks nothing.** Checking is
> [`../binding-contract`](../binding-contract).

## For the implementing agent — read in this order

1. **[`SPEC.md`](SPEC.md)** — authoritative. `WHY THIS EXISTS` and `NON-GOALS` are not
   background; they are the scope, and they are backed by measurements.
2. **[`fixtures/`](fixtures/)** — normative. `order-intake.req.md` must produce
   `requirements.toon` **byte-for-byte**. Build to the fixture before building to the prose.
3. **[`../specs/CONVENTIONS.md`](../specs/CONVENTIONS.md)** — house style, binding.
4. **[`../hashid/`](../hashid)** — the id crate. Already built. Read its README and `features/`
   before designing anything about ids; several properties are counter-intuitive, in particular
   that **an id is not recomputable from the text it names.**
5. **[`../binding-contract/evidence/`](../binding-contract/evidence/)** — only if you are
   tempted to add a rule. Three obvious ones are already dead there.

## The one-sentence justification

Measured across `~/code/tools`: **~41 acceptance obligations, 7 addressable.** Where addresses
existed the author cited 7 of 7 by hand with no tool; where they did not, 0 of ~34 — because
nothing can cite what has no name. This tool supplies the names.

## Using it from agent workspaces

```sh
req init      # once per project: creates .req/ids/ and records every existing id; commit it
req mint      # in any branch or worktree: issues ids and writes one record per id
req check --out requirements.toon   # in CI on main
```

`.req/ids/` is the id registry: one file per id ever issued. Commit it with the documents.
Branches that mint different ids merge without conflicts. Branches that mint the same id
conflict on that id's record. `req mint` and `req check` refuse to run while a record holds
conflict markers, or while a document carries an id the registry lacks, so a duplicate is fixed
before anything else is minted on top of it. Why one file per id:
[`docs/adr/0001-persisted-id-registry.md`](docs/adr/0001-persisted-id-registry.md).

## The statement digest

Each row of the projection ends its tokens with a `digest`: sixteen hex characters that follow
what the requirement or criterion says. Reword a statement and its digest moves; re-wrap it or
rewrite the elaboration and nothing moves. An id is stable by construction, so without the
digest a criterion edited to mean the opposite kept its id, kept its tests, and stayed green.
`req` only writes the digest. `req check` reports a reworded statement as ordinary drift, and
the changed token is then in the review. The rule is in [`SPEC.md`](SPEC.md); the reasons are in
[`docs/adr/0002-statement-digest.md`](docs/adr/0002-statement-digest.md).

## What a green run certifies

Every requirement and criterion in the matched documents has a unique, stable, resolvable
address, and the committed projection is that set.

It does **not** certify that the requirements are good, that they are complete, that anything
implements them, or that any test covers them. It cannot see a requirement nobody wrote down.

## Scope discipline

Three earlier specifications of this pair were rejected on ~200 adversarial findings. None
touched the arithmetic; all touched suppression channels, adoption paths, floors, and rules
about prose. The tool is small on purpose, and the `NON-GOALS` section is the most load-bearing
part of the spec.

If a feature seems obviously missing, check `NON-GOALS` first — it was probably built,
attacked, and cut.

## License

MIT OR Apache-2.0.
