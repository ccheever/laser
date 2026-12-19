# LLP 0049.017.011, restoring room after a pop, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results after revisions to Rust, timing order and linked eligibility proofs. Before separate layout follow-up.
**Input:** Laser-Ibex3.M7rKdG/panel/reopen214.txt, SHA-256 728a9ee54ae82453dd9de908a909f57baa88b116edc177b2d72734b3ea4517c1

## Independent re-review — Draft LLP 0049.017.011

**No remaining soundness blocker apparent for the scoped development experiment.** Performance blocks any general speedup or parity claim.

### Proof and scope

The revised rank, scalar continuation and ordered `Prefix` composition support progress on every restart. `Region.transfer` preserves the execution state and edit sequence across schedules. All four linked placements have eligibility and recovery evidence.

Keep eligibility explicitly conditional. `Eligible.first` establishes arrival at the decoded paired load under the window premises. `Recovery` supplies a concrete distinguishing execution. Neither independently establishes a universal execution-history theorem.

The proof-only simplification requires no retiming given successful rebinding to identical executables. Credit the author for adapting supplied machinery and the integrator for linked verification and evaluation. Preserve proof reuse.

### Runtime findings

Across all four placements, every original workload has a worse median against previous K at matched addresses, in both modes. Integrated ratios range from **1.004–1.295×**. Every original integrated median also loses to tuned Rust.

Targeted recovery produces genuine but selective gains. At 4096 inputs, integrated retrace ratios are 0.814–0.816× previous K, 0.929–0.932× Renew and 1.250–1.252× tuned Rust. Cycle regresses 28.8–30.6% against previous K. Report these separately.

### Rust and measurement corrections

Renew’s count assertion resolves the earlier precondition issue. Its emitted code retains both append stores and a 16-byte stack frame. Inlining remains permitted. Tuned Rust can omit intermediate writes. Retained Gale introduces volatile constraints. Neither isolates the cost of K’s ordered-log guarantee. No shipping Rust comparison exists.

The revised counterbalancing addresses the earlier ordering defect. Label intervals as per-cell bootstrap estimates over twelve blocks. Report linked x7 refill separately at 244 bytes.

### Next experiments

Investigate the large append regression first. Test instruction alignment independently of renewal policy. Cache the live top and increment the exact end by two, capped at input length, after cancellations. Preserve every store and prove restart progress. Test fused fare separately with a prefix-sum invariant.
