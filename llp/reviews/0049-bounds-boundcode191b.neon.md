# LLP 0049.015.001, Reusing checked extents across calls — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/boundcode191b.txt, SHA-256 8d0956831a324c86295195f00d1431fb537b04ca604ba7dc555861c8824e306e

**Recommendation — approve pending final CLI/test validation.** This revision resolves the prior blocking concerns without weakening the trust boundary.

- **Soundness:** Preserved. Search remains untrusted, uses checked arithmetic (`checked_add`, `checked_mul`, `u64::try_from`), filters cancelled/out-of-pack rows, and relies on independent Lean replay. Two minor invariants remain unconfirmed in this packet: Lean's handling of duplicate premise indices in `mults`, and whether `LinIneq` forbids zero coefficients.
- **Cost:** Substantially improved. Direct bounds run first, `mults` is reused via `truncate(prefix)`, and `finish` rejects weak rows with a scalar `i128` RHS check before allocating for `verify`. Work stays bounded (`ATTEMPTS=64`, `PREMISES=256`).
- **Regression tests:** Much stronger. The `i128::MIN` test now supplies the matching bound to hit weight overflow; new unit tests cover failed-then-valid candidates and the `MAX_PACK` boundary; `returned_views.rs` asserts the full approval mask (`total_sites == approved_sites + 3`). **Gaps:** final CLI builds/tests are pending, and C runtime rejection for `shorter`/`changed` (plus forced-check builds) is not yet in the test diff.
- **Diagnostics:** `bound_context` resolves the missing-offset-bound issue by surfacing goal-aligned multi-term rows and tightest opposing unit bounds, and `lean_diag.rs` fixes `i128::MIN` negation/abs panics. Temporaries (`__t0`, `__t1.len`) still appear in messages.
- **Rust baseline:** No speed claim; Ibex3 `lib.a` is byte-identical and historical K timings remain 3.9–14% slower than Rust. This is purely a `certify bounds_eliminated` ergonomics fix. Keep Rust in production.
