import S4Homes.Recipe.ExpressionProof.Slices
import S4Homes.R3.ExpressionProof.SiblingSlices

/-!
[observed] Transport of the corresponding R3 expression slice lemmas.
-- @ref LLP 0002.003#118-s4-the-route — reuse action sequencing for recursive recipe suffixes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc FragmentV1.Recipe
open R3 R3.ExpressionProof
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem depth_bound (image : Image) (ctx : Context) (depth : Nat) (expr : Expr)
    (start finish : Nat) (hs : Slice image ctx depth expr start finish) : depth < 64 := by
  by_cases hdepth : depth < 64
  · exact hdepth
  have hn : ¬ depth < 64 := hdepth
  obtain ⟨fresh, output, labels, all, instructions, hb, _⟩ := hs
  have fail : ExpressionProof.expression ctx depth expr = throw (.unsupported "expression nesting exceeds 64 temporaries") := by
    rw [ExpressionProof.expression.eq_def]
    simp only [show depth ≥ 64 by omega, ite_true]
    rfl
  rw [fail] at hb
  cases hb


theorem slice_suffix (image : Image) (ctx : Context) (depth childDepth : Nat)
    (expr child : Expr) (start finish : Nat) (suffix : Build Unit) (code : List Arm64.Instr)
    (he : ExpressionProof.expression ctx depth expr = (do ExpressionProof.expression ctx childDepth child; suffix))
    (ha : R3.ActionCode suffix code) (hs : Slice image ctx depth expr start finish) :
    ∃ middle, Slice image ctx childDepth child start middle ∧
      finish = middle + 4*code.length ∧ middle % 4 = 0 ∧
      (image.intentions.drop (middle/4)).take code.length = code := by
  have full : ActionSlice image (do expression ctx childDepth child; suffix) start finish := by
    change ActionSlice image (expression ctx depth expr) start finish at hs
    simpa only [he] using hs
  obtain ⟨middle, childSlice, suffixSlice⟩ := ActionSlice.sequence image _ _ start finish
    (Framed.of_actionCode _ _ ha) full
  obtain ⟨hf, hm, _, hc⟩ := ActionSlice.code image suffix middle finish code ha suffixSlice
  exact ⟨middle, childSlice, hf, hm, hc⟩

end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
