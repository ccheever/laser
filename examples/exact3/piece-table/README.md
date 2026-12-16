# Source ceilings in Laser K

Experimental port of exact-piece-table at fa6a2bcc. The shipping crate remains the oracle.
The table maps public items to their implementation. See coverage.csv for implementation status.
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) records the audit findings and regression checks.
[Update 7](research.md#update-7) describes the current implementation and tests.

| Rust item | K counterpart | Ownership and result |
|---|---|---|
| is_counted | pt_counted | Borrows a UTF-8 file name and returns its classification |
| source_lines | pt_lines | Owns the lexical state for the call and returns a u64 count |
| ceiling(Table) | pt_typed, pt_total | Reads one typed table and returns an optional total or an error |
| validate, ceilings | pt_validate, pt_ceilings | Parse and validate all rows, publish sorted limits only on success |
| transition | pt_transition | Reads new then old tables and returns the first error |
| revision_transition, revision_transition_retiring | pt_revision, pt_retiring | Read old then new, own row storage and ordered checks, take a message and optional retired set |
| Revision, checked_ceilings, failures, source_owner | PtRevision, checked rows, failure stream, pt_owner | K owns the new index, longest prefix lookup and ordered failures through the query batch |

## Boundary

The source calls are `pt_counted` and `pt_lines`. The scalar comparison
uses `pt_is_blank`. The text entry `pt_run` takes
one operation (0 ceiling, 1 validate, 2 ceilings, 3 transition, 4 revision),
borrowed byte strings and five exclusive slices for nodes, pooled text,
TOML events, decoded bytes and output. K checks UTF-8, suballocates the first two slices and owns their cursors
for the call. It uses 16 u64 words per node and u32 byte offsets. The host
owns backing storage, chooses capacities, discards scratch after the call and
publishes only the returned prefix. All ones requests a retry with more space.
Otherwise the low 32 bits give the length and bit 32 marks a diagnostic.
A trap discards unpublished work with unknown charge. See LLP 0041.

Reserve 16 u32 words per TOML event. A conservative bound is 16 times
the larger document length plus 32 words. Decoded bytes need space for
the larger document. The second parse reuses both buffers after K copies
keys and string values into the persistent pool.

Limits are sorted NUL-terminated path and decimal pairs. Operation 4 accepts
NUL-separated retired paths and queries, and emits failures, checked limits
and owner answers separated by byte 1. Byte 1 means no owner in the final
section. Inside a path, bytes 0, 1 and 2 become byte 2 followed by the corresponding
ASCII digit. The Rust adapter keeps the original request for later owner queries and reruns the K
batch. For an existing toml::Table, `pt_typed` receives four u64 words per
value. They hold the parent ordinal (zero for the implicit root), key span,
variant tag and payload. Strings use a length in the upper 32 bits and
an offset in the lower 32 bits. Integers retain all 64 bits. The host
traverses the supplied types. K links children, validates the row and
computes the result through the same `pt_row` used for text. The native
generator checks both paths on one million tables.

The adapter checks each input length against the u32 ABI. For parsed
text the initial scratch estimate is capped at 65,536 units. A short
buffer causes a retry. Nodes, events and output grow up to the last
representable slice. Each event still needs 16 words.
It checks for the raw no-owner byte before decoding an escaped path. K parses
text itself. The public API returns no floating point values. For TOML
metadata, NaNs compare unequal and signed zeros compare equal as in Rust. Calendar
growth reasons use the TOML spelling that Rust converts to a string.
For typed calendars the date occupies the high 32 bits of the tag word.
The time and fractional words occupy the payload, in snapshot 007 format.
For parser errors K uses the shared diagnostic formatter. It finds the
row from the last complete marker before the error and the first marker
at or after the error. Unicode trimming and quote removal follow the
original text, including an empty path or trailing comment.

## Index construction

K uses a stable bottom-up merge for path keys and growth pairs. Each
node lends one link to the index. Equal keys mark later entries, allowing
validation to report the same first error in input order as Rust. Sorting
uses O(n log n) comparisons per list and O(1) extra space beyond those
nodes. String comparisons also depend on their common prefix. Growth
retention still sees the original sequence. Single path lookups currently
walk the sorted list. The bound for index construction does not apply to
a batch of repeated lookups or revision owner queries.

The release harness compares complete maps with Rust on 20,000 and
100,000 permuted paths and 20,000 distinct growths. A final repeated
growth must return the same error on both sides.

## Reproduction

Set `LASER`, `LASER_LEAN_CHECK`, `K_PIN` (or `LASER_PIN`) and
`RUSTUP_TOOLCHAIN` from the pinned environment. Set `RUST_TREE` to the
Exact3 checkout or use `EXACT3_BASE`. For an archive without Git metadata,
supply `EXACT3_PIN`. Use private `CARGO_TARGET_DIR` and `LASER_CACHE_DIR`
directories. The check needs Rust 1.100.1, an offline Cargo cache, Bash,
Python 3.9+, Node, LLVM and a native linker. On macOS it uses the active
SDK via xcrun. Run from this directory.

```bash
bash check.sh
bash check.sh bench
```

The check matches the files in both vendor/base and vendor/toml against the published
snapshots under `../base/snapshot` and requires a byte match to the newest
snapshot, currently 007. The check rebuilds the Rust reference and compares every harvested call
with `oracle/vectors`. It runs the joined K tests in three native arms
and WebAssembly, verifies both targets with Lean, tests seeded faults,
and writes fresh evidence including the integration exit status to
`$CARGO_TARGET_DIR/tmp/piece-table/evidence.json`. The committed copy is a
snapshot. The check leaves the source tree unchanged.
The K-only replay uses `bash oracle/fault.sh`. For a changed module,
run the focused replay before the full replay. For example,

```bash
kmutate rows.lsrk --root . --fast 'bash oracle/fault.sh rows' \
    --run 'bash oracle/fault.sh' --max 40 --jobs 2 --timeout 80
```

`oracle/round4/inputs.json` lists the input hashes, compiler pin and
commands. The check verifies those and the original per-fault TSVs with
`python3 oracle/sweep.py`. The named regressions run on every check.
Earlier samples in the other tables remain historical.

The stock and adapted exact-governs repository suites have three
failures at this pin. The check compares their individual test names,
outcomes and exit codes. It returns 2 when both have the known failures
and the other gates passed. Evidence records both raw exits and the
control comparison. A mismatch or failed replay remains a check failure.
A clean run with no integration failures returns 0.
`bash check.sh loop` runs the additional exact-loop experiment separately.
The benchmark measures paired source counts.

To record which local functions the committed replay actually enters,
run this optional check from the crate directory. The probes use an extra
memory page in a temporary copy of the unoptimized Wasm module.

```bash
unset RUST_TREE
source oracle/env.sh
work=$(mktemp -d "$TMPDIR/trace.XXXXXX")
python3 oracle/join.py "$work"
"$LASER" build "$work/replay.lsrk" --lean --dev --target=wasm32 \
    --wasm-ld-arg -z --wasm-ld-arg stack-size=2097152 -o "$work/test.wasm"
node oracle/trace.js "$work/test.wasm"
```

The check script, top-level oracle files and private tests contain
2,380 lines of scaffolding, plus 246 adapter lines and 319 generated
vector lines. These counts exclude the port and do not earn coverage.
