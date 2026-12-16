# Core plan bytecode and static queries

This group implements engine/core-plan/src/code.rs and queries.rs.
Run `./check.sh` with RUST_TREE, LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and the pinned Rust
toolchain set by the port environment. The checker reads K_PIN or
LASER_PIN at runtime, falling back to the local compiler pin.
It reads Cargo artifact paths from the JSON build stream. The check
compares committed vectors with fresh Rust output, builds and verifies
K, runs native, sanitizer, Pilot and wasm32 replay, challenges mutations,
and runs stock and K-backed tests of exact-core-plan and exact-core-cost.
It writes evidence.json even when the pinned census fails. The
default exit includes integration. Run `./check.sh rung2` for the
same build, replay, generated comparisons, bypass probes and mutation
checks without the stock and overlay suites. Its independent exit
and rung2.json show the differential result. The default run records
that result in rung2_exit before enforcing integration.

The checker matches vendor/base/text.lsrk against published snapshots
and requires the newest one (007 at this revision). The default
snapshot directory is ../../../base/snapshot. A relocated parent
can provide CP_BASE_DIR pointing at its copy of base.

Run
`./check.sh bench` for the release scan workload. `./check.sh mutant`
runs K against committed inputs without Rust. `./check.sh followup`
runs the private boundary supplement and writes mutation-followup.json.
The default and rung2 checks both include this supplement.
For kmutate, set CP_TYPES to the absolute path of the parent's
types.lsrk before copying the group. Use `./check.sh sweep` to join
and check the copied K with all committed vectors in a Lean-checked
wasm32 build. Use `./check.sh recheck` for the exact edits in
oracle/recheck.tsv. The default check also runs these edits.

The oracle compares numeric NaN results by class. All other numbers
including signed zeros must match bit for bit. Raw instruction bytes
and integer operands have an independent exact comparison, including
payloads that happen to encode NaNs. A dash in the final plan column
means the bytecode pool is empty. Name sets use the first index of
equal UTF-8 strings so their representation is stable when one of
two resource rows is filtered out. K uses a stable merge of the
pool indices in the existing loan and publishes only groups with an
eligible read. It preserves the first index even if only a later
occurrence is marked.

Guard flow checks instruction widths and local depths without
resolving a Call operand. Scan resolves Stdlib and therefore rejects
an unrecognized call. Invalid opcodes or truncated instructions are
outside Rust's validated-body precondition. The generated comparison
observes Rust panics and checks the K malformed statuses separately.

oracle/generated.rs composes at least one million seeded inputs per
reader family and compares the linked archive with the pinned Rust
implementations. It prints the seed and counts. The separate adapter
probe runs the unmodified adapter against instrumented bindings in
scratch. It checks a positive call to each of the six K exports, then
bypasses each in isolation and requires that comparison to fail.

The per-function check in oracle/entries.rs clears the trace before
each adapter call. It compares the result and callback output to the
pinned implementation and checks the required K exports and operation
number. In evidence.json, adapter_calls uses bits 0 through 5 for
scan, literal, flow, guard, replies and dispatch. Bit 6 + op identifies
the dispatched operation. The probe checks the inventory against the
adapter source. It substitutes the stock answer at each call site in
turn, then compiles a second copy with the needs_dialogs body changed
to return the Rust answer. Each substitution must fail on the named
function's missing K call. The Cargo overlay uses unmodified bindings.

## Interface

cp_bytecode is the scalar dispatch entry for projected plans. An
operation number below refers to that entry. Numeric selectors use
the Plan format and schema wire values at the pin. The native K
library imports the parent types from a scratch sibling. The standalone
join uses one schema copy for wasm32 and the three-way tests. The
first entry in join.txt supplies base_compare, the plan reader and
the source predicates to the shared library. oracle/join.py checks
that projection against the group vendor snapshot on every run.

| Rust surface | K operation | Result |
|---|---|---|
| Instruction, Scan::walk, Scan::instructions | CpInstruction, cp_scan_walk | PC, batch count, six words per instruction |
| Value, ExpressionError, Scan::literal | CpLiteral, cp_literal | Instruction count, tag or opcode, raw payload |
| valid_guard_flow, guard_call | cp_valid_guard_flow, cp_guard_call | Reaching depths, callback floors and guard admission |
| native_action_entries | 0 cp_native_action_entries | First-seen action indices |
| clipboard_identity::PACKAGE_ID, WRITE_TEXT | Byte literals in cp_clipboard_module | Match the pinned package and declaration |
| clipboard_module, clipboard_command, clipboard_writer_required | 1–3 cp_clipboard_module, cp_clipboard_command, cp_clipboard_writer_required | Shape, alias and reachability |
| ClipboardSite, admit_clipboard | 4 CpClipboardSite, cp_admit_clipboard | Module or command, independent lazy cache result |
| derive_order, derive_evaluation_order, resource_evaluation_order | 5–7 cp_orders | FIFO order and optional dependent joins, or derives.cycle |
| optional_displays, display_toggles | 8–9 cp_bytecode_displays | Selection masks |
| binding_literal_value, binding_closed_values | 10–11 cp_binding_literal_value, cp_binding_closed_values | Direct and strict outcomes |
| closed_values, guarded_values, binding_values | 12 cp_binding_values | Flags select calls, option matches and toggles. Argument bits allow identical arms and enforce strict slots |
| literal_numbers | 13 cp_literal_numbers | Number bits in encounter order |
| closed_words, word_domain, closed_string_words | 14 cp_word_domain | Policies 0, 1 and 2 return string indices and exhaustion |
| active_press_cue, has_press_action | 15–16 cp_active_press_cue, cp_has_press_action | Feedback and handler predicates |
| local_display_guard, value_expr | 17–18 cp_local_display_guard, cp_value_expr | Local proof and expression span |
| offset_values, string_choice | 19–20 cp_offset_values, cp_string_choice | Typed value prefix or both offsets and text indices |
| domain::branch, external_slot | 21–22 cp_bytecode_branch, cp_external_slot | Private test entry with seen bits, host ownership predicate |
| any_command | 23 cp_any_command, cp_command_replies | Cursor and ordered command pairs, then predicate replies |
| root_font_command_required, dialog_commands_required, haptic_commands_required, list_seek_required | 23 cp_bytecode_command | Selectors 1–4 evaluate the fixed predicates in K |
| needs_dialogs, back_guards_required | 24–25 cp_needs_dialogs, cp_back_guards_required | Prop and word scans |
| app_source_names, app_sources, has_app_sources | 26 cp_app_source_names | Ordered text IDs or nonempty predicate |
| never_wakes, uses_midi | 27 cp_never_wakes, cp_bytecode_quiet and command selector 5 | Scheduling and MIDI facts |
| surface_resource_reads | 28 cp_surface_resource_reads | Unique names in UTF-8 order, excluding observed and per-item resources |

## Loans and publication

The caller retains an admitted Plan, its UTF-8 pool and code. The
projection in oracle/adapter/tables.rs copies column values without
decoding instructions. The first 28 u32 words are table offsets, 32–38
are roots or metadata, 40–57 are independent binding, module, node
and name arguments. Optional indices use 0xffffffff. Scoped code
ranges follow the each_code table at word p[27]. K checks the table
layout, text and spans. As in Rust, Plan admission is responsible for
validating bytecode operands before this call.

K owns the stack, visited bits, queue, edge allocation, pending
results and their publication within the loans. No mutable view
survives the call. Begin with p.len + pool.len scratch words and
twice that plus eight u64 result words. Read only dst[0] result words
starting at dst[1]. A value pair is a tag (bool 0, number 1, string
2, none 3) and a payload. A number keeps its IEEE bits. Status 0
means success or true. Status 1 means false, an open domain or a
cycle. Open slot writers preserve earlier visits. An incomplete
branch publishes nothing. Status 2 rejects a descriptor. Status 3
requests larger loans, including for a shared body with many incoming
references. The adapter bounds retries by the sizes of the referenced
spans, including repeated uses of the same body. It uses checked
reservation on growth. Discard unpublished work on a trap. The admitting caller
retains the clipboard cache across calls. Operation 21 accepts and
updates private seen bits only for the in-module Rust test.

The adapter lends memory and converts foreign return types, including
owned Rust strings, vectors and sets. It delivers caller-provided
predicates and callbacks in K order and stops on refusal. Predicate
replies for all commands in one body precede the next cursor request.
The adapter aggregates Scan's test-only charge. Rust retains the
surrounding plan, validation, schema and unrelated core-plan code.
The Rust harness and adapter are excluded from coverage. The harness
has 2,287 Rust lines and the adapter has 704, counting the shared table
projection only in the adapter.
