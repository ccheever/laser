# LLP 0049.017.011, Composition by contract, round 2 — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same draft and evidence. Fable reviewed in a fresh session and also authored the RFC.
**Input:** Laser-Ibex3.M7rKdG/panel/contract195.txt, SHA-256 0c3a038623c91af5901a27d9f070d23ab760115ed3545ec6b120e28fad303d10

**Verdict:** Sound and worthwhile as a library-only Lean experiment. Withdrawing the stale motivation, premature syntax, four-state regions, and universal sequencing makes the scope clean and falsifiable. No ratification; keep Rust in production.

### High-value corrections
1. **Replace the third route.** Spilling `x6` to the client frame only varies the client and leaves `link.rs` frame-rule compatibility unchecked. Use a distinct *provider* carrier instead—specifically the preflight `x7` route (copy `x6` to `x7`, zero `w6`). That genuinely tests `Carrier.exits` and `Carrier.value` openness, and forces replacing the brittle `badPC=28` literal in `FeedEntry.lean` with label-driven replay.
2. **Fix the `x5`-advance test.** Advancing `x5` in the provider is already rejected early as incompatible address arithmetic. Test loss of base preservation directly at the caller/model level (an adversarial returned state `u` with `u.r 5 ≠ s.r 5`, or a caller that modifies `slot` before the load) so `Carrier.base` is actually exercised.
3. **Audit `bridge` for hidden `s.r 5` coupling.** `Forward.lean` currently binds `mem (s.r 5)` directly to `entry.2.1` in `bridge`. Ensure `Carrier.base` genuinely mediates `u.r 5` to `e.output` rather than bypassing it.

### Concrete negative tests
- **Missing base preservation:** Instantiate `cell` with `base := fun _ _ => True` and `value := fun _ u mem y => mem (u.r 5) = some (W y)`. `bridge` must fail to connect `published` at `e.output` to `u.r 5`.
- **Cross-carrier refusal:** Pair the `x7` caller with the original `feed` (must fail `delivery` on `x7`), and pair `reg6` with the `x7` writer (must fail `delivery` because `w6` is zeroed).

### Stop rule
Keep the draft’s stop rules, and add one: **stop if the third route does not vary the provider carrier**, or if adding `x7` requires editing `Supplies`, `bridge`, or either existing instance.

### Rust challenge
The paired Ibex3 runs (1.05–1.15× Rust) and portable Trail (4.85× tuned Rust) confirm K still trails both tuned and shipping Rust. Do not count wins from weakened contracts (such as final-slot write combining) or from non-inlined comparisons that LLVM trivially inlines in Rust.

To beat Rust with the **same guarantees**, target runtime costs safe Rust cannot eliminate without `unsafe`:
1. **Cross-boundary guard elimination:** Use certified provider postconditions to remove `fare`’s entry checks (`trail.len > 1048576 || used > trail.len`) and consumer bounds checks across separate compilation or ABI boundaries.
2. **Zero-init-free buffer reuse:** Use `{raw, initialized, published}` tracking to write into uninitialized `trail`/`pcs` buffers and read only initialized prefixes, avoiding Rust’s zero-initialization cost without `MaybeUninit` `unsafe` blocks.
