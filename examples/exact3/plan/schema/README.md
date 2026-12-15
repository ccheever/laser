# Format 7 schema group

Experimental port of three generator sources and the five digest cases.
See [coverage](coverage.csv), [evidence](evidence.json) and the
[measurements](research.md). Shipping Rust stays in place.
Load base text once before the lead's reader, then join in PLAN.md order.
The input owner lends UTF-8 for a synchronous build. The build owns its
canonical bytes, index, scratch and unpublished output. Publish only after
validation and successful generation. Discard scratch on failure or trap.
No mutable globals. The plan session owns table descriptors and cell arenas.
It retains static input through all lent reads and drops stores on release.

| Rust surface (families expand over format.json) | K interface | State and publication |
|---|---|---|
| build.rs main, Schema, Table, Field, Opcode, StdlibEntry, Codec | plan_schema_read, plan_schema_validate, plan_schema_generate | Build indexes canonical JSON. Emit only after shape, codec, reference and vocabulary checks. Other groups own collection, codec and code generators. |
| digest, core_abi_digest, table_digest | plan_digest, plan_core_abi_digest, plan_table_digest | Build strips prose, selects declarations and hashes in private storage. Publish one little-endian u64 on success. |
| FORMAT_DIGEST, FORMAT_VERSION, MAGIC | PLAN_FORMAT_DIGEST, PLAN_FORMAT_VERSION, PLAN_MAGIC | Generated immutable constants |
| Every enum including Stdlib, ALL, from_wire, name, from_name | `Plan<Name>.wire`, plan_schema_count, plan_schema_name, plan_schema_lookup | Sorted enum descriptors and declared variant bytes. Invalid lookup returns PLAN_NONE. |
| Stdlib arity, localized, params, min_arity, defaults, omitted, returns, StdlibDefault::{Number,Str} | plan_stdlib_arity, plan_stdlib_localized, plan_stdlib_params, plan_stdlib_min_arity, plan_stdlib_defaults, plan_stdlib_omitted, plan_stdlib_returns, PlanStdlibDefault | Build owns parameter and result spans, default tags and locale flag. |
| Opcode ALL, from_wire, Debug, operands, requires_pages, Operand::{U8,U16,U32,F64,Str,Enum,Idx} | PlanOpcode.wire, plan_schema_count, plan_schema_name, plan_opcode_operands, plan_opcode_requires_pages, PlanOperand | Declaration order defines byte. Names and operand targets belong to schema. |
| All <T>Id, <T>Range, iter, is_empty | u32, PlanRange, plan_range_iter, plan_range_is_empty | Validated plan indices. Caller owns cursor. |
| Plan, header fields, strings, code, data and each table, every <T>Row and field, Plan::<singular> | PlanHeader, lead's PlanStrings, byte arenas, Arena[PlanTable], Arena[u64], `Plan<T>Row`, plan_<table>_read | Caller passes descriptor, cells, static data and validated index. Wire bits retained. |
| Plan::str, code, bytes, each_code, each_bytes_mut | lead pool get, PlanCode/PlanBytes spans, plan_schema_visit | Session retains pools. Walk fields then rows, editing only owned cells. |
| rows::write, Row::WIDTH, read, Rows, Default, lent, len, is_empty, get, iter, to_mut, is_lent | plan_schema_generate, PlanTable.wire_size, plan_rows_new, plan_rows_lent, rows, plan_rows_get, plan_rows_iter, plan_rows_materialize, lent | Only a validating decoder may lend bindings/nodes. First edit copies the entire table. Failed allocation rolls back the private suffix. |
| RowsIter::next, next_back, size_hint, ExactSizeIterator, Rows::{Clone,Debug,PartialEq} | PlanRowsIter, plan_rows_next, plan_rows_next_back, plan_schema_remaining, plan_rows_copy, plan_rows_equal and ordered projections | Caller owns cursor, cloned cells and diagnostic sink. |
| Vec edits and to_mut edits | plan_<table>_append, plan_<table>_replace | Exclusive descriptor and cell loans. Commit after successful reservation. |
| tests/digest.rs | oracle vectors and unchanged Cargo tests | Rust owns inputs and expected answers only. |

Run `./check.sh` in this directory. Use `./check.sh bench` for paired optimized
core ABI digest samples from the same format.json byte slice, including JSON
parsing. Alternate order and compare medians and paired spread. No adoption
on a loss or inconclusive evidence.

## Using the typed rows

Run `./check.sh emit` to produce a verified scratch `typed.lsrk`. Join
`wire.lsrk`, `rows.lsrk`, scratch `constants.lsrk` and scratch `typed.lsrk`
in that order after the lead's pool. The constants file supplies the
core digest, `PLAN_DIGEST_<UPPER>` for each table, version, magic and
plan_schema_{base,component,frames,paginated,core,optional,all}_mask().
For table name N (plural, as in JSON) use `PLAN_TABLE_<UPPER>`,
`PLAN_LAYOUT_<UPPER>` and the following calls. T is the Pascal case name.

```text
plan_rows_new(layout) -> PlanTable
plan_rows_lent(edit t, data, span, layout) -> bool
plan_rows_materialize(edit t, edit cells, data, layout, limit) -> bool
plan_N_read(t, cells, data, id) -> PlanTRow
plan_N_append(edit t, edit cells, data, value, limit) -> bool
plan_N_replace(edit t, edit cells, data, id, value, limit) -> bool
```

Pass `data: Slice[u8]` for lent bytes (empty for owned), `cells:
Arena[u64]` and `limit: u32` in total arena cells. Use `PLAN_NONE` for
no logical cap. The typed read requires a validated ID and store. For
unchecked indices use plan_rows_get with an editable cell slice, which
returns false on refusal. The session releases superseded runs with the
arena. Append in table order when possible to avoid relocating runs.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and a scratch TMPDIR.
The full check and benchmark also need CARGO_TARGET_DIR, RUST_TREE
(the Exact3 checkout), RUSTUP_TOOLCHAIN=1.100.1 and an offline Cargo
registry. For an exported reference tree set EXACT3_PIN to its commit.
The runner resolves the compiler commit by running Git from the binary
directory. If the executable lives elsewhere, set LASER_REPO to its
source checkout. Use Python 3, Node, system ar and a compiler toolchain
with the wasm32 target.

* `./check.sh emit` needs no Rust source. It expands inputs/format.json.gz
  into scratch, emits the typed rows and constants, checks their hashes
  and verifies the joined native store and portable reader.
* `./check.sh` prints the location of a new scratch evidence.json.
  No tracked file changes. It compares the expanded input and the
  decompressed oracle/vectors.gz with the reference and fresh Rust
  answers. It runs optimized native, forced-check sanitizer and Pilot
  replays, native capacity checks, the original build script against
  schema edits and two unchanged suites in a scratch Cargo overlay.
  The freestanding arena build is a separately reported compiler probe.
* `./check.sh bench` prints raw per-call nanoseconds in Rust, K, Rust
  control order and runs a separately instrumented heap probe.

### Mutation replay

After `./check.sh emit`, set PLAN_GENERATED to the printed typed file's
parent directory. Set PLAN_SHARED to the absolute path of this group's
parent so each disposable copy can read the frozen declarations. From
this group directory run the following for each top-level implementation
file. Keep the TSV in scratch.

```sh
export PLAN_SHARED="$(cd .. && pwd)"
for file in *.lsrk; do
    kmutate "$file" --root . --run "python3 -B oracle/mutate.py $file" \
        --out "$TMPDIR/${file%.lsrk}.tsv"
done
```

A survivor makes kmutate exit nonzero. Compare the results with
[the equivalence notes](mutation-survivors.tsv). The implementation
set excludes the immutable base snapshot and the lead's sources.
The native mutation runner joins the file under test in the disposable
copy. It uses compressed Rust answers for rows and digests and checked
output hashes, boundary cases and short writes for generation. The
output hashes lock the text of the port's emitters. The Rust and Cargo
comparisons separately check behavior. With the full check, the
metadata replay runs on all three arms.

## Digest and descriptor calls

The portable build in scratch is schema.lsrk. Its source order is explicit
in oracle/check.py. Only import the emitter into a build job. For direct
digest calls use base snapshot 002 text, number, json and digest followed
by cursor, hash, json and digest here. Flatten vendor imports for explicit
targets. Add codec, validate and descriptors after the lead types for
runtime schema queries. The base sources are unchanged under vendor/base.

`plan_schema_read(input,edit ends,edit dst)` returns the compact byte
count, -1 for space or -2 for malformed input. Supply one u32 per input
byte for ends and enough room for canonical output, including any number
expansion. Pass the returned prefix as s to plan_schema_validate. Zero
accepts the schema. Codes 3 through 9 reject version, enums shape, tables,
header, variants, opcodes and stdlib respectively. Use only the validated
prefix and its matching token ends for descriptor queries. A missing token
is s.len. A failed ordinal lookup returns PLAN_NONE. plan_schema_nth
takes an ordinal and returns a token. Operand kinds follow codec.lsrk,
with name pointing at the target's first byte when present. The visit
cursor starts at (0,0). After each success front gives the table and
back minus one the field. Iterate its rows before continuing.

`plan_digest`, `plan_core_abi_digest` and `plan_table_digest` take compact
bytes and a disjoint editable message buffer. Core and table additionally
take ends. Table takes the table-object and opcode-array token offsets.
Check PlanSchemaDigest.ok before using bits. The scalar ABI
`plan_schema_digest` takes raw JSON, modes 0, 1 or 2 respectively and
a table ordinal for mode 2. It writes one u64 only on status zero.
`plan_schema_generate` modes 0, 1 and 2 emit typed K, Rust compatibility
source and K constants. A negative return discards the candidate.

## Compatibility boundary and size

The K port owns row projections, table growth, iteration and materialization.
The unchanged Rust interface requires an actual mutable Vec loan. The
adapter retains that Vec or a static byte loan, converts projected cells to
the requested Rust types and supplies Rust trait plumbing and formatting.
The build adapter retains the pin's type declarations for the other groups'
generators and calls their unchanged Rust bodies for collection, table IDs,
codec and bytecode checks. The digest adapter serializes an incoming Rust
Value for the K byte interface. K parses and canonicalizes that input again.
This scope excludes the rest of exact-plan. Only the hosted native adapter
went through Cargo. The Wasm reader uses slices and has no arena owner.

The handwritten K sources total 1,522 lines excluding tests, vendor and
scratch output. Scaffolding is separate from port coverage.

| Scaffolding | Lines |
|---|---:|
| Rust harvest, emit, boundary, benchmark and heap probe | 381 |
| Rust integration adapters | 312 |
| K tests including the budget probe | 539 |
| Python runners, layout and validation fixtures | 727 |
| Node Wasm checks | 68 |
| Shell entry | 5 |
