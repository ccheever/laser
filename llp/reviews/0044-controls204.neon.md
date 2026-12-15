# LLP 0044, Performance control with evidence — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/controls204.txt, SHA-256 aaf3a12253a52934721f94e8b88a0ea6d63132f487210d5f2fe01b618b82d73d

### Challenging the Rust Comparisons

The ring-buffer numbers conflate representation, algorithm, and codegen. Beating shipping Rust on edges (-23.0%) while losing to *equivalent contiguous Rust* across edges, mixed, and burst (+18.8% to +35.8%) shows the gap is not purely storage layout. Without inspecting optimized C/object output, attributing burst losses to storage ignores likely culprits: Clang missing LLVM `noalias`/vectorization that Rust gets by default, surviving `fixed.rs` bounds checks, or the 524 KB directory copy. Asymmetric accounting of caller-side clearing, segmentation, and retained bytes also skews comparisons against growable shipping code.

### Making K Faster While Preserving Guarantees

K can close the gap without weakening safety by feeding *already-verified* facts to Clang:
- **Proven aliasing and bounds:** Map checked lexical edit loans (never effect annotations) to `restrict` and proven range invariants to `__builtin_assume`, enabling Clang to elide redundant checks and auto-vectorize.
- **Zero-copy caller storage:** Generalize fixed edit-loan buffers beyond `u32` to `u8`/structs, avoiding copies and growth spikes while preserving defined refusal.
- **Verified alternatives:** Pair portable K with existing vector builtins (`GMV2`, grid scanning) while retaining portable fallback and shared tests.

### Ranked Executable Sub-RFC Experiments

**1. Fail-Closed, Target-Tagged Queries (`verify_cmd.rs`, `effects.rs`)**
Reject invalid graphs; emit target, revision, stage, and assumptions; separate no-allocation from no-release/cleanup.
- *Low-cost alt:* Wrapper running `check` before `query` and injecting git SHA/host triple.
- *Counterexample:* `Shape` + `missing()` (`LSR0102`) currently prints 4 bytes and exits 0.
- *Test:* Assert non-zero exit on `LSR0102`; support `--target=wasm32|native64`; verify cleanup distinction on `fixed_queue.lsrk`; measure warm/cold timing.
- *Withdrawal:* Warm median exceeds 2s or adds >2x `check` latency.

**2. Opt-In Codegen & Surviving-Work Inspector (C/Clang)**
Map one hot function from K source to emitted C and Clang remarks/disassembly, preserving `unknown` when evidence is absent.
- *Low-cost alt:* Manual `clang -Rpass` + `objdump` script on emitted C.
- *Counterexample:* Blaming storage for the 35.8% burst gap when surviving checks or copies dominate.
- *Test:* Inspect ring burst and `GMV2`; inject a deliberate copy to confirm visibility; verify `unknown` output when tools are missing.
- *Withdrawal:* Non-zero cost when disabled, or failure to distinguish source copies from surviving traffic.

**3. Typed Caller-Owned Fixed Buffers (`fixed.rs`)**
Extend lexical loan buffers from `u32` to `u8`/structs for grid name validation and bounded queues (full, empty, refill, refusal).
- *Low-cost alt:* Manually pack `u8` into `u32` slices in user K.
- *Counterexample:* Current `u8` substitution fails at line 1; silently converting growable ops into refusing ones.
- *Test:* Grid validation and queue refusal vs equivalent and free-choice Rust, charging clearing and retained bytes symmetrically.
- *Withdrawal:* Layout/alignment mismatch vs emitted C, or paired 95% CI upper bound >1.0 on primary workloads.

**4. Loan-Derived C Optimization Hints**
Emit `restrict` from proven lexical loans and range assumptions in verified loops (`GMV2`, ring burst).
- *Low-cost alt:* Hand-annotated C prototype on one exported routine.
- *Counterexample:* Deriving `restrict` from `K_NO_ALLOC` (unsound) or dropping a live bounds check.
- *Test:* Paired benchmark vs Rust plus an intentionally wrong variant caught by K's checks/tests.
- *Withdrawal:* Any unsound loan-to-`restrict` edge case, or no statistically significant burst-gap reduction.

### Wider Work That Should Wait

Defer custom allocators, relocation policies, new layout syntax, register constraints, exact instruction encodings, general native lowering or new backends, broad SIMD expansion, transitive native stack certification, and general equivalence proofs until inspection proves an unresolved gap.
