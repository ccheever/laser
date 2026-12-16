# Apple catalogue inputs

The three affected Rust rows use all 21 interfaces in STEER.md. None
qualified for promotion. Keep shipping Rust. The work stays in the
experimental group and its private Rust overlay.

| Rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 2 | 2,103 | Two test files await catalogue providers. |
| 1 | 0 | 0 | |
| 2 | 5 | 1,912 | One complete, three partial, one replayed. |
| 3 | 0 | 0 | Adapter ownership and the Swift gate remain open. |
| 4 | 0 | 0 | Independent review excluded by the lane. |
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
* archive_recipes.rs (137 lines) remains complete at rung 2.
  catalogue_recipe_runner_tests.rs (116 lines) remains replayed
  at rung 2, covering all three original cases.

## Verification

The three commits passed 477, 480 and 482 cases per target and
caught 56, 61 and 68 disabled calls respectively. A follow-up moved
the remaining lockfile identity index to K. I stopped the first
driver for that change. Its group process passed 22 tests. Two
subsequent checks stopped on surviving mutations. New cases force
settings allocation failure and reject an invalid Cargo node ID.
The final run uses the full suite.

The lane environment and laser --version both selected 3214567e,
the Update 7 compiler. The COMPILER.md header lists dc92ac9b. The
evidence records the executable that ran. Each replay names one
generated test file and checks process success and the exact count.

The final 484 cases passed on optimized native, ASan/UBSan, Pilot
and Wasm. Lean approved 2,031 native sites with 1,272 residuals and
5,599 Wasm sites with 1,293 residuals. The 386-source combined
build at 03cc742837 passed all twelve groups, with 14,251 approvals
and 8,044 residuals. The native differential matched a million job
values, a million lossy UTF-8 conversions, a million Unix path
lookups, 10,002 runner cases and 120 process cases. Loan checks passed.

All twelve samples on the edited K files were rejected. The recorded
group sweep rejected 78 of 80 with the two equivalent changes explained
in mutation-survivors.tsv. The 17 targeted changes remain rejected.
Unchanged files retain the original compiler and measurement hashes.

Five Rust reference tests, 22 linked group tests and all 12 opt-in
SDK metadata cases passed. The exact-macos library passed 13 with one
ignored. The exact-apple-tool library passed 424 with 43 ignored and
one failure. Its only failure matched the unmodified Rust control at
ratchets_tests.rs:119, "Swift has 23066 lines, ceiling 23000; reduce
its source". These were library targets. Rung 3 remains open.

The final ./check.sh exited 1. After the library run, the separate
adapter probe failed with E0063. Two synthetic graph rows lacked the
new identity field. I gave both the missing-ID sentinel and reran the
probe on the same private overlay. It passed the original vectors and
2,048 generated batches. Disabling each of 68 K calls in turn caused
56 assertion failures and 12 vector differences. The shared records,
production code and original Rust assertions were unchanged by the fix.

Both npm run check attempts exceeded the 60-second budget. The last
reported "4 check(s) failed in 60.02s." All four commands passed
separately, including seven budget categories, 22 cap tests, issue
format and 2,305 references in 337 LLP documents. See evidence.json
for the outputs, pins, commands, coverage and build order.

## Performance

Nine alternating pairs per workload on a shared host showed median
K/Rust elapsed-time ratios of 0.647 for the raw job parser, 1.862
for the linked Result API, 7.783 for the single-directory runner and
15.596 for the recipe batch. The runner comparison now borrows the
same prebuilt arguments on both sides. Its ratios ranged from 4.991
to 15.956 with median peak RSS of 3,227,648 bytes for K and 2,949,120
for Rust. The recipe batch ranged from 11.804 to 33.513 with 3,604,480
and 2,981,888 bytes respectively. The raw parser charges only Rust
for constructing errors. These timings exclude Cargo, filesystem
operations and complete discovery. Parity remains unresolved. See
research.md and oracle/pairs.json for methodology and raw data.
The lane excludes reviewers and remote commands. Astra, Fable and
Neon seats remain open.
