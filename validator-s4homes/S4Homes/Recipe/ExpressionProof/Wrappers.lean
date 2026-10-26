import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.Unary

/-!
[observed] Syntax/static port of `S4Homes/R3/ExpressionProof/Wrappers.lean`.
The nozeroWide arithmetic and representation lemmas are reused unchanged.
[inferred] Casts and Boolean negation reuse the child/suffix split, retaining
arbitrary child control flow and every older evaluation slot.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — source signedness and Boolean negation agree with the emitted recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc FragmentV1.Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem boolNot_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (depth start finish : Nat) (arg : Expr) (value : Value)
    (hs : Slice image ctx depth (.boolNot arg) start finish)
    (heval : Showcase.FragmentV1.eval ir.frame ir.state (.boolNot arg) = .ok value)
    (ih : ∀ middle argValue, Showcase.FragmentV1.eval ir.frame ir.state arg = .ok argValue →
      Slice image ctx (depth+1) arg start middle →
      Result p image a ir s ctx (depth+1) middle argValue) :
    Result p image a ir s ctx depth finish value := by
  have hdepth := depth_bound image ctx depth (.boolNot arg) start finish hs
  simp only [Showcase.FragmentV1.eval] at heval
  obtain ⟨argValue,harg,hrest⟩ := bind_success _ _ _ heval
  obtain ⟨b,hb,hresult⟩ := bind_success _ _ _ hrest
  have sameArg := bool_success argValue b hb
  subst argValue
  have sameValue : value = .bool (!b) := (Except.ok.inj hresult).symm
  subst value
  apply extend_pure p candidate image h a ir s ctx depth start finish (.boolNot arg) arg
    (do FragmentV1Alloc.constant 1 1; ins (logical .eor 0 0 1)) boolNotCode (.bool b) (.bool (!b))
  · rw [ExpressionProof.expression]
    simp only [show ¬ depth ≥ 64 by omega, ite_false]
    rfl
  · exact R3.action_sequence _ _ _ _ (R3.action_constant 1 1) (R3.action_instruction _)
  · exact PureCode.boolNot
  · exact hs
  · intro middle hslice; exact ih middle _ harg hslice
  · intro t ht; exact boolNotCode_value t b ht

theorem cast_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (depth start finish : Nat) (target : Width) (sign : Signedness) (arg : Expr) (value : Value)
    (hc : ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (hs : Slice image ctx depth (.cast target sign arg) start finish)
    (heval : Showcase.FragmentV1.eval ir.frame ir.state (.cast target sign arg) = .ok value)
    (ih : ∀ middle argValue, Showcase.FragmentV1.eval ir.frame ir.state arg = .ok argValue →
      Slice image ctx (depth+1) arg start middle →
      Result p image a ir s ctx (depth+1) middle argValue) :
    Result p image a ir s ctx depth finish value := by
  have hdepth := depth_bound image ctx depth (.cast target sign arg) start finish hs
  let suffix : Ty → Build Unit := fun ty => do
    signedExtend 0 ty sign
    FragmentV1Alloc.normalize 0 (.int target .unsigned)
  have hexpr : ExpressionProof.expression ctx depth (.cast target sign arg) =
      (do ExpressionProof.expression ctx (depth+1) arg; let ty ← Certificate.expressionType ctx arg; suffix ty) := by
    rw [ExpressionProof.expression]
    simp only [show ¬ depth ≥ 64 by omega, ite_false]
    rfl
  obtain ⟨ty,hty⟩ : ∃ ty, Certificate.expressionType ctx arg = .ok ty := by
    obtain ⟨fresh, output, _, _, _, hb, _⟩ := hs
    rw [hexpr] at hb
    exact builder_type _ _ _ _ _ hb
  simp only [Showcase.FragmentV1.eval] at heval
  obtain ⟨argValue,harg,hvalue⟩ := bind_success _ _ _ heval
  cases argValue with
  | bool b | lane128 b => cases hvalue
  | bits source bits =>
    have hshape := type_correct p candidate image h a ir s ctx hc hd arg ty (.bits source bits) hty harg
    have sameValue : value = .bits target (BitVec.ofInt target.bits (integer sign bits)) :=
      (Except.ok.inj hvalue).symm
    subst value
    cases ty with
    | bool | lane128 => simp [Ty.accepts] at hshape
    | int sourceWidth sourceSign kind =>
      have same : sourceWidth = source := by simpa [Ty.accepts, width_beq] using hshape
      subst sourceWidth
      apply extend_pure p candidate image h a ir s ctx depth start finish (.cast target sign arg) arg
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
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
