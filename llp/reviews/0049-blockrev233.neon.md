# LLP 0049.017.012.000, Independently checked labels — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/blockrev233.txt, SHA-256 5964cbee36f790aa1cc2733e7a6b30cdde8637b0c31f8c36368d3249fa8de3fb

**Verdict:** Conditional pass for bounded research only. No ratification; Rust remains in production.

**Revision & Soundness Check:**
The second pass resolves both prior diagnostic blockers. `Diagnose.detail` replaces `dbgTrace` with a post-failure diagnostic-only replay that reports a transfer failure only when relaxing that class changes the block verdict, eliminating speculative false positives while keeping `validate` strictly kernel-checked (`decide +kernel`). Added tests directly address prior panel asks: singleton intervals (`uses_blocks()`), `Group.join` mismatched destinations (`d ≠ e`), stale flags across labels, repeated-store rereads, orphan cycles, and exact 1,024-step / 256-word budgets split across headers.

No correctness or termination regressions found in `blocks.lean`, `group.lean`, `choice.lean`, or legacy `cycleFor` paths. Strong induction on `total * period + phase` and reachable-root discovery in `check_paths` are sound.

**Remaining Blockers / Caveats:**
No must-fix compiler blockers for this bounded research path. Two documented boundaries remain:
1. `handoff.lean.in` proves abstract `Wiring` rather than linked Rust caller instructions.
2. `Blocks.assemble` relies on the Rust frontend for structural reachability and step/word budgets.

**Tests to Add:**
- End-to-end multi-label test exercising value-replay (`hasSelect`) with a branch joining mismatched `.again` destinations.
- Linked-caller negative tests (exhausted length, stale base, wrong output pointer, substituted branch word).

**Challenging Rust Comparisons & How K Can Beat Rust:**
The harness fairly pairs FFI baselines (`same`, `intrinsic`) alongside inlined `rust`/`fused`, though in `chain` mode `inline8` still pays FFI for `stride_integrate` while `rust`/`fused` inline `advance`. Report `-C target-cpu`, proof time/memory, and paired uncertainty. With identical guarantees, K can beat Rust by using interval-gated labels to skip NEON setup on short inputs (`n < 8`), drop vector live-ranges before scalar tails, and schedule multi-accumulator `ldp` pipelines LLVM fails to emit.
