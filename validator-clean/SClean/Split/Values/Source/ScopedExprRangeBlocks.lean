/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprRangeBlocks.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprRangeTest
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.RangeTest

/-!
[inferred] Strengthen the existing expression proof with public scope,
retaining its source values and complete home relation.
[inferred] Range block composition includes omitted tests and the success jump.
-- @ref LLP 0002.003#34-producers — preserve exact range label and fallthrough paths.
-/
namespace SClean.Split.Values.Source.ScopedExpr
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.R3.ExpressionProof
open S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Validator.Lower.FragmentV1.Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def optionalTest (enabled : Prop) [Decidable enabled] (sign : Signedness) (upper : Bool)
    (bound : Int) (failed : Label) : Build Unit :=
  if enabled then rangeTest sign upper bound failed else pure ()

theorem optionalTest_framed (enabled : Prop) [Decidable enabled] (sign : Signedness) (upper : Bool)
    (bound : Int) (failed : Label) : S4Homes.R3.ExpressionProof.Framed (optionalTest enabled sign upper bound failed) :=
  S4Homes.R3.ExpressionProof.Framed.ite enabled _ _ (rangeTest_framed sign upper bound failed) (S4Homes.R3.ExpressionProof.Framed.pure ())

theorem optionalTest_correct (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : S4Homes.Recipe.ExpressionProof.Context) (depth start finish failByte : Nat) (code all : Labels)
    (width : Width) (sign : Signedness) (upper : Bool) (x bound : Int) (failed : Label)
    (enabled : Prop) [Decidable enabled]
    (hd : DataRel p image a ir s)
    (hs : ActionSliceAt image code all (optionalTest enabled sign upper bound failed) start finish)
    (hf : code[failed]? = some failByte)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) (hx : s.machine.x 0 = BitVec.ofInt 64 x)
    (hxl : domainLo width sign ≤ x) (hxh : x ≤ domainHi width sign)
    (hb : enabled → domainLo width sign ≤ bound ∧ bound ≤ domainHi width sign) :
    ∃ t, EvaluationPost scopeFrame codeBase p image a ir s t ctx depth
      (if enabled ∧ (if upper then bound < x else x < bound) then failByte else finish)
      (.bits .w64 (BitVec.ofInt 64 x)) := by
  by_cases he : enabled
  · simp only [optionalTest,if_pos he] at hs
    have ht := rangeTest_correct scopeFrame codeBase p candidate image h a ir s ctx depth start finish failByte code all
      width sign upper x bound failed hd hs hf hpc hx hxl hxh (hb he).1 (hb he).2
    simpa only [he,true_and,decide_eq_true_eq] using ht
  · simp only [optionalTest,if_neg he] at hs
    refine ⟨Word.execute [] s,?_⟩
    simp only [he,false_and,ite_false]
    apply pure_action_post scopeFrame codeBase p candidate image h a ir s ctx depth start finish
      (.bits .w64 (BitVec.ofInt 64 x)) (pure ()) [] hd
      (ActionSliceAt.forget image code all _ _ _ hs) hpc R3.action_pure PureCode.nil
    simpa [valueBits,Width.bits] using hx

def rangeSuccess (doneLabel : Label) : Build Unit := do
  FragmentV1Alloc.constant 0 1
  emit (.branch false doneLabel)

theorem rangeSuccess_framed (doneLabel : Label) : S4Homes.R3.ExpressionProof.Framed (rangeSuccess doneLabel) :=
  (S4Homes.R3.ExpressionProof.Framed.constant 0 1).bind (fun _ => S4Homes.R3.ExpressionProof.Framed.emit _)

theorem rangeSuccess_correct (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : S4Homes.Recipe.ExpressionProof.Context) (depth start finish doneByte : Nat) (code all : Labels) (doneLabel : Label)
    (hd : DataRel p image a ir s)
    (hs : ActionSliceAt image code all (rangeSuccess doneLabel) start finish)
    (hf : code[doneLabel]? = some doneByte)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    ∃ t, EvaluationPost scopeFrame codeBase p image a ir s t ctx depth doneByte (.bool true) := by
  obtain ⟨middle,hconstant,hbranch⟩ := ActionSliceAt.sequence image code all (FragmentV1Alloc.constant 0 1)
    (emit (.branch false doneLabel)) start finish (S4Homes.R3.ExpressionProof.Framed.emit _) hs
  let prefixCode := compactConstant 0 1
  let t := Word.execute prefixCode s
  have ht := pure_action_post scopeFrame codeBase p candidate image h a ir s ctx depth start middle (.bool true)
    (FragmentV1Alloc.constant 0 1) prefixCode hd (ActionSliceAt.forget image code all _ _ _ hconstant)
    hpc (R3.action_constant 0 1) (PureCode.constant 0 (Or.inl rfl) 1) (compactConstant_value ..)
  let off := BitVec.ofInt 64 (Int.ofNat doneByte-Int.ofNat middle)
  have hresolve : resolveItem code all middle (.branch false doneLabel) = .ok (some (jump none off)) := by
    simp [resolveItem,relativeLabel,labelOffset,requireSome,hf,jump,off,bind,Except.bind,pure,Except.pure]
  obtain ⟨_,halign,_,hcode⟩ := ActionSliceAt.emit_instruction image code all _ _ middle finish hresolve hbranch
  have hpcu : (Arm64.exec (jump none off) t.machine).pc = a.imageBase+BitVec.ofNat 64 doneByte := by
    change t.machine.pc+off = _
    rw [ht.2.1]
    exact jump_address a.imageBase middle doneByte
  have hu := jump_post scopeFrame codeBase p candidate image h a ir t ctx depth middle doneByte (.bool true) none off
    ht.2.2.2.1 hcode halign ht.2.1 ht.2.2.1 hpcu
  exact ⟨_,EvaluationPost.trans scopeFrame codeBase p image a ir s t _ ctx depth middle doneByte _ _ ht hu⟩

#print axioms optionalTest_correct
#print axioms rangeSuccess_correct
end SClean.Split.Values.Source.ScopedExpr
