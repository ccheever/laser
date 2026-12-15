# Axis sizing study

Measure the fractional-track fixtures through optimized LayoutJob calls on
the same input sequence. Alternate stock and K runs, check width vectors,
report elapsed nanoseconds and peak RSS per process. Treat these pairs as
a baseline only. Include job and adapter costs. No replacement claim.

## Fraction search

Eight harvested width sequences passed native, forced ASan/UBSan and Pilot
after a failed run exposed a missing u64 conversion. The local tracks
dependency in track_math.lsrk uses LuWide from the lead's unit snapshot
and reduces to the leading 32 bits plus a sticky bit before binary32
rounding. Candidate indices are axis-local. Overlapping intrinsic searches
must reset every visited flex flag. This slice covers definite inputs only.

## Finalization

The same eight inputs now check the synchronous finalizer as well as the
incremental search. LayoutUnit addition and narrowing come from the
vendored layout unit. The synchronous path skips intrinsic flex expansion
when there is no definite basis. Allocation failure returns an out-of-unit
sentinel and the caller discards the draft. The shared arithmetic still
needs overflow, gap and alignment comparisons.

## Resumable owner

The prefix array also indexes span groups, with key zero for the flexible
group. Item links keep collection order and allow the four-entry backward
search. The allocator releases all arenas on owner destruction. Local K
spread helpers keep the planned maximum in a per-track slot and pop the
dirty list in reverse order. Definite and intrinsic flexible searches
reuse candidate storage with a fresh count. The vendored layout API and
unit snapshot are supplied by the grid lead. No base helper was needed.

Initial three-arm runs matched 56 axes including per-step progress and
debug limit work. A separate native overlay passed grid and the default
block suite. An extra ignored block run found a failure on uncached seed
1. The stock run emitted the same two debug trees byte for byte.
