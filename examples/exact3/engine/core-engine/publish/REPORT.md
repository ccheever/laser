# Publication after the shared interfaces landed

Keep shipping Rust. No row advanced. All 18 listed interfaces now
participate in the group build. The shared records identify objects
whose typed storage or effects still belong to Rust. [Coverage](coverage.csv)
records 1323 partial production lines and 1576 lines in four replayed
test files, including the generated module listed as src.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 6 | 2899 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## What moved

* publisher.rs (703 lines, 45d014a4a6) uses CeShown for snapshot
  identity, ordered part handles, settlement and batch detachment.
  K owns the retained payloads, builds child ranges and compares
  roots. Rust still constructs Revision, compares typed sides and
  reads and applies the shown Snapshot. The scene provider rejects
  the Entry removal reproducer with status 26.
* publish.rs (620 lines, b19d6169de and 1f407d8ab1) uses the shared
  projection, visit, receiver, coverage, collector and command APIs.
  The accepted projection becomes active at encoder success, including
  an empty update. K records refusals, holds the coverage cache,
  dispatches the registered collector and manages separate command
  and dialog flights. A newer nonempty batch retires a superseded
  prefix. Rust retains the typed session, application callback, command
  payloads, covered header set, typed entry maps, numbering, native
  scene production and projection installation. The compiler rejects
  a stored callable at line 2 of repro/collector.lsrk with "expected
  one typed field per line".

[Notes for the lead](NOTES.md) identify the missing operations,
including safe reuse of the growing candidate arena. [Blockers](BLOCKERS.md)
gives both reproductions. Full R12 error and large-input equivalence
remain open. No independent review was run under the lane restrictions.

## Checks

[Evidence](evidence.json) records the Exact3, rustc and Laser pins.
The final production source on 3214567e passed both Lean release
builds with 678 approved sites and 461 residual checks on each target.
The publication dependency graph passed laser check with 128 inputs
and zero diagnostics.

* All 231 cases passed on optimized and sanitized native, Pilot and
  Wasm. All 57 directed mutations were rejected. Only the two changed
  implementation files were swept. The first two samples refused
  37/40 and 36/40. After the command fix the controller refused
  38/40. There were zero timeouts. All nine surviving edits failed
  on targeted replay. See [mutation history](oracle/mutation/README.md).
* The [span comparison](spans.json) matched Rust on 1,000,000 inputs
  per reader. The copy refused 690441 and retention refused 683093.
  These are range and UTF-8 checks. They exclude typed scene validation.
  The final private probe changes and span generator ran in a separate
  unit pass with identical production digest and rung 1 and 2 results.
* Stock and adapted captures passed four cases each, matching all
  eight headers and 96 generated geometry observations bit for bit.
  All 17 Rust-only controls passed their assertions and were rejected
  for missing K calls. Removing one required operation at a time from
  the default traces produced 549 rejected omissions.
* The [joint projection build](projection.json) passed 17 scoped
  repeats, 15 through K projection flags and two directly through
  the publisher. [Two additional controls](answers.json) ran the
  real K call and replaced its return. Both original Rust tests
  passed with the real result and failed with the substitution.
* A [separate command probe](commands.json) matched stock on five
  histories covering delayed delivery, supersession, empty batches,
  mismatched receipts and refusal. All six required K operations
  returned in the adapted run.
* After the aggregate failure the default engine targets passed
  249 tests, including 89 library, 3 regular row-pair,
  142 other integration, 14 Lean oracle and 1
  explicitly enabled row-pair benchmark. 5 other cases
  remained ignored. The doc target had zero cases.
  exact-core-products passed 21 tests.
* The [native and typography build](native.json) passed 12
  cases covering kept schedules, row pairs including the benchmark,
  refusal history and dialog order. Its trace gate rejected 27
  individual omissions. These configuration results are separate
  from the default total.

## Open checks

The stock contract target and the full adapted engine target failed
on the same unmodified core-link fixture. The full check exited 1.

    error[E0063]: missing field `clipboard` in initializer of `Links`
     --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
      |
    1 | exact_core_plan::Links {
      | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`

    Unresolved integration checks: stock_contract, engine

The full engine assembly at 03cc742837 stopped before K compilation.
The two declarations are owned outside this group.

    ValueError: CeProjection declared in types.lsrk and snapshot/mount.lsrk

The repository gate passed seven budget categories and timed out.
The separate reruns passed 22/22 cap tests and the issue format check.
ref-check resolved 2305 references in 337 LLP documents with zero
errors and zero unchecked entries.

    caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    4 check(s) failed in 60.12s.

## Performance decision

The [publication bridge](publication.txt) took a median 0.5973 times
optimized Rust (95% bootstrap interval 0.5960 to 0.6057) for one whole
and four deltas on a 128-child tree. [Receipt](baseline.txt) took
1.1017 times Rust (0.8958 to 1.1130) with 48 versus 40 bytes of state.
The [meter](memory.txt) counted 148 requests and 162100 cumulative
bytes in the bridge, including eight requests and 16384 bytes in K,
against 290 requests and 177024 bytes in Rust. Peak memory is unmeasured.

The repeat controls varied substantially. The receipt interval permits
regression and the bridge still performs Rust work. There is no
whole-engine parity result. [Research](research.md) records the
ownership boundaries, timing controls and prior measurements.
