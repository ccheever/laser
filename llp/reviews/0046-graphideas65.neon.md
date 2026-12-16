# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/graphideas65.txt, SHA-256 6c59a0f6eb46b4958b9c0bd7bf6dd55fe57dfbe547562301a9b29153bb292041

**Challenging Rust & Specialization**
In .042, hand-authored Rust and unsplit K beat the specialized K probe because K paid per-call ABI shuffles, repeated bounds checks, and split-loop overhead while Rust kept state in registers via unverified `unsafe` or LLVM heuristics. K can beat both shipping and compact Rust with stronger guarantees by hoisting validated slice/nonoverlap proofs to an enclosing pass boundary and entering a zero-frame, custom-ABI machine region with exact register pinning, fallthrough layout, and zero hidden spills—preserving proved memory safety, fuel equivalence, and portable-K semantics.

Bespoke compiler shapes (like `.043`’s `reverse indexed incoming`) cannot scale. Replace them with **Typed Machine-K (TMK)**: one declarative Arm64 semantics table powering independent labeled basic-block graphs.

**Design: Control Flow, Registers, Memory, Scalable Proof**
Each TMK routine is a finite CFG whose edges pass typed physical-register environments (tracking partial/lane aliases like `d0`/`v0.16b` and flags) and linear/borrowed memory capabilities (base, extent, nonoverlap). Authors attach block invariants, termination measures (or per-step fuel checks on visible partial writes), and ABI/frame contracts beside the portable K spec. Proofs scale via **per-block decomposition**: symbolic execution over the shared ISA discharges local edge-to-edge verification conditions against portable K cut-points—avoiding monolithic day-one subsystem proofs.

**Migration & Assessment**
Migrate `sweep` (join, live carry, diff) first, then a structurally unrelated routine (e.g., an early-exit UTF-8/bytecode scanner) with *zero compiler changes*. Grow toward `solve` by composing verified leaves under custom internal ABIs.
- *Compositionality:* Bit-level register preservation and explicit stack/fuel budgets compose across routines.
- *Usability:* Agents author typed CFGs and invariants beside portable K specs with localized per-edge errors.
- *Verifiability:* One trusted ISA/decoder plus linear per-block VCs scales incrementally on the existing Rust/Clang/optional-Lean stack.

**Concrete Architecture & Rejection Tests**
Build four crate-free Rust modules: (1) declarative Arm64 ISA table (encodings, effects, upper-bound footprints); (2) CFG/capability/alias checker enforcing no-spill and layout contracts; (3) per-block VC generator (local Rust checker + optional Lean export); (4) system-assembler emitter verified by an independent post-link decoder.

Gate adoption on single-mutation rejection tests: (a) live upper-64-bit vector lane killed across a call; (b) undeclared flag or pre-indexed base write; (c) missing zero-trip guard or off-by-one bound; (d) swapped store clobbering `after` before diff; (e) broken back-edge or omitted per-step fuel check on partial writes.
