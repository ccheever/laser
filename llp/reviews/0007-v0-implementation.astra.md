# Laser v0 implementation plan — GPT directional review

**Reviewer family:** GPT
**Provider / runtime:** OpenAI Codex CLI 0.163.0; gpt-6-astra; max
**Reported model:** GPT-6 (Codex)
**Date:** 2026-10-21 (Pacific); started 2026-10-21T10:38:50Z; finished 2026-10-21T10:44:11Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; pass 1; read-only sandbox in the repository at 7dbb5305b65b0d33ca42ea5cf4a6a3240282ec15
**Runner exit:** 0
**Launch PID:** 42141
**Input SHA-256:** `7e3c577d2fe761a1d22c850df697c565c3c2e891e4ea9cb5c2ade74cf620ebef`
**Response SHA-256:** `79b98b563ca58d066bf06d559b44e1af88f3a12b86808f877509027684b2389e`

[observed] Independent review of the [frozen packet](0007-v0-implementation.panel-input.md): LLP 0007 as first drafted, with read access to the corpus. Three seats ran together; Muse was attempted earlier in the session and its model was unavailable, so it did not sit. No seat saw another seat's response. The orchestrator (Claude Fable 5.1, the plan's author) is not counted as a reviewer; the Fable seat is a separate headless session. The response below is unabridged and advisory; it ratifies nothing.

---

Model: GPT-6 (Codex)

## Fundamental issues

1. **The scope exceeds a credible one-to-three-day commitment.**

   [M1 specifies a minimal parser/checker and Pilot for the subscription slice](/Users/ccheever/projects/laser/llp/0001-fire-language-design.rfc.md:818). This plan instead requires most of the portable language, including generic trait dispatch, effect propagation, ownership analysis, regions, resources, contracts, and extensive tooling.

   These features interact through shared semantic representations. The parser → single sema lane → lowering → session dependency makes integration a substantial serial workload; 36 cores cannot eliminate it.

   **Instead:** Freeze the subscription program and its counterexamples first, then implement the subset they require. Make a running end-to-end program the first milestone. Defer general traits, refinements, derives, unused library families, and tooling breadth. Keep the key encoder conditional on remaining time, and remove JS from this delivery window. Explicitly reject unsupported constructs and use M1’s allowance for labelled dynamic enforcement.

2. **The acceptance criteria do not establish an independent subscription oracle.**

   The plan includes assertions, but never assigns extracting and freezing the incumbent subscription’s expected behavior. Item 23 establishes repeatability, and item 29 requires passing newly written fixtures. Both can succeed while the implementation and fixtures share a mistaken interpretation.

   This matters because the milestone tests whether the proposed model handles actual retained state, mutation, callbacks, and cancellation. [The trace specification explicitly requires public-state observations and deliberately broken controls](/Users/ccheever/projects/laser/llp/0001.003-fire-toolchain.spec.md:343).

   **Instead:** Start the examples/oracle lane immediately. Freeze a small incumbent-derived corpus and expected observations before implementing the corresponding behavior: public state, notifications, errors, logical close, and operation retirement. Require the harness to distinguish a no-op mutator and a callback delivered after close. Preserve independently specified assertions alongside recorded observations. This can remain a small harness; the general lockstep command can stay deferred.

3. **The proposed retention oracle cannot detect orphan reference-counting cycles.**

   Walking from a named root misses a cycle after its last external root disappears. The VM could therefore report no reachable application objects while leaking a subscription/callback graph on every iteration. This directly threatens the memory-management choice being tested, and [§8.7 explicitly distinguishes root reachability from allocator accounting](/Users/ccheever/projects/laser/llp/0001.002-fire-language.spec.md:623).

   **Instead:** Add allocation/release accounting for VM objects and operation-owned buffers, without introducing retaining observer roots. Run repeated create/update/close/drain cycles in one session and require return to a declared post-drain baseline. Include a deliberately orphaned cycle to demonstrate that the accounting detects it. Retain the root walker as a complementary inspection tool.

## Decisions

Confidence expresses confidence in my recommendation.

| Decision | Keep? | Confidence | Reason |
|---|---|---:|---|
| Rust, stable, edition 2024 | Yes | 96 | Suitable representations and tooling; changing language would not resolve the scope problem. |
| Zero external crates | No, as an absolute requirement | 86 | Permit a small pinned, cached dependency set for JSON and hashing. Measure rebuild time instead of assuming dependency count determines it. |
| Bytecode VM versus tree walker | Yes | 89 | Explicit resumable frames suit `await`, stepping, and deterministic scheduling. Keep the VM small and unoptimized. |
| Static/dynamic split | No, as a mandatory v0 coverage promise | 94 | Keep basic static type/effect/capability checks; permit labelled dynamic ownership/lifetime enforcement where needed for M1. Require static supported region escape before M2. |
| Prelude with intrinsics | Yes | 93 | Shared, checked declarations are useful. Keep application subscription behavior in Laser rather than hiding it inside intrinsics. |
| Async test blocks and `Caps.fake()` | Yes | 96 | A direct fit for deterministic lifecycle tests, with fresh fake state per test. |
| Root Cargo workspace and proposed directories | Yes | 97 | Clear boundaries for concurrent work and a straightforward executable/test layout. |

## Verdict

**Request revision.** Keep the Rust/VM architecture, narrow v0 to the subscription workload, and establish behavior and retention oracles first. That is a plausible one-to-three-day project; the current language-wide acceptance list is substantially larger.