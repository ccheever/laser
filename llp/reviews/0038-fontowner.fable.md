# LLP 0038, Font coverage cache — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the first implementation, research draft and measurements. Each reviewer received the same packet.
**Input:** Laser-FontOwner.ezTWAr/panel/fontowner.txt, SHA-256 e5cd5ee4f6c07cebb317ed3fdd2a071efc8a2aa60176f41a5dcdf7491b936f27

**Verdicts:** K-owned lazy state: **revise**. Glyph slots: **withdraw** from the normal path. No adoption or ratification.

**Lazy state.** `empty` vs `kbase` isolates ownership: queries and all jobs open, warm masks 2.2× slower (likely the uninlined `Result`-wrapped call). The gain is 8 bytes per Face; the one-field reset is available in Rust (`matched`). K does not own the invariant: `coverage_glyph` accepts any state with any table, the stale-42 control shows the hazard, and only Rust privacy plus zero-default prevent it. Claim "K computes, Rust owns pairing", export a cold constructor, and stop folding `Err` into "absent".

**Slots.** Section gains (−49%) hold, but owner vs `empty` is open on all four jobs, failing the draft's own gate. The replay saves about 78 µs, invisible in a 41 ms job at 4.4% noise. 32 was tuned on the scored trace, and peak rises 2,048 bytes.

**Rust comparisons.**
- *Shipping:* −98% is mostly the order index; `kbase` already had it, and `matchonly` reproduces the captures win (`solo` vs `matchonly` open).
- *Matched:* not equivalent. Its fast path skips the end reread K performs and likely inlines where K crosses an ABI. Its twin `matchonly`, same reader, shows 82.56 vs 68.58 µs on an engine-free section, so single-build variance matches the claimed 19% deficit.

**Verification, ergonomics.** 46 sites show no trap only: `postconditions` is empty, `assembly_verified` false. Wrapping `+%` leaves the 36-bit bound as prose; `gid ≤ 65535`, which protects the slot tag, is unproven. In-band sentinels and manual byte swaps are fragile. The draft marks a simulation `[observed]` and omits all timings.

**Beating Rust.** Check each subtable's extent once so proofs discharge per-row reads; specialise `lower` by format; reuse its end value. Safe Rust cannot guarantee that.

**Retest.** Owner vs matched, held-out trace, several builds per arm, same inlining boundary.

**Language change:** none. The masked-index guard is a verifier lemma; flags beat nested `Option` by 8 bytes.
