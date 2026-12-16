# exact-plan parallel implementation

This split covers the 41 assigned files at fa6a2bcc. The coordinator can
branch the groups independently. The lead alone edits `types.lsrk` and
the aggregate README, coverage and research here. Each other writer owns
a directory named by its group, including its own tests, oracle, notes
and coverage rows. Merge those rows by Rust path into aggregate.csv at integration.
Each coverage.csv lists only its writer's files, once. Keep the three
lead files at the root and the envelope and codec ledgers in their
respective directories. The aggregate retains the 41 assignment counts. Never
mark a build source complete on the strength of frozen output. Keep
the schema inputs in the pinned Exact3 tree read-only.

## Frozen shared file

Use types.lsrk at SHA-256
`56c6fa004b608f50f6f913f11d860621bbcc18fe888dd2f83e8439497d016ce6`.
It holds all 131 shared records and four sums, including the 60 typed
row projections. Other writers supply functions. Do not fork the file.
The lead coordinates any future shared layout change. Keep scratch
state local to each group. The row declarations record the pin's schema
contract and confer no generator coverage. Field order and names come
from tables/format.json. Represent a generated enum by its checked
wire byte, a table ID by an index into that table and a range by two
u32s. K type privacy applies at the joined module boundary.

## Build and state

Use `./check.sh build` for the native libraries. oracle/groups.py
collects the base modules once and reads each group's order file when
present. It joins the function bodies into one scratch consumer in
the order below and extracts the eligible declarations and page
functions into sibling modules as described under Native imports. Native
imports at 2f0700f0 cover flat integer records. The shared types include
nested records and booleans. Begin with types.lsrk then the lead's
entry.lsrk, reader.lsrk, writer.lsrk, debug.lsrk and pool.lsrk.
Add only the group dependencies needed, with constructors before
callers. Put tests last.
Every declaration starts with Plan, PLAN_ or plan_ (test_plan_ for the
test runner). Private helpers include the group name. Use explicit
arguments for every store. No module-level mutable state.

The shared file defines copyable descriptors. A descriptor never owns a
pointer. The K session that creates a store holds its arenas, passes a
read loan or exclusive edit and drops the arenas at scope exit. For
persistent calls the same state belongs in one session owner. Capitalized
store names below are logical bundles of parameters, never records
containing arenas. Keep cross-file functions usable in a joined module,
with scalar/slice entry points for standalone testing.

| Store | Contents and publisher | Release and refusal |
|---|---|---|
| Input | Caller lends immutable Slice[u8] for one synchronous operation. PlanReader has pos, error and sticky flag. PlanBytes and PlanCode carry distinct offset/len pairs. | Caller retains bytes through every use of a lent span. For a suspended or persistent job materialize bytes in the session first. Never retain a slice in a row. |
| Writer | One K Arena[u8] per stream. Lead owns append, rollback and extraction. Success publishes its new length. | Preflight arithmetic, pop the entire attempted suffix on failure, leave earlier bytes and permit retry. The creator drops the arena. |
| Strings | Session owns PlanStrings metadata, Arena[PlanText] by ID and Arena[u8] for owned bytes. Decode publishes after validating count and every UTF-8 span. An explicitly lent text refers to Input. | Refusal discards private suffixes. Materialize before editing pooled contents. Preserve IDs and distinguish empty from absent. Cache identities are session-scoped, expired on replacement. Session drops both arenas. |
| Schema | Schema compiler owns the JSON tree, canonical byte stream, masks, name and operand tables. Publish only validated, immutable tables. | Build scope discards the entire candidate on refusal. Only the two JSON tables define wire order. |
| Plan | A PlanHeader, Strings, code and data stores, Arena[PlanTable] in schema order and owned Arena[u64] of cells. A table has first cell, rows, width in cells, optional lent byte range and wire row size. | Decoder or builder owns a separate candidate until validation succeeds. Materialize a lent table in full before first edit. Release candidate on refusal or cancellation. Old publication stays live until all its synchronous readers finish. |
| Values | PlanValue (two u64 words), shared text and item handles into a K value store. One value owner controls the free list, references, UTF-8, node and byte allowances and child order. | Reserve all links before incrementing references. Roll back adopted children on failure. Release recursively through an explicit work list on last hold. Never persist raw addresses. |
| Code and builder | Assembler owns its Writer, labels and patches. Builder owns private Plan, intern indices, delayed design strings and type chains. | Resolve patches before publishing a body. Finish interns delayed strings then validates, transfers the plan and drops indices. Discard candidate on failed finish. |
| Collection | One owner holds an inner Plan plus PlanDeclaration, site, entity, order and pointer arenas, optional served, paging and account records. Only this owner publishes the validated pair or transfers the Plan. | Check framing and name before dependent reads. Keep work counters across refused attempts, including shared site access. Release staging, classification cache and child stores on disposal. |
| Launch, message, surface | Each derivation owns its own result arena, string copies, lookup indices and work counters. Input Plan is read-only. | Publish only complete rows. Preserve decided gates and charged visits on refusal. Drop the whole launch set on the ninth row per oracle. Release temporary maps and stacks even on cancellation. |

PlanRange is start/len. Cells hold zero-extended wire bits (including i32)
or a pair with offset/start low and length high. Optional row IDs use
PLAN_NONE (0xffffffff). Use PlanStrId for interned text and PlanIconPathId
only for icons.path. Use a typed row at the accessor boundary. The schema
group owns accessors and validates the frozen types against its input.
A PlanMask has low and high u64 halves. All wire float payloads travel
as raw u64. Counts indexing a slice or arena are u32, byte totals and
credits u64. Prove a range with subtraction before adding. Traversals use
explicit stacks or bounded cursors in place of recursive closures.

PlanError is a tagged record. Zero means success. Preserve all variant
payloads, including CodeError, the first offending pc, expected/actual
digests, row, field, and needed/available. PlanStatus and PlanAdmission
are closed sums. Data-bearing alternatives use a checked tag plus fields.
Use a PlanProgress for work with budgets. Each attempt charges at the
Rust charge point, even when later refused. Return ordinary refusal,
completed prefix and balance together. On trap throw away the unpublished
job, treat its charge as unknown and never resume its edited cursor.
Cancel releases a private job without publishing. A retry gets fresh
scratch and the last committed version.

## Writers and dependency order

Paths are relative to plan/. The rightmost column is the interface
provided to later groups. Methods and field names expand in README.md.
An edit of a store means passing each mutable component with `edit`.
Groups may implement leaf operations and run fixture tests before a
prerequisite lands. No second implementations of a prerequisite in the
integrated source.

| Group | Exclusive Rust paths | Needs | K interface |
|---|---|---|---|
| lead | src/entry.rs, src/bytes.rs, src/pool.rs | shared types | plan_entry_identifier(value), plan_utf8(data,offset,len), plan_reader_new(), plan_reader_u32(edit r,data) and peers, plan_writer_u32(edit dst,v) and peers, plan_strings_decode(edit pool,edit spans,edit owned,edit r,data,lent,nonempty), get, push, extend, set and iteration |
| schema | build.rs, build/digest.rs, build/rows.rs, tests/digest.rs | lead | plan_schema_read and plan_schema_validate over format.json, plan_core_abi_digest and plan_table_digest, typed Plan…Row accessors over the Plan store, enum, opcode and stdlib descriptors. Include strict K JSON and SHA-256. Supply row read, materialize, append and replace before codecs. |
| envelopes | build/collection.rs, build/account_origin.rs | schema | plan_collection_schema over collection.json and schema. Emit envelope constants, layout offsets, name and site field readers/writers for declaration, served, projected, account and paging blocks. |
| code | src/asm.rs, src/bytecode.rs, build/check_code.rs, src/unsettled.rs | lead, schema | plan_asm_finish, plan_bytecode_decode(edit r,data), plan_check_code over PlanCode and admitted mask, plan_read_code_in, plan_is_literal. Return PlanInstruction or pc/error. Export instruction walk, page projection and operand checks. |
| values | src/shared.rs, src/value.rs, src/mismatch.rs, src/page.rs | lead, schema | plan_value_from_bytes_bounded, plan_value_encode, plan_value_conforms, plan_mismatch, plan_page_field. Expose retain/release for shared strings and items. Port exact-num subset locally if needed. |
| texts | src/strings.rs, src/i18n.rs, src/surface_arguments.rs | lead, schema | plan_validate_texts, plan_fill, plan_compile_message and plan_compiled_message_evaluate, plan_declared, plan_undeclared. Return ordered spans, issues or first error. |
| semantics | src/lib.rs, src/components.rs | schema, code, values, texts | plan_validate_semantics and plan_validate_components over staged Plan, plan_list_maximum, plan_pagination, source predicates, design edits and lookups. Implement redecode after codec. Lead supplies the shared error/ID layouts. |
| codec | build/codec.rs | schema, code, semantics | plan_decode_admitted, plan_encode, plan_structure and plan_validate. Expose header/directory scan separately for collection body readers. Invoke semantics last. Preserve static lending, error order and remapping inside overlapping bodies. |
| builder | src/builder.rs | schema, code, values, codec | plan_builder_new, plan_builder_from_plan, typed append and edit operations, plan_builder_finish. Publish only validated Plan. |
| format | tests/format.rs, tests/query.rs, tests/list_maxima.rs, tests/support/collection_symbols.rs | builder, codec | Rust fixture harvesting and K replay, all format pins, malformed cases and selected/unselected link inspection. Share the symbol probe with collection tests. Lead supplies the Reader count differential fixture. |
| collection | src/collection.rs, src/collection/body.rs, src/collection/write_sites.rs | envelopes, codec | plan_collection_plan_decode and encode, declaration checks, plan_collection_plan_set_fields, body guard and normalized plan transfer. Keep feature-dependent site counters. |
| account | src/collection/account.rs, src/collection/paging.rs, src/units.rs | collection | plan_collection_plan_decode_with_account, plan_collection_plan_decode_with_paging, plan_resource_sources, plan_units_each_unit. Own form-url decoding in K, cache classification and expose counters. |
| collection_tests | tests/collection.rs, tests/collection/projected_order.rs, tests/collection_add_id.rs, tests/collection_allocation.rs, tests/served_extended.rs | format, account | Rust collection vector harvesting and K replay, allocation and work probes, wire mutations, error precedence and symbol assertions |
| launch | src/launch_set.rs, tests/launch_set.rs | schema, code, values, builder for integration tests | plan_launch_set_derive_by, plan_launch_set_derive, plan_is_readonly_graphql_document, visit counters, kept gates and exact refusal order |

Avoid a cycle by placing table-only helpers (pagination, maxima, source
lookups) before code and values, then the validators, then the decoder,
then redecode and builder finish. The schema group invokes the declared
generation entry points for codecs and envelopes only in a final build
driver. Per-group checks can consume matched fixture bytes from the Rust
oracle. Those bytes cannot stand in for a K generator in a complete row.

## Integration checks

Harvest the inputs of every relevant Rust case and fixture first.
Keep the tests unchanged in Rust. Link the unmodified crate for expected
values and add seeded and boundary cases. Replay the vectors under
laser test before assigning a differential rung. Keep separate K tests
only for private state and misuse. Require seeded mutations to fail in
the intended checks. A test file gets replayed only after every case
runs against K. Hand the lead per-file evidence and command counts for
check.sh and evidence.json. Rung 1 requires Lean and a build, rung 2
adds differential replay and mutations. For rung 3 the adapter must
bypass the claimed Rust bodies in the unchanged crate suite and a real
dependent suite. Only the coordinator sets rung 4. Reserve timing for
one named workload in check.sh bench.

Run Cargo offline and locked. Include owned and static paths, output
sentinels, work counters, malformed tails and retry after capacity
refusal. Report unsupported paths with a standalone compiler probe.
From 9d7587d8 internal arenas build on freestanding Wasm. Keep every
owner within a call. Replay allocating writer and pool vectors with
the same Rust expectations on both targets. Refresh memory views
after calls that can grow Wasm memory.

## Native imports at 9d7587d8

Keep the original single-file layouts as the only editable definitions.
For native builds run oracle/records.py on the assembled scratch source.
It checks each record independently, then builds a provider with all
48 accepted flat integer declarations and a consumer that constructs
every one. It writes fields.lsrk with public visibility and imported.lsrk
with the same declarations removed and a direct import of the names in
use. No reordering, widening or renaming of fields. Build the latter
with `laser build imported.lsrk --target=native64 --release --lean --static-lib libimported.a`.
The argument of records.py is the path to the joined .lsrk file.
The aggregate check also builds the standalone join for comparison.

A group using only the eligible records locally can import just those
names from fields.lsrk, as demonstrated with values/scalar.lsrk and
values/page.lsrk. That pair needs PlanPage, PlanValue and the shared
constants PLAN_NONE and PLAN_INLINE_CAP. Eligible parameters and
results now cross module boundaries. records.py extracts the first
three functions from values/page.lsrk into page_bits.lsrk. It imports
PlanPage from fields.lsrk. The consumer imports plan_page_from_bits
and plan_page_in_background from page_bits.lsrk and leaves the scalar
ABI in the caller. page_user.lsrk exercises the same imports on Wasm
and native. Private and nested records, boolean fields and sums still
require a join. Use the standalone join for three-arm tests. Use vendor/base snapshot 006 in the order
fields, text, number, radix, pull, ignore, json, digest and table. The common
build strips sibling imports and converts the two-space indentation
of digest.lsrk into tabs in the temporary source. The root and
schema copies match byte for byte. Standalone code and texts checks
keep their original snapshots. The common join verifies the hashes
of those older modules before selecting the shared copy.
Nested Exact3 crates such as plan/observe have their own owners and gates.

## Record imports at 3214567e

The import experiment above now accepts all 131 shared records, as
`pub record` declarations: flat, nested, with bool fields, as
parameters and as results, on native64 and on wasm32. It previously
accepted 48. oracle/records.py runs the experiment on every combined
check and `./check.sh build` (evidence.json, `imports`). It removes
each record declaration from the joined source and imports it from a
provider module, then builds the result (imported.lsrk, 118 records in
use) on both targets with the Lean check. The combined check also
replays the 10,521 entry cases against imported.wasm, as it does
against all.wasm. Layouts and names do not change: the provider is
types.lsrk's declarations with `pub` added. shared/records.lsrk is the
same set, published.

The recipe:

- A group's own K and its tests import every shared record from
  shared/records.lsrk, `from "records.lsrk" import PlanBytes, ...`,
  rather than joining types.lsrk. Its Plan operations come from
  shared/rows.lsrk, tables.lsrk, plan.lsrk, builder.lsrk, values.lsrk
  and stdlib.lsrk. semantics (oracle/shared_join.py) and schema
  (oracle/imported.lsrk) do this now.
- The crate's joined build stays a join for what cannot cross a file:
  - constants, because `pub const` is refused;
  - private sums, because `pub sum` is refused;
  - functions that pass a `Slice` of a record with a bool field;
  - each group's private records and functions.

  BLOCKERS.md, "## Friction", "What still forces a join at 3214567e",
  has a minimal K file for each.

## Joining generated accessors

After schema/wire.lsrk and schema/rows.lsrk include generated/constants.lsrk
and generated/typed.lsrk once. These two checked-in files are outputs of
the K schema generator on the schema group's format.json.gz. The root
gate compares them with fresh native and Wasm output. The semantics
oracle consumes both generated files directly. Place semantics/paths, sources, components
and topology before code, values and texts. Keep texts/requests.lsrk
immediately after texts/hour.lsrk. The remainder of semantics/order
follows texts. The ordered list is assembled in oracle/groups.py.
