# Projection handoff

No file changed status or rung. The three partial files moved more
work into K. The remaining boundaries are detailed in BLOCKERS.md.

* **publication.rs** now uses CeProjectionLoan to keep the current
  projection and a candidate separate until the scene encoder decides.
  K retains both child span pages. The route index and inspector control
  words replace the persistent entry and pushed mirrors. K determines
  staged installation order. The handles still need an owner for typed
  tables, sides, child IDs, numbers and native payloads.
* **publication/structure.rs** now uses CeBuilt to index fresh and
  held keys, suppress overridden keys and bind visits by preorder.
  Rust still transfers staged numbers, published rows and side payloads.
  CeBuilt needs a staged numbering handle and a consuming install.
* **image_sizes.rs** now checks the live projection before and after
  the reader loan and validates the corresponding child ranges. The
  remaining boundary is a live CoreSession reader and atomic layout
  transaction including set_intrinsic_sizes.

| Highest rung | Files | Assigned lines | Scope |
| --- | ---: | ---: | --- |
| 0 or 1 | 0 | 0 | None |
| 2 | 3 | 3,543 | Partial source files |
| 2 | 2 | 1,387 | Rust tests replayed |
| 3 or 4 | 0 | 0 | No full bypass or independent review |

All five files have differential evidence. The brief counts 4,930
assigned lines. The lead inventory accepts the same five paths with
one additional line each. Neither total measures lines replaced.
No source file is complete.

The epoch owner retains a descriptor per offer. Structural installation
rescans the child widths after acceptance. If allocating that page
fails, the scene may already have changed. These costs and the missing
atomic transfer are outside the child-order benchmark.

## Checks

* K 3214567e49, Exact3 fa6a2bcc and rustc 1.100.1. See evidence.json
  for commands, full pins, counts, host, configuration and verdicts.
  In the group directory, run `./check.sh --serial` to reproduce the
  check with Cargo after K. All Rust tests use offline locked builds.
* Native64 and wasm32 release builds passed with Lean. Each target
  approved 683 sites and retained 583 checks. The full lead join
  stopped at a CeProjection name collision between types.lsrk and
  snapshot/mount.lsrk. A diagnostic 225-input join omitting only
  snapshot passed laser check with zero diagnostics. A scratch
  rehearsal of the neighboring source transforms built both owners
  and preserved all four publication sites. It did not link the
  combined executable.
* All 313 recorded reference observations matched. Thirteen suites passed
  174 tests per arm on optimized native, sanitized native, Pilot and
  Wasm. All 35 deliberate changes failed. The harness requires
  a complete v2 report and every named case. The expanded media and
  structural boundary tests also passed a separate replay of all arms
  and deliberate faults.
* The native driver ran one million cases per byte entry and per float
  comparison, including frame equality and both image inputs, with
  signed zeroes, infinities, NaN and subnormals. It also matched Rust
  on 16,384 cases each for child reorders, projection epochs and
  visit bindings, and on 100,000 ordered map operations.
* The original assigned cases passed under the final adapter, 14 in
  native_views and three in wave2_image_sizes. All 81 engine library
  tests and all 41 exact-engine-worker tests passed. The adapter
  preserves the tests and makes only scratch copies of Rust sources.
* A separate portable build with the projection adapter and the lead's
  capture example matched all 551 lines of engine/oracle/cases.jsonl
  byte for byte. This checks the projection adapter in isolation.
  The complete set of adapters still needs the joined build.
* Each of nine bypass controls caused test failures. Skipping
  publication order or the epoch decision failed all 14 native views
  in each run. Returning empty visit rows failed four routing cases.
  Skipping image application or replacing the reader token with zero
  failed all three image cases in each run. Skipping the index commit
  or event scheduling failed two cases each. Skipping node staging or
  splice construction failed one each.
* Only the four new K files needed fresh mutation samples. Their tests
  rejected 157 of 160 changes. Including the nine unchanged files,
  511 of 520 failed directly and both timeouts failed on retry.
  Seven equivalent survivors are listed in
  mutation-survivors.tsv. oracle/mutations/pins.tsv identifies the
  retained and refreshed measurements.
* The repository gate exited 1 with `Gate exceeded its 60-second budget.`
  and ETIMEDOUT. All four parts then exited 0 separately. Budgets
  passed seven categories, caps tests passed 22/22, issue format passed,
  and ref-check reported 337 documents, 2,305 references in 60,882
  files, zero errors and zero unchecked.
* The optimized child-order benchmark used five pairs of 256 calls on
  2,048 children. K's median elapsed time was 16.69 ms against Rust's
  8.17 ms. Median peak process RSS was 2,752,512 bytes for K and
  2,723,840 for Rust. See oracle/bench.tsv and research.md for limits.

## Rung 3 remains blocked

The stock contract test and the adapted full package both failed with
Cargo exit 101. The group check keeps this failure visible.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

The group check exited 1 after running all nine controls.
The fixture needs a correction from its owner. The routes and publish
groups have landed. The live ownership interfaces requested in NOTES.md
are still missing. No fixture or Rust pin was changed.
