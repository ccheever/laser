import S4Shape.V2.ScanJoint.ColorAccept8

-- @ref LLP 0002.003#118-s4-the-route — exhaustive finite acceptance certificates agree on the shared source byte.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem accept_certificates (af av : EntryInput) (mf mv : Mem) (begin next finish count : Nat)
    (small : next < 2^64) (boundF : next < af.n+64) (boundV : next < av.n+64)
    (bytes : byteAt af mf next = byteAt av mv next) (valid : ValidCount count) :
    ∃ (selected : Bool) (outF outV : Hoare.CoreRules.Symbolic.Env),
      Hoare.CoreRules.Symbolic.execControl (ScanSplit.Quoted.colorAtAtom af mf)
        LaserFragment.fn_934.locals postKeep Hoare.CoreRules.Symbolic.noLengths
        (countOut false begin next finish count) (acceptPrep false) = .ok (outF,.normal) ∧
      Hoare.Symbolic.execControl (atAtom av mv) shapeScan.locals postKeep Hoare.Symbolic.noLengths
        (countOut true begin next finish count) (acceptPrep true) = .ok (outV,.normal) ∧
      Hoare.CoreRules.Symbolic.eval outF Hoare.CoreRules.Symbolic.noLengths (acceptCondition false) = .ok (.bool selected) ∧
      Hoare.Symbolic.eval outV Hoare.Symbolic.noLengths (acceptCondition true) = .ok (.bool selected) := by
  have byteBound : byteAt af mf next < 256 := (mf _).isLt
  rcases valid with h | h | h | h
  · subst count
    by_cases r0 : byteAt af mf next ≤ 44
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_3_0 af mf begin next finish small boundF r0
      obtain ⟨outV,runV,testV⟩ := variant_accept_3_0 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r1 : byteAt af mf next ≤ 45
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_3_1 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_3_1 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r2 : byteAt af mf next ≤ 47
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_3_2 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_3_2 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r3 : byteAt af mf next ≤ 57
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_3_3 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_3_3 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r4 : byteAt af mf next ≤ 64
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_3_4 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_3_4 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r5 : byteAt af mf next ≤ 90
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_3_5 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_3_5 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r6 : byteAt af mf next ≤ 94
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_3_6 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_3_6 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r7 : byteAt af mf next ≤ 95
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_3_7 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_3_7 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r8 : byteAt af mf next ≤ 96
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_3_8 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_3_8 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r9 : byteAt af mf next ≤ 122
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_3_9 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_3_9 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    obtain ⟨outF,runF,testF⟩ := frozen_accept_3_10 af mf begin next finish small boundF (by omega)
    obtain ⟨outV,runV,testV⟩ := variant_accept_3_10 av mv begin next finish small boundV (by rw [←bytes]; omega)
    exact ⟨false,outF,outV,runF,runV,testF,testV⟩
  · subst count
    by_cases r0 : byteAt af mf next ≤ 44
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_4_0 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_4_0 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r1 : byteAt af mf next ≤ 45
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_4_1 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_4_1 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r2 : byteAt af mf next ≤ 47
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_4_2 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_4_2 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r3 : byteAt af mf next ≤ 57
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_4_3 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_4_3 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r4 : byteAt af mf next ≤ 64
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_4_4 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_4_4 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r5 : byteAt af mf next ≤ 90
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_4_5 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_4_5 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r6 : byteAt af mf next ≤ 94
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_4_6 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_4_6 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r7 : byteAt af mf next ≤ 95
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_4_7 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_4_7 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r8 : byteAt af mf next ≤ 96
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_4_8 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_4_8 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r9 : byteAt af mf next ≤ 122
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_4_9 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_4_9 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    obtain ⟨outF,runF,testF⟩ := frozen_accept_4_10 af mf begin next finish small boundF (by omega)
    obtain ⟨outV,runV,testV⟩ := variant_accept_4_10 av mv begin next finish small boundV (by rw [←bytes]; omega)
    exact ⟨false,outF,outV,runF,runV,testF,testV⟩
  · subst count
    by_cases r0 : byteAt af mf next ≤ 44
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_6_0 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_6_0 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r1 : byteAt af mf next ≤ 45
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_6_1 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_6_1 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r2 : byteAt af mf next ≤ 47
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_6_2 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_6_2 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r3 : byteAt af mf next ≤ 57
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_6_3 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_6_3 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r4 : byteAt af mf next ≤ 64
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_6_4 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_6_4 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r5 : byteAt af mf next ≤ 90
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_6_5 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_6_5 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r6 : byteAt af mf next ≤ 94
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_6_6 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_6_6 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r7 : byteAt af mf next ≤ 95
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_6_7 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_6_7 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r8 : byteAt af mf next ≤ 96
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_6_8 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_6_8 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r9 : byteAt af mf next ≤ 122
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_6_9 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_6_9 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    obtain ⟨outF,runF,testF⟩ := frozen_accept_6_10 af mf begin next finish small boundF (by omega)
    obtain ⟨outV,runV,testV⟩ := variant_accept_6_10 av mv begin next finish small boundV (by rw [←bytes]; omega)
    exact ⟨false,outF,outV,runF,runV,testF,testV⟩
  · subst count
    by_cases r0 : byteAt af mf next ≤ 44
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_8_0 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_8_0 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r1 : byteAt af mf next ≤ 45
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_8_1 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_8_1 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r2 : byteAt af mf next ≤ 47
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_8_2 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_8_2 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r3 : byteAt af mf next ≤ 57
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_8_3 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_8_3 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r4 : byteAt af mf next ≤ 64
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_8_4 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_8_4 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r5 : byteAt af mf next ≤ 90
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_8_5 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_8_5 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r6 : byteAt af mf next ≤ 94
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_8_6 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_8_6 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r7 : byteAt af mf next ≤ 95
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_8_7 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_8_7 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    by_cases r8 : byteAt af mf next ≤ 96
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_8_8 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_8_8 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨false,outF,outV,runF,runV,testF,testV⟩
    by_cases r9 : byteAt af mf next ≤ 122
    · obtain ⟨outF,runF,testF⟩ := frozen_accept_8_9 af mf begin next finish small boundF (by omega)
      obtain ⟨outV,runV,testV⟩ := variant_accept_8_9 av mv begin next finish small boundV (by rw [←bytes]; omega)
      exact ⟨true,outF,outV,runF,runV,testF,testV⟩
    obtain ⟨outF,runF,testF⟩ := frozen_accept_8_10 af mf begin next finish small boundF (by omega)
    obtain ⟨outV,runV,testV⟩ := variant_accept_8_10 av mv begin next finish small boundV (by rw [←bytes]; omega)
    exact ⟨false,outF,outV,runF,runV,testF,testV⟩

#print axioms accept_certificates
end S4Shape.V2.ScanJoint.Quoted.Color
