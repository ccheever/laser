# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/joindraft65.txt, SHA-256 fe0065e4af6810fa32c4b4ddc13822499eab6863f351724fb881177f5edee7a4

**Not ready: the listing and the stated spec disagree.**

**Must-fix**
1. **Spec ≠ listing.** The 27 words compute `m = p | incoming.row(a>>2)` whenever `b != NONE`. The K shown reads `incoming.tail(b)`, carries `p` only if `a==i+4`, and fails where the listing skips or rounds (a wrong fixed point, not a rejection). Equivalence needs `b==i+4`, `start==end`, `b==NONE ⇒ a==i+4`, aligned `a`, and entry `p == incoming[i+4]`. Entries 2–3 are never read, so correctness rests on a caller validator. Write the region's portable K and say who proves refinement.
2. **Column identity.** `x6/x7` are independent arguments while wrapper and ABI stay assumptions. "Old self/updated suffix" is unprovable unless both derive from `x2`'s loan inside the checked boundary. Exclusivity against `incoming` becomes load-bearing and needs one memory model.
3. **Prefix grammar.** `add …, lsl #5`, `lsr` and 32-bit `cmp` aren't "bitwise". Fix the address form and widths, and prove `NONE>>2` is never in range.

**Usefulness and experiment**
- Conditional rows are 5–6%; 398/289 other rows still split. Report run-length histograms before and after.
- Straight rows (~84%) now pay a descriptor load and a data-dependent branch, so add a straight-only regression control.
- Predeclare a kill threshold; 042 lost to Rust calling identical words.
- Optimized Rust (`rchunks_exact`, same layout, disassembly inspected) keeps the same two residual checks, so expect in-loop parity.
- Shipping Rust conflates algorithm with language; report it end-to-end only.
- Add mutants: `b.hs→b.hi`, `#5→#3`, dropped `lsr`, store hoisted above the load.

**Beating Rust, same guarantees**
The graph is an immutable loan, so a proved (not trusted) one-time classification witness can discharge the per-trip `lsr/cmp/b.hs`. Safe Rust cannot hoist a data-dependent index check. Measure against the forced-check build.

**Small generalisation**
Gate carry on `a==i+4 || b==i+4` (`i+4 = (x2−x6)>>3`, no new argument) and the read on `a≠i+4`. That adds jumps and exits, and makes the region equal the existing no-handler row. Item 1 then shrinks to `start==end ∧ b∈{NONE,i+4}`. Histogram the remainder first.
