# LLP 0049.017.012.000, Pure conditional values — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design and results re-review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/decision231.txt, SHA-256 579c56fa0fa881b59cb5999e3e17ad893a51f5366a9873d9de738aeed8209fb4

**Advise: Keep** (no ratification).

**Prior revisions verified:**
- **Padded branch count (Astra):** Checked against `weight.lsrm`. It has one `b visit` (`entry:`); `next:` falls through to `visit:`. The test enforces `replacen(..., 1)` and `count == 1`. Count: 64 prefix + 5 header/exit/first-load + 315 updates ($5\times63$) + 640 tail ($64\times10$) = 1,024 steps (passes legacy fallback); 1,025 refuses in 2.93 s / 0.76 GiB.
- **Final evaluator (Neon):** Complete. All 16 manifests match except proof digest/text (acyclic entry intact), 24/24 tests pass, and `run_tac` stays rejection-only before `decide +kernel`.

**Rust challenge:**
K beats scalar `narrow` Rust (0.86–0.88×) and matches `ordered` Rust (~1.01×), but trails idiomatic native `iterator` Rust by 2.63–2.70× (reader) and 1.37–1.47× (chain), and `fused` Rust (1.30×). Safe Rust auto-vectorizes to paired NEON loads and `addv.4s`; K still issues scalar `ldr`. "No shipping equivalent" does not excuse this gap.

**Highest-leverage next experiment:**
Add verified 128-bit NEON lane-wise ops (`ld1`/`ldp`, `cmeq`, `eor`, `bsl`, `addv`) with multi-accumulator unrolling under existing ordered-event and bounds guarantees, targeting parity or wins over native Rust without `unsafe`.
