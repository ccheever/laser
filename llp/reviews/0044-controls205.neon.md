# LLP 0044, Performance control with evidence — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/controls205.txt, SHA-256 139aa68e972d272a4539538adfe1c99298baa479d47ac870a7fda654b20b553b

**Independent Review of LLP 0044.000–0044.003 (Draft — no ratification)**

**Evidence boundary:** Every query, benchmark, and listing must unambiguously tag facts as *source/IR-checked* (types, lexical loans, effect bounds) versus *emitted/linked* (C ABI layout, surviving instructions, actual calls). Never infer emitted behavior from source annotations or soundness from disassembly.

**0044.000 — Trust layout and resource queries: Revise.**
- *Strongest counterexample:* An alignment-sensitive or non-sequential shape queried on `wasm32` vs `native64` where IR-computed offsets or padding diverge from Clang's emitted C ABI, presenting an unverified IR prediction as target layout truth.
- *Smallest concrete improvement:* Tag every layout and effect field with its evidence tier (`source-ir` vs `emitted-c`) and refuse to emit padding or offset numbers unless verified against emitted C for the selected target; land the invalid-graph rejection immediately.

**0044.001 — Use a caller-owned byte cursor: Revise.**
- *Strongest counterexample:* Pushing a 256-byte prefix through a `u8` cursor performs 256 per-byte bounds checks and count updates, losing decisively to a single-check bulk Rust slice copy while duplicating `u32` lowering in `fixed.rs` without generalizing element types.
- *Smallest concrete improvement:* Add one whole-slice `push_slice` (single capacity check, atomic refuse-or-copy preserving prefix) and benchmark against an explicit indexed K loop before expanding element-width specializations; keep source `no_alloc` separate from emitted instructions.

**0044.002 — Show the optimized compiler product: Proceed.**
- *Strongest counterexample:* A hot function whose real cost is a cross-module call or relocatable stub that ThinLTO/linking would inline or alter; pre-link `.o` disassembly then misattributes link-time behavior, while requiring Lean couples native inspection to verification tooling.
- *Smallest concrete improvement:* Stamp every listing with `emitted-object (pre-link)` provenance, flag unresolved external calls explicitly, and decouple disassembly from Lean unless Lean is proven necessary for object identity.

**0044.003 — Check a local optimization independently: Revise.**
- *Strongest counterexample:* Comparing a single-module K routine or a finitely tested register-only scalar alternative against a split-call Rust baseline (or vice versa) confounds call-boundary inlining with language cost and risks claiming equivalence without proof.
- *Smallest concrete improvement:* Gate any scalar assembly alternative behind first measuring ordinary portable K with borrowed scans and matched module/inlining boundaries, reporting source-verified, finite-tested, and emitted-object evidence separately.

**Challenging the Rust comparisons & making K faster safely**
The packet's Rust comparisons are confounded by unmatched compilation boundaries (split C calls vs Rust crate-level inlining/LTO), unmatched contracts (per-byte cursor vs bulk copy; strict FP vs default FP), and attributing burst gaps to storage without inspecting emitted code.

K can match or beat Rust *while preserving guarantees* by exploiting its own verified properties: emitting sound non-aliasing facts from K's strict single-loan edit rules (never from effect annotations), hoisting bounds checks via bulk slice operations, and eliminating copies through borrowed in-place scans.

**One change to challenge Rust fairly:** Lock both K (Clang) and Rust to identical optimization visibility (same cross-module inlining/LTO boundary, FP mode, and bulk-vs-element API contract), then diff emitted objects side by side via 0044.002 so any remaining gap measures true guarantee cost rather than compiler-pipeline asymmetry.
