# LLP 0037 writing K, revised trials — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0037.
**Input:** Laser-Ranges.CevLgD/panel/refine.txt, SHA-256 e7415a8a513b08e07e3d174932c69c756de9ae693a3c73e027b4d0d2f531bb75

**Verdicts**
- **Direct indexing & 0037.000 (Defer):** **Approve.** Direct indexing in `roots` passes Lean (1/1), removes cursor boilerplate, and matches `krange` performance (2.804 vs 2.797 ns at reuse 8) with zero new syntax or trust. One filtered producer (`boundaries`) cannot justify `write_next`; deferring until a third client needs recoverable exhaustion and K-to-K use is sound.
- **0037.001 (Proof diagnostics):** **Approve.** Returning structured claim, cutpoint, and incomplete-verdict failures from one strict evaluation—preserving `certification_errors`, stderr framing, and identity-based `fn_id` lookup—directly fixes opaque native build refusals.
- **0037.002 (Output diagnostics):** **Approve with one code fix.** Currently `output_prefix` drops `SliceLoad`/`SliceReadLe` on `self.0` into the generic fallback arm; add an explicit arm for output reads so the write-only diagnostic triggers while still allowing `SliceLen`.

**Safety Blockers & Tests**
No soundness regressions if diagnostics stay outside proof, witness, cache, and codegen paths. Two mapping risks need guards: (1) never attribute synthetic or owner helpers (`expansion != "statement"`) to user lines in 0037.001; (2) `SourceMap::origin` uses `partition_point`, so unmarked generated lines can misattribute to the prior K line. Test reordered multi-function modules, mixed cutpoint/transitive-claim failures, missing/synthetic origins, `--json` stderr stability, output reads vs `dst.len`, unaligned K/Beam lines, and byte-span fallback.

**Author Ergonomics**
Opaque errors (`lowered bytes 147..157`, unnamed cutpoints) cost far more time than two-line cursor writes. Both diagnostic RFCs target the right bottleneck, though declaration-level cutpoint reporting still leaves authors guessing which loop bound failed.

**Challenging Rust Comparisons & How K Wins**
`k/scalar` (−24.5% / −14.2%) proves optimization gains over prior scalar K, not Rust parity: `k/checked` (vs validating Rust) flips from −5.3% to +9.2% across link orders, and `roots` (reuse 8) loses by +52.7% to Rust due to FFI/adapter overhead (`reset.rs`), which syntax cannot fix. Single-host Apple silicon data is also narrow. K wins on larger, amortized boundaries where verified `no_alloc`/`no_trap`, bounds elimination, and checked prefix publication into uninitialized storage eliminate `unsafe` Rust risks.
