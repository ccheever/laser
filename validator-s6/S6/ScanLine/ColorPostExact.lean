import S6.ScanLine.ColorSource
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostTotal

/-!
[observed] The frozen S3 color post certificates cover four accepted counts and
an exhaustive following-byte partition. This adapter identifies their source
selector, reusing those certificates without defining a branch history.
-- @ref LLP 0002.003.001#8-the-s6-pilot — exact color acceptance discriminator.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open Hoare.CoreRules Scan ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def colorAccepted (count byte : Nat) : Bool :=
  ((count == 3 || count == 4) || count == 6 || count == 8) && !wordByte byte && byte != 45

def colorFlowFlag : CoreRules.Symbolic.Flow → Bool
  | .normal => true | _ => false

theorem color_post_exact (a : EntryInput) (snapshot : Mem) (begin next finish count : Nat)
    (relation : next = begin+count+1) (bound : next ≤ finish) (limit : finish ≤ a.n)
    (maxInput : a.n ≤ 16777214) :
    ∃ env flow, CoreRules.Symbolic.execControl (colorAtAtom a snapshot) LaserFragment.fn_934.locals routeKeep CoreRules.Symbolic.noLengths
      (colorPostInput begin next finish) colorPost = .ok (env,flow) ∧
      ((flow = .normal ∧ CoreRules.Symbolic.read env "kind@1773" = .ok (u32 5)) ∨ flow = .returned [u32 7]) ∧
      colorFlowFlag flow = colorAccepted count (byteAt a snapshot next) := by
  have byteBound : byteAt a snapshot next < 256 := (snapshot _).isLt
  by_cases c0 : count = 3
  ·
    by_cases r0 : byteAt a snapshot next ≤ 44
    ·
      refine ⟨_,_,color_post_C0R0 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r1 : byteAt a snapshot next ≤ 45
    ·
      refine ⟨_,_,color_post_C0R1 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r2 : byteAt a snapshot next ≤ 47
    ·
      refine ⟨_,_,color_post_C0R2 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r3 : byteAt a snapshot next ≤ 57
    ·
      refine ⟨_,_,color_post_C0R3 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r4 : byteAt a snapshot next ≤ 64
    ·
      refine ⟨_,_,color_post_C0R4 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r5 : byteAt a snapshot next ≤ 90
    ·
      refine ⟨_,_,color_post_C0R5 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r6 : byteAt a snapshot next ≤ 94
    ·
      refine ⟨_,_,color_post_C0R6 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r7 : byteAt a snapshot next ≤ 95
    ·
      refine ⟨_,_,color_post_C0R7 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r8 : byteAt a snapshot next ≤ 96
    ·
      refine ⟨_,_,color_post_C0R8 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r9 : byteAt a snapshot next ≤ 122
    ·
      refine ⟨_,_,color_post_C0R9 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    refine ⟨_,_,color_post_C0R10 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
    refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
    apply Bool.eq_iff_iff.mpr
    simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
    omega
  by_cases c1 : count = 4
  ·
    by_cases r0 : byteAt a snapshot next ≤ 44
    ·
      refine ⟨_,_,color_post_C1R0 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r1 : byteAt a snapshot next ≤ 45
    ·
      refine ⟨_,_,color_post_C1R1 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r2 : byteAt a snapshot next ≤ 47
    ·
      refine ⟨_,_,color_post_C1R2 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r3 : byteAt a snapshot next ≤ 57
    ·
      refine ⟨_,_,color_post_C1R3 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r4 : byteAt a snapshot next ≤ 64
    ·
      refine ⟨_,_,color_post_C1R4 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r5 : byteAt a snapshot next ≤ 90
    ·
      refine ⟨_,_,color_post_C1R5 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r6 : byteAt a snapshot next ≤ 94
    ·
      refine ⟨_,_,color_post_C1R6 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r7 : byteAt a snapshot next ≤ 95
    ·
      refine ⟨_,_,color_post_C1R7 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r8 : byteAt a snapshot next ≤ 96
    ·
      refine ⟨_,_,color_post_C1R8 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r9 : byteAt a snapshot next ≤ 122
    ·
      refine ⟨_,_,color_post_C1R9 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    refine ⟨_,_,color_post_C1R10 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
    refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
    apply Bool.eq_iff_iff.mpr
    simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
    omega
  by_cases c2 : count = 6
  ·
    by_cases r0 : byteAt a snapshot next ≤ 44
    ·
      refine ⟨_,_,color_post_C2R0 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r1 : byteAt a snapshot next ≤ 45
    ·
      refine ⟨_,_,color_post_C2R1 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r2 : byteAt a snapshot next ≤ 47
    ·
      refine ⟨_,_,color_post_C2R2 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r3 : byteAt a snapshot next ≤ 57
    ·
      refine ⟨_,_,color_post_C2R3 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r4 : byteAt a snapshot next ≤ 64
    ·
      refine ⟨_,_,color_post_C2R4 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r5 : byteAt a snapshot next ≤ 90
    ·
      refine ⟨_,_,color_post_C2R5 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r6 : byteAt a snapshot next ≤ 94
    ·
      refine ⟨_,_,color_post_C2R6 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r7 : byteAt a snapshot next ≤ 95
    ·
      refine ⟨_,_,color_post_C2R7 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r8 : byteAt a snapshot next ≤ 96
    ·
      refine ⟨_,_,color_post_C2R8 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r9 : byteAt a snapshot next ≤ 122
    ·
      refine ⟨_,_,color_post_C2R9 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    refine ⟨_,_,color_post_C2R10 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
    refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
    apply Bool.eq_iff_iff.mpr
    simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
    omega
  by_cases c3 : count = 8
  ·
    by_cases r0 : byteAt a snapshot next ≤ 44
    ·
      refine ⟨_,_,color_post_C3R0 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r1 : byteAt a snapshot next ≤ 45
    ·
      refine ⟨_,_,color_post_C3R1 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r2 : byteAt a snapshot next ≤ 47
    ·
      refine ⟨_,_,color_post_C3R2 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r3 : byteAt a snapshot next ≤ 57
    ·
      refine ⟨_,_,color_post_C3R3 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r4 : byteAt a snapshot next ≤ 64
    ·
      refine ⟨_,_,color_post_C3R4 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r5 : byteAt a snapshot next ≤ 90
    ·
      refine ⟨_,_,color_post_C3R5 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r6 : byteAt a snapshot next ≤ 94
    ·
      refine ⟨_,_,color_post_C3R6 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r7 : byteAt a snapshot next ≤ 95
    ·
      refine ⟨_,_,color_post_C3R7 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r8 : byteAt a snapshot next ≤ 96
    ·
      refine ⟨_,_,color_post_C3R8 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    by_cases r9 : byteAt a snapshot next ≤ 122
    ·
      refine ⟨_,_,color_post_C3R9 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      refine ⟨Or.inr rfl,?_⟩
      apply Bool.eq_iff_iff.mpr
      simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
      omega
    refine ⟨_,_,color_post_C3R10 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
    refine ⟨Or.inl ⟨rfl,rfl⟩,?_⟩
    apply Bool.eq_iff_iff.mpr
    simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
    omega
  refine ⟨_,_,color_post_C4R0 a snapshot begin next finish count relation bound limit maxInput byteBound ⟨c0,c1,c2,c3⟩,Or.inr rfl,?_⟩
  apply Bool.eq_iff_iff.mpr
  simp [colorFlowFlag,colorAccepted,wordByte,letterByte,digitByte]
  omega

#print axioms color_post_exact
end S6.ScanLine
