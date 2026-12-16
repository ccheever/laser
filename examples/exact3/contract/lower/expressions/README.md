# Expression and action lowering

This group follows [the crate plan](../PLAN.md). The table describes the target
interface. See [coverage](coverage.csv) for implemented portions and evidence.
All references are generation-local u32 ordinals. CL_NONE denotes absence.
The entry job owns the builder and the checked generation. Temporary views expire
on return. Each body has private assembly, patched before publication. On capacity
failure discard the unpublished body and retry with fresh storage. A trap loses
its charge. Only entry may publish the final plan.

| Rust surface | K counterpart | Owner |
|---|---|---|
| expr module, command_args | cl_expr_command_args | K orders borrowed expression IDs and holes into the caller's destination |
| LocalScope (scope, locals), FnBudget | ClLocalScope, ClFnBudget | K owns local accounting and counters. K resolves lexical names from borrowed frame declarations. K links the checked inference results by visit |
| compile_or_none, compile, compile_value | cl_expr_code on resolved input, cl_expr_visit, cl_expr_fragment and cl_expr_binary_step | Body owns work stack, instructions, patches and local accounting |
| FnBudget.ternary_types | cl_expr_occurrences and shared ClOccurrence, ClInference | K links the scoped visits and clears the outer chain. The checked producer supplies type handles |
| Lowerer.fns | cl_expr_function_index, cl_expr_function_lookup | K builds the name index and selects declaration and rewritten body together. Rust lends the two source arrays |
| Lowerer.typed_code and reference loads | cl_expr_typed, cl_expr_finish and shared ClTypedBody | K validates loads, patches jumps, appends Return and interns complete bodies. Fragments stay private |
| sort_by, callback_call, callback_body | cl_expr_sort_direction, cl_expr_callback_scope | K owns the instructions around the body, locals and refusal order. The builder places the absolute target. Rust visits the typed body. |
| field_operand, members | cl_expr_field_operand, cl_expr_members, cl_expr_limit_message | Foundation checks widths. K formats diagnostics from the full count. The caller preserves the source span |
| declare_shapes | cl_declare_shapes | K schedules declarations, builder owns type interning and stops at first error |
| emit_static_data_ref, emit_constant_value | cl_expr_static_binding, cl_expr_static_ref, cl_expr_static_program, cl_expr_static_emit | Job owns lazy derive map, each emitter owns a value work stack |
| coerce_id, compile_format_id | cl_expr_coerce_id, cl_expr_format_id | Body selects the carrier conversion |
| enum_ty_id, emit_zero, compile_variant, compile_match | cl_expr_enum_ty_id, cl_expr_zero_plan, cl_expr_variant_plan, cl_expr_match_step | Builder owns record IDs, K owns inactive fields, arm order, local lifetime and patch sites |
| action_body, slot_named, local_write, canvas_targets | cl_expr_action_step, cl_expr_block_next, cl_stmts, cl_expressions_slot_named, cl_expressions_local_write, cl_expressions_canvas_targets | Action owns write and host-call site ordinals, block locals and patches. Job owns the effects receiver and target set |
| AssertItem (span, lhs, rhs), compile_assert_plan | ClAssertItem (same fields), cl_compile_assert_plan | Temporary evaluation job owns code, ordered errors and items. Success transfers plan and items together |
| RoutePagesItem (route_name, pattern, span, code), compile_route_pages_plan | ClRoutePagesItem (same fields), cl_compile_route_pages_plan | Same lifetime, with route and pattern references retained through evaluation |

## Implemented boundaries

Each operation borrows one generation. The adapter in a scratch workspace
replaces the shape, static data, assertion, statement and tagged enum
implementations. It projects Rust data onto indexed rows, dispatches requests
to the surrounding compiler and converts results back to Rust types. Rust
still supplies the checked syntax and type services, the builder, the origin
and site stores, match_view, sharing, locale and the expression visitor
outside the ported cases. Neither a Rust reimplementation of those services
nor an end-to-end K entry job is part of this group.

The expression visitor calls K for command arguments, field overrides,
operand and expansion limits, motion and sharing eligibility, loads,
literals, binary steps, call and result selection, status, templates, sort
direction and ternary control. Unary instructions, shared derives, local
reads, field access, calls, status reads and templates use K fragments.
Closed evaluator trees give the entire body
to K, including patching, Return and admission. Open typed expressions,
actions and static derives lend the unfinished writer. K resolves their
patches and interns the result in the same projected builder pool. A failed K assembly never falls back to Rust. The remaining checked
visitor work and the exact limits of this claim are in BLOCKERS.md.

| Input or operation | Contract |
|---|---|
| cl_expr_command_args | Argument rows contain outer and inner IDs and a name range. A missing name means positional. The result contains ordered IDs or absent holes. An invalid name or short output refuses before writing. |
| cl_declare_shapes | Each shape is a UTF-8 range. Module rows hold event and options bits, name range and platform range. Enum requests follow shapes. The consumer calls ty_id in order and stops on its first failure. |
| cl_expr_document and cl_expr_project | Borrow the syntax group’s row, cell, range, kind, edge and text buffers. Document returns ordered name and body pairs. Projection returns zero on malformed wire, one for the general visitor or one plus the postorder row count. Only admitted strings reach the builder. |
| cl_expr_intern | Lend enum members or action parameter IDs in declaration order. Scalars and children follow the contract-types schema. The result is a dense type ID plus one, or zero for refusal. |
| cl_expr_bind and cl_expr_lookup | Base precedes the first binding. Modes 0, 1 and 2 select inherited, isolated and arrow frames. Lookup consumes frame ends and region bits with ordered name, kind, index and type rows. It distinguishes rejection, absence and resolution. |
| cl_expr_field | The checked field position and type travel together. The overflow reply preserves the full index for the diagnostic. |
| cl_expr_occurrences | Input triples carry parent, child selector and type handle. Selectors 2 and 3 create a lexical scope. The absent and failed type handles are u32::MAX and u32::MAX−1. Five output words carry inference state and type, two scoped child links, parent and scope, and generation. cl_expr_clear_visits consumes this snapshot on either outer exit. |
| cl_expr_typed | Borrow the checked type, frame, projected rows and builder. A complete body goes through cl_checked_emit and cl_admit_pending in one call. A fragment takes the absent builder and empty pool and spans, returning its type and length. |
| cl_expr_finish | Supply the unfinished bytes with one spare byte, one plus each placed label position (zero for unplaced), and packed operand offsets and label IDs. K resolves the patches and terminates the writer before admission. |
| Both body paths | Lend the whole pool and indexed ranges only. Each range and the returned PlanCode pack offset above length. Zero means refusal. Only an offset at the old pool end publishes more bytes. Unindexed bytes from a resumed plan remain unindexed. |
| cl_expr_function_index and cl_expr_function_lookup | K owns the packed rows and hash slots. The name pool has one transient query appended. Lookup returns the declaration and shared body, both absent on a miss. |
| cl_expr_code | Each occurrence has five u32 words for tag, child start, count and two payloads. Children must have smaller IDs. The caller supplies the first free local and the scope ID. References are already resolved. The job discards private labels, patches, bytes and frames on refusal. |
| cl_expr_callback_scope | Supply Map (30), Filter (31) or SortBy (43), the count of live locals, arrow shape and direction. Five output words give the first parameter, locals in the body and on exit, opcode and byte split. Insert each_item and the typed body at the split, place the end label and append the remaining bytes. A refusal reports the local count retained on error. |
| cl_expr_checked_target | K checks the table size and index before narrowing. A missing slot, effect receiver, resource or send target has a distinct result. The adapter restores the corresponding Rust panic. |
| cl_expr_action_step and cl_expr_block_next | The action advances through origin setup, block, interning, write relocation and publication. The block owns its statement and local counters. cl_expr_write_scan follows child counts in the breadth-first projection and compares all four span words. |
| cl_expr_command_plan and cl_expr_send_plan | High words identify services. Low words select argument, field, or arity. The consumer stops at the first failed service. A retry fragment rebases both absolute targets to the live PC. |
| cl_expr_variant_plan and cl_expr_match_step | The constructor pairs field ordinals with argument ordinals or inactive zeros. The match cursor owns phase, arm and binding count. A failed child discards that frame. |
| cl_stmts | The root points to a statement or block. Each block drops the locals it added. The same assembler handles branches, expression operands and absolute jump targets. |
| cl_expr_static_data | A checked type row has kind, child start and arity. Zero denotes a leaf. Kinds 1 through 4 denote option, list, record and tagged record. A successful low word counts u64 words of operation pairs. Operation 61 requests a type ID before the fields and 13 consumes it after them. String pairs use low offset and high length in the caller's scratch plane. |
| cl_expr_static_binding and cl_expr_static_ref | One job lends the checked names and a cache of derive IDs. K initializes the cache, resolves the name, chooses inline, create or load, and installs a completed derive once. Builder failure leaves the cache entry missing. |
| cl_expr_static_program | Request 62 reserves the root type. Requests 63–66 intern, declare, commit and load. Request 67 reports a walk failure after the preceding reservations. A decode failure has no preceding effects. |
| cl_expr_eval_begin and cl_expr_eval_reply | A temporary ClLowerer starts from a checked generation. Share functions in order, declare shapes, consume expression replies, bake if requested, then finish or discard. |
| cl_compile_assert_plan | One cursor holds row, phase, pending left body, accepted count and error count. Reply with a code or diagnostic ordinal. The caller discards successful rows after any error. The request to bake precedes finish. |

For expression tags 0 through 23 the projection uses syntax ordinals
where implemented. Numeric payloads retain both halves of the f64. The
left and right conversion bits for equality are 2 and 4. Tag 24 denotes
unit, 25 a checked record, 26 a typed zero, 27 formatId, 28 a bound arm,
29 a function expansion, 30 map and 31 filter. Tags 32 through 42 cover
statement forms. Tag 43 is sortBy and 44 a checked status read. The high
word on retry records whether the resource is paginated. Input spans
stay with their owning checked occurrence. A standalone CL_NONE refusal
does not yet carry a full diagnostic. These temporary rows are private,
not a change to the frozen ClStore schema.

The lead's base snapshot supplies byte, UTF-8, number and table primitives.
The vendored Plan files supply assembly and decoding, exact-num supplies the
JavaScript number writer and contract-types supplies the width check. The
checked consumer imports the lead's shared services and the unchanged
type and syntax siblings. The lead's stage_admission checks the
assembler's overlapping records against Plan and imports the common
declarations. In the disposable Rust tree, the syntax
group's codec generator supplies the argument conversions.

The generator compares decoded floating-point NaNs by class. All other
numbers, including signed zeros, compare by bits. Handles and bytecode
always compare exactly. A successful stock capture must match the committed
TSV byte for byte. The mixed run compares the public fixtures followed by the entire TSV. The live executable uses public APIs without example bindings and checks
full plan bytes, mapped writes and diagnostics. Its bypass set is pinned
by oracle/adapter/entries.txt. The mixed control executable runs separately.
Two further public runs replace the offset returned by each complete
body path after the real K call. A missing trace alone cannot pass
a negative check. See AUDIT-RESPONSE.md.

The per-input control records each binding's calls between public
outputs. For each record and binding it replaces only those calls,
then compares the output with stock Rust. The four columns of
oracle/adapter/case-probes.tsv give the one-based record, binding, call
count and observed change. A 1 means the first bypass changed an answer
or failed. A 2 means the second substitution did. A 0 means neither had
a visible effect. These rows verify routing only. The sequence and
change results must match the committed matrix. An isolated faulty
executable intentionally ignores K only on share and uses Rust for
those answers. The check must distinguish it on each share record.

The handwritten adapter and the Rust, Python, JavaScript and K test
sources under oracle are excluded from the ported lines.

## Running the checks

Run `./check.sh` for a fresh oracle, three-arm replay, Lean, Wasm, generated
decodes, mutation tests, adapter probes and both Cargo suites. The driver
also runs the three ignored operand tests sequentially. Supply the pinned
toolchains, EXACT3_PIN, K_PIN, LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE. The Rust modes require this tree explicitly.
Use a scratch target outside the checkout. Cargo uses locked offline
resolution. Python 3, Node and kmutate must be on PATH. On macOS the
driver respects SDKROOT and can discover a compatible installed SDK.

All generated files go under `$CARGO_TARGET_DIR/lower_expressions`.
A successful full run writes `evidence.json` there. Review the file before
copying it into the group. The normal check rejects Rust vector drift.
Use `./check.sh harvest` to capture a candidate in `record/harvest.log`
and review its diff against `oracle/vectors.tsv` before updating the TSV.

Run `./check.sh replay` for native, sanitizer and Pilot tests without Rust.
Run `./check.sh k-only` to include the release library, Lean and Wasm with
RUST_TREE unset. Both modes use the committed K and vectors directly.
The full check validates the mutation manifest and runs the twelve
targeted faults. Run `./check.sh mutate` to refresh stale samples in
`samples/prior-mutations.json`. Review the edits and equivalences, then
copy the result to `oracle/prior-mutations.json`. A stale manifest fails
the full check. The manifest pins the compiler, sources, shared modules,
vendor copies, vectors and mutation scripts. Equal inputs reuse the
stored samples. Each implementation has a four-edit seed 1243 sample
and a 40-edit seed 1 sample. Two kmutate jobs run at most. A fast K
runner executes each file's reachable tests. Survivors run the full
K tests in the same mutated copy. For visits.lsrk the scratch service
cases simulate a refused allocation, lookup miss, failed cleanup and
incomplete cleanup. Ordinary builds use unmodified shared modules.
See mutation-survivors.tsv for the equivalent edits. The modes
`shapes`, `static`, `assertions`, `statements` and `tagged` restrict
refresh to a single file. `./check.sh core` omits integration and
sampled mutations.
`./check.sh bench` prints seven alternating pairs for playSound.
See research.md for interpretation and NOTES.md for remaining interfaces.
