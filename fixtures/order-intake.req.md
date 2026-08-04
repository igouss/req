---
prefix: req-order
---

# Order intake

Everything outside a requirement is ignored by the parser. This paragraph, the heading above
it, and any table or diagram anywhere in the file are invisible to the projection.

## `req-order-8cda` — The system shall accept a submitted order

Elaboration. An order arrives from the storefront as one message carrying a customer reference
and one or more line items. This prose is never projected and never parsed for meaning — it
exists for the reader, and changing it must not change a single byte of `requirements.toon`.

### Acceptance

- `req-order-8cda.1` The response carries the assigned order id.
- `req-order-8cda.2` An order with zero line items is rejected, naming the empty field.

## `req-order-q11c` — The system shall retain an accepted order for seven years
verification: exempt
verification-reason: asserted by the quarterly retention audit; no test can wait seven years

Retention is the one obligation here that no test can discharge, which is why the exempt
channel exists at all. The criterion below stays **declared** — a test citing it is bound, not
dangling — but it leaves the required set, so nothing reports it unbound.

### Acceptance

- `req-order-q11c.1` A retrieval at day 2555 returns the order unchanged.
