# exact-game-data in Laser K

This experimental port covers parts of all nine source files. The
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
| Data::{encode,decode,shape,skip,about,decode_list}, encode, decode for (), scalar leaves, arrays, Option, Vec, String | put/bytes, decode, skip, list by shape index, typed dispatch remains Rust | K declaration table and value bytes, reader consumes one value, outer decode checks end |
| Named::NAME, DevelopmentCommands::NAME, SavedField::INLINE, OwnedField, IsCopy::YES, NotCopy::YES | Row and inline plus declaration name handles, trait checks remain Rust | declaring K module supplies type metadata |
| About::{plain,Plain,Hint,Capped,Items,Record,Enum}, Fields, Form, Told, Hint, DESCRIBED | About, Fields, Told, Hint, DESCRIBED | metadata table owns form, marker, name ranges, units, caps, children and default bytes |
| Row::{Kind,KEYS}, TableKind, LookKind, TableRow, LookRow, authored! | Row, authored checks on params, tables, looks and bake, macro remains Rust | K validates listing rows, Rust registers declarations |
| DecodeError::{End,Invalid,UnknownField,MissingField,UnknownVariant,TooLong,Reshaped}, Display, Error | Error code with offset, reason, type, tag or size payload, error_text | failing operation |
| Writer::{new,default,u8,u16,u32,u64,i8,i16,i32,i64,bool,f32,f64,len,raw,bytes,str,section,as_bytes,into_bytes,clear} | put, copy, len, bytes, open/close and a caller-held end offset | K byte store, section marker is an offset, raw float bits on input |
| Reader::{new,evolving,set_fault,take,u8,u16,u32,u64,i8,i16,i32,i64,bool,f32,f64,len,count,bytes,str,section,steps,position,is_empty,rest,finish,saved_fields}, CodecFault | reader, take, read, length, blob, section, end, saved | K cursor owns offset, steps and fault, borrows bytes and wire |
| WireField, Wire::{default,is_empty,record,record_fields} | tag/skip pairs, wire_record | K list of type plans owns saved tag order and retired shape references |
| fnv1a, Sip::{keyed,u64,raw,bytes,str,finish}, Hasher::{new,default} | fnv1a, Sip, keyed, word, hash_raw, hash_bytes, hash_str, finish, hasher | K copyable lanes, tail and byte count, finish takes a snapshot |
| Str::{new,default,as_str}, Seq::{new,default,push,pop,clear,Deref}, Shared::{new,clone,Deref} | fixed_str, seq, push, pop, clear, shared, retain, release | K fixed buffer owns defaults and active prefix, shared pool owns immutable values and counts |
| Shape, Record, Field, Retired, Enum, Variant, Planned, Cap::NONE, Printed::PRINTS, NESTING | shape_decode nodes, name and default sidecars, retired pairs, static trait constants remain Rust | K schema buffers and caller-supplied declarations |
| variant_id, variant_fingerprint | same names | local Sip and FNV |
| Shape::{encode,decode,evolved,skip,least,render,first_difference,path_names} | shape_encode, shape_decode, evolved, skip, least, view (render or compare), path_names | K traversal frames own nesting, path and hollow work credit |
| Hole, Bytes::{Write,Locate,Filled}, Placed, Shape::{convert,locate} | convert with modes Write, Locate and Filled | K conversion owns offsets, reconstruction and order |
| Slot, Alt, Step, skip, fields, variants, repeat, step, step_variant | schema ranges, skip, variant and decode, typed callbacks remain Rust | K schema and reader |
| Cursor::{default,plan,field,or_default,finish} | decode, plan_needed, seek, default, cursor_finish | K plan owns declaration offsets, next index and end position |
| Migration::{source,destination,shapes,is_typed,rewrite}, migrate, dropped, renamed, record_id | Migration, rewrite, migrate, dropped, renamed, record_id | K descriptor and byte publication, caller supplies typed transform |
| RecordChange, FieldChange, LoadReport::{field_bytes,record,defaults,removed_fields,field,field_counted}, MigrationFault | Change rows, field_bytes, report_record, defaults, removed_fields, report_field, scan and indexed modes | report owns insertion order, counters and temporary tag index |
| PackKey::{pack,unpack} for u32/i32/u64/i64, four bytes, pairs, two words and Option | pack, unpack | scalar bits |
| SortScratch::{new,set_fault}, SortFault, shared_sort_by, shared_sort_by_key, shared_sort_by_with, shared_sort_by_key_with | sort on scalar pairs with reusable scratch, caller projects the key | K scratch and permutation, caller lends values |
| KeyMap, OrderedMap, SortedMap, KeySet, OrderedSet, SortedSet, new, default, clear, len, is_empty, set_limit, set_fault, IndexFault, comparisons, moves, visited and reset_* | Tree, tree, op, header counters and limits, Rust retains debug fault models | K AVL storage, free list and counters, set uses key projection |
| insert, set, remove, erase, get, get_mut, contains_key, contains, first_key_value, lower_bound, predecessor, pop_first, extend | insert, remove, lookup modes, first and caller loops over op | K tree owns key/value slots, external payload via stable indices |
| iter, keys, values, values_mut, range, range_from, retain, for_each_mut, drain | walk, next, remove and drain, Rust retains borrowed iterators and closures | K parent links and bounded destination |
| retained_storage, merge_at, merge_sorted | merge with neighbour observations, Rust retains Vec capacity and closures | destination tree owns merged rows, source remains live |
| refusal::Argument and From conversions, Refusal::{code,arguments,write}, Fragment::{new,delivery,data,Display} | argument, Fragment descriptors and refusal chunks, Display remains Rust | K argument payloads, UTF-8 ranges and ordered chunks |
| raise_refusal, raised, column_mismatch, column_missing, fallback_captured, fallback_populated, mixed_page, clamp_f32, clamp_f64 | raise, raised prefix, codes E1201–5, clamp32/64 | K writes the bounded refusal, Rust retains the global slot and panic |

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
  DecodeError order. Code 8 means insufficient workspace and 9 means
  unsupported diagnostic formatting. A byte writer returns its next
  offset or `GD_NONE` (u32 maximum). A tree can also refuse with 12.
- Schema nodes take eight u64 words in preorder. The words hold kind,
  id, count, tag, subtree end, minimum bytes, parent, and capacity.
  Offsets are word indices. Keep declaration-only capacities, names
  and defaults beside the saved schema. The name and default streams
  have one length-prefixed entry per node. A missing default uses
  `GD_NONE`. A saved plan compares interned skip handles. The slot
  driver reads shape tables directly and requires a separate offset
  per saved node. Decode only after checking schema compatibility.
  Typed default functions, enum planning flags and complete retired
  field handling through Cursor still belong to Rust.
- Conversion receives sorted non-overlapping holes. Each triple gives
  an id, path length and step offset. The placement slice holds a count
  then five words per hole. The workspace needs four words per current
  node plus the largest reordered record's byte count and five words
  per placement in it. Modes 1 and 2 use the same schema on both sides.
  Diagnostic comparison uses separate reader and output pairs. K
  supports integers, bool, printable ASCII with common escapes and
  container syntax. Float Debug and full Unicode escaping remain Rust.
- A shared pool starts zeroed with three words per slot. Explicit
  retain and release replace automatic lifetime management. A tree
  uses six u64 words per available key. The header owns its free list.
  `op` selects insert, remove, exact lookup, lower bound, predecessor,
  strict successor or first with codes 0 through 6. Walk writes pairs.
  Sorting uses equal-sized scratch. Scalar key order cannot represent
  every user-defined Ord or the full Rust destructor and unwind tests.
- Rust retains derive macros, const evaluation, generic function
  values and typed containers. The adapter under `oracle/adapter`
  redirects selected runtime methods in a disposable clone. Runtime
  Sip, text, fixed string construction, numeric reads and writes and
  clamps use generated K bindings. Static variant hashing, other
  methods and the original tests stay in Rust. The integration result
  only applies to this subset.

## Accounting

The 2,268 lines of local implementation in the top-level K files
exclude base snapshot 001, tests and scaffolding. The unmodified base
text snapshot has 162 lines. The join uses its prefix through UTF-8
validation. The private and earlier restated tests have 376 lines.
The oracle directory excluding the adapter has 2,451 lines, including
1,707 Rust and 480 K replay lines. The adapter has 125 lines, including
37 Rust. The top-level runner has 26 lines. Counts exclude generated
bindings, fixture copies, vector pages and build outputs.

## Measurement

Run `./check.sh bench` once for digest-16MiB. The optimized Rust
and K entry points share a prebuilt byte slice and alternate first
position across three paired samples. The harness checks equality
and prints raw nanoseconds plus combined process memory.

## Running the lane

From the crate directory run in Bash

```bash
source /Users/ccheever/k-port/lanes/game-data/lane-env.sh
./check.sh
```

The command stages builds under the lane scratch directory printed on
the first line and replaces evidence.json. The Rust harness in oracle/
reads the unmodified workspace and copies fixture declarations into
scratch for harvesting. Each row in vectors.txt has a family and a hex
record written by Rust. The generated K replay checks pages of up to
256 length-delimited records under laser test. No host computation
supplies a K answer. Regenerate vectors with the command above.
The earlier K tests of text, lists, hash and index remain as controls.
The standalone Rust comparison also drives large operation streams
through native generated bindings. It is separate from three-arm replay.
