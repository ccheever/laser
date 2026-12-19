# LLP 0049.017.012.000, Pure conditional values — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design and results re-review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/decision231.txt, SHA-256 579c56fa0fa881b59cb5999e3e17ad893a51f5366a9873d9de738aeed8209fb4

**Keep** as a development replay; revise claims, not design. No ratification.

**Split count: confirmed.** The isolated source has one `b visit`, and the body falls through into `visit`. 64 prefix + 5 + 5·(1+…+32) = 315 + 64·(4+6) = 640 gives 1,024. Astra's 1,088 needs an eleventh tail step that doesn't exist; 5,056 needs a second `b visit`. Legacy-mode acceptance plus refusal at +1 pins the count independently. I took the 62 pads as generated, not hand-counted.

**Prior revisions.** Manifest repeat, final trial and memory record are met. Still weak: timings are single builds under load, and successful proofs now cost about +25% time, +42% RSS (weight: 1.62→2.03 s).

**Rust challenge.** The rule buys expressiveness, not speed: Batch/Four is 0.99–1.00, never fully below. K beats non-vectorized Rust (0.88–0.90) and the same-guarantee volatile control up to n=257. It trails that control 1–3% at 4,096, and trails the iterator 2.67× reading, 1.37× chained. State that plainly.

**Next experiment.** Lanes' four partial sums are already a vector accumulator. Decode one 128-bit load as four ordered samples, `cmeq`/`bic` as `choose`, `add.4s` lanewise, under the unchanged checker and 256-node limit. Retain only at iterator parity at 4,096 without author proof.
