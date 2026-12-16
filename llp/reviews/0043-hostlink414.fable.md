# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostlink414.txt, SHA-256 91835ef958b47a5995843e4faf58b83702cc780694280d397b07d03439054025

The draft tangles two questions: importing declarations (graph) and passing records to a host (ABI). Answer the first; the second is separate.

**Gaps**
- The 4,096-call runs test scalar transport only; no borrowed row, no evaluator.
- 23 of 1,723 comes from a name heuristic, and the 72,242 lines are unattributed. Neither measures demand.
- `paragraph.lsrk` declares no `extern fn`, so it never reaches the rejected path.

**Confounds**
- The sibling control fails in `lower_host` before elaboration; Code/RowValue fail in signature typing. Each adaptation also moved the record and reshaped the signature together.
- Driver versus in-K polling changes protocol; one-file versus sibling changes only the graph. Report them separately.

**Rust**
"Equivalent" is undefined. Idiomatic Rust calls the host directly, while K returns a 12-field record per step and rechecks `action`. Compare Rust in both shapes at matched target and optimization, noting Rust carries no `no_gc` or fuel obligations.

**Faster K, same guarantees**
- Record-only imports should cost nothing: require normalized IR hash equality with the one-file build.
- A synchronous K driver turns `action` rechecks into control flow and keeps the cursor local.
- Blanket `may_gc: true` bars `no_gc` callers; per-operation facets need a stated trust basis.

**Withdraw if** hashes differ, a same-size leaf edit links stale, any origin, visibility or unused-import diagnostic disappears, or `effects` misses a cross-module path. Track compile time separately.
