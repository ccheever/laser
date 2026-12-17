# LLP 0047.010.003, Register placements — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/decision105.txt, SHA-256 694b80333f284d73a0898596ddca09826f99c823279e9a28c495b24a148ee9e7

**Revised Decision Review**
Keeping placements experimental, narrowing claims to last-definition by name with ordered scalar checks, and withdrawing speed claims are sound. The Lean proof cleanly separates parser-supplied names from decoded physical effects, though doubling replay time (14.23s vs 7.21s, under variable load) warns against premature expansion. No ratification.

**Rust Comparisons & Beating Rust**
K beats `live_original` (0.777–0.786), but that private-hook original algorithm uses heavier allocations (120,560 vs 98,400 bytes) and is not an exposed production API. K edges matched experimental safe Rust (`live_rust` 0.983–0.989; `rows_rust` 0.945–0.964), yet loses decisively to `tuned` (rows 1.316–1.341; live 1.034–1.046), `uncapped` (rows 1.369–1.400), and `specialized` (live 1.125–1.143). Those arms win via pass-one specialization, unchanged-row store suppression, skipping, and construction-time invariants—not register numbers (`live_old` 0.993–1.003). To beat tuned and specialized Rust with identical bounds, cap, and proof guarantees, K should encode those algorithmic wins inside checked regions: split pass one, suppress unchanged stores, skip unchanged single-successor rows, and pass verified construction-time width and traversal witnesses through the checked caller rather than rechecking every pass.

**Risks of Test-Only Placements**
Keeping placements test-only risks unoptimized proof costs, feature bitrot around unsupported forms (`rowaddr` raw bases, single-lane loads, wrapping tuples), and brittle local proofs (`Update.lean` hardcodes non-carry registers).

**Next Transfer-of-Control Experiment**
Replace inlined `op` helpers with a real private call boundary: declare named values live across calls and distinct return destinations, verify callee preservation across call edges in Lean, and reject swapped equal-width returns or unpreserved callee clobbers.
