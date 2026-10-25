import Validator.Showcase.LexerLeaf.Scanners.NumberPaddingCertificates
import Validator.Showcase.LexerLeaf.Scanners.NumberFacts

/-!
[inferred] Exact counter reads imply the frozen optional-assignment postcondition.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — numeric final counter bounds.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {c before : Config} {name : Name} {lo hi x : Int}

 theorem number_signed_bound (read : c.frame.read c.state name = .ok (i64 x)) (range : SignedRange64 x)
    (lower : lo ≤ x) (upper : x ≤ hi) : SignedBoundIfAssigned c name lo hi := by
  intro v hv
  rw [read] at hv
  have he := congrArg (fun r : EvalM Value => match r with | .ok (.bits _ b) => b.toInt | _ => 0) hv
  change (BitVec.ofInt 64 x).toInt = v.toInt at he
  rw [signed64_roundtrip range] at he
  rw [← he]
  exact ⟨lower,upper⟩

 theorem number_nat_bound (read : c.frame.read c.state name = .ok (u64 n)) (bound : n ≤ 16777214)
    (lower : lo ≤ (n : Int)) (upper : (n : Int) ≤ hi) : SignedBoundIfAssigned c name lo hi :=
  number_signed_bound (x := (n : Int)) read (by constructor <;> omega) lower upper

 theorem number_final_counters (input : Inputs c (finalNumberEnv begin finish s exponent order significant))
    (lengthBound : finish-begin ≤ 16777214)
    (digits : s.integerDigits ≤ finish-begin) (zeros : s.zeros ≤ finish-begin)
    (cmpLo : -1 ≤ s.comparison) (cmpHi : s.comparison ≤ 1)
    (expLo : -655359 ≤ exponent) (expHi : exponent ≤ 655359)
    (orderLo : -(Int.ofNat (finish-begin))-655359 ≤ order)
    (orderHi : order ≤ Int.ofNat (finish-begin)+655359)
    (sigBound : significant ≤ max (finish-begin) 309) : NumberCounters c (finish-begin) := by
  have digitsRead := input ("integer_digits@4947",u64 s.integerDigits) (by simp [finalNumberEnv,mantissaEnv])
  have zerosRead := input ("zeros@4981",u64 s.zeros) (by simp [finalNumberEnv,mantissaEnv])
  have cmpRead := input ("comparison@5065",i64 s.comparison) (by simp [finalNumberEnv,mantissaEnv])
  have expRead := input ("exponent@5850",i64 exponent) (by simp [finalNumberEnv,mantissaEnv])
  have orderRead := input ("order@6244",i64 order) (by simp [finalNumberEnv,mantissaEnv])
  have sigRead := input ("significant@5006",u64 significant) (by simp [finalNumberEnv,mantissaEnv])
  have intLength : Int.ofNat (finish-begin) ≤ 16777214 := Int.ofNat_le.mpr lengthBound
  refine ⟨number_nat_bound digitsRead (by omega) (by omega) (by omega),
    number_nat_bound zerosRead (by omega) (by omega) (by omega),
    number_signed_bound cmpRead (by constructor <;> omega) cmpLo cmpHi,
    number_signed_bound expRead (by constructor <;> omega) expLo expHi,
    number_signed_bound orderRead (by constructor <;> omega) orderLo orderHi,
    significant,sigRead,sigBound⟩

 theorem number_unassigned (ready : FrameReady fn c) (nonparam : name ∉ fn.params.flatMap paramNames) :
    c.frame.read c.state name ≠ .ok v := by
  intro hread
  unfold Frame.read at hread
  cases hb : c.frame.binding name with
  | error msg => simp only [hb,Bind.bind,Except.bind] at hread; contradiction
  | ok b =>
    have hcell := ready.2.2.2.2.2.2.2.1 b (binding_member hb) (by simpa only [binding_name hb] using nonparam)
    simp only [hb,Bind.bind,Except.bind,hcell,Option.toExcept] at hread
    contradiction

 theorem number_zero_counters (ready : FrameReady LaserFragment.fn_938 before)
    (frame : c.frame = before.frame)
    (effect : AllocReadEffect numberMantissaProtected before.frame before.state c.state)
    (input : Inputs c (mantissaEnv begin finish s))
    (lengthBound : finish-begin ≤ 16777214)
    (digits : s.integerDigits ≤ finish-begin) (zeros : s.zeros ≤ finish-begin)
    (cmpLo : -1 ≤ s.comparison) (cmpHi : s.comparison ≤ 1)
    (sigBound : s.significant ≤ finish-begin) : NumberCounters c (finish-begin) := by
  have digitsRead := input ("integer_digits@4947",u64 s.integerDigits) (by simp [mantissaEnv])
  have zerosRead := input ("zeros@4981",u64 s.zeros) (by simp [mantissaEnv])
  have cmpRead := input ("comparison@5065",i64 s.comparison) (by simp [mantissaEnv])
  have sigRead := input ("significant@5006",u64 s.significant) (by simp [mantissaEnv])
  refine ⟨number_nat_bound digitsRead (by omega) (by omega) (by omega),
    number_nat_bound zerosRead (by omega) (by omega) (by omega),
    number_signed_bound cmpRead (by constructor <;> omega) cmpLo cmpHi,?_,?_,
    s.significant,sigRead,by omega⟩
  · intro v hv
    rw [frame,effect.params _ (by simp [numberMantissaProtected,numberProtected])] at hv
    exact False.elim (number_unassigned ready (by decide) hv)
  · intro v hv
    rw [frame,effect.params _ (by simp [numberMantissaProtected,numberProtected])] at hv
    exact False.elim (number_unassigned ready (by decide) hv)

#print axioms number_zero_counters
#print axioms number_final_counters
end Validator.Showcase.FragmentV1.Lexer.Scanners
