/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprRangeTest.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprControlPost
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.ControlPost

/-!
[inferred] Strengthen the existing expression proof with public scope,
retaining its source values and complete home relation.
[inferred] A range comparison follows its resolved failure edge exactly when
its mathematical integer predicate fails.
-- @ref LLP 0002.003#34-producers — check each emitted range branch against its own labels.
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

def rangeTest (sign : Signedness) (upper : Bool) (bound : Int) (failed : Label) : Build Unit := do
  FragmentV1Alloc.constant 1 (BitVec.ofInt 64 bound)
  FragmentV1Alloc.compare 0 1
  emit (.branchCond (rangeCondition sign upper) failed)

theorem rangeTest_framed (sign : Signedness) (upper : Bool) (bound : Int) (failed : Label) :
    S4Homes.R3.ExpressionProof.Framed (rangeTest sign upper bound failed) :=
  (S4Homes.R3.ExpressionProof.Framed.constant 1 _).bind (fun _ => (S4Homes.R3.ExpressionProof.Framed.emit _).bind (fun _ => S4Homes.R3.ExpressionProof.Framed.emit _))

theorem rangeTest_correct (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : S4Homes.Recipe.ExpressionProof.Context) (depth start finish failByte : Nat) (code all : Labels)
    (width : Width) (sign : Signedness) (upper : Bool) (x bound : Int) (failed : Label)
    (hd : DataRel p image a ir s)
    (hs : ActionSliceAt image code all (rangeTest sign upper bound failed) start finish)
    (hf : code[failed]? = some failByte)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) (hx : s.machine.x 0 = BitVec.ofInt 64 x)
    (hxl : domainLo width sign ≤ x) (hxh : x ≤ domainHi width sign)
    (hbl : domainLo width sign ≤ bound) (hbh : bound ≤ domainHi width sign) :
    ∃ t, EvaluationPost scopeFrame codeBase p image a ir s t ctx depth
      (if decide (if upper then bound < x else x < bound) then failByte else finish)
      (.bits .w64 (BitVec.ofInt 64 x)) := by
  let prefix_ : Build Unit := do FragmentV1Alloc.constant 1 (BitVec.ofInt 64 bound); FragmentV1Alloc.compare 0 1
  let prefixCode := compactConstant 1 (BitVec.ofInt 64 bound) ++ [comparison 0 1]
  obtain ⟨middle,hprefix,hbranch⟩ := ActionSliceAt.sequence image code all prefix_
    (emit (.branchCond (rangeCondition sign upper) failed)) start finish (S4Homes.R3.ExpressionProof.Framed.emit _) (by simpa only [rangeTest,prefix_,bind_assoc] using hs)
  have ha : R3.ActionCode prefix_ prefixCode := R3.action_sequence _ _ _ _ (R3.action_constant 1 _) (R3.action_instruction _)
  have hp : PureCode prefixCode := (PureCode.constant 1 (Or.inr rfl) _).append PureCode.compare
  let t := Word.execute prefixCode s
  have hxt : t.machine.x 0 = BitVec.ofInt 64 x := by
    rw [Word.execute_machine]
    simp only [prefixCode,Lower.execList_append,Lower.execList_cons,Lower.execList_nil,comparison_correct,
      compactConstant_other _ 1 0 _ (by decide),hx]
  have ht := pure_action_post scopeFrame codeBase p candidate image h a ir s ctx depth start middle
    (.bits .w64 (BitVec.ofInt 64 x)) prefix_ prefixCode hd
    (ActionSliceAt.forget image code all _ _ _ hprefix) hpc ha hp (by simpa [valueBits,Width.bits,t,Word.execute_machine] using hxt)
  let off := BitVec.ofInt 64 (Int.ofNat failByte-Int.ofNat middle)
  have hresolve : resolveItem code all middle (.branchCond (rangeCondition sign upper) failed) =
      .ok (some (jump (some (rangeCondition sign upper)) off)) := by
    simp [resolveItem,relativeLabel,labelOffset,requireSome,hf,jump,off,bind,Except.bind,pure,Except.pure]
  obtain ⟨hfinish,halign,_,hcode⟩ := ActionSliceAt.emit_instruction image code all _ _ middle finish hresolve hbranch
  have hflags : Arm64.condition t.machine.flags (rangeCondition sign upper) =
      decide (if upper then bound < x else x < bound) := by
    rw [Word.execute_machine]
    exact range_flags sign upper width x bound s.machine hx hxl hxh hbl hbh
  have hpcu : (Arm64.exec (jump (some (rangeCondition sign upper)) off) t.machine).pc =
      a.imageBase+BitVec.ofNat 64
        (if decide (if upper then bound < x else x < bound) then failByte else finish) := by
    change (if Arm64.condition t.machine.flags (rangeCondition sign upper)
      then t.machine.pc+off else t.machine.pc+4) = _
    rw [hflags]
    by_cases hb : decide (if upper then bound < x else x < bound) = true
    · simp only [hb,ite_true]
      rw [ht.2.1]; exact jump_address a.imageBase middle failByte
    · simp only [hb,Bool.false_eq_true,ite_false]
      rw [ht.2.1,hfinish,BitVec.ofNat_add,BitVec.add_assoc]; rfl
  have hu := jump_post scopeFrame codeBase p candidate image h a ir t ctx depth middle _
    (.bits .w64 (BitVec.ofInt 64 x)) (some (rangeCondition sign upper)) off ht.2.2.2.1 hcode halign ht.2.1 (by simpa [valueBits,Width.bits] using hxt) hpcu
  exact ⟨_,EvaluationPost.trans scopeFrame codeBase p image a ir s t _ ctx depth middle _ _ _ ht hu⟩

#print axioms rangeTest_correct
end SClean.Split.Values.Source.ScopedExpr
