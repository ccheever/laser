import Layout.Artifact
import Layout.Control
import Layout.Paths
import Layout.CheckedControl
import Layout.MemoryRelation
import Layout.Tests
import Layout.V2Boundary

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
