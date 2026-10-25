import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.BooleanTail

/-!
[observed] Adapted from `Simulation/Expressions/BinaryResult.lean`; S3 remains unchanged.
[inferred] Every successfully evaluated scalar binary tail supplies one exact
recipe, its architectural frame, and its source value theorem.
-- @ref LLP 0002.003#34-producers — select proved operator ingredients using source operand shapes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem binary_result (ty : Ty) (op : BinOp) (sign : Signedness) (left right value : Value)
    (hdiv : op ≠ .div) (hrem : op ≠ .rem) (ht : ty.accepts left = true)
    (he : evalBinary op sign left right = .ok value) :
    ∃ code, ActionCode (binaryAction ty op sign) code ∧ PureCode code ∧
      ∀ s : Arm64.State, s.x 0 = valueBits left → s.x 1 = valueBits right →
        (Lower.execList code s).x 0 = valueBits value := by
  cases ty with
  | int width sourceSign kind =>
    obtain ⟨bits,rfl⟩ := accepts_integer width sourceSign kind left ht
    exact ⟨integerCode width op sign,integer_recipe width sourceSign sign kind op hdiv hrem,
      integer_pure width op sign,fun s hl hr => integer_value width op sign s bits right value hdiv hrem hl hr he⟩
  | lane128 =>
    cases left <;> simp only [Ty.accepts] at ht
    all_goals first | contradiction | cases he
  | bool =>
    cases left with
    | bits w bits | lane128 bits => simp [Ty.accepts] at ht
    | bool lb =>
      cases right with
      | bits w bits | lane128 bits => cases he
      | bool rb =>
        cases op with
        | eq =>
          have same : value = .bool (lb == rb) := (Except.ok.inj he).symm
          subst value
          exact ⟨booleanCode sign true,boolean_recipe sign true,boolean_pure sign true,
            fun s hl hr => boolean_value sign true lb rb s hl hr⟩
        | ne =>
          have same : value = .bool (lb != rb) := (Except.ok.inj he).symm
          subst value
          exact ⟨booleanCode sign false,boolean_recipe sign false,boolean_pure sign false,
            fun s hl hr => boolean_value sign false lb rb s hl hr⟩
        | add | sub | mul | div | rem | shl | shr | and | or | xor | lt | le | gt | ge => cases he

#print axioms binary_result
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
