# LLP 0049.017.013, Checking callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design assessment. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/localassess237.txt, SHA-256 0cbef56aec95d15da796937e5e5e1f2ddadf62066aebe69f2f9c347199ffb1a6

**Keep both Drafts with revisions.** I find no remaining correctness blocker within the stated symbolic caller and concrete W-leaf model. The distinct-call-site checks, alias invalidation, atomic exits, unsigned progress argument and ordered memory history address the central design risks. The leaf theorem establishes a useful separate refinement. Caller instruction interpretation remains trusted.

**Revise the evaluation.** The timing shuffle has a concrete defect. Repair consumes four random draws per shuffle, and each round consumes 40 across both workloads. The generator’s low two bits therefore repeat at corresponding shuffle steps. Repair’s modulo-four and modulo-two choices are fixed within each placement. Replace this shuffle with unbiased bounded sampling, report arm-position counts and repeat the paired comparisons. Treat the small Repair differences against out-of-line Rust as unresolved meanwhile. This does not undermine the large Lift regression.

**Challenge Rust on equivalent terms.** Keep optimized inline Rust primary for application performance. Its 12.38–12.48× Lift advantage at 4,096 combines several freedoms. The scalar control still wins roughly fivefold. Out-of-line Rust pays a broader calling convention and larger frame, so its near-tie establishes little about optimal strict execution. Add a private-convention Rust control where feasible. No shipping counterpart exists.

**How K could win.** First rotate the loop so an initial jump reaches a bottom `cbnz` header, eliminating one branch per active visit while preserving every call, reload and ordered effect. Test Repair across zero densities and clustered inputs. Separately pursue verified forwarding, modular reduction and SIMD under an explicit value contract.

Withdraw Early as a speed claim. Retain Thin as a changed-specification experiment. All post-freeze trials remain same-author development evidence. Keep Rust in production.
