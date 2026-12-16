# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostlink416.txt, SHA-256 0abd885bd43777dfe7bacbd4ace2b1893bdc62625590eeaec79f022816fc710c

Not ratified.

**.000 Header**
- `lower_host` returns no AST, but graph discovery consumes a `NativeModule`; specify a `native_owner` analogue. Its `body` flag needs three states: imports, externs, definitions.
- Counterexamples: `has_host` is line-based, so an `extern fn` line inside a multi-line construct misroutes; imports with zero externs.
- Criterion: `lower(fmt(x)) == lower(x)`, with equal operation lists.

**.001 Resolution**
- `resolve` passes `target.width()`; the graph's `elaborate_module(name, src, ifaces, k)` takes none. Siblings need the selected width too. Counterexample: an imported record with a target-sized field, built for wasm32.
- Putting `$host` in `imported_ifaces` yields LSR0202 "remove from $host.lsrk" at a default span. Keep the separate check.
- Criterion: one counted root elaboration; standalone and owner diagnostics byte-identical.

**.002 Pairing**
- `ir_hash` sorts shared records only when `exposed` is non-empty; if HostUnit's `&[]` is that list, import order changes the prefix. Decide and test.
- Add: nested leaf relocation, blank line above a trap, sibling comment edit.
- Criterion: the prefix is fixed-length, so require byte-identical code after masking it.

**.003 Paragraph**
- The crossing is confounded: the dispatch arm needs record-typed `@export_abi` entries, which host units reject, so arms differ by build path too. State each cell's path.
- Rust: "opaque" needs `extern "C"`, no LTO, and overflow checks matching K's `read+1`. Shipping Rust mutates in place; the adapter copies a 12-field record per reply. Report copies separately from crossings.
- `budget` is never decremented, so pending-forever is unbounded.
- Measure 0, 1, 16 and 4,096 pending replies; compare per-poll slopes, not totals.

**Faster K**
- Inline `typeset_reply` into the driver: the `action != POLL` check becomes provably redundant and the record scalar-replaces.
- Skip `may_gc` root spills when no managed reference is live across the poll.
- Elaborate records-only siblings as interfaces, cached by content.

**Highest impact**
1. Width through siblings.
2. Numeric cost thresholds; none exist.
3. Demand: 8 of 1,723 files qualify and none uses `extern fn`; state how many files this unblocks, or defer.
