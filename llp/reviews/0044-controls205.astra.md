# LLP 0044, Performance control with evidence — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/controls205.txt, SHA-256 139aa68e972d272a4539538adfe1c99298baa479d47ac870a7fda654b20b553b

## Independent review of LLP 0044

The proposed order is sound. Establish trustworthy source answers, inspect emitted work, then test optimizations. None of the four experiments establishes a production performance claim.

### 0044.000 — Proceed

**Strongest counterexample.** An imported provider changes its implementation to require cleanup while retaining its signature. A warm query keyed by interfaces and checkout revision returns the previous effect answer. Both revisions can share a commit identifier during local edits.

**Smallest improvement.** Include a content identity for the complete resolved graph, target and relevant compiler configuration. Test an uncommitted dependency edit followed by reversal. Require warm and fresh answers to agree at each step. Label layout and effects as source evidence, with separate query-success and claim-status fields.

### 0044.001 — Proceed

**Strongest counterexample.** A bulk implementation preflights the entire input and refuses without writing anything. Repeated checked pushes would retain the successful prefix before the first refusal. Both implementations return failure and can appear equivalent in a throughput benchmark.

**Smallest improvement.** Specify the accepted length, first refused index, final count and complete backing contents for a partially fitting input. Require these observations from every comparator.

K could exploit the private count invariant to eliminate redundant bounds checks inside a successful push. Confirm the eliminated check in optimized output while preserving rejection and invalid-read behavior.

### 0044.002 — Revise

**Strongest counterexample.** Two relocatable objects contain identical call instruction bytes but reference different callees through relocations. A perfectly authenticated instruction listing can conceal the difference that explains the performance gap.

**Smallest improvement.** Include relocations and symbol identities in the listing, record the disassembler version and mark unresolved destinations explicitly. Test a callee change that preserves instruction bytes. Keep attribution unknown when inlining obscures provenance.

An object establishes surviving instructions at that stage. Dynamic traffic, executed paths and final linked calls require separate evidence.

### 0044.003 — Revise

**Strongest counterexample.** The deliberately wrong alternative passes because the selected execution path silently uses the portable implementation. Agreement with Rust then provides no evidence about the alternative.

**Smallest improvement.** Require positive evidence that the selected implementation executed on a discriminating input, alongside the expected disagreement for the wrong variant. Record fallback separately. For GMV2, include a rounding-sensitive case distinguishing separate multiply and add from contraction.

The strongest opportunities are eliminating temporary storage for contiguous validation and exposing strict-FP operations to cross-function optimization without changing rounding or failure behavior.

## One fairer Rust challenge

Run a crossed experiment with **both languages under both call-boundary conditions**, forced separation and unrestricted integration. Match observable contracts, target features and optimization settings. Inspect both emitted products and measure paired integrated workloads, including caller storage and cleanup. Retain independently optimized Rust and shipping Rust as additional baselines.

This isolates boundary overhead from representation cost. The existing ring results cannot establish which caused the gap. Keep the stated per-workload uncertainty threshold and ownership requirements for adoption.
