import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPathRange0
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPathRange1
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPathRange2
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPathRange3
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPathRange4
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPathRange5
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPathRange6
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPathStop

/-!
[inferred] The finite byte partition proves total preparation of the frozen hex loop.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — actual loaded bytes and short-circuit tests.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

theorem color_prep_total (a : EntryInput) (snapshot : Mem) (pos finish : Nat)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) (maxInput : a.n ≤ 16777214) :
    ∃ env flag,
      Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a)
        (Symbolic.byteFetch "b" a.source (a.n+64) snapshot)) LaserFragment.fn_934.locals quoteKeep
          (sourceLengths a) (colorEnv pos finish) colorPrep = .ok (env,.normal) ∧
      Symbolic.read env "i@1393" = .ok (u64 pos) ∧
      Symbolic.read env "$shortCircuitResult278" = .ok (.bool flag) ∧ (flag = true → pos < finish) := by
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
      (color_prep_Range0_reads a snapshot pos finish).1,(color_prep_Range0_reads a snapshot pos finish).2,fun _ => inside⟩
    · exact ⟨_,true,color_prep_Range1 a snapshot pos finish ordered bound maxInput inside range,
      (color_prep_Range1_reads a snapshot pos finish).1,(color_prep_Range1_reads a snapshot pos finish).2,fun _ => inside⟩
    · exact ⟨_,false,color_prep_Range2 a snapshot pos finish ordered bound maxInput inside range,
      (color_prep_Range2_reads a snapshot pos finish).1,(color_prep_Range2_reads a snapshot pos finish).2,fun _ => inside⟩
    · exact ⟨_,true,color_prep_Range3 a snapshot pos finish ordered bound maxInput inside range,
      (color_prep_Range3_reads a snapshot pos finish).1,(color_prep_Range3_reads a snapshot pos finish).2,fun _ => inside⟩
    · exact ⟨_,false,color_prep_Range4 a snapshot pos finish ordered bound maxInput inside range,
      (color_prep_Range4_reads a snapshot pos finish).1,(color_prep_Range4_reads a snapshot pos finish).2,fun _ => inside⟩
    · exact ⟨_,true,color_prep_Range5 a snapshot pos finish ordered bound maxInput inside range,
      (color_prep_Range5_reads a snapshot pos finish).1,(color_prep_Range5_reads a snapshot pos finish).2,fun _ => inside⟩
    · exact ⟨_,false,color_prep_Range6 a snapshot pos finish ordered bound maxInput inside range,
      (color_prep_Range6_reads a snapshot pos finish).1,(color_prep_Range6_reads a snapshot pos finish).2,fun _ => inside⟩
  · exact ⟨_,false,color_prep_Stop a snapshot pos finish ordered bound maxInput inside,
      (color_prep_Stop_reads a snapshot pos finish).1,(color_prep_Stop_reads a snapshot pos finish).2,by intro h; cases h⟩

def colorBodyEnv (pos finish : Nat) : Symbolic.Env :=
  [("i@1393",u64 (pos+1)),("$assignmentRhs306",u64 1),("$compoundPlace305",u64 pos)] ++ colorEnv pos finish

theorem color_body_run (bound : pos+1 ≤ 9007199254740991) :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a) fetch)
      LaserFragment.fn_934.locals quoteKeep (sourceLengths a) (colorEnv pos finish) colorBody =
        .ok (colorBodyEnv pos finish,.normal) := by
  rw [color_body_code]
  apply Symbolic.cert_seq
  · apply Symbolic.cert_seq
    · exact Symbolic.cert_assign rfl rfl (by decide) rfl
    · exact Symbolic.cert_assign rfl rfl (by decide) rfl
  · apply Symbolic.cert_seq
    · apply Symbolic.cert_guard
      exact safe_expr (by rfl) (by rfl) (safe_size_add pos 1 bound)
    · apply Symbolic.cert_assign (value := u64 (pos+1))
      · exact binary_expr (by rfl) (by rfl) (add_eval pos 1)
      · rfl
      · decide
      · rfl

#print axioms color_prep_total
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
