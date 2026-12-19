# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/localcode237.txt, SHA-256 30e3f44c651884a90bd0ac59c3efa123264673255942e69edfac661881789774

**Concrete Correctness Blockers**
1. **Proof-model semantic gap (`local.lean`, `visit.lean`):** `equivalent` only proves that `assemble` and `reference` extract the same `Plan`, and that `Plan.checkedRun` matches `Plan.run`. There is no Lean theorem connecting `walk`, `leaf`, or `Checked.resume` to an ARM64 operational semantics (register file, SP/FP/LR, flags, or byte-addressed memory). Any bug in `walk` or `Checked.resume` is silently trusted.
2. **Memory/ownership & ABI width assumed (`visit.lean`, `source/local.rs`):** `State.put` models `left` and `right` as disjoint roots by construction, and `Plan.run` truncates lengths to 32-bit `Word` (`low r`). Soundness depends on unverified host/FFI enforcement of non-overlapping `edit` slices and `len ≤ u32::MAX`.
3. **Exit-path `out` state (`local.lean`):** `walk` permits arbitrary `dataStep` and `jump` instructions while `out.isSome`, and `.pop` does not guard `pc+1 != g.cut.pc`. Tighten exit transitions so only setting `w0 = 0` and `pop; ret` are allowed after storing `out`.

**Advice (Non-Blocking)**
- ARM64 encodings (`stp`/`mov`/`ldp`/`bl`: `0xa9bf7bfd`, `0x910003fd`, `0xa8c17bfd`, `0x94000000`) and `local_calls` BL-displacement checks are sound. Add `d.formals.Nodup` in `definition` for defense in depth.
- `source/local.rs` shares a 252-statement budget across all helpers and the loop, tighter than Lean's 257 fuel; align them.

**Challenging the Rust Comparison & Beating Rust**
Comparing a scalar K kernel forced to execute 3 `bl`/`ret` calls and a redundant reload per iteration against shipping Rust (inlined, forwarded, NEON-vectorized) is apples-to-oranges; K will lose heavily due to the strict trace contract, not the compiler. Conversely, beating `#[inline(never)]` Rust via custom `proc` clobbers is a contrived baseline.

To beat shipping Rust with the same guarantees, K should:
1. **Prove observational equivalence** (final memory + return) instead of strict trace equivalence, enabling verified store-to-load forwarding and inlining.
2. **Exploit proven `edit` non-aliasing** for verified NEON/unrolled loops with zero runtime alias checks.
3. **Reserve custom `proc` ABIs** for large/cold helpers where avoiding AAPCS64 spills genuinely saves cycles and I-cache.
