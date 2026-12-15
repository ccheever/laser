# Plan code group

Experimental port of four exact-plan files at the pin in PORTING.md.
See [coverage](coverage.csv) and [evidence](evidence.json) for the tested scope.
The lead's types.lsrk owns the shared layouts. All positions are u32,
number payloads are raw u64 and PLAN_NONE marks absent indices.

## Ownership

* A K assembler owns its byte writer, labels and patches. Append refuses
  without publishing a suffix. Finish checks all patches before publishing
  Return and the resolved bytes. Cancel drops the private arenas.
* A reader borrows bytes for one synchronous operation. It advances only
  past complete fields. A decode error carries the instruction start.
  The caller retains the Plan and all frame, table and code storage.
* K owns temporary traversal stacks, visited sets, jump lists and query
  key construction. Release them on every exit. Output belongs to the
  caller after success. Discard unpublished state on a trap.
* Schema generation consumes ordered enum and table descriptions at
  build time. K validates and binds operands. The module lends immutable
  descriptors to the assembler, decoder and validator.

### src/asm.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Label` | `PlanLabel` | assembler |
| `Arg` | `PlanArg` · `U8`, `U16`, `U32`, `F64`, `Str`, `Enum`, `Idx` | assembler |
| `Asm` | `PlanAsm` | assembler |
| `Asm::new` | `plan_asm_new` | assembler |
| `Asm::position` | `plan_asm_position` | assembler |
| `Asm::op` | `plan_asm_op` | assembler |
| `Asm::number` | `plan_asm_number` | assembler |
| `Asm::bool` | `plan_asm_bool` | assembler |
| `Asm::str` | `plan_asm_str` | assembler |
| `Asm::load_slot` | `plan_asm_load_slot` | assembler |
| `Asm::load_derive` | `plan_asm_load_derive` | assembler |
| `Asm::load_resource` | `plan_asm_load_resource` | assembler |
| `Asm::load_param` | `plan_asm_load_param` | assembler |
| `Asm::load_item` | `plan_asm_load_item` | assembler |
| `Asm::load_index` | `plan_asm_load_index` | assembler |
| `Asm::load_bound` | `plan_asm_load_bound` | assembler |
| `Asm::field` | `plan_asm_field` | assembler |
| `Asm::record` | `plan_asm_record` | assembler |
| `Asm::list` | `plan_asm_list` | assembler |
| `Asm::native_props` | `plan_asm_native_props` | assembler |
| `Asm::call` | `plan_asm_call` | assembler |
| `Asm::store_slot` | `plan_asm_store_slot` | assembler |
| `Asm::command` | `plan_asm_command` | assembler |
| `Asm::send` | `plan_asm_send` | assembler |
| `Asm::refresh` | `plan_asm_refresh` | assembler |
| `Asm::pending_resource` | `plan_asm_pending_resource` | assembler |
| `Asm::pending_mutation` | `plan_asm_pending_mutation` | assembler |
| `Asm::failed_mutation` | `plan_asm_failed_mutation` | assembler |
| `Asm::failure_mutation` | `plan_asm_failure_mutation` | assembler |
| `Asm::failed_resource` | `plan_asm_failed_resource` | assembler |
| `Asm::failure_resource` | `plan_asm_failure_resource` | assembler |
| `Asm::current_resource` | `plan_asm_current_resource` | assembler |
| `Asm::bind_local` | `plan_asm_bind_local` | assembler |
| `Asm::load_local` | `plan_asm_load_local` | assembler |
| `Asm::drop_local` | `plan_asm_drop_local` | assembler |
| `Asm::label` | `plan_asm_label` | assembler |
| `Asm::place` | `plan_asm_place` | assembler |
| `Asm::jump` | `plan_asm_jump` | assembler |
| `Asm::jump_if_false` | `plan_asm_jump_if_false` | assembler |
| `Asm::jump_if_none` | `plan_asm_jump_if_none` | assembler |
| `Asm::each_item` | `plan_asm_each_item` | assembler |
| `Asm::simple` | `plan_asm_simple` | assembler |
| `Asm::finish` | `plan_asm_finish` | assembler |
| `Asm::is_placed` | `plan_asm_is_placed` | assembler |

### src/bytecode.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `MAX_VALUE_NODES` | `PLAN_MAX_VALUE_NODES` | code |
| `MAX_VALUE_BYTES` | `PLAN_MAX_VALUE_BYTES` | code |
| `MAX_VALUE_DEPTH` | `PLAN_MAX_VALUE_DEPTH` | code |
| `MAX_LIST_STEPS` | `PLAN_MAX_LIST_STEPS` | code |
| `Instruction` | `PlanInstruction` · `pc`, `op`, `args`, `number` | code |
| `DecodeError` | `PlanDecodeError` · `pc` | code |
| `decode` | `plan_bytecode_decode` | code |
| `instructions` | `plan_bytecode_instructions` | code |
| `PageProjection` | `PlanPageProjection` · `resource`, `field`, `item`, `pc` | code |
| `page_projection` | `plan_bytecode_page_projection` | code |
| `page_derive` | `plan_bytecode_page_derive` | code |
| `transitive_instructions` | `plan_bytecode_transitive_instructions` | code |
| `page_query_key` | `plan_bytecode_page_query_key` | code |
| `stdlib_list_stepped` | `plan_bytecode_stdlib_list_stepped` | code |
| `stdlib_checks_string_extent` | `plan_bytecode_stdlib_checks_string_extent` | code |
| `stdlib_returns_option` | `plan_bytecode_stdlib_returns_option` | code |
| `js_binary_operator` | `plan_bytecode_js_binary_operator` | code |
| `js_number_literal` | `plan_bytecode_js_number_literal` | code |
| `js_number_expr` | `plan_bytecode_js_number_expr` | code |

### src/unsettled.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Plan::unsettled_body` | `plan_unsettled_body` | plan |
| `Plan::read_code` | `plan_read_code` | plan |
| `Plan::read_code_in` | `plan_read_code_in` | plan |
| `Plan::owner_frames` | `plan_owner_frames` | plan |
| `Plan::frame_cut` | `plan_code_cut` and `plan_frame_cut` | plan |
| `is_literal` | `plan_is_literal` | plan |
| `Plan::validate_unsettled` | `plan_validate_unsettled` | plan |
| `bytecode::is_literal` | `plan_is_literal` | plan |
| `bytecode::MAX_STRING` | `PLAN_MAX_STRING` | module |

### build/check_code.rs

| Rust | K | Owner |
| --- | --- | --- |
| write_check_code | plan_write_check_code | schema build |
| Plan::check_code, check_code_admitted, check_instructions | plan_check_code with explicit PlanMask | temporary K scratch |

**Scope of completeness.** The check_code.rs row is complete for the
pinned schema only. K compiles the ordered schema projection to a
14-byte descriptor per opcode. Both the build and the replay compare it
with layout.lsrk. The adapter emits validate.inc, which fixes the table
numbers, 61 count slots and the Stdlib enum name. The assembler and
validator also bind opcode numbers directly. A change to wire order,
table membership or enum operands requires a new review of those
bindings and new vectors. This port makes no generator claim for other
schemas.

The assembler preserves the refusal and panic boundary. Its Rust adapter
uses assertion messages in place of the original operand-specific panic
text. Its Debug implementation reports position and omits the writer,
label vector and pending patches.

## Build and replay

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`
and `RUST_TREE` in the environment. Use Rust 1.100.1 and the compiler
from Update 2. Supply `K_PIN` (or `LASER_PIN`) and `EXACT3_PIN`.
The driver reads `rustc --version` and hashes the compiler and shared
K sources. It resolves the rlibs from Cargo's JSON messages. Cargo runs
offline and locked. The first line printed is a fresh output directory
under `CARGO_TARGET_DIR/plan-code-scratch`. The checked-in receipts are
snapshots. A normal run leaves them intact.

* `./check.sh build` needs no Rust source tree. It builds the K schema
  compiler, ordinary library, number formatter and native owner.
* `./check.sh` regenerates all 17 binary streams in
  [oracle/vectors](oracle/vectors) and compares them byte for byte.
  They include the ordered schema and its K-compiled descriptor table.
  The runner tests release, forced sanitizer checks and Pilot, tests
  the generated session API, replays Wasm and injects each fault in
  [oracle/mutations.tsv](oracle/mutations.tsv) separately. It also runs
  `kmutate` from PATH on every implementation file and verifies the
  counts and identities of survivors. It then runs the
  stock and overlay Cargo suites and adds a separate integration target
  for panic behavior and the 15 runtime streams. Read `evidence.json`
  in the output directory for the commands and results.
* `./check.sh bench` produces `bench.csv` there. Decode the same four
  inputs and compare elapsed times with matching checksums, rotating
  order with a repeat of Rust for noise. See [raw pairs](bench.csv).

The [sweep driver](oracle/sweep.py) gives `kmutate` three workers
and runs one named fault at a time alongside it. Seed 1 selects up
to 40 changes per file. The owner probe builds a Lean-checked library
and compares session bytes to the committed forward-jump stream. The
other files run focused three-arm tests. A nonzero tool exit for a
survivor is accepted only with matching results and individual reasons.
A timeout fails the check. The scratch `faults` directory contains
the raw tables, logs and a fresh [summary](mutation-results.tsv).
The [equivalence notes](mutation-survivors.tsv) cover only the public
behavior of this group, including the unused parsing functions in the
number snapshot.

To repeat one sweep independently from this directory, set `TMPDIR`
to scratch space and run the following command. A survivor makes the
standalone tool exit nonzero.

```sh
PLAN_SHARED="$(cd .. && pwd)" kmutate check_code.lsrk --root . --seed 1 --max 40 \
    --jobs 3 --timeout 180 --run 'python3 oracle/mutate.py check_code.lsrk' \
    --out "$TMPDIR/check_code.tsv"
```

The number formatter receives raw bits and compares formatted bytes.
There is no computed floating-point NaN result here. An encoded or
decoded f64 transports its bits unchanged, including signed zero and
NaN payloads.

## Joining the group

Start with the lead's vendor/base/text, types, entry, reader, writer,
debug and pool.
Include layout.lsrk once before bytecode, decode, check_code, asm,
unsettled and page. Import PlanCodePatch from patch.lsrk at the head
of the ordinary graph. For a standalone owner include the same
declaration before asm instead. Add vendor/base/number.lsrk from
snapshot 002 once before number.lsrk. The native facade additionally
uses generate.lsrk and owner.lsrk. The build compiler consumes a
length-prefixed ordered projection of the schema as specified in
generate.lsrk. A zero result discards the candidate output.

A code check takes a PlanCode, PlanMask, 61 u32 counts in schema order
with strings last, and the sorted resource IDs from resource_pages.
PlanCodeError.name is a table index or an enum index in the generator's
order. The decoder stores the first failed instruction's pc in
PlanReader.error.code. Successful instruction positions are local to
the body. The walk reserves opcode 255 for a malformed instruction.

Derive rows lend five u32s each in offset, length, owner, unsettled,
type order. Resource rows lend type and two start/length pairs for
arguments and gate. Types lend kind, element and the fields pair. Fields
lend their type, slots their owner, arms their region and regions their
parent arm. Arguments lend expression offset and length. These are
projections of a validated Plan. The adapter copies them while the
lead and schema groups own persistent storage.

Start a read_code_in request with [PLAN_NONE, frame count, 0, 0, 0].
On status 1 map only the requested frame in word four and resume.
Status 2 means no accessible prefix. PLAN_INVALID marks a malformed
borrow or owner reference. Frame callback answers travel as u64 to keep
a missing answer distinct from every u32. On success words zero and one select the last
derive or original body and the resulting prefix length. plan_is_literal
returns PLAN_OK for true, PLAN_BAD_CODE for false and PLAN_CAPACITY on
allocation refusal. Invalid body spans and table references are separate
from ordinary negative answers. The Rust boundary converts them back
to panics. The key writer owns an unpublished candidate until
success. Discard the entire candidate on refusal.

## Adapter boundary

The clean scratch workspace preserves the crate's test text and all
dependent sources. The four selected Rust implementations are replaced
with calls through generated bindings. The Rust builder lends table
columns, copies returned values, translates errors, executes requested
frame callbacks and retains the returned body. K owns the mutable
assembler, temporary stacks, checking and formatting. Rust const functions
for the three Stdlib queries and js_binary_operator become runtime
functions in this test overlay because a Rust constant expression cannot
call the native binding. No const caller was exercised. This overlay
targets the tested native consumers only.

Scaffolding counts use `wc -l` and exclude generated output. The oracle
uses 868 Rust lines including the session and integration probes, 73
for paired timing, 679 K replay lines, 472 Python lines for the drivers
and schema transport, 32 JavaScript lines and 14 shell lines. The
adapter adds 497 Rust lines including the validator template and 94
Python lines. None count toward ported lines.
