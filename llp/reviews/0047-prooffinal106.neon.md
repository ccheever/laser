# LLP 0047.010.004, Private calls — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/prooffinal106.txt, SHA-256 907da4cfcc3d56556c99fb6133bbea5cdb022d1a228a74b7abdc7d654d8ffabb

**Verdict (non-ratifying, test-only scope):** No demonstrable blocker prevents retaining the test-only machine control and scoped Lean checks, keeping inline K, declining solver adoption, and leaving production Rust unchanged.

**Review of revised evidence & pitfalls:**
The revision closes the earlier link-preservation and unreachable-site holes: `RegionCalls.lean` enforces exact forward meets (`incoming == r.defined.map some`), `registerOnly` excludes memory/link instructions, `reachesExit`/`returnsToCaller` compose save, `BL`, body, `RET`, and restore in the link projection, and `procedure_tests.rs` confirms the C runner rejects mutated second-site `BL`/restore/`RET` words before reading cases.

Two concrete negatives remain within scope:
1. **Unbridged semantics (`call_refinement_proved: false`):** Memory, credit, and placement theorems still hold only on the expanded graph; `AllReturn` projects away data, flags, and CPU decoding. This is now transparently flagged, but any move beyond test-only requires a simulation proof.
2. **Missing two-site timings & minor encoder mismatch:** Paired timings cover only one-site `outlined`, omitting the two-site `shared_handler` solver (which regresses by +4 linked words and +2,445 steps in replay). Separately, `source.rs` allows 16,384 lines while `Physical::word` assumes ≤4,096 words for 14-bit `tbz`/`tbnz` offsets—caught by Lean, but silently truncated in Rust emission.

**Challenge to Rust comparisons & how K could beat Rust:**
The 1.2%–4.7% margin over shipping `live_rust`/`rows_rust` (0.953–0.988) is a weak benchmark when `live_specialized` (1.124–1.138), `rows_tuned` (1.323–1.338), and `rows_uncapped` (1.374–1.400) beat K by 12%–40%. Shipping Rust is a conservative baseline, not the ceiling; meanwhile outlining ties or trails inline K (`live_old`/`rows_old` 0.996–1.019).

To beat optimized Rust with the same memory and credit guarantees, K should stay inline and attack Ibex3’s hot loops: (1) hoist per-edge bounds/alignment checks (`w13`/`w11`) out of the fixpoint into a proved one-time pre-pass like `scan`; (2) replace `mergeRow`’s 4-way branch ladder with branchless SIMD bitmasking; and (3) skip unchanged rows via a bounded dirty-bit worklist instead of dense full-table passes.
