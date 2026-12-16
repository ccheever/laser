# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostlink415.txt, SHA-256 dc86b4ace2f6a621b450d105dc0a684993033c217e0d75ecc811f3e5eed0e9da

Ranked from the packet alone; nothing here ratifies.

1. **Records-only imports into the host root.** Least intrusive: `lower_host` stops rejecting `from` and blanks `extern` rows, then the root goes through `discover(…, Some(root))` with `records_only`, as `load_k_owner` does. `$host` joins the root's interfaces only. No syntax, no second unit.
2. **Manual join.** Control and fallback.
3. **Executable helper graph.** Defer. `HostUnit::new` already rejects non-`$host` imported functions; keep that as backstop behind the closure check, bundled functions included.

Record-typed host signatures are a separate problem: the paragraph fails with same-file types, so imports aren't its binding constraint.

**Target width.** `resolve` passes `target.width()`; the graph's `elaborate_module` call shows none. Thread it, or reject width-dependent imported fields. The key's `native{usize::BITS}` is the compiler's width, not the target's.

**Invalid cases.** Executable grandchild, sibling `extern`, private record, cycle, missing or unused child, unused operation, import shadowing an operation: all reject before output. A same-size leaf edit or provider move must change the key.

**Rust comparisons.** Shipping `next_line` retries in-process; the adapter crosses the boundary per reply. Neither matches a K-local cursor. Build a Rust twin with the provider behind a non-inlinable import, vary pending counts to split setup from per-poll cost, and report shipping separately.

**Faster K.** Inline `typeset_reply` into the poll loop so its state check folds and the 12-field copy disappears. Cache record-only sibling interfaces by content hash.

**Gate.** Keep if sibling and same-file placements emit identical instructions, origin stripped, on both targets, and single-file keys stay unchanged. Withdraw if a stale pair links, a diagnostic vanishes, or check and emit widths differ.
