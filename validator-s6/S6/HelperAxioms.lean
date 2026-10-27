import S6.JointHelpers

/-!
[observed] Exhaustive theorem audit for the helper lane. Each public theorem
introduced in Joint, JointFields, JointHelpers and Helpers has an audit line.
Private theorems are printed inside their defining module, where their aliases
are available. The build log retains those reports too.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit every new proof, including the complete helper bundle.
-/

-- S6/Joint.lean
#print axioms S6.Pilot.letter_normal
#print axioms S6.Pilot.context_read_of_machine_read
#print axioms S6.Pilot.full_source_read_field
#print axioms S6.Pilot.at_normal

-- S6/Helpers/Calls.lean
#print axioms S6.Pilot.read_buffer_permission
#print axioms S6.Pilot.machine_read_reserve_scalar
#print axioms S6.Pilot.at_scope_path
#print axioms S6.Pilot.at_scope_call

-- S6/Helpers/Completion.lean
#print axioms S6.Pilot.ScopedReplay.TemplateCompletion.of_replay
#print axioms S6.Pilot.ScopedReplay.TemplateCompletion.result
#print axioms S6.Pilot.ScopedReplay.TemplateCompletion.branch
#print axioms S6.Pilot.ScopedReplay.TemplateCompletion.bindingGrow
#print axioms S6.Pilot.ScopedReplay.TemplateCompletion.letMutGrow

-- S6/Helpers/Declaration.lean
#print axioms S6.Pilot.declaration_cursor
#print axioms S6.Pilot.declaration_index
#print axioms S6.Pilot.declaration_condition_path
#print axioms S6.Pilot.declaration_invariant_path
#print axioms S6.Pilot.declaration_rank_path
#print axioms S6.Pilot.declaration_increment_path
#print axioms S6.Pilot.declaration_keyword_path
#print axioms S6.Pilot.declaration_scope_path
#print axioms S6.Pilot.declaration_normal
#print axioms S6.Pilot.declaration_trap

-- S6/Helpers/Emit.lean
#print axioms S6.Pilot.emit_packed_scope
#print axioms S6.Pilot.emit_data_store
#print axioms S6.Pilot.emit_increment_scope
#print axioms S6.Pilot.emit_scope_path
#print axioms S6.Pilot.emit_scope_memory
#print axioms S6.Pilot.emit_scope_state
#print axioms S6.Pilot.emit_state_inouts
#print axioms S6.Pilot.emit_normal
#print axioms S6.Pilot.emit_trap

-- S6/Helpers/EmitFields.lean
#print axioms S6.Pilot.field_get_updated_same
#print axioms S6.Pilot.field_get_updated_other
#print axioms S6.Pilot.state_fields_updated
#print axioms S6.Pilot.emit_fields_packed
#print axioms S6.Pilot.emit_fields_data_store
#print axioms S6.Pilot.emit_fields_increment
#print axioms S6.Pilot.emit_fields_scope_path
#print axioms S6.Pilot.emit_fields_scope_memory
#print axioms S6.Pilot.emit_fields_final_read
#print axioms S6.Pilot.emit_fields_final_agree
#print axioms S6.Pilot.emit_fields_inouts
#print axioms S6.Pilot.emit_fields_normal
#print axioms S6.Pilot.emit_fields_trap

-- S6/Helpers/Frame.lean
#print axioms S6.Pilot.frame_scope_path
#print axioms S6.Pilot.frame_scope_memory
#print axioms S6.Pilot.frame_normal
#print axioms S6.Pilot.frame_trap

-- S6/Helpers/History.lean
#print axioms S6.Pilot.ScopedReplay.LoopHistory.precompose
#print axioms S6.Pilot.ScopedReplay.LoopHistory.stop

-- S6/Helpers/Ident.lean
#print axioms S6.Pilot.machine_read_set_other
#print axioms S6.Pilot.ident_scope_cursor
#print axioms S6.Pilot.ident_scope_index
#print axioms S6.Pilot.ident_scope_add
#print axioms S6.Pilot.ident_scope_condition
#print axioms S6.Pilot.ident_scope_invariant
#print axioms S6.Pilot.ident_scope_rank
#print axioms S6.Pilot.ident_scope_increment
#print axioms S6.Pilot.ident_scope_path
#print axioms S6.Pilot.ident_end_normal
#print axioms S6.Pilot.ident_end_trap

-- S6/Helpers/Leaves.lean
#print axioms S6.Pilot.letter_trap
#print axioms S6.Pilot.digit_trap
#print axioms S6.Pilot.hex_trap
#print axioms S6.Pilot.space_trap
#print axioms S6.Pilot.word_trap
#print axioms S6.Pilot.at_trap
#print axioms S6.Pilot.punct_trap
#print axioms S6.Pilot.threshold_digit_trap

-- S6/Helpers/Loop.lean
#print axioms S6.Pilot.newline_path
#print axioms S6.Pilot.prefix_from_interval
#print axioms S6.Pilot.prefix_order
#print axioms S6.Pilot.increasing_loop_history

-- S6/Helpers/Memory.lean
#print axioms S6.Pilot.buffer_of_machine_read
#print axioms S6.Pilot.full_token_address
#print axioms S6.Pilot.tokenStore_read
#print axioms S6.Pilot.tokenStore_buffer
#print axioms S6.Pilot.token_store_scope_path

-- S6/Helpers/Number.lean
#print axioms S6.Pilot.number_entry_clear
#print axioms S6.Pilot.number_overflows_normal
#print axioms S6.Pilot.number_overflows_trap

-- S6/Helpers/NumberCounters.lean
#print axioms S6.Pilot.NumberJoint.read_set_boolean
#print axioms S6.Pilot.NumberJoint.MantissaBindings.aux
#print axioms S6.Pilot.NumberJoint.signed_counter_add
#print axioms S6.Pilot.NumberJoint.add_counter
#print axioms S6.Pilot.NumberJoint.signed_eq_path
#print axioms S6.Pilot.NumberJoint.pure_nat_gt
#print axioms S6.Pilot.NumberJoint.significant_increment
#print axioms S6.Pilot.NumberJoint.comparison_tail_path

-- S6/Helpers/NumberExponentHistory.lean
#print axioms S6.Pilot.NumberJoint.exponent_condition_path
#print axioms S6.Pilot.NumberJoint.exponent_history_replay
#print axioms S6.Pilot.NumberJoint.exponent_sign_path
#print axioms S6.Pilot.NumberJoint.exponent_sign_bindings
#print axioms S6.Pilot.NumberJoint.exponent_sign_data

-- S6/Helpers/NumberExponentIR.lean
#print axioms S6.Pilot.NumberJoint.exponent_loop_history

-- S6/Helpers/NumberExponentPrefixSource.lean
#print axioms S6.Pilot.NumberJoint.exponent_prefix_path
#print axioms S6.Pilot.NumberJoint.exponent_prefix_heap
#print axioms S6.Pilot.NumberJoint.exponent_prefix_data
#print axioms S6.Pilot.NumberJoint.exponent_prefix_bindings

-- S6/Helpers/NumberExponentSource.lean
#print axioms S6.Pilot.NumberJoint.u8_asInt
#print axioms S6.Pilot.NumberJoint.pure_u8_i64
#print axioms S6.Pilot.NumberJoint.exponent_arithmetic_path
#print axioms S6.Pilot.NumberJoint.exponent_step_path
#print axioms S6.Pilot.NumberJoint.exponent_step_heap
#print axioms S6.Pilot.NumberJoint.exponent_step_data
#print axioms S6.Pilot.NumberJoint.exponent_step_bindings

-- S6/Helpers/NumberExponentWP.lean
#print axioms S6.Pilot.NumberJoint.exponent_phase_history_wp

-- S6/Helpers/NumberHistoryWP.lean
#print axioms S6.Pilot.NumberJoint.mantissa_history_wp
#print axioms S6.Pilot.NumberJoint.exponent_history_wp

-- S6/Helpers/NumberIR.lean
#print axioms S6.Pilot.NumberJoint.body_meaning_wp
#print axioms S6.Pilot.NumberJoint.ir_meaning

-- S6/Helpers/NumberMantissaHistory.lean
#print axioms S6.Pilot.NumberJoint.mantissa_condition_path
#print axioms S6.Pilot.NumberJoint.mantissa_step_pos
#print axioms S6.Pilot.NumberJoint.mantissa_history_replay

-- S6/Helpers/NumberMantissaIR.lean
#print axioms S6.Pilot.NumberJoint.mantissa_loop_history

-- S6/Helpers/NumberMantissaSource.lean
#print axioms S6.Pilot.NumberJoint.mantissa_step_path
#print axioms S6.Pilot.NumberJoint.mantissa_step_heap
#print axioms S6.Pilot.NumberJoint.mantissa_step_data
#print axioms S6.Pilot.NumberJoint.mantissa_step_bindings
#print axioms S6.Pilot.NumberJoint.mantissa_step_back

-- S6/Helpers/NumberMantissaTail.lean
#print axioms S6.Pilot.NumberJoint.zeros_tail_path
#print axioms S6.Pilot.NumberJoint.integer_tail_path

-- S6/Helpers/NumberMeaningWP.lean
#print axioms S6.Pilot.NumberJoint.after_mantissa_meaning_wp

-- S6/Helpers/NumberNonzeroSource.lean
#print axioms S6.Pilot.NumberJoint.nonzero_source_path

-- S6/Helpers/NumberOrderWP.lean
#print axioms S6.Pilot.NumberJoint.answer_order
#print axioms S6.Pilot.NumberJoint.order_exact_wp

-- S6/Helpers/NumberPaddingIR.lean
#print axioms S6.Pilot.NumberJoint.threshold_last
#print axioms S6.Pilot.NumberJoint.padding_returns_false

-- S6/Helpers/NumberPaddingSource.lean
#print axioms S6.Pilot.NumberJoint.padding_invariant_path
#print axioms S6.Pilot.NumberJoint.padding_header_false

-- S6/Helpers/NumberSigned.lean
#print axioms S6.Pilot.NumberJoint.signed_asInt
#print axioms S6.Pilot.NumberJoint.checked_signed
#print axioms S6.Pilot.NumberJoint.signed_binary
#print axioms S6.Pilot.NumberJoint.pure_signed_binary
#print axioms S6.Pilot.NumberJoint.pure_signed_num
#print axioms S6.Pilot.NumberJoint.pure_boolean_not
#print axioms S6.Pilot.NumberJoint.pure_signed_neg
#print axioms S6.Pilot.NumberJoint.pure_negative_num
#print axioms S6.Pilot.NumberJoint.pure_i64_add
#print axioms S6.Pilot.NumberJoint.pure_i64_sub
#print axioms S6.Pilot.NumberJoint.pure_i64_mul

-- S6/Helpers/NumberSource.lean
#print axioms S6.Pilot.NumberJoint.SourceData.set_aux
#print axioms S6.Pilot.NumberJoint.SourceData.same_heap
#print axioms S6.Pilot.NumberJoint.source_index
#print axioms S6.Pilot.NumberJoint.source_invariant
#print axioms S6.Pilot.NumberJoint.source_rank
#print axioms S6.Pilot.NumberJoint.threshold_call

-- S6/Helpers/NumberSourceJoint.lean
#print axioms S6.Pilot.NumberJoint.initial_bindings
#print axioms S6.Pilot.NumberJoint.initial_data
#print axioms S6.Pilot.NumberJoint.initial_completion
#print axioms S6.Pilot.NumberJoint.after_mantissa_source
#print axioms S6.Pilot.NumberJoint.meaning_source_path

-- S6/Helpers/NumberSourceTerms.lean
#print axioms S6.Pilot.NumberJoint.number_source_parts

-- S6/Helpers/NumberTailSource.lean
#print axioms S6.Pilot.NumberJoint.tail_source_path

-- S6/Helpers/NumberTailWP.lean
#print axioms S6.Pilot.NumberJoint.tail_exact_wp

-- S6/Helpers/Punct.lean
#print axioms S6.Pilot.early_nat_branch
#print axioms S6.Pilot.punct_lookup
#print axioms S6.Pilot.punct_source_path
#print axioms S6.Pilot.punct_normal

-- S6/Helpers/Scalar.lean
#print axioms S6.Pilot.scalar_normal
#print axioms S6.Pilot.digit_normal
#print axioms S6.Pilot.word_normal
#print axioms S6.Pilot.space_expression_path
#print axioms S6.Pilot.space_normal
#print axioms S6.Pilot.hex_expression_path
#print axioms S6.Pilot.hex_normal

-- S6/Helpers/ScopeTemplateBodyJoint.lean
#print axioms S6.Pilot.ScopeTemplate.template_body_joint

-- S6/Helpers/ScopeTemplateLoopJoint.lean
#print axioms S6.Pilot.ScopeTemplate.source_template_previous_valid
#print axioms S6.Pilot.ScopeTemplate.template_loop_source_completion
#print axioms S6.Pilot.ScopeTemplate.template_header_joint
#print axioms S6.Pilot.ScopeTemplate.template_loop_and_after_joint

-- S6/Helpers/ScopedReplay.lean
#print axioms S6.Pilot.ScopedReplay.writable_filter
#print axioms S6.Pilot.ScopedReplay.writable_aux
#print axioms S6.Pilot.ScopedReplay.writable_allowed
#print axioms S6.Pilot.ScopedReplay.PureValue.trans
#print axioms S6.Pilot.ScopedReplay.PureValue.var
#print axioms S6.Pilot.ScopedReplay.PureValue.num
#print axioms S6.Pilot.ScopedReplay.PureValue.noneSize
#print axioms S6.Pilot.ScopedReplay.PureValue.someSize
#print axioms S6.Pilot.ScopedReplay.PureValue.nat_binary
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.to_path
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.nil
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.letMut
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.binding
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.branch
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.elseIf
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.earlyReturn
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.continueLoop
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.append
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.invoke
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.addAssign
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.add_local
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.sub_local
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.store
#print axioms S6.Pilot.ScopedReplay.pure_nat_eq
#print axioms S6.Pilot.ScopedReplay.pure_nat_ne
#print axioms S6.Pilot.ScopedReplay.pure_nat_lt
#print axioms S6.Pilot.ScopedReplay.pure_nat_le
#print axioms S6.Pilot.ScopedReplay.pure_nat_ge
#print axioms S6.Pilot.ScopedReplay.pure_nat_add
#print axioms S6.Pilot.ScopedReplay.pure_nat_sub
#print axioms S6.Pilot.ScopedReplay.pure_local_eq
#print axioms S6.Pilot.ScopedReplay.pure_local_eq_false
#print axioms S6.Pilot.ScopedReplay.pure_andThen
#print axioms S6.Pilot.ScopedReplay.pure_orElse
#print axioms S6.Pilot.ScopedReplay.pure_conditional
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.prepend_completion
#print axioms S6.Pilot.ScopedReplay.LoopReplay.stop
#print axioms S6.Pilot.ScopedReplay.LoopReplay.next
#print axioms S6.Pilot.ScopedReplay.LoopReplay.return_
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.annotatedLoop
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.bindingGrow
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.letMutGrow
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.breakLoop
#print axioms S6.Pilot.ScopedReplay.TemplateReplay.setLocal
#print axioms S6.Pilot.ScopedReplay.LoopReplay.break_

-- S6/Helpers/Tables.lean
#print axioms S6.Pilot.match_nat_path
#print axioms S6.Pilot.numbered_lookup
#print axioms S6.Pilot.threshold_table
#print axioms S6.Pilot.threshold_table_value
#print axioms S6.Pilot.threshold_source_path
#print axioms S6.Pilot.threshold_digit_normal

-- S6/Helpers/Template.lean
#print axioms S6.Pilot.ScopeTemplate.machine_read_no_loan
#print axioms S6.Pilot.ScopeTemplate.template_entry_clear
#print axioms S6.Pilot.ScopeTemplate.prepared_bindings
#print axioms S6.Pilot.ScopeTemplate.prepared_full
#print axioms S6.Pilot.ScopeTemplate.template_initial_path
#print axioms S6.Pilot.ScopeTemplate.template_scope_joint
#print axioms S6.Pilot.template_end_normal
#print axioms S6.Pilot.template_end_trap

-- S6/Helpers/TemplateBody.lean
#print axioms S6.Pilot.ScopeTemplate.template_branch_bindings
#print axioms S6.Pilot.ScopeTemplate.template_body_enter
#print axioms S6.Pilot.ScopeTemplate.source_frame_full
#print axioms S6.Pilot.ScopeTemplate.source_depth_full

-- S6/Helpers/TemplateBranches.lean
#print axioms S6.Pilot.ScopeTemplate.template_frame_source
#print axioms S6.Pilot.ScopeTemplate.template_zero_plain_source
#print axioms S6.Pilot.ScopeTemplate.template_zero_pop_source
#print axioms S6.Pilot.ScopeTemplate.template_zero_close_source
#print axioms S6.Pilot.ScopeTemplate.template_zero_push_source

-- S6/Helpers/TemplateCalls.lean
#print axioms S6.Pilot.ScopeTemplate.source_index_path
#print axioms S6.Pilot.ScopeTemplate.token_address_surface
#print axioms S6.Pilot.ScopeTemplate.frame_call_path
#print axioms S6.Pilot.ScopeTemplate.frame_invoke_path

-- S6/Helpers/TemplateContext.lean
#print axioms S6.Pilot.ScopeTemplate.template_read_start
#print axioms S6.Pilot.ScopeTemplate.template_read_limit
#print axioms S6.Pilot.ScopeTemplate.template_read_scratch
#print axioms S6.Pilot.ScopeTemplate.template_read_frames
#print axioms S6.Pilot.ScopeTemplate.template_read_cursor
#print axioms S6.Pilot.ScopeTemplate.TemplateBindings.of_header
#print axioms S6.Pilot.ScopeTemplate.TemplateBindings.inputs
#print axioms S6.Pilot.ScopeTemplate.TemplateBindings.set_cursor
#print axioms S6.Pilot.ScopeTemplate.TemplateBindings.set_frames
#print axioms S6.Pilot.ScopeTemplate.TemplateBindings.set_aux
#print axioms S6.Pilot.ScopeTemplate.TemplateBindings.heap
#print axioms S6.Pilot.ScopeTemplate.TemplateBindings.header

-- S6/Helpers/TemplateDepth.lean
#print axioms S6.Pilot.ScopeTemplate.template_depth_store_source
#print axioms S6.Pilot.ScopeTemplate.template_depth_up_source
#print axioms S6.Pilot.ScopeTemplate.template_depth_pop_source
#print axioms S6.Pilot.ScopeTemplate.template_depth_down_source
#print axioms S6.Pilot.ScopeTemplate.template_depth_push_source
#print axioms S6.Pilot.ScopeTemplate.template_depth_plain_source
#print axioms S6.Pilot.ScopeTemplate.template_depth_quote_enter

-- S6/Helpers/TemplateEscape.lean
#print axioms S6.Pilot.ScopeTemplate.template_escape_source
#print axioms S6.Pilot.ScopeTemplate.template_escape_inputs

-- S6/Helpers/TemplateQuote.lean
#print axioms S6.Pilot.ScopeTemplate.template_quote_condition
#print axioms S6.Pilot.ScopeTemplate.template_quote_body_source
#print axioms S6.Pilot.ScopeTemplate.template_quote_loop_source

-- S6/Helpers/TemplateQuotedBranch.lean
#print axioms S6.Pilot.ScopeTemplate.template_quote_next_source
#print axioms S6.Pilot.ScopeTemplate.template_quote_none_source

-- S6/Helpers/TemplateRead.lean
#print axioms S6.Pilot.ScopeTemplate.token_start_surface

-- S6/Helpers/TemplateReplay.lean
#print axioms S6.Pilot.ScopeTemplate.writable_filter
#print axioms S6.Pilot.ScopeTemplate.writable_aux
#print axioms S6.Pilot.ScopeTemplate.writable_allowed
#print axioms S6.Pilot.ScopeTemplate.PureValue.trans
#print axioms S6.Pilot.ScopeTemplate.PureValue.var
#print axioms S6.Pilot.ScopeTemplate.PureValue.num
#print axioms S6.Pilot.ScopeTemplate.PureValue.noneSize
#print axioms S6.Pilot.ScopeTemplate.PureValue.someSize
#print axioms S6.Pilot.ScopeTemplate.PureValue.nat_binary
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.to_path
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.nil
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.letMut
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.binding
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.branch
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.elseIf
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.earlyReturn
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.continueLoop
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.append
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.invoke
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.addAssign
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.add_local
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.sub_local
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.store
#print axioms S6.Pilot.ScopeTemplate.pure_nat_eq
#print axioms S6.Pilot.ScopeTemplate.pure_nat_ne
#print axioms S6.Pilot.ScopeTemplate.pure_nat_lt
#print axioms S6.Pilot.ScopeTemplate.pure_nat_le
#print axioms S6.Pilot.ScopeTemplate.pure_nat_ge
#print axioms S6.Pilot.ScopeTemplate.pure_nat_add
#print axioms S6.Pilot.ScopeTemplate.pure_nat_sub
#print axioms S6.Pilot.ScopeTemplate.pure_local_eq
#print axioms S6.Pilot.ScopeTemplate.pure_local_eq_false
#print axioms S6.Pilot.ScopeTemplate.pure_andThen
#print axioms S6.Pilot.ScopeTemplate.pure_orElse
#print axioms S6.Pilot.ScopeTemplate.pure_conditional
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.prepend_completion
#print axioms S6.Pilot.ScopeTemplate.LoopReplay.stop
#print axioms S6.Pilot.ScopeTemplate.LoopReplay.next
#print axioms S6.Pilot.ScopeTemplate.LoopReplay.return_
#print axioms S6.Pilot.ScopeTemplate.TemplateReplay.annotatedLoop

-- S6/Helpers/TemplateValues.lean
#print axioms S6.Pilot.ScopeTemplate.pure_template_byte
#print axioms S6.Pilot.ScopeTemplate.pure_template_byte_snapshot
#print axioms S6.Pilot.ScopeTemplate.pure_template_top
#print axioms S6.Pilot.ScopeTemplate.pure_template_depth
#print axioms S6.Pilot.ScopeTemplate.pure_template_look
#print axioms S6.Pilot.ScopeTemplate.pure_template_dollar
#print axioms S6.Pilot.ScopeTemplate.pure_template_test
#print axioms S6.Pilot.ScopeTemplate.pure_template_limit
#print axioms S6.Pilot.ScopeTemplate.pure_template_rank
#print axioms S6.Pilot.ScopeTemplate.pure_template_cursor_inv
#print axioms S6.Pilot.ScopeTemplate.pure_template_frames_inv
#print axioms S6.Pilot.ScopeTemplate.pure_template_invariants

-- S6/Helpers/Traps.lean
#print axioms S6.Joint.halted_suffix
#print axioms S6.Joint.return_cannot_fail
#print axioms S6.Joint.return_pops
#print axioms S6.Joint.returned_no_failure
#print axioms S6.Joint.checked_no_failure
#print axioms S6.Joint.trap_of_normal

-- S6/Helpers/Trimmed.lean
#print axioms S6.Pilot.TrimmedScope.entry_clear
#print axioms S6.Pilot.TrimmedScope.scope_joint
#print axioms S6.Pilot.trimmed_end_normal
#print axioms S6.Pilot.trimmed_end_trap

-- S6/Helpers/TrimmedBody.lean
#print axioms S6.Pilot.TrimmedScope.step_path
#print axioms S6.Pilot.TrimmedScope.step_header
#print axioms S6.Pilot.TrimmedScope.step_heap

-- S6/Helpers/TrimmedIR.lean
#print axioms S6.Pilot.trimmed_ascii_exact
#print axioms S6.Pilot.trimmed_two_exact
#print axioms S6.Pilot.trimmed_three_exact
#print axioms S6.Pilot.trim_delta_bounds
#print axioms S6.Pilot.trimmed_iteration_exact

-- S6/Helpers/TrimmedLoopJoint.lean
#print axioms S6.Pilot.TrimmedScope.Header.read_transfer
#print axioms S6.Pilot.TrimmedScope.Header.todo_transfer
#print axioms S6.Pilot.TrimmedScope.loop_header_joint

-- S6/Helpers/TrimmedSource.lean
#print axioms S6.Pilot.TrimmedScope.Bindings.set_aux
#print axioms S6.Pilot.TrimmedScope.Header.set_aux
#print axioms S6.Pilot.TrimmedScope.Bindings.set_end
#print axioms S6.Pilot.TrimmedScope.Header.set_end
#print axioms S6.Pilot.TrimmedScope.pure_group
#print axioms S6.Pilot.TrimmedScope.pure_newline
#print axioms S6.Pilot.TrimmedScope.index_path
#print axioms S6.Pilot.TrimmedScope.sub_index
#print axioms S6.Pilot.TrimmedScope.condition_path
#print axioms S6.Pilot.TrimmedScope.invariant_path
#print axioms S6.Pilot.TrimmedScope.rank_path
#print axioms S6.Pilot.TrimmedScope.ascii_path
#print axioms S6.Pilot.TrimmedScope.gap_path
#print axioms S6.Pilot.TrimmedScope.two_path
#print axioms S6.Pilot.TrimmedScope.three_path

-- S6/Helpers/Vendor.lean
#print axioms S6.Pilot.vendor_entry_clear
#print axioms S6.Pilot.vendor_before_joint
#print axioms S6.Pilot.vendor_end_normal
#print axioms S6.Pilot.vendor_end_trap

-- S6/Helpers/VendorAfter.lean
#print axioms S6.Pilot.vendor_after_exact

-- S6/Helpers/VendorBefore0.lean
#print axioms S6.Pilot.vendor_before0_joint

-- S6/Helpers/VendorBefore7.lean
#print axioms S6.Pilot.vendor_before7_joint

-- S6/Helpers/VendorBefore8.lean
#print axioms S6.Pilot.vendor_before8_joint

-- S6/Helpers/VendorCall.lean
#print axioms S6.Pilot.VendorScope.ident_call

-- S6/Helpers/VendorIdentCall.lean
#print axioms S6.Pilot.call_ident_history

-- S6/Helpers/VendorLoop.lean
#print axioms S6.Pilot.vendor_history_progress
#print axioms S6.Pilot.vendor_loop_history

-- S6/Helpers/VendorPaths.lean
#print axioms S6.Pilot.VendorScope.source_body
#print axioms S6.Pilot.VendorScope.rejected_path
#print axioms S6.Pilot.VendorScope.accepted_path

-- S6/Helpers/VendorPrefix.lean
#print axioms S6.Pilot.VendorScope.set_overwrite
#print axioms S6.Pilot.VendorScope.branch_set
#print axioms S6.Pilot.VendorScope.prefix_path
#print axioms S6.Pilot.VendorScope.rejection_path

-- S6/Helpers/VendorSource.lean
#print axioms S6.Pilot.VendorScope.Data.set_aux
#print axioms S6.Pilot.VendorScope.size_sum
#print axioms S6.Pilot.VendorScope.index_path
#print axioms S6.Pilot.VendorScope.prefix_tests
#print axioms S6.Pilot.VendorScope.prefix_small

-- S6/Helpers/VendorSuffix.lean
#print axioms S6.Pilot.VendorScope.cursor_path
#print axioms S6.Pilot.VendorScope.loop_index
#print axioms S6.Pilot.VendorScope.limit_read
#print axioms S6.Pilot.VendorScope.less_path
#print axioms S6.Pilot.VendorScope.space_call_path
#print axioms S6.Pilot.VendorScope.condition_path
#print axioms S6.Pilot.VendorScope.invariant_path
#print axioms S6.Pilot.VendorScope.rank_path
#print axioms S6.Pilot.VendorScope.increment_path
#print axioms S6.Pilot.VendorScope.after_path
#print axioms S6.Pilot.VendorScope.suffix_path

-- S6/JointFields.lean
#print axioms S6.Joint.FieldEntry.read_set_record
#print axioms S6.Joint.FieldEntry.canonical_other
#print axioms S6.Joint.FieldEntry.state_no_loan
#print axioms S6.Joint.FieldEntry.canonical_read
#print axioms S6.Joint.Entry.emit_fields_iff_canonical

-- S6/JointHelpers.lean
#print axioms S6.Joint.helpers_ready

