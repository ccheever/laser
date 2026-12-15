# TOML audit response for compiler update 6

The independent check reproduced the previous results on Linux and
found no mismatch on its additional 1,250,000 documents. Its accepted
lookup mutation and its coverage correction are addressed below.
[Report](REPORT.md) lists the remaining Rust responsibilities and
[evidence](evidence.json) records the current check on macOS arm64.

## F1. Table conversion and the adapter

`toml::Table::from_str` is **partial at rung 3**. K builds the sorted
index and supplies numeric payloads and errors. Rust serde still builds
the owned BTreeMap and Vec values required by the Rust API.

Previously, the bridge formatted each number in Rust and the visitor
parsed that string again. [The scratch overlay](oracle/adapter/run.py)
now carries the K payload in DeInteger and DeFloat. For document
numbers the accessors return the i64 or f64 bits directly. Only values
created by the standalone Rust literal path have no K payload. K renders
the text for the string accessors separately. The
[numeric_payloads test](oracle/adapter/bridge.rs) empties those strings
and confirms conversion still works for i64 limits, a subnormal, negative
zero and NaN. The adapter also uses K's diagnostic context writer. Rust
retains the final message and key-path assembly. Skipping either new K
call fails the two-package test suite.

## F2. Lookup beyond eight levels

With the reviewer's `N3-get-depth` change, the old three-arm reader
replay passed all 216 tests. [The Rust inputs](oracle/cases.rs) now
include ascending, zero-padded tables of 255 and 256 keys and the
reviewer's unpadded `k0=0` through `k299=299` document. An AVL tree with
eight levels holds at most 255 keys. The first table succeeds under the
mutant. Both larger tables fail to find a key. The mutant also failed
the native comparison at `edge216` on the 256-key table. The unmodified
reader matched Rust for all keys in both modes.

[The K replay](oracle/replay.lsrk) follows every Rust key through
`base_toml_get`, compares the node and spans and checks sorted links.
The replay has 301 event slots, enough for the root and all 300 values.
Enlarging the event buffer initially exhausted the Wasm debug stack.
Matching each lookup array to the event count fixed that test-harness
failure. Production storage and the 48-step limit are unchanged.
The permanent [seed list](oracle/mutations.tsv) includes the exact
eight-step substitution.

## F3. Publication and consumer verification

[Snapshot 007](../snapshot/007/INDEX.md) publishes the fixed reader and
position module. Consumers migrating from 006 must use **16 words per
event** in both allocation and indexing. All non-TOML sources remain
byte-identical to 006. The refresh tests retained all 154 old signatures.
The check compares the two published files with the tested implementation
when the snapshot is present. The three vendor modules match 007.

I ran a [focused test](oracle/audit6/governs.lsrk) in a scratch copy
of `cli/governs`. I appended it to the output of the consumer's
`oracle/join.py` and ran `laser test` with JSON output. The
[two results](oracle/audit6/governs.json) identify the reader bytes for
each run. The test calls `gv_toml` with `lazy: false`. For
`a=1e999\na.b=1` the assertion requires a zero result, error 2, and
`cannot extend value of type float with a dotted key` at the byte view in
`t[18]`. It failed on native, sanitizer and Pilot with the consumer's
vendored reader. Replacing only that reader with 007 passed all three.
The consumer checkout remains untouched. Its owner still needs to adopt
007. The [matching formatter](diagnostic.lsrk) is in this crate.

## F4. Scope and evidence

The lane brief calls for one row per external API used in Exact3.
[Coverage](coverage.csv) lists 42 APIs and one packaged test group.
No Exact3 Rust source file is counted here. The previous evidence is
superseded by the clean run on compiler `335a4d45`.

## Mutation sampling

The [reader and diagnostic samples](oracle/audit6/) use compiler
`335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`, seed 1, 40 trials per file
and the updated shared document replay. Each used
`kmutate FILE.lsrk --root . --run 'python3 -B oracle/recheck.py --wasm reader' --timeout 100`.
The two samples produced 74 nonzero exits, two timeouts and four initial
passes. The timeouts changed scalar scanning and parent traversal.
They receive no refusal credit. The redundant conflict branch and
discarded calendar flag are explained in
[mutation-survivors.tsv](mutation-survivors.tsv). The other two passes
led to six more generated inputs. They cover quote boundaries in header
recovery and the difference between a missing inline comma and a missing
key. Both mutations failed the new Wasm tests and are now named seeds.

The [other five file samples](oracle/audit4/) remain on compiler
`9d7587d8ff26367b49c573e7b913cfbdd79e2d64` per the update 6 instructions.
Their implementation and replay groups were unchanged in this update.
The separate named runtime suite runs in full on the current compiler.

## Historical findings on 9d7587d8

The following is the previous response. Its snapshot, adapter and test counts apply to that earlier revision.

### Findings

1. **Incorrect numeric type in a refusal.** Commit `7dc43a80e` added the
   inputs to [the Rust generator](oracle/cases.rs) before the reader changed.
   The unchanged reader passed 214 tests and failed `test_bt_783` (815) and
   `test_bt_791` (115) on native, sanitizer and Pilot. Tag 15 defers numeric
   conversion. Its word 7 records float overflow (17) or integer failure
   (18). Both paths into `bt_extension` now pass that word. For
   `a=1e999\na.b=1` the message is
   `cannot extend value of type float with a dotted key` at 8..9.
   The header `a=1e999\n[a.b]` gives the same text at 9..10.
   Replay includes both, negative overflow with an array header, inline
   extension, the first overflowing decimal in the review, integer errors,
   finite controls and duplicate keys. Both K readers and both Rust adapter
   entry points are checked.
2. **Offline adapter lock.** The audit host lacked anstyle-wincon 3.0.12.
   [The adapter lock](oracle/adapter/Cargo.lock) uses 3.0.11 with the
   registry checksum. This matches the audit's successful offline
   resolution. Both manifests still use `--offline --locked` and the
   reference checkout is unchanged. The combined run used a fresh local
   clone on macOS. A Linux run remains for the independent audit.
3. **Missing dependence on numeric extension.** The named mutations
   `n5-ext-late` and `ext-float` remove the integer and float cases
   separately. Both fail two replay batches. [The comparison](oracle/compare.rs)
   now adds a million documents with numeric values, equivalent or distinct
   keys, header and inline paths, whitespace, comments and line endings.
   It checks both traversal orders, the complete diagnostic, message,
   span and line/column for errors with spans.
4. **Unchecked guards.** `test_map_boolean_limit` accepts 1 and refuses 2,
   preserving the last accepted node. `test_projection_schema_limit`
   projects the empty map under schema 12 into exactly ten words and
   refuses 13. The native maps and schema programs call the same boundaries.
   `n12-map-bool` and `n13-schema-bound` now fail their respective tests.
   The latter attempts an out-of-range descriptor read. For `n4-ext-aot`,
   both call paths handle tag 6 by selecting the last table first. The dead
   branch was deleted. Replay retains `[[t.a]]\n[t]\na.b=1`.
5. **Timeout attribution.** The 90-second inner timeout could make
   kmutate report an incorrect refusal. [The replay](oracle/recheck.py)
   delegates process-group handling and timing to kmutate inside its copy.
   A standalone run allows 480 seconds per command. The named suite
   requires a failing runtime test in the Laser JSON. A timeout, a build
   error or a passing mutant fails that suite. The malformed-header
   recovery loop behind `r6-recover-break` now uses the existing key-width
   scanner on a known atom. This consumes at least one byte in the original
   program. Historical runs stopped by a deadline give no refusal credit.
6. **Thin integration evidence.** [The adapter](oracle/adapter/bridge.rs)
   checks both Table and Value errors on 952 UTF-8 refusals captured
   before installing the overlay. It compares messages, ranges and display.
   It separately checks numeric conflicts, conversion ordering and valid
   nested values. Each forced bypass runs the full two-package suite.
   Disabling the parse hook or sorted K entry fails 10 tests each,
   either position bypass fails 7, and skipping K diagnostic text fails 3.
   `SKIP_K=base_toml_position` also fails the direct comparison.
   The Rust adapter retains serde visitors, owned collections, numeric
   reboxing and the outer Error formatter. The independent comparison
   tests the K table, number bits, order, positions and formatting directly.
7. **Missing records and stale snapshot references.** [BLOCKERS.md](BLOCKERS.md)
   and [REPORT.md](REPORT.md) now travel with the crate. The three vendor
   files matched snapshot 006 byte for byte before any edits. The earlier
   TOML reader published in 006 has no `bt_extension` or diagnostic module.
   This correction affects the local 16-word reader only. No published
   files changed and no snapshot was issued.

### Earlier audit

The earlier fixes remain covered by the conversion-order regression,
the committed 783-file corpus with its license, scratch-only evidence,
the month, time, key, quoting and multiline boundaries, and both lookup
orders. Direct comparisons cover calendar fields and byte spans.
The tree index and performance measurements are described in
[research.md](research.md). The checked-multiplication reproducer and
its subsequent resolution are in [BLOCKERS.md](BLOCKERS.md).

### Additional mutation sampling

[The seven raw samples](oracle/audit4/) use kmutate seed 1, 40 changes
per implementation. The command joined the K sources and committed
vectors in each copy. The reader sample preceded the equivalent
header-recovery simplification. The map sample preceded the last two
map tests. The named suite checks the final implementation and tests.

| File | Replay group | Nonzero exit | Timeout | Passed initially |
|---|---|---:|---:|---:|
| reader | reader | 37 | 0 | 3 |
| diagnostic | reader | 40 | 0 | 0 |
| position | position | 40 | 0 | 0 |
| projection | project | 37 | 2 | 1 |
| map | map | 27 | 1 | 12 |
| render | render | 38 | 1 | 1 |
| encode | encode | 37 | 0 | 3 |

For the first three files use `kmutate FILE.lsrk --root . --run 'python3 -B oracle/recheck.py GROUP' --timeout 600`.
The remaining four use `python3 -B oracle/recheck.py --wasm GROUP`
with the outer kmutate timeout set to 75 seconds. Their unmutated
Wasm builds and tests took 4 to 7 seconds. Preliminary three-arm trials
of map and render were stopped after loop mutations stalled. Only
the completed samples are counted here. A nonzero exit can include a
compilation failure. The separate named suite requires runtime failures.

Four trials timed out. One makes the map ancestor loop condition always
true, two prevent projection from finishing a binary search or exiting
at the root, and one forces the renderer to descend into a missing child.
These are inconclusive timings. They are excluded from refusal counts.

Nine of the 20 passes are equivalent for reasons in
[mutation-survivors.tsv](mutation-survivors.tsv). The other eleven
occurred in map. The last eleven entries of [map.tsv](oracle/map.tsv)
repeat those changes. `test_map_constructor_words` checks string extent,
unsupported kind, table and boolean payloads, and ordinal access to a
table. `test_map_parent_bounds` checks alignment, exact and short windows,
empty and array parents, and appending to a parsed array of tables.
All eleven changes failed runtime replay in a separate Wasm retest.
