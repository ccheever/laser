# LLP 0036.003 initialized output — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.003.
**Input:** Laser-ASCII.WDtqRV/panel/prefix.txt, SHA-256 9712a20cbb6d3b6151bc8d37c742077038599525d30dab4d6a56266467665e6f

**Verdict:** run 0036.003 as a diagnostic only; it is not adoptable as written. Three blockers come first.

## Blockers

1. **The kernel is outside the fragment.**
   - `boundaries` forwards `offsets` to `ascii_offsets`, which the checker rejects.
   - The group loop stores at `offsets[n+j]` then does `n+=8`, not store-at-cursor plus one.
   - Both paths end with `offsets[n]=…; return n+1`: an unincremented store and a non-cursor return.
   - A conforming rewrite forces per-element store-and-increment, which fights the "larger groups and range fills" the RFC wants. Measure that rewrite over ordinary slices first.

2. **The parity gate looks unreachable on ASCII offsets.**
   - K's total is about 4.87 µs (`exact_count_zero`); at +91.6%, shipping is about 2.5 µs.
   - `warm_native` alone is 3.1 µs, so free publication still loses by 20% or more.
   - Zeroing (1.38 µs) is roughly 60% of the gap; the scan is the rest.
   - These are cross-run estimates. Predeclare a trial-specific gate, as 0036.002 did.

3. **A trusted syntactic pass now underwrites `Vec::set_len`.**
   - The wrapper can check count ≤ limit, but never initialization.
   - This is weaker than Rust, where `push` and `MaybeUninit` are type-checked, and Lean does not cover it.

## Restrictions

- **Checker:** match `IrStmt` exhaustively with no wildcard arm. Explicitly reject `WithLock` initializers, `Tailcall`, `Give`, `Fail` and `is_try` calls.
- **Diagnostics:** report the first violating span, not just "declined".
- **Canary:** prefill spare capacity with `u64::MAX`, which is never a valid offset, and assert none is published. MSan is unavailable on darwin-arm64, so add a Linux run.
- **Symbol prefix:** hash the emitted IR, checker version and flag set, including `--inline-records`.
- **Wrapper:** clamp `limit` to u32 and test the zero-capacity dangling pointer.

## Simpler alternatives to test first

- **Reserve by dispatch:** use `len+1` when `is_ascii` (63 ns), else the scalar count. Your `ascii_or_count` arm already saves about 280 ns.
- **Reused scratch in `tailored`:** it consumes offsets internally, so a reused initialized buffer removes zeroing on the CSS rows with no new trust.
- **Fix the scan:** replace the bytewise OR pre-pass. `offsets.len > text.len` plus `n ≤ k` is a two-variable octagon fact, and discharging those store checks should be worth more than publication.

## Rust comparison

Add controls for `extend` with exact reserve and for unsafe `spare_capacity_mut`, not only `push`. Tying unsafe Rust shows "safe wrapper, same code", which is real but modest.

K beats Rust only where a checked relational invariant removes the per-element capacity checks that safe `push` keeps. To retain guarantees, the initialization fact must become a Lean-checked postcondition, not a trusted pattern.

## Ergonomics

No new syntax is right for now. A flag-selected invisible dialect will not scale, though; a write-only `out` parameter mode is the eventual surface. Defer it until a second producer exists.
