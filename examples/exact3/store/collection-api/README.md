# exact-collection-api in Laser K

This experiment targets Exact3 fa6a2bcc. The interface below is the port
plan. See coverage.csv for implementation status. Rust remains the shipping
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
| RecordEdit | tagged name/value operation | borrowing visitor |
| Holding, Scalar, Field, Projection, Source, Collection, Descriptor, ORDER_KEY_OVERHEAD | schema nodes, numeric tags and CA_ORDER_KEY_OVERHEAD | session catalog |
| Descriptor.collection, bound, validate, validate_with_local_collections, DescriptorError and Display | ca_collection, ca_bound, ca_schema with local flag, diagnostic code and payload | catalog call |
| Field.check, Collection.key_ascending, check_origin_order, position, check_set, merge | ca_check, ca_key_ascending, ca_check_origin_order, ca_position, ca_check_set, ca_merge | projection call or edited row |
| order_component, Collection.key, key_with_limit, prefix_key, position_key, cut_key, span | ca_component, ca_key, ca_key_with_limit, ca_prefix_key, ca_position_key, ca_cut_key, ca_span | key scratch or returned bytes |
| digest_id, origin.collection_id | ca_digest_id, ca_collection_id | K SHA-256 streaming state |
| DurabilityClass.is_sole_copy/is_sourced, CollectionEvolution | CaDurability and CaEvolution with range and presence | caller values |
| FormatRange.new/is_valid/reads/check_rollback_compatible, EvolutionError | CaRange, ca_valid, ca_reads, ca_rollback and error payload | caller values |
| validate_permanent_field_numbers, shape_digest_by_field_number | ca_permanent, ca_shape_digest | temporary sorted field index |
| ordered.Map, Set, new, default, len, is_empty, clear, first_key_value | ca_map and count, ca_clear, ca_first | K leaf directory |
| get, get_mut, contains, Index, remove, insert, get_or_insert, get_or_try_insert, add, pop_first | ca_find, ca_remove, ca_insert, lazy find then insert, ca_pop_first | map owns slots, caller owns referenced objects |
| iter, keys, values, range, retain, IntoIterator, Extend, FromIterator, From array, PartialEq | ca_range and double-ended cursor, retain by key, bulk insertion, ordered comparison | map and cursor |
| origin.OperationId, OriginHead, Edit, Write, EditReply, EditDelivery, OriginWindow | operation, head, write nodes, delivery and window | origin publishes head and rows together |
| origin.OriginRefusal, StoreWhy, Display | refusal code, payload and message | delivery |
| origin.OriginPort.open/head/edit/read, OriginInterim.admit/admit_selected/uncertain_next, Uncertain, EditLink.PROJECTED, check_catalog | ca_open, ca_head, ca_edit, ca_read, ca_admit with projection flag, ca_uncertain, ca_check_catalog | origin owns names, two indexes, fence and staged writes |
| source.View.list/record/option/text/boolean | tagged forward input cursor | caller lends reply |
| source.Plan.new/bound_number_keys/with_served_position/served_window/convert/convert_flat, NUMBER_KEY_MAX | ca_plan, ca_bound_numbers, ca_served_window, ca_convert with position flag, CA_NUMBER_KEY_MAX | plan owns field metadata, conversion stages rows |
| source.PlanRefusal, Refusal, Kind | status with field and row presence | conversion call |
| APART, Apart.validate, MAX_APART, DELETE_RECORD_BYTES, LOG_RECORD_HEADER | mark bit, ca_validate_apart and CA_ constants | catalog |
| Summary, Stored, Values, field_key, Apart.keys/stored/encode/decode/position | summary and write vectors, ca_field_key and ca_apart_* | apart row call |
| Apart.fill_row/complete/same/fill, Puts, Apart.puts | ca_apart_* and field index | staged row, borrowed batch |
| Access.read_many/visit, Apart.open/rows | K store view, ca_apart_open, ca_apart_rows | caller supplies store contents or failure, K selects records and stages operations |
| Layout.is_paged/read/require_unmarked/edit | ca_is_paged, ca_layout, ca_unmarked, ca_layout_edit | layout call |

## Replay and evidence

From the lane root in Bash, with the supplied environment and populated
Cargo registry, run

```bash
source "$PWD/lane-env.sh"
cd laser/examples/exact3/store/collection-api
./check.sh
./check.sh bench
```

oracle/stock.sh links unmodified Rust sources into a scratch workspace
and prunes unrelated workspace dependencies from the copied lockfile.
oracle/main.rs is test scaffolding linked against that crate and generated
bindings. The port itself requires neither. Build artifacts live in scratch.

The original differential driver and revised vector harvester live under
oracle/. The first revision of the three-arm runner handles rollback,
shape, digest, decimal, schema and structural packet vectors. The driver
writes scratch/vectors before building K. Only the distinct_replayed
field of evidence.json counts the vectors executed by laser test.
The first revised harness has 1,138 lines before adding the replay runner.
No integrated adapter is claimed at this checkpoint.
