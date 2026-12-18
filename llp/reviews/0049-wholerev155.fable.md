# LLP 0049.019.003, Inspect whole procedures — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/wholerev155.txt, SHA-256 58695319e2f45c6ff97327082cc31935d76f405f255200dd15edb96c89bc3a01

**Verdict: partly.** The unification direction is right (one signature, shared words, refusal over downgrade), but neither barrier is isolated yet.

- **Control is author-confounded.** 160/213 words against 128/135 after twelve minutes cannot separate grammar from search. Run Gold's 263 words through the shared decoder and publish per-word admit/refuse.
- **Proof barriers were measured on other graphs.** The rename pass evades the in-place rule and adds an `x8` clobber, so it shows only checker incompleteness. In Gold, hit's control flow is acyclic and dispatch needs only `clz∈[11,28]`. Fit's `Lretry` reseeds `w7=20`, so single-counter descent fails; use a phase-lexicographic rank.
- **Refinement.** Fit agrees unconditionally modulo read order; only hit needs monotonicity. Prove memory safety independently of it.
- **Reject "no distinction left".** Identical words previously ranged 0.499–1.307 without a shared call site. Identity calibrates noise; it is not K performance evidence.
- **Rust.** Add Gold's algorithm in NEON intrinsics and Gold's words via `global_asm!`. Otherwise the gap measures algorithm, not language.
- **Speed.** Prove hit first. Then prove one 24-word block equals 24 scalar iterations as a loop-free bitvector lemma.
