# Response to the second vector audit

The second audit (`AUDIT.md`, revision 03cc7428, compiler 335a4d45) gave
vector VERIFIED WITH GAPS. The check now runs on compiler update 7
(3214567e); [evidence.json](evidence.json) records the run.

## F1. Wire inputs of 2^32 bytes and more

`decode_runtime` and `validate_runtime_wire` returned `OverflowTrap`
from the bindings on 2^32 bytes. Rust's first check refuses any input
over 65,536 bytes, and K makes the same check first. The adapter now
hands K at most 65,537 bytes, so K decides every longer input with
"vector wire exceeds 64 KiB budget", whatever its length.
`port_contract::four_gib` compares both entry points on 65,536, 65,537,
2^32-1, 2^32 and 2^32+1 zero bytes with the stock crate's answers, from
the same run. The `record.rs` row says so, and that `encode` of a record
whose wire form reaches 2^32 bytes still traps in the binding.

## F2. Unguarded wire limits

| Mutation | Vectors |
|---|---|
| `n_depth` (`record.lsrk`, depth 8) | chains of 7, 8 and 9 nested groups: accepted, accepted, refused |
| `n_wire_max` (`record.lsrk`, 65,536 bytes) | a valid record padded to 65,535, 65,536 and 65,537 bytes: trailing bytes, trailing bytes, budget |

Both are named mutations in `oracle/mutations.tsv` and fail the wire
replay. `kmutate` then ran on every fault of `record.lsrk`; see
[oracle/kmutate.tsv](oracle/kmutate.tsv) and
[mutation-survivors.tsv](mutation-survivors.tsv).

## F3. Sites caught only by the supplemental probe

The five sites now fail `lower::port_contract::*` tests, which compare
the overlay's answers with the stock crate's answers from the same run
(`oracle/regressions.rs`, `check contracts`), and with `f64::to_string`
for the public numbers. `vector_decode_runtime`, `vector_geometry_text`,
`vector_template`, `vector_template_error` and `vector_length` return a
wrong value of the right type when bypassed, not an ABI error.
`supplemental_only_sites` in the evidence is empty and the verifier
prints "28 adapter bypasses failed tests, 0 required supplemental tests".

## Other items

- Vendored base and libm files equal snapshot 007, the newest, checked by
  content in `oracle/snapshot.py`.
- Adapter output buffers that double (`template`, `path_data`,
  `transform`, `shape`) stop at `u32::MAX` with a named panic.
- `check.sh` names no lane or absolute path and takes its tools and trees
  from the environment.

# Response to the first vector audit

Run `bash check.sh` as described in the [README](README.md).
The current check uses compiler update 5 and Exact3 fa6a2bcc.
[evidence.json](evidence.json) records both pins.

## F1. Require a failing test for each bypass

The old verifier accepted a missing trace after an early return.
The new verifier records all tests that reached each site during a
successful run. It reruns them individually with the skip enabled.
A witness must execute the fault, fail by name in the Rust test harness,
produce a failed test summary and exit unsuccessfully. Missing calls in
the unmodified run still fail the manifest check. If all reached tests
pass with the skip, the check stops with `UNDETECTED BYPASS`.

I reproduced the size-only test passing with the audited zero return.
Running the new verifier with only that old witness failed at
`vector_length@lower.rs-904` with `UNDETECTED BYPASS`. The added
`lower::port_probe::compare_line_coordinates` uses 1.25px, −2.5, 37
and 8.75px. It compares the entire lowered geometry with the original
Rust geometry. The site is now `vector_length@lower.rs-915` because
of the region adapter.

## F2. Separate original and supplemental tests

The verifier tries original witnesses first. For every site,
`rungs.3.bypass_faults` in [the evidence](evidence.json) records the
failed test, origin and exit status. The full list of sites that need
a supplemental comparison is in `supplemental_only_sites`. Only
`original_passed` counts original tests alone. The probes compare
answers against the pinned Rust code. They do not change any original
test file or extend what those original tests assert.

All 23 skips produced a named failure and exit 101. Original tests
caught 19. The additional comparisons caught the runtime decoder,
template success and error, and the SVG line conversion. In particular
the line test passed normally and failed on the zero return. The clean
runs passed 33 original crate tests, two supplemental comparisons and
17 dependent tests. The two platform-dependent tests remain ignored.

## F3. Check the segment limit

`segment_count` uses the result of Rust `try_encode` on paths of
65,534 through 65,537 close segments. Replay checks the two-byte count
for successes and the encoder diagnostic for failures. A second replay
checks the full writer refusal at 65,536. The probe compares the public
encoder on 65,535, 65,536 and 65,537. The named fault
`b7_segment_cap` accepts one extra segment and must fail replay.

The sampler also found three missing encoder checks. Private tests
compare close verb 3 with invalid verb 4 and a missing verb, ASCII
127 with an isolated continuation byte 128, and the last two u32
sizes with the first unrepresentable size. The last test calls the
same final size check as the writer without allocating 4 GiB. These
are `verb-tag`, `label-utf8` and `encoded-size` in the named suite.
Repeating the sample rejected all 12 wire mutations.

## F4. Refresh the SVG dependency

The selected SVG, color and numeric files match the merged svg-parse
tree at 49a000de2. The join flattens dependencies and renames the color
types file. The local predicates are glue. Arc conversion shares the
vendored trigonometry. The checks cover transforms, geometry, paths
and generated numeric inputs. The tie rule is fixed across hosts.
Only Linux x86-64 was available for measurement.

## Further work on partial rows

K selects and writes region refusal reasons. The harness compiles
inputs from five argument tests and the three folding budget cases.
It captures plan and bake results as well as the region choices.
The loop and when mutations must fail replay. Rust still supplies
operands and walks the plan.

## Current mutation sample

The [file-by-file sampler](oracle/kmutate.tsv) tried 140 faults across
14 files. It refused 135 with zero timeouts. The 5 surviving changes
have [equivalence explanations](mutation-survivors.tsv). The sample
spanned compiler updates 4 and 5. The full check, including the named
faults and Rust comparison, ran on update 5.

# Earlier audit

The following describes the earlier fixes and measurements.
The F1 and F2 checks above supersede the old skip checks.

## V1. Variable Swift guard search

`vector_contains` uses `base_compare` on a bounded slice. It no longer
uses a variable needle with `eq_at`. The replay checks missing and present
guards. The native check also tests the pinned Swift source and removes
each required guard in turn. The named `swift` mutation must fail.

## V2. Wrapped dynamic row count

The private plan test in `oracle/replay.lsrk` exercises 65,536 with both
values of the prior refusal flag and verifies the slot remains unchanged.
The existing checks include the 65,535 boundary. The `v_wrap` mutation
masks the count to 16 bits before checking the limit and must fail replay.

## V3. Width and miter boundaries

`oracle/vectors.rs` harvests Rust wire results for −1, a negative
subnormal, signed zeros, 64 and its successor for width. Miter cases
include 1, both adjacent floats, 10 and its successor. Replay compares
the refusal selected by Rust as well as valid records. The named
`v_boundary` and `v_drop_neg_width` mutations must each fail a K test.
The dropped UTF-8 check in `v_drop_fail` has a second rejection path
through the empty range. See [mutation-survivors.tsv](mutation-survivors.tsv).

The separate sampler covered 14 local implementation and data files.
It seeded 141 faults, with 134 refusals and seven equivalent survivors.
The combined shape and transform run includes the storage capacity test.
See [oracle/kmutate.tsv](oracle/kmutate.tsv).

## V4. Generated inputs

`oracle/check.rs` compares one million wire cases, including truncation,
tag changes, invalid UTF-8, excess bytes and canonical re-encoding.
The original 7,168 dash checks still run. `oracle/grammar.rs` adds a
million inputs each for aspect, length, viewBox, dashes, transform,
path data and template. It compares private readers extracted from the
pinned module, SVG parsing, template bytes and public errors.
The generator uses fixed seeds. See [evidence.json](evidence.json) for
counts. Sampling does not establish equivalence on all inputs.

## V5. Clean build time

`oracle/plans.sh` builds the three libraries the plan harness uses with
the dev profile and obtains paths from Cargo artifact messages. This
removes the release build of the lowering test executable and its engine
dependencies from reference harvesting. The overlay still runs the full
crate and dependent suites, including the original lowering tests.
Test dependencies use optimization level zero. Both modes use locked
offline Cargo. On Linux x86-64 the full archive check took 5 min 58.494 s with an
empty Cargo target and the lane compiler cache available. It ran 2,744
vectors, 255 tests per native arm and in Wasm, 34 crate tests including
the supplemental probe, 17 dependent tests and 45 named mutations. The
two existing ignored tests require macOS CoreGraphics and the app driver.

## V6. Adapter bypass

The same supplemental probe runs against the original readers and inside
the overlay. It exercises valid and invalid string lengths and templates,
both fill rules, wire decoding and encoding failure. The original test
files stay unchanged. `oracle/trace.py` requires successful calls at all
22 sites listed in `oracle/entries.txt`, including both callers of
`vector_length` and the template entry. It reruns a real test for each
site with an early return and now requires a failing test as described in F1. The trace is test-only.

## Remaining ownership

All three source rows stay partial at rung 3. Rust supplies lower_plan,
the region walk, cascade, theme lookup, arbitrary callbacks, diagnostics
and serde implementations. The concrete wire codec is K. The
[coverage inventory](coverage.csv) names the derived types and separates
four replayed test files from the partial and untouched ones.
