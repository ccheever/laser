# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/importcopy53.txt, SHA-256 fc989f08f1f3829006c7da3dd5916b80dde3c59d6e507c9ae7c2c3f0d40f77aa

**Not ready to implement.** The private-copy direction is sound, but the packet leaves six blockers open (shown code only; nothing run).

**CEmitter blockers**
1. **Single module.** `CEmitter` binds one `module`; record IDs, `inline_records: BTreeSet<FnId>` and name-keyed `asm_bodies` are module-local. The copy needs a provider-side emitter, but `emit_c_unit` has no closure-only mode.
2. **Linkage.** `emit_fn_sig` gives `export_abi && inline_records` external `always_inline` linkage. The copy needs an `export_abi=false` clone, as the asm `reference` path does. Confirm entry checks aren't keyed on that flag.
3. **Prototype.** Step 2b emits `extern {prefix}{name}` for every import. A static definition after it is a C error, so this needs a new `ImportAbi` variant.
4. **Type identity.** The caller passes `&l_d` to the copy's `out_ret`. Matching layout is insufficient; both sides must spell one C type. Specify shared type names with private symbol names.
5. **Selection.** `apply_named` rejects any module with `imported_fns`, and `incoming` is module-local. The limits need factoring out, and the cycle check needs the whole graph.
6. **Diff.** The deferred branch discards `certify_ok` and `lsri_hash`, passes `report: None`, and omits the sibling path's `check_tier1_contracts`. The copy must use the provider's mask.

**Prefix scope**
- Copies are static, so only capture within the caller's translation unit matters.
- Prefix-plus-name concatenation is ambiguous, so compare full identifiers, including `{pfx}rom_<module>_<name>` and runtime names.
- Reject any user `--symbol-prefix` that can spell the private namespace.

**Spec gap**
- The Proposal still counts local and imported calls together; the revision counts imported only. State which governs.

**Rust comparisons** (table header missing; I read ratios as K/Rust)
- **Matched table, 0.964:** the interval reaches 1.05, from nine processes and one layout. That is parity, not a win.
- **Shipping, 0.357:** Rust pays 276 allocations and full operand decoding, so the work is unequal.
- **Rows ready, 2.0:** this is the production-relevant row, and the fresh scan is already withdrawn. The inlining has no adopter yet.
- Confirm matched Rust inlines its decoder across crates.

**Beating Rust with the same guarantees**
- Rejecting contracts blocks K's one structural edge. A Lean-proved `ensures` of `1 <= width <= len-pc` would let the caller drop the status-5 branch and the `code[pc-1]` bounds check. Rust needs `unsafe` for that.
- Confirm in disassembly that the unused operand stores vanish after inlining.
- Add a head-only export (status, width, op), and try a bitset for `seen` against the same Rust change.
