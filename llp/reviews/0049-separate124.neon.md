# LLP 0049.012.003, Separate providers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/separate124.txt, SHA-256 5f41226b67802a15f4b292e3bcea2e5c43e070d0ec437b1fd893c522e3395e6b

**1. Blocking Gaps**
- **Multi-provider Lean assembly:** `packets.replace` rejects >1 provider. Concatenating `ProvedAssembly.script` fails from duplicate `MODEL`/`CLAIM`/namespaces and mismatched conditional lemma slices (`counts`/`peaks`/`lanes`/`bytes`). Emit one shared prelude with the union of needed lemmas, then each provider's structured closed declarations in its own namespace (`Laser.Machine.P{m}`) without parsing emitted Lean.
- **Packet ID collisions:** `Export.used` (`BTreeSet<usize>`) and `block{i}`/`packet{i}` collide across providers. Key by `(provider_idx, packet_idx)` and qualify emitted names.
- **Record imports:** `IrModule::imported_target` rejects non-scalar returns and compares module-local `Ty::Record(id)` directly. Bind imported `Copy` `u64`-products by provider, field names/order/types/offsets, size, and alignment; ensure `body::emit` lowers record returns/projections identically.
- **Fast-code preservation:** Cross-module calls returning 32-byte `Four` risk spills and breaking the `<34`-instruction loop unless cross-module inlining or register-pinned internal ABI is enforced.

**2. Smallest General Automation for Theorem Reuse**
Decouple equivalence from correctness:
1. Rewrite both roots to portable semantics via `entry_equivalent` (`transfer`).
2. Discharge leaf-block equality (`applyBlock portable b1 = applyBlock portable b2`) by `rfl`/`decide` on decoded `Program`s.
3. Unfold non-recursive wrappers and apply one generic `iterate_congr` lemma (`(∀ s, step1 s = step2 s) → iterate step1 fuel s = iterate step2 fuel s`).
This proves `entry_ext (applyBlock machine) = entry_orig (applyBlock machine)` without repeating induction or byte-carry proofs, cleanly distinguishing *equivalence* (holds even on `none`) from *valid-input specification* (`exact_counts`).

**3. Model Trust**
- **Proved (Lean kernel):** Leaf `machine = portable` in `Laser.Machine`; substitution in `caller.lean`; spec on valid inputs.
- **Trusted TCB:** `caller_verified: false` and `linked_verified: false` (native caller codegen, ABI, linker, non-block regalloc); ARM64 model fidelity; IR-to-Lean lowering; `fuel` vs native termination.

**4. Challenging Rust & Beating It**
- **Challenge fairly:** Compare against shipping Rust with `target-cpu=native` and explicit NEON `std::arch::aarch64` (`vcntq_u8`/`vaddlvq_u8`) chunking, not scalar auto-vectorization. Inspect complete returning instruction sequences (prologues, spills, bounds checks, odd tails) and end-to-end Ibex3 cache-tier latency—not loop counts or object size.
- **How K beats Rust with equal/stronger guarantees:** Safe Rust depends on fragile LLVM auto-vectorization; fast Rust uses unverified `unsafe` intrinsics. K combines explicit ARM64 register-pinned blocks (`v0`/`v1`) with machine-checked equivalence to portable code. Verified cross-module inlining of `Copy` products plus proof-backed check elision from `requires`/`blocks` can preserve exact hot loops across refactors without LLVM regressions.
