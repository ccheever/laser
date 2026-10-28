import Layout.Artifact
import Layout.Control
import Layout.Paths
import Layout.CheckedControl
import Layout.MemoryRelation
import Layout.Tests
import Layout.V2Boundary
import Layout.UseCertificate
import Layout.StaticUseGuards
import Layout.PoolGuard
import Layout.LiveSlots
import Layout.SourceGuards
import Layout.ImageMemory
import Layout.CheckedAddress
import Layout.PCRelation
import Layout.Progress
import Layout.UseObstructions
import Layout.LiveRules
import Layout.BoundsTests
import Layout.ControlFlow
import Layout.IndexedRules
import Layout.DeletedStep
import Layout.CheckedConditions
import Layout.InsertedStep
import Layout.SafetyFrames
import Layout.HomeGuards
import Layout.V2HomeBoundary

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] audit proved pilot exports, not open scratch propositions.
#print axioms Layout.condition_complement
#print axioms Layout.complemented_branch
#print axioms Layout.complemented_compare
#print axioms Layout.complemented_test
#print axioms Layout.unconditional_jump
#print axioms Layout.call_link
#print axioms Layout.Paths.ghost_step
#print axioms Layout.Paths.deleted_jump
#print axioms Layout.Paths.inserted_fallthrough
#print axioms Layout.Paths.inserted_taken
#print axioms Layout.Paths.complemented_targets
#print axioms Layout.CheckedControl.branchCond_sound
#print axioms Layout.MemoryRelation.read_eq
#print axioms Layout.MemoryRelation.store_equal
#print axioms Layout.MemoryRelation.saved_links_related
#print axioms Layout.MemoryRelation.restored_links_related
#print axioms Layout.MemoryRelation.pool_add
#print axioms Layout.MemoryRelation.pool_read
#print axioms Layout.Simulation.simulate_run
#print axioms Layout.Composition.completion_unique
#print axioms Layout.Composition.of_completions
#print axioms Layout.Composition.refines_of_transfer
#print axioms Layout.v2_refines_of_transfer
#print axioms S4V2R.V2.lexer_shape_recipe_refines
#print axioms Layout.Obstructions.adr_checked
#print axioms Layout.Obstructions.adr_old_result
#print axioms Layout.Obstructions.adr_new_result
#print axioms Layout.Obstructions.call_checked
#print axioms Layout.Obstructions.call_old_result
#print axioms Layout.Obstructions.call_new_result
#print axioms Layout.Tests.complemented_results
#print axioms Layout.Tests.inserted_checked
#print axioms Layout.Tests.inserted_old_return
#print axioms Layout.Tests.inserted_new_pending
#print axioms Layout.Tests.inserted_new_return

#print axioms Layout.permutation_inverses
#print axioms Layout.physical_members
#print axioms Layout.checked_block_bounds
#print axioms Layout.checked_old_cover
#print axioms Layout.checked_new_cover
#print axioms Layout.relocate_word
#print axioms Layout.relocate_word_range
#print axioms Layout.AddressUse.pure_sound
#print axioms Layout.AddressUse.MemoryPolicy.save
#print axioms Layout.AddressUse.MemoryPolicy.store
#print axioms Layout.AddressUse.MemoryPolicy.pool_load
#print axioms Layout.AddressUse.rule_sound
#print axioms Layout.AddressUse.checkUsesFast_rule
#print axioms Layout.AddressUse.checked_retained_step
#print axioms Layout.AddressUse.checkExit_registers
#print axioms Layout.AddressUse.FramePlacement.load_guard
#print axioms Layout.AddressUse.FramePlacement.store_guard
#print axioms Layout.AddressUse.static_guard_sound
#print axioms Layout.AddressUse.guard_sound
#print axioms Layout.AddressUse.pool_prefix_guard
#print axioms Layout.AddressUse.MemoryPolicy.live_initial
#print axioms Layout.AddressUse.MemoryPolicy.live_save
#print axioms Layout.AddressUse.MemoryPolicy.live_store
#print axioms Layout.AddressUse.live_save_sound
#print axioms Layout.AddressUse.live_restore_sound
#print axioms Layout.AddressUse.restore_ready_from_safety
#print axioms Layout.AddressUse.ghost_save_step
#print axioms Layout.AddressUse.private_entry_uninitialized
#print axioms Layout.AddressUse.live_entry
#print axioms Layout.AddressUse.source_access_avoids_slot
#print axioms Layout.checked_pool_bytes
#print axioms Layout.placed_store
#print axioms Layout.fetch_checked
#print axioms Layout.instruction_call
#print axioms Layout.instruction_adr
#print axioms Layout.instruction_literal
#print axioms Layout.call_continuation
#print axioms Layout.AddressUse.dataTarget_guard
#print axioms Layout.AddressUse.dataTarget_window
#print axioms Layout.AddressUse.call_guard_checked
#print axioms Layout.AddressUse.resume_checked
#print axioms Layout.branch_pc_checked
#print axioms Layout.body_next_checked
#print axioms Layout.complemented_pc_checked
#print axioms Layout.complemented_compare_pc
#print axioms Layout.complemented_test_pc
#print axioms Layout.deleted_pc_checked
#print axioms Layout.trampoline_step
#print axioms Layout.Progress.simulate_until
#print axioms Layout.Progress.positive_after_rank
#print axioms Layout.Progress.before_external_return
#print axioms Layout.Progress.check_rank
#print axioms Layout.AddressUse.Obstructions.alias_checked
#print axioms Layout.AddressUse.Obstructions.alias_uses_checked
#print axioms Layout.AddressUse.Obstructions.alias_old_result
#print axioms Layout.AddressUse.Obstructions.alias_new_result
#print axioms Layout.AddressUse.Obstructions.alias_guard_impossible
#print axioms Layout.AddressUse.Obstructions.range_checked
#print axioms Layout.AddressUse.Obstructions.range_uses_checked
#print axioms Layout.AddressUse.Obstructions.range_old_result
#print axioms Layout.AddressUse.Obstructions.range_new_result
#print axioms Layout.AddressUse.Obstructions.reject_pool_result
#print axioms Layout.AddressUse.Obstructions.reject_link_copy
#print axioms Layout.AddressUse.Obstructions.reject_pool_store
#print axioms Layout.AddressUse.keepsFrame_sound
#print axioms Layout.AddressUse.frame_register_checked
#print axioms Layout.AddressUse.frame_register_sequence
#print axioms Layout.AddressUse.MemoryPolicy.livePolicy_rel
#print axioms Layout.AddressUse.live_rule_sound
#print axioms Layout.AddressUse.checked_initialization
#print axioms Layout.AddressUse.ghost_rule_step
#print axioms Layout.AddressUse.checked_retained_live_step
#print axioms Layout.Bounds.transfer_sound
#print axioms Layout.Bounds.check_edge
#print axioms Layout.Bounds.step_actual
#print axioms Layout.Bounds.step_facts
#print axioms Layout.Bounds.trace_facts
#print axioms Layout.Bounds.entry_facts
#print axioms Layout.Bounds.demanded_pool_guard
#print axioms Layout.BoundsTests.alias_bounds_checked
#print axioms Layout.BoundsTests.alias_demands_checked
#print axioms Layout.BoundsTests.alias_progress_checked
#print axioms Layout.BoundsTests.reject_unguarded_range
#print axioms Layout.BoundsTests.demand_needs_address
#print axioms Layout.BoundsTests.reject_wrong_bound
#print axioms Layout.BoundsTests.reject_degenerate_branch
#print axioms Layout.BoundsTests.reject_wrong_pointer_add
#print axioms Layout.AddressUse.resume_internal_edge
#print axioms Layout.AddressUse.checked_control_allowed
#print axioms Layout.AddressUse.successor_coordinate
#print axioms Layout.AddressUse.link_register_checked
#print axioms Layout.AddressUse.checked_bounds_step
#print axioms Layout.BoundsTests.alias_all_finite_checks
#print axioms Layout.BoundsTests.alias_public_load_rejected
#print axioms Layout.AddressUse.indexed_data_load_sound
#print axioms Layout.AddressUse.indexed_data_store_sound
#print axioms Layout.AddressUse.indexed_pool_load_sound
#print axioms Layout.AddressUse.indexed_rule_sound
#print axioms Layout.AddressUse.direct_unsigned_bound
#print axioms Layout.AddressUse.indexed_byte_pool_guard
#print axioms Layout.AddressUse.checked_deleted_step
#print axioms Layout.complemented_compare_pc_checked
#print axioms Layout.complemented_test_pc_checked
#print axioms Layout.inserted_continuation
#print axioms Layout.checked_inserted_fallthrough
#print axioms Layout.SafetyFrames.dataSafe_tail
#print axioms Layout.SafetyFrames.dataSafe_run_immutable
#print axioms Layout.SafetyFrames.placed_of_safe_run
#print axioms Layout.SafetyFrames.dataSafe_store_outside_readonly
#print axioms Layout.SafetyFrames.placed_prefix_of_entry
#print axioms Layout.SafetyFrames.codePC_coordinate
#print axioms Layout.SafetyFrames.frame_at_prefix
#print axioms Layout.AddressUse.home_pointer_guards
#print axioms Layout.AddressUse.binding_indirect_pointer
#print axioms Layout.V2Homes.allocation_checked
#print axioms Layout.V2Homes.actual_allocation_checked
