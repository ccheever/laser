import S4Homes.Recipe.ExpressionProof.Shape
import S4Homes.Recipe.ExpressionProof.Pure
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.RangeBody
import S4Homes.Recipe.ExpressionProof.Induction

/-!
[observed] Syntax/static port of `S4Homes/R3/ExpressionProof/Range.lean`.
The nozeroWide arithmetic and representation lemmas are reused unchanged.
[inferred] inRange first simulates its integer child. Disjoint or reversed
ranges return false directly; overlapping ranges use the checked branch body.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — cover the full accepted inRange generator.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc FragmentV1.Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def rangeAction (ty : Ty) (sign : Signedness) (lo hi : Int) : Build Unit := do
  let bits := bitsOf ty
  let low : Int := if sign == .signed then -(2^(bits-1) : Nat) else 0
  let high : Int := if sign == .signed then (2^(bits-1) : Nat)-1 else (2^bits : Nat)-1
  if hi < low || high < lo || hi < lo then FragmentV1Alloc.constant 0 0
  else
    signedExtend 0 ty sign
    let failed ← freshLabel
    let doneLabel ← freshLabel
    if low < lo then
      FragmentV1Alloc.constant 1 (BitVec.ofInt 64 lo)
      FragmentV1Alloc.compare 0 1
      emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .lt sign)) failed)
    if hi < high then
      FragmentV1Alloc.constant 1 (BitVec.ofInt 64 hi)
      FragmentV1Alloc.compare 0 1
      emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .gt sign)) failed)
    FragmentV1Alloc.constant 0 1
    emit (.branch false doneLabel)
    mark failed
    FragmentV1Alloc.constant 0 0
    mark doneLabel

theorem rangeAction_int (width : Width) (sourceSign sign : Signedness) (kind : SourceKind) (lo hi : Int) :
    rangeAction (.int width sourceSign kind) sign lo hi =
      if hi < domainLo width sign ∨ domainHi width sign < lo ∨ hi < lo then FragmentV1Alloc.constant 0 0
      else (do signedExtend 0 (.int width sourceSign kind) sign; rangeBody width sign lo hi) := by
  by_cases hs : (sign == .signed) = true
  all_goals
    by_cases hb : hi < domainLo width sign ∨ domainHi width sign < lo ∨ hi < lo
    all_goals
      by_cases hl : domainLo width sign < lo
      all_goals
        by_cases hh : hi < domainHi width sign
        all_goals
          simp only [domainLo,domainHi,hs,ite_true,ite_false,Bool.false_eq_true] at hb hl hh
          simp only [rangeAction,bitsOf,rangeBody,rangeChecks,optionalTest,rangeTest,rangeSuccess,
            rangeCondition,domainLo,domainHi,hs,hb,hl,hh,bind_assoc,or_assoc,
            Bool.or_eq_true,decide_eq_true_eq,Bool.false_eq_true,ite_true,ite_false,pure_bind]

theorem range_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (sign : Signedness) (arg : Expr) (lo hi : Int)
    (ih : CorrectFor p image arg) : CorrectFor p image (.inRange sign arg lo hi) := by
  intro a ir s ctx depth start finish value hc hd hs hpc heval
  have hdepth := depth_bound image ctx depth (.inRange sign arg lo hi) start finish hs
  have hexpr : ExpressionProof.expression ctx depth (.inRange sign arg lo hi) =
      (do ExpressionProof.expression ctx (depth+1) arg; let ty ← Certificate.expressionType ctx arg; rangeAction ty sign lo hi) := by
    rw [ExpressionProof.expression]
    simp only [show ¬ depth ≥ 64 by omega,ite_false]
    rfl
  obtain ⟨ty,hty⟩ : ∃ ty, Certificate.expressionType ctx arg = .ok ty := by
    obtain ⟨fresh,output,_,_,_,hb,_⟩ := hs
    rw [hexpr] at hb
    exact builder_type _ _ _ _ _ hb
  simp only [Showcase.FragmentV1.eval] at heval
  obtain ⟨argValue,harg,hrest⟩ := bind_success _ _ _ heval
  cases argValue with
  | bool b | lane128 b => cases hrest
  | bits width bits =>
    have hv : value = .bool (decide (lo ≤ integer sign bits) && decide (integer sign bits ≤ hi)) := by
      simpa [Value.asInt,bind,Except.bind,pure,Except.pure] using hrest.symm
    subst value
    have hshape := type_correct p candidate image h a ir s ctx hc hd arg ty (.bits width bits) hty harg
    cases ty with
    | bool | lane128 => simp [Ty.accepts] at hshape
    | int sourceWidth sourceSign kind =>
      have same : sourceWidth = width := by simpa [Ty.accepts,width_beq] using hshape
      subst sourceWidth
      have hdomain := integer_domain width sign bits
      have hexprInt : ExpressionProof.expression ctx depth (.inRange sign arg lo hi) =
          (do ExpressionProof.expression ctx (depth+1) arg; rangeAction (.int width sourceSign kind) sign lo hi) := by
        rw [hexpr,hty]; rfl
      rw [rangeAction_int] at hexprInt
      by_cases hbad : hi < domainLo width sign ∨ domainHi width sign < lo ∨ hi < lo
      · have hfalse : (decide (lo ≤ integer sign bits) && decide (integer sign bits ≤ hi)) = false := by
          by_cases hl : lo ≤ integer sign bits
          · have hh : ¬ integer sign bits ≤ hi := by omega
            simp [hh]
          · simp [hl]
        rw [hfalse]
        apply extend_pure p candidate image h a ir s ctx depth start finish (.inRange sign arg lo hi) arg
          (FragmentV1Alloc.constant 0 0) (compactConstant 0 0) (.bits width bits) (.bool false)
        · rw [hexprInt,if_pos hbad]
        · exact R3.action_constant 0 0
        · exact PureCode.constant 0 (Or.inl rfl) 0
        · exact hs
        · intro middle hslice; exact ih a ir s ctx (depth+1) start middle _ hc hd hslice hpc harg
        · intro t _; exact compactConstant_value t 0 0
      · let extension : Build Unit := signedExtend 0 (.int width sourceSign kind) sign
        let body := rangeBody width sign lo hi
        have hbody : Framed body := rangeBody_framed width sign lo hi
        have htail : Framed (do extension; body) := (Framed.signed _ _ _).bind (fun _ => hbody)
        have hfull : ActionSlice image (do ExpressionProof.expression ctx (depth+1) arg; extension; body) start finish := by
          have hh : ActionSlice image (ExpressionProof.expression ctx depth (.inRange sign arg lo hi)) start finish := hs
          rw [hexprInt,if_neg hbad] at hh
          exact hh
        obtain ⟨argEnd,hchild,htailSlice⟩ := ActionSlice.sequence image (ExpressionProof.expression ctx (depth+1) arg)
          (do extension; body) start finish htail hfull
        obtain ⟨extendedEnd,hextension,hbodySlice⟩ := ActionSlice.sequence image extension body argEnd finish hbody htailSlice
        obtain ⟨t,ht⟩ := ih a ir s ctx (depth+1) start argEnd (.bits width bits) hc hd hchild hpc harg
        let extendedCode := signedCode width sign 0
        have hx : (Lower.execList extendedCode t.machine).x 0 = BitVec.ofInt 64 (integer sign bits) := by
          rw [signedCode_input _ _ _ _ _ ht.2.2.1,extended_integer]
        have hu := pure_action_post p candidate image h a ir t ctx (depth+1) argEnd extendedEnd
          (.bits .w64 (BitVec.ofInt 64 (integer sign bits))) extension extendedCode ht.2.2.2.1 hextension ht.2.1
          (R3.action_signed width 0 sign sourceSign kind) (PureCode.signed width sign)
          (by simpa [valueBits,Width.bits] using hx)
        obtain ⟨v,hv⟩ := rangeBody_correct p candidate image h a ir (Word.execute extendedCode t) ctx (depth+1)
          extendedEnd finish width sign (integer sign bits) lo hi hu.2.2.2.1 hbodySlice hu.2.1
          (by simpa [valueBits,Width.bits] using hu.2.2.1) hdomain.1 hdomain.2 hbad
        have hwhole := EvaluationPost.trans p image a ir s t v ctx (depth+1) argEnd finish _ _ ht
          (EvaluationPost.trans p image a ir t _ v ctx (depth+1) extendedEnd finish _ _ hu hv)
        exact Result.lower p image a ir s ctx depth (depth+1) finish _ (by omega) ⟨v,hwhole⟩

#print axioms range_correct
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
