# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/ownerarg410.txt, SHA-256 2e4c8758ca00938700898f8c8701cb4463ab649bffaf5eb50d00be41163d30a4

**No ratification. Run 003 as a gate; evidence favours keeping the split.**

**Evidence.** One refusal (343 lines), removed by about six edited lines. The other ports' constructors are ergonomics only.

**Blockers**
- 001 and 002 lower to the same scalar calls as the split, so no speedup is possible. 003's timing is only a regression guard.
- 002 concedes hosts still pass positional scalars, nearly meeting 003's "only helps Rust" withdrawal by construction. Define that test first.
- Old-binding identity depends on the hash's `graph` framing and the `owner-out-v1` tag. Require byte-identical prefixes across all 16 owners.
- State whether the 5% Wasm limit counts the manifest.

**Rust comparison.** Shipping `PagedColumn` can inline; K pays an opaque call plus three session checks. Report inlined and `#[inline(never)]` Rust with identical cell layout. The 2,064-operation trace with forced re-reads fits cache and branch predictors; add a production-shaped workload.

**Safe K speedups, independent of this change**
- Carry the checked index: insert and remove each resolve the slot twice.
- One capacity check per page instead of 64 refusable pushes.
- Prove `base+64<=cells.len` as an owner invariant, discharging residual bounds checks.
- `#[inline]` on packed `&mut` wrappers; small returns for `CoreColumnRead`.

**Smaller:** K stays split, plus a measured Rust adapter. **Withdraw** unless a second build refusal appears or the adapter costs more than the compiler machinery.
