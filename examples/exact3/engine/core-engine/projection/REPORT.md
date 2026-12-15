# Projection handoff

The port is partial. K owns weighted child selection, splice planning
and position repairs, candidate traversal and outlet assignment, row
and feature flags, tint and stacking decisions, and image measurement
validation, ordering and index updates. README.md maps the Rust items
and identifies the state and application boundaries still in Rust.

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

## Checks

* K 335a4d45, Exact3 fa6a2bcc and rustc 1.100.1. See evidence.json
  for commands, full pins, counts, host, configuration and verdicts.
  In the group directory, run `./check.sh --serial` to reproduce the
  check with Cargo after K. All Rust tests use offline locked builds.
* Native64 and wasm32 release builds passed with Lean. Each target
  approved 337 sites and retained 310 checks. The lead's 137-input
  assembly passed laser check with zero diagnostics.
* All 313 recorded reference observations matched. The seven suites
  passed 148 tests per arm on native, forced-check sanitizer, Pilot
  and Wasm. They rejected 18 deliberate changes. The seeded native
  harness matched Rust predicates on one million generated inputs
  for each of six byte entry points.
* The original assigned cases passed under the final adapter, 14 in
  native_views and three in wave2_image_sizes. All 81 engine library
  tests and all 41 exact-engine-worker tests passed. The adapter
  preserves the tests and makes only scratch copies of Rust sources.
* Bypassing K separately failed all three image tests, all 14 native
  view tests and the targeted adjacent-subtrees regression as expected.
  The 280 sampled mutations produced 277 direct rejections and two
  timeouts that both failed on retry. One equivalent assignment survived.
  See oracle/mutations and mutation-survivors.tsv.
* The repository gate exited 1 with `Gate exceeded its 60-second budget.`
  and ETIMEDOUT. All four parts then exited 0 separately. Budgets
  passed seven categories, caps tests passed 22/22, issue format passed,
  and ref-check reported 328 documents, 2,233 references in 54,240
  files, zero errors and zero unchecked.
* The optimized child-order benchmark used five pairs of 256 calls on
  2,048 children. K's median elapsed time was 13.96 ms against Rust's
  8.48 ms. Median peak process RSS was 2,727,936 bytes for K and
  2,711,552 for Rust. See oracle/bench.tsv and research.md for limits.

## Rung 3 remains blocked

The stock contract test and the adapted full package both failed with
Cargo exit 101. The group check keeps this failure visible.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

A corrected fixture from the dependency owner is needed for a clean
full-package run. Rust still supplies live reader and number loans,
typed scene and native payloads, structural run construction and
installation, source resolution and session updates. The joined graph
lacks the routes and publish groups and complete live scene providers.
The remaining work requires joining those owners and replacing these
residual source bodies before requesting integration credit. See
BLOCKERS.md for the file breakdown and compiler friction.
