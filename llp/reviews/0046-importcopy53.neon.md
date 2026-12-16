# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/importcopy53.txt, SHA-256 fc989f08f1f3829006c7da3dd5916b80dde3c59d6e507c9ae7c2c3f0d40f77aa

**Blockers & CEmitter Integration**
1. **Linkage bug in `emit_fn_sig`**: `decode_inst` has `export_abi == true`. Because `f.export_abi && self.inline_records.contains(&f.id)` precedes `self.private_host`, the private copy emits non-static `__attribute__((always_inline))`, leaking external linkage and risking symbol collisions.
2. **Prefix scope**: `emit_graph` binds `ImportAbi::Native(prefix)` by `imp.module`, not `(module, fn)`. Importing a second function from `decode.lsrk` breaks under a module-level private prefix. Step 2b must also suppress `extern` prototypes for the copied function.
3. **Sub-emitter & prelude propagation**: `emit_c_unit` cannot run verbatim for the copy (it emits headers, aggregates, all ROMs/functions). A targeted emitter must emit only the reachable closure and private ROMs, propagate `uses_numeric`/`uses_sqrt`/`uses_portable_scalar`/`uses_remainder` to the caller's `prelude_end`, and emit the compiler `always_inline` guard.
4. **Type/ROM gaps**: Explicitly forbid `FixedArray` locals in the copied closure (missed by caller's `collect_fixed_arrays`) and specify `pub const` ROM handling. Ensure `c_ty` spells `Instruction` identically across disjoint prefixes.
5. **Cache/ABI**: `build_k_with_deferred_objects` leaves deferred modules' `lsri_hash` unprotected from LRU eviction; specify whether `--emit-abi` publishes caller C containing the private copy.

**Rust Comparisons & Beating Rust**
"Shipping Rust from bytes" flatters K (276/210 heap allocations); "Rust with rows ready" unfairly skips decoding. Against matched-table Rust, inlined K only ties (~0.96x) because trap-bearing bounds checks on operand reads in `decode_inst` pin dead `Instruction` field decoding (`a..f`, `target`), blocking LLVM DCE.

To beat matched Rust with identical safety guarantees:
- **Proof-enabled DCE**: Use Lean to elide proven-safe slice reads in `decode_inst` (from `n <= code.len - start` and `TABLE` invariants) so LLVM deletes unused operand decoding after inlining—impossible in safe Rust without `unsafe`.
- **Postcondition propagation**: Export `r.status == 0 ==> 1 <= r.width <= code.len - pc` to elide `cache_use`'s redundant width and `code[pc-1]` checks.
