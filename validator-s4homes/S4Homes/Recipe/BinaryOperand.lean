import S4Homes.Recipe.HomeOperand
import S4Homes.Recipe.Transport
import S4Homes.R3.ExpressionProof.BinaryResult

/-!
[observed] Every operator suffix is the existing proved binaryAction.
[inferred] Only operand preparation changes: it must preserve the LHS in x0.
-- @ref LLP 0002.003#118-s4-the-route — reuse all widths, signs and operators for direct RHS recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 FragmentV1.Recipe
open R3 (ActionCode action_sequence action_constant)
open R3.ExpressionProof (PureCode binaryAction binary_result)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem literal_binary (ty : Ty) (op : BinOp) (sign : Signedness)
    (left right value : Value) (hdiv : op ≠ .div) (hrem : op ≠ .rem)
    (typed : ty.accepts left = true) (evaluated : evalBinary op sign left right = .ok value) :
    ∃ code, ActionCode (do
        FragmentV1Alloc.constant 1 (valueBits right)
        binaryAction ty op sign) code ∧ PureCode code ∧
      ∀ s : Arm64.State, s.x 0 = valueBits left →
        (Lower.execList code s).x 0 = valueBits value := by
  obtain ⟨tail, action, pureTail, result⟩ := binary_result ty op sign left right value
    hdiv hrem typed evaluated
  refine ⟨compactConstant 1 (valueBits right) ++ tail,
    action_sequence _ _ _ _ (action_constant 1 _) action,
    (PureCode.constant 1 (Or.inr rfl) _).append pureTail, ?_⟩
  intro s lhs
  rw [Lower.execList_append]
  apply result
  · rw [compactConstant_other _ 1 0 _ (by decide)]
    exact lhs
  · exact compactConstant_value _ 1 _

theorem home_binary (p : Program) (image : Image)
    (options : LoweringOptions) (wide : options.wideHomes = true)
    (allocation : AllocationValid p image.allocation) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (layout : FunctionFrame) (layoutMember : layout ∈ image.allocation.frames)
    (bindings : BindingRel image a ir s ir.frame layout true)
    (binding : Binding) (bindingMember : binding ∈ ir.frame.bindings)
    (ty : Ty) (op : BinOp) (sign : Signedness) (left right value : Value)
    (defined : ir.state.cells binding.cell = some right)
    (lhs : s.machine.x 0 = valueBits left) (typed : ty.accepts left = true)
    (hdiv : op ≠ .div) (hrem : op ≠ .rem)
    (evaluated : evalBinary op sign left right = .ok value) :
    ∃ home ∈ layout.homes, home.name = binding.decl.name ∧ home.ty = binding.decl.ty ∧
      ∃ code, ActionCode (do readHome options layout home 1; binaryAction ty op sign) code ∧
        Word.Safe code s ∧ (Lower.execList code s.machine).x 0 = valueBits value := by
  obtain ⟨home, member, name, homeTy, safeHome, rhs⟩ := defined_home_operand p image allocation
    a ir s related layout layoutMember bindings binding bindingMember right defined
  obtain ⟨tail, action, pureTail, result⟩ := binary_result ty op sign left right value
    hdiv hrem typed evaluated
  refine ⟨home, member, name, homeTy, homeOperandCode layout home ++ tail, ?_, ?_, ?_⟩
  · rw [readHome_options options wide]
    exact action_sequence _ _ _ _ (homeOperand_recipe layout home) action
  · apply (Word.safe_append _ _ s).mpr
    exact ⟨safeHome, Word.safe_of_no_access tail _ pureTail.access⟩
  · rw [Lower.execList_append]
    exact result _ ((homeOperand_preserves_left layout home s.machine).trans lhs) rhs

#print axioms literal_binary
#print axioms home_binary
end Validator.Lower.FragmentV1.S4Homes.Recipe
