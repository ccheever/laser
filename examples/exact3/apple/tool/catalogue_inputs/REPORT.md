# Apple catalogue inputs after the shared handoffs

Six published handoffs now reach catalogue_inputs.rs. No row was
raised. Keep the 1,487-line row partial at rung 2 and keep shipping
Rust. See NOTES.md for the exact remaining provider requests.

| Rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 2 | 2,103 | Two test files await catalogue providers. |
| 1 | 0 | 0 | |
| 2 | 5 | 1,912 | One complete, three partial, one replayed. |
| 3 | 0 | 0 | Ownership and the Swift gate remain open. |
| 4 | 0 | 0 | Independent review excluded by the brief. |
| Total | 7 | 4,015 | See coverage.csv. |

## Changes and blockers

* catalogue_inputs.rs (1,487 lines) uses the lead's recipe ranges,
  package and target sets, AtInputs publication, read continuation and
  snapshot operations. K selects the first matching flag pairs,
  preserves command order and the first bypass reason, validates read
  replies and retains first observations in stable slots. The producer
  borrows snapshot, loader and wrapper through the published descriptor.
  Rust retains Cargo metadata decoding and resolution, the package and
  coverage maps, directory and manifest payloads, field ordering for
  hashing and OS operations. The lockfile digest needs canonical
  toml::to_string bytes after projection. The read provider and
  lifetime of the payloads still rely on Rust.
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

The compiler was 3214567e and the Rust oracle was fa6a2bcc. The two
local integration merges reached 3dfd1fda9d and e8e8008207. The latter
did not change the Apple tool sources. The oracle and original Rust
test assertions are unchanged. Only the disposable Cargo checkout
contains the producer and consumer overlay.

* Five Rust harvests reproduced 377 observations. With 67 job vectors
  and 29 other cases, all 473 passed on each of optimized native,
  ASan/UBSan, Pilot and Wasm. Lean approved 1,427 sites with 811
  residuals in the native library and 4,816 with 832 residuals in
  Wasm. The tests and library import the same provider files.
* Native comparisons passed for one million each of job limits,
  UTF-8 outputs and Unix path lookups, 10,002 runner cases and 120
  process outcomes. The ABI loan probes passed. The adapter probe
  also exercises 2,048 generated recipe batches against Rust.
* The sweep reran only on watch, batch, handoff and cargo_config.
  The first three ran again with direct imports. All 16 samples
  across the four edited files were refused. The group total is 66
  of 68 with the two unchanged equivalents in mutation-survivors.tsv.
  All 17 targeted faults were refused. The pins retain the actual
  compiler and input checksum of each measurement.
* The initial combined build lost base_toml_get because the join
  applied a legacy rule to the current reader. Both consumers use
  the same 16-word reader from base 007. With that source under its
  snapshot number the 355-source lead build passed all twelve groups,
  including haptics. Lean approved 13,789 sites with 7,778 residuals.
* The unmodified Rust control failed at ratchets_tests.rs:119 with
  "Swift has 23066 lines, ceiling 23000; reduce its source".
* Three repository runs exceeded 60 seconds. Each component passed
  independently, including seven budget categories, 22 cap tests,
  issue format and 2,288 references across 337 LLP documents. There
  were zero errors and zero unchecked references.

## Performance

The linked batch path took 14.814 times as long as Rust at the median
of nine pairs of 10,000 batches. Ratios ranged from 11.059 to 32.587.
Median peak RSS was 3,588,096 bytes for K and 2,981,888 for Rust.
Both SDKs contributed 50-command batches. The linked arm paid for
conversion in both directions. This excludes I/O, Cargo and hashing.
The sentinel job parser, linked Result API and one-directory runner
had median ratios of 0.892, 1.485 and 3.911. The raw parser charges
only Rust for error construction. See oracle/pairs.json and research.md
for timing ranges, memory and methodology. Integrated parity remains
unresolved. The lane excludes reviewers and remote commands. The
Astra, Fable and Neon seats remain open.

## Linked checks

The initial ./check.sh passed the group and SDK suites. I stopped
that run before the dependent check to update the archive directory
lookup and the published snapshot, loader and wrapper borrows. I
restarted the linked phase against the same private checkout, keeping
the original harvest and control. The final native and Wasm replays
and the affected mutation checks ran separately with direct imports.

The final adapter passed 22 group tests and all 12 opt-in SDK metadata
tests. The exact-macos library passed 13 tests with one ignored. These
were library targets. No dependent integration target is claimed.

The full exact-apple-tool library run passed 424 tests, ignored 43 and
failed only the same Swift ceiling as the unmodified control. The
linked phase exited 1. The independent adapter probe caught all 45
disabled K calls. Assertions caught 34 and vector differences caught
11. The earlier probe missed six calls until it covered batch lookup,
read failures and early and late discovery bypasses. The counts and
failure output are in evidence.json.
