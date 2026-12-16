# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode434.txt, SHA-256 1a50563fb2af52a185b2271fd34056e4305b44a2365660b84956fc8961ee2c90

**Findings**
1. **High — Portable `usize` width leak (`resources.rs`)**: `payload()` accepts `ScalarTy::Usize(_)` and calls `elem.size_align().0` even on `Target::Portable`, emitting an assumed width instead of rejecting non-fixed-width scalars without an explicit target.
2. **Medium — JSON schema break (`resources.rs`)**: `query layout --local --json` omits `"kind"` (present for records/sums), breaking existing clients that dispatch on `"kind"`.
3. **Medium — Inconsistent `--local` parsing (`resources.rs`, `verify_cmd.rs`)**: `verify_cmd.rs` checks `--local=`, yet `resources.rs` rejects `--local=<name>` and leading `--local` on `layout`, unlike `--target=`/`--json`.
4. **Medium — Narrow K `LSR1002` rewrite (`laws.rs`)**: `explain_k_returns` only matches `Ty::Slice` for returns and params, leaving other view returns with Beam `project` hints and other view params with the byte-literal hint.
5. **Low — `popcnt` execution untested (`portable_scalar.c.in`, `vx.rs`)**: Only Wasm `--lean` approval is tested; runtime results across native, `LASER_SCALAR_FALLBACK`, Wasm, and Pilot are unverified.

**Requested Tests**
- `query layout --local`: `FixedArray[usize, N]` on portable/`wasm32`/`native64`, text output, `--local=<name>`, leading `--local`.
- `LSR1002`: joined K+Beam provenance, K explicit `project`, mutable-slice returns/params.
- `popcnt32`/`popcnt64`: runtime `0`/`1<<k`/`MAX` on native, `LASER_SCALAR_FALLBACK`, Wasm, Pilot; imported-name shadowing.
