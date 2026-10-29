/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprWrappers.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprUnary
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.Unary

/-!
[inferred] Strengthen the existing S4Homes.Recipe.ExpressionProof.expression-composition proof with public
scope, retaining the original value and complete home-frame arguments.
[inferred] Casts and Boolean negation reuse the child/suffix split, retaining
arbitrary child control flow and every older evaluation slot.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — source signedness and Boolean negation agree with the emitted recipes.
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

theorem boolNot_correct (frame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : S4Homes.Recipe.ExpressionProof.Context) (depth start finish : Nat) (arg : Expr) (value : Value)
    (hs : S4Homes.Recipe.ExpressionProof.Slice image ctx depth (.boolNot arg) start finish)
    (heval : Showcase.FragmentV1.eval ir.frame ir.state (.boolNot arg) = .ok value)
    (ih : ∀ middle argValue, Showcase.FragmentV1.eval ir.frame ir.state arg = .ok argValue →
      S4Homes.Recipe.ExpressionProof.Slice image ctx (depth+1) arg start middle →
      Result frame codeBase p image a ir s ctx (depth+1) middle argValue) :
    Result frame codeBase p image a ir s ctx depth finish value := by
  have hdepth := S4Homes.Recipe.ExpressionProof.depth_bound image ctx depth (.boolNot arg) start finish hs
  simp only [Showcase.FragmentV1.eval] at heval
  obtain ⟨argValue,harg,hrest⟩ := S4Homes.Recipe.ExpressionProof.bind_success _ _ _ heval
  obtain ⟨b,hb,hresult⟩ := S4Homes.Recipe.ExpressionProof.bind_success _ _ _ hrest
  have sameArg := S4Homes.Recipe.ExpressionProof.bool_success argValue b hb
  subst argValue
  have sameValue : value = .bool (!b) := (Except.ok.inj hresult).symm
  subst value
  apply extend_pure frame codeBase p candidate image h a ir s ctx depth start finish (.boolNot arg) arg
    (do FragmentV1Alloc.constant 1 1; ins (logical .eor 0 0 1)) boolNotCode (.bool b) (.bool (!b))
  · rw [S4Homes.Recipe.ExpressionProof.expression]
    simp only [show ¬ depth ≥ 64 by omega, ite_false]
    rfl
  · exact R3.action_sequence _ _ _ _ (R3.action_constant 1 1) (R3.action_instruction _)
  · exact PureCode.boolNot
  · exact hs
  · intro middle hslice; exact ih middle _ harg hslice
  · intro t ht; exact boolNotCode_value t b ht

theorem cast_correct (frame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : S4Homes.Recipe.ExpressionProof.Context) (depth start finish : Nat) (target : Width) (sign : Signedness) (arg : Expr) (value : Value)
    (hc : S4Homes.Recipe.ExpressionProof.ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (hs : S4Homes.Recipe.ExpressionProof.Slice image ctx depth (.cast target sign arg) start finish)
    (heval : Showcase.FragmentV1.eval ir.frame ir.state (.cast target sign arg) = .ok value)
    (ih : ∀ middle argValue, Showcase.FragmentV1.eval ir.frame ir.state arg = .ok argValue →
      S4Homes.Recipe.ExpressionProof.Slice image ctx (depth+1) arg start middle →
      Result frame codeBase p image a ir s ctx (depth+1) middle argValue) :
    Result frame codeBase p image a ir s ctx depth finish value := by
  have hdepth := S4Homes.Recipe.ExpressionProof.depth_bound image ctx depth (.cast target sign arg) start finish hs
  let suffix : Ty → Build Unit := fun ty => do
    signedExtend 0 ty sign
    FragmentV1Alloc.normalize 0 (.int target .unsigned)
  have hexpr : S4Homes.Recipe.ExpressionProof.expression ctx depth (.cast target sign arg) =
      (do S4Homes.Recipe.ExpressionProof.expression ctx (depth+1) arg; let ty ← Certificate.expressionType ctx arg; suffix ty) := by
    rw [S4Homes.Recipe.ExpressionProof.expression]
    simp only [show ¬ depth ≥ 64 by omega, ite_false]
    rfl
  obtain ⟨ty,hty⟩ : ∃ ty, Certificate.expressionType ctx arg = .ok ty := by
    obtain ⟨fresh, output, _, _, _, hb, _⟩ := hs
    rw [hexpr] at hb
    exact S4Homes.R3.ExpressionProof.builder_type _ _ _ _ _ hb
  simp only [Showcase.FragmentV1.eval] at heval
  obtain ⟨argValue,harg,hvalue⟩ := S4Homes.Recipe.ExpressionProof.bind_success _ _ _ heval
  cases argValue with
  | bool b | lane128 b => cases hvalue
  | bits source bits =>
    have hshape := S4Homes.Recipe.ExpressionProof.type_correct p candidate image h a ir s ctx hc hd arg ty (.bits source bits) hty harg
    have sameValue : value = .bits target (BitVec.ofInt target.bits (integer sign bits)) :=
      (Except.ok.inj hvalue).symm
    subst value
    cases ty with
    | bool | lane128 => simp [Ty.accepts] at hshape
    | int sourceWidth sourceSign kind =>
      have same : sourceWidth = source := by simpa [Ty.accepts, S4Homes.Recipe.ExpressionProof.width_beq] using hshape
      subst sourceWidth
      apply extend_pure frame codeBase p candidate image h a ir s ctx depth start finish (.cast target sign arg) arg
        (suffix (.int source sourceSign kind)) (castCode source target sign) (.bits source bits)
        (.bits target (BitVec.ofInt target.bits (integer sign bits)))
      · rw [hexpr, hty]; rfl
      · exact R3.action_sequence _ _ _ _ (R3.action_signed source 0 sign sourceSign kind)
          (R3.action_normalize target 0 .unsigned .machine)
      · exact PureCode.cast source target sign
      · exact hs
      · intro middle hslice; exact ih middle _ harg hslice
      · intro t ht; exact castCode_value t source target sign bits ht

#print axioms boolNot_correct
#print axioms cast_correct
end SClean.Split.Values.Source.ScopedExpr
