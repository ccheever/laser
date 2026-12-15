# exact-js-value in Laser K

This experimental port targets Exact3 fa6a2bcc and Laser 9d7587d8.
See coverage.csv for file status and evidence.json for measured checks.
The joined module uses the jv prefix (Jv for records, JV for constants,
test_jv for test discovery). IDs belong to one K allocation scope. A node ID
takes the place of an Rc, Arc or borrow. Copying a handle shares the backing
object. Scope exit releases the storage. A caller must keep the corresponding
store alive and must discard unpublished work after a trap.

## Interface and ownership

Names on the right omit the jv prefix. The plan, JSON and slab modules
are joined in a fixed order so private records, arena loans and the
vendored helpers share a single compilation unit.

| Rust item | K interface | Owner |
|---|---|---|
| RecordFields, new, From, as_ptr, Deref, AsRef, IntoIterator, PartialEq | record field range, first ID, indexed field iteration, shape_equal | K shape store, immutable field IDs |
| Shape Number, Bool, String, Unit, Option, List, Record, option, list, record, PartialEq | JvType tags, types, same_shape and shape_equal | K shape store shares children |
| PlanShapes new, shape, constructions, Shape from_plan | types, build, shapes, updates and memo count | K plan builder publishes once per completed row |
| to_json, from_json, project_json | encode, decode with projection switch | K value store |
| from_json_text | decode_text | K parser and value store |
| Reply fields/value, reply_from_json_text, reply_from_json_slice, reply_reusing | decode_text, session, reuse, envelope and answer | K envelope owns metadata and answer separately |
| Rows Default, len, is_empty | Arena[JvRow], heads, chain, resume, save and held | K source owns held and next rows, settles on parse completion |
| declared Error Shape, Data, Unavailable, project | project_source, project, bounds and conforms with status, message and code | K source projection |
| declared pointer, array_index, graphql_error | pointer, array_index, graphql_error | temporary token storage and borrowed tree |
| json Error, Display, parse | parse, location, error_text and display | parser owns cursor, stack and location |
| json Reply fields/value, reply, encode, decode | transfer, transfer_tree, encode and decode | K envelope and value store |
| json Json Null, Bool, Number, String, Array, Object, Default, Clone, PartialEq | JvNode and tag, node(JV_NULL), copy_tree and equal_tree | K node and UTF-8 storage |
| Number PosInt, NegInt, Float | tagged u64 payload | node preserves float bits |
| Object new, get, insert, remove, len, is_empty, iter, keys, FromIterator, object | node(JV_OBJECT), get, insert, remove, seek, member, count, first/next and sort | K object owns sorted member links |
| Json get, as_u64, as_i64, as_f64, as_str, as_bool, as_array, as_object, is_null | get, as_u64, as_i64, as_f64, number_bits, accessible, payload and pool ranges | borrowed node |
| Json text, write, Display | write, starting at zero or appending | K byte writer |
| Json Index str/usize, IndexMut str | or_null with get or item, ensure, borrow, edit and member | K object editor creates missing nulls |
| Json PartialEq bool/i32/u64/str/&str/String | scalar_equal, strings and equal_tree | borrowed node |
| Json From bool/&str/String/u64/u32/u16/i64/f64/Vec/Object, both serde_json conversions | node, string_node, add, import and clone with native flag | K uses one common representation for both trees |
| SLAB_MAGIC, SLAB_VERSION, SLAB_HEADER_BYTES, SLAB_DIR_ENTRY_BYTES, DIR_ENTRY_BYTES, FLAG_ASCII_ONLY, FLAG_STR_OFFS_UTF16, FLAG_HAS_NULL_MASK, JS_MAX_SAFE_INT, JS_MIN_SAFE_INT | corresponding JV constants | immutable |
| StringOffsetUnit Utf8Bytes/Utf16CodeUnits, ColumnKind F64/Number/I64/U32/Bool/String/Unit | UTF16 switch, wire tags 1 through 6 | layout |
| SlabColumn name/kind/byte_offset/nullable, SlabLayout compile, with_schema, from_fields | JvColumn, columns, layout with optional schema | K layout builder validates and assigns offsets |
| columns, row_stride, opt_count, schema_hash, schema_id, has_null_mask | column range, stride, option count, schema and mask | immutable layout |
| RowMeta key_hash/row_rev/flags, Default | JvMeta and zero entry | directory |
| encode_rows, encode_rows_into, encode_rows_with_meta, encode_rows_into_with_meta | extent and encode_rows with optional metadata and reusable output | K validates before replacing bytes |
| SlabView open, len, is_empty, uses_utf16_offsets, flags, pool_utf16_len, string_offset_unit, slab_id | open, open_loan, JvView count, flags, units and ID | K validates a synchronous byte loan |
| row_meta, is_null, f64_at, bool_at, str_at | read_loan, meta, cell with requested kind | K view checks cells on demand |
| decode_row, decode_all, decode_rows | decode_row over one or all rows of an opened view | K value store |

## Running the trial

Run from this directory with the Laser compiler in `LASER`, Lean checker
in `LASER_LEAN_CHECK`, caches in `CARGO_TARGET_DIR` and `LASER_CACHE_DIR`,
and an unmodified Exact3 checkout in `RUST_TREE`. Use Rust 1.100.1, Clang
with ASan/UBSan and Wasm support, Python 3 and Node. Cargo uses the local
registry with `--offline --locked`. The scripts also accept the supplied
environment for this port. The audit runner can pass `COMPILER_PIN` and
`EXACT3_PIN` when the coordinator pin files are absent.

```bash
./check.sh build
./check.sh
```

The first command builds the joined native module without consulting
Exact3. The second runs the reference suite, harvest, three-arm batches,
mutants, Lean, full native comparisons, integration and Wasm checks.
It writes `evidence.json` and all other output under
`$CARGO_TARGET_DIR/js-value`. The checked-in evidence is a snapshot.
Both commands check the vendored helpers against the latest numbered
base snapshot (006 here). The full check disables release LTO so that
rustc can link the Cargo artifacts. It runs up to four heavy processes.
Node runs both the index module and the complete Wasm32 replay.
The single timing workload is `./check.sh bench`.
See research.md for the original samples.

The caller supplies the toolchain through `RUSTUP_TOOLCHAIN`. For
distributed builds, supply the commit that produced `LASER` as
`COMPILER_PIN` and the reference as `EXACT3_PIN`. The coordinator's
pin files or local Git checkouts can supply missing pins. The check
also hashes the executable, records `rustc --version`, and rechecks
identity at the end. Provide `WASM_LD` for a custom linker if needed.

From the crate directory a single independent fault sweep is

```bash
kmutate index.lsrk --root . --run 'python3 -B oracle/fault.py'
```

The fault runner joins the copy under test, builds with Lean and all
checks forced, and runs the K unit probes and compact `oracle/vectors.gz`
sample. The full check regenerates the sample in memory from the current
Rust harvest and requires byte equality after decompression. Only an
explicit `python3 oracle/sample.py --freeze` with `JV_OUT` set to the
harvest directory replaces that fixture.

The independent sweeps covered every file listed in `oracle/mutations.tsv`.
The 28 sweeps seeded 1,039 changes and rejected 976, including all 40
in rows.lsrk. See `mutation-survivors.tsv` for the remaining
changes and why each leaves the observed program equivalent. The regular
check validates these ledgers and reruns 33 separate named mutations. Each
named mutation must
compile and return a false test result. M5 changes the hit retention
cap from eight to seven. Three identical replies expose the lost row.

## Boundaries

Each call owns its arena stacks. A tree consists of JvNode IDs plus a byte
pool. The parser builds parent and sibling links. Raw arrival links survive
key sorting and duplicate replacement for row reuse. Missing IDs and
allocation refusals use JV_END. A plan is a type table with field ranges,
element references and validated UTF-8 keys. Hand-built shapes are postorder.
Plan roots may refer forward. The builder checks heights and memoizes
successful rows. Shape comparisons visit each distinct pair once.

The canonical value bytes carry explicit tags, including option-none,
list and record. Decode and encode stage their result in K. A status byte
separates success from expected failure. For native tree loans the adapter
matches K preorder node numbers with Rust references. For slab strings it
borrows the original validated range. K constructs a UTF-16 offset table for a
non-ASCII UTF-16 pool during open. The adapter keeps this table with
the view and lends it back with the same bytes and layout. Reading
a cell checks the frame and selected span without rescanning the pool.
For cross-call storage the host lends K a byte image and an output
buffer. If the buffer is short, the function returns the required length
and the same immutable input can be retried. `jv_shapes` publishes one
height per type, the cumulative construction count and completed handles
in dependency order. The adapter mirrors only the native Arc values.

`jv_session` owns the retention decision for each record. Its reply names
the new native handles to construct and the subset to carry into the next
call. Retained row bytes, shape identities and hashes live in the K image.
Identities are opaque integers. K never dereferences them. Syntax errors
clear the cache, metadata preserves it and a value publishes a replacement
generation even on shape failure. A private test switch forces hash
collisions. Ordinary colliding payloads also share their first 64
bytes. K indexes row candidates by hash and shape and compares the
full raw bytes on a possible hit. For sorted objects `jv_seek` requests
one borrowed key at a time. `jv_member` narrows the search in K or
returns the final action and slot.
Rust applies that action to the public storage so its borrow checker can
enforce the requested reference lifetime. K chooses whether a mutable
receiver can be promoted to an object. Malformed plan indices travel
with the request until K visits them. The adapter turns a K panic status
back into the original panic. The full check compares eight panic payloads
and four cases where an earlier result takes priority.

`jv_extent` accepts 64-bit row and metadata counts before serialization.
It checks the directory count first, then the row and section limits.
The adapter uses checked conversions for lengths and IDs. The K probes
exercise oversized counts directly, without allocating billions of rows.

## Evidence and remaining Rust

The original tests run unchanged against Rust. The harvesting driver
copies test generators into scratch with observations on the calls. Each
binary vector contains an operation byte and three length-prefixed byte
strings for arguments and answer. Zero starts a case and 12 marks a new
row cache. Replay operations cover index (1), JSON (2), number text (3),
decode and envelope (4–5), encode (6), reuse (7), slab write and read (8–9),
plan (10), access (11), layouts and views (13–15), pointer (16), declared
source (17) and shape equality (18). Harvesting also runs against the
adapter and the complete files are compared.

All six source modules use K at runtime in the private integration build.
The adapter retains the public Rust types, associated constants, native
storage for returned values and handles, trait signatures, borrowing and
iterator glue. It translates between native types and the K tables and
byte buffers. There is no original Rust parser, reply visitor, cache
algorithm, shape builder, key sorter or slab codec in this build. The
shipping checkout stays unchanged.

The 185,976 Rust vectors include both 50,000-member objects and the
800-call random sequence. All run intact in the three-arm tests, native
differential, adapter and Wasm replay. The two Pilot budgets above the
default are 200 million for shapes and 4 billion for the ordered trace.
The 400 chunks of 250 members, 2,949 distinct row inputs, widest window
retry and 42 shorter cache calls still run. Wasm expectations start with
native64 Rust. The driver models 32-bit usize range checks on array
indices and overflow before bounds checks on slab spans. This is a
width-adjusted comparison without a Rust Wasm build.

The integration suite runs the unchanged crate tests and exact-core-fetch.
An exact-js-ibex test checks both slab offset units. A separate build
instruments successful returns from 25 generated K bindings. The check
skips each binding in turn and substitutes the original declared.rs in a
second copy. Missing calls fail the probe even with identical output.

`oracle/grammar.rs` links the pinned crate alongside the instrumented
adapter. A seeded generator compares one million inputs per entry across
19 entries, including malformed text, refusals and damaged slabs. Numeric
results compare NaNs by class and every other value by bits, including
signed zeros. The check logs the first difference. Scaling probes count
borrowed key comparisons and check that cell reads never reopen a view.

The oracle has 3,477 lines outside adapter/ and the adapter has 1,292
lines including its installer and scripts. Both counts exclude check.sh,
the compressed fixture, TSV ledgers, generated output and vendored code.
Neither contributes ported lines.
