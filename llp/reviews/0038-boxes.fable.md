# LLP 0038, Inline boxes — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first nested box port and preliminary measurements. LLP 0038 records the revised comparisons and tests.
**Input:** Laser-Boxes.x36hn8/panel/inline.txt, SHA-256 5ea08f8529120d32e8f7d9a3f35d00074cc3f07ec73f23dac7b6ba25bbf7c487

**Disposition.** Keep the experiment as a negative result and ship Rust. On my reading, the kernel matches the old `place`/`fragment` logic (borders before margins, extend and close conditions, exact ×1/64). The data indict the adapter more than K: K ties `aligned` on layout, but window 8 loses to `solo` at depth 1 (+7.5 [+3.5, +10.1]) and wins only when deep (−5 to −10).

**Adoption blockers**
1. The gate fails: all 12 layouts trail ship (+5.7 to +21.5, every rank 14 above zero). Prior already trails ship by roughly 3–13%, so most of this predates the section.
2. The data are preliminary: one link, concurrent builds, repeat bounds reaching +14. By the method's rule only single (arguably mixed) separates from prior, so "many" overstates.
3. The cut test was not run forced, and it cuts only the first window.
4. The old state machine is deleted with no differential test; `BoxPath::place` is covered only by dumps.
5. Distinct ancestors and `visual > 0` are unchecked; violations give stale `ADJACENT` or an `expect` panic.
6. Normal builds drop overlap checks at an exported C ABI.

**Rust controls**
- `matched.rs` is a transliteration, not optimized Rust. The real rival is missing: Rust in place, one lookup per ancestor, no gather or windows.
- `call` is not a clean boundary: `inline(never)` still lets the constant `true, true` propagate from the sole caller. Black-box the flags and cross a crate boundary.
- Section patterns are fixed and perfectly predictable, always visible and RTL, with lengths 1/2/4/8 only.
- Ship, prior and aligned section columns run identical code yet differ by up to 14 points, which is the noise floor.

**How K could win.** The section table implies about 3 ns fixed cost over inline Rust and about 1 ns per row for both. The kernel is at parity; entry and marshalling lose. Removing them keeps the guarantees:
- **Write-only outputs:** `out` parameters certified fully written avoid zeroing about 400 stack bytes per cell, without `unsafe`.
- **One column type:** a single same-length output type removes the length checks, overlap checks and `valid`.
- **Direct returns:** `no_trap` exports return the record directly and inline across the link.
- **In-place walk:** K walks a dense piece/parent slab with fuel as the credit. Reads are fresh, so distinctness stops being a soundness precondition, and gather, scatter and hash lookups vanish. Edges are per-piece constants, re-marshalled today for every cell.

**Scheduler and ownership.** Accounting is right: `count ≤ remaining + 1`, state commits per batch, and nothing is borrowed across polls. `find_ends` no longer interleaves between ancestors; assert it is settled in `EmitBox`.

**Language changes now**
- Generated flag-set types shared with Rust, distinct for facts and actions; 4/8/16 mean different things on each side and are hand-copied three times.
- One failure channel instead of trap plus `valid`.
- An exact fixed-point conversion replacing `0.015625`.

**Tests**
- **Differential:** against retained old Rust, with random forests of depth 1–40, comparing every `Piece` field bitwise at every window 1–8 and every cut of every cell, normal and forced.
- **Non-collapse:** `left = 2^53`, decoration raw −64, margin raw +64, `FIRST` gives `lefts[0] = 2^53` and end `2^53 − 1`.
- **Aliasing:** in `alias.c`, `&end` overlapping each column and the rows; high fact bits ignored.
- **Section:** random black-boxed flags, n = 1–8, and an explicit A/A arm.
- **Short path:** depth-1 fast-path and uninitialized-window arms, asserting no memset in generated code.
