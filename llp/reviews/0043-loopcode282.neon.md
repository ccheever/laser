# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode282.txt, SHA-256 af71c61683d19738b29cb613ad31977869155720f62e885eddddc5694e9cab76

**Correctness:** Soundness holds—all proposed capacities, counter bounds, and `capacity::prove` certificates pass `ProofCert::verify` and replay. Two completeness bugs exist in `output_bound`: `find_map` stops at the first top-level `v+=1` before checking `stores_at` (an earlier unrelated counter hides `n`), and unlike `stores_at`, it ignores `IrStmt::If` bodies (missing guarded-increment filters).

**Hidden regressions:**
- `preferred_bounds` keeps failed candidates across fixpoint retries and leaks into nested `for` loops until outer-loop exit, shifting inner-join indices and adding prover work.
- `capacity::prove` scans up to 256 hypotheses on every failed 2-variable unit goal in `prove_with_graph`, risking suite-wide compile-time overhead.
- `propose_capacity` breaks on the first `x+y<=z`; on two-live-branch joins (`&h_t`), a `then`-only capacity can shadow a shared one.

**Simplifications:** Move `stores_at` into `find_map` (recursing into `If`), remove dropped invariants from `preferred_bounds` during fixpoint iteration, and gate `capacity::prove` on whether 3-variable hypotheses exist.

**Rust comparisons & K speed:** Treat Rust parity claims as unestablished without paired, noise-bounded benchmarks on identical inputs. Preserving all safety and fuel guarantees, K can speed verification by indexing 3-variable hypotheses once per `Prover`, and speed runtime by hoisting or amortizing proven loop-carried bounds and fuel checks per chunk rather than per site.
