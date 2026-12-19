# LLP 0049.017.010.002, Physical order of continuations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ordercode222.txt, SHA-256 c1379b1deb530e1125821b57b96e0910d95e980bb664991827da194eb113e91d

### Findings
**None (no Critical, High, Medium, or Low defects found).**

- **Proof (`model.lean`):** `relative` guards `field ≠ 0` (rejecting self-branches) and `2^bits ≤ pc + field` before `Nat` subtraction (preventing underflow to PC 0). `decode` restricts `jump` (`w / 2^26 = 5`) and `test` (`52`/`53`) to valid 32-bit encodings. Keeping `machine` fuel at `code.length` remains exact for any acyclic path.
- **Cycles, edges & caps (`entry.rs`):** `check_paths` runs an explicit-stack DFS tracking `active` (cycles) and `seen` (dead words), charging every path step from PC 0 against the 1,024-step cap, including parallel edges and shared suffixes. `Step` preserves edge 0 as the taken branch, keeping `check_exit` and `check_edges` exact.
- **Join/result freshness (`expand`):** Running `check_paths` before `check_results` guarantees an in-bounds, reachable DAG; `check_edges`'s reverse walk enforces producer reachability, register preservation, and exit-bypass checks across backward joins.
- **Interactions & tests:** Inspection cross-checks words via `Entry::parse_in`/`encode_body`; unchanged scalar refinement explicitly rejects backward edges (`t <= pc`). New unit, Lean kernel, and linked-entry tests cover the 1,024 boundary, cycles, dead code, fallthrough, underflow, and earlier-join freshness.

### Challenging the Rust Comparison
- `rust_mix` uses `unsafe` raw pointers (`*mut u32`), dropping Rust's bounds and aliasing checks, so it is neither safe nor shipping Rust, yet still lacks K's machine-level equivalence and dirty-upper-bit proofs.
- Benchmarking a 12-word leaf behind a C-ABI call at 32-byte alignment mostly measures call and alignment noise; as predicted, physical reordering alone will not yield general speedups or placed-size savings.

### How K Could Beat Rust (Same Guarantees)
1. **Add branchless `csel` to the proved subset:** Flattening short diamonds (such as `mix`'s `skip` path) avoids branch mispredictions on mixed inputs while fitting cleanly into `Trace` with unchanged bounds and clobber proofs.
2. **ABI-aware register assignment and internal calling convention:** Avoiding `w0` shuffle overhead (`mov x0, x8` + `mov w0, #0`) for internal K callers saves instructions without weakening the C-ABI proof boundary.
3. **Cross-call specialization/inlining:** Composing proved entries across K call sites eliminates the C-ABI call barrier that constrains `extern "C"` Rust.
