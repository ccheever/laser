# Apple catalogue inputs

The new K queue controls dispatch, completion and cancellation.
The published lock projection at 9103dc16d5 now supplies the bytes
hashed in locked_packages. All 663 package documents and the common
table match Rust. The 1,487-line discovery row remains partial at
rung 2. Cargo metadata decoding, discovery and part of the hash
ordering remain in Rust. Keep shipping Rust.

| Rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 2 | 2,103 | Two test files await direct replay. |
| 1 | 0 | 0 | |
| 2 | 5 | 1,912 | One complete, three partial, one replayed. |
| 3 | 0 | 0 | Adapter ownership and the Swift gate remain open. |
| 4 | 0 | 0 | Coordinator re-audit pending. |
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
  replay with the new host stream provider. catalogue_metadata_tests.rs
  (949 lines) needs direct projection replay with root_manifest.lsrk. Linked
  tests exercise the original callers. Neither entire file has K
  replay credit.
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

The full comparison in oracle/results.py passed in a new disposable
workspace. It waited for the lock-only SDK run to finish before
replacing that workspace. Both rows remain partial at rung 2.
The compiler was 3214567e. The original Rust pin was fa6a2bcc and
rustc reported 1.100.1. All five vendored files matched snapshot 007.

All 506 cases passed on optimized native, ASan/UBSan, Pilot and
Wasm. Lean approved 2,584 native sites with 1,528 residual checks.
After adding two queue assertions and rerunning all replay modes,
Wasm had 7,632 approvals and 1,806 residuals. The full Apple build
at 9103dc16d5 compiled 503 sources in 14 groups with 16,710 approvals
and 9,539 residuals. The earlier duplicate numeric definitions no
longer block this build.

The archive differential matched 179 fixed comparisons and 5.4
million generated calls. Other comparisons matched one million job
values, one million lossy UTF-8 conversions, one million Unix path
lookups, 10,002 runner cases and 120 process results. The loan
checks and all five Rust harvest tests passed.

All 22 group tests, 12 opt-in SDK metadata tests and 13 exact-macos
library tests passed. One dependent test was ignored. The linked
and unmodified exact-apple-tool libraries each passed 424 tests,
ignored 43 and failed one. Both library commands exited 101. The
same test at ratchets_tests.rs:119 reported "Swift has 23066 lines,
ceiling 23000" in both runs. Failure names and suite counts matched.
These were macOS library targets.

The probe compared 2,048 batches and detected 88 of 88 disabled
forwards and 27 of 27 changed answers. This includes queue creation,
dispatch, settlement and the lock projection. Five Rust archive
substitutions were detected separately. Two queue mutations initially
survived. New assertions reject excess issued counts and a serial
zero-job reply with the wrong entry. The final sweep rejected all
four queue changes and three of four projection changes. See the
validation invariant in mutation-survivors.tsv. All seven targeted
changes were rejected. The earlier 156 sampled and 29 targeted
measurements retain their own pins outside the live counts.

The repository command npm run check timed out at 60.01, 60.05
and 60.02 seconds. All four components passed separately, including
seven budget categories, 22 cap tests, issue format and 2,475
references in 337 LLP documents. The failures and individual
outputs are in evidence.json.

## Performance

The linked queue took 11.816 times as long as the optimized shipping
Rust runner for 50 entries sharing one directory (nine paired runs,
5.536–33.233). Median process peaks were 3,260,416 and 2,932,736
bytes. Each batch copies 2,550 dispatch records to rebuild arenas.
The lock projection alone took 0.979 times as long as optimized Rust
with moves and 0.721 times as long as the shipping clone path. Both
ranges crossed parity. The complete discovery comparison is open.
See research.md and oracle/{queue,projection}-pairs.json.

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
