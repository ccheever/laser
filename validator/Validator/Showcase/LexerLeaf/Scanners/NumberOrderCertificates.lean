import Validator.Showcase.LexerLeaf.Scanners.NumberInitCertificates

/-!
[inferred] Exponent sign and decimal order preserve the frozen signed bounds and safe guards.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — signed exponent and order calculation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def numberSignedExponent (negative : Bool) (exponent : Nat) : Int := if negative then -(exponent : Int) else exponent

def numberSignedEnv (begin finish : Nat) (s : Mantissa) (negative : Bool) (exponent : Int) : Env :=
  [("exponent@5850",i64 exponent),("negative@5906",.bool negative)] ++ mantissaEnv begin finish {s with pos := finish}

theorem number_bv_sub_int (x y : Int) :
    BitVec.ofInt 64 x - BitVec.ofInt 64 y = BitVec.ofInt 64 (x-y) := by
  rw [Int.sub_eq_add_neg,BitVec.ofInt_add,BitVec.ofInt_neg,BitVec.sub_eq_add_neg]

 theorem number_bv_nat_sub (x y : Nat) :
    BitVec.ofNat 64 x - BitVec.ofNat 64 y = BitVec.ofInt 64 ((x : Int)-(y : Int)) :=
  number_bv_sub_int (x : Int) (y : Int)

 theorem number_sign_exec (a : EntryInput) (m : Mem) (begin finish exponent : Nat) (s : Mantissa) (negative : Bool)
    (bound : exponent ≤ 655359) :
    ∃ env, numberExec numberProtected a m (exponentEnv begin finish s finish exponent negative) numberExpPhase4 =
      .ok (env,.normal) ∧ NumberKnown env (numberSignedEnv begin finish s negative (numberSignedExponent negative exponent)) := by
  classical
  have safe := number_exponent_neg_guard (exponent : Int) (by omega) (by omega)
  change safeResult .sub .signed (u64 0) (u64 exponent) (-9223372036854775808) 9223372036854775807 = .ok true at safe
  simp only [u64] at safe
  cases negative
  all_goals
    refine ⟨_,(by number_phase_cert numberExpPhase4),?_⟩
    intro pair hp
    simp only [numberSignedEnv,mantissaEnv,List.cons_append,List.nil_append,List.mem_cons,List.mem_nil_iff,or_false] at hp
    rcases hp with hp|hp|hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;>
      simp [*,numberSignedExponent,numberSignedEnv,exponentEnv,mantissaEnv,Symbolic.read,List.find?,Option.toExcept,u64,i64,
        ← BitVec.ofInt_natCast,number_bv_sub_int,BitVec.ofInt_neg]

 def numberDifference (s : Mantissa) : Int := (s.integerDigits : Int)-(s.zeros : Int)
 def numberOrder (s : Mantissa) (exponent : Int) : Int := numberDifference s+exponent
 def numberOrderEnv0 (begin finish : Nat) (s : Mantissa) (negative : Bool) (exponent : Int) : Env :=
   ("$lhs93",u64 s.integerDigits)::numberSignedEnv begin finish s negative exponent
 def numberOrderEnv1 (begin finish : Nat) (s : Mantissa) (negative : Bool) (exponent : Int) : Env :=
   [("$rhs96",i64 exponent),("$lhs95",i64 (numberDifference s)),("$rhs94",u64 s.zeros)] ++
      numberOrderEnv0 begin finish s negative exponent

 theorem number_phase7_exec (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) (negative : Bool) (exponent : Int) :
    numberExec numberProtected a m (numberSignedEnv begin finish s negative exponent) numberPhase7 =
      .ok (numberOrderEnv0 begin finish s negative exponent,.normal) := rfl

 theorem number_phase8_exec (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) (negative : Bool) (exponent : Int)
    (lengthBound : finish-begin ≤ 16777214) (digits : s.integerDigits ≤ finish-begin) (zeros : s.zeros ≤ finish-begin) :
    numberExec numberProtected a m (numberOrderEnv0 begin finish s negative exponent) numberPhase8 =
      .ok (numberOrderEnv1 begin finish s negative exponent,.normal) := by
  classical
  have safe := number_order_sub_guard (finish-begin) (s.integerDigits : Int) (s.zeros : Int)
    lengthBound (by omega) (by omega) (by omega) (by omega)
  simp only [BitVec.ofInt_natCast] at safe
  change execControl _ _ _ _ _ numberPhase8 = _
  repeat' first
  | simp only [number_bv_nat_sub]
  | number_control_step
  | solve | simp [*,numberOrderEnv0,numberOrderEnv1,numberSignedEnv,numberDifference,mantissaEnv,numberProtected,
      Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Ty.accepts,Width.bits,u64,i64,eval_signed_sub,number_bv_sub_int,BitVec.ofInt_natCast]
      <;> (first | rfl | constructor <;> rfl)

macro "number_order9_cert" : tactic => `(tactic| (
  change execControl _ _ _ _ _ numberPhase9 = _
  repeat' first
  | simp only [*]
  | number_control_step
  | solve | simp (disch := omega) [*,numberOrderEnv1,numberOrderEnv0,numberSignedEnv,mantissaEnv,
      numberOrder,numberDifference,numberProtected,Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Value.asBool,Ty.accepts,Width.bits,
      u64,i64,eval_signed_add,← BitVec.ofInt_add]
      <;> (first | rfl | omega | constructor <;> rfl)))

macro "number_order9_known" : tactic => `(tactic| (
  intro pair hp
  simp only [finalNumberEnv,mantissaEnv,List.cons_append,List.nil_append,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with hp|hp|hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;>
    simp [*,numberOrderEnv1,numberOrderEnv0,numberSignedEnv,mantissaEnv,numberOrder,numberDifference,
      Symbolic.read,List.find?,Option.toExcept,u64,i64,← BitVec.ofInt_add]))

 theorem number_phase9_exec (a : EntryInput) (m : Mem) (begin finish : Nat) (s : Mantissa) (negative : Bool) (exponent : Int)
    (lengthBound : finish-begin ≤ 16777214) (digits : s.integerDigits ≤ finish-begin) (zeros : s.zeros ≤ finish-begin)
    (expLo : -655359 ≤ exponent) (expHi : exponent ≤ 655359) :
    ∃ env, numberExec numberProtected a m (numberOrderEnv1 begin finish s negative exponent) numberPhase9 =
      .ok (env,if numberOrder s exponent = 309 then .normal else .returned [.bool (decide (numberOrder s exponent > 309))]) ∧
      NumberKnown env (finalNumberEnv begin finish {s with pos := finish} exponent (numberOrder s exponent) s.significant) := by
  classical
  have safe := number_order_add_guard (finish-begin) (s.integerDigits : Int) (s.zeros : Int) exponent lengthBound
    (by omega) (by omega) (by omega) (by omega) expLo expHi
  have orderBound := number_order_bound (finish-begin) (s.integerDigits : Int) (s.zeros : Int) exponent
    (by omega) (by omega) (by omega) (by omega) expLo expHi
  have orderRange : SignedRange64 (numberOrder s exponent) := by dsimp [numberOrder,numberDifference]; constructor <;> omega
  have equal := number_i64_eq (numberOrder s exponent) 309 orderRange (by constructor <;> decide)
  have greater := number_signed_gt (numberOrder s exponent) 309 orderRange (by constructor <;> decide)
  simp only [i64,numberOrder,numberDifference] at equal greater safe
  change evalBinary .eq .signed (.bits .w64 (BitVec.ofInt 64 (numberOrder s exponent)))
    (.bits .w64 (BitVec.ofNat 64 309)) = .ok (.bool (decide (numberOrder s exponent = 309))) at equal
  change evalBinary .gt .signed (.bits .w64 (BitVec.ofInt 64 (numberOrder s exponent)))
    (.bits .w64 (BitVec.ofNat 64 309)) = .ok (.bool (decide (numberOrder s exponent > 309))) at greater
  simp only [numberOrder,numberDifference] at equal greater
  by_cases same : numberOrder s exponent = 309
  · simp only [numberOrder,numberDifference] at same ⊢
    refine ⟨_,(by number_order9_cert),?_⟩
    number_order9_known
  · simp only [numberOrder,numberDifference] at same ⊢
    refine ⟨_,(by number_order9_cert),?_⟩
    number_order9_known

#print axioms number_sign_exec
#print axioms number_phase9_exec
end Validator.Showcase.FragmentV1.Lexer.Scanners
