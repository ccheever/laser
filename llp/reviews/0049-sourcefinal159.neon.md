# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sourcefinal159.txt, SHA-256 cda0848c576d69e1679bd09eaf23ec302a3798bc8d1d3409a42fdf9a3af4dfa9

**Verdict: Approve (no blocking defects).**

### Correctness & ABI
- **Export & semantics**: `portable.rs` fails closed on unsupported types, `unchecked` ops, `guard_len != 0`, and `decreases`. `Budget(2048)` and depth `64` bound generated terms. `portable.lean` matches Pilot on `u32` narrowing (`word`), checked/wrapping arithmetic, masked shifts, short-circuiting, and loop-entry invariant checks (skipping invariants on false guard).
- **Schema/ABI**: `initial`/`output` align with `laser-pilot`’s `x0..x7` slot layout and `slots : output params < 8` is kernel-checked during `query entry`. `declared_frame` cleanly separates GPR, SIMD, and NZCV for `Frame.preserved`.
- **Minor edge case**: `load` computes `base + 4*j` in unbounded `Nat`, whereas Arm64 address arithmetic wraps mod $2^{64}$. `restrict` + `extent` prevents divergence on valid inputs, so this is non-blocking, but worth noting if `load` is ever reused without `extent`.

### Trust Boundary & Counterexamples
- No user identifiers or strings cross into Lean—only local indices, `u32` literals, and enum tags.
- `Agrees` is appropriately scoped: conditional on non-vacuous termination of both models over generated data, with no claim of automatic proof, code selection, or frontend/hardware verification.
- Counterexamples (`Disagree.lean`, mutation tests) cleanly separate rejected translation, stuck traps (bounds/invariants), fuel exhaustion, and value mismatches.

### Rust Comparison & Speed
- **Challenge**: Comparing `Laser.Portable` against Rust’s `PilotState` is finite differential testing against an unverified oracle—it catches regressions, not semantic drift across all inputs or against the C/codegen backend.
- **Speed (same guarantees)**: Fold the 75 `scalar` `example`s into one `List.all` `decide +kernel` theorem to avoid per-declaration elaboration overhead, and share precompiled `.olean`s (`ArmBlock`, `Frame`, `Hit`) across test cases instead of recompiling per test.
