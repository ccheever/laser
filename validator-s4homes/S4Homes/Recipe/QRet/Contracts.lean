import S4Homes.Recipe.QRet.OperandAction
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions
import S4Homes.Recipe.CompilerFacts
import S4Homes.R3.ExplicitReturn
import S4Homes.R3.LoopExit

/-!
[observed] R3 return and loop-exit contracts are option independent. This
lane specializes only the recipe context and successful compilation.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved rows through atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1
set_option Elab.async false
abbrev Static := Recipe.Static atomicWide
abbrev ContextAt := Recipe.ContextAt atomicWide
abbrev ExpressionCorrect := Recipe.ExpressionCorrect atomicWide
abbrev ExpressionSlice := Recipe.ExpressionSlice
export Validator.Lower.FragmentV1.S4Homes.R3 (ActionCode Backed DataRel EvaluationFrame ExplicitReturnCorrect ImplicitReturnCorrect LoopExitSteps ResultSlots ReturnReady action_constant action_instruction action_memoryAt action_move action_normalize action_pure action_sequence action_signed action_slot_direct control_instruction dataRel_accesses dataRel_of_stateRel dataRel_readOnly dataRel_relabel dataRel_withPC gatherLabels_mark gatherLabels_transport itemBytes_transport nestedReturn nestedReturn_recipe representation resolveItem_transport resolveItems_transport resolveNode_transport resolved_instruction_slice run_bind_ok run_lift_ok stateRel_accesses stateRel_relabel toS3Node to_s3 transport_s3_step)
export Recipe (static_resolution compiled_symbolic recipeProgram_member recipeFunctions_member)
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
