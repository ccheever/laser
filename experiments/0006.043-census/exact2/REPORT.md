# exact2 D2 CPU census

[observed] Product: `c789d844475fdefb1223ad495f445928167cf934`; private local clone only.
[observed] Six workloads completed: Caltrain lifecycle; 300/3,000/10,000-row scaling;
flow settlement/cache; Markdown corpus (2,556,440 B); dense inline (1,049,237 B);
and eleven Canvas gallery cells replayed into Vello scenes (20,480 B / 733 records).
[observed] Exact inputs, commands, executable hashes and omissions: `WORKLOADS.md`,
`input-identity.json`, `profiles/*.run.log`; machine load: `profiles/*.load.txt`.

[observed] Method: release opt-level=3, thin LTO, debug=2, strip=false; eight build jobs.
[observed] Samply 0.13.1 captured each synchronous workload for about 25 seconds at 1 kHz.
[observed] Analysis weights stacks by positive `threadCPUDelta`, using exact-PC DWARF
inlines (`summarize.py`: atos + rustfilt), rather than wall duration or function-start lines.
[observed] `profiles/*.txt` separate first-party, dependency/system, allocator and driver
functions by self/inclusive time; compressed raw captures and resolved frames are retained.
[observed] Vendored libraries, including patched Vello, count as dependencies here.

[observed] Thirty source-audited loops were frozen in `frozen-loops.json`, evidence commit
`29d035dd`, before classification; no derivation or optimization was attempted.
[observed] Rank is maximum exclusive source-attributed CPU share across workloads;
19 loops exceed 1% exclusive time and eleven more exceed 1% inclusive time.
[observed] `HOT-LOOPS.md` records lines, shares, elements/trips, carried state and writes;
`loop-shares.tsv` contains all measured shares, including small ones.

[observed] Coverage below is recomputed by `python3 coverage.py` into `coverage.json`.
[observed] First-party time means a physical leaf with a first-party source frame;
inlined std helpers are charged to their product caller, out-of-line dependencies are excluded.
[observed] Listed self time has one innermost source-loop owner per sample, so it is additive.
[observed] Bulk columns below apply the inferred labels in `classifications.json`;
they measure the time of those labels, not achieved speedup or certificate admissibility.

| Claim | Workload | Listed / first-party CPU | Bulk-looking / first-party CPU | Listed / total CPU |
|---|---|---:|---:|---:|
| [observed] | markdown-corpus | 65.18% | 35.83% | 37.94% |
| [observed] | markdown-dense | 67.43% | 12.31% | 41.82% |
| [observed] | caltrain | 26.09% | 23.88% | 11.39% |
| [observed] | scaling | 65.33% | 64.23% | 48.61% |
| [observed] | flow | 44.94% | 28.26% | 34.35% |
| [observed] | canvas | 17.02% | 0.00% | 2.68% |
| [observed] | pooled capture CPU | **53.52%** | **32.92%** | **29.53%** |

[observed] Pooled bulk-looking self time is 18.16% of all captured CPU; excluding the two
transition-composition candidates leaves 27.74% of first-party / 15.31% of all CPU (`coverage.json`).
[observed] Listed loops' inclusive union is 73.27% of all captured CPU; nested inclusive
percentages cannot be added. This does not mean 73.27% is first-party executable code.
[inferred] Pooling these equal-duration captures is a census summary, not a real session mix.

[observed] Surprises: child-id materialization is 47.79% self / 50.55% inclusive in scaling;
CSS name lookup is 10.41% / 14.19% in Caltrain (`HOT-LOOPS.md` L01/L05).
[observed] Canvas replay is 0.47% self / 88.16% inclusive; dependency/system innermost
self is 60.24%, allocator self is 28.47% (`profiles/canvas.txt`), so a first-party-only loop count misses most encoding cost.
[observed] Shape and advance searches are hot despite typically one-element calls in this
flow fixture (`kernel/src/flow.rs:287`, `kernel/src/text.rs:684`; L19/L24).
[inferred] A bulk-shaped label alone says little about profitable granularity.

[observed] Limits: one capture per workload; loaded shared machine (initial load 22.00,
last 2.95); Markdown captures overlap the build, scaling/flow overlap ~0.6 s at their boundary
(`*.load.txt`, build-log timestamps and raw-profile meta.startTime/processShutdownTime).
[observed] Known first-party source-line-zero leaf frames account for 5.267 CPU seconds; they were not
assigned speculatively to loops (`coverage.json`). Function/self and inclusive attribution differ.
[observed] Unresolved application-binary PCs are separated in `profiles/*.txt` (Caltrain: 3.48%
of total CPU); first-party coverage uses known source frames, not a guess about those PCs.
[observed] Drivers retain clocks, assertions, allocation accounting and output; Canvas's
clock alone is 6.62% innermost self (`profiles/canvas.txt`), so it is not a throughput headline.
[observed] No native font shaping, browser DOM, device scroll, live I/O or GPU execution
was measured; Canvas reaches CPU scene encoding, not WGPU submission (`WORKLOADS.md`).
[inferred] Eighteen selected loops do not meet the proposed shape as written; twelve have
some bulk-looking substructure, two needing transition composition (`classifications.json`).
[inferred] Cancellation/error contracts, variable emissions and work efficiency still need
checking before any certificate attempt; these results do not decide language integration.

[observed] Laser `npm run check` passed before the freeze commit (4.92 s); final check is
recorded in `profiles/final-check.log`. No tracked product source was changed.
