import Validator.Showcase.LexerLeaf.Scanners.NumberArithmetic
import Validator.Showcase.LexerLeaf.Scanners.NumberMantissaPrep

/-!
[inferred] Saturated exponent accumulation is bounded before and after every digit.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — second numeric loop arithmetic.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def numberExponentProtected : List Name := numberProtected ++
  ["integer_digits@4947","zeros@4981","significant@5006","fraction@5038","comparison@5065","negative@5906","order@6244"]

def exponentEnv (begin finish : Nat) (s : Mantissa) (pos exponent : Nat) (negative : Bool) : Env :=
  [("exponent@5850",u64 exponent),("negative@5906",.bool negative)] ++ mantissaEnv begin finish {s with pos := pos}

def exponentStep (exponent digit : Nat) : Nat := if exponent < 65536 then exponent*10+(digit-48) else exponent

 theorem exponent_step_bound (old : Nat) (oldBound : old ≤ 655359) (digit : Nat) (lo : 48 ≤ digit) (hi : digit ≤ 57) :
    exponentStep old digit ≤ 655359 := by unfold exponentStep; split <;> omega

 theorem number_exponent_prep (a : EntryInput) (m : Mem) (begin finish pos exponent : Nat) (s : Mantissa) (negative : Bool) :
    ∃ env, numberExec numberExponentProtected a m (exponentEnv begin finish s pos exponent negative) numberExponentPrep =
      .ok (env,.normal) ∧ NumberKnown env (exponentEnv begin finish s pos exponent negative) ∧
      Symbolic.read env "$lhs75" = .ok (u64 pos) ∧ Symbolic.read env "$rhs76" = .ok (u64 finish) := by
  refine ⟨_,rfl,?_,rfl,rfl⟩
  intro pair hp
  simp only [exponentEnv,mantissaEnv,List.cons_append,List.nil_append,List.append_nil,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with hp|hp|hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;> rfl

macro "number_exponent_body_finish" : tactic => `(tactic| (
  refine ⟨_,(by
    change execControl _ _ _ _ _ numberExponentBody = _
    repeat' first
    | number_control_step
    | solve | simp (disch := omega) [*,exponentEnv,mantissaEnv,numberExponentProtected,numberProtected,
        thresholdReadAtom,controlReadAtom,Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,sourceLengths,
        Value.asBool,Value.asNat,Value.asInt,integer,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,
        show (Signedness.unsigned == Signedness.signed) = false from rfl,
        Width.bits,u64,u8,i64,byteFetch,byteAt,bits_beq,unsigned_eq,unsigned_lt,unsigned_gt,unsigned_add,unsigned_sub,
        eval_signed_mul,eval_signed_add,number_signed_mul_nat,number_signed_add_nat,number_signed_lt_nat,
        number_u8_sub_guard,number_ofNat8_sub,BitVec.ofInt_natCast,Nat.mod_eq_of_lt,
        BitVec.ofNat_toNat,BitVec.setWidth_eq,← BitVec.ofNat_add,← BitVec.ofNat_mul]
        <;> (first | rfl | omega | constructor <;> rfl)),?_⟩
  intro pair hp
  simp only [exponentEnv,mantissaEnv,List.cons_append,List.nil_append,List.append_nil,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with hp|hp|hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;>
    simp (disch := omega) [*,exponentEnv,mantissaEnv,exponentStep,Symbolic.read,List.find?,Option.toExcept,
      u64,i64,BitVec.ofInt_natCast,← BitVec.ofNat_add,← BitVec.ofNat_mul]))

 theorem number_exponent_body (a : EntryInput) (m : Mem) (begin finish pos exponent : Nat) (s : Mantissa) (negative : Bool)
    (hn : a.n ≤ 16777214) (hf : finish ≤ a.n) (hpos : pos < finish) (he : exponent ≤ 655359)
    (hdigit : digitByte (byteAt a m pos) = true) :
    ∃ env, numberExec numberExponentProtected a m (exponentEnv begin finish s pos exponent negative) numberExponentBody =
      .ok (env,.normal) ∧ NumberKnown env
        (exponentEnv begin finish s (pos+1) (exponentStep exponent (byteAt a m pos)) negative) := by
  classical
  have hd := decimal_digit_bounds hdigit
  have hindex : pos < a.n+64 := by omega
  have hposSafe := safe_size_add pos 1 (by omega)
  have hcmp := number_signed_lt_nat exponent 65536 (by omega) (by omega)
  simp only [u64] at hcmp
  by_cases small : exponent < 65536
  · have mulSafe := number_exponent_mul_guard (exponent : Int) (by omega) (by omega)
    have addSafe := number_exponent_add_guard (exponent : Int) ((byteAt a m pos-48 : Nat) : Int)
      (by omega) (by omega) (by omega) (by omega)
    have digitSafe := number_u8_sub_guard (byteAt a m pos) hd.1 hd.2
    have digitSub := number_ofNat8_sub (byteAt a m pos) hd.1 hd.2
    have castRange : (0 : Int) ≤ (byteAt a m pos-48 : Nat) ∧ ((byteAt a m pos-48 : Nat) : Int) ≤ 9 := by omega
    simp only [BitVec.ofInt_natCast,Int.natCast_mul,u64,u8,byteAt,BitVec.ofNat_toNat,BitVec.setWidth_eq] at mulSafe addSafe digitSafe digitSub castRange hd ⊢
    change safeResult .mul .signed (u64 exponent) (u64 10) (-9223372036854775808) 9223372036854775807 = .ok true at mulSafe
    change safeResult .add .signed (u64 (exponent*10)) (u64 ((m (a.source+BitVec.ofNat 64 pos)).toNat-48))
      (-9223372036854775808) 9223372036854775807 = .ok true at addSafe
    change m (a.source+BitVec.ofNat 64 pos) - BitVec.ofNat 8 48 =
      BitVec.ofNat 8 ((m (a.source+BitVec.ofNat 64 pos)).toNat-48) at digitSub
    simp only [u64] at mulSafe addSafe
    number_exponent_body_finish
  · number_exponent_body_finish

#print axioms number_exponent_body
end Validator.Showcase.FragmentV1.Lexer.Scanners
