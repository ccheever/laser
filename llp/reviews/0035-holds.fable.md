# LLP 0035 layout graph review — Fable via Claude CLI (fable, Anthropic plan)

**Date:** 2026-12-12
**Method:** Independent read-only review. Independent design review of the proposal and the prior implementation before the new experiment. No reviewer saw a peer answer.
**Input:** Laser-Holds.JrEYz4/panel/holds.txt, SHA-256 f5d9456e474107a9cd69c56cf446fd1dd38e05421930b955338333a8e6d86728
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Recommendation, not ratification:** run this as an experiment with the changes below; there is no adoption case yet.

**Change the experiment**

1. **The checked operation covers only final fragments and omits the chunk cursor.** A chunk step is a cursor requeue, a child transition and up to eight successors in one budget unit: nine cells, cursor first. `Children`, `Directory`, `Lines` and `Items` requeues are unaddressed; in `k.patch` they consume then `schedule`, so refusal is a mid-step panic. Ring growth was argued for two requests. Make every non-callback head a borrowed view replaced by a `finish` keyed on a pop serial (ID and origin alone are ABA-prone); a consumed callback keeps one reserved cell. Test: forbid allocation at every spare count 0–9, head offset and head kind, plus a stale `finish` after a nested drain; K state, payload queue and retry order stay unchanged. Confidence: high.

2. **One `queued` bit is weaker than `fragment_refs` once children are queued.** At count 1 with a pending inline-child job the bit is false, so a duplicate direct release is accepted; the valid child job is refused at the head (`count==1 and queued`) and the queue wedges. Keep a per-slot ticket count; direct edges need count > tickets. Test: bounded-exhaustive holders-and-tickets model (counts ≤4, ≤3 mentions, three origins, slot reuse); valid jobs never refused, invalid releases always refused unchanged. Confidence: high on the trace.

3. **The slot adds work to every transition.** The host looks up the page for the slot, K then loads a second table, and ID-only cells make each surviving hold a host round trip. Test: count crossings, page lookups and table touches per operation class before timing; none may exceed single-lookup Rust. Confidence: medium (`pages.rs` not attached).

**Comparisons**

Shipping Rust's double lookup is about 9% of burst, so wins over it are algorithmic. Matched Rust inherits K's extra table and can inline and erase statuses, so parity there does not validate the design. Add best-known Rust (single lookup, in-slot count, reserve-then-extend), same-design Rust out of line behind the generated C header, and a K arm keeping `Refs` in the page slot, borrowed per call.

**Faster K, same guarantees**

- Pack tag, slot and ID into each cell so K finishes surviving holds inside the prefix and returns only last holds (adds child-slot lookups at submission).
- Fold `finish` into the next `advance`: one crossing per last hold, against 1+N in `k.patch`.
- An exclusive typed handle replacing the nested `RefCell`.

**Conditions on adoption**

Beat best-known Rust with intervals excluding zero, isolated and on all six jobs; keep the 4,096-record movement bound, directory copies included; report idle storage; generate tag bindings.
