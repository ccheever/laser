# LLP 0049.010.000, Check a guarantee through a K call — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/code189.txt, SHA-256 1ac7df7f265dad4010189c38cb6a123e50726e7a51ae640f69527dc09481c4a8

### Blockers & Correctness Defects

1. **Private linkage depends on `static_internal: true` (Blocker):** In `emit_fn_sig`, when `!self.opts.static_internal && self.module.pointer_width.is_none()`, non-exported functions emit external linkage (`""`). Any emission path omitting `static_internal: true` will cause duplicate `ZkContract*` link symbols when multiple modules intern the same provider.
   *Remedy:* Emit `"static "` unconditionally when `!f.export_abi && !f.is_pub`.
2. **Per-module vs. per-caller budget:** `Plan::remaining` (4096) and the 64-function cap are shared across `m.functions`, allowing one caller to starve later callers in the same module, contradicting the per-caller bound requirement.
   *Remedy:* Enforce a per-caller cap (or explicitly document module-wide budgeting).
3. **Unchecked `on_err_drops` at roots:** `Plan::close` rejects non-empty `on_err_drops`, but `Plan::roots` calls `localize` without checking it.
   *Remedy:* Check `on_err_drops.is_empty()` inside `Plan::imported`.
4. **CLI-only wiring:** `resolve_contract_calls()` is invoked in `build_cmd`/`verify_cmd`, bypassing direct `SunfishCache` callers.
   *Remedy:* Gate or invoke it at the cache/program entry point, or assert it ran.

### Test Gaps

- **Opt-in triggers:** Only `bounds_eliminated` is tested; `no_trap` and `ensures`-only callers are untested.
- **Bounds & cycles:** The 64-function cap is tested, but not the 4096-node budget rollback or direct/mutual recursion (`visiting`).
- **Source attribution:** No test asserts that supplemental diagnostics report the clone name and consumer use coordinate.

### Challenge to Rust Comparison

- Reporting 0.90–0.93x on a matched table benchmark without a before/after `--split-width` delta, object-size growth, or Lean replay latency proves nothing about this change's cost or value.
- `address.lsrk` includes a dead `if idx>510: return 0` branch (`wire: u8` already bounds `<<1` to `<=510`), distorting both proof and codegen comparisons against idiomatic Rust.
