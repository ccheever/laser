# Apple tool sources

The scope is the 18 files assigned to the sources group. The lane branch
is lane/apple-tool-g-sources. The Rust workspace and other groups are
unchanged. Retain the shipping Rust implementation.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 15 test and helper files | 3,988 |
| 1 | 0 | 0 |
| 2 | 3 complete source files | 539 |
| 3 or 4 | 0 | 0 |
| Total | 18 | 4,527 |

K selects scene declarations, interprets plan fields, assembles image
callbacks and paths, checks and rewrites image declarations, orders
asset refresh, enumerates vector archive recipes and builds Swift jobs.
The Rust shim lends static catalogue entries and plan columns, performs
file and SDK requests and returns their results. The fixture constructors,
coverage notes and oracle refusals distinguish cases that reach K from
cases that fail before a plan exists.

## Checks

- Lean approved 280 of 387 production sites. 107 runtime checks remain.
- 298 Rust vectors plus 18 K controls passed on native O3, ASan with
  UBSan, Pilot and Wasm. The Rust-free replay reproduced all 316.
- 1,000,000 generated header inputs matched on both C and Swift output
  modes. The invalid UTF-8 group uses Rust's str boundary as the oracle.
- 258 of 259 seeded mutations were refused. The one remaining comparison
  is equivalent, documented in mutation-survivors.tsv. An additional
  change to the scene selector was detected by 32 cases.
- 14 of 14 adapter entries agreed with stock. All 14 independent builds
  substituting stock results after a K call were detected.
- The 259-file provider graph built with 8,437 of 13,406 sites approved.
  The full graph hit LSR0102 in two numeric providers. Removing sources
  reproduced the same conflict. See NOTES.md and joined.json.
- All four repository checks passed individually. The seven budget
  categories, 22 caps tests, issue formatting, 337 LLP documents and
  2,371 references passed. The wrapper exceeded its 60-second limit on three attempts.
- The four paired experiments each have 21 samples. K's median paired
  changes were +96.8% for scenes, +8.9% for recipes, −78.8% for events
  with existing columns and +6,656% for events with plan projection.
  The mixed process peaked at 27,279,360 bytes. The measurements include
  the ABI, use optimized Rust bodies with dev-built dependencies and do
  not establish integrated parity. See benchmark.json and research.md.

## Integration

The original control and both linked runs agreed on all three suites.
The final run included the complete pointer and storage changes. The
stock control was reused unchanged for that comparison. The unmodified
loader_links helper produced the same 10,832 bytes on both paths. K
supplied the empty event callback section. SwiftHooks owns assembly,
so the helper has no standalone test credit.

| Test target | Passed | Failed | Ignored | Filtered |
| --- | ---: | ---: | ---: | ---: |
| exact-apple-tool lib | 423 | 1 | 43 | 1 |
| images, image_load, image_resident, vectors | 18 | 1 | 19 | 4 |
| exact-macos | 128 | 0 | 77 | 0 |
| Total per run | 569 | 2 | 139 | 5 |

The stock Swift ratchet reports `Swift has 23066 lines, ceiling 23000; reduce its source`.
The argument fixture reports `fixture hook "  view\n    svg": expected one anchor, got 0`.
The image byte-control constructor returns syntax-duplicate-attr at line 31.
These failures and the group boundary prevent whole-crate credit. One
library case targets PID 1 and two loopback cases appear twice. The
lane fences excluded those five executions. Ignored acceptance cases
depend on UIKit, devices, application builds or live services. Many active
image cases exercise other owners' layout, selection, C consumer and
session logic. No test file receives credit for partial projection.

Read BLOCKERS.md for the Pilot reproducer and evidence.json in the
sources group for the commands, pins and results. Independent review
was excluded by the lane brief. No reviewer or substitute was used.
