# Snapback 4 — D2 profiled census

[observed] Product pin: `ecba83f39e2f8539ffa08d73949e8e953760f3e7`;
local private clone, no tracked product edits ([product-diff](profiles/product-diff.txt)).
[observed] Scope is LLP 0006.043 §5 D2 selection/freezing and LLP 0010 §6 phase-0
hot-path selection only; no derivation, proof, speedup or phase-0 baseline suite
was attempted ([HOT-LOOPS](HOT-LOOPS.md), [WORKLOADS](WORKLOADS.md)).
[observed] `llp-orient` read Laser's root, empty foundation, current set and those
covering RFC sections; all artifact writes stay inside this experiment directory.
[inferred] No design/source reconciliation or skill hand-off is required: none
of the product or Laser implementation was changed.

[observed] Six workloads: public-row import, membership-grant import, device diet
(100k-row restore plus 4k-row apply), 10k-row expiry scale, isolated 4k-row wire
apply, and isolated exact 7,200-row local recount ([WORKLOADS](WORKLOADS.md)).
[observed] Product-owned fixtures supplied all data; two throwaway phase drivers
reuse them. Exact inputs/hashes, commands, sizes, flags and omissions are recorded
in [WORKLOADS](WORKLOADS.md) and [inputs.json](profiles/inputs.json).
[observed] Release + debug symbols built offline in 71 s with eight jobs;
all reported benchmark assertions passed ([build](profiles/build.log), per-ID
[run logs](profiles/raw)). No original checkout was built in or executed.

[observed] Samply sampled native CPU at 1 kHz; analysis weights positive thread
CPU deltas, expands per-address DWARF inline frames, names Mach-O import stubs,
and separates product, dependency/std, allocator, fixture and system code
([method and scripts](profiles/README.md)). All reported runs have uptime logs.
[observed] Phase-driver boundaries exclude seeding/request setup; original tests
include setup and disposal. Large expanded stacks stay out of git; raw profiles
and exact symbolication are each below 1 MB and retained ([profiles/raw](profiles/raw)).
[observed] The frozen 30-loop selection is in `7c6ee126`, before any attempt;
it ranks maximum inclusive share across workloads, with a 4.13% retained cutoff
because more than 30 attributed candidates passed 1% ([HOT-LOOPS](HOT-LOOPS.md)).

[observed] Coverage below is a union of selected source spans/descendants, never
an addition of overlapping loop percentages ([loop-metrics.json](profiles/loop-metrics.json)).
[observed] FP means identified first-party self CPU, including source-unlocated
product symbols; dependency and allocator CPU are outside its denominator.

| Workload | FP / all CPU | Selected / FP | Selected / all CPU | Candidate / FP | Candidate / all CPU |
| --- | ---: | ---: | ---: | ---: | ---: |
| apply | 6.83% | 91.00% | 80.28% | 3.12% | 1.45% |
| born-grants | 6.52% | 97.83% | 84.03% | 0.77% | 0.20% |
| born-rows | 10.26% | 99.39% | 86.51% | 1.09% | 0.47% |
| diet | 6.57% | 96.45% | 78.75% | 7.64% | 3.75% |
| expiry-memory | 9.29% | 91.05% | 85.85% | 6.81% | 4.90% |
| query | 7.00% | 100.00% | 99.95% | 12.67% | 8.83% |

[inferred] Candidate means only loop 19's Boolean AND over independent column
membership predicates: a small-monoid logical shape. Its tree lookups remain
irregular. The other 29 measured loops are not bulk-shaped as written under
§3.3's restricted interface ([source/state/classifications](HOT-LOOPS.md)).
[observed] Pooling actual sampled CPU gives 53.568235 s total, 4.080357 s FP,
96.091% selected/FP, 5.842% candidate/FP, and 3.839% candidate/all CPU
([loop-metrics.json](profiles/loop-metrics.json)).
[inferred] That pool uses our repeat counts, not deployment frequencies. The
candidate's inclusive share includes lookups and is an upper bound on affected
work, not predicted savings; its directly attributed self share is at most
0.087% of a workload ([loop-metrics.json](profiles/loop-metrics.json)).

[observed] Surprises: one-statement interpreter dispatch encloses 99.95% of the
isolated read; restore's row-index rebuild encloses 53.00% of diet; allocator
self CPU is 32.55% of diet and 35.53% of apply ([profiles](profiles/README.md)).
[inferred] Large inclusive shares often describe containers around irregular
storage/decoding/allocation work, not large arithmetic kernels. Ranking nested
loops consumes the 30 slots quickly; coverage alone is not bulk opportunity.
[observed] Limits: ordinary release lacks production LTO/PGO; native MemoryStore
is not a browser timing; expiry's 10k read intentionally caps; no Postgres,
network/IndexedDB/Expo or million-row adoption run occurred ([WORKLOADS](WORKLOADS.md)).
[inferred] Optimized DWARF gaps, about 1 ms interval/edge attribution, shared-host
load and no repeat-derived confidence intervals limit precision. This is a
workload census, not product-wide traffic weighting or a speed claim.
