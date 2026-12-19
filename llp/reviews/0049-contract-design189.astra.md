# LLP 0049.010.000, Check a guarantee through a K call — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/design189.txt, SHA-256 e1625c9731a4a94ea0a14b7f97ca180a1e0b16e323628f5a8dcae67220eab6e3

**Revise, then keep experimentally.** Resolving calls before site assignment gives Lean and native emission the same program. Separate proof plus site remapping adds two obligations — proving site correspondence and binding the linked implementation. Explicit-only grouping makes duplication predictable but forces users to manage proof boundaries after extraction. Prefer automatic resolution with deterministic limits.

**Correctness blockers**

- `imported_target` checks signature agreement but permits matching edit modes and projections. Enforce read-only eligibility independently across the entire dependency closure. Reject cycles initially.
- Construct every clone from immutable, pre-mask IR. Clear export status and inherited approvals, regenerate sites, and preserve source provenance. A private clone loses exported entry checks, so every incoming edge needs a proved requirement or an emitted guard.
- Define provider replay precisely. An intermediate provider may itself need import resolution to satisfy certification. Replay its public definition in its own transformed module. Requiring its unresolved version to pass would defeat multi-hop extraction.

**Tests** should compare ordinary build, grouped replay and verify on the same graph. Add a warm transitive private edit preserving the interface, a diamond with duplicate names and IDs, an unsupported dependency, and a budget overflow. Inspect object symbols and execute invalid public calls under normal and forced checks.

**Rust comparison:** Cloning changes optimization visibility. Compare equivalent optimized Rust with matched inlining opportunities and shipping Rust separately. Measure paired runtime, cold and incremental builds, peak memory and linked text size. Guard removal alone establishes no speedup.
