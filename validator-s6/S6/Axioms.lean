import S6.SurfaceProgram
import S6.SurfaceConstructTests
import S6.SurfaceEvidence
import S6.IdentRefinement
import S6.EmitRefinement
import S6.SurfaceTraps
import S6.SurfaceTests
import S6.Preparation
import S6.SurfaceFrame
import S6.SurfaceExecute
import S6.TemplateBoundary
import S6.TemplateFullIR
import S6.SurfaceTemplateEscape
import S6.TemplateRefinement

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — explicit S6 pilot headline axiom audit.
#print axioms S6.Pilot.ident_end_refines_surface
#print axioms S6.Pilot.emit_refines_surface
#print axioms S6.Surface.eager_predicate_simulation
#print axioms S6.Surface.short_circuit_preparation
#print axioms S6.Surface.structured_while_prefix
#print axioms S6.Pilot.record_store_scalarization
#print axioms S6.Surface.scalar_option_guard_trap
#print axioms S6.Surface.size_add_guard_trap
#print axioms S6.Surface.u32_shift8_guard_trap
#print axioms S6.Surface.memory_guard_trap
#print axioms S6.Surface.index_guard_trap
#print axioms S6.Pilot.ident_end_roundTrip
#print axioms S6.Pilot.emit_roundTrip
#print axioms S6.Pilot.tokenDecl_roundTrip
#print axioms S6.Pilot.stateDecl_roundTrip

#print axioms S6.Pilot.frame_roundTrip
#print axioms S6.Pilot.template_end_roundTrip
#print axioms S6.Pilot.frame_refines_surface
#print axioms S6.Surface.exec_append
#print axioms S6.Surface.replay_loop
#print axioms S6.Surface.execute_sound
#print axioms S6.Surface.conditional_selected
#print axioms S6.Surface.some_size
#print axioms S6.Surface.none_size
#print axioms S6.Surface.option_size_injective
#print axioms S6.Surface.call_effect
#print axioms S6.Pilot.template_ir_completion
#print axioms S6.Pilot.full_frames_update
#print axioms S6.Pilot.full_frames_unique
#print axioms S6.Pilot.template_exec_sound_full
#print axioms S6.Pilot.template_loop_and_after_full
#print axioms S6.Pilot.template_full_ir_joint
#print axioms S6.Pilot.template_escape_source
#print axioms S6.Pilot.template_end_refines_surface
#print axioms S6.Pilot.template_body_joint
#print axioms S6.Pilot.template_quote_loop_source
#print axioms S6.Pilot.template_loop_and_after_joint
#print axioms S6.Pilot.template_full_ir_source_joint

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — complete surface closure and generic machinery.
#print axioms S6.Pilot.hex_roundTrip
#print axioms S6.Pilot.space_roundTrip
#print axioms S6.Pilot.declaration_roundTrip
#print axioms S6.Pilot.vendor_end_roundTrip
#print axioms S6.Pilot.trimmed_end_roundTrip
#print axioms S6.Pilot.punct_roundTrip
#print axioms S6.Pilot.threshold_digit_roundTrip
#print axioms S6.Pilot.number_overflows_roundTrip
#print axioms S6.Pilot.scan_line_roundTrip
#print axioms S6.Pilot.lex_spans_roundTrip
#print axioms S6.Pilot.refusalDecl_roundTrip
#print axioms S6.Pilot.levelDecl_roundTrip
#print axioms S6.Pilot.lexOutDecl_roundTrip
#print axioms S6.Pilot.full_program_count
#print axioms S6.Pilot.token_full_schema
#print axioms S6.Pilot.state_schema
#print axioms S6.Pilot.refusal_schema
#print axioms S6.Pilot.level_schema
#print axioms S6.Pilot.lexOut_schema
#print axioms S6.Surface.runMachine_sound
#print axioms S6.Surface.runUntil_sound
#print axioms S6.Surface.prepare_call_sound
#print axioms S6.Surface.execute_traps
#print axioms S6.Surface.machine_steps_trans
#print axioms S6.Surface.call_statement
#print axioms S6.Surface.call_binding
#print axioms S6.Surface.copy_out_heap
#print axioms S6.Surface.copy_out_effect
#print axioms S6.Surface.option_size_unwrap
#print axioms S6.Surface.option_size_is_none
#print axioms S6.Surface.match_nat_selected
#print axioms S6.Surface.boolean_not
#print axioms S6.Surface.cast_checked
#print axioms S6.Surface.checked_int_range
