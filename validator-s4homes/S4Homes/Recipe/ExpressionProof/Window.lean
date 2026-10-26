import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Window

/-!
[observed] Transport of the corresponding R3 expression slice lemmas.
-- @ref LLP 0002.003#118-s4-the-route — retain the proved shared resolver framing.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc FragmentV1.Recipe
open R3 R3.ExpressionProof
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def Slice (image : Image) (ctx : Context) (depth : Nat) (expr : Expr) (start finish : Nat) : Prop :=
  ActionSlice image (ExpressionProof.expression ctx depth expr) start finish

theorem Slice.of_shared (image : Image) (ctx : Context) (depth : Nat) (expr : Expr) (start finish : Nat)
    (h : ExpressionSlice image ctx depth expr start finish) : Slice image ctx depth expr start finish := by
  obtain ⟨fresh, output, code, all, instructions, hb, hg, hp, hr, ha, hn, hs⟩ := h
  exact ⟨fresh,output,code,all,instructions,hb,⟨{},code,Std.TreeMap.Raw.WF.emptyc,hg,Submap.refl _⟩,
    hp,hr,ha,hn,hs⟩


end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
