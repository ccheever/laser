# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode386.txt, SHA-256 32f52a7cad8d93bf7370eba498926d798849f154dbd4f572466d0437940be53c

**Correctness:** Single-arm isolation, v3 schema, exhaustion precedence (exit 3 over 1), and v2 compatibility look sound; instrumented counts confirm zero cross-arm leakage. Two minor nits: text mode prints `FAIL` lines inside `compare()` before `run()` prints the `{arm} test {path}` header, and v3 still emits `fuel_exhausted:0` for native arms.

**Performance & Rust Comparison:** Both gates pass locally (Pilot ~1–5% of full CPU; 1:1 sweep ~0.51), but the packet omits all Rust baseline timings and answers. Comparing cold three-arm C builds against Pilot exaggerates gains; against Rust’s incremental `cargo test`, K’s uncached per-entry Clang invocations are the real bottleneck. On high-survivor or compute-heavy suites (note `grid` rising to 4.8%), Pilot-first screening adds pure replay overhead.

**Speeding Up K Safely:** Parallelize `-O3` and ASan/UBSan builds; cache verified dependency `.o` files by IR/flag hash; add single-invocation Pilot-then-native early-stop to avoid re-elaboration on survivors; and lower Pilot to bytecode with cheap per-case state resets.

**No ratification.**
