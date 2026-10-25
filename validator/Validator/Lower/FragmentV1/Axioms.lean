import Validator.Lower.FragmentV1.Egress
import Validator.Lower.FragmentV1.Erasure
import Validator.Lower.FragmentV1.InterfaceObstructions

/-!
[observed] Axiom reports for this lane's proved word-composition ingredients
and frozen-interface obstruction. No CompileSimulation instance is claimed.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — report actual theorem dependencies, not an assumed compiler theorem.
-/
namespace Validator.Lower.FragmentV1

#print axioms Word.run_of_decodes
#print axioms Word.placed_step
#print axioms Word.dataSafe
#print axioms Word.fetchedPCsValid
#print axioms Word.spConstant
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
#print axioms no_compileSimulation_of_completed_body

end Validator.Lower.FragmentV1
