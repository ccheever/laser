# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/everyday234.txt, SHA-256 c4b9d34619318c5b1edbe50196fd6650e8d25f1721a81773f2981ca56f7fac5e

* **015.000:** Blocker: LLVM may fold isolated partial products into recursive libcalls or leak symbols under LTO/`--export-all`. Check: inspect LTO/`--export-all` Wasm. Withdraw on recursion or ABI leakage.
* **015.001:** Blocker: Broad prose conflicts with narrowed slice search; nested loops risk verifier blowup. Check: determinism and >5% nested-loop cost. Withdraw if slot pressure drops proofs.
* **015.002:** Blocker: Source mutation between `as_u64` and add is underspecified in CheckIr. Check: Lean proof of source immutability at add. Withdraw if new axioms appear.
* **015.003:** Blocker: Distinct-destination excludes `x = x % d` and inline `2 + i % 2`. Check: self-assignment handling and corpus hit rate. Withdraw if inline remainders dominate.
* **015.004:** Blocker: Rust empty `&[i64]` passes a non-null dangling pointer; K's len-0 contract is unverified. Check: empty-slice boundary handling. Withdraw if the descriptor rejects dangling pointers.
* **015.005:** Blocker: Observed Dash dependencies (`gp_T`, `DashFrame`) still force joins under single-level nesting. Check: remove one full Dash file first. Withdraw before import changes if joins persist.
* **014:** Blocker: Whole-root loans block sibling access (`q.count` with `q.buf`) and `q.buf.len`; 4096B records risk hidden C copies. Check: emitted C copies and grid-loop friction. Withdraw if copies or conflicts defeat inline storage.

**Rust & K speedups:** Forcing K's evaluation order onto Rust (014) skews baselines. K can beat safe Rust while preserving guarantees by compiling Lean-proved bounds (015.001–003) into unchecked ops, inlining Wasm high-mul (015.000) to skip libcalls, and exploiting fixed extents plus non-escaping views (014, 015.004) for constant-trip vectorization.
