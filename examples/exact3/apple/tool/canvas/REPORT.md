# Apple tool canvas report

The Canvas group is blocked below rung 3. K owns recording validation,
Swift lowering, plan diagnostics, flags, archive selection, generated
shim bytes and build requests. Rust still holds paths, host descriptors,
child processes and concrete provider results. Native success, cancellation
inside a system call and iOS pixel publication have no end-to-end proof.

| Rung | Files | Rust lines | Scope |
| --- | ---: | ---: | --- |
| 3 | 0 | 0 | Whole tool gate failed |
| 2 | 1 | 91 | recorded_canvas.rs complete |
| 1 | 2 | 673 | canvas.rs partial, canvas_tests.rs replayed |
| 0 | 5 | 2,167 | Incomplete integration fixtures |
| Total | 8 | 2,931 | Only the assigned physical files |

## What passed

* Native release, checked sanitizer and Pilot each passed 298 tests.
  Wasm passed the same 298. Of these, 286 compare to Rust and 12 test
  private behavior. A clean native build without a Rust tree and with
  zero compiler cache hits approved 1,362 Lean sites and retained 789.
  The Wasm module with tests approved 2,516 and retained 846. The joined
  controls, selection and canvas check covered 222 files with no diagnostics.
* Release comparisons matched 1,000,003 recordings and 1,000,000 Cargo
  streams. The negative run refused 12 targeted changes. All 24 sampled
  mutations were refused on the final test digest. The earlier archive
  survivor led to an equal-length component test. Mutations were sampled,
  three per implementation, seed 17.
* Original and K-backed private probes matched 117 recording and header
  cases, 21 compiled plans, 16 flag combinations, 7 archive streams,
  12 generated files and 3 preparation errors.
* All five original build cases and three active canvas_2d tests passed.
  Two canvas_2d cases and one registry case were ignored by default.
  The iOS resident target passed 25 included pool cases and ignored 18.
  Those pool tests earn no Canvas coverage. A separate opt-in passed
  real drawer arity admission. The full exact-macos dependent passed
  128 tests and ignored 77.
* The combined npm gate timed out after 60 seconds. Its four commands
  passed individually with 7 budget categories, 22 budget tests, issue
  format and 2,309 references checked. Raw logs are in scratch.
* Eight batches of 2,000 map conversions had median K and Rust times of
  27.502 and 2.344 ms. The repeat medians were 11.145 and 2.297 ms.
  K plus adapter requested 1,182,000 bytes in 10,000 allocations per
  batch. Rust requested 2,000,000 bytes in 38,000 allocations. K was
  slower in both runs. These are cumulative requests, excluding stack.

## Blockers and failures

The full package command stopped after 421 library passes, four failures
and 43 ignores. ChronoBounce, Plant Life and the Darwin ld -r test failed
with “cannot execute tool 'metal' due to missing Metal Toolchain”.
The Swift ratchet reported “Swift has 23066 lines, ceiling 23000”.
The Rust reference reproduced it at ratchets_tests.rs line 119.
The earlier library run had 419 passes, six failures and 43 ignores.
A separate Cargo target and a scoped Xcode runner fixed the duplicate
carrier package and the framework SDK check.

The iOS library passed 43, failed two and ignored 38. A control child
clears DEVELOPER_DIR and cannot find xcodebuild. The replacement test
first failed for missing scratch Git metadata. Initializing the private
checkout exposed the unavailable simulator SDK. With Xcode selected the
test reached the missing Rust target. The child test report in the log
already belongs to the parent totals.

The pinned Rust toolchain lacks aarch64-apple-ios-sim. The replacement
retry, registry link map, catalogue and hidden projection all returned
E0463 for the missing standard library. This blocks the successful
build/canvas.rs and Caltrain recipe paths, canvas_registry.rs link maps,
canvas_2d.rs pixel and catalogue comparisons, layout-drawer.rs compiled
fixture, resident.rs live presentations and wake.rs timer replacement.
The lane installed no components and changed no machine defaults. No
ignored Canvas case requiring a live simulator was started. Other active
tests in the unmodified tool suite invoke the simulator themselves.

## Remaining tool targets

After the package stopped at the library, Cargo ran all 66 integration
targets with failure collection enabled. They passed 214 tests, failed
nine and ignored 290. The binary passed four cases. There were no
doctests. Across the library, binary and integration targets the tool
total is 639 passed, 13 failed and 333 ignored. This includes the
selected Canvas tests once. Child invocations and opt-ins are separate.

| Failed target | Observed diagnostic |
| --- | --- |
| compile_products | Caltrain expected “Build a plan without app sources” but build.rs returned “Bundle app.ibc beside app.contract”. |
| coretext_measure_parity, origin_prelayout_parked | Simulator children terminated with signal 9. Cause unresolved. |
| list, origin_startup, vectors | Expected Swift or fixture anchors were absent in Reports.swift, the deadline dispatch and the SVG fixture. |
| motion_ios | E0463 for core on aarch64-apple-ios-sim. |
| row_raster_host_sim, row_raster_link | ApplierApply.swift line 751 could not find bindLinkMenu. |

## Reproduction and evidence

See README.md for commands. The final results are in evidence.json,
integration.json, host.json and remaining.json. The first two attempts
are retained in integration-first.json and integration-early.json.
The first failed compiling a Result alias, corrected by qualifying
std::result::Result. The early run exposed the SDK and workspace issues.
The split Cargo runs used the same overlay and pinned source hashes.
Full logs are in scratch/target/canvas-work/linked-*.log and opt-in-*.log.
The approved ceiling, test sources, compiler, lead files and Rust
reference were not edited. The lane root BLOCKERS.md lists authoring
friction. No claim is made for full simulator readiness or speed parity.
