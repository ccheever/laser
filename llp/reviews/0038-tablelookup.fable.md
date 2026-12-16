# LLP 0038, Reusing font directories — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent follow-up review of the same directory and read experiments. The reply precedes the subsequent alternative implementations.
**Input:** Laser-TableLookup.Up00eO/panel/tablelookup.txt, SHA-256 c74ab80346c82ea2ab072ed03798a2886d56c598209949d643d8118a0f922ca6

**Verdicts (experiment only)**
- **(a) Compact cache: revise.** Withdraw the offset-carrying encoding until the alias-mask alternative below is measured.
- **(b) `load` spelling: keep** as an experiment, as library big-endian reads. Plausible, not yet established.

**Decisive objections**
1. **The hint became a pointer.** Forged flags could only mis-search tables the directory names. Forged locations send `cached` to arbitrary offsets, bypassing directory filtering, so it can fabricate coverage. Only a private Rust struct pairs hint with bytes; the export accepts any u32.
2. **Offsets may be unnecessary.** alias.txt: deduplication alone gives −40%; locations add 14.5%, measured only with the old reader. A per-position "repeats an earlier offset" mask keeps every read directory-derived, needs no two-table or 8188 limit, and is exactly what `drop_repeat` proves. That row is missing in both languages.
3. **Proof.** The Lean model assumes one `visit` for both paths. `cached` drops directory reads and the `b==SHORT` check, so that equality is the unproven obligation. The bit lemmas rest on native `bv_decide` axioms. If fuel exhaustion surfaces as an error, hinted and unhinted answers can diverge at the budget.

**Rust comparison**
- K got three readers chosen after disassembly; Rust got one, with unseen read helpers, rereading `end` after `lower`. A tie after one-sided tuning is not parity.
- K pays fuel and an un-inlined ABI call; Rust neither.
- `loadonly` ascii_scan is +51% against `k`, yet `cmap_covers` never touches the reader. Between-build layout variance dwarfs the duplicate threshold, so cross-build verdicts are under-controlled.
- −96% against ship is algorithmic. Every integrated row against matched is open: roughly 0.15 ms in 40 ms cannot be resolved.

**Faster without weaker guarantees**
- Check each table's extent once per call, then read rows from a sub-slice.
- Split `lower` by format for a constant stride.
- Hoist per-segment fields out of the mask loop; `mapped` rereads them per code point, Rust once.
- Charge fuel by bound up front.

**Ergonomics:** four in-band sentinels are hand-threaded where Rust uses `?`.

**Test:** alias-mask rows under `load`; forged locations at unsupported and non-directory bytes; fuel-boundary equality; differential fuzzing of all three hint forms on malformed directories; layout-perturbed rebuilds; more fonts, since four tables supply all 4118 hits.
