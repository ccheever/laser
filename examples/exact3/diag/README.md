# Diagnostic records in Laser K

Experimental port of exact-diag at fa6a2bcc. Shipping Rust stays in place.
The table maps public items to their implementation. See coverage.csv for implementation status.
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) records earlier audit findings and fixes.
[Update 7](research.md#update-7) describes the current implementation and tests.

| Rust item | K counterpart | Ownership and result |
|---|---|---|
| revision | dg_revision | K hashes arbitrary borrowed bytes and publishes 71 ASCII bytes |
| Class (Finding, Usage, Environment, Internal), Severity (Error, Warning), Applicability (MachineApplicable, PossiblyWrong, None), describe | dg_class, dg_severity, dg_level, dg_describe | Ordered tags, canonical spellings and terminal wording in K |
| ids constants and ALL, Id (name, class, severity, title), doc | catalogue slots, dg_ids, dg_doc | K table in declaration order owns names and anchors |
| Range (file, start, end, line, column), in_text | DgRange, dg_range | K owns clamping and Unicode character count |
| Diagnostic (id, class, severity, message, range, lost, expected, actual, related, host_fact, fixes, doc, consequences), new | indexed node tree, dg_new | K owns field and child nodes and UTF-8 bytes, constructs defaults and validates JSON |
| range, lost, expected, actual, host_fact, Related (range, note), HostFact (host, fact), related, fix, consequence | dg_set, dg_append | K replaces named fields or appends ordered children |
| Fix (title, applicability, action), command, edit, Action (Edit.files, Command.argv) | dg_fix, tagged action nodes | K owns command arguments and file lists |
| FileEdit (file, revision, replacements), Replacement (start, end, text) | file and replacement nodes | K owns input order and stable sort indices |
| plan_file, plan_edits, PlannedFile (file, before, after, bytes), EditError (Unreadable, Stale, OutOfRange, Overlap) | dg_plan_file, dg_plan_edits | K groups by path, checks revisions and every range, then publishes all plans or ordered errors |
| render, render_argv | dg_render, dg_argv | K owns depth-first layout, escaping and quote decisions |
| RECORD_SCHEMA | DG_SCHEMA | Immutable schema bytes |
| catalog::FixtureFile (path, bytes), Entry (id, layer, rule, input, record, repaired), ID_BUDGET, ENTRIES | file frames, catalogue slots, dg_catalog | K checks the table and joins fixture trees to ids, host supplies file bytes |
| catalog::find, show_files, Entry::diagnostic, explain, reference | dg_find, dg_show, dg_parse, dg_explain, dg_reference | K looks up entries, validates and re-encodes records, and formats text. Rust serde constructs the returned Diagnostic |

## Boundary

K checks text, allocates 16-word nodes and byte spans within exclusive
caller-supplied slices, and owns the trees and their indices through return.
A separate output slice receives the published prefix. The caller supplies
and releases all three backing allocations. `dg_run` returns the length, bit
32 on invalid input, or all ones to retry with greater capacity. Discard all
work on a trap. Its charge is unknown. `dg_in_text` writes four coordinates
and `dg_revision` writes the 71-byte digest directly. See LLP 0041.

| dg_run operations | Payload |
|---|---|
| 1, 2, 3, 5 | Bytes for SHA-256 or JSON for argv, rendering and record normalization |
| 12, 4, 13 | File-edit JSON, then ordered completions or a single path and file |
| 7, 8, 9, 15 | Entry archive and optional caller metadata for fixture checks, reference, explanation and checked id emission |
| 10, 11, 16 | Constant names and indices, schema and catalogue metadata |
| 14, 23 | New record by catalogue name or by explicit name, class and severity |
| 17–22 | File display, doc anchor, applicability, lookup, tree ordering and inventory check |
| 24–27 | Fixture schedule, directory reply, ID source and catalog source |
| 28 (dg_compile only) | Table and fixture check in declaration order |
| 30–39 | Record updates and Fix constructors with JSON arguments |

Binary frames have a little-endian u32 length. K issues each distinct path
once in sorted order. The host calls the reader and returns the path, a
one-byte failure flag and either file bytes or the displayed error. K checks
the sequence and publishes plans only when all checks pass. Rust has no
cancellation operation on this synchronous interface.

The adapter passes typed arguments to `dg_typed`. The byte tags are
1 for length-prefixed UTF-8, 2 for little-endian u64, 3 and 4 for a list
or record with a u32 arity, 5 for None and 6 through 16 for enum variants.
K links the preorder tree, resolves positional fields, validates the schema
and returns values in declaration order. Both directions use iterative
traversals. Each builder still copies the tree. Only external JSON has
the serde_json depth limit. Operation 41 writes immutable label bytes at
build time and operation 19 selects a borrowed range at runtime.

Direct user calls to arbitrary serde serializers and deserializers still
use the Rust derives on eleven public types. That keeps the library row
partial. No adapter operation uses those derives to transport values.

The build adapter
reads the supplied table and calls `dg_compile` with storage for nodes,
text, 16-word events, decoded strings and output. K validates the table,
issues ordered directory and file requests, checks the replies, and
writes both sets of source declarations. Operation 25 handles each LIST
completion. An unreadable directory is skipped and a failed entry aborts.
The host performs physical reads and writes the returned source bytes.
The build ABI returns all ones on short storage, bit 33 with the failing
offset for TOML syntax, or bit 32 on malformed requests or schema errors.
Operation 28 takes name frames followed by record and input presence bytes.
A high word of 3 gives the length of a K-generated build error in the low
word. The adapter prints the message and exits with status 1. The pinned runtime reads DG_SCHEMA
and the row frames DG_ROWS. K generates those frames from the TOML table
with `dg_compile` operation 16. The check compares the resulting bytes
against the committed constant. The original DG_TABLE remains available
for testing the parser and source generator. Operation 42 validates TOML before any fixture
reads. It emits the complete build-script message for syntax and typed
schema errors. The adapter returns it through the same high-word 3
protocol. Operations 43–45 of `dg_queue` own the first LIST, request
queue advancement and input presence check. See [EXPORTS.md](EXPORTS.md)
for the separately importable web diagnostic record and renderer.

Both the standalone port and the test module build with the default
64 KiB Wasm stack. The native runner uses `replay.lsrk`. For Wasm,
`oracle/join.py` writes `wasm_replay.lsrk` with identical assertions and
three large test buffers supplied as slices by `oracle/wasm.js`. The
optional instrumentation example below uses the native-style helpers
with local arrays and therefore requests additional stack.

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
snapshots under `../base/snapshot` and requires a match to the recorded
version. This checkout uses 006. The check rebuilds the Rust reference and compares every harvested call
with `oracle/vectors`. It runs the joined K tests in three native arms
and WebAssembly, verifies both targets with Lean, tests seeded faults,
and writes fresh evidence including the integration exit status to
`$CARGO_TARGET_DIR/tmp/diag/evidence.json`. The committed copy is a
snapshot. The check leaves the source tree unchanged.
`bash oracle/fault.sh` uses only local K and committed test data. To
repeat the fault search, run the following for each implementation file.

```bash
kmutate "$file" --root . --run 'bash oracle/fault.sh' --jobs 1 --timeout 40
```

The integration suite runs the original diagnostic and exact-op tests.
The benchmark measures paired revisions.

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
3,057 lines of scaffolding, plus 888 adapter lines and 387 generated
vector lines. These counts exclude the port and do not earn coverage.

The separate importing client and its checks in `oracle/shared` account
for 346 more lines and 32 generated list cases.
