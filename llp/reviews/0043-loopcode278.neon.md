# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode278.txt, SHA-256 f06de15046f84342a21d5b25a7551f9a3f336a8b318c2a7e9899a3fa51d2da3f

**Patch review**
The duplicate-declaration guard and `__k` reservation in `compact::lines` hold in this packet, but three compiler issues remain:
1. **Anonymous op labels leak target names** (`operations.rs:240-252`): invoking an op passes the target's `sig.params` to `check_call_signature`. For anonymous `fn(u32)->u32`, `f(v: x)` succeeds for `inc(v: u32)` and fails for `dec(n: u32)`, violating "anonymous positional inputs ignore target names."
2. **`Slice` vs `MutSlice` mismatch risk** (`compact/expressions.rs:105-115` vs `176-180`): `signature` lowers `edit Slice[T]` to `MutSlice[T]`, while `operation_type` emits `__kEdit[k,Slice[T]]`. Unless `resolve_type` upgrades `Slice` under `InOut`, target matching in `operations.rs:302-315` will fail.
3. **Error recovery**: `local_call` still instantiates templates after `check_call_signature` reports arity or mode errors.

**Rust comparisons & K speedups**
Comparing K's per-pair private functions against inlineable vs non-inlined Rust mixes call-boundary overhead with specialization; LLVM also eliminates bounds checks across inlined Rust predicates. K can close this gap while preserving guarantees by: (a) inlining verified op callees post-proof while retaining fuel and stop order, and (b) using Lean-proved loop/precondition facts to hoist or elide redundant slice bounds checks.
