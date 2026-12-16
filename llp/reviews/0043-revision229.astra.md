# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/revision229.txt, SHA-256 48b29369ab11a3f74b9c4a5752839bec76d6a1253b38e9ed96eb281c5aa2d2df

**Reorder to correctness → proof replay → signed loans → private arrays → imports → labels.** Replay against the coordinator’s compiler first. Count independent consumers only after removing stale failures.

- **Compiler repairs.** Keep wrong answers and the missing multiplication helper first. Link and execute wrapping products against an independent reference. Move literal replay ahead of new arithmetic proofs. Change only the prefix binding and check whether unrelated approvals survive.
- **Verification.** Split widening from remainder reasoning. Test `u64::MAX + 1` as the overflow control. For the original loop, length four is safe and three fails. Require independent Lean replay before deleting checks. Measure verifier time separately.
- **Signed storage.** Try the initialized shared arena loan first. Grid already isolates it without a host boundary. Test growth during borrowing and reads beyond initialized length. Keep native signed marshaling independent.
- **Language design.** Split private array values and indexed stores from projected loans. First falsifier for value semantics: replace the root during indexing, edit a sibling during replacement evaluation, then fail bounds. Verify prior copies, surviving effects and trap order across backends. Keep the cap and whole-root borrowing.
- **Imports and labels.** Require one real source join to disappear. Change child padding and compare incremental against clean builds. Defer label reordering pending another consumer.

**Challenge the Rust comparison.** Wasm compares K variants only. Native runs shared compilation load and omit block uncertainty. Randomize matched K, equivalent optimized Rust and shipping Rust within quiet blocks. Repeat integrated timings and isolate stack, copies and peak memory.

Profile resize first. Try eliminating unobservable aggregate copies and redundant proven guards. Identical Arm64 output already weakens the case for faster execution from added preconditions alone. Keep Rust in production.
