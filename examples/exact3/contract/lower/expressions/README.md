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
| LocalScope (scope, locals), FnBudget | ClLocalScope, ClFnBudget | One lowering job owns scope frames, local cursor, expansion counters and ternary cache |
| compile_or_none, compile, compile_value | cl_expr_code with optional input and motion mode | Body owns work stack, instructions, patches and local accounting |
| field_operand, members | cl_expr_field_operand, cl_expr_members | Foundation checks widths, expression pass selects the diagnostic and span |
| declare_shapes | cl_declare_shapes | K schedules declarations, builder owns type interning and stops at first error |
| emit_static_data_ref, emit_constant_value | cl_expr_static_ref, cl_expr_constant | Job owns lazy derive map, each emitter owns a value work stack |
| coerce_id, compile_format_id | cl_expr_coerce_id, cl_expr_format_id | Body selects the carrier conversion |
| enum_ty_id, emit_zero, compile_variant, compile_match | cl_expr_enum_ty_id, cl_expr_zero, cl_expr_variant, cl_expr_match | Builder owns record IDs, K owns inactive fields, arm order, local lifetime and patch sites |
| action_body, slot_named, local_write, canvas_targets | cl_stmts, cl_expressions_slot_named, cl_expressions_local_write, cl_expressions_canvas_targets | Action owns write and host-call site ordinals, block locals and patches. Job owns the effects receiver and target set |
| AssertItem (span, lhs, rhs), compile_assert_plan | ClAssertItem (same fields), cl_compile_assert_plan | Temporary evaluation job owns code, ordered errors and items. Success transfers plan and items together |
| RoutePagesItem (route_name, pattern, span, code), compile_route_pages_plan | ClRoutePagesItem (same fields), cl_compile_route_pages_plan | Same lifetime, with route and pattern references retained through evaluation |

Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE and the pin variables set. The timing workload is command argument
ordering on the same input batch with every result consumed. Compare adjacent
optimized runs in alternating order, reporting raw samples and memory use.

## Implemented boundaries

The coverage ledger is per source file. A partial row earns evidence for
the listed behavior only. The Rust tests remain unmodified. The temporary
overlay retains the surrounding compiler. It substitutes the shape
declaration body, ordered command arguments, first named overrides,
operand and budget checks, resource status selection, ID coercion, write
PC packing, picture validation, static references, and the two evaluator
loops. Its closed evaluator subset hands complete K bytecode to the
original Plan interner. Other expressions still take the Rust visitor.
The adapter never retries a refused K assembly with the Rust emitter.

| Input or operation | Contract |
|---|---|
| cl_expr_command_args | Argument rows contain outer and inner IDs and a name range. A missing name means positional. The result contains ordered IDs or absent holes. An invalid name or short output refuses before writing. |
| cl_declare_shapes | Each shape is a UTF-8 range. Module rows hold event and options bits, name range and platform range. Enum requests follow shapes. The consumer calls ty_id in order and stops on its first failure. |
| cl_expr_code | Each occurrence has five u32 words for tag, child start, count and two payloads. Children must have smaller IDs. The caller supplies the first free local and the scope ID. References are already resolved. The job discards private labels, patches, bytes and frames on refusal. |
| cl_stmts | The root points to a statement or block. Each block drops the locals it added. The same assembler handles branches, expression operands and absolute jump targets. |
| cl_expr_static_data | A checked type row has kind, child start and arity. Zero denotes a leaf. Kinds 1 through 4 denote option, list, record and tagged record. A successful low word counts u64 words of operation pairs. Operation 61 requests a type ID before the fields and 13 consumes it after them. String pairs use low offset and high length in the caller's scratch plane. |
| cl_expr_static_binding and cl_expr_static_ref | One job lends the checked names and a cache of derive IDs. K initializes the cache, resolves the name, chooses inline, create or load, and installs a completed derive once. Builder failure leaves the cache entry missing. |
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

The root join supplies base 006. The manifest uses the existing number and
table modules plus the shared byte helpers. The vendored Plan sources
supply assembly, value storage and decoding. The vendored contract types
sources supply the collection width check. None of these copies count as
expression code. The group has 928 lines of implementation, 1,086 lines
of oracle and test code and 641 lines of adapter code. Counts exclude
the shell launcher, vectors, CSV data and generated bindings.

## Running the checks

Run `./check.sh` for a fresh oracle, three-arm replay, Lean, Wasm, generated
decodes, mutation tests, adapter probes and both Cargo suites. The driver
also runs the three ignored operand tests sequentially. It writes evidence
only after all stages succeed. The environment must supply both pinned
toolchains, EXACT3_PIN, K_PIN, LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE. The default tree in a lane is its rust
directory. Cargo uses locked offline resolution. Python, Node and kmutate
must be on PATH. The driver keeps the modified Cargo workspace and compiler
artifacts under CARGO_TARGET_DIR/lower_expressions.

Run `./check.sh replay` without Rust to consume the committed vectors.
Use `./check.sh harvest` to deliberately refresh them. The normal check
rejects drift. `./check.sh mutate` runs four samples per private file
with seed 1243. `./check.sh core` omits the integration suites and the
sampled mutations. `./check.sh bench` prints seven alternating pairs
for the playSound workload. See research.md for interpretation and
NOTES.md for the remaining interfaces.
