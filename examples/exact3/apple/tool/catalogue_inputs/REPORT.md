# Apple catalogue inputs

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
* catalogue_recipe_runner.rs (106 lines, 017af11a0b) uses K entries,
  operation 19, reply checks, verification decisions and ordered totals.
  Rust holds the scoped callback, threads, argument vectors and opaque
  results. The shared protocol rejects zero jobs. The original serial
  runner can invoke the callback with zero. The adapter preserves
  that case outside the protocol.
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
native, Pilot and Wasm. SDK metadata tests are tracked separately below with the combined check.
The adapter detected 90 skipped calls and 24 changed replies, including
both interventions on at_catalogue_project_lock. Three of four seeded
mutations failed the check. The remaining guard is unreachable for
a validated package table. All three targeted faults were detected.
Nine rotated comparisons are in oracle/projection-pairs.json.

## Earlier verification at aa4e82d684

The lane and laser --version selected 3214567e. The Rust checkout
was fa6a2bcc and rustc reported 1.100.1. All five vendored files
matched snapshot 007. The full Apple join at aa4e82d684 failed
with LSR0102 for NumDecimal, NumWidth and numeric functions duplicated
between the core_plan and canvas vendors. The duplicates persisted
without this group. The 12-group join excluding canvas compiled 409
sources with 14,780 Lean approvals and 8,309 residuals.

All 501 cases passed on optimized native, ASan/UBSan, Pilot and
Wasm. Lean approved 2,203 native sites with 1,332 residuals and
7,169 Wasm sites with 1,600 residuals. The archive differential
matched all 179 fixed comparisons and 5.4 million generated calls.
The earlier archive audit separately checked physical 4 GiB cases. Other
comparisons matched one million job values, one million lossy UTF-8
conversions, one million Unix path lookups, 10,002 runner cases
and 120 process results. The loan checks and five Rust harvest
tests passed.

The edited files were watch.lsrk and storage.lsrk. Seven of eight
seeded changes failed. The eighth removed a check on a locally
constructed span in an append-only arena. Its invariant is recorded
in mutation-survivors.tsv. All five targeted changes failed. The
148 earlier sampled and 24 targeted cases retain their original pins
under historical and are excluded from the new counts.

The initial ./check.sh exited 1. The linked library had a second
failure in catalogue_private_publication_cannot_be_found_by_its_key
with "invalid input loan". A default job held no wrapper slot. The
adapter now initializes the empty wrapper and a 32-byte zero digest
through K. The original private-publication test passed on its own,
and the probe covers both default slots.

The full ./check.sh rerun exited 0 in a fresh Rust workspace. It passed
22 group tests, 12 opt-in SDK metadata tests and 13 exact-macos
library tests with one ignored. The linked and unmodified
exact-apple-tool library suites
each passed 424 tests, ignored 43 and failed one. The same test at
ratchets_tests.rs:119 reported "Swift has 23066 lines, ceiling 23000;
reduce its source" in both runs. Each library command exited 101.
The comparison gate requires a complete summary, matching failed
test names and matching suite counts. These were library targets.
No Linux run is claimed.

The linked probe matched 2,048 generated batches and caught all
89 disabled K calls through 77 assertion failures and 12 vector
differences. All 23 replacements of a returned answer in the two
edited K modules failed. The five archive substitutions were checked
separately. The independent timings use the same library.

The repository command npm run check timed out. Its output ended
with "Gate exceeded its 60-second budget" and "4 check(s) failed in
60.10s." A retry reached reference validation and timed out at
60.23 seconds. After the default-input fix the aggregate command
again timed out during reference validation at 60.01 seconds.
All four commands passed separately, including seven budget
categories, 22 cap tests, issue format and 2,371 references in 337
LLP documents. See evidence.json for the outputs.

## Performance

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
