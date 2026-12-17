# LLP 0049.012.008, Logical iterations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/stepsfix129.txt, SHA-256 d66223023e8a2aa8ed032a504e8ed84fe18ef1550ca21a76f822ff4e71cf5318

**Independent follow-up review — no ratification**

**High — Native acceptance still permits skipped copies.** `cycles.rs` explicitly accepts `[A, cond(3), A, cond(-3), A, R]`. The first conditional can jump directly into cleanup, skipping the second main packet. `linear()` permits any outward conditional edge. Require interior exits to lead exclusively to failure returns, or conservatively reject them. Reverse this positive test and add a four-lane equivalent.

**High — Audit lost C checks.** The scheduled path returns before ordinary `While` emission and receives no invariants. Lean checks invariants each turn. Establish which runtime checks and instrumentation the ordinary emitter performs, preserve them through a shared emission routine, and test failing invariants in every lane and cleanup. Replaying captured C text also records one logical call site for five physical occurrences. Report both explicitly.

**Medium — Proof and first failure.** Retaining original guards resolves the earlier guard-elision objection. The instantiated trace theorem now covers logical attempts, exhaustion, failure and exit. `Option` still erases failure site and status. The supplied C returns immediately, and the injected-call test is useful. Extend it to two independently failing calls per turn and small fuel budgets. Provider membership is stronger, but a transitive packet-set hit cannot identify which call produced identical native words.

**Performance.** The supplied object has four distinct row addresses and accumulators, **35 main instructions**, and 11 cleanup instructions. It fails `@32`. Try a proven remaining-group countdown with flag-setting decrement, deriving cleanup position outside the hot loop. Preserve logical guards and failure order. Separately investigate a verified four-row SIMD reduction that minimizes scalar transfers.

Compare matched scalar, ordered-four and split-four Rust against independently optimized and shipping Rust on original vectors, all residues and both applications. Inspect linked code and report paired uncertainty and memory costs. No scan result establishes emitter parity.

Tests remain unverified in this packet. Keep Rust in production.
