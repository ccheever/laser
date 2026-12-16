# LLP 0035 reserving fragment IDs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the ID reservation and publication experiment, research and RFC excerpts, source, tests and paired results. Dispositions are in LLP 0035.
**Input:** Laser-Place.dah8JK/panel/place.txt, SHA-256 b1d1eae7b7f9daaf977cb9a39c5f1d953bc4bf3c26a091022a83aa225d0b14c9

**Verdict — No variant warrants further confirmation under the stated gate.** Keep Rust in place. Retain `hint` as an experimental control and proceed to the next port section.

1. **Correctness and ownership.**
   **Observed:** The exclusive borrow, shared interruption guard, monotonic cursor and sentinel handling support the reservation protocol. Fault, reuse and mixed-API tests provide convincing evidence. Peak requested memory increases by eight bytes. K’s named parameters and Boolean check are readable, but certification ends at reservation.
   **Inference:** The remaining risk is maintaining the correspondence between graph and host cursors. Encapsulate both integers behind one private issuance operation. Add a test that deliberately corrupts the host cursor within an authorized range and demonstrates what the native check cannot detect. No new syntax is justified.

2. **The Rust comparison materially changes the conclusion.**
   **Observed:** `hint` improves isolated issuance by 53.84% versus old K, yet insertion, lined insertion and burst all have intervals crossing zero. Layout aggregate worsens 0.20% [−1.58, +2.10]. Against `hintR`, those three insertion workloads regress 7.51%, 6.88% and 16.20%. The apparent 15.60% burst win against shipping Rust already exists in old K.
   **Inference:** The hint recovers an adapter regression. It establishes neither an integrated reservation benefit nor parity. Preserve both Rust controls and repeat the candidate executable itself in future trials.

3. **Highest-value next experiment — isolate space retention.**
   **Observed:** With native ID issuance eliminated, `local` trails `localR` by 2.36% on issuance but 65.75% on hold-and-issue. Every measured layout insertion retains an existing space.
   **Inference:** Space retention is a stronger optimization target than further ID batching. Measure retain-only under identical borrows, inspect linked hot paths, then test cross-boundary inlining of the checked retain while preserving hold order, tickets and poisoning. Reject the hypothesis if the isolated gap persists or integrated insertion and layouts fail to improve against equivalent optimized Rust.
