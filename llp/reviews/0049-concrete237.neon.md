# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/concrete237.txt, SHA-256 1a1fc9e63ffbc5d8b39100c1240e0f9e7b1a2904ac3b4f69e9568017db103845

**Concrete correctness blockers**
- **Pending differential tests:** Until linked binaries run against Pilot and Rust on empty, mismatch, wraparound, and canary-guarded buffers, the unmodeled TCB (ABI, Mach-O extraction, physical 16-byte frame, `UXTW`, flags) remains unvalidated.
- **Caller–callee refinement gap:** `verifiedLeaves` proves `Realizes` for `executeLeaf`, but `equivalent` never composes it with `walk`. Also, `checkedRun = some (p.run)` only relates `Plan` to `machine`, not `authored` to concrete caller execution. This is acceptable only if the claim stays explicitly scoped to modeled caller selection plus concrete leaf refinement.

**Verified fixes (no remaining blockers)**
- **Atomic 4-word exit:** `walk` requires `str [out]`, `mov w0,#0`, `pop`, `ret` contiguously with `cut.pc` outside `[pc, pc+3]`. Mid-exit jumps fail because `.pop`/`.ret` are rejected outside that arm.
- **Encoding & BL/RET:** `decodeOp`, `decodeWord`, and `object_leaf::local_calls` agree on `BL` displacements and restrict targets to declared leaf starts. `dataStep`/`stepW` restrict leaves to W registers `< 16`, preserving `x29`, `x30`, `sp`, and flags.
- **Memory & formals:** `Nodup` on formals/inputs, `liveAt` at `cut.pc`, and `edit` store guards are sound in the model.

**Advice**
- Reuse `leaves` inside `assemble` (or prove equality) so `verifiedLeaves` directly binds `walk`'s summaries.
- Explicitly reject callee-saved registers in `local::parse` `clobber` lists.

**Rust comparison & beating Rust**
- Inlined, NEON-vectorized Rust will beat scalar `bl`/`ret` on 4,096+ words; the RFC's out-of-line and no-vectorization Rust controls are necessary for fair attribution.
- With identical guarantees, K can beat Rust via: (1) custom zero-spill `proc` register conventions beating AAPCS64 for out-of-line calls; (2) verified NEON vectorization and unrolling backed by K's `Ready` and non-aliasing proofs; and (3) verified store-to-load forwarding to eliminate the redundant `right[i]` reload.
