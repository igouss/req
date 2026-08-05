# Mint once — enforced by the type system, not by a check

Covers `req.acc.mint.refuses_to_overwrite` (ledger R2, R19, R39).

An id is not recomputable from the text it names: the seed carries a timestamp and a nonce.
So an implementation that re-mints does not produce the same id again — it dangles every
citation of the old one, all at once, silently. A runtime guard would be the wrong shape for
that risk, because a guard can be forgotten at one call site. Instead the **argument type**
carries the fact: `assign_id` takes an `UnmintedRequirement`, and there is no way to obtain
one from a `MintedRequirement`.

Minting the unaddressed is ordinary code:

```rust
use req_core::{assign_id, MintedRequirement, UnmintedRequirement};

fn mint(fresh: UnmintedRequirement, id: hashid::Id) -> MintedRequirement {
    assign_id(fresh, id)
}
```

Re-minting the addressed does not compile. This block is compiled and is **required to
fail**; the block above is compiled and is required to succeed, which is what keeps this
pair honest — a missing name would break both, and a break in both is a red suite, not a
green one:

```compile_fail
use req_core::{assign_id, MintedRequirement};

fn re_mint(already: MintedRequirement, id: hashid::Id) -> MintedRequirement {
    // `assign_id` accepts only an `UnmintedRequirement`, and nothing converts a
    // `MintedRequirement` into one. Overwriting an id is unrepresentable.
    assign_id(already, id)
}
```
