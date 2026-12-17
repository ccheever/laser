# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lowideas92.txt, SHA-256 59609b3c73cd3804e0539ff8a68b1e69abea2e200ce970262f6dfabe4ac8c7a0

### Research Review, Errors & Challenges

Two listing bugs go uncorrected in LLP 0046.046:
1. **`gather` mismatch:** Portable K returns `u64::MAX` on invalid input; `machine arm64 gather` returns `0` at `invalid:`. Also `bind_rows` traps odd `w1` before `start:`, making `tbnz w1, #0` dead.
2. **`solve` partial mutation:** `handler:` jumps to `invalid:` *after* `commit:` writes `incoming` and `after`; invalid edges corrupt state.

**Draft writer (0046.044.010):** Replacing string-spliced methods is right, but requiring identical ordered inputs couples unrelated kernels, banning second-region calls blocks composition, and speculative narrow-then-restart-wide wastes audit effort when a register-count hint exists.

**Rust comparison:** Comparing against shipping and specialized Rust without equalizing invariants misdiagnoses the 3–13% gap. `solve` repeats five checks per edge in `handler:` despite `validated valid`, spills `x13`/`x14` to `v0`, cannot fuse `add+ldr`, and runs an extra zero-scan. K can beat optimized and shipping Rust with identical guarantees by eliding proven `validated` checks, fusing scaled loads, and using zeroed owned buffers, while charging Rust the same verified boundary.

### Ranked Proposals for Low-Level K

**1. Fuse scaled-index memory ops (`rows.rs`)**
- *Step:* Accept `ldr`/`str [xRoot, xIdx, lsl #s]` in `rows.rs` and `flow.rs`.
- *Syntax/Semantics:* Keep `rows col = wN / K`; ops with `1<<s == bytes` satisfy row proofs directly, freeing `x10`.
- *Reject:* Wrong shift, writeback to `xRoot`, or unproven index alignment/bound.
- *Test/Falsify:* Rewrite `solve` with fused loads; falsify if cycles fail to close the 3–4% matched-Rust gap.

**2. Import `validated` facts into `machine`**
- *Step:* Pass closed-module `validated` postconditions into `flow.rs` as load invariants.
- *Syntax/Semantics:* `assume validated valid(graph, edges)` proves edge indices are `< len(graph)` and 4-word aligned, dropping `handler:`'s five checks.
- *Reject:* Unproven `assume`, missing writer proof, or stores to validated slices.
- *Test/Falsify:* Drop `handler:` checks; verify Lean/checker proof, mutation rejection, and speedup vs. specialized Rust.

**3. Enforce clean-failure and return contracts**
- *Step:* Add a `flow.rs` CFG pass for error paths.
- *Syntax/Semantics:* `fail_clean` (no store reaches `invalid:`) and `returns xR | err` (distinct from valid digests).
- *Reject:* Stores reaching `invalid:` (`solve`) or sentinel mismatch with K (`gather`).
- *Test/Falsify:* Run on current `solve` and `gather`; both must fail until fixed.

**4. Lexical register aliases (`alias`)**
- *Step:* Add `alias name = xN` in `machine` headers, checked via `flow.rs` live sets.
- *Syntax/Semantics:* Zero-codegen scoping; untangles `x13`'s four roles and avoids `v0` spills once `x10` frees.
- *Reject:* Overlapping live ranges of distinct aliases on one register.
- *Test/Falsify:* Verify `solve` with aliases; falsify if pressure or auditability fails to improve.
