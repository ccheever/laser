# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/flowcode236.txt, SHA-256 3a33428e5043f342d9c37ebfe848a813ff2309c02ae22e1a5df9f535f8075467

**Blockers for experimental integration**

1. **Fragile theorem binding (`proofs.py`)**: `prepare()` splices `selection.lean` via raw string partitioning (`def params :`, `end Laser.Entry`) and substring checks on `words` and `Param`. Any formatting or elaboration shift can break or misbind evidence. Bind against structured Lean declarations, not text surgery.
2. **Defined-use check is outside Lean (`graph.py` vs `Flow.lean`)**: `Flow.lean` models `State.word : Nat → Word` as total, so `application` does not prove join-point initialization; that soundness invariant rests entirely on Python’s `Graph.validate()`. Either model partial word maps in Lean or explicitly classify `validate()` as trusted.
3. **Hardcoded signature and leaves (`emit.py`, `client.rs`, `driver.py`)**: The harness hardcodes `(left, right, seed, mode)` and `["brighten", "sweep"]`. A second caller cannot demonstrate genuine transfer if it is forced into the exact same ABI and leaf set.

**Advice**

- **IR temp coupling**: `balance.flow` hardcodes ANF temporaries (`t5`–`t8`) from `project.rs`, coupling the "independent" plan to internal local numbering. Support alpha-equivalence or symbolic bindings.
- **Missed distinction**: Composing independently proved leaves demonstrates caller-level reuse, not increased single-procedure capacity; keep aggregate size strictly separate from leaf capacity.

**Rust comparison & how K could beat Rust**

- **Challenge**: `INLINE` executes inside `emit.py`’s `match pc` interpreter loop, measuring LLVM’s state-machine folding rather than idiomatic shipping Rust. Conversely, `K` pays `extern "C"` call overhead plus a per-call status `assert_eq!`, and `sweep`’s loop-carried dependency masks vectorization differences.
- **How K can beat Rust with the same guarantees**:
  1. **Eliminate the C-ABI/interpreter boundary** by emitting verified caller machine code or inlining verified leaf bodies.
  2. **Exploit proved region disjointness and commuting read-ahead** to emit SIMD/unrolled schedules without runtime bounds or alias checks.
  3. **Verify cross-call loop fusion** (e.g., `brighten` then `sweep` on `right`) to halve DRAM traffic at large `n`.
