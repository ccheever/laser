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
