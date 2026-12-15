# exact-js-value in Laser K

Experimental mapping at Exact3 fa6a2bcc. See coverage.csv for implemented scope.
The joined module uses the jv prefix (Jv for records, JV for constants,
test_jv for test discovery). IDs belong to one K allocation scope. A node ID
takes the place of an Rc, Arc or borrow. Copying a handle shares the backing
object. Scope exit releases the storage. A caller must keep the corresponding
store alive and must discard unpublished work after a trap.

## Interface and ownership

Names on the right omit the jv prefix. Modules declared_json, JSON and slab
are joined in source order because K imports cannot yet carry these records.

| Rust item | K interface | Owner |
|---|---|---|
| RecordFields, new, From, as_ptr, Deref, AsRef, IntoIterator, PartialEq | record field range, first ID, indexed field iteration, shape_equal | K shape store, immutable field IDs |
| Shape Number, Bool, String, Unit, Option, List, Record, option, list, record, PartialEq | Shape tags, shape constructors and shape_equal | K shape store shares children |
| PlanShapes new, shape, constructions, Shape from_plan | plan table, build, memo count | K plan builder publishes once per completed row |
| to_json, from_json, project_json | encode, decode with projection switch | K value store |
| from_json_text | decode_text | K parser and value store |
| Reply fields/value, reply_from_json_text, reply_from_json_slice, reply_reusing | reply with native default and reuse switches | K envelope owns metadata and answer separately |
| Rows Default, len, is_empty | cache, held count and zero test | K source owns held and next rows, settles on parse completion |
| declared Error Shape, Data, Unavailable, project | project status, message and code | K source projection |
| declared pointer, array_index, graphql_error | pointer, array_index, graphql_error | temporary token storage and borrowed tree |
| json Error, Display, parse | parse status and error_text, parse | parser owns cursor, stack and location |
| json Reply fields/value, reply, encode, decode | reply with optional answer, encode, decode | K envelope and value store |
| json Json Null, Bool, Number, String, Array, Object, Default, Clone, PartialEq | Node and tag, null, clone and equal | K node and UTF-8 storage |
| Number PosInt, NegInt, Float | tagged u64 payload | node preserves float bits |
| Object new, get, insert, remove, len, is_empty, iter, keys, FromIterator, object | object, get, insert, remove, count and field traversal, bulk sort | K object owns sorted member links |
| Json get, as_u64, as_i64, as_f64, as_str, as_bool, as_array, as_object, is_null | get and tagged accessors | borrowed node |
| Json text, write, Display | write, starting at zero or appending | K byte writer |
| Json Index str/usize, IndexMut str | member, item, ensure | K object editor creates missing nulls |
| Json PartialEq bool/i32/u64/str/&str/String | typed accessor plus comparison | borrowed node |
| Json From bool/&str/String/u64/u32/u16/i64/f64/Vec/Object, both serde_json conversions | scalar and collection constructors, native tree conversion | K uses one common representation for both trees |
| SLAB_MAGIC, SLAB_VERSION, SLAB_HEADER_BYTES, SLAB_DIR_ENTRY_BYTES, DIR_ENTRY_BYTES, FLAG_ASCII_ONLY, FLAG_STR_OFFS_UTF16, FLAG_HAS_NULL_MASK, JS_MAX_SAFE_INT, JS_MIN_SAFE_INT | corresponding JV constants | immutable |
| StringOffsetUnit Utf8Bytes/Utf16CodeUnits, ColumnKind F64/Number/I64/U32/Bool/String/Unit | UTF16 switch, wire tags 1 through 6 | layout |
| SlabColumn name/kind/byte_offset/nullable, SlabLayout compile, with_schema, from_fields | Column, compile, layout with optional schema | K layout builder validates and assigns offsets |
| columns, row_stride, opt_count, schema_hash, schema_id, has_null_mask | column range, stride, option count, schema and mask | immutable layout |
| RowMeta key_hash/row_rev/flags, Default | Meta and zero entry | directory |
| encode_rows, encode_rows_into, encode_rows_with_meta, encode_rows_into_with_meta | encode_rows with optional metadata and reusable output | K validates before replacing bytes |
| SlabView open, len, is_empty, uses_utf16_offsets, flags, pool_utf16_len, string_offset_unit, slab_id | open, View count, flags, units and ID | K validates a synchronous byte loan |
| row_meta, is_null, f64_at, bool_at, str_at | row_meta, cell with requested kind | K view checks cells on demand |
| decode_row, decode_all, decode_rows | decode_rows over one or all rows of an opened view | K value store |

The Rust crate stays unchanged. Rust in oracle/ supplies inputs and reference
answers only. Its files earn no port coverage. The host lends byte slices
and runs the comparisons. No host JSON routine is part of the K implementation.
