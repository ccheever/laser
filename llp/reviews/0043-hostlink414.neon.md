# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostlink414.txt, SHA-256 91835ef958b47a5995843e4faf58b83702cc780694280d397b07d03439054025

**Evidence Gaps**
- **Unvalidated demand:** Zero of 1,723 sampled files use `extern fn`; the 23-file heuristic cannot separate records from sums, constants, or helper-bearing providers (`part_walk.lsrk`), and the 72,242 waiting lines bundle unrelated requests.
- **Unrepresentative tests:** The 4,096-call tests check scalar transport only—not real workloads, borrows, or pairing-hash sensitivity to imported field edits (`HostUnit::new` hashes normalized IR with `&[]`).

**Experimental Confounds & Rust Comparison**
- Comparing `typeset/paragraph.lsrk`’s state-machine driver against a synchronous K host-polling loop confounds **import ergonomics** with **control-flow architecture**.
- Comparing against idiomatic Rust is unfair: Rust inlines across modules and passes references, whereas K’s `extern fn` enforces an opaque scalar/slice ABI and taints callers with `may_gc` (blocking `no_gc`/`fuel`). Equalize Rust to the same ABI boundary.

**How K Could Be Faster (Preserving Guarantees)**
- Keeping `TypesetParagraph` (12 fields) local in a synchronous K loop eliminates per-step `@export_abi` copies while preserving refusal/cursor invariants.
- Localizing imported record layouts enables full intra-unit scalarization/SROA under existing ownership/Lean checks.
- Isolating `extern fn` calls to cold helpers prevents `effects()` from tainting hot pure loops, retaining `no_gc` fast paths and zero-copy read-only slices.

**Worth Answering & Decision Criteria**
- Determine whether real callers need record-only imports (0043.016) or executable helper graphs, and whether pairing hashes catch same-size imported field edits.
- **Withdraw** if stale layouts link, `effects`/origin checks regress, or equalized host calls underperform the existing driver.
