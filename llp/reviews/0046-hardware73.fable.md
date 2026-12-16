# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/hardware73.txt, SHA-256 acbddeab5d3c0882df40368b83a7254ee4d776b012a0db5fd7340f8b3d767aef

**Verdict:** the trial is sound as a test-only artifact, but the Rust gap is not yet attributable. The packet is truncated, so this covers only what is shown.

**Rust comparison**
- **Intervals:** they are within-build, yet the packet says between-build shifts exceed them. A 2.3% gap is layout-sized, so re-estimate across re-aligned builds with interleaved runs.
- **Attribution:** it reports time only. It needs instruction counts, branch misses and a disassembly diff of the "identical facts" control, plus confirmation that control does the same validation, scratch scan and exhaustion work.
- **Hint:** the cursor-based sweep changed nothing, so address arithmetic is not the limit. I suspect the carried `v0/v1` chain.

**Faster K route**
- **Distribute the kill:** `(v0|r)&~d = (v0&~d)|(r&~d)`. The carried path becomes `bic→orr` always, with right, handler and uses terms merged off-chain. It uses the same ops, stores and change detection, and needs one bit-vector lemma.
- **Compose fallthrough pairs:** kill `d0|d1`, gen `(u0&~d1)|u1` halves chain depth, if counters confirm the loop is latency-bound.
- **Hoist the prelude:** validation and the scratch scan traverse everything on every call. Carry them as the Contract's retained validation witnesses.

**Trial design**
- **Flags:** make instrumentation flag-free (`sub` plus `tbnz #63`/`cbz`, with addresses and lengths proven below 2^63). "NZCV preserved" becomes a static listing property; liveness-based save/restore is itself an unchecked selection.
- **Registers:** x16/x17 suit inline checks only, never live across a branch leaving the section, with no veneers. Never use x18. Keep the allowance and context pointer in x19–x28, saved by the adapter.
- **Branch range:** `b.cond`/`cbz` displacements are masked, relying on the region cap. Expansion voids that, so range-check every relocated branch.
- **Branch targets:** each must land on the target's instrumentation prefix, never the original word.
- **Emission:** emit resolved `.long` words only, with zero relocations in the body.

**Linked checks**
A decoder sharing nothing with `isa.rs` reads the post-link bytes and proves:
- Stripping reserved-register templates yields exactly the certified words.
- Each memory word follows its check with no label between.
- Authored words never touch x16+, sp, x29 or x30.

**Evidence**
- Per-site visit counts and total charge are equal across Pilot, the word interpreter and native.
- An allowance sweep 0..N fails at exactly operation k.
- Every memory check fires at least once, and every edge runs both ways.
- Each flipped word or removed check is rejected by the linked checker, and semantic mutants are killed differentially.
- Random admitted graphs cover every Op × Width × Mode.

**Query:** `sweep` tests `w10` for −1 but indexes with `w9`. Is that intended?
