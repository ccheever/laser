# LLP 0049.017.010.003, A ranked rule at loop headers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/assess187.txt, SHA-256 b811226f55e7185e3363219aea8574f03671ba927d71bb1e3d89c296514036d0

**Recommendations**
- **Common ranked rule (`Rank.lean`): Keep.** Strong induction on `rank`, forced first-step execution (`false` cut-flag), and write-log replay are sound and block vacuous cycles.
- **Willow switch: Keep.** Removes bespoke induction and `thenRun` stitching while keeping the frame lemma; +515 bytes and flat check times are acceptable.
- **Private Trail proof: Revise.** Keep private until bound to ordinary compiler selection and checked obligations.

**Objections & Challenges**
- **Logical/memory gaps:** `Receipt.receipt` models `fare`'s output via a manual `update` rather than machine-level publication in a unified memory step; `stored` only protects 4-byte-aligned code addresses (`p%4 = 0`).
- **ABI & validation scope:** `pair` assumes valid inputs (`n ≤ cap ≤ 1048576`) and stronger caller persistence (disjoint output slots, retained inputs), leaving `reject`/`fareInvalid` separate. Darwin arm64 struct-in-register marshalling, stack limits, and caller instructions remain unverified.
- **Rust comparison:** Apples-to-oranges. Rust uses 4-wide batching, legal store-eliding cancellation, and `FEAT_CSSC`; K proves a stronger ordered-write log on a 1-ID scalar loop. Adjusted K failed 3/48 timing controls.

**Next Generalization**
Bind `Loop.Closed` to compiler-generated ordinary selection obligations, then generalize to multi-header/nested loops (well-founded ranks) and unrolled ordered-write loops.
