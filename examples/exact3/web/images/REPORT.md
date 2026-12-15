# Images handoff

The five assigned paths total 2,934 Rust lines. K owns image header
decoding, layout policy, media generation, dynamic source traversal,
path and digest logic, file request transitions and cache decisions.
Only the images group under examples/exact3/web was changed in Laser.
The branch is lane/web-g-images.

| Rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 4 | 0 | 0 | No independent review |
| 3 | 0 | 0 | Both integration suites failed |
| 2 | 3 | 2,174 | img_dims and media complete (874), assets partial (1,300) |
| 1 | 1 | 564 | root-assets replayed with native publication assertions |
| 0 | 1 | 196 | image_hint_tests untouched, three of four cases reached K |

## Verification

Three stock Rust harvest tests and 29 K tests passed. Optimized native,
ASan/UBSan and Pilot agreed on 1,375 vectors. Native matched another
million inputs including 23 Rust Unicode panics represented by sentinels.
Wasm matched 1,085 headers. All 36 targeted mutations were refused.
Of 320 sampled faults, 311 were refused and nine equivalent changes
are explained in mutation-survivors.tsv. Native and Wasm each had 1,215
Lean approvals and 675 residual checks across the graph. The native K
plan helper had 232 approvals and 93 residual checks.

All 11 focused tests and all five root cases passed. Nine unit cases
and all five root cases called K. The unmodified web suite passed 1,034
tests, failed 50 and ignored 250 across the library, 86 integration
targets and rustdoc. All failures matched the lead's stock Rust control
by name and panic location. The exact-session-verify dependent passed
114 tests, failed six and ignored 16. Its passing web witness called K
six times. Rustdoc first hit E0463 and succeeded separately with zero
doctests. All six failures reproduced by name and panic location in a
separate unmodified Rust workspace. The evidence command records both
suites and exits nonzero. The repository check passed all 22 caps tests,
issue format and 1,889 references across 299 LLP documents.

Five alternating optimized pairs measured 112.6 ms median Rust and
425.6 ms K for 2,170,000 headers per arm. Median peak child RSS was
10,752 KiB on both sides. K was slower in every pair.

## Blockers and next steps

The parent must provide K plan and resource facts and persistent
publication maps to replace the remaining assets adapter work. The
invalid hint stops in the sibling contract compiler. Windows identity
has synthetic coverage only. The web failures include missing pinned
esbuild, disabled network sockets, stale bytes, limits, fixture anchors,
route records and retired syntax. The dependent failures cover Notes,
a static inventory and retired syntax. These require action outside
the five owned paths before a new integration attempt.

The initial exact-session-web attempt passed six library tests and failed
62 with socket restrictions among the causes. Its subsequent CLI build
was interrupted. A separate Cargo build script fixed an earlier adapter
link collision. The two Lean cutpoint refusals were resolved by extracting
helpers in K. See the lane's BLOCKERS.md and the group's NOTES.md,
research.md, evidence.json and oracle/failures for details and output.
