/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprUnary.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprPure
import S4Homes.Recipe.ExpressionProof.Pure
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.PureCode
import S4Homes.Recipe.ExpressionProof.Shape

import S4Homes.R3.ExpressionProof.Unary
/-!
[inferred] Strengthen the existing S4Homes.Recipe.ExpressionProof.expression-composition proof with public
scope, retaining the original value and complete home-frame arguments.
[inferred] Unary scalar evaluation composes a recursively simulated child
with the exact recipe suffix, including the source's 64-bit count semantics.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve negation, complement and both bit counts.
-/
namespace SClean.Split.Values.Source.ScopedExpr
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.R3.ExpressionProof
open S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Validator.Lower.FragmentV1.Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

/-- The recursive premise is only the child's S4Homes.Recipe.ExpressionProof.expression result, never a
statement or a whole-callee execution premise. -/
theorem unary_correct (frame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : S4Homes.Recipe.ExpressionProof.Context) (depth start finish : Nat) (op : UnOp) (sign : Signedness) (arg : Expr) (value : Value)
    (hc : S4Homes.Recipe.ExpressionProof.ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (hs : S4Homes.Recipe.ExpressionProof.Slice image ctx depth (.unary op sign arg) start finish)
    (heval : Showcase.FragmentV1.eval ir.frame ir.state (.unary op sign arg) = .ok value)
    (ih : ∀ middle argValue, Showcase.FragmentV1.eval ir.frame ir.state arg = .ok argValue →
      S4Homes.Recipe.ExpressionProof.Slice image ctx (depth+1) arg start middle →
      Result frame codeBase p image a ir s ctx (depth+1) middle argValue) :
    Result frame codeBase p image a ir s ctx depth finish value := by
  have hdepth := S4Homes.Recipe.ExpressionProof.depth_bound image ctx depth (.unary op sign arg) start finish hs
  have hexpr : S4Homes.Recipe.ExpressionProof.expression ctx depth (.unary op sign arg) =
      (do S4Homes.Recipe.ExpressionProof.expression ctx (depth+1) arg; let ty ← Certificate.expressionType ctx arg; unaryAction ty op sign) := by
    cases op <;> rw [S4Homes.Recipe.ExpressionProof.expression] <;> simp only [show ¬ depth ≥ 64 by omega, ite_false] <;> rfl
  obtain ⟨ty, hty⟩ : ∃ ty, Certificate.expressionType ctx arg = .ok ty := by
    obtain ⟨fresh, output, _, _, _, hb, _⟩ := hs
    rw [hexpr] at hb
    exact S4Homes.R3.ExpressionProof.builder_type _ _ _ _ _ hb
  simp only [Showcase.FragmentV1.eval] at heval
  obtain ⟨argValue, harg, hvalue⟩ := S4Homes.Recipe.ExpressionProof.bind_success _ _ _ heval
  cases argValue with
  | bool b | lane128 b => cases hvalue
  | bits w bits =>
    have hshape := S4Homes.Recipe.ExpressionProof.type_correct p candidate image h a ir s ctx hc hd arg ty (.bits w bits) hty harg
    cases ty with
    | bool | lane128 => simp [Ty.accepts] at hshape
    | int sourceWidth sourceSign kind =>
      have same : sourceWidth = w := by simpa [Ty.accepts, S4Homes.Recipe.ExpressionProof.width_beq] using hshape
      subst sourceWidth
      apply extend_pure frame codeBase p candidate image h a ir s ctx depth start finish (.unary op sign arg) arg
        (unaryAction (.int w sourceSign kind) op sign) (unaryCode w op sign) (.bits w bits) value
      · rw [hexpr, hty]; rfl
      · exact unary_recipe w sourceSign sign kind op
      · exact unaryCode_pure w op sign
      · exact hs
      · intro middle hslice; exact ih middle _ harg hslice
      · intro t ht; exact unary_value w bits op sign t value ht hvalue

#print axioms unary_correct
end SClean.Split.Values.Source.ScopedExpr
