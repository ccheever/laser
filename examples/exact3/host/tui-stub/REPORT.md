# exact-tui-stub lead report

The crate is partial. GROUPS.tsv partitions 19 Rust files and 14,089
physical lines once in dependency order. The lead owns reload and
surface. Their coverage files list five paths and 2,411 lines. The
five ready groups serve, kernel, build, worker and driver cover the
remaining 14 paths and 11,678 lines. No additional group directory
or shared type request had landed by the latest merge. No lead claim
is made for their code or tests.

| Highest lead rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 1 | 29 | lib.rs untouched |
| 1 only | 0 | 0 | |
| 2 | 4 | 2,382 | wake.rs complete, reload.rs, surface_js.rs and wire.rs partial |
| 3 | 0 | 0 | |
| 4 | 0 | 0 | |

Only the 50 lines of wake.rs are in a complete file. The 2,332 lines
in partial files measure scope. K owns wake requests and cleanup,
bounded history, text conversion, registry ordering, metrics, status,
hot session decisions and JS field order. K also controls surface
staging, frame validation, wake decisions, listener retirement, method
registration order, typed wire admission, argument decoding and Plan
reply bytes. The two coverage files and README describe the boundaries.

## Integration

All 20 shared records passed a sibling import and field-by-field round
trip on native O3, native ASan/UBSan, Pilot and Wasm. No layout or
published path changed. Imports replace joins for shared records.
Private helpers and the single generated Rust binding still need a
source join. PLAN.md gives the build order. The root check validates
the Rust path inventory, runs each landed group's check in order and
builds one archive across owners. It also checks the unchanged vendor
copies against their providers and the latest base snapshot.

## Verification

* Both native archives have 1,272 Lean approvals and 504 residual
  checks. The full replay passed 78 cases each on optimized native,
  ASan/UBSan, Pilot and Wasm. Pilot reported no fuel exhaustion.
* The 941 vector assertions include 26 scripted wake histories.
  Eight million generated comparisons passed across parsing, frame
  options, signature selection and wire conversion. All 22 vendor
  files matched their providers.
* All 55 explicit mutations failed tests. The 14 kmutate samples
  caught 553 of 560 changes. The seven equivalents are documented
  in mutation-survivors.tsv. No timeout remained.
* Both Rust builds passed the same 15 named default tests. The
  adapted tests reached 29 K exports. Linked probes reached all 32
  and matched 689 assertions. The audit rejected every individual
  early return and the unmodified stock substitution.
* The repository checks passed, including 22 budget tests and
  reference checks with zero errors and zero unchecked references.

## Timing

The ring benchmark ran nine optimized triples of 200,000 pushes.
Median wall times were 5.774 ms for Rust, 5.493 ms for a second Rust
run and 6.632 ms for K. Each peak RSS was 14,942,208 bytes. The
paired K changes ranged from −7.15% to +36.37%. The workload covers
history and its call boundary. It gives no VM performance estimate.

## Blockers and failures

* src/lib.rs holds module declarations, feature gates and reexports.
  The public import probe returned
  `lib.lsrk: K line 1: expected fn or pub fn`.
* The live Ibex VM, GC roots, reentrant dispatch, coercions, exception
  formatting, JS and promise allocations, channels, atomics, backing
  stores and terminal effects still need host or provider support.
  The worker and driver owners have yet to join. These gaps prevent
  full replacement of reload.rs, surface_js.rs and wire.rs. See
  BLOCKERS.md for the minimal compiler and integration probes.
* Cargo metadata found no real dependent of exact-tui-stub at this
  pin, so the second half of rung 3 cannot run. The two feature-gated
  network tests belong to serve and require TCP. No test file is
  counted as replayed by this lead.
* A previous unbounded metrics mutant stopped making progress. A
  bounded search passed the rerun. Earlier archive argument, Rust
  keyword, test-double, private import, frame mutation selection,
  mutable loan and scratch ABI errors are recorded in BLOCKERS.md,
  research.md and surface/research.md with their fixes.
* The decoder test originally reported
  `tui_args_case (function 329) failed Lean cutpoint check`. Moving
  the loop to a helper resolved it. Node then reported
  `Error: laser_test_tui_args_decode` because Wasm growth detached
  the result view. Refreshing the view passed the same binary.
* A previous whitespace check reported
  `vendor/plan/kernel-helpers/types.lsrk:52: new blank line at EOF.`
  That file remains identical to the provider. No vendor edits were
  made to silence a check.

Next integration needs the five open owners and a K-capable VM and
resource boundary. Keep shipping Rust.
