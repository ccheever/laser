# LLP 0049.017.012.002, Consecutive ranges in one entry — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rangesconfirm234.txt, SHA-256 a371f4e68e894317ff190b14197a1697b8a1b95fbbf16429dd0996f5cbc6c398

Reproducibility objection is resolved: `trial.py` includes `return row` and explicit `--time` commands. Fused data is now present: Cascade loses to fused/fused4 Rust on mixed batches (1.25–1.48×) but beats them at 257 (0.60–0.92×) and mostly at 4096.

Remaining limitations: no shipping equivalent; link rotation moves K while Rust callees stay fixed; rotations share seeds; `runtime_binding_verified` remains false; tuned Calibrate still trails external Rust (1.81–1.89×) and fused Rust (2.29–2.32×).

To beat optimized Rust with equal guarantees, K needs proved vector stores, sound event-reordering/pass-fusion equivalences, and leaner mixed-length dispatch.

No blockers for experimental retention; no ratification.
