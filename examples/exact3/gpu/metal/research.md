# Metal port research

The first slice is the private tick conversion in timestamps.rs. The six
original calls, eleven boundaries and 256 seeded cases agreed in optimized
native, forced sanitizer and Pilot runs. The reference calls the original
function and compares its platform round with libm 0.2.16. No differences
occurred. Importing GmCalibration and base_round directly avoided a join.
There is no borrowed pointer in this calculation and no heap allocation.
The first overflow mutation changed >= to >. It survived because at exactly
2^64 the high-half saturating conversion also yields the absence sentinel.
Moving the cutoff to 2^63 failed 15 replay tests. No speed claim follows.

The first workload is repeated conversion of the committed tick corpus,
same order, same output fold and refusal handling, optimized on both sides.
Measure alternating paired elapsed nanoseconds and per-process peak RSS
after one warmup pair. Timing includes the generated ABI on the K path.
The device and manifest snapshots in vendor are unmodified. Neither is
needed for the arithmetic. No stand-in for an Exact3 dependency is used.
