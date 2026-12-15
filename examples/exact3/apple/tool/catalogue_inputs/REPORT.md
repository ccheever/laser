# Apple catalogue inputs on Update 6

Keep shipping Rust. No row moved to a higher rung or status. K owns
more of the three partial files. The remaining blockers are listed
below, with the compiler diagnostics in the lane-root BLOCKERS.md.

| Rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 2 | 2,103 | Two test files await catalogue providers. |
| 1 | 0 | 0 | |
| 2 | 5 | 1,912 | One complete, three partial, one replayed. |
| 3 | 0 | 0 | Ownership and the Swift gate remain open. |
| 4 | 0 | 0 | Independent review excluded by the brief. |
| Total | 7 | 4,015 | See coverage.csv. |

## Changes and blockers

* catalogue_inputs.rs (1,487 lines) now uses AtCiWatchRow for the
  sorted first-observation table and AtCiGraphRow for Cargo nodes and
  edges. K owns the identifier index, dependency-kind predicate, visit
  stack and unresolved-edge position. Exact toml::to_string bytes
  for Cargo.lock remain missing. Rust also decodes Cargo metadata,
  maintains package and directory maps and calls std::fs.
* device_inputs_tests.rs (1,154 lines) calls host_artifacts directly.
  The catalogue group has yet to publish at_catalogue_host_artifacts.
* catalogue_metadata_tests.rs (949 lines) calls root_manifest_input
  directly. It needs the catalogue group's at_catalogue_manifest.
* catalogue_recipe_runner.rs (106 lines) now uses K receipt links for
  cancellation, join order and the first failed worker. K distinguishes
  a valid zero share from invalid input. Rust still runs a captured
  callback in std::thread::scope and retains the caller-defined T.
* catalogue_recipe.rs (66 lines) now selects success, Environment or
  Internal in K. The host supplies std::process::Command::output.
  The catalogue provider still owns the three actual HostInputs paths.
  The existing shared handles need a backing path store.
* archive_recipes.rs stays complete. The three original cases in
  catalogue_recipe_runner_tests.rs stay replayed. No float parameter
  occurs in the group's public operations.

## Evidence

Laser 335a4d45 and Rust fa6a2bcc were used throughout. Before editing,
the whole check reproduced 458 cases per build, 29 detected bypasses
and the Swift ceiling failure. The final checks ran in stages with a
warm private Cargo workspace. An intermediate linked run was stopped
to restart on the corrected missing-edge behavior. The harvest and
unmodified control precede that correction. No original assertion or
Rust reference file changed.

* Five Rust harvests reproduced 377 observations. With 67 job vectors
  and 23 other checks, 467 cases passed per build on optimized native,
  ASan/UBSan, Pilot and Wasm. Lean approved 1,361 sites with 755
  residuals in the library and 4,705 with 776 residuals in Wasm.
* Native comparisons passed for one million each of job limits,
  UTF-8 outputs and Unix path lookups, 10,002 runner cases and
  120 process outcomes. The updated sweep refused 58 of 60 sampled
  changes. The two equivalent mutations are documented. All 17
  targeted faults were detected. Unchanged samples keep their pins.
* The 325-source lead build failed with duplicate plan declarations
  including PLAN_RUNNER_OWNED_SOURCES. Without haptics the 316-source
  diagnostic build passed with 12,330 approvals and 6,900 residuals.
  The isolated catalogue pair also needs the full base number module
  selected in the lead join. See NOTES.md for both requests.
* The unmodified Rust control failed at ratchets_tests.rs:119 with
  "Swift has 23066 lines, ceiling 23000; reduce its source".
* The npm gate exceeded 60 seconds twice. All components passed when
  run separately, including seven budget categories, 22 cap tests,
  issue format and 2,233 references across 328 LLP documents. There
  were zero errors and zero unchecked references.

## Performance

Nine paired samples per workload on this shared host gave median K to
Rust time ratios of 0.624 for the raw sentinel parser, 1.804 for the
linked Result API and 2.834 for 50 entries sharing a directory.
The first comparison charges only Rust for error construction.
The paired ranges for the latter two were 1.695–2.044 and 1.769–6.599.
The linked job processes both used 2,719,744 median peak RSS bytes.
The runner used 3,063,808 bytes for K and 2,916,352 for Rust.
See oracle/pairs.json for raw times and research.md for uncertainty,
retained state costs and the proposed profiling pass. Integrated
performance parity remains unresolved. The lane excludes reviewers
and remote commands. Astra, Fable and Neon were left open.

## Linked checks

The corrected build passed all 22 enabled group tests.
All 12 opt-in SDK metadata cases passed. The exact-macos library
passed 13 tests with one ignored. The unmodified exact-apple-tool
library tests over the adapter passed 424, failed the same Swift
ceiling as the control and ignored 43. The staged check exited 1.
The independent bypass binary detected all 36 disabled K calls.
These were library tests. No dependent integration target is claimed.
