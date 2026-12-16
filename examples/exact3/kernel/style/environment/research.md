# Environment and cell lengths

[observed] A first round of 1,510 stock examples gave 19 passes and

```text
FAIL test_ks_environment_640: pilot=Ok(0) arm1=test_ks_environment_640 0 0 arm2=test_ks_environment_640 0 0
```

Four negative radius cases exposed a missing policy. A scratch adapter
run reused the old archive and repeated the four mismatches. Rebuilding
with the corrected policy cleared them. A subsequent overlay replay of
3,628 cases distinguished all 26 skipped environment calls.

[observed] The initial 40-change sweeps rejected 35 changes in env and
29 in cells. Additional inputs cover the 256 wire kinds with indices on
both sides of the upper bound and both link states, invalid safe area
edges, signed zero, calc and comparison values. The second sweeps
rejected 40 and 39. The remaining bare-unit case is equivalent as
explained in mutation-survivors.tsv.

[observed] The first standalone run unexpectedly accepted a lower clamp.

```text
RuntimeError: laser test .../fault_narrow.lsrk --json returned 0
{"ok":true,"passed":48,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":4215.562}
```

The extreme values had the same saturated result. New cases include
both signs of 65,536, 65,537 and 33,554,430. The 3,804 stock vectors
now distinguish all 27 explicit changes. The standalone run passed
335 joined tests on all three native test arms and in Wasm. Stock
and integrated results matched for 153 style and 30 SVG tests. All
64 skipped bindings changed the result or failed their example.

[observed] Libm ceil and platform ceil agreed on the tested finite
operands. The separate generated-input test compares one million
combinations per entry. It runs with the optimized library. These
results leave the snapshot, publication, calculation and row ownership
gaps described in NOTES.md. The group remains partial.

## Comparison snapshot

[observed] The first 76 additional records checked spacing across
two cell sizes, enabled and disabled, before adding the constant
record and error text. The 3,881 stock records matched the overlay.
Skipping any of the eight cell bindings either changed the output
or stopped the example. All 53 focused tests passed on optimized
native, ASan with UBSan, Pilot and Node Wasm. The 40 sampled changes
to the comparison caller gave 31 refusals and nine equivalents
explained in mutation-survivors.tsv. All 23 unit changes failed.
The shared module has its own sweep table and sibling tests.

[scope] The call to Dimension::resolve belongs to style.rs. K
requests it for context-dependent variants. The adapter projects
the resolved enum, flattened nodes and numeric environment. No
Rust branch chooses sample bases, tests equality, rounds, decides
whether to retain a percentage or supplies the two sample values.
The global Arc interner still belongs to the calc work. Public
COLUMN, ROW and the three static error strings are projected from
the same K constants that the replay compares with stock Rust.

## Current-pin control

[observed] The inherited evidence used base 006, a different compiler
and a smaller set of modules. With the Linux lane environment, the
stock example reproduced all 3,881 records and the focused laser test
ran 53 tests on native O3, ASan/UBSan and Pilot. The standalone driver
uses the parent join and Cargo workspace, isolates the environment
overlay, and records the group workload on Linux as well as macOS.

[observed] The [initial nine pairs](oracle/initial-baseline.json)
matched on all seven answers and the checksum. The paired median
was +44.30% with a 3 MiB maximum process RSS for each binary. The
Rust control ranged from 41 to 99 ms, so the shared host does not
establish a performance ranking. This run predates snapshot copying.

[observed] On 4,732 examples the snapshot overlay matched Rust and
skipping any of 30 observed bindings changed the result or stopped the
example. The 851 new vectors include one nonfinite or signed boundary
in each position. The smaller replay ran 16 tests on all three builds.
K preflights the destination and copies values on replacement. Font
sizes are projected for validation. Rust still carries the family names,
external registration metadata and the public Vec across calls.

[observed] All 40 snapshot mutations were caught after adding probes
for dimensions above 255, invalid offsets and clear operations. The
first session sweep found a redundant initialization check. The
configuration read now has one guard. Name and diagnostic replay
compares the public bytes with the reference, including a strict
panic captured by an isolated process. The initial browser harness
ran other probes in that child. It failed the old vector comparison
until the subprocess branch ran first. All 4,796 existing vectors
are byte-identical after filtering only the added browser cases.

[observed] Browser substitution reuses the joined grid identifier
escape reader and calc number scanner. The K scanner preserves
strings, comments, hashes, at-keywords, dimensions, functions and
URLs. A byte stack closes implicit blocks at EOF. The 241 added
stock examples and a K short-storage check passed all three arms.

[observed] The reader scan uses the parent property table, the four
style mask words and the shared comparison dependency flags. It ran
80 additional oracle examples, including a grid carrying rem while a
percentage-only grid is present. The adapter matched 5,117 examples.
All 37 observed bindings changed the result or stopped the example
when skipped. GridTracks::reads_rem and comparison serialization
are calls to the external owners of those methods.

[observed] The 5,117-record run passed 97 three-arm and Wasm tests
and rejected 98 independent faults. Both Cargo overlays passed 153
style and 30 SVG tests. SVG did not invoke an environment binding.
Forma's vocabulary setup calls Env::default, so the additional Cargo
check requires a constructor trace and failing tests on bypass.

[observed] The new resolution and copy cases exercise all seven
font slots with absent entries, family bytes, registration IDs,
weights, styles and size words. The adapter now projects mutable
public fields on entry, including externally changed screen and
segment data. K selects the backing offset, checks input and output,
and publishes the complete copy. The offset is added before narrowing
to points. The all-ones binary32 payload is valid on admission. A
probe for that NaN exposed an untested equality boundary.

[observed] The final sampled sweeps tried 383 changes in ten files.
369 failed, 14 were equivalent and none timed out. The [raw
records](oracle/sweep-results.tsv) preserve the last run per file.
[Reasons](mutation-survivors.tsv) include the EOF cursor in browser
comments and the second range check on font reads. Earlier browser
runs exposed missing cases at token ends and a non-advancing cursor
when a fault forced every delimiter to start an identifier. A progress
guard and direct tests cover those paths. The randomized sweeps are
samples, separate from the required deterministic negatives.

## Release baseline after snapshot integration

[observed] The [nine pairs](baseline.json) use 7,000 warm-up calls
and 140,000 measured calls per process. Each batch produces the same
seven answer words and checksum 108296929400000. Stock Rust took a
median 49.02 ms, the second Rust process 41.33 ms and the integrated
adapter 148.66 ms. The median of paired percentage changes was
+232.21%. Maximum process RSS was 3 MiB for each. The timing includes
allocation of Rust-facing buffers, snapshot packing and copying,
synchronization and crossing the ABI. It does not isolate those costs.
The Rust control ranged from 39.40 to 97.82 ms. The shared host and a
small process footprint limit the precision of both comparisons.
