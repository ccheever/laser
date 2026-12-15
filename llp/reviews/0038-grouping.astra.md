# LLP 0038, Constructing directional runs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Runs.wb963i/panel/grouping.txt, SHA-256 3f155a6f7501f9dc69c3db4b3e01d663d09c7b4fd68a130d7e7199dd614c9cb0

**Disposition — Revise.** Retain the experimental port and continue research. Keep shipping Rust in production. I found no grouping mismatch on valid embedding output, but the LLP needs a stronger account of reachable states and performance limitations.

### Correctness and guards

- X9 filtering, level boundaries, start and end directions, and restart eligibility agree with shipping Rust. Preserving original classes is necessary for overridden isolates and PDIs. Add a compile-time assertion that bits 16–20 are disjoint from `EMB_RESTART`. Its definition is absent from the supplied material.
- The forward-ordinal check holds because a matched PDI is active and follows the run’s last active scalar. Consequently, `run < at` correctly identifies roots across suspension. A one-based link can reach `u32::MAX`, while a valid run ordinal cannot. The separate stop sentinel is sound.
- **A valid upstream state can produce an already-visited target.** At base zero, use 63 RLEs followed by `RLI B RLI B PDI PDI`. The embeddings reach level 125, both isolates overflow, and B receives the paragraph level without resetting the stack. Both PDIs occupy the same run. The outer opener visits it first. The inner opener must terminate when it encounters that visited target. The implementation handles this correctly. Document it and add an explicit transcript regression test. Avoid assuming that matching PDIs always begin distinct runs.

### Scheduling and ownership

The prepaid yielding transition, bounded end initialization and per-run copying preserve aggregate credits. Rust retains ownership, native borrows end before suspension, and dropping the private job handles partial writes. The guards establish access safety while relying on the host for coherent cursors and run mappings. Document that distinction.

Equal poll counts conceal a meaningful latency regression. At 2,048 scope scalars, median poll maxima increase approximately 55–60% across all four settings. Repeat under quiet conditions and compare against shipping and aligned Rust. Also test cancellation immediately after a root selection and midway through a continuation chain.

### Performance and ergonomics

Eleven section wins against shipping demonstrate the value of compact storage and revised traversal. The equivalent Rust implementations expose four resolved section losses against aligned Rust and three against ABI Rust, with zero resolved wins against either. The ABI shim also trusts its caller, so it cannot isolate code-generation cost from contract enforcement. All integrated equivalent comparisons remain open. Shipping wins six public, three scheduled and three preparation comparisons. The future grows by 184 bytes over prior despite heap savings.

First optimize `level_runs` by retaining the current end locally and writing it at level changes and batch exits. Preserve PDI assignment, bounded initialization and resumable state. Benchmark the same optimization in Rust.

Explicit parity branches and `tick + 1` are readable. Shared named masks and flag definitions would reduce coordination errors. No language change is warranted. Require demonstrated parity on every primary workload before adoption.
