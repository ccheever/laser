# Response to the independent vector audit

Run `bash check.sh` with the environment in the [README](README.md).
The compiler pin for this run starts with 2f0700f0. The reference is
Exact3 fa6a2bcc. The coordinator owns the follow-up verdict.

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
site with an early return and requires that the fault executed and the
missing call was detected. The trace is test-only.

## Remaining ownership

All three source rows stay partial at rung 3. Rust supplies lower_plan,
the region walk, cascade, theme lookup, arbitrary callbacks, diagnostics
and serde implementations. The concrete wire codec is K. The
[coverage inventory](coverage.csv) names the derived types and separates
four replayed test files from the partial and untouched ones.
