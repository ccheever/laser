import Validator.Showcase.LexerLeaf.Scanners.NumberPhases
import Validator.Showcase.LexerLeaf.Scanners.NumberExponentCertificates

/-!
[inferred] Exact initialization and early-zero certificates precede signed exponent assignment.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — numeric initialization and optional counters.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def numberInitial (begin : Nat) : Mantissa := ⟨begin,0,0,0,false,0⟩
def numberParamEnv (begin finish : Nat) : Env := [("begin@4894",u64 begin),("end@4907",u64 finish)]
def numberInitEnv0 (begin finish : Nat) : Env :=
  [("$initializer3",.bool false),("significant@5006",u64 0),("$initializer2",u64 0),("zeros@4981",u64 0),
    ("$initializer1",u64 0),("integer_digits@4947",u64 0),("$initializer0",u64 0)] ++ numberParamEnv begin finish

def numberInitEnv1 (begin finish : Nat) : Env :=
  [("$initializer5",u64 begin),("comparison@5065",u64 0),("$initializer4",u64 0),("fraction@5038",.bool false)] ++
    numberInitEnv0 begin finish

def numberInitEnv2 (begin finish : Nat) : Env := ("pos@5095",u64 begin)::numberInitEnv1 begin finish

 theorem number_phase0_exec (a : EntryInput) (m : Mem) (begin finish : Nat) :
    numberExec numberMantissaProtected a m (numberParamEnv begin finish) numberPhase0 = .ok (numberInitEnv0 begin finish,.normal) := rfl
 theorem number_phase1_exec (a : EntryInput) (m : Mem) (begin finish : Nat) :
    numberExec numberMantissaProtected a m (numberInitEnv0 begin finish) numberPhase1 = .ok (numberInitEnv1 begin finish,.normal) := rfl
 theorem number_phase2_exec (a : EntryInput) (m : Mem) (begin finish : Nat) :
    numberExec numberMantissaProtected a m (numberInitEnv1 begin finish) numberPhase2 = .ok (numberInitEnv2 begin finish,.normal) := rfl
 theorem number_initial_known (begin finish : Nat) :
    NumberKnown (numberInitEnv2 begin finish) (mantissaEnv begin finish (numberInitial begin)) := by
  intro pair hp
  simp only [mantissaEnv,numberInitial,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;> rfl

macro "number_phase_cert" code:ident : tactic => `(tactic| (
  change execControl _ _ _ _ _ $code = _
  repeat' first
  | number_control_step
  | control_call_step
  | solve | simp (disch := omega) [*,numberParamEnv,mantissaEnv,exponentEnv,finalNumberEnv,
      numberProtected,numberMantissaProtected,numberExponentProtected,numberPaddingProtected,
      thresholdReadAtom,controlReadAtom,Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,sourceLengths,
      Value.asBool,Value.asNat,Value.asInt,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
      show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,
      show (Signedness.unsigned == Signedness.signed) = false from rfl,
      Width.bits,u64,u8,i64,byteFetch,byteAt,bits_beq,unsigned_eq,unsigned_lt,unsigned_le,unsigned_gt,unsigned_add,unsigned_sub,
      eval_signed_add,eval_signed_sub,number_i64_eq,number_signed_lt,number_signed_gt,number_signed_ge,
      Nat.mod_eq_of_lt,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.ofInt_natCast,
      ← BitVec.ofNat_add,← BitVec.ofInt_add]
      <;> (first | rfl | omega | constructor <;> rfl)))

 theorem number_phase4_zero (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa)
    (zero : s.significant = 0) :
    ∃ env, numberExec numberMantissaProtected a m (mantissaEnv begin finish s) numberPhase4 =
      .ok (env,.returned [.bool false]) ∧ NumberKnown env (mantissaEnv begin finish s) := by
  classical
  refine ⟨_,(by number_phase_cert numberPhase4),?_⟩
  intro pair hp
  simp only [mantissaEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;>
    simp [*,Symbolic.read,List.find?,Option.toExcept,mantissaEnv,u64,i64]

 theorem number_phase4_nonzero (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa)
    (nonzero : s.significant ≠ 0) (bound : s.significant ≤ 16777214) :
    ∃ env, numberExec numberMantissaProtected a m (mantissaEnv begin finish s) numberPhase4 =
      .ok (env,.normal) ∧ NumberKnown env (mantissaEnv begin finish s) ∧
      Symbolic.read env "$initializer53" = .ok (u64 0) := by
  classical
  refine ⟨_,(by number_phase_cert numberPhase4),?_,?_⟩
  · intro pair hp
    simp only [mantissaEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
    rcases hp with hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;> rfl
  · rfl

 theorem number_phase5_exec (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) :
    numberExec numberProtected a m (("$initializer53",u64 0)::mantissaEnv begin finish s) numberPhase5 =
      .ok (("exponent@5850",u64 0)::("$initializer53",u64 0)::mantissaEnv begin finish s,.normal) := rfl

#print axioms number_phase4_zero
end Validator.Showcase.FragmentV1.Lexer.Scanners
