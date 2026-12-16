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
| DecodeError::{End,Invalid,UnknownField,MissingField,UnknownVariant,TooLong,Reshaped}, Display, Error | Error code with offset, reason, type, tag or size payload, describe | failing operation |
| Writer::{new,default,u8,u16,u32,u64,i8,i16,i32,i64,bool,f32,f64,len,raw,bytes,str,section,as_bytes,into_bytes,clear} | put, copy, len, bytes, open/close and a caller-held end offset | K byte store, section marker is an offset, raw float bits on input |
| Reader::{new,evolving,set_fault,take,u8,u16,u32,u64,i8,i16,i32,i64,bool,f32,f64,len,count,bytes,str,section,steps,position,is_empty,rest,finish,saved_fields}, CodecFault | reader, take, read, length, blob, section, boundary, end, wire_lookup | K cursor owns offset, steps and fault, borrows bytes and wire |
| WireField, Wire::{default,is_empty,record,record_fields} | tag/skip pairs, wire_record and wire_add | K list of type plans owns saved tag order and retired shape references |
| fnv1a, Sip::{keyed,u64,raw,bytes,str,finish}, Hasher::{new,default} | fnv1a, Sip, keyed, word, hash_raw, hash_bytes, hash_str, finish, hasher | K copyable lanes, tail and byte count, finish takes a snapshot |
| Str::{new,default,as_str}, Seq::{new,default,push,pop,clear,Deref}, Shared::{new,clone,Deref} | fixed_str, seq, capacity, seq_op, push, pop, clear, shared, retain, release | K fixed buffer owns defaults and active prefix, shared pool owns immutable values and counts |
| Shape, Record, Field, Retired, Enum, Variant, Planned, Cap::NONE, Printed::PRINTS, NESTING | shape_decode nodes, name and default sidecars, retired pairs, static trait constants remain Rust | K schema buffers and caller-supplied declarations |
| variant_id, variant_fingerprint | same names | local Sip and FNV |
| Shape::{encode,decode,evolved,skip,least,render,first_difference,path_names} | shape_encode, shape_decode, evolved, plan_order, wire_plan, skip, measure, view (render or compare), path_names | K traversal frames own nesting, path and hollow work credit; evolved names the nearest record or variant for Reshaped and keys retired tags by current node |
| Hole, Bytes::{Write,Locate,Filled}, Placed, Shape::{convert,locate} | convert with modes Write, Locate and Filled | K conversion owns offsets, reconstruction and order; a failure inside a reordered record leaves output and placements as before it |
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
- Limit above 4 GiB. K slices and indices are u32. Positions that
  Rust keeps as `usize` are u64 in K: the reader's absolute offset,
  `gd_advance`, and the positions taken and returned by slot_next,
  cursor_read and cursor_end. So `step`, `rewrite`, `Cursor` and
  `take` give Rust's answer at any position. The overlay lends K a
  window of the input, never the whole slice. A window longer than
  `u32::MAX` is refused with
  `DecodeError::TooLong{capacity: u32::MAX, len}`, a value of Rust's
  own error type. Rust itself answers there (for example `len()` on
  zeroed bytes returns `Ok(0)`). It applies when more than
  4 GiB remain after the reader's position and the call lends them
  all to K: `len`, `count`, `bytes`, `str`, `section`,
  `decode_list`, `Shape::decode` and value `skip`. Rust answers
  those calls, and the overlay refuses them. No path traps. The same
  limit is in the notes of the codec, slots and migration rows.
  `oracle/adapter/wide.rs` compares both builds across 2^32 and
  asserts the refusal on each side of the boundary.
- Schema nodes take eight u64 words in preorder. The words hold kind,
  id, count, tag, subtree end, minimum bytes, parent, and capacity.
  Offsets are word indices. Keep declaration-only capacities, names
  and defaults beside the saved schema. The name and default streams
  have one length-prefixed entry per node. A missing default uses
  `GD_NONE`. A saved plan compares interned skip handles. The slot
  driver reads shape tables directly and requires a separate offset
  per saved node. Decode only after checking schema compatibility.
  For skip_value and field_bytes, lend three u32 words of scratch per
  nested frame. Three per node always suffices. For declared records,
  measure the nodes before traversal. Decoding a serialized schema
  enforces the Rust nesting limit. A declaration already in memory
  may be deeper and may contain duplicate tags.
  For typed code, slot_next chooses skip callbacks in saved order.
  cursor_read requests a read, default decode or raw default.
  cursor_end chooses the final offset. Application code supplies the
  codec and default functions. A migration request similarly tells
  the caller when to decode, transform or encode a typed row.
- Conversion receives sorted non-overlapping holes. A declaration
  built in memory may repeat a field tag. Write mode then uses the
  first saved field with that tag and refuses a current field that no
  saved field reached, as Rust does. Locate and Filled modes walk the
  declaration's own fields in order. Each triple gives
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
  ownership and panic semantics. path_names runs through K. The
  original map implementations, shape conversion, render and
  first_difference remain in that overlay. K's view walker keeps 66
  frames in a fixed array, while Rust's recursion is unbounded.
  Direct K comparisons exercise the ported portions separately.

## Shared modules for other crates

[EXPORTS.md](EXPORTS.md) publishes five K interfaces that other crates
asked for, largest first. For game/core they are:
- a retained shape graph with equality, evolution, ordering, evolving
  reads and conversion;
- typed value reads and writes, with caller refusals at a byte
  position;
- owned diagnostics.

For game/render-core they are:
- the stable sort driver (SortScratch), with its permutation steps;
- a record's ordered field descriptor and the snippet name check
  (Data::shape).

[SEAMS.tsv](SEAMS.tsv) lists them. shared/vendor.py writes each
module from its hand-written API in shared/api, followed by private
copies of the crate declarations it reaches. The check regenerates the
modules and byte-compares them. It runs the five importing clients and
replays 2,319 Rust vectors through the public API. The replay suite
also joins the crate, so a private copy that clashed with a public
`gd_` name would fail to build. Of those vectors, 1,414 come from new
families: equality of declared shapes, derived typed decodes,
fragments and DecodeError text, warmed sorts, and field layouts and
name checks. The other 905 reuse the crate's schema, evolution,
conversion, path, slot and sort answers.
The shared check also verifies Lean on both targets and runs the
clients and the replay on Wasm.

kmutate (seed 1, 40 mutants per API file) sampled 200 mutants of
the five shared API files and left 61 survivors. New client tests
refuse 53. Two sat on offset guards that were folded into one bound,
whose mutants are refused. Six are equivalent, and each has a line in
mutation-survivors.tsv. The edited sort and fields files were sampled
again with 80 more mutants. That run left one equivalent survivor in
sort, and in fields two that new tests now refuse and three equivalent
ones. shared/mutation-sample.tsv has the counts. shared/regressions.json
holds 65 refused pairs, including every occurrence where kmutate's
change was ambiguous. shared/oracle/mutate.py regenerates each module
from its edited API and requires a failing client test, so the shared
check enforces every refusal.

## Accounting

The ledger uses wc -l on the pinned Rust files. Of 5,765 lines in 18
files, 1,509 belong to two complete sources and eight replayed tests
at rung 3. The other 4,256 belong to eight partial files at rung 2.
Those counts describe file scope. They do not credit every line in a
partial file.

Local production K totals 2,979 lines including the escape table.
The private K tests add 1,485. Snapshot 006 supplies three unchanged
files under vendor/base, with 28 lines of fields, 539 of number and
229 of text. The build selects the definitions it uses. The oracle
excluding the adapter has 4,894 lines including 3,184 Rust and 975 K,
plus 1,643 committed Rust answers. The adapter has 1,488 lines including
1,025 Rust. The runner has 51 lines. Generated bindings, scratch
fixtures and generated replay pages are excluded.

The shared modules have 1,021 lines of hand-written K API and 171
lines of published records. Their clients add 868 lines of K tests.
The shared replay adds 552 lines of K and 90 of Python. The vector
writer oracle/shared.rs adds 669 lines of Rust, and the generator,
mutant replay and check add 140 more. The five generated modules total
2,760 lines. Apart from the API, those lines are private copies of
crate code.

## Measurement

Run `./check.sh bench` for digest-16MiB. The optimized Rust and K
entry points share a prebuilt byte slice and alternate first position
across three paired samples. The harness checks equality and prints
raw nanoseconds. Darwin also reports combined process memory.

On 335a4d45 (Darwin arm64, shared host) the paired samples in ns
were Rust-first (3822375, 3968417), K-first (4842959, 4890417) and
Rust-first (10090750, 3943666), with Rust listed first in each pair.
Both digests were 6f75c818f992c56b. Peak resident size was
18,808,832 bytes for the combined process. K was slower in two pairs,
and the third Rust sample is an outlier. The result is inconclusive,
and no Rust is replaced on it.

`./check.sh bench` now also runs sort-1M, the SortScratch workload.
It orders 2^20 (key, label) items by key through a warmed scratch, in
two sets: keys from five values (heavy ties) and keys from the full
u64 range. Each side gets one untimed warm-up, then three pairs that
alternate first position. The orders must be equal. Rust runs
`shared_sort_by_key_with`: fill pairs, sort_unstable_by with an index
tie-break, then an in-place permutation. K runs `gd_sort`, the stable
merge under gds_sort_by_key. The Rust adapter fills its pairs and
gathers the items in order. The work is therefore not identical
around the sort.

On 3214567e (update 7, same host) the pairs in ns, Rust listed first,
were:
- five: Rust-first (125456375, 82531000), K-first (146401458,
  79520041), Rust-first (139993167, 70109125).
- full: Rust-first (148758584, 149290792), K-first (158654541,
  157117917), Rust-first (123958959, 161700208).
- digest-16MiB in the same run: (4627500, 3779542), K-first (6760792,
  5845250), (8094333, 7140083).

Peak resident size was 178,569,216 bytes for the whole process,
including the sort buffers. K's merge won every heavy-tie pair. The
full-range pairs were mixed. The digest pairs favoured K this time,
where the run on 335a4d45 did not. Three pairs on a loaded shared
host are too few for an interval, and the sort work differs around
the call. None of this is a parity claim, and no Rust is replaced on
it.

## Running the checks

Run in this directory of a full Laser checkout. Set LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Use the
compiler and Rust versions in [evidence.json](evidence.json). The
comparison and benchmark also require RUST_TREE pointing to Exact3,
K_PIN and EXACT3_PIN identifying the actual inputs, the pinned
RUSTUP_TOOLCHAIN, offline Cargo dependencies, Python 3, Node, Clang
and ar (overridable with AR). Use absolute paths for the tool and
tree variables. Keep caches outside the source tree.

```bash
(unset RUST_TREE && ./check.sh build)
./check.sh
```

The first command builds native and Wasm K. The second prints its
scratch directory on the first line and writes evidence.json there.
It leaves the checked-in evidence intact. The full check verifies
the vendored snapshots and regenerates the Unicode escape table
using every scalar from the pinned toolchain. It locates libraries
via Cargo's artifact stream.

Each Rust Writer record has a family and a hex payload. Replay pages
of at most 256 records run on optimized native, ASan/UBSan, Pilot and
Wasm. The native ABI suite adds larger index workloads and a seeded
million-case grammar comparison. Each case exercises schema decoding,
reader operations, text and bytes, field spans, migration headers,
value decoding, skip, conversion and diagnostics. It reports the
first differing input. Numeric NaNs compare by class. Other numerical
results compare bitwise, including signed zero. Wire encodings, raw
float payloads and receipt bytes are exact byte contracts.

The same Rust client runs against the original and the disposable
overlay. The check also bypasses every generated K call listed in
oracle/adapter/required.txt individually. Each bypass must be reached
and cause client failure. A second control, GD_SPOIL, lets K answer
and then spoils each field of that answer: a bool is negated and an
integer is xored with 1. The probe or a dependent test must then fail
or print something different, so an adapter that calls K and returns
Rust's own answer fails the check. In the K mutation suite each change must
cause a test failure. A compiler rejection alone earns no credit.

To repeat a kmutate sample, set GD_UNITS to the absolute path of
this unmodified directory. Run from here with a writable TMPDIR and
the same tools in PATH. The second sample used `--max 40 --seed 7`.

```bash
export GD_UNITS="$PWD" PYTHONDONTWRITEBYTECODE=1
for f in $(cat modules); do
    kmutate "$f" --root "$PWD" --max 40 --seed 7 --jobs 2 \
        --timeout 200 --run "python3 oracle/fault.py $f" \
        --out "$TMPDIR/$f.tsv"
done
```

The runner joins the copy with private tests and committed Rust
answers, then keeps callers that can reach the affected code. The
full comparison rechecks those answers against fresh Rust output.
oracle/mutation-sample.tsv counts the first sample (seed 1, 12 per
file). oracle/mutation-sample-7.tsv counts the second (seed 7, 40
per file, 560 mutants). That sample left 123 survivors. New vectors
or K tests now refuse 88 of them. 32 are listed as equivalent in
mutation-survivors.tsv. Two sat on lines that were later rewritten,
and fresh mutants of the new lines are refused. One makes the
conversion walker loop where Rust refuses. The files edited after
that sample were swept again: slots, convert and view at seed 11 and
convert at seed 13, 30 mutants each. Hand-written mutants also cover
each new function. oracle/mutation-resweep.tsv counts these runs.
Each survivor is now refused or listed as equivalent. The refused
mutants are in oracle/regressions.json (199 pairs), so the check
itself requires each refusal from a K test or a replayed vector in
the control subset. Float diagnostics replay as their own family,
debugview, so adding view cases does not shift that subset. Line numbers in mutation-survivors.tsv refer to the current
source.
