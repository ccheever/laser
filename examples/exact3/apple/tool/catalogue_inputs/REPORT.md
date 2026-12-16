# Apple catalogue inputs

The archive audit fixes are in 321c00218d. The metadata replay
now covers all 20 original cases, including 12 opt-in macOS SDK
fixtures. K projects the original root manifest and supplies the
canonical bytes used by the digest. Cargo metadata decoding and
part of discovery and hash ordering remain in Rust. Keep shipping
Rust.

| Rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 1 | 1,154 | Full device replay is open. |
| 1 | 0 | 0 | |
| 2 | 6 | 2,861 | One complete, three partial, two replayed. |
| 3 | 0 | 0 | Adapter ownership and the Swift gate remain open. |
| 4 | 0 | 0 | No adoption claim. |
| Total | 7 | 4,015 | See coverage.csv. |

## Changes and outstanding work

* catalogue_inputs.rs now borrows the watched-file slice and uses
  shared K callbacks for metadata observation and resolution. K
  freezes the common and shared paths, selects loader and exempt
  paths, merges source roots and owners, compares manifests before
  listings, resolves lock identities and digest slots and manages
  host, wrapper and digest bytes. Rust supplies decoded metadata,
  field and edge ordering, filesystem observations, discovery loops and host
  buffers. No change to the shared layouts or pinned Rust checkout.
* catalogue_recipe_runner.rs (106 lines) uses the published K queue
  inside the host mutex. K handles single-group zero jobs without
  offering operation 19. The ABI cannot lend a bool-bearing queue
  slab. K restores it from three words and rebuilds the task arena.
  Rust still owns scoped callbacks, threads, synchronization, entry
  arguments and opaque results. See NOTES.md for the requested
  lifetime and task-slice support.
* catalogue_recipe.rs (66 lines, ba38b48954) selects the launcher,
  both archive TOML settings and three host artifacts in K. Rust
  decodes raw Cargo lines, owns paths and the command environment and
  performs process I/O.
* device_inputs_tests.rs (1,154 lines) needs full device-operation
  replay with shared/host_streams.lsrk and the remaining device
  providers. The linked tests pass but only part of the device path
  reaches K. This is the next integration step.
* catalogue_metadata_tests.rs (949 lines) is replayed. The ABI
  accepts raw manifest bytes. The oracle compares the original
  workspace fixture before hashing, eight fixed cases and one
  million generated inputs, including malformed TOML and UTF-8.
  The original test declarations and successful linked cases agree
  by name. This test credit leaves production discovery partial.
* archive_recipes.rs (137 lines) emits ordered SDK arguments, flag
  text and configuration fragments in K. Rust supplies bounded loans,
  owns the returned strings and interns the K token bytes.
  catalogue_recipe_runner_tests.rs (116 lines) remains replayed
  at rung 2, covering all three original cases.

## Lock projection verification

See oracle/projection-check.json for the lock-only revision. The
release library passed Lean with 2,545 approvals and 1,517 residual
checks. All 504 replay cases passed in optimized native, sanitized
native, Pilot and Wasm. All 12 linked SDK metadata tests passed.
The adapter detected 90 skipped calls and 24 changed replies, including
both interventions on at_catalogue_project_lock. Three of four seeded
mutations failed the check. The remaining guard is unreachable for
a validated package table. All three targeted faults were detected.
Nine rotated comparisons are in oracle/projection-pairs.json.

## Combined verification

The second audit confirmed archive_recipes.rs at rung 2. All 525
cases passed in optimized native, ASan/UBSan, Pilot and Wasm on
3214567e. Native Lean approved 2,614 sites with 1,533 residual checks.
Wasm approved 7,953 with 1,822 residual checks using the shared
bulk-memory wrapper and Apple clang 21. Linux Clang 18 was tested by
the auditor only. The original Rust pin is fa6a2bcc. All five
vendored files match snapshot 007.

The archive comparison matched 179 fixed cases and 5.4 million
generated calls. The continuation test streamed 4 GiB. Other checks
matched one million job values, one million lossy UTF-8 conversions,
one million Unix path lookups, 10,002 runner cases and 120 process
results. The loan tests and all five Rust harvest tests passed.

A clean export built the joined K with RUST_TREE set to a
nonexistent path. The full check ran with 523 cases from that export.
The standalone stages ran again from a second clean export after
adding two portable manifest tests. The K source hash, ABI inputs,
native comparisons and providers match. Both targeted reader changes
failed their intended tests in a disposable copy.

All 22 group tests, 12 opt-in SDK metadata tests and 13 exact-macos
library tests passed. One dependent test was ignored. Both stock
and linked exact-apple-tool runs exited 101 with 424 passed, 43
ignored and one failure. Both reported "Swift has 23066 lines,
ceiling 23000" at ratchets_tests.rs:119. The harness compares
failure names and suite counts. This gate still blocks rung 3.

The probe compared 2,048 batches and detected 89 of 89 disabled
forwards and 28 of 28 changed answers. This includes the shared
workspace reader. Five separate Rust archive substitutions failed.
The audit refresh rejected 457 of 466 mutations. With 80 carried
results the total is 535 refused and 11 equivalent. See
mutation-survivors.tsv for each reason. The final run validated
546 stored results and 38 targeted refusals. It did not re-seed
unchanged files. The two new shared reader faults are separate.

The repository command npm run check timed out at 60.09, 60.03
and 60.02 seconds during these passes. All four checks passed
separately, covering seven budget categories, 22 cap tests, issue
format and 2,475 references across 337 documents. Each commit's
evidence.json retains the relevant command outputs and exit codes.

The Apple join across 14 groups compiled 503 sources with 16,715
Lean approvals and 9,539 residual checks.

## Performance

Across nine alternating pairs the K workspace projection took
1.771 times as long as Rust (0.440–4.814). Including the framed
digest it took 1.710 times as long (0.900–6.826). Median peaks for
the latter were 2,932,736 bytes for K and 3,735,552 for Rust.
The linked archive took 2.790 times as long as optimized Rust
(1.139–4.515). Timings do not establish parity. The full discovery
comparison is open. See research.md, oracle/manifest-pairs.json and
oracle/pairs.json.

## Earlier measurements

For 96 paths the linked shared watch list took 3.40 times the
elapsed time of optimized Rust at the median of nine paired runs
(range 1.82–4.65). At 512 paths it took 8.41 times as long
(range 7.06–10.53). Median process peaks were 2.78 versus 2.55 MiB
and 2.94 versus 2.64 MiB respectively. The ID-only call was also
slower. See oracle/storage-pairs.json and research.md. Full discovery
has no paired result.

The earlier repaired archive benchmark took 2.233 times the elapsed time of
optimized Rust at the median of nine paired runs. Ratios ranged from
1.300 to 3.094. Median peak RSS was 3,293,184 bytes for K and
3,457,024 for Rust. The linked single-directory runner and downstream
recipe batch took 4.538 and 24.028 times as long as Rust. The raw
parser ratio was 0.592 and the linked Result ratio was 1.808. Only
Rust pays for constructing errors in the raw parser. Measurements
exclude Cargo, filesystem work and complete discovery. Parity is
unresolved. See research.md and oracle/pairs.json for the method,
uncertainty and raw data.
