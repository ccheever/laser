# LLP 0038, Line-local box paths — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed line-local walk and preliminary measurements. LLP 0038 records the subsequent fixes, controls and results.
**Input:** Laser-Paths.TmLhQ4/panel/paths.txt, SHA-256 f3bcda4fb7cee6d14587b30b053cd9aa7b5bcdf16e8c92a59ded8b4a292624c4

## Disposition

**Accept as an experimental section. Continue the port. Retain shipping Rust.** Dense line-local keys remove repeated ancestor lookups and establish a useful ownership boundary. The preliminary timings establish neither parity nor the cause of regressions. Record the gaps and optimize the integrated subsystem separately.

## Correctness, ownership and scheduling

The final `paint.rs` caller looks coherent. Observation retains the innermost member, attachment resolves parents after discovery, and publication follows returned keys. Strictly decreasing paragraph indices establish termination and distinct pieces even when dense keys increase.

Border-before-margin arithmetic preserves stock rounding. The opener comparison and RTL adjacency transitions match stock. Publishing `path.outer` early is sound provided publication neither reads the evolving interval nor suspends.

The caller correctly charges `count − 1` additional steps. The eight-step limit belongs to the adapter, since K accepts arbitrary output lengths. Parent validation also reads one ancestor beyond the paid window. Document that bounded lookahead explicitly.

## Adoption blockers

- **Failure ownership.** Rejection and publication panic can leave adjacency ahead of fragments. Assertions alone do not establish that a caught unwind cannot resume the job. Verify the owning API or enforce poisoning.
- **Representability.** Establish whether existing paragraph limits imply the new member bound. Otherwise provide a defined overflow outcome or Rust fallback.
- **Semantic assurance.** Existing safety certificates do not establish path correspondence, fragment extension validity or credit conservation.
- **Performance.** Require the planned isolated comparisons against equivalent optimized Rust and shipping Rust on every primary workload. Account for the additional allocations and retained capacity.

## Concrete tests

1. Inject rejection after every prefix and panic after every publication row. Verify destruction, no escaped output and impossible resumption.
2. Differentially generate branching sibling trees with shared ancestors, permuted discovery, simultaneous openings, clipped continuations, mixed directions and culled discretionary hyphens. Compare intermediate adjacency, fragment identity, interval bits and remaining credit.
3. Exercise zero available credit at the scheduler, roots exactly at window boundaries, and repeated irregular budgets. Test maximum representable membership and first overflow through the actual insertion path using a reduced-limit fixture.
4. Extend forced ABI coverage to return-storage overlap where the contract requires rejection.

## Rust controls and performance

Suppress ship, prior and direct section percentages. They measure substitute kernels. Add an optimized Rust control that traverses dense links and publishes directly without materializing scratch. Separately time replay reset and kernel execution. Verify generated code, inlining and equivalent validation. The 271 unboxed paragraphs measure collateral regressions only.

To beat Rust, amortize table storage, specialize shallow paths, carry validated parent rows forward and investigate fusing traversal with bounded publication. Preserve disjoint loans, exact rounding, paid progress and rejection semantics. Give Rust the same optimizations.

## Language proposals

Record reads and explicit `edit` are readable. Propose generated shared flag definitions and named ABI argument bundles now. Prototype a checked, equal-length output-column abstraction with disjointness and initialized-prefix guarantees. Defer new traversal syntax and general key types until another port demonstrates recurring demand.
