# Projection handoff

No file changed status or rung. The three partial files moved more
work into K. The remaining boundaries are detailed in BLOCKERS.md.

* **publication.rs** now stages typed nodes and orders changed rows,
  compares frame fields with Rust equality semantics and emits the
  menu command bytes. Live scene rows, children and side tables need
  a shared loan that lasts until publication acknowledgement.
* **publication/structure.rs** now owns child indexing, weighted gap
  selection, retirement order and numbering event order. Rust resolves
  live mounts and numbers. Installing the accepted candidate needs an
  atomic transfer to the live scene owner.
* **image_sizes.rs** now retains a typed sorted arena in a K session,
  compacts on snapshot and delta, and commits accepted edits in one
  call. Rust still lends the reader and calls CoreSession.set_intrinsic_sizes.
  The layout and index commits cannot yet form one transaction.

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

* K 3214567e49, Exact3 fa6a2bcc and rustc 1.100.1. See evidence.json
  for commands, full pins, counts, host, configuration and verdicts.
  In the group directory, run `./check.sh --serial` to reproduce the
  check with Cargo after K. All Rust tests use offline locked builds.
* Native64 and wasm32 release builds passed with Lean. Each target
  approved 476 sites and retained 430 checks. The lead's 185-input
  assembly passed laser check with zero diagnostics.
* All 313 recorded reference observations matched. Nine suites passed
  156 tests per arm on optimized native, sanitized native, Pilot and
  Wasm. All 26 deliberate changes failed. Every named test matched the
  v2 JSON report in an independent run. The evidence command list
  records the full run. The separate JSON validation is now part of
  the positive replay in oracle/check.py.
* The native driver ran one million cases per byte entry and per float
  comparison, including frame equality and both image inputs, with
  signed zeroes, infinities, NaN and subnormals. It also matched Rust
  on 16,384 child reorders and 100,000 ordered map operations.
* The original assigned cases passed under the final adapter, 14 in
  native_views and three in wave2_image_sizes. All 81 engine library
  tests and all 41 exact-engine-worker tests passed. The adapter
  preserves the tests and makes only scratch copies of Rust sources.
* All six bypass controls produced real test failures. Skipping image
  application failed three cases, skipping publication order failed
  14, skipping the K index commit failed two, skipping event scheduling
  failed two, and skipping node staging or splice construction failed
  one each.
* Of 360 sampled mutations, 354 failed directly and both timeouts
  failed on retry. Four equivalent survivors are listed in
  mutation-survivors.tsv. oracle/mutations/pins.tsv identifies the
  retained and refreshed measurements.
* The repository gate twice exited 1 with `Gate exceeded its 60-second budget.`
  and ETIMEDOUT. All four parts then exited 0 separately. Budgets
  passed seven categories, caps tests passed 22/22, issue format passed,
  and ref-check reported 337 documents, 2,288 references in 58,268
  files, zero errors and zero unchecked.
* The optimized child-order benchmark used five pairs of 256 calls on
  2,048 children. K's median elapsed time was 11.08 ms against Rust's
  7.94 ms. Median peak process RSS was 2,748,416 bytes for K and
  2,723,840 for Rust. See oracle/bench.tsv and research.md for limits.

## Rung 3 remains blocked

The stock contract test and the adapted full package both failed with
Cargo exit 101. The group check keeps this failure visible.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

The group check exited 1 after running all six controls.
The fixture needs a correction from its owner. The routes and publish
groups have landed. The live ownership interfaces requested in NOTES.md
are still missing. No fixture or Rust pin was changed.
