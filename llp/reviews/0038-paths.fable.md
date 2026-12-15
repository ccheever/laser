# LLP 0038, Line-local box paths — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed line-local walk and preliminary measurements. LLP 0038 records the subsequent fixes, controls and results.
**Input:** Laser-Paths.TmLhQ4/panel/paths.txt, SHA-256 f3bcda4fb7cee6d14587b30b053cd9aa7b5bcdf16e8c92a59ded8b4a292624c4

## Disposition

Retain as an experiment; do not adopt; Rust stays.

I found no semantic divergence. K's actions, border-before-margin order and adjacency updates match stock `place`/`fragment`. Charging (`remaining + 1`, window ≤ 8) preserves pauses, and no K loan survives suspension.

There is no language win yet. K beats `prior` by 1–6% in layout (hyphen +3.7%), but that is the dense-key layout. It trails the same layout in Rust by 0–4.7% and ship by 4.6–20.3%.

## Adoption blockers

1. **No best-Rust control.** `matched.rs` transliterates K: per-hop parent validation, four output columns, sentinels. The missing arm is shipping Rust with dense keys, fused publication, and a per-paragraph box→key vector replacing the `HashMap` that `observe` still hits per ancestor.
2. **Understated noise.** In section rows, ship/prior/aligned are the same inline model yet differ by about 5 points (nested +21.7/+26.5/+25.9). `repeat` reuses one binary, so it misses link variance. Samples last about 1.8 ms.
3. **"Discard after rejection" is only a comment.** A host that catches the panic and re-polls resumes on edited adjacency. Poison the job.
4. **Drift hazards.** Action constants are hand-mirrored, and absent keys have three encodings (1-based `NonZeroU32`, `u32::MAX`, `u64::MAX` opener). Among 14 positional arguments, `cell`/`visual`/`opener` and `visible`/`rtl` transpose silently.
5. **Hyphen regression.** Plausibly `nodes`/`adjacent` regrowing per line (my inference from the 192 extra allocations). Reuse tables across lines.

## Tests

- **Forests:** generate siblings, deeper boxes first seen later, continuation boxes, and depths 16/17/33, with dump and pause differentials against ship. Bench inputs appear to be single chains where parent key = child key + 1.
- **Poisoning:** inject a bad second link, `catch_unwind`, and assert that re-poll refuses.
- **Attachment:** compare its f64 sum with `InlineEdge::advance()` at i32 extremes.
- **`alias.c`:** abutting and zero-length slices must be accepted.
- **Timing:** take thresholds from the A/A/A spread, count instructions retired, use ≥50 ms samples and performance-core QoS.

## Beating Rust safely

- **Seal the table once.** After Attach, one K pass proves parents are in range with decreasing index. `walk_boxes` then takes the sealed view and drops per-hop validation and the redundant `key>=nodes.len`/`adjacent.len` checks. Safe Rust must keep a bounds check per hop; module privacy prevents mutation after sealing.
- **Shrink the ABI.** Six slices plus scalars exceed AArch64's eight integer registers. One query record plus one `edit` slice of `PathRow{left,right,key,action}` leaves three alias pairs, not 15.
- **Widen the window.** Nine (8+1 calls) loses 31% in section while seven wins, so per-call cost dominates. Try window 16.
- **Pack the row.** Put adjacency and line-local u32 cells in one 64-byte row: one cache line per hop.
- **Inline across languages**, if K can emit bitcode.
- **Keep signed zero.** If made branchless, add `-0.0` to `hi`, never `+0.0`.

## Proposals now

I disagree with deferring everything. These are cheap and independent of which columns survive:

- exported `const`s;
- `Option[Key]` with a niche;
- by-value input records;
- literal inference replacing `as_u64(0)`;
- unambiguous grouped parameter types beside `edit`.

Mutable record slices have now recurred in `place_cells` and here, which is enough evidence to propose them. Defer loop invariants and branded indices until sealing is measured.
