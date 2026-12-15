# LLP 0036 and 0036.006, revised scheduled port — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.006.
**Input:** Laser-Steps.5iDB7M/panel/resumed.txt, SHA-256 a20c10754c640c793c47f8bb7fde13d0688cf51df1438308913a02c5c0288911

**Verdict:** Keeping the port experimental and withdrawing 0036.006's thresholds are right; the port is not adoptable as written.

**Blockers**

1. **No revised Rust comparison.** The revised `resume` was never timed against shipping, tuned or matched Rust. The only numbers are 15- and 21-pair exploratory runs, and every job interval spans zero. The scan is about 4% of preparation (37 of 965 µs, mixed), so the job cannot resolve a plausible win. Gate on the section.
2. **The port regresses its own sync path.** Adding `resume` deselected both helpers; restoring the hints makes mixed sync 21.9% faster [4.7, 40.9]. The 0036.002–.004 sync results no longer describe this module.
3. **The GB9c bug is broader than "leading".** `linker` is set after any base, so `a`, U+094D, U+0915 also joins. The fix adds a History bit, changing the ABI record and equality. Fix Exact3 first.
4. **`GraphemeState::advance` is now an FFI call per scalar**, losing `#[inline]` and the printable-ASCII shortcut. Untimed.

**Ownership and ergonomics**

- Budget charging sits inside `assert!(work.due())` and `assert!(… !work.due_chunk(…))`. Hoist it.
- `resize(end, 0)` zero-fills what K overwrites; `Slice[u64]` reallocates on 32-bit targets.

**Simpler moves**

- **One K loop.** Restore shipping's `boundaries = finish(boundary_steps(..))`, delete K `boundaries` and its duplicated CRLF block, and keep `advance(char)` in Rust. Both helpers drop to two loop sites, which the existing rule selects. That removes 0036.006's problem at the source; re-measure ASCII sync.
- **Transfer invariants instead of rechecking them.** Trim windows to a char boundary in the host, and let bindings hand `&str` and `char` to K as checked views, validated once at the script bridge. No guarantee is lost, because Rust already proves it. The "second caller" exists: four entries. K trails `&str` Rust by 30–53% but validating Rust by 9–25%; the remainder is store checks and branches.
- **0036.006:** any future rule should be monotone, so adding a caller never changes existing callers' code. Budget by callee size and per-caller expansion, not incoming-site counts. `advance` alone adds 21% text.
