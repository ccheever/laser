# exact-game-data in Laser K

K drives migration and slot planning. Seven source files remain partial. The
[ledger](coverage.csv) gives the scope and evidence of each row.
The table maps the public Rust interface to K operations or the
remaining Rust boundary. Function names below omit `gd_` and
types omit `GD`. Methods differing only in width, mode or returned
projection share an operation. Callers provide storage for a logical
session and release it at scope exit. No view
outlives its backing store. Constructors and operations control logical length
and publication. Errors return as data. After an unexpected trap discard the
job and its uncommitted storage. No charge is known on that path.

| Rust public item, including reexports | K interface | State owner |
|---|---|---|
| CONTENT_BYTES, shown | CONTENT_BYTES, shown | immutable limit and delivery flag |
| decimal, signed, hex16, text, find, replace, replacen, Replaced::replaced | decimal, signed, hex16, text, find, replace, replacen | K text writer owns UTF-8 validation, appended prefix and lengths |
| Data::{encode,decode,shape,skip,about,decode_list}, encode, decode for (), scalar leaves, arrays, Option, Vec, String | put/bytes, decode, skip, list, byte_prefix, grown and shape dispatch, user-defined Data implementations remain Rust | K declaration table and value bytes, reader consumes one value, outer decode checks end |
| Named::NAME, DevelopmentCommands::NAME, SavedField::INLINE, OwnedField, IsCopy::YES, NotCopy::YES | Row and inline plus declaration name handles, trait checks remain Rust | declaring K module supplies type metadata |
| About::{plain,Plain,Hint,Capped,Items,Record,Enum}, Fields, Form, Told, Hint, DESCRIBED | About, Fields, Told, Hint, DESCRIBED | metadata table owns form, marker, name ranges, units, caps, children and default bytes |
| Row::{Kind,KEYS}, TableKind, LookKind, TableRow, LookRow, authored! | Row, listing and authored checks on params, tables, looks and bake, macro remains Rust | K validates listing rows, Rust registers declarations |
| DecodeError::{End,Invalid,UnknownField,MissingField,UnknownVariant,TooLong,Reshaped}, Display, Error | Error code with offset, reason, type, tag or size payload, error_text | failing operation |
| Writer::{new,default,u8,u16,u32,u64,i8,i16,i32,i64,bool,f32,f64,len,raw,bytes,str,section,as_bytes,into_bytes,clear} | put, copy, len, bytes, open/close and a caller-held end offset | K byte store, section marker is an offset, raw float bits on input |
| Reader::{new,evolving,set_fault,take,u8,u16,u32,u64,i8,i16,i32,i64,bool,f32,f64,len,count,bytes,str,section,steps,position,is_empty,rest,finish,saved_fields}, CodecFault | reader, take, read, length, blob, section, boundary, end, wire_lookup | K cursor owns offset, steps and fault, borrows bytes and wire |
| WireField, Wire::{default,is_empty,record,record_fields} | tag/skip pairs, wire_record and wire_add | K list of type plans owns saved tag order and retired shape references |
| fnv1a, Sip::{keyed,u64,raw,bytes,str,finish}, Hasher::{new,default} | fnv1a, Sip, keyed, word, hash_raw, hash_bytes, hash_str, finish, hasher | K copyable lanes, tail and byte count, finish takes a snapshot |
| Str::{new,default,as_str}, Seq::{new,default,push,pop,clear,Deref}, Shared::{new,clone,Deref} | fixed_str, seq, capacity, seq_op, push, pop, clear, shared, retain, release | K fixed buffer owns defaults and active prefix, shared pool owns immutable values and counts |
| Shape, Record, Field, Retired, Enum, Variant, Planned, Cap::NONE, Printed::PRINTS, NESTING | shape_decode nodes, name and default sidecars, retired pairs, static trait constants remain Rust | K schema buffers and caller-supplied declarations |
| variant_id, variant_fingerprint | same names | local Sip and FNV |
| Shape::{encode,decode,evolved,skip,least,render,first_difference,path_names} | shape_encode, shape_decode, evolved, wire_plan, skip, measure, view (render or compare), path_names | K traversal frames own nesting, path and hollow work credit |
| Hole, Bytes::{Write,Locate,Filled}, Placed, Shape::{convert,locate} | convert with modes Write, Locate and Filled | K conversion owns offsets, reconstruction and order |
| Slot, Alt, Step, skip, fields, variants, repeat, step, step_variant | schema ranges, slot_next, repeat, alt and decode, caller supplies typed operations | K schema and reader |
| Cursor::{default,plan,field,or_default,finish} | slot_next, cursor_read, cursor_end, decode, plan_needed, seek and default | K plan owns declaration offsets, next index and end position |
| Migration::{source,destination,shapes,is_typed,rewrite}, migrate, dropped, renamed, record_id | Migration, migration, apply, header, dropped, renamed, identity | K descriptor and byte publication, caller supplies typed transform |
| RecordChange, FieldChange, LoadReport::{field_bytes,record,defaults,removed_fields,field,field_counted}, MigrationFault | Change rows, field_bytes, report_record, defaults, removed_fields, report_field, scan and indexed modes | report owns insertion order, counters and temporary tag index |
| PackKey::{pack,unpack} for u32/i32/u64/i64, four bytes, pairs, two words and Option | pack, unpack | scalar bits |
| SortScratch::{new,set_fault}, SortFault, shared_sort_by, shared_sort_by_key, shared_sort_by_with, shared_sort_by_key_with | sort for scalar pairs, sort_step and swap_next for comparator requests | K scratch and permutation, caller lends values |
| KeyMap, OrderedMap, SortedMap, KeySet, OrderedSet, SortedSet, new, default, clear, len, is_empty, set_limit, set_fault, IndexFault, comparisons, moves, visited and reset_* | Tree, tree, op, header counters and limits, Rust retains debug fault models | K AVL storage, free list and counters, set uses key projection |
| insert, set, remove, erase, get, get_mut, contains_key, contains, first_key_value, lower_bound, predecessor, pop_first, extend | insert, remove, lookup modes, first and caller loops over op | K tree owns key/value slots, external payload via stable indices |
| iter, keys, values, values_mut, range, range_from, retain, for_each_mut, drain | walk, next, remove and drain, Rust retains borrowed iterators and closures | K parent links and bounded destination |
| retained_storage, merge_at, merge_sorted | merge with neighbour observations, Rust retains Vec capacity and closures | destination tree owns merged rows, source remains live |
| refusal::Argument and From conversions, Refusal::{code,arguments,write}, Fragment::{new,delivery,data,Display} | argument, refusal and chunk, Fragment pairs a text range with a receipt, Rust retains Display | K argument payloads, UTF-8 ranges and ordered chunks |
| raise_refusal, raised, column_mismatch, column_missing, fallback_captured, fallback_populated, mixed_page, clamp_f32, clamp_f64 | raise, raised, last, message, clamp32/64 | K writes the bounded refusal, Rust retains the global slot and panic |

## Storage contracts and remaining Rust

The host allocates and releases physical slices. K chooses live slots,
performs balancing and reference counting, owns logical lengths,
and reports exhaustion. There is no fallback from K to Rust. Treat
K handles and node arrays as opaque. Keep the backing slices paired
with the returned headers and pass only successful construction
results to later operations. A failed write can leave scratch bytes.
Publish only the returned prefix on success.

- A reader borrows the original input at each call. Its position is
  absolute within that slice. Codes 1 through 7 follow the table's
  DecodeError order. Code 8 means insufficient workspace. A byte writer returns its next
  offset or `GD_NONE` (u32 maximum). A tree can also refuse with 12.
- Schema nodes take eight u64 words in preorder. The words hold kind,
  id, count, tag, subtree end, minimum bytes, parent, and capacity.
  Offsets are word indices. Keep declaration-only capacities, names
  and defaults beside the saved schema. The name and default streams
  have one length-prefixed entry per node. A missing default uses
  `GD_NONE`. A saved plan compares interned skip handles. The slot
  driver reads shape tables directly and requires a separate offset
  per saved node. Decode only after checking schema compatibility.
  For typed code, slot_next chooses skip callbacks in saved order.
  cursor_read requests a read, default decode or raw default.
  cursor_end chooses the final offset. Application code supplies the
  codec and default functions. A migration request similarly tells
  the caller when to decode, transform or encode a typed row.
- Conversion receives sorted non-overlapping holes. Each triple gives
  an id, path length and step offset. The placement slice holds a count
  then five words per hole. The workspace needs four words per current
  node plus the largest reordered record's byte count and five words
  per placement in it. Modes 1 and 2 use the same schema on both sides.
  Diagnostic comparison uses separate reader and output pairs. K
  renders integer, bool, float and container syntax, and validates
  and escapes UTF-8. The committed escape table comes from the pinned
  toolchain. oracle/unicode.rs records the generation method.
- A shared pool starts zeroed with three words per slot. Explicit
  retain and release replace automatic lifetime management. A tree
  uses six u64 words per available key. The header owns its free list.
  `op` selects insert, remove, exact lookup, lower bound, predecessor,
  strict successor or first with codes 0 through 6. Walk writes pairs.
  Scalar sorting uses equal-sized scratch. A comparator sort starts
  with a zeroed Order, two disjoint u32 arrays and one answer per
  request. Supply 0, 1 or 2 for less, equal or greater. Request 2
  finishes the destination permutation. Apply swap_next until its
  u64 sentinel, lending the same arrays throughout.
- A refusal sink acknowledges each byte range before requesting the
  next. The last-receipt controller owns logical length and chooses
  lock, chunk, unlock or trap. A host supplies a 1,024-byte slot,
  performs the actual lock and raises a typed panic when requested.
- The overlay in oracle/adapter uses a disposable workspace. It
  replaces the migration and slots implementations, keeping caller
  types, declarations, public vectors and supplied functions in Rust.
  It redirects runtime Sip, text, Reader and Writer operations, Wire,
  growing lists, Str construction, Seq edits and bounds, shape
  encoding, decoding, minimum widths, skipping and evolution, clamps,
  refusal chunks and sorting to generated bindings. The overlay
  compares both test trees with the originals before running Cargo.
  Rust still handles const expressions, trait constraints, generic
  ownership and panic semantics. The original map implementations,
  shape conversion and diagnostic views also remain in that overlay.
  Direct K comparisons exercise the ported portions separately.

## Accounting

There are 2,871 local production K lines, including the committed
escape table, and 434 K test lines. Vendored text (162 lines) and
number (554 lines) are unchanged snapshots 001 and 002. The build
selects only the used definitions. The oracle excluding the adapter
has 3,357 lines, including 2,184 Rust and 778 K. The adapter has 903
lines, including 618 Rust. The runner has 46 lines. Counts exclude
generated bindings, copied fixtures, vector pages and build products.

## Measurement

Run `./check.sh bench` once for digest-16MiB. The optimized Rust
and K entry points share a prebuilt byte slice and alternate first
position across three paired samples. The harness checks equality
and prints raw nanoseconds plus combined process memory.

## Running the checks

Run from this directory with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR set. Use the pinned compiler and Exact3 revision
in evidence.json. Set RUST_TREE to the reference checkout for the
full comparison and benchmark. The optional COMPILER_PIN and
EXACT3_PIN overrides identify other revisions outside the lane setup.

```bash
./check.sh build
./check.sh
```

The first command builds native and Wasm K independently. The second
prints its scratch directory and replaces evidence.json. It requires
the pinned game toolchain, offline Cargo dependencies, Python 3,
Node, Clang and llvm-ar. Each Rust Writer record has a family and a
hex payload. The generated replay checks pages of up to 256 records.
Every family runs on optimized native, ASan/UBSan, Pilot and Wasm.
The native ABI comparison adds larger index workloads. Each mutation
runs the private or compact replay tests that transitively call the
edited function and must produce a test failure. A compiler error
does not count. The ledger gives the integrated scope per file.
