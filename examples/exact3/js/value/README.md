# exact-js-value in Laser K

Experimental mapping at Exact3 fa6a2bcc. See coverage.csv for implemented scope.
The joined module uses the jv prefix (Jv for records, JV for constants,
test_jv for test discovery). IDs belong to one K allocation scope. A node ID
takes the place of an Rc, Arc or borrow. Copying a handle shares the backing
object. Scope exit releases the storage. A caller must keep the corresponding
store alive and must discard unpublished work after a trap.

## Interface and ownership

Names on the right omit the jv prefix. The plan, JSON and slab modules
are joined in source order because K imports cannot yet carry these records.

| Rust item | K interface | Owner |
|---|---|---|
| RecordFields, new, From, as_ptr, Deref, AsRef, IntoIterator, PartialEq | record field range, first ID, indexed field iteration, shape_equal | K shape store, immutable field IDs |
| Shape Number, Bool, String, Unit, Option, List, Record, option, list, record, PartialEq | JvType tags, types and shape_equal | K shape store shares children |
| PlanShapes new, shape, constructions, Shape from_plan | types, build, memo count | K plan builder publishes once per completed row |
| to_json, from_json, project_json | encode, decode with projection switch | K value store |
| from_json_text | decode_text | K parser and value store |
| Reply fields/value, reply_from_json_text, reply_from_json_slice, reply_reusing | decode_text, reuse, envelope and answer | K envelope owns metadata and answer separately |
| Rows Default, len, is_empty | Arena[JvRow], len and zero test | K source owns held and next rows, settles on parse completion |
| declared Error Shape, Data, Unavailable, project | project_source, project and conforms with status, message and code | K source projection |
| declared pointer, array_index, graphql_error | pointer, array_index, graphql_error | temporary token storage and borrowed tree |
| json Error, Display, parse | parse status and error_text, parse | parser owns cursor, stack and location |
| json Reply fields/value, reply, encode, decode | decode_text with lazy flag, encode, decode | K envelope and value store |
| json Json Null, Bool, Number, String, Array, Object, Default, Clone, PartialEq | JvNode and tag, node(JV_NULL), clone and equal | K node and UTF-8 storage |
| Number PosInt, NegInt, Float | tagged u64 payload | node preserves float bits |
| Object new, get, insert, remove, len, is_empty, iter, keys, FromIterator, object | node(JV_OBJECT), get, insert, remove, count, first/next and sort | K object owns sorted member links |
| Json get, as_u64, as_i64, as_f64, as_str, as_bool, as_array, as_object, is_null | get, as_u64, as_i64, as_f64, number_bits, tag, bits and pool ranges | borrowed node |
| Json text, write, Display | write, starting at zero or appending | K byte writer |
| Json Index str/usize, IndexMut str | or_null with get or item, ensure | K object editor creates missing nulls |
| Json PartialEq bool/i32/u64/str/&str/String | typed accessor plus comparison | borrowed node |
| Json From bool/&str/String/u64/u32/u16/i64/f64/Vec/Object, both serde_json conversions | node, string_node, add, import and clone with native flag | K uses one common representation for both trees |
| SLAB_MAGIC, SLAB_VERSION, SLAB_HEADER_BYTES, SLAB_DIR_ENTRY_BYTES, DIR_ENTRY_BYTES, FLAG_ASCII_ONLY, FLAG_STR_OFFS_UTF16, FLAG_HAS_NULL_MASK, JS_MAX_SAFE_INT, JS_MIN_SAFE_INT | corresponding JV constants | immutable |
| StringOffsetUnit Utf8Bytes/Utf16CodeUnits, ColumnKind F64/Number/I64/U32/Bool/String/Unit | UTF16 switch, wire tags 1 through 6 | layout |
| SlabColumn name/kind/byte_offset/nullable, SlabLayout compile, with_schema, from_fields | JvColumn, columns, layout with optional schema | K layout builder validates and assigns offsets |
| columns, row_stride, opt_count, schema_hash, schema_id, has_null_mask | column range, stride, option count, schema and mask | immutable layout |
| RowMeta key_hash/row_rev/flags, Default | JvMeta and zero entry | directory |
| encode_rows, encode_rows_into, encode_rows_with_meta, encode_rows_into_with_meta | encode_rows with optional metadata and reusable output | K validates before replacing bytes |
| SlabView open, len, is_empty, uses_utf16_offsets, flags, pool_utf16_len, string_offset_unit, slab_id | open, JvView count, flags, units and ID | K validates a synchronous byte loan |
| row_meta, is_null, f64_at, bool_at, str_at | meta, cell with requested kind | K view checks cells on demand |
| decode_row, decode_all, decode_rows | decode_row over one or all rows of an opened view | K value store |

## Running the trial

Use the pinned lane environment and the original, unmodified Rust checkout.

```bash
source /home/ccheever/k-port/lanes/js-value/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/js/value"
./check.sh
```

The check writes all binaries, joined sources, generated FFI and vector
bytes to lane scratch. It regenerates evidence.json here. The three-arm
replays run in up to four processes. Large fixtures take minutes. A
successful run records the expected full Wasm compiler failure as a
limitation. Only the index module runs in Node. For timing use
`./check.sh bench` once in the same environment. See research.md for the
recorded samples and missing Pilot coverage.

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
borrows the original validated range. The adapter reopens the slab at
each boundary. K callers can keep the validated index for the loan.
The K cache owns a generation per source and shape table. Supply the same
shape table while reusing a cache. The private collision switch is used
only by the oracle. A parse refusal clears held rows. A metadata envelope
without an answer preserves them.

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

The scratch adapter forwards declared sources, slab layout and I/O,
from_json_text, ordinary JSON replies, parse, encode, decode, write,
from_json and project_json. It rebuilds the existing public Rust types
from K output. Rust retains RecordFields and PlanShapes construction and
sharing, mutable Json and Object traits, the Rows owner and the visitor
used by reply_reusing. These paths prevent a whole-crate integration claim.
The shipping code and tests remain unchanged.

The oracle has 1,211 lines outside adapter/ and the adapter has 749 lines,
including its transfer code and install scripts. Both counts exclude the
check driver and generated files. Neither contributes ported lines.
