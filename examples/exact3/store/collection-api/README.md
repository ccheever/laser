# exact-collection-api in Laser K

This experiment targets Exact3 fa6a2bcc. The table maps the public
Rust interface to K. See coverage.csv for implementation status. Rust remains the shipping
implementation and differential oracle. No Rust code runs inside K.

## Ownership and interface

The caller lends a word buffer for one session. K carves it into objects
using u32 offsets, reserves zero for absence and retires temporary suffixes
on failure. A buffer may grow between calls by copying its live prefix.
Only the session may publish results or reset its buffer. A trap discards
the unpublished job. Byte counts are u64. Text enters as UTF-8 bytes.
The caller owns immutable inputs, output capacity and external I/O.
K owns the format, traversal, checks, order, staging and error values.
A function taking an object offset requires an object of that type from
the same live session. Fixed build order keeps those operations together.

Each record or choice in this table maps its public fields in declaration
order, including option payloads. Tags follow Rust wire numbers. Collections
of nested values use vectors of offsets. SourceId and CollectionId are u32.
The shared prefix is ca_ for functions and Ca for records. Test functions
use the runner's required test_ca_ prefix.

| Rust surface | K counterpart | State owner |
|---|---|---|
| Invalid, require | CA_ error codes, ca_fail | first failure of current call |
| Wire.read/write for u8, u32, u64, i64, f64, bool, Vec, String, Option and records | ca_read_*, ca_write_* | K cursor and packet buffer |
| Record.TAG, validate, encode, decode, decode_structure | ca_validate, ca_encode, ca_decode, ca_decode_structure with explicit tag | packet call owns decoded tree until success |
| Bytes, Key, Run, Edits | byte string, vectors of Value, Presented, Edit | enclosing object |
| Value, Durability, SourceState, Advance, Resume, Batch, Delta, DeltaEdit, Page, Mark, Coverage | typed wire nodes with corresponding read/write functions | packet |
| Ticket, Span, Cut, Position, Identity, Located, Row, Anchor, Demand | wire nodes in field order | packet or origin |
| Counts, Ack, ApplyReply, Size, DemandSize, Refusal, Refusal.remedy, store_refusal | wire nodes, ca_remedy, ca_store_refusal | reply |
| EdgeState, Edge, Presented, Insert, Delete, Move, Update, Edit, Changes, Receipt | wire nodes in field order | receipt |
| RecordEdit | CaRecordEdit with a zero value for Delete | borrowing visitor |
| Holding, Scalar, Field, Projection, Source, Collection, Descriptor, ORDER_KEY_OVERHEAD | schema nodes, numeric tags and CA_ORDER_KEY_OVERHEAD | session catalog |
| Descriptor.collection, bound, validate, validate_with_local_collections, DescriptorError and Display | ca_collection, ca_bound, ca_schema with local flag, ca_message and ca_format_schema | catalog call |
| Field.check, Collection.key_ascending, check_origin_order, position, check_set, merge | ca_check, ca_key_ascending, ca_check_origin_order, ca_position, ca_check_set, ca_merge | projection call or edited row |
| order_component, Collection.key, key_with_limit, prefix_key, position_key, cut_key, span | ca_component, ca_key, ca_key_with_limit, ca_prefix_key, ca_position_key, ca_cut_key, ca_span | key scratch or returned bytes |
| digest_id, origin.collection_id | ca_digest_id, ca_collection_id | K SHA-256 streaming state |
| DurabilityClass.is_sole_copy/is_sourced, CollectionEvolution | CaDurability and CaEvolution with range and presence | caller values |
| FormatRange.new/is_valid/reads/check_rollback_compatible, EvolutionError | CaRange, ca_valid, ca_reads, ca_rollback and error payload | caller values |
| validate_permanent_field_numbers, shape_digest_by_field_number | ca_permanent, ca_shape_digest | temporary field vector and selection scan |
| ordered.Map, Set, new, default, len, is_empty, clear, first_key_value | ca_map and count, ca_clear, ca_first | K leaf directory |
| get, get_mut, contains, Index, remove, insert, get_or_insert, get_or_try_insert, add, pop_first | ca_find, ca_remove, ca_insert, lazy find then ca_get_or_insert, ca_add, ca_pop_first | map owns slots, caller owns referenced objects |
| iter, keys, values, range, retain, IntoIterator, Extend, FromIterator, From array, PartialEq | ca_range and ca_next, ca_retain, ca_extend, ca_maps_equal | map and cursor |
| origin.OperationId, OriginHead, Edit, Write, EditReply, EditDelivery, OriginWindow | CaOrigin, tagged write stream, ca_edit result, ca_window run | origin publishes head and rows together |
| origin.OriginRefusal, StoreWhy, Display | ca_message with code and payload | delivery |
| origin.OriginPort.open/head/edit/read, OriginInterim.admit/admit_selected/uncertain_next, Uncertain, EditLink.PROJECTED, check_catalog | ca_open, ca_head, ca_edit, ca_window, ca_admit including catalog checks and projection flag, CaOrigin.uncertain | origin owns names, two indexes, fence and staged writes |
| source.View.list/record/option/text/boolean | ca_view_start, ca_view_row, ca_view_field, ca_input_field | caller lends reply |
| source.Plan.new/bound_number_keys/with_served_position/served_window/convert/convert_flat, NUMBER_KEY_MAX | ca_plan, ca_bound_numbers, ca_served_window, ca_convert with position flag, CA_NUMBER_KEY_MAX | plan owns field metadata, conversion stages rows |
| source.PlanRefusal, Refusal, Kind | status with field and row presence | conversion call |
| APART, Apart.validate, MAX_APART, DELETE_RECORD_BYTES, LOG_RECORD_HEADER | mark bit, ca_validate_apart and CA_ constants | catalog |
| Summary, Stored, Values, field_key, Apart.keys/stored/encode/decode/position | ca_summary, ca_field_key, ca_apart_keys, ca_stored, ca_encode_apart, ca_decode_apart, ca_apart_position | apart row call |
| Apart.fill_row/complete/same/fill, Puts, Apart.puts | ca_fill_row, ca_complete, ca_same, ca_fill, ca_field_puts, ca_apart_puts | staged row, borrowed batch |
| Access.read_many/visit, Apart.open/rows | CaAccess, ca_open_layouts, ca_access_step, ca_apart_rows, ca_rows_complete | caller supplies store contents or failure, K selects records and stages operations |
| Layout.is_paged/read/require_unmarked/edit | ca_is_paged, ca_layout_read, ca_unmarked, ca_layout_edit | layout call |

## Replay and evidence

From the lane root in Bash, with the supplied environment and populated
Cargo registry, run

```bash
source "$PWD/lane-env.sh"
export RUST_TREE="$PWD/rust"
cd laser/examples/exact3/store/collection-api
./check.sh
./check.sh bench
```

From another checkout, set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE, RUSTUP_TOOLCHAIN, K_PIN and EXACT3_PIN.
Run the same check.sh from any working directory. Use `./check.sh k`
for Lean verification with no Rust source tree. Build output goes in
`$CARGO_TARGET_DIR/collection-api`. The two dependencies under vendor/
are the unchanged text module from base 005 and the synchronous store
API at the commit in vendor/store-api/REVISION.

The standard check includes a mutation audit. Run it separately with `./check.sh audit`. It
uses kmutate on each first-party implementation file with seed 1 and
one fault per file where a candidate exists. This is a sample. Each copy builds K for
Wasm with Lean and checks the committed oracle/vectors.gz as well as
K-only tests. To repeat a file, append its name after audit. A standard
check regenerates the same vectors from Rust and compares all bytes.

oracle/stock.sh links unmodified Rust sources into a scratch workspace
and prunes unrelated workspace dependencies from the copied lockfile.
oracle/main.rs is test scaffolding linked against that crate and generated
bindings. The port itself requires neither. Build artifacts live in scratch.

A full check builds both profiles, runs the ten generated three-arm
suites and a private lease suite, verifies both targets with Lean, compares all recorded native
and Wasm answers, kills seeded faults, and runs unmodified Rust tests
against the integration adapter. It writes evidence.json only after the
checks succeed. Allow time for Pilot. `./check.sh --resume` can reuse
successful test and mutation logs when their K inputs, compiler pin and
logs match saved hashes. The stock and integrated Rust tests, generated
inputs, native and Wasm runs and Lean verification still rerun. A clean
checkout needs no previous outputs.

The scripts in oracle/ outside adapter/ contain 3,273 lines, including
the order file, K test drivers and the bench. oracle/adapter/ contains
257 lines. Neither count includes the compressed vectors, generated bindings, the reference
tests, scratch output or ported K. The reference source stays unchanged.
The private origin work observer instruments a scratch copy of origin.rs
to expose private visits and malformed state. The public oracle uses
the original library. Rust drivers save inputs and answers in
`$CARGO_TARGET_DIR/collection-api/vectors`. Each entry has an operation byte, three little-endian
u32s for input length, result code and answer length, then both byte
strings. The answer can include status details, counts and wire bytes.

| Operations | Reference behavior |
|---|---|
| 1–4 | Compatibility, permanent fields, digest parts and number text |
| 6–8 | Schema validation and order components |
| 11–20, 21–30 | Structural and checked packet codecs by record tag |
| 31–32 | Plan construction and counted source conversion |
| 40–47 | Origin admission, uncertainty, reopen, edits, reads, heads, damaged storage and work |
| 50–53 | Ordered edits, retain, ranges and bounded work |
| 54–56 | Field puts, summary round trips, layout reads and range probes |
| 57–60 | Page checks, encoding, malformed packets, positions and cuts |
| 61–62 | Forward View visits and formatted errors |

Repeated stateless pairs share a test. Stateful requests stay in order.
The native and Wasm drivers retain each complete history. Pilot can
restart the 1,440-case generated history from a previously checked Rust
window. The private scale inputs use smaller fragments in Pilot. See
research.md for the limits of these comparisons. Suite totals include
each linked module's K tests, so a suite total is a count of test
executions. The vector counts measure actual reference comparisons.
The two optimized K builds and both Wasm builds use the same test data.
The wide profile selects grouped ASCII checks and eight-byte copies in
the wire blob reader. This permits replay of the 4 MiB refusal in Pilot.

## Calling and ownership conventions

The sources are a fixed K join. oracle/order lists the modules shared by
the core suites. oracle/replay.py adds the forward protocol, messages,
ABI and replay drivers for complete builds. types.lsrk is the only file
declaring collection records. Generated raw handles are local to the current
session and require the right constructor. Do not retain references
across a reset. The first eight words are reserved, with next offset,
failure code and up to three details in the first five. Capacity refusal
13 is distinct from invalid wire data. A retry can lend a larger buffer
with the same live prefix. A trap discards the entire unpublished call.

A list starts with its length and holds scalar cells or object offsets.
Byte strings pack the payload little-endian within words. Packet numbers
use big-endian wire order. Collection metadata and plan inputs are
counted u32 sequences, as specified by ca_catalog and oracle/harvest.rs.
A map stores nonzero payload handles. ca_find and ca_next return the key
cell address, with the payload in the next cell. Any structural edit
invalidates a cursor. For a fallible entry supplier, call ca_find first
and insert only on successful supply. Set payloads use one. Retain
takes decisions in forward order after any requested value edits.

An origin owns CaOrigin and two byte-keyed maps. Admission initializes
the names and declaration. The operation supplied by the caller is also
the operation of the delivery. ca_edit returns zero for commit, 316
for reconciliation and a refusal code otherwise. The returned head is
in CaOrigin. The caller sets uncertain to 1 for applied or 2 for
unapplied. ca_window returns an ascending run of immutable references
which may be released by rewinding the read suffix. A committed turn
retains its new prefix until session reset. Deleting a row retires its
entry and leaves its old bytes in the session.

An Access caller lends the store's returned bytes and performs only
the requested read or visit. It must not publish the writes list until
the final successful state. A source view supplies one item at a time
until the K reader stops. A failed view resets its suffix. An absent
field is distinct from the explicit empty option.

## Integration scope

The adapter replaces digest_id, decimal conversion, both schema owner
checks, schema error display, all ten Record validators, permanent field
validation, shape digests, field_key and origin collection_id. It copies
data to the ABI, translates results and provides buffer space. For
Record validation, Rust serializes the typed input with Wire before
calling K. This boundary cannot represent an unwritable Rust value.
The original codec, ordered containers, origin storage engine and
source iterator still run in the integrated Rust crate. Passing the
dependent is evidence only for the replaced bodies. A whole-crate Rust
replacement is not claimed.
