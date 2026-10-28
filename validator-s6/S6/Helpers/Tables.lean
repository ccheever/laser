import S6.Joint
import Validator.Showcase.LexerLeaf.Simple.ThresholdDigit

-- @ref LLP 0002.003.001#8-the-s6-pilot — evaluate complete source match tables with one generic lookup proof.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Surface
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option cbv.maxSteps 2000000
set_option linter.unusedSimpArgs false

theorem match_nat_path (value : ExprPath ls p expr scope v scope) (nat : v.asNat = .ok index)
    (lookup : arms.find? (fun arm => arm.1.isNone || arm.1 == some index) = some (tag,rhs))
    (body : ExprPath ls p rhs scope result scope) :
    ExprPath ls p (.matchNat expr arms) scope result scope := by
  intro stack
  exact .next rfl (path_trans (value (.matchNat arms :: stack))
    (.next (by simp [machineStep,Scope.machine,Machine.next,nat,lookup]) (body stack)))

def numberedArms (kind : IntTy) (fallback offset : Nat) : List Nat → List (Option Nat × Surface.Expr)
  | [] => [(none,.num kind fallback)]
  | n :: ns => (some offset,.num kind n) :: numberedArms kind fallback (offset+1) ns

theorem numbered_lookup (values : List Nat) (h : offset ≤ index) :
    (numberedArms kind fallback offset values).find?
      (fun arm => arm.1.isNone || arm.1 == some index) =
      some (if index-offset < values.length then some index else none,
        .num kind ((values[index-offset]?).getD fallback)) := by
  induction values generalizing index offset with
  | nil => simp [numberedArms]
  | cons value values ih =>
    by_cases equal : index = offset
    · subst index
      simp [numberedArms]
    · have off : offset ≠ index := Ne.symm equal
      have succ : offset+1 ≤ index := by omega
      have difference : index-offset = (index-(offset+1))+1 := by omega
      simp only [numberedArms,List.find?,Option.isNone_some,Bool.false_or,
        show ((some offset : Option Nat) == some index) = false by simp [off],↓reduceIte]
      simpa only [difference,List.length_cons,Nat.add_lt_add_iff_right,List.getElem?_cons_succ] using ih succ

/-- One kernel reduction checks the complete 309-row transcription. -/
theorem threshold_table : thresholdDigit.body = [.result (.matchNat (.var "i")
    (numberedArms .u8 48 0 (Simple.thresholdPool.bytes.map (fun b => 48+b.toNat))))] := by cbv

theorem threshold_table_value (index : Nat) :
    ((Simple.thresholdPool.bytes.map (fun b => 48+b.toNat))[index]?).getD 48 = thresholdValue index := by
  simp only [List.getElem?_map,Simple.thresholdValue_digit,Simple.poolDigit]
  cases Simple.thresholdPool.bytes[index]? <;> rfl

theorem threshold_source_path (scope : Scope) (i : BitVec 64)
    (read : machineRead scope.context scope.loans "i" = .ok (Val.nat .size i.toNat)) :
    BodyPath fullLayouts fullProgram thresholdDigit.body scope
      (.returned (Val.nat .u8 (thresholdValue i.toNat))) scope := by
  rw [threshold_table]
  apply BodyPath.result
  apply match_nat_path (ExprPath.var read) (nat_value .size i.toNat i.isLt)
    (numbered_lookup _ (Nat.zero_le _))
  simp only [Nat.sub_zero,threshold_table_value]
  apply ExprPath.num
  rw [Simple.thresholdValue_digit]
  have bound := Simple.poolDigit_bound i.toNat
  change 48+(Simple.poolDigit i.toNat).toNat ≤ 255
  omega

theorem threshold_digit_normal : Joint.Normal LaserFragment.fn_937 thresholdDigit Joint.Entry.threshold_digit := by
  intro a c entry ready contract
  obtain ⟨i,pool,inputs,read,mem,initialized⟩ := contract
  obtain ⟨exit_,values,t,count,segment,post,safe,immutable⟩ :=
    Simple.threshold_digit a c i LaserFragment.fn_937 rfl c ⟨ready.1,⟨rfl,ready⟩,pool,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  obtain ⟨rfl,_,_,effect⟩ := post
  refine ⟨[u8 (thresholdValue i.toNat)],t,Val.nat .u8 (thresholdValue i.toNat),entry,
    ⟨count,segment,safe,immutable⟩,effect.1,effect.2.1,threshold_source_path entry i read,?_,rfl,?_,?_,?_⟩
  · simp [thresholdDigit]
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1).trans mem
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2).trans initialized
  · simp [InoutsAgree,LaserFragment.fn_937]

#print axioms match_nat_path
#print axioms numbered_lookup
#print axioms threshold_table
#print axioms threshold_table_value
#print axioms threshold_source_path
#print axioms threshold_digit_normal
end S6.Pilot
