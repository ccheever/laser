# Publication after Update 6

Keep shipping Rust. No row advanced. The six assigned files remain at
rung 2. [Coverage](coverage.csv) counts 1323 partial production lines
and 1576 lines in four replayed test files, including the generated
module listed as src in the inventory.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 6 | 2899 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## What moved

* publisher.rs (703 lines, b5aa8c78d6) now uses CePublishQueue.
  K retains pending revisions, node and entry payloads, child and
  UTF-8 spans, and sorted event maps. It compares node geometry and
  merges pending changes. Rust still compares roots and typed sides
  and applies the resulting revisions to the shown snapshot.
* publish.rs (620 lines, de9d31723c) now combines receipt effects,
  hold transfer and acknowledgement charges. K computes projection
  charges, sorts and deduplicates covered keys, merges them, selects
  row sources and uses the lead's K default matcher. The Rust view
  retains the shared set and arbitrary application callback. Typed
  projection installation, native producer and session effects remain
  outside K. [Notes](NOTES.md) request the shared loans.

## Checks

The pre-edit run in d3452b032b used compiler 335a4d45. It passed 163
checks, refused 46 seeded faults and approved 216 sites per target
with 92 residual checks. The same fixture error below was present.
The post-edit build used 3214567e. [Evidence](evidence.json) records
the full compiler and Exact3 pins and the commands.

* Native64 and wasm32 Lean verification approved 448 sites each with
  349 residual checks. Both release builds passed. The lead's 185-input
  graph passed laser check with zero diagnostics.
* 221 checks passed on optimized native, sanitized native, Pilot and
  Wasm. The final unit replay on the same production digest refused
  all 55 direct mutations, including the extra header probe.
  The publisher sweep refused 40/40 during the compiler rollout. The
  controller sweep refused 39/40. An added test rejected the remaining
  exact edit on all three native arms. The declarations had zero
  candidates. See [mutation history](oracle/mutation/README.md).
* Stock and adapted Cargo captures passed four cases each and matched
  all eight header rows and 96 generated bit observations. The Rust-only
  control passed 17 tests and the trace gate rejected all 17. Removing
  each required operation individually gave 387 rejected omissions.
* The [joint projection check](projection.json) repeated 17 scoped
  cases successfully. Fifteen reached K projection flags. Two exercise
  the publisher directly. These are repeats of the ordinary suites.
* After the aggregate build failure, the remaining default engine
  targets passed 249 cases. This includes 89 library, three regular
  row-pair, 142 other integration, 14 Lean oracle and one explicitly
  enabled ignored row-pair benchmark. Four library cases and one
  platform test remained ignored. The doc target had zero cases.
  exact-core-products passed all 21 dependent cases.
* The native and typography configuration passed ten repeat cases
  (six kept, three regular row-pair and the ignored benchmark).
  The native trace check rejected 18 single-operation omissions.
  The full run ended with the expected diagnostic below.

    Unresolved integration checks: stock_contract, engine

## Open failures

Both the stock contract target and the adapted full engine build
failed at the same unmodified fixture. The full check exits nonzero.

    error[E0063]: missing field `clipboard` in initializer of `Links`
     --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
      |
    1 | exact_core_plan::Links {
      | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`

The two [minimal reproductions](BLOCKERS.md) identify the publication
blockers. The K scene provider rejects an Entry removal with status 26.
The compiler rejects the stored collector field at line 2 with
"expected one typed field per line". A tag for the default body alone
cannot represent the user-supplied collector. Full guard and large-input
equivalence are unproved. The lane excludes independent review.

Repository checks passed separately. Seven budget categories passed,
the cap tests passed 22/22, issue format passed and ref-check resolved
2288 references across 337 LLP documents with zero errors or unchecked
entries. The aggregate npm run timed out on the shared machine.

    caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    4 check(s) failed in 60.13s.

## Performance decision

[Publication](publication.txt) took a median 0.5240 times optimized
Rust (95% bootstrap interval 0.2100 to 0.7059) for one whole and four
deltas on a 128-child tree. [Receipt](baseline.txt) took 1.0955 times
Rust (0.9076 to 1.5417) with 48 versus 40 bytes of state. For a single
publication cycle the [meter](memory.txt) counted 124 requests and
136388 cumulative bytes on the bridge against 290 and 177024 bytes
on Rust. The small cycle needed no separate K arena growth. A large
control packet triggered six runtime requests and 129024 cumulative
bytes. These are allocation requests, with peak memory unmeasured.

The receipt interval permits regression and the publication path still
uses Rust. There is no whole-engine parity result. [Research](research.md)
records the timing controls, limitations and prior measurements.
