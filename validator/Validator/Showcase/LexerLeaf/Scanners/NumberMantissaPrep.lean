import Validator.Showcase.LexerLeaf.Scanners.NumberModel

/-!
[inferred] The mantissa header follows both short-circuit marker checks.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — numeric source reads and first-loop checks.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def NumberKnown (env known : Env) : Prop := ∀ pair ∈ known, Symbolic.read env pair.1 = .ok pair.2

theorem number_known_inputs (agree : Agrees c.frame c.state env) (h : NumberKnown env known) : Inputs c known :=
  fun pair hp => agree _ _ (h pair hp)

def mantissaAdmit (a : EntryInput) (m : Mem) (finish pos : Nat) : Bool :=
  decide (pos < finish ∧ byteAt a m pos ≠ 101 ∧ byteAt a m pos ≠ 69)

macro "number_mantissa_prep_finish" : tactic => `(tactic| (
  try simp only [byteAt] at *
  refine ⟨_,(by
    change execControl _ _ _ _ _ numberMantissaPrep = _
    repeat' first
    | control_step
    | solve | simp (disch := omega) [*,mantissaEnv,numberProtected,numberMantissaProtected,numberExec,
        thresholdReadAtom,controlReadAtom,Symbolic.eval,Symbolic.read,List.find?,sourceLengths,
        Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,
        Width.bits,u64,u8,byteFetch,byteAt,bits_beq,unsigned_eq,unsigned_lt,Nat.mod_eq_of_lt,
        BitVec.ofNat_toNat,BitVec.setWidth_eq] <;> (first | rfl | omega | constructor <;> rfl)),?_,?_⟩
  · simp [*,mantissaAdmit,mantissaEnv,Symbolic.read,List.find?,Option.toExcept,u64,u8,byteAt]
  · intro pair hp
    simp only [mantissaEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
    rcases hp with hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;> rfl))

 theorem number_mantissa_prep (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa)
    (hn : a.n ≤ 16777214) (hp : s.pos ≤ finish) (hf : finish ≤ a.n) :
    ∃ env, numberExec numberMantissaProtected a m (mantissaEnv begin finish s) numberMantissaPrep = .ok (env,.normal) ∧
      Symbolic.read env "$shortCircuitResult15" = .ok (.bool (mantissaAdmit a m finish s.pos)) ∧
      NumberKnown env (mantissaEnv begin finish s) := by
  classical
  have hindex : s.pos < a.n+64 := by omega
  by_cases hgap : s.pos < finish
  · by_cases he : byteAt a m s.pos = 101
    · number_mantissa_prep_finish
    · by_cases hE : byteAt a m s.pos = 69
      · number_mantissa_prep_finish
      · number_mantissa_prep_finish
  · number_mantissa_prep_finish

#print axioms number_mantissa_prep
end Validator.Showcase.FragmentV1.Lexer.Scanners
