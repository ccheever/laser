import Validator.Showcase.LexerLeaf.Scanners.NumberMantissaPrep

/-!
[inferred] Each mantissa iteration increments the cursor and bounded counters; both
continue paths retain the same counter model as the frozen body.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — mantissa counter and arithmetic preservation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

macro "number_mantissa_body_cert" : tactic => `(tactic| (
  change execControl _ _ _ _ _ numberMantissaBody = _
  repeat' first
  | control_step
  | control_call_step
  | solve | simp (disch := omega) [*,mantissaEnv,numberProtected,numberMantissaProtected,
      thresholdReadAtom,controlReadAtom,Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,sourceLengths,
      Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
      show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,
      Width.bits,u64,u8,i64,byteFetch,byteAt,bits_beq,unsigned_eq,unsigned_lt,unsigned_gt,unsigned_add,
      number_cmp_eval,eval_signed_eq,eval_signed_add,Nat.mod_eq_of_lt,BitVec.ofNat_toNat,BitVec.setWidth_eq,
      ← BitVec.ofNat_add] <;> (first | rfl | omega | constructor <;> rfl)))

macro "number_mantissa_body_finish" : tactic => `(tactic| (
  try simp_all only [byteAt]
  refine ⟨_,_,(by number_mantissa_body_cert),?_,?_⟩
  · intro pair hp
    simp only [mantissaEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
    rcases hp with hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;>
      simp (disch := omega) [*,mantissaStep,mantissaEnv,Symbolic.read,List.find?,Option.toExcept,u64,i64,
        BitVec.ofInt_natCast,← BitVec.ofNat_add]
  · first | exact Or.inl rfl | exact Or.inr rfl))

 theorem number_mantissa_body (a : EntryInput) (m : Mem) (begin finish marker : Nat) (s : Mantissa)
    (hn : a.n ≤ 16777214) (hf : finish ≤ a.n) (hm : marker < finish)
    (bounded : s.Bounded begin marker) (more : s.pos < marker) :
    ∃ env flow, numberExec numberMantissaProtected a m (mantissaEnv begin finish s) numberMantissaBody = .ok (env,flow) ∧
      NumberKnown env (mantissaEnv begin finish (mantissaStep s (byteAt a m s.pos) (thresholdValue s.significant))) ∧
      (flow = .normal ∨ flow = .continueLoop) := by
  classical
  rcases bounded with ⟨hbegin,hpos,hdigits,hzeros,hsig,hcmpLo,hcmpHi⟩
  have hindex : s.pos < a.n+64 := by omega
  have hposSafe := safe_size_add s.pos 1 (by omega)
  have hsigSafe := safe_size_add s.significant 1 (by omega)
  have hdigitsSafe := number_nat_counter_guard s.integerDigits (by omega)
  have hzerosSafe := number_nat_counter_guard s.zeros (by omega)
  simp only [u64] at hdigitsSafe hzerosSafe
  have hcmpTest := number_cmp_beq_zero s.comparison hcmpLo hcmpHi
  have htlo : 48 ≤ thresholdValue s.significant := by rw [thresholdValue_digit]; omega
  have hthi : thresholdValue s.significant ≤ 57 := by
    rw [thresholdValue_digit]; have := poolDigit_bound s.significant; omega
  by_cases dot : byteAt a m s.pos = 46
  · number_mantissa_body_finish
  · cases fraction : s.fraction <;> by_cases zero : s.significant = 0 ∧ byteAt a m s.pos = 48
    all_goals
      first
      | (have zeroSig : s.significant = 0 := zero.1
         have zeroByte : byteAt a m s.pos = 48 := zero.2
         number_mantissa_body_finish)
      | (by_cases sigZero : s.significant = 0
         all_goals try have notZeroByte : byteAt a m s.pos ≠ 48 := by omega
         all_goals
           by_cases cmpZero : s.comparison = 0
           · by_cases less : byteAt a m s.pos < thresholdValue s.significant
             · number_mantissa_body_finish
             · by_cases greater : byteAt a m s.pos > thresholdValue s.significant
               · number_mantissa_body_finish
               · number_mantissa_body_finish
           · have cmpCases : s.comparison = -1 ∨ s.comparison = 1 := by omega
             rcases cmpCases with cmpValue | cmpValue <;> number_mantissa_body_finish)

#print axioms number_mantissa_body
end Validator.Showcase.FragmentV1.Lexer.Scanners
