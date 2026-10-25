import Validator.Showcase.LexerCore.ScanQuotedColor.ColorCode

/-!
[inferred] One bounded hex-test path over the frozen color-loop preparation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — finite source-byte partition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def envColorStop (a : EntryInput) (snapshot : Mem) (pos finish : Nat) : Symbolic.Env :=
  [("$shortCircuitResult278",.bool false),
   ("$shortCircuitLeft277",.bool false),
   ("$rhs276",u64 (finish)),
   ("$lhs275",u64 (pos)),
   ("i@1393",u64 (pos)),
   ("end@1289",u64 (finish))]

theorem color_prep_Stop (a : EntryInput) (snapshot : Mem) (pos finish : Nat)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) (maxInput : a.n ≤ 16777214)
    (notInside : ¬pos < finish) :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a)
      (Symbolic.byteFetch "b" a.source (a.n+64) snapshot)) LaserFragment.fn_934.locals quoteKeep
        (sourceLengths a) (colorEnv pos finish) colorPrep = .ok (envColorStop a snapshot pos finish,.normal) := by
  rw [color_prep_code]
  apply Symbolic.cert_seq
  ·
    apply Symbolic.cert_seq
    ·
      apply Symbolic.cert_assign (value := u64 (pos))
      ·
        rfl
      · exact color_decl_0
      · decide
      · rfl
    ·
      apply Symbolic.cert_assign (value := u64 (finish))
      ·
        rfl
      · exact color_decl_1
      · decide
      · rfl
  ·
    apply Symbolic.cert_seq
    ·
      apply Symbolic.cert_assign (value := .bool false)
      ·
        apply binary_expr (by rfl) (by rfl)
        simpa only [show ¬pos < finish from notInside,decide_false] using size_lt pos finish (by omega) (by omega)
      · exact color_decl_2
      · decide
      · rfl
    ·
      apply Symbolic.cert_seq
      ·
        apply Symbolic.cert_assign (value := .bool false)
        ·
          rfl
        · exact color_decl_3
        · decide
        · rfl
      ·
        apply control_ite (b := false)
        ·
          rfl
        ·
          rfl
        ·
          rfl

theorem color_prep_Stop_reads (a : EntryInput) (snapshot : Mem) (pos finish : Nat) :
    Symbolic.read (envColorStop a snapshot pos finish) "i@1393" = .ok (u64 pos) ∧
    Symbolic.read (envColorStop a snapshot pos finish) "$shortCircuitResult278" = .ok (.bool false) := by exact ⟨rfl,rfl⟩

#print axioms color_prep_Stop
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
