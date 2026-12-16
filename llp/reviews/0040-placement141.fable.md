# LLP 0040, Flex line packing and placement — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the port research, examples and measurements. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/placement141.txt, SHA-256 cb18a3d1ac5c0cd8eb3daf92d7934f10061d793c1550c18e772289807699bebd

**Verdict: revise, and keep it as an experiment.** Shipping Rust stays.

**Correctness**

1. `map_err(|_| Saturated)` and `.ok()?` fold `ContractViolation` into overflow. A host history bug becomes a layout refusal or a silent shortcut `None`; map it separately and assert.
2. The shortcut's baseline delta subtracted `it.margin[0]`; the patch passes `margin[c_before]`. These are equal only if `c_before == 0` whenever `a == 0`, which is unasserted.
3. `Packing::before` now panics through `.expect` on `index >= count`, where stock returned a value. `Packing::justify` stays non-test, so audit its remaining callers.
4. `check.in` draws `n ≤ 119`, so the 100,000 cases never enter the `count > 2^32` loop. That branch has three oracle counts, and the control transliterates the same algorithm. `b(8)` also ties `column` to the `cap` range.
5. `axis_pack` maps tags ≥ 9 to start and `prefix` returns 0 on invalid input, both silently.

**Ownership tests**

The probe covers frame placement only. Two new exits are untested:
- `pack()` failing through `finish_return!` with children held.
- Both shortcut `.ok()?` returns after children were laid out.

Add injectors with the same fragment-count balance, and explain 74 release versus 75 debug tests.

**Comparisons**

- **Matched:** `compact.rs` is `#[inline(always)]`, while K is an opaque static library that also declares `fuel`. Matched sits 3–5% above stock, so the record interface is nearly free. K adds a flat 9–11 ns per child, which looks like call and marshalling cost. The missing arm is `compact.rs` behind `extern "C"`, `inline(never)`, no LTO.
- **Stock, isolated:** the loop uses constant inputs and at most 16 items per line, tighter than the frame's interleaved lookup and publication.
- **Stock, whole-job:** these runs cannot decide anything. The isolated delta predicts about 1% of job time against 8–52% bands, and stock itself moved 29–57% between runs. Use instruction counts; unresolved is not parity.

**Ergonomics and language changes**

- Total functions (`flex_stretch`, `flex_edges`, `axis_pack` with `no_trap`) still bind as `Result`. Change: no `requires` plus `no_trap` yields an infallible binding.
- Tags 2, 3 and 8 are unnamed and mirrored in three Rust mappings. Change: exported closed enums.
- `+%` doubles as "cannot overflow". Change: a must-prove operator that fails the build instead of wrapping; it also targets the 21 residual checks.
- `as_i32(2147483648)` stands in for `i32::MIN`. Add saturating narrowing to 0040.000.

**How K could win**

- **Line cursor:** an opaque by-value cursor establishes invariants, `free`, tag and quotient/remainder once per line, then takes only `FlowItem`. It is plain data, so it survives pauses without a loan or credit protocol.
- **Incremental apportionment:** carry the remainder with no per-item division, Lean-proved equal to the closed form. Stock pays an i128 division per item.
- **Range preconditions:** bound the cursors so interior checks discharge and placement becomes total.
- **Build shape:** a static fuel bound, inlinable emitted IR, and no trivial exports.
