# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/fireplus98.txt, SHA-256 bc8ce4d0d95d434fcfc698bc0a7fabe3a00e609facf3cceb220d1fc2f50240e8

**Remaining material blockers for Draft (`0048.002.000`):**

1. **Handoff & identifiability:** At 1 treatment vs. 2 ordinary sessions/task, the pilot cannot separate the 3-bullet paragraph from session/task noise or authoring bias—especially when existing READMEs already carry digests, commands, and failed probes.
2. **Admissibility:** Private trials remain `proved=false`, `selectable=false` with unproved host ABIs. Three oracle mutations do not establish arithmetic or ABI equivalence; private admission cannot substitute for production parity.
3. **Controls & beating Rust:** Neither example has shipping Rust; `controls.rs` (`halves`) beats K ~3× via unverified `unsafe` intrinsics while `libyuv` drops checks. Under *equal* guarantees, K can beat optimized/shipping Rust by propagating caller proofs across real K boundaries to elide redundant guards/tails (e.g., short-row overhead), plus checked local calls and author-defined, Lean-checked lane ops—not bare leaves.
4. **Held-out & thresholds:** Bonferroni `1−0.05/m` across all nominees, controls, workloads, and placements will starve power under stereo's ~30% inter-series drift; fix a small primary contrast set with a pre-trial power/drift gate.

**Fix:** Scope pilot to fault/friction checks; enforce contract-matched controls; add a power/drift gate. **Remove:** n=1 net-saving retention claims. **Keep:** plain-patch control, replay/invention split, held-out instances, strict production bar.
