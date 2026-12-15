# Apple catalogue inputs lane

Experimental only. Keep shipping Rust. The final library result was
424 passed, one failed and 43 ignored. The sole failure also occurred
on the unmodified Rust control. No source or assertion outside the
seven assigned files was changed in the port.

## Coverage

| Rung | Files | Rust lines | Result |
| --- | ---: | ---: | --- |
| 0 | 2 | 2,103 | Metadata and device test files still call unported catalogue.rs functions. |
| 1 | 0 | 0 | |
| 2 | 5 | 1,912 | Archive recipes complete, inputs and recipe and runner partial, runner tests replayed. |
| 3 | 0 | 0 | Ownership and the full test gate remain open. |
| 4 | 0 | 0 | No review authorized. |
| Total | 7 | 4,015 | See coverage.csv. |

## Verification

* Five pinned Rust harvest tests reproduced 377 observations. With
  67 job vectors and 14 additional checks, 458 cases passed per build
  on optimized native, ASan/UBSan, Pilot and Wasm. Native comparisons
  included 1,000,000 job limits and 1,000,000 lossy UTF-8 outputs.
* The static library had 1,138 Lean approvals and 636 residual checks.
  The Wasm replay had 4,353 and 653. The combined 213-file Apple
  library across 11 groups had 7,998 and 4,734.
* The sampled sweep rejected 41 of 44 mutations. Three equivalent
  changes are explained in mutation-survivors.tsv. An additional 17
  targeted mutations and all 29 adapter bypasses were rejected.
  The mutation sample is incomplete.
* All 22 enabled group tests and all 12 opt-in SDK cases passed.
  exact-macos passed 13 library tests with one ignored. These are
  library runs. The full cross-crate integration targets were not run.
* The full tool library and the Rust control both reported
  "Swift has 23066 lines, ceiling 23000; reduce its source" at
  apple/tool/src/ratchets_tests.rs:119. No ceiling was changed.
* The SDK dispatcher fixture initially failed on both implementations
  at catalogue_metadata_tests.rs:240 when current_exe lay outside
  the workspace target directory. Both passed inside it. The final
  12-case SDK run used a byte-identical copy of the group executable.
* The final checks ran in stages in private workspaces. The default
  check.sh now builds in the private target directory. The entire
  updated script has not been run in one invocation. The separate
  build and replay commands passed without RUST_TREE. The checker
  reports a failing library gate and preserves its output.
* npm run check reached its 60-second limit twice. Each component
  passed independently both times. The final pass covered seven
  budget categories, 22 cap tests, issue format and 2,171 references
  in 328 LLP documents with zero errors or unchecked references.
* Nine jobs_for triples gave a median K/Rust time ratio of 0.630,
  range 0.451 to 0.746, and median peak RSS of 2,588,672 bytes for K
  and 2,637,824 bytes for Rust. Error allocation differs. Integrated
  speed and memory parity remain unmeasured.

## Remaining blockers

1. Cargo metadata and lockfile serialization, scope and watch tables,
   filesystem requests and publication still rely on Rust. A lossless
   canonical TOML writer is needed to reproduce Cargo hash inputs.
2. Rust owns the HostInputs paths, process completion and error classes,
   scoped threads, callback lifetimes and joined opaque results.
   Direct callback declarations and public slice fields failed compiler
   probes. A K protocol with spans and explicit completions is unfinished.
3. Two tests call root_manifest_input and host_artifacts in catalogue.rs,
   outside this lane. The provider has no merged K directory at b6a8643bd.
4. The Swift ceiling prevents a clean library gate. The lane forbids
   reviewers and remote commands, leaving the Astra, Fable and Neon
   seats open. No language changes or adoption are proposed.

The lane-root BLOCKERS.md contains minimal compiler diagnostics and
resolved harness issues. The group research.md records behavior, weak
evidence and the performance limitations. See evidence.json for the
pins, counts, commands and earlier failures.
