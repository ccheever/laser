# Source ceilings in Laser K

Experimental port of exact-piece-table at fa6a2bcc. The shipping crate remains the oracle.
The table maps public items to their implementation. See coverage.csv for implementation status.
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) describes the independent review,
the regressions and the remaining Rust work.

| Rust item | K counterpart | Ownership and result |
|---|---|---|
| is_counted | pt_counted | Borrows a UTF-8 file name and returns its classification |
| source_lines | pt_lines | Owns the lexical state for the call and returns a u64 count |
| ceiling(Table) | pt_ceiling | Parses one table and returns an optional total or an error |
| validate, ceilings | pt_validate, pt_ceilings | Parse and validate all rows, publish sorted limits only on success |
| transition | pt_transition | Reads new then old tables and returns the first error |
| revision_transition, revision_transition_retiring | pt_revision, pt_retiring | Read old then new, own row storage and ordered checks, take a message and optional retired set |
| Revision, checked_ceilings, failures, source_owner | PtRevision, checked rows, failure stream, pt_owner | K owns the new index, longest prefix lookup and ordered failures through the query batch |

## Boundary

The public calls are `pt_counted`, `pt_lines` and `pt_run`. The last takes
one operation (0 ceiling, 1 validate, 2 ceilings, 3 transition, 4 revision),
borrowed byte strings and five exclusive slices for nodes, pooled text,
TOML events, decoded bytes and output. K checks UTF-8, suballocates the first two slices and owns their cursors
for the call. It uses 16 u64 words per node and u32 byte offsets. The host
owns backing storage, chooses capacities, discards scratch after the call and
publishes only the returned prefix. All ones requests a retry with more space.
Otherwise the low 32 bits give the length and bit 32 marks a diagnostic.
A trap discards unpublished work with unknown charge. See LLP 0041.

Reserve 13 u32 words per TOML event. A conservative bound is 13 times
the larger document length plus 26 words. Decoded bytes need space for
the larger document. The second parse reuses both buffers after K copies
keys and string values into the persistent pool.

Limits are sorted NUL-terminated path and decimal pairs. Operation 4 accepts
NUL-separated retired paths and queries, and emits failures, checked limits
and owner answers separated by byte 1. Byte 1 means no owner in the final
section. Inside a path, bytes 0, 1 and 2 become byte 2 followed by the corresponding
ASCII digit. The Rust adapter keeps the original request for later owner queries and reruns the K
batch. It marshals an existing toml::Table to text for the single-row call.
The adapter checks input and event slice sizes before allocation.
It checks for the raw no-owner byte before decoding an escaped path. K parses
text itself. The public API returns no floating point values. For TOML
metadata, NaNs compare unequal and signed zeros compare equal as in Rust. See research.md for remaining TOML differences.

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

The check matches each vendored base module against the published
snapshots under `../base/snapshot` and requires a match to the recorded
version. This checkout uses 006. The check rebuilds the Rust reference and compares every harvested call
with `oracle/vectors`. It runs the joined K tests in three native arms
and WebAssembly, verifies both targets with Lean, tests seeded faults,
and writes fresh evidence including the integration exit status to
`$CARGO_TARGET_DIR/tmp/piece-table/evidence.json`. The committed copy is a
snapshot. The check leaves the source tree unchanged.
`bash oracle/fault.sh` uses only local K and committed test data. To
repeat the fault search, run the following for each implementation file.

```bash
kmutate "$file" --root . --run 'bash oracle/fault.sh' --jobs 1 --timeout 40
```

The stock and adapted exact-governs repository suites have three
failures at this pin. The check preserves their nonzero exit status.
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
1,678 lines of scaffolding, plus 172 adapter lines and 151 generated
vector lines. These counts exclude the port and do not earn coverage.
