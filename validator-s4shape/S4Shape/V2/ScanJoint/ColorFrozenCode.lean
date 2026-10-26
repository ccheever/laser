import S4Shape.V2.ScanJoint.ColorCode

-- @ref LLP 0002.003#118-s4-the-route — recover the exact frozen hex decision from its existing finite preparation certificates.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanSplit.Quoted
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem frozen_prep_certificate (a : EntryInput) (m : Mem) (pos finish : Nat)
    (hn : a.n ≤ 16777214) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ out, Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep
        (Scan.sourceLengths a) (Symbolic.byteFetch "b" a.source (a.n+64) m))
      LaserFragment.fn_934.locals quoteKeep (Scan.sourceLengths a) (colorEnv pos finish) colorPrep = .ok (out,.normal) ∧
      Symbolic.read out "$shortCircuitResult278" = .ok (.bool (admit a m pos finish)) ∧
      Symbolic.read out "i@1393" = .ok (u64 pos) := by
  by_cases inside : pos < finish
  · have small : (m (a.source+BitVec.ofNat 64 pos)).toNat < 256 := BitVec.isLt _
    have ranges :
        (0 ≤ (m (a.source+BitVec.ofNat 64 pos)).toNat ∧ (m (a.source+BitVec.ofNat 64 pos)).toNat ≤ 47) ∨
        (48 ≤ (m (a.source+BitVec.ofNat 64 pos)).toNat ∧ (m (a.source+BitVec.ofNat 64 pos)).toNat ≤ 57) ∨
        (58 ≤ (m (a.source+BitVec.ofNat 64 pos)).toNat ∧ (m (a.source+BitVec.ofNat 64 pos)).toNat ≤ 64) ∨
        (65 ≤ (m (a.source+BitVec.ofNat 64 pos)).toNat ∧ (m (a.source+BitVec.ofNat 64 pos)).toNat ≤ 70) ∨
        (71 ≤ (m (a.source+BitVec.ofNat 64 pos)).toNat ∧ (m (a.source+BitVec.ofNat 64 pos)).toNat ≤ 96) ∨
        (97 ≤ (m (a.source+BitVec.ofNat 64 pos)).toNat ∧ (m (a.source+BitVec.ofNat 64 pos)).toNat ≤ 102) ∨
        (103 ≤ (m (a.source+BitVec.ofNat 64 pos)).toNat ∧ (m (a.source+BitVec.ofNat 64 pos)).toNat ≤ 255) := by omega
    rcases ranges with range | range | range | range | range | range | range
    · refine ⟨_,color_prep_Range0 a m pos finish ordered bound hn inside range,?_,(color_prep_Range0_reads a m pos finish).1⟩
      have flag : admit a m pos finish = false := by
        simp (disch := omega) [admit,hexByte,digitByte,byteAt,inside] <;> omega
      rw [flag]
      exact (color_prep_Range0_reads a m pos finish).2
    · refine ⟨_,color_prep_Range1 a m pos finish ordered bound hn inside range,?_,(color_prep_Range1_reads a m pos finish).1⟩
      have flag : admit a m pos finish = true := by
        simp (disch := omega) [admit,hexByte,digitByte,byteAt,inside] <;> omega
      rw [flag]
      exact (color_prep_Range1_reads a m pos finish).2
    · refine ⟨_,color_prep_Range2 a m pos finish ordered bound hn inside range,?_,(color_prep_Range2_reads a m pos finish).1⟩
      have flag : admit a m pos finish = false := by
        simp (disch := omega) [admit,hexByte,digitByte,byteAt,inside] <;> omega
      rw [flag]
      exact (color_prep_Range2_reads a m pos finish).2
    · refine ⟨_,color_prep_Range3 a m pos finish ordered bound hn inside range,?_,(color_prep_Range3_reads a m pos finish).1⟩
      have flag : admit a m pos finish = true := by
        simp (disch := omega) [admit,hexByte,digitByte,byteAt,inside] <;> omega
      rw [flag]
      exact (color_prep_Range3_reads a m pos finish).2
    · refine ⟨_,color_prep_Range4 a m pos finish ordered bound hn inside range,?_,(color_prep_Range4_reads a m pos finish).1⟩
      have flag : admit a m pos finish = false := by
        simp (disch := omega) [admit,hexByte,digitByte,byteAt,inside] <;> omega
      rw [flag]
      exact (color_prep_Range4_reads a m pos finish).2
    · refine ⟨_,color_prep_Range5 a m pos finish ordered bound hn inside range,?_,(color_prep_Range5_reads a m pos finish).1⟩
      have flag : admit a m pos finish = true := by
        simp (disch := omega) [admit,hexByte,digitByte,byteAt,inside] <;> omega
      rw [flag]
      exact (color_prep_Range5_reads a m pos finish).2
    · refine ⟨_,color_prep_Range6 a m pos finish ordered bound hn inside range,?_,(color_prep_Range6_reads a m pos finish).1⟩
      have flag : admit a m pos finish = false := by
        simp (disch := omega) [admit,hexByte,digitByte,byteAt,inside] <;> omega
      rw [flag]
      exact (color_prep_Range6_reads a m pos finish).2
  · refine ⟨_,color_prep_Stop a m pos finish ordered bound hn inside,?_,(color_prep_Stop_reads a m pos finish).1⟩
    simpa only [admit,inside,decide_false,Bool.false_and] using (color_prep_Stop_reads a m pos finish).2

#print axioms frozen_prep_certificate
end S4Shape.V2.ScanJoint.Quoted.Color
