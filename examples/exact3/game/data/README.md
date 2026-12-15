# exact-game-data in Laser K

Interface plan for the Exact3 pin in [PORTING](../../PORTING.md).
The coverage ledger records delivery separately. All names below carry the
`gd_` prefix (types use `GD`). A group of methods maps to a common operation
where only the width, shape, mode or returned projection differs. K callers
own arenas for a logical session and release them at scope exit. No view
outlives its backing store. Constructors and operations control logical length
and publication. Errors return as data. After an unexpected trap discard the
job and its uncommitted storage. No charge is known on that path.

| Rust public item, including reexports | K interface | State owner |
|---|---|---|
| CONTENT_BYTES, shown | CONTENT_BYTES, shown | immutable limit and delivery flag |
| decimal, signed, hex16, text, find, replace, replacen, Replaced::replaced | decimal, signed, hex16, text, find, replace, replacen | K text writer owns UTF-8 validation, appended prefix and lengths |
| Data::{encode,decode,shape,skip,about,decode_list}, encode, decode for (), scalar leaves, arrays, Option, Vec, String | encode, decode, skip, list by shape index | K declaration table and value bytes, reader consumes one value, outer decode checks end |
| Named::NAME, DevelopmentCommands::NAME, SavedField::INLINE, OwnedField, IsCopy::YES, NotCopy::YES | declaration name, inline, owned, copy flags | declaring K module supplies type metadata |
| About::{plain,Plain,Hint,Capped,Items,Record,Enum}, Fields, Form, Told, Hint, DESCRIBED | About, Fields, Told, Hint, DESCRIBED | metadata table owns form, marker, name ranges, units, caps, children and default bytes |
| Row::{Kind,KEYS}, TableKind, LookKind, TableRow, LookRow, authored! | row kind and authored listing with params, tables, looks and bake | K authoring table, downstream game registers declarations |
| DecodeError::{End,Invalid,UnknownField,MissingField,UnknownVariant,TooLong,Reshaped}, Display, Error | Error code with offset, reason, type, tag or size payload, error_text | failing operation |
| Writer::{new,default,u8,u16,u32,u64,i8,i16,i32,i64,bool,f32,f64,len,raw,bytes,str,section,as_bytes,into_bytes,clear} | writer, put, raw, bytes, str, open/close, prefix, clear | K byte store, section marker is an offset, raw float bits on input |
| Reader::{new,evolving,set_fault,take,u8,u16,u32,u64,i8,i16,i32,i64,bool,f32,f64,len,count,bytes,str,section,steps,position,is_empty,rest,finish,saved_fields}, CodecFault | reader, take, read, length, blob, section, finish, saved | K cursor owns offset, steps and fault, borrows bytes and wire |
| WireField, Wire::{default,is_empty,record,record_fields} | WireField, wire_record | K list of type plans owns saved tag order and retired shape references |
| fnv1a, Sip::{keyed,u64,raw,bytes,str,finish}, Hasher::{new,default} | fnv1a, Sip, keyed, word, hash_raw, hash_bytes, hash_str, finish, hasher | K copyable lanes, tail and byte count, finish takes a snapshot |
| Str::{new,default,as_str}, Seq::{new,default,push,pop,clear,Deref}, Shared::{new,clone,Deref} | fixed_str, seq, push, pop, clear, shared, retain, release | K fixed buffer owns defaults and active prefix, shared pool owns immutable values and counts |
| Shape, Record, Field, Retired, Enum, Variant, Planned, Cap::NONE, Printed::PRINTS, NESTING | Shape nodes with child and sibling indices, tags, ids, names, cap, defaults, retired and planning flags, print pairs | K schema arena |
| variant_id, variant_fingerprint | same names | local Sip and FNV |
| Shape::{encode,decode,evolved,skip,least,render,first_difference,path_names} | shape_encode, shape_decode, evolved, skip, least, render, first_difference, path_names | K traversal frames own nesting, path and hollow work credit |
| Hole, Bytes::{Write,Locate,Filled}, Placed, Shape::{convert,locate} | hole paths, conversion modes and placement list | K conversion owns offsets, reconstruction and order |
| Slot, Alt, Step, skip, fields, variants, repeat, step, step_variant | schema ranges and shape steps | K schema and reader |
| Cursor::{default,plan,field,or_default,finish} | plan, field, or_default, cursor_finish | K plan owns declaration offsets, next index and end position |
| Migration::{source,destination,shapes,is_typed,rewrite}, migrate, dropped, renamed, record_id | Migration, rewrite, migrate, dropped, renamed, record_id | K descriptor and typed decode / transform / encode stages |
| RecordChange, FieldChange, LoadReport::{field_bytes,record,defaults,removed_fields,field,field_counted}, MigrationFault | Change rows, field_bytes, report_record, defaults, removed_fields, report_field and fault ids | report owns insertion order, counters and temporary tag index |
| PackKey::{pack,unpack} for u32/i32/u64/i64, four bytes, pairs, two words and Option | pack, unpack | scalar bits |
| SortScratch::{new,set_fault}, SortFault, shared_sort_by, shared_sort_by_key, shared_sort_by_with, shared_sort_by_key_with | sort with fresh or reused scratch and key or comparator order | K scratch and permutation, caller lends values |
| KeyMap, OrderedMap, SortedMap, KeySet, OrderedSet, SortedSet, new, default, clear, len, is_empty, set_limit, set_fault, IndexFault, comparisons, moves, visited and reset_* | Tree, tree, clear, counter fields and modes | K AVL storage, free list and counters, set uses key projection |
| insert, set, remove, erase, get, get_mut, contains_key, contains, first_key_value, lower_bound, predecessor, pop_first, extend | insert, remove, lookup modes, first, bulk loop | K tree owns key/value slots, external payload via stable indices |
| iter, keys, values, values_mut, range, range_from, retain, for_each_mut, drain | walk and next, mutable visit and remove, ordered drain | K walk stack, no mutation behind live traversal |
| retained_storage, merge_at, merge_sorted | capacity accounting, merge with neighbour observations | destination tree owns merged rows, source remains live |
| refusal::Argument and From conversions, Refusal::{code,arguments,write}, Fragment::{new,delivery,data,Display} | argument tags, fragment text and refusal writer | K argument payloads, UTF-8 ranges and ordered chunks |
| raise_refusal, raised, column_mismatch, column_missing, fallback_captured, fallback_populated, mixed_page, clamp_f32, clamp_f64 | raise, raised prefix, codes E1201–5, clamp32/64 | K session owns last refusal and fallback, caller handles abort |

## Measurement plan

Compare optimized Rust and native K on the same deterministic 16 MiB
stream and on repeated framed field writes followed by a digest. Include
call overhead and allocation. Check equal results each round. After warmup
rotate Rust, K and repeat Rust, report paired medians, quartiles and
peak process memory. These are baselines on a shared machine.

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
