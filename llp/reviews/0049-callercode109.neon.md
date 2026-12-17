# LLP 0049.002, Linked values — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/callercode109.txt, SHA-256 bd02f997585a6afa153d56a538a023baf4b21ac83eaba6a6c74b3b4508e2305a

**Code Review (Standalone Caller Proof, 0049.002 Final Section)**
No concrete false positive or blocker appears in the presented code within its stated scope (checked K subset to numeric arm64 body plus explicit caller route specification; no C wrapper theorem, production switch, or machine-body timing claim).

`caller.rs` translates only a no-write prefix and direct tail call, rejecting unsupported effects, continuations, and redirected callees without splicing source names or tactics. `CallerModel.lean` cleanly separates `Routes` (exact equivalence to an independent dispatch spec), `Reaches` (non-vacuous invocation), `Admits` (no traps, containment, pairwise disjointness), and `Supplies` (discharged body precondition with no residual hypothesis in `Connected`). All 8 connected proofs check with only `[propext, Classical.choice, Quot.sound]`, digests match direct-site tests, and negative controls refute missing clips, swapped views, narrowed guards, altered returns, skipped calls, and mutated quotations.

Minor non-blocking observations:
- `caller_value_input` checks `!root.edit` without explicitly checking `!root.slice` (relying on `edit` implying `slice`).
- `Arg.valid` requires `addr < 2^64` (excluding slices ending at exact `2^64`), and `separate` allows overlapping zero-length views (sound since `allowed` forbids accesses to zero-length views).

**Challenging Rust Comparisons & How K Could Beat Rust**
There is no shipping Rust comparison here, and the ordinary safe Rust baseline (`oracle.rs`) is already 10.6–32.2% faster than unclipped K and 0.6–20.8% faster than two-clip `clipped`. Tellingly, removing the right clip (`prefix`) made ordinary K 7.9–10.0% *slower* than `clipped` (9.9–39.2% slower than Rust), likely because the C backend lost equal-length bounds/loop simplification. Against LTO/inlined/native-tuned Rust (`iter_mut().zip`), K's deficit would likely widen, especially on `short` early-exit workloads where C ABI out-parameter/error-check overhead and call boundaries dominate.

To beat Rust with identical guarantees:
1. **Emit `noalias` and proven bounds directly**: Lower verified `Admits`/`Supplies` facts (disjointness, `left.len ≤ right.len`) straight to LLVM IR or verified machine code instead of losing them through C.
2. **Eliminate wrapper overhead**: Inline caller and callee and return status in registers rather than via out-pointers.
3. **Specialize the loop**: Pair `prefix`'s single-clip dispatch with a verified single-counter body (once ABI lowering is proved), avoiding both redundant clipping and Rust's general slice-zip bookkeeping.
