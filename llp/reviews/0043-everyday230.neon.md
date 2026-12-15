# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/everyday230.txt, SHA-256 90aab0a09a76f0569fbdf17ac3b7252534c2b9516bfeaea3ccebd3d7223e8540

**Problem Framing**
Preserving proofs and representations across boundaries (loops, owners, modules, targets) is a sharp, testable framing. However, 0043.015 bundles four distinct failure modes: verifier/translation gaps (literal-prefix mask loss, widened `u32` sum, `i%2` bounds), type/ABI limits (`Slice[i64]` owners, nested `DashPiece` imports), codegen/linker defects (Clang 22.1.8 failing on `product_high`), and lowering overhead (owner storage). Mixing a toolchain bug with language-boundary semantics weakens the RFC’s focus.

**Missing and Misleading Evidence**
- **Confounded Rust baseline:** The grid deficit (+8.4% append, +17.1% resize) suffers from shared load, differing boundaries, and a mixed solver, yet is cited to rule out production adoption. Without isolated, identical-algorithm benchmarks, this comparison is premature.
- **No dynamic profiles:** Static counts (446 native checks, 1671 Lean sites) do not show hot-loop execution frequency, register pressure, or whether overhead stems from retained guards, copies, or missed LLVM passes.
- **Noisy corpus and repros:** The 19,644 `.lsrk` count (13,593 vendored) lacks deduplicated consumer tallies, and `test_loan`’s 1-byte `arena_new(1)` conflates capacity refusal with `Arena[i64]` loan typing.

**Challenging Rust Comparisons**
Rust should not be treated as a performance ceiling. Unlike safe Rust—which retains dynamic bounds/overflow checks unless LLVM proves them locally—K’s explicit `requires`, `no_gc`/`no_trap` certifications, and strict owner isolation give the compiler stronger global facts. Lowering verified proofs into eliminated checks, tighter value-range/non-aliasing metadata, and contiguous owner layouts can let K match or beat safe Rust while preserving identical safety guarantees.

**Falsifiers and Design Blockers**
- *Falsifier:* If verified, check-free K loops still lag Rust, the bottleneck is ABI/layout/lowering rather than verification.
- *Blockers:* Undefined cross-module nominal layout/padding rules (`DashPiece`), unclear slice-overlap semantics for signed owners, and the retry-on-failed-link Clang workaround masking compile-time costs.

**Necessary Revisions**
Split the Clang linker issue from this RFC. Replace confounded grid timings with isolated, single-boundary K-vs-Rust profiles (assembly and dynamic check counts). Separate the `arena_new(8)` control and deduplicate consumers before trials.
