# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sweepdraft63.txt, SHA-256 931cd7f6483ec263dd3c0a0ad501c79e62c58c32d61a4e97592ebee2e1393cfc

**Read-only; nothing run.** By hand, the reference matches `sweep` lane for lane, BIC order included, if the columns are disjoint.

**Foundational**
- **Repacking moves; it doesn't vanish.** `State` is eight u64s and the region wants four vectors, so Clang's bridge rebuilds them (.039's FMOV/ZIP) at every run boundary.
- **Run length decides the result.** Exception-edge rows break runs. Publish the row-weighted run histogram, a break-even length and a kill threshold first.

**Where verification breaks**
- Checking quoted text trusts the parser to agree with the assembler. Check decoded words from the linked symbol.
- The reference loads a whole row before storing; K interleaves per word. Equivalence needs exclusivity, which `@export_abi` callers only promise.
- AAPCS64 leaves a u32 argument's upper bits unspecified; `cbz x4` reads 64. Type the count u64.
- Agreement tests pass vacuously if the guard always falls back. Require a witness that the native path ran.
- Equality with one hand reference contradicts "vary the schedule". Tie identity to the checked words.

**Simpler shape**

Pass state as one exclusive 64-byte block the region loads and stores itself: four pair operations per run, no aggregate convention to model. Let the compiler own the loop skeleton, proved once in Lean; the author owns the row body, so each schedule replays only the row check.

**Rust**

Give Rust the same columns, validation and boundary, plus an intrinsics loop and the reference via FFI; expect a tie on the body. Charge shipping Rust its graph construction and K its `valid` and zero scans. K can win, guarantees intact, by:

1. Validating successor and edge indices once and carrying that as a loan. Safe Rust rechecks every data-dependent index on irregular rows.
2. Building the columns in K so validity holds by construction.
3. Summarizing each run as gen/kill once per graph, iterating over entry points, then materializing interior rows once without the `after` load. First decide whether `solve`'s pass count is contract.
