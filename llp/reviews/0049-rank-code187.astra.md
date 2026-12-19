# LLP 0049.017.010.003, A ranked rule at loop headers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/code187.txt, SHA-256 78f8db546bb56b16bb1c9eafa80ee4fe2eea75bb73f060cc2438a2966e64c2e2

**Medium — Call coverage.** `ConsumerSlot.other` and `.input` exclude reuse of the writer’s result slot and expired input storage. These restrictions narrow the sequential-call claim. Separate persistent trail protection from caller-specific lifetime assumptions. Prove a reuse variant or document the stronger contract.

**Medium — Read footprint.** `accessible` establishes readability, but replay retains popped cells. Agreement alone would tolerate an unnecessary read of a formerly live slot. The displayed instruction paths look correct. Expose a per-load live-index obligation if authors need a reusable no-dead-read guarantee.

**Low — Regression coverage.** Instantiate `pair` itself with the dirty-register sample. Derive 27 from its witnesses, reject the stale sum, and exercise empty capacity, full-capacity removal, and consumer overlap with either publication word. Existing tests establish several ingredients separately.

**No blocking defect found.** `sound` supplies an actual segment, strict descent handles overlapping headers, and `advance` preserves ordered edits through replay and source composition. `consumed` constructs a caller witness, quantifies over compatible states, and connects both published halves to the replayed prefix. Dirty upper bits are handled explicitly. `lastAppend` already supplies the missing convenient all-slot corollary.

**Comparison limits.** Ordered-log equality is stronger than final-storage equivalence where Rust can elide writes. Compare both contracts separately, including integrated feed/fare costs. Unchanged binaries earn no performance credit.

Static review only. Remaining layouts, imported semantics, machine-level caller behavior and independent Arm correctness remain unverified here.
