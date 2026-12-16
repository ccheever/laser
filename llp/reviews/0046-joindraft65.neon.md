# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/joindraft65.txt, SHA-256 fe0065e4af6810fa32c4b4ddc13822499eab6863f351724fb881177f5edee7a4

### Must-Fix Problems
1. **Alias & bridge soundness:** `incoming` is both mutated via cursor `x2` and read via base `x6`. Refusing to model this as a K loan pushes aliasing into the unproved ABI bridge. The bridge must mechanically enforce `x2 = x6 + (start + count)*32`, `x7 = incoming.len >> 2 < 2^32`, and disjointness of `x6` from other mutable columns (`x3`).
2. **Specification mismatch:** `_reference_join` checks `b != -1`, not `b == i+4` or `start == end`, and silently skips out-of-bounds `a` while rounding down unaligned offsets. On unconditional jumps (`b == NONE, a != i+4`), it corrupts state unless a caller-side run-splitter excludes them. Totality masks caller bugs rather than matching K's solver.
3. **Brittle exact control:** Hardcoding two branches, a 4-`u32` descriptor, `cmn #-1`, and `lsr #2` couples compiler and verifier to one Ibex3 layout; minor schedule or register changes will fail closed.

### Critique
- **Proof:** Single-trip equivalence must model one mutable array for `incoming` (observing updated suffix and old prefix). Leaving the `(x2, x6, x7)` tie, 32-bit zero-extension assumptions, and caller run-splitting in the TCB weakens end-to-end assurance.
- **Usefulness:** Conditional rows are only 5.3–5.8% of rows; unconditional jumps and handler edges still fracture runs. Caller run-discovery and handler loops may outweigh kernel gains.
- **Experimental design & Rust comparisons:** "Checked Rust with the same grouping" handicaps Rust with K's layout, while "shipping Rust" may win via different algorithms (worklists, basic-block summaries, `unsafe`). Separate *same-algorithm* from *best-idiomatic* Rust, and isolate run-splitting overhead.

### How K Can Beat Rust (Same Guarantees)
Safe Rust cannot hoist data-dependent bounds checks on `incoming[a]` without `unsafe`. K can validate graph indices *once* (`a % 4 == 0`, `a < len`) into a proof-carrying graph and soundly drop `lsr` and `cmp/b.hs` inside the hot loop—matching `unsafe`-Rust speed with safe-Rust guarantees.

### Constructive Generalization
Replace the hardcoded `graph` idiom with a parameterized guarded indexed-combine prefix: `(stride, guard != sentinel, index >> shift, pure_combine_op)`—small, total, and reusable across reverse dataflow sweeps.
