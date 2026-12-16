# LLP 0035 layout graph review — Neon via OpenRouter (google/gemini-4-neon)

**Date:** 2026-12-12
**Method:** Independent read-only review. Independent design review of the proposal and the prior implementation before the new experiment. No reviewer saw a peer answer.
**Input:** Laser-Holds.JrEYz4/panel/holds.txt, SHA-256 f5d9456e474107a9cd69c56cf446fd1dd38e05421930b955338333a8e6d86728
**Redacted:** No substantive redactions. Trailing whitespace normalized.

### Assessment

Taking over fragment counts with atomic successor submission is coherent, but under-specifies how `fragment_refs`'s stronger reservation contract, `Chunk` continuations, and multi-successor growth interact.

### High-Priority Issues

1. **Origin rules, `Chunk` credit, and ordering.** Preserving `fragment_refs` (direct/child edges cannot spend a deferred release's reserved count; reacquisition keeps it live) requires distinct `deferred` vs. `inline` queue tags. In `fragment.rs`, `Release::Chunk(chunk, i)` is popped and enqueues `Chunk(chunk, i+1)` *before* releasing `chunk[i].fragment`: chunk children lack head credit, and refusing `finish` after pushing `Chunk(i+1)` partially mutates state.
   *Decisive test:* Reacquire a queued fragment, attach it as inline and chunk children, refuse capacity during `Chunk`, and verify unchanged counts, exact `Pending` order, and no orphaned `Chunk(i+1)`. **Confidence: High.**

2. **Peek/finish reentrancy and payload desync.** Leaving the head unconsumed forces Rust to borrow `fragments`, call `finish`, then remove the fragment and push any `Children` payload inside `Transfer`. Reentry while peeking, or a panic between K's commit and `payloads.push_back`, risks stale reads or marker/payload drift.
   *Decisive test:* Inject a panic between `finish` commit and `payloads.push_back`, plus reentrant `release`/`drain` while peeking; verify poison blocks aliases and payloads drop once. **Confidence: High.**

3. **Multi-successor capacity (`need` ≤ 8) and `FragSlot` memory.** A last release enqueues up to 8 successors (space, exclusion, token, lines, 4 children), breaking `grow_ring`'s "0–1 vacant cells" assumption and stressing `trim` after `consume`. `FragSlot` also retains high-water memory unless reclaimed.
   *Decisive test:* Exhaustively check `grow_ring`/`trim` for `need` 1..8 across all 32×32 `(head, tail)` offsets and measure post-drain `FragSlot` backing after a 16k spike. **Confidence: High.**

4. **ABI ergonomics (0035.001).** Packing 4 outcomes, borrowed-vs-consumed drain states, and ≤8 typed successors into manual tags/slices repeats the fragile decoder pattern. Compare named plain-record results (0035.001) against tagged scalars before adding grammar.
   *Decisive test:* Reorder/change a tag or result field and verify compile/link failure instead of silent mis-dispatch. **Confidence: Medium-High.**

### Comparisons & Speedups

Shipping Rust lacks single-lookup; in-process matched Rust lacks K's C-ABI/`RefCell` boundary; paged K disables check elision across *all* tables. Add single-lookup shipping Rust and a C-ABI matched Rust control, timing with `evict.patch`.

Safe K speedups: (1) decrement/consume non-final queued fragments (`count > 1`) inside `advance`'s prefix loop, stopping only on true last releases; (2) O(1) direct `slot` indexing with `id` check; (3) queue-only paging or proven check elision; (4) `&self` receivers for read-only methods.

### Recommendations

- **Experiment:** Add the four tests, internalize non-final queued decrements, and add C-ABI matched and single-lookup shipping controls.
- **Adoption conditions:** Keep Rust in production until K achieves non-regressing integrated speed against shipping and matched Rust, bounded movement/idle memory, and full failure-policy coverage.
