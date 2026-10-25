import Validator.Showcase.LexerLeaf.Scanners.NumberOrderCertificates

/-!
[inferred] The optional exponent sign determines the exact digit-loop start.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — grammar-derived exponent prefix safety.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def numberRawExponentEnv (begin finish : Nat) (s : Mantissa) : Env :=
  ("exponent@5850",u64 0)::mantissaEnv begin finish s

def numberSignReadEnv (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) : Env :=
  ("$loadField59",u8 (byteAt a m (s.pos+1)))::numberRawExponentEnv begin finish {s with pos := s.pos+1}

def numberNegative (a : EntryInput) (m : Mem) (pos : Nat) : Bool := decide (byteAt a m pos = 45)

def numberSignPreparedEnv (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) : Env :=
  ("$initializer62",.bool (numberNegative a m (s.pos+1)))::numberRawExponentEnv begin finish {s with pos := s.pos+1}

def numberAfterSign (a : EntryInput) (m : Mem) (pos : Nat) : Nat :=
  if byteAt a m pos = 43 ∨ byteAt a m pos = 45 then pos+1 else pos

 theorem number_exp_prep_exec (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) :
    ∃ env, numberExec numberProtected a m (numberRawExponentEnv begin finish s) numberExpPhasePrep = .ok (env,.normal) ∧
      NumberKnown env (numberRawExponentEnv begin finish s) ∧
      Symbolic.read env "$lhs54" = .ok (u64 s.pos) ∧ Symbolic.read env "$rhs55" = .ok (u64 finish) := by
  refine ⟨_,rfl,?_,rfl,rfl⟩
  intro pair hp
  simp only [numberRawExponentEnv,mantissaEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with hp|hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;> rfl

 theorem number_exp_prefix0 (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa)
    (hn : a.n ≤ 16777214) (hpos : s.pos+1 < finish) (hf : finish ≤ a.n) :
    ∃ env, numberExec numberProtected a m (numberRawExponentEnv begin finish s) numberExpPhase0 = .ok (env,.normal) ∧
      NumberKnown env (numberSignReadEnv a m begin finish s) := by
  classical
  have hsafe := safe_size_add s.pos 1 (by omega)
  have hindex : s.pos+1 < a.n+64 := by omega
  refine ⟨_,(by
    change execControl _ _ _ _ _ numberExpPhase0 = _
    repeat' first
    | number_control_step
    | solve | simp (disch := omega) [*,numberRawExponentEnv,mantissaEnv,numberProtected,thresholdReadAtom,controlReadAtom,
        Symbolic.eval,Symbolic.read,List.find?,sourceLengths,Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,
        Pure.pure,Except.pure,Ty.accepts,Width.bits,u64,u8,unsigned_add,unsigned_lt,byteFetch,Nat.mod_eq_of_lt,
        show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,← BitVec.ofNat_add]
        <;> (first | rfl | omega | constructor <;> rfl)),?_⟩
  intro pair hp
  simp only [numberSignReadEnv,numberRawExponentEnv,mantissaEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with hp|hp|hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;>
    simp [Symbolic.read,List.find?,Option.toExcept,numberRawExponentEnv,mantissaEnv,byteAt,u8,u64,i64,BitVec.ofNat_toNat]

 theorem number_exp_prefix1 (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) :
    ∃ env, numberExec numberProtected a m (numberSignReadEnv a m begin finish s) numberExpPhase1 = .ok (env,.normal) ∧
      NumberKnown env (numberSignPreparedEnv a m begin finish s) := by
  classical
  have byteBound : byteAt a m (s.pos+1) < 256 := (m (a.source+BitVec.ofNat 64 (s.pos+1))).isLt
  refine ⟨_,(by
    change execControl _ _ _ _ _ numberExpPhase1 = _
    repeat' first
    | number_control_step
    | solve | simp [*,numberSignReadEnv,numberRawExponentEnv,mantissaEnv,numberProtected,Symbolic.eval,Symbolic.read,
        List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,Value.asBool,Width.bits,u64,u8,
        unsigned_eq,bits_beq,number_threshold_mod,show (Width.w64 == Width.w64) = true from rfl,
        show (Width.w8 == Width.w8) = true from rfl] <;> (first | rfl | constructor <;> rfl)),?_⟩
  intro pair hp
  simp only [numberSignPreparedEnv,numberRawExponentEnv,mantissaEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with hp|hp|hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;>
    simp (disch := omega) [numberNegative,numberSignReadEnv,numberRawExponentEnv,mantissaEnv,Symbolic.read,List.find?,Option.toExcept,u8,u64,i64,byteAt,Nat.mod_eq_of_lt]

 theorem number_exp_prefix2 (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa)
    (hn : a.n ≤ 16777214) (hpos : s.pos+1 < finish) (hf : finish ≤ a.n) :
    ∃ env, numberExec numberProtected a m (numberSignPreparedEnv a m begin finish s) numberExpPhase2 = .ok (env,.normal) ∧
      NumberKnown env (exponentEnv begin finish s (numberAfterSign a m (s.pos+1)) 0 (numberNegative a m (s.pos+1))) := by
  classical
  have hsafe := safe_size_add (s.pos+1) 1 (by omega)
  have hindex : s.pos+1 < a.n+64 := by omega
  by_cases plus : byteAt a m (s.pos+1) = 43 <;> by_cases minus : byteAt a m (s.pos+1) = 45
  all_goals try omega
  all_goals
    simp only [byteAt] at plus minus
    refine ⟨_,(by
      change execControl _ _ _ _ _ numberExpPhase2 = _
      repeat' first
      | number_control_step
      | solve | simp (disch := omega) [*,numberSignPreparedEnv,numberRawExponentEnv,mantissaEnv,numberNegative,
          numberProtected,thresholdReadAtom,controlReadAtom,sourceLengths,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,
          Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,Value.asBool,Value.asNat,Width.bits,u64,u8,byteAt,byteFetch,
          unsigned_eq,unsigned_lt,unsigned_add,bits_beq,Nat.mod_eq_of_lt,BitVec.ofNat_toNat,BitVec.setWidth_eq,
          show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,← BitVec.ofNat_add]
          <;> (first | rfl | omega | constructor <;> rfl)),?_⟩
    intro pair hp
    simp only [exponentEnv,mantissaEnv,List.cons_append,List.nil_append,List.mem_cons,List.mem_nil_iff,or_false] at hp
    rcases hp with hp|hp|hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;>
      simp [*,numberSignPreparedEnv,numberRawExponentEnv,mantissaEnv,numberNegative,numberAfterSign,
        Symbolic.read,List.find?,Option.toExcept,u64,i64,byteAt,← BitVec.ofNat_add]

#print axioms number_exp_prefix2
end Validator.Showcase.FragmentV1.Lexer.Scanners
