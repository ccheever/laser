import Validator.Showcase.LexerLeaf.Scanners.NumberOrderCertificates

/-!
[inferred] The padding admission and final Boolean return preserve every numeric counter.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — final numeric branch and return certificates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

macro "number_final_known" : tactic => `(tactic| (
  intro pair hp
  simp only [finalNumberEnv,mantissaEnv,List.cons_append,List.nil_append,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with hp|hp|hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;>
    simp [*,finalNumberEnv,mantissaEnv,Symbolic.read,List.find?,Option.toExcept,u64,i64]))

 theorem number_padding_admit_exec (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) (exponent order : Int) (significant : Nat)
    (bound : significant ≤ 16777214) (cmpLo : -1 ≤ s.comparison) (cmpHi : s.comparison ≤ 1) :
    ∃ env, numberExec numberProtected a m (finalNumberEnv begin finish s exponent order significant) numberPaddingPhasePrep =
      .ok (env,.normal) ∧ NumberKnown env (finalNumberEnv begin finish s exponent order significant) ∧
      Symbolic.eval env (sourceLengths a) numberPaddingPhaseCond = .ok (.bool (decide (s.comparison = 0 ∧ significant < 309))) := by
  classical
  have cmpCases : s.comparison = -1 ∨ s.comparison = 0 ∨ s.comparison = 1 := by omega
  rcases cmpCases with cmpValue|cmpValue|cmpValue
  all_goals by_cases more : significant < 309
  all_goals
    refine ⟨_,(by number_phase_cert numberPaddingPhasePrep),?_,?_⟩
    · number_final_known
    · simp [*,numberPaddingPhaseCond,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,Pure.pure,Except.pure]

 def numberReturnEnv (begin finish : Nat) (s : Mantissa) (exponent order : Int) (significant : Nat) : Env :=
   ("$lhs116",i64 s.comparison)::finalNumberEnv begin finish s exponent order significant

 theorem number_phase11_exec (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) (exponent order : Int) (significant : Nat) :
    numberExec numberProtected a m (finalNumberEnv begin finish s exponent order significant) numberPhase11 =
      .ok (numberReturnEnv begin finish s exponent order significant,.normal) := rfl

 theorem number_phase12_exec (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) (exponent order : Int) (significant : Nat)
    (cmpLo : -1 ≤ s.comparison) (cmpHi : s.comparison ≤ 1) :
    ∃ env, numberExec numberProtected a m (numberReturnEnv begin finish s exponent order significant) numberPhase12 =
      .ok (env,.returned [.bool (decide (s.comparison ≥ 0))]) ∧ NumberKnown env (finalNumberEnv begin finish s exponent order significant) := by
  classical
  have greater := number_signed_ge s.comparison 0 (by constructor <;> omega) (by constructor <;> decide)
  change evalBinary .ge .signed (.bits .w64 (BitVec.ofInt 64 s.comparison)) (.bits .w64 (BitVec.ofNat 64 0)) =
    .ok (.bool (decide (s.comparison ≥ 0))) at greater
  refine ⟨_,(by
    change execControl _ _ _ _ _ numberPhase12 = _
    repeat' first
    | number_control_step
    | solve | simp [*,numberReturnEnv,finalNumberEnv,mantissaEnv,numberProtected,Symbolic.eval,Symbolic.evalList,Symbolic.read,
        List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,Width.bits,u64,i64]
        <;> (first | rfl | constructor <;> rfl)),?_⟩
  dsimp only [numberReturnEnv]
  number_final_known

#print axioms number_phase12_exec
end Validator.Showcase.FragmentV1.Lexer.Scanners
