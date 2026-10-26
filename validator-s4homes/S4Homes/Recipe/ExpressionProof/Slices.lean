import S4Homes.Recipe.ExpressionProof.Window
import S4Homes.R3.ExpressionProof.Slices

/-!
[observed] Transport of the corresponding R3 expression slice lemmas.
-- @ref LLP 0002.003#118-s4-the-route — locate actual recipe code through the proved generic action slice.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc FragmentV1.Recipe
open R3 R3.ExpressionProof
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem slice_action (image : Image) (ctx : Context) (depth : Nat) (expr : Expr)
    (start finish : Nat) (code : List Arm64.Instr)
    (ha : R3.ActionCode (ExpressionProof.expression ctx depth expr) code)
    (hs : Slice image ctx depth expr start finish) :
    finish = start + 4*code.length ∧ start % 4 = 0 ∧
      start + 4*code.length ≤ 4*image.codeWords ∧
      (image.intentions.drop (start/4)).take code.length = code := by
  exact ActionSlice.code image _ start finish code ha hs

end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
