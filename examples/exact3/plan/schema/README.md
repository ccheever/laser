# Format 7 schema group

The build script, digest implementation and five digest tests run through
K at rung 3. Row storage remains partial at rung 2. Rust still owns the
mutable vector at the Cargo boundary.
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
| build.rs main, Schema, Table, Field, Opcode, StdlibEntry, Codec | plan_schema_build, plan_schema_reason, PlanSchemaView, plan_schema_effect, plan_schema_section, plan_schema_assemble | K indexes canonical JSON, prepares companion arguments and schedules host calls. Emit only after shape, codec, reference and vocabulary checks. Other groups own collection, codec and code generators. |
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
| tests/digest.rs | oracle vectors and unchanged Cargo tests | Rust supplies reference inputs and expected answers. The integration boundary is described below. |

Run `./check.sh` in this directory. Use `./check.sh bench` for paired optimized
core ABI digest samples from the same format.json byte slice, including JSON
parsing. Alternate order and compare medians and paired spread. No adoption
on a loss or inconclusive evidence.

## Using the typed rows

For new consumers import the lead’s [shared records and operations](../shared/README.md).
The existing compiled store uses `./check.sh emit` for a verified scratch `typed.lsrk`. Join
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
Supply K_PIN or LASER_PIN from the compiler environment. The receipt
includes the executable hash and the version returned by rustc.
Use Python 3, Node, nm, kmutate on PATH and a compiler toolchain with
the wasm32 target. Without TMPDIR the runner uses a configured build
directory. Cargo library paths come from its JSON artifact messages.

* `./check.sh emit` needs no Rust source. It expands inputs/format.json.gz
  into scratch, emits the typed rows and constants, checks their hashes
  and verifies the joined native store and portable reader.
* `./check.sh` prints the location of a new scratch evidence.json.
  An existing checked-in receipt stays intact. When the lead removes
  that file in its scratch copy the runner supplies a fresh copy there.
  The check compares the expanded input and the
  decompressed oracle/vectors.gz with the reference and fresh Rust
  answers. It runs optimized native, forced-check sanitizer and Pilot
  replays, native capacity checks, the original build script against
  schema edits and two unchanged suites in a scratch Cargo overlay.
  The adapter also replays the Rust harvester with panic checks. A
  separate native check compares 10,800 digests with the Rust functions.
  Wasm must build the entire arena store and pass its capacity and row tests.
  The host runs the stock Cargo suites first and compares their observed
  counts with the overlay on the same machine.
* `./check.sh bench` prints raw per-call nanoseconds in Rust, K, Rust
  control and hosted Value order. It also runs a separate heap probe.
  Each arm starts from the same bytes. The hosted arm includes the
  cost of building and lending a Rust Value at the integration boundary.
* Run `python3 -B oracle/build_bench.py WORK` on macOS or Linux with the
  scratch directory printed by the full check. It builds both build
  scripts with optimizations and reports elapsed ns and peak resident
  bytes in 31 pairs after warmup. The two format.rs outputs implement
  different runtime bridges. This is a cost baseline only.

### Pinned reference and generated inputs

[The native generator](oracle/grammar.rs) uses seed 0x5c4820261215. Its
million iterations compare raw JSON parsing, each digest mode, the
compact and typed Value paths, codec parsing, schema generation, refusal causes,
vocabulary lookup, row decoding and bulk unpacking. It prints the first
difference. The reference uses the unmodified digest module, the original
build parser and validator, and the literal Rows body emitted by Rust.
It compares every digest bit and byte. The harness also checks all five
declaration types against the Rust derives on accepted input, and compares
the actual mutable loan with Rust on whole and ragged frames. JSON excludes NaN. Wire rows
preserve opaque bits, including signed zeros. No arithmetic NaN is
produced by these entry points.

[The edge checks](oracle/edges.rs) compare casing against the active Rust
toolchain on every scalar. [The bypass probe](oracle/bypass.rs) uses a
separate instrumented copy of the generated binding that records successful
returns from K. Each operation runs with its target skipped and then
with its return or destination changed after the call. The stock Rust
digest replacement and a Pascal bridge that discards a successful K
answer must both fail. The normal Cargo overlay links the plain binding.

### Mutation replay

The full check validates the [history](oracle/history.json) against the
compiler pin and binary SHA-256, source, join, vector and test hashes
and individual fault records. All units use 3214567e. A different host
OS or architecture requires local results. Supply the matching fresh
directories in SCHEMA_MUTATION_DIR or the check runs those units in
scratch and compares their faults and outcomes to the committed TSV.
Changing the compiler pin or the binary on the recorded host invalidates
the record.

After editing a unit or its fixtures run `./check.sh mutations STEM`
and update the corresponding records and hashes. SCHEMA_JOBS defaults
to two and is capped at two. Each file has at most 40 edits. The fast
stage uses fixed K probes before the larger replay. The runner prints
a scratch directory containing the summary, logs and TSV files.
Set SCHEMA_MUTATION_DIR to one or more such directories separated by
the platform path separator to compare a fresh run.

The mutation runner joins each disposable copy against the lead's shared
types and committed generated rows. It compares compressed Rust vectors,
output hashes, boundary conditions and short writes. The declaration-only
cursor has no candidates. See [results](oracle/mutations.tsv) and
[equivalence notes](mutation-survivors.tsv). The suite also runs 26
explicit mutations under all three backends. The native probes also
change the 128-table limit on both sides, the equal-range rule and
the opcode-only Stdlib exception. See [audit response](AUDIT-RESPONSE.md).
The immutable base snapshot and other groups are out of scope.

## Digest and descriptor calls

The portable build in scratch is schema.lsrk. Its source order is explicit
in oracle/check.py. Only import the emitter into a build job. For direct
digest calls join base snapshot 007 in the order fields, text, number,
radix, pull, ignore, json and digest, followed by cursor, hash, json and
digest here. Append value for typed inputs. The join removes imports and normalizes indentation in
scratch, preserving the snapshot bytes. Add codec, validate and descriptors after the lead types for
runtime schema queries. The base sources are unchanged under vendor/base.

`plan_schema_read(input,edit ends,edit dst)` returns the prose-free digest
input length, -1 for space or -2 for malformed input. Supply one u32 per input
byte for ends and enough room for canonical output, including any number
expansion. For validation use plan_schema_declarations, which retains
all keys including underscore-prefixed enum names. Pass its returned
prefix as s to plan_schema_validate. Zero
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
Status 1 requests space. Status 2 rejects malformed input or invalid
indexing. Table selection uses canonical JSON before prose removal.
Use the raw ABI to preserve that order. Missing extension and name keys
compare like null. Floating zero signs compare equal for selection and
remain distinct in hashed JSON.
`plan_schema_generate` modes 0, 1 and 2 emit typed K, Rust compatibility
source and K constants. A negative return discards the candidate.

## Compatibility boundary and size

The direct K tests exercise arena growth, edits and materialization.
In Cargo, K checks indices, unpacks lent bytes and steps iterators.
Rust owns the vector, its allocation, edits and the final typed values.
The unchanged Rust interface requires an actual mutable Vec loan. The
adapter retains that Vec or a static byte loan, converts projected cells to
the requested Rust types and supplies Rust trait plumbing and formatting.

K drives the build through `plan_schema_effect`. Resume with 0 and
success to start, then the completed operation and its outcome. Zero
stops a failed build. Operation 22 completes it. The other results
carry the request in the low word and the text length in the high word.
Rust performs stdout, std::fs and std::env calls and dispatches the
named companion generators. K selects each path and the write order.
The [driver probe](oracle/probes.py) compares Cargo output, all three
envelope files and the files left by interrupted builds with stock Rust.
[The product comparison](oracle/products.py) checks the generated
format.rs against stock on the pin and each accepted variant. It checks
public item kinds, names and counts, typed constant values, field types
and enum members. Nine items from the separate Rows bridge and the
extra Opcode::name account for the public surface difference. Cargo
exercises the differing method bodies. Both build scripts also run on
all refused variants. The check compares Cargo messages, the collection
files actually published and the cause from stderr.

On a schema refusal, call [plan_schema_reason](reason.lsrk) with the
same bytes. A positive return gives the UTF-8 byte count in dst and
stage[0] names the failing driver operation. Operation 7 reports a
schema failure. Operation 17 reports the codec table limit after the
three collection writes. Zero means valid and minus one needs more
scratch or output space. The cause preserves rejected names including
escapes. The comparison omits panic locations, assertion dumps,
backtraces and OS or serde suffixes after the stock expect text.

`plan_schema_build` returns the compatibility source length and publishes
the companion arguments on success. Discard both on a negative result.
It indexes the validated declarations once for source, field selection,
defaults, table digests, enum order and Stdlib. The [handoff](handoff.lsrk)
writes counts, digests, booleans and string lengths into a u64 slice.
String bytes occupy a parallel UTF-8 pool. Missing or null extensions
use u64::MAX. The bridge converts this stream to the original argument
types for codec.rs and check_code.rs. The separate opcode and stdlib
tails let the differential reader check every field. The build calls
the envelopes group's plan_env_build directly. The adapter has no serde
derives or JSON reader. The original derives remain in the oracle.

The digest adapter lends pairs of u64 words in preorder and a UTF-8 pool.
The first word names null, false, true, unsigned, signed, binary64, string,
array or map using tags 0 through 8 in that order. The second is the
numeric bit pattern, string length, element count or pair count. A map
has one string key node and one value subtree per pair in the input
BTreeMap order. Mode 2 takes two consecutive roots, table then opcodes.
The other modes take one root. Only use this interface for ordered,
unique maps as represented by Value. K owns spelling, quoting, punctuation,
envelope construction, selection, prose removal and hashing.
plan_schema_cells_digest uses two scratch buffers and the token index
for its stack. Compact caller documents use plan_schema_value_digest.
Raw JSON keeps the serde source limit of 127 containers.

The production K files contain 2,250 lines excluding vendor, tests and
generated code. The four Rust adapter files contain 555 lines.
The remaining harness contains 4,013 lines across check.sh and the
top-level Rust, K, JavaScript and Python files under oracle.
Only the native adapter runs through Cargo. The Wasm store test calls
the compiled arena-backed export and checks the bytes before and after
each call, including refusal and retry.

### Remaining vector loan

With the environment for the full check, run
`python3 -B repro/compare.py` separately. It tests the same copy,
edit, swap, take and append sequence in the emitted Rust module and
in a K consumer of the shared table API. The last step checks the
compiler refusal for the [arena return](repro/row_loan.lsrk).
The positive K test keeps storage in one plan session. The Rust API
can give the caller an independently owned growable vector.
