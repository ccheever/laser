# Plan code group

Experimental port of four exact-plan files at the pin in PORTING.md.
This map reserves the interface. See coverage.csv for implemented scope.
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
| `Plan::frame_cut` | `plan_frame_cut` | plan |
| `is_literal` | `plan_is_literal` | plan |
| `Plan::validate_unsettled` | `plan_validate_unsettled` | plan |
| `bytecode::is_literal` | `plan_is_literal` | plan |
| `bytecode::MAX_STRING` | `PLAN_MAX_STRING` | module |

### build/check_code.rs

| Rust | K | Owner |
| --- | --- | --- |
| write_check_code | plan_write_check_code | schema build |
| Plan::check_code, check_code_admitted, check_instructions | plan_check_code with explicit PlanMask | temporary K scratch |

Run `./check.sh` under the lane environment. Use `./check.sh bench` for
paired optimized instruction decode measurements. Compare elapsed time
for the same input and checksum, alternating order with a Rust repeat for
noise. Retain raw pairs and the median and middle half of paired changes.
Keep Rust unless every primary comparison including integration clears parity.
