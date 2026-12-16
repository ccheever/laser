# Apple catalogue inputs

The archive audit found six wrong answers and a Rust-owned token
table. Commit 6740e2058b recorded the failing cases. Commit dc33dea6ee
moved token emission into K and replaced NUL separators with byte
lengths. The archive row returns to complete at rung 2. The total
across all seven files is unchanged. See AUDIT-RESPONSE.md for F1–F5.
Keep shipping Rust.

| Rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 2 | 2,103 | Two test files await catalogue providers. |
| 1 | 0 | 0 | |
| 2 | 5 | 1,912 | One complete, three partial, one replayed. |
| 3 | 0 | 0 | Adapter ownership and the Swift gate remain open. |
| 4 | 0 | 0 | Coordinator re-audit pending. |
| Total | 7 | 4,015 | See coverage.csv. |

## Changes and outstanding work

* catalogue_inputs.rs (1,487 lines, e5d4f86e4f and
  9251c36e23) uses sixteen additional providers. K builds the typed
  Cargo ranges, resolves package and dependency IDs, orders features,
  selects traversal edges and library files, checks coverage, captures
  file states and chooses settings and dispatcher options. Rust still
  decodes JSON, projects and emits canonical lockfile TOML, resolves
  tools and source locations, orders hash fields and owns the directory
  index and backing storage. Persistent job storage or borrowed lookup
  functions are needed across calls. See NOTES.md for each request.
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
* device_inputs_tests.rs (1,154 lines) needs the lead's raw stream
  decoder and device operations. catalogue_metadata_tests.rs (949
  lines) needs the lead's root_manifest_input projection. Linked
  tests exercise the original callers. Neither entire file has K
  replay credit.
* archive_recipes.rs (137 lines) emits ordered SDK arguments, flag
  text and configuration fragments in K. Rust supplies bounded loans,
  owns the returned strings and interns the K token bytes.
  catalogue_recipe_runner_tests.rs (116 lines) remains replayed
  at rung 2, covering all three original cases.

## Verification

The lane and laser --version selected 3214567e. The Rust checkout
was fa6a2bcc and rustc reported 1.100.1. All five vendored files
matched snapshot 007. The combined Apple build at 03cc742837 passed
across 386 sources and twelve groups, with 14,289 approvals and 8,053
residuals. The standalone library built without a Rust tree.

All 493 cases passed on optimized native, ASan/UBSan, Pilot and
Wasm. Lean approved 2,069 native sites with 1,281 residuals and
6,933 Wasm sites with 1,548 residuals. The archive differential
matched all 179 fixed comparisons and 5.4 million generated calls.
The physical 4 GiB name and package cases also matched. Other
comparisons matched one million job values, one million lossy UTF-8
conversions, one million Unix path lookups, 10,002 runner cases
and 120 process results. The loan checks and five Rust harvest
tests passed.

The live mutation sample rejected 40 of 40 per affected file and
all nine targeted changes. Each of the four faults that survived the
audit now fails exactly one test in a separate 493-case replay.
The 72 earlier sampled and 15 earlier targeted results retain their
original pins under historical. They are excluded from live counts.
All five archive API substitutions were detected, including the
control in which the adapter calls K before returning Rust's answer.

The clean-clone ./check.sh at 0c1dbd5926 exited 0. It passed all
22 group tests, 12
opt-in SDK metadata tests and 13 exact-macos library tests with one
ignored. The linked and unmodified exact-apple-tool library suites
each passed 424 tests, ignored 43 and failed one. The same test at
ratchets_tests.rs:119 reported "Swift has 23066 lines, ceiling 23000;
reduce its source" in both runs. Each library command exited 101.
The comparison gate requires a complete summary, matching failed
test names and matching suite counts. These were library targets.
No Linux run is claimed.

The linked probe matched 2,048 generated batches and caught all
70 disabled K calls through 58 assertion failures and 12 vector
differences. The five Rust return-value substitutions were run
separately on the same K library, then added to the default check.
The benchmark and physical large-input check were separate runs.
The unchanged-tree repeat produced both sweep files and nine new
targeted logs with the same inputs. See evidence.json for the
individual results and AUDIT-RESPONSE.md for the original failure.

The repository command npm run check timed out. Its output ended
with "Gate exceeded its 60-second budget" and "2 check(s) failed in
60.03s." All four commands passed separately, including seven budget
categories, 22 cap tests, issue format and 2,305 references in 337
LLP documents. See evidence.json for the outputs.

## Performance

The repaired archive benchmark took 2.233 times the elapsed time of
optimized Rust at the median of nine paired runs. Ratios ranged from
1.300 to 3.094. Median peak RSS was 3,293,184 bytes for K and
3,457,024 for Rust. The linked single-directory runner and downstream
recipe batch took 4.538 and 24.028 times as long as Rust. The raw
parser ratio was 0.592 and the linked Result ratio was 1.808. Only
Rust pays for constructing errors in the raw parser. Measurements
exclude Cargo, filesystem work and complete discovery. Parity is
unresolved. See research.md and oracle/pairs.json for the method,
uncertainty and raw data.
