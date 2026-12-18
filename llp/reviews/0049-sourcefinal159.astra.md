# LLP 0049.019.004, Block facts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sourcefinal159.txt, SHA-256 cda0848c576d69e1679bd09eaf23ec302a3798bc8d1d3409a42fdf9a3af4dfa9

**Verdict: No blocking correctness defect found** in the conditional agreement theorem or the supported arithmetic and loop semantics.

Two remaining coverage gaps:

- **P2 — Linked-image coverage.** `export()` omits `--require-linked-entries`, so the arithmetic and interleaved ABI probes do not satisfy the stated every-fixture requirement. Link their matching stubs and require the image, or explicitly scope that requirement to agreement fixtures.
- **P2 — Frame fidelity.** `frameCheck` establishes that declared clobbers cover decoded writes. An exporter regression emitting every GPR and SIMD register would still pass the shown tests, silently weakening preservation. Add independent kernel assertions for exact exported banks, including an unused permitted register, distinct scalar/vector indices and W/X aliasing.

The trust boundary otherwise looks appropriate. `Agrees` requires successful finite executions with matching results, and the concrete tie establishes a defined disagreement. Guard-before-invariant evaluation matches Pilot. The exporter, ABI interpretation and instruction semantics remain trusted. Source addresses use unbounded naturals, so future agreement fixtures must retain explicit address-extent assumptions.

**Rust comparison:** Benchmark against optimized `partition_point` over the validated initialized prefix and `u32::min` for clamp, preserving rejection behavior and equivalent call boundaries. Compare both schedules with paired measurements. Explore overlapping independent loads and branchless interval updates while retaining proven load bounds and frame preservation. No performance conclusion follows from this revision.

Static review only, as requested.
