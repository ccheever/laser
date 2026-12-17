# LLP 0049.012.002, Caller equations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/callercheck123.txt, SHA-256 f135bd33e6026170fe14bc6a8858df6d299024c9393ddf7705903d2b5b9e5ec9

### Concrete Defects & Smallest Fixes

1. **Multi-field `Record` carried by a `while` loop breaks Lean typing (`caller.rs:58-64`, `caller/body.rs:285-296`)**
   - `shape()` emits unparenthesized `Word × Word` for multi-field records, and `loop_body()` joins carried local types with ` × `. Because `×` is right-associative in Lean 4, a loop carrying `(s: Pair, i: u32)` emits `(state : Word × Word × Nat)` (parsed as `Word × (Word × Nat)`) while destructuring `let (v0, v1) := state` (`v0 : Word × Word`), failing Lean replay.
   - **Reproducer:**
     `var s = mix(lo:0, hi:0, data:data.take(2)); var i: u32 = 0; while i < data.len: s = mix(lo:s.lo, hi:s.hi, data:data.tail(i).take(2)); i = i +% 2`
   - **Smallest fix:** Parenthesize multi-field records in `shape()`: `format!("({})", vec!["Word"; fields.len()].join(" × "))` when `fields.len() > 1`.

2. **Loop `invariant`s are bypassed when `cond` is false (`caller/body.rs:273-277, 313`)**
   - `requireTrue` for `invariants` is emitted *inside* `if {test} then do`, so an invariant violated on loop entry (with `cond == false`) or on the exiting iteration is never checked.
   - **Reproducer:** `var i: u32 = 10; while i < 5: invariant i <= 5; i = i + 1`. The generated model evaluates `cond` (`false`) and returns `some 10` instead of `none`.
   - **Smallest fix:** Emit invariant `requireTrue` checks in `def {name}` immediately after `let {carried} := state`, before `if {test}`.

3. **Per-root packet reachability is not enforced (`caller.rs:216`)**
   - `ex.sites == 0` is checked globally across all comma-separated `--emit-caller` roots rather than per root.
   - **Reproducer:** `--emit-caller lanes.paired,lanes.pure_fn` exports a vacuous `entry1_equivalent` for `pure_fn` even when `pure_fn` reaches no selected packet.
   - **Smallest fix:** Record `let before = ex.sites;` per root in `export()` and error if `ex.sites == before`.

### Semantics, Vacuity, Binding & Proof Boundaries

- **Vacuity:** `entry{i}_equivalent` (`congrArg body dispatch_eq`) succeeds even when a caller always returns `none` (e.g., short view or layout mismatch) or computes a wrong result; non-vacuity depends entirely on external proofs (`= some ...`).
- **Selection binding:** `Export::packet` checks `arity` and `stores = none`, and `marshal` checks scalar/view prefix lengths, but neither verifies that `packet{i}`'s input/output register order matches `f.params` or `Record` field order (trusted to packet generation).
- **Boundaries & regressions:** Typed-IR translation (`body.rs`), caller native lowering, ABI, runtime resources, and linked objects remain unproved (`caller_verified:false, linked_verified:false`). Multi-provider graphs (`graph.rs:121-125`) and `if ... return else return` (`body.rs:215`) fail closed on other valid K inputs.

### Challenging Rust Comparisons & How K Could Beat Rust

- **Challenge:** Comparing K's hand-written Arm64 NEON `unsafe asm` against shipping scalar Rust is asymmetric. Against optimized Rust using `core::arch::aarch64` NEON intrinsics, LLVM can unroll, schedule loads across iterations, and keep accumulators in SIMD registers without per-call inline-asm boundaries.
- **How K can beat Rust with the same guarantees:** Prove entire inner loops as single machine packets (using `Program`'s `loop` node) so `v0`/`v1` accumulators stay live in SIMD registers with zero per-step boundary or shuffling overhead, while the caller model proves outer batching and tails—combining hand-scheduled SIMD throughput with machine-checked functional equivalence that neither safe nor `unsafe` Rust provides.
