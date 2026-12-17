# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/alienfinal100.txt, SHA-256 def3a3c004a0b68ec1bbfb5727433d65017df8dd44501f5aeeecd689b179c6e4

**Verdict:** all eight dispositions remain justified as worded, with no ratification implied. Nothing supports discharge, selection or parity. Four evidence gaps should be closed before the numbers are cited.

**Blocking gaps**
1. **008 integrated reference is unverifiable.** `controls()` patches `walk_graph.rs` so every `CARRY=false` Rust solver calls noinline `outside`. The excerpt pairs `kportable` with `flat`, and gates it under `not(broad)` although the logs show it in the broad link. If `flat` was the reference, the `*_direct_kportable` cells handicap Rust by the 3–5% seen in `rows_rust_call`, understating K's 1.01–1.04 deficit.
2. **001 counts are absent.** The packet has no oracle output, so 46/24 invalid are unconfirmed. On the corpus, intent is `(i, g[i])` from the same snapshot and `dst` serves as both destinations. So `source`, `changed`, `different` and `bounds` fire only in the 12-word controls, and swaps never call `diagnose`.
3. **Noise floor.** `rows_ordinary` compares byte-identical code yet reads 0.988–0.994, with intervals excluding 1. Treat anything under about 1.5% as null (`rows_extraction`, every emit cell). Analysis and emit A/A were measured but not summarized.
4. **004 mechanism.** Shared-center is bimodal: process range 1.00–1.50 at 480 and 1024, over five processes. That suggests layout or front-end state rather than an established branch cost.

**Dispositions**
- **001 KEEP:** fine as diagnostics only, given gap 2.
- **002 KEEP:** three tests pass, with identity by `Arc::ptr_eq` plus range. It covers read-only `In` slices of two named functions; 82 other tests were filtered, so non-interference is unshown.
- **003 KEEP:** the producer-only mutation is rejected, and the wrong source passes placement but fails replay. `otool` is also LLVM-based, so a non-LLVM decoder is a future need.
- **004 DEFER:** holds on arithmetic alone (4 inline words versus ≥5).
- **005 WITHDRAW:** 186/186 and 163/163 tokens, one line saved.
- **006 DEFER:** whole-body textual matching has high false negatives, so the empty result supports deferral, not absence of need.
- **007 WITHDRAW:** all 12 `[sp` references in `copied_cache_use` are register saves and the `seen` zeroing. What remains is observable shape and overflow checks, which projection could not remove.
- **008 WITHDRAW:** carry and portable are byte-identical; only plain keeps `right_row`.

**Rust comparisons**
- **Rows:** K trails matched safe Rust by 18–20% (25% with the call). The same edge costs K 8–10% and Rust 3–5%.
- **Integrated:** K trails tuned Rust by 8–9% live and 4–5% analysis. The 0.79 live win is over the original analyzer, and tuned Rust matches K's memory (982 calls, 98400 bytes).
- **Decoder:** direct K equals tuned Rust. Copied K is 3–8% behind, and row-reusing Rust beats it by 13–14%. The 0.21 is `decode_all`'s allocation (276 calls on mini); non-allocating `typed` Rust is verified but never timed.
- **Stereo:** parity with NEON from 257 up. The n=16 win is against externally called Rust, and the safe arm's source is not shown.

**How K could win with the same guarantees**
- **Close the rows gap first.** Linked `portable_solve` loads the right row as scalar, two-lane vector, scalar, with separate index registers for the `defs` lanes. A source-only variant with row windows and symmetric change accumulators would test whether that explains the deficit; this is an untested hypothesis.
- **Proof discharge is the real edge.** `valid` proves `a<n` and `a%4==0` on a read-only graph, while safe Rust rechecks every `incoming[t/4]`. Mini has 2,382 such loads per 9,559 row visits. This needs typed-IR derivation and freshness evidence that 001 and 002 explicitly disclaim, so it is a future need.
- **Decoder:** consume existing rows, and compile checked C without the stack canary that `copied_cache_use` carries and Rust lacks.
