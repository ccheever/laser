import Validator.Lower.FragmentV1.Booleans
import Validator.Lower.FragmentV1.ScalarIR
import Validator.Lower.FragmentV1.SlotSafety
import Validator.Lower.FragmentV1.SlotValues
import Validator.Lower.FragmentV1.CertificateLexerControl
import Validator.Lower.FragmentV1.PrepExitObstruction
import Validator.Lower.FragmentV1.HomeObstructions
import Validator.Lower.FragmentV1.Exit
import Validator.Lower.FragmentV1.Refinement
import Validator.Lower.FragmentV1.ExpressionSyntax
import Validator.Lower.FragmentV1.ExpressionLeaves
import Validator.Lower.FragmentV1.StatementComposition
import Validator.Lower.FragmentV1.CallComposition
import Validator.Lower.FragmentV1.RawIngress
import Validator.Lower.FragmentV1.ControlContext
import Validator.Lower.FragmentV1.ContinuationObstruction
import Validator.Lower.FragmentV1.CertificateTests
import Validator.Lower.FragmentV1.Egress
import Validator.Lower.FragmentV1.Erasure
import Validator.Lower.FragmentV1.InterfaceObstructions
import Validator.Lower.FragmentV1.Fields
import Validator.Lower.FragmentV1.BooleanPC
import Validator.Lower.FragmentV1.LoopSource
import Validator.Lower.FragmentV1.DAGValidation
import Validator.Lower.FragmentV1.PhysicalIngress
import Validator.Lower.FragmentV1.DescriptorObstruction
import Validator.Lower.FragmentV1.CertificateParts

/-!
[observed] Axiom reports for this lane's proved word-composition ingredients
and runtime regressions. Simulation/Assembly reports the separately listed
split-lemma dependencies of the generic CompileSimulation assembly.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — report actual theorem dependencies, not an assumed compiler theorem.
-/
namespace Validator.Lower.FragmentV1

#print axioms Word.run_of_decodes
#print axioms Word.placed_step
#print axioms Word.dataSafe
#print axioms Word.fetchedPCsValid
#print axioms Word.spConstant
#print axioms Word.reservedConstant
#print axioms Word.execute_immutable
#print axioms Word.externalReturn
#print axioms Word.completion_of_path
#print axioms Word.raw_run
#print axioms Recipe.constant_value
#print axioms Recipe.normalize_correct
#print axioms Recipe.typedLoad_value
#print axioms Recipe.typedStore_int
#print axioms Recipe.readHome_indirect
#print axioms Recipe.writeHome_indirect
#print axioms Recipe.encoded_indirectLoad
#print axioms Recipe.encoded_store
#print axioms Recipe.restore_return
#print axioms Recipe.encoded_capture
#print axioms Recipe.encoded_restoreHost
#print axioms abi_of_restored
#print axioms Erased.zero_step
#print axioms stateRel_withLink


#print axioms Certificate.check_sound
#print axioms Certificate.of_resolved
#print axioms Certificate.Tests.accepts
#print axioms Expression.Tree.correct
#print axioms Expression.Tree.recipe
#print axioms Expression.Tree.encoded
#print axioms Statement.seq_normal
#print axioms Statement.seq_early
#print axioms Statement.ite_normal
#print axioms Statement.ite_early
#print axioms Calls.checkDAG_sound
#print axioms Calls.induction_on
#print axioms Calls.whole_call
#print axioms Recipe.copyResult_register
#print axioms Recipe.copyResult_frame
#print axioms Recipe.copyResult_indirect
#print axioms Recipe.rawSave_captures
#print axioms Recipe.rootExit_completion
#print axioms MachineCompletion.prepend
#print axioms refinesAt_of_raw_completion
#print axioms raw_run_of_completion
#print axioms completed_run_abi
#print axioms Certificate.lexer_loop_preparations_supported
#print axioms PrepExitObstruction.validated
#print axioms PrepExitObstruction.returned_outer
#print axioms PrepExitObstruction.emitted_inner_break
#print axioms HomeObstructions.rejects_noncanonical_binding
#print axioms HomeObstructions.actual_boolNot
#print axioms Recipe.spills_safe_of_stateRel
#print axioms Recipe.spill_reload_values
#print axioms Recipe.compactMemoryAt_initializes
#print axioms Recipe.castCode_value
#print axioms Recipe.unaryCountCode_value
#print axioms Recipe.boolNotCode_value
#print axioms Recipe.fieldAddressFromDescriptor_value
#print axioms Recipe.fieldLoad_value
#print axioms Recipe.comparisonCode_value
#print axioms Recipe.shiftCode_value
#print axioms Expression.pairCode_values
#print axioms Expression.compare_trees
#print axioms Expression.shift_trees
#print axioms Expression.BooleanTree.correct
#print axioms Expression.BooleanTree.source_eval
#print axioms Expression.BooleanTree.encoded
#print axioms Expression.BooleanTree.pc
#print axioms Word.located_of_linear_slice
#print axioms Statement.while_false
#print axioms Statement.while_prep_returned
#print axioms Statement.while_body_returned
#print axioms Statement.body_break
#print axioms Statement.body_continue
#print axioms Statement.body_normal
#print axioms Calls.validated_DAG
#print axioms Recipe.raw_capture_prefix
#print axioms Recipe.DescriptorInit.ingress_values
#print axioms Recipe.DescriptorInit.initialized
#print axioms Recipe.DescriptorInit.safe
#print axioms Recipe.zeroHomes_initialized
#print axioms Recipe.zeroHomes_read_frame
#print axioms Recipe.EntryPreparation.prefix
#print axioms DescriptorObstruction.private_ignored
#print axioms Certificate.resolve_of_parts
#print axioms Certificate.resolveItems_append
end Validator.Lower.FragmentV1
