# Independent TOML audit, second response

[Coverage](coverage.csv) tracks Exact3's uses of toml 1.2.3+spec-1.1.0.
[The report](REPORT.md) gives the verified counts and the remaining Rust
work. [The evidence](evidence.json) records the commands and source hashes.

## Findings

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

## Earlier audit

The earlier fixes remain covered by the conversion-order regression,
the committed 783-file corpus with its license, scratch-only evidence,
the month, time, key, quoting and multiline boundaries, and both lookup
orders. Direct comparisons cover calendar fields and byte spans.
The tree index and performance measurements are described in
[research.md](research.md). The checked-multiplication reproducer and
its subsequent resolution are in [BLOCKERS.md](BLOCKERS.md).

## Additional mutation sampling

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
