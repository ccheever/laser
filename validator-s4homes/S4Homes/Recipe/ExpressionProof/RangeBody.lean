import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.RangeBlocks

/-!
[observed] Syntax/static port of `S4Homes/R3/ExpressionProof/RangeBody.lean`.
The nozeroWide arithmetic and representation lemmas are reused unchanged.
[inferred] The normal range path composes only the selected comparison edges;
omitted comparisons are discharged by the operand's mathematical domain.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact inclusive integer range semantics.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc FragmentV1.Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def rangeChecks (width : Width) (sign : Signedness) (lo hi : Int) (failed doneLabel : Label) : Build Unit := do
  optionalTest (domainLo width sign < lo) sign false lo failed
  optionalTest (hi < domainHi width sign) sign true hi failed
  rangeSuccess doneLabel
  mark failed
  FragmentV1Alloc.constant 0 0
  mark doneLabel

def rangeBody (width : Width) (sign : Signedness) (lo hi : Int) : Build Unit := do
  let failed ← freshLabel
  let doneLabel ← freshLabel
  rangeChecks width sign lo hi failed doneLabel

theorem rangeChecks_framed (width : Width) (sign : Signedness) (lo hi : Int) (failed doneLabel : Label) :
    Framed (rangeChecks width sign lo hi failed doneLabel) := by
  exact (optionalTest_framed _ _ _ _ _).bind (fun _ =>
    (optionalTest_framed _ _ _ _ _).bind (fun _ =>
    (rangeSuccess_framed doneLabel).bind (fun _ =>
    (Framed.emit _).bind (fun _ => (Framed.constant 0 0).bind (fun _ => Framed.emit _)))))

theorem rangeBody_framed (width : Width) (sign : Signedness) (lo hi : Int) :
    Framed (rangeBody width sign lo hi) :=
  Framed.fresh.bind (fun failed => Framed.fresh.bind (fun doneLabel =>
    rangeChecks_framed width sign lo hi failed doneLabel))

theorem rangeBody_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (depth start finish : Nat) (width : Width) (sign : Signedness) (x lo hi : Int)
    (hd : DataRel p image a ir s)
    (hs : ActionSlice image (rangeBody width sign lo hi) start finish)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) (hx : s.machine.x 0 = BitVec.ofInt 64 x)
    (hxl : domainLo width sign ≤ x) (hxh : x ≤ domainHi width sign)
    (hoverlap : ¬ (hi < domainLo width sign ∨ domainHi width sign < lo ∨ hi < lo)) :
    ∃ t, EvaluationPost p image a ir s t ctx depth finish (.bool (decide (lo ≤ x) && decide (x ≤ hi))) := by
  obtain ⟨code,all,hfixed⟩ := ActionSlice.fix image _ start finish hs
  obtain ⟨failed,hfixed⟩ := ActionSliceAt.freshBind image code all _ start finish hfixed
  obtain ⟨doneLabel,hfixed⟩ := ActionSliceAt.freshBind image code all _ start finish hfixed
  let lower := optionalTest (domainLo width sign < lo) sign false lo failed
  let upper := optionalTest (hi < domainHi width sign) sign true hi failed
  let ending : Build Unit := do rangeSuccess doneLabel; mark failed; FragmentV1Alloc.constant 0 0; mark doneLabel
  have he : Framed ending := (rangeSuccess_framed doneLabel).bind (fun _ =>
    (Framed.emit _).bind (fun _ => (Framed.constant 0 0).bind (fun _ => Framed.emit _)))
  obtain ⟨lowerEnd,hlower,hrest⟩ := ActionSliceAt.sequence image code all lower (do upper; ending)
    start finish ((optionalTest_framed _ _ _ _ _).bind (fun _ => he)) hfixed
  obtain ⟨upperEnd,hupper,hending⟩ := ActionSliceAt.sequence image code all upper ending lowerEnd finish he hrest
  obtain ⟨failByte,hsuccess,hrest⟩ := ActionSliceAt.sequence image code all (rangeSuccess doneLabel)
    (do mark failed; FragmentV1Alloc.constant 0 0; mark doneLabel) upperEnd finish
    ((Framed.emit _).bind (fun _ => (Framed.constant 0 0).bind (fun _ => Framed.emit _))) hending
  obtain ⟨failStart,hmark,hrest⟩ := ActionSliceAt.sequence image code all (mark failed)
    (do FragmentV1Alloc.constant 0 0; mark doneLabel) failByte finish
    ((Framed.constant 0 0).bind (fun _ => Framed.emit _)) hrest
  obtain ⟨hfailStart,hfailed⟩ := ActionSliceAt.mark image code all failed failByte failStart hmark
  subst failStart
  obtain ⟨falseEnd,hfalse,hmark⟩ := ActionSliceAt.sequence image code all (FragmentV1Alloc.constant 0 0)
    (mark doneLabel) failByte finish (Framed.emit _) hrest
  obtain ⟨hfinish,hdone⟩ := ActionSliceAt.mark image code all doneLabel falseEnd finish hmark
  subst falseEnd
  have false_path (u : FragmentV1Machine.State) (hu : DataRel p image a ir u)
      (hpcu : u.machine.pc = a.imageBase+BitVec.ofNat 64 failByte) :
      ∃ v, EvaluationPost p image a ir u v ctx depth finish (.bool false) := by
    exact ⟨_,pure_action_post p candidate image h a ir u ctx depth failByte finish (.bool false)
      (FragmentV1Alloc.constant 0 0) (compactConstant 0 0) hu
      (ActionSliceAt.forget image code all _ _ _ hfalse) hpcu (R3.action_constant 0 0)
      (PureCode.constant 0 (Or.inl rfl) 0) (compactConstant_value ..)⟩
  obtain ⟨t,ht⟩ := optionalTest_correct p candidate image h a ir s ctx depth start lowerEnd failByte code all
    width sign false x lo failed (domainLo width sign < lo) hd hlower hfailed hpc hx hxl hxh (by intro _; omega)
  have hlow : (domainLo width sign < lo ∧ x < lo) ↔ x < lo := by omega
  simp only [Bool.false_eq_true,ite_false,hlow] at ht
  by_cases hl : x < lo
  · simp only [if_pos hl] at ht
    obtain ⟨v,hv⟩ := false_path t ht.2.2.2.1 ht.2.1
    have hvalue : (.bool (decide (lo ≤ x) && decide (x ≤ hi)) : Value) = .bool false := by
      simp [show ¬ lo ≤ x by omega]
    rw [hvalue]
    exact ⟨v,EvaluationPost.trans p image a ir s t v ctx depth failByte finish _ _ ht hv⟩
  · simp only [if_neg hl] at ht
    obtain ⟨u,hu⟩ := optionalTest_correct p candidate image h a ir t ctx depth lowerEnd upperEnd failByte code all
      width sign true x hi failed (hi < domainHi width sign) ht.2.2.2.1 hupper hfailed ht.2.1
      (by simpa [valueBits,Width.bits] using ht.2.2.1) hxl hxh (by intro _; omega)
    have hhigh : (hi < domainHi width sign ∧ hi < x) ↔ hi < x := by omega
    simp only [ite_true,hhigh] at hu
    by_cases hh : hi < x
    · simp only [if_pos hh] at hu
      obtain ⟨v,hv⟩ := false_path u hu.2.2.2.1 hu.2.1
      have hvalue : (.bool (decide (lo ≤ x) && decide (x ≤ hi)) : Value) = .bool false := by
        simp [show ¬ x ≤ hi by omega]
      rw [hvalue]
      exact ⟨v,EvaluationPost.trans p image a ir s t v ctx depth lowerEnd finish _ _ ht
        (EvaluationPost.trans p image a ir t u v ctx depth failByte finish _ _ hu hv)⟩
    · simp only [if_neg hh] at hu
      obtain ⟨v,hv⟩ := rangeSuccess_correct p candidate image h a ir u ctx depth upperEnd failByte finish
        code all doneLabel hu.2.2.2.1 hsuccess hdone hu.2.1
      have hvalue : (.bool (decide (lo ≤ x) && decide (x ≤ hi)) : Value) = .bool true := by
        simp [show lo ≤ x by omega,show x ≤ hi by omega]
      rw [hvalue]
      exact ⟨v,EvaluationPost.trans p image a ir s t v ctx depth lowerEnd finish _ _ ht
        (EvaluationPost.trans p image a ir t u v ctx depth upperEnd finish _ _ hu hv)⟩

#print axioms rangeBody_correct
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
