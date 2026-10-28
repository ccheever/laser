import S6.ScanLine.CursorLoop
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPrep

/-!
[observed] S3's seven loaded-byte certificates already execute this preparation.
[inferred] Their boolean result equals the source predicate; this adapter adds
no history and does not prove a helper joint.
-- @ref LLP 0002.003.001#8-the-s6-pilot — identify the hex loop's exact guard.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open Hoare.CoreRules Scan ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem color_prep_exact (a : EntryInput) (snapshot : Mem) (pos finish : Nat)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) (maxInput : a.n ≤ 16777214) :
    ∃ env flag,
      CoreRules.Symbolic.execControl (CoreRules.Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a)
        (CoreRules.Symbolic.byteFetch "b" a.source (a.n+64) snapshot)) LaserFragment.fn_934.locals quoteKeep
          (sourceLengths a) (colorEnv pos finish) colorPrep = .ok (env,.normal) ∧
      CoreRules.Symbolic.read env "i@1393" = .ok (u64 pos) ∧
      CoreRules.Symbolic.read env "$shortCircuitResult278" = .ok (.bool flag) ∧ flag = (decide (pos < finish) && hexByte (byteAt a snapshot pos)) := by
  by_cases inside : pos < finish
  · have small : (snapshot (a.source+BitVec.ofNat 64 pos)).toNat < 256 := BitVec.isLt _
    have ranges :
        (0 ≤ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ∧ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ≤ 47) ∨
        (48 ≤ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ∧ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ≤ 57) ∨
        (58 ≤ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ∧ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ≤ 64) ∨
        (65 ≤ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ∧ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ≤ 70) ∨
        (71 ≤ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ∧ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ≤ 96) ∨
        (97 ≤ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ∧ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ≤ 102) ∨
        (103 ≤ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ∧ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ≤ 255) := by omega
    rcases ranges with range | range | range | range | range | range | range
    · exact ⟨_,false,color_prep_Range0 a snapshot pos finish ordered bound maxInput inside range,
      (color_prep_Range0_reads a snapshot pos finish).1,(color_prep_Range0_reads a snapshot pos finish).2,by
        simp only [inside,decide_true,Bool.true_and]
        apply Bool.eq_iff_iff.mpr
        simp [hexByte,digitByte,byteAt]
        omega⟩
    · exact ⟨_,true,color_prep_Range1 a snapshot pos finish ordered bound maxInput inside range,
      (color_prep_Range1_reads a snapshot pos finish).1,(color_prep_Range1_reads a snapshot pos finish).2,by
        simp only [inside,decide_true,Bool.true_and]
        apply Bool.eq_iff_iff.mpr
        simp [hexByte,digitByte,byteAt]
        omega⟩
    · exact ⟨_,false,color_prep_Range2 a snapshot pos finish ordered bound maxInput inside range,
      (color_prep_Range2_reads a snapshot pos finish).1,(color_prep_Range2_reads a snapshot pos finish).2,by
        simp only [inside,decide_true,Bool.true_and]
        apply Bool.eq_iff_iff.mpr
        simp [hexByte,digitByte,byteAt]
        omega⟩
    · exact ⟨_,true,color_prep_Range3 a snapshot pos finish ordered bound maxInput inside range,
      (color_prep_Range3_reads a snapshot pos finish).1,(color_prep_Range3_reads a snapshot pos finish).2,by
        simp only [inside,decide_true,Bool.true_and]
        apply Bool.eq_iff_iff.mpr
        simp [hexByte,digitByte,byteAt]
        omega⟩
    · exact ⟨_,false,color_prep_Range4 a snapshot pos finish ordered bound maxInput inside range,
      (color_prep_Range4_reads a snapshot pos finish).1,(color_prep_Range4_reads a snapshot pos finish).2,by
        simp only [inside,decide_true,Bool.true_and]
        apply Bool.eq_iff_iff.mpr
        simp [hexByte,digitByte,byteAt]
        omega⟩
    · exact ⟨_,true,color_prep_Range5 a snapshot pos finish ordered bound maxInput inside range,
      (color_prep_Range5_reads a snapshot pos finish).1,(color_prep_Range5_reads a snapshot pos finish).2,by
        simp only [inside,decide_true,Bool.true_and]
        apply Bool.eq_iff_iff.mpr
        simp [hexByte,digitByte,byteAt]
        omega⟩
    · exact ⟨_,false,color_prep_Range6 a snapshot pos finish ordered bound maxInput inside range,
      (color_prep_Range6_reads a snapshot pos finish).1,(color_prep_Range6_reads a snapshot pos finish).2,by
        simp only [inside,decide_true,Bool.true_and]
        apply Bool.eq_iff_iff.mpr
        simp [hexByte,digitByte,byteAt]
        omega⟩
  · exact ⟨_,false,color_prep_Stop a snapshot pos finish ordered bound maxInput inside,
      (color_prep_Stop_reads a snapshot pos finish).1,(color_prep_Stop_reads a snapshot pos finish).2,by simp only [inside,decide_false,Bool.false_and]⟩

#print axioms color_prep_exact
end S6.ScanLine
