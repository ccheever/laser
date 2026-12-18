# LLP 0050.001.008, One contract through linking — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rcontract181.txt, SHA-256 0b2d83e33657a82f28ee982d1b641f108664cdadf13911ac8ddda1627c0623ce

**Recommendation — revise the experiment before drawing conclusions.** The design can falsify scalar substitution at one call site. Several broader commitments need tighter tests.

### Blocking issues

1. **Meaning.** `portable` evaluates `worker.source` at one sufficient budget. Pin the public definition and argument mapping independently of selection. Change the source while retaining identical machine words and require rejection. Restrict the initial claim to successful evaluation or test fuel exhaustion explicitly.

2. **Independent implementations.** Require the rescheduled worker to pass transfer and the countdown to pass direct refinement despite incompatible branch traces. Prove countdown termination and a separate machine-work bound. An early status write alone does not test store rescheduling. Move the store across independent work or cut that promise.

3. **Returns.** `Run` preserves fewer registers than Cascade’s declared clobber list promises. Try a replacement that destroys x9. Require rejection or restoration before return. Retain independent payload and clobber variation. Test a missing high word and unauthorized edit before claiming wide composition.

4. **Routing.** `combined` closes over `caller` and `linkedEntries`. Parameterize the consumer proof once over checked image evidence. Instantiate it unchanged for both link orders. Redirect only the second call to the original while retaining both workers. Behavioral verification should pass and demanded selection should fail.

5. **Repair.** Freeze the consumer proof before substitutions. Record the expected first failing obligation for each mutation, actual diagnostic, edits and replay cost. Include a stale transitive dependency. Empty builds alone cannot demonstrate safe incremental repair.

### Future work and Rust

Defer changed layouts, extraction, inlining and production selection. Keep ordered-effect transfer as an optional shortcut alongside direct refinement.

The C oracle checks correctness. Cascade timings cannot explain the integrated 10.5% Rust deficit. Benchmark equivalent optimized Rust with identical graph construction, outputs and allocation policy. Test proof-backed scratch reuse, redundant-load elimination and caller-specialized inlining while preserving ownership and observable effects. Require paired integrated timings, uncertainty and memory costs before adoption. Keep shipping Rust.
