import S6.Helpers.NumberTailWP
import S6.Helpers.NumberExponentWP

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact decimal order results join the generic phase continuation.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {before c : Config}

theorem answer_order (same : numberOrder s exponent = 309) : numberAnswer s exponent = tailAnswer s s.significant := by
  simp [numberAnswer,tailAnswer,same,Bool.and_eq_true]

theorem order_exact_wp (ready : FrameReady LaserFragment.fn_938 before)
    (context : NumberContext a before numberProtected c.frame c.state c.callers)
    (input : Inputs c (numberSignedEnv begin finish s negative exponent))
    (lengthBound : finish-begin ≤ 16777214)
    (digits : s.integerDigits ≤ finish-begin) (zeros : s.zeros ≤ finish-begin)
    (cmpLo : -1 ≤ s.comparison) (cmpHi : s.comparison ≤ 1)
    (sigBound : s.significant ≤ finish-begin)
    (expLo : -655359 ≤ exponent) (expHi : exponent ≤ 655359)
    (post : NumericPost)
    (continue_ : ∀ t : Config, NumberContext a before numberProtected t.frame t.state t.callers →
      post (.returned [.bool (numberAnswer s exponent)]) t.frame t.state t.callers) :
    numberWP a numberPhase7 (numberPipeline a [numberPhase8,numberPhase9,numberPhase10,numberPhase11,numberPhase12]
      post) c.frame c.state c.callers := by
  refine number_atom_exec numberPhase7 (Or.inl rfl) context (agrees_of_inputs input)
    (number_phase7_exec a c.state.mem begin finish s negative exponent) _ ?_
  intro t7 context7 agree7
  change numberWP a numberPhase8 _ t7.frame t7.state t7.callers
  refine number_atom_exec numberPhase8 (Or.inl rfl) context7 agree7
    (number_phase8_exec a t7.state.mem begin finish s negative exponent lengthBound digits zeros) _ ?_
  intro t8 context8 agree8
  change numberWP a numberPhase9 _ t8.frame t8.state t8.callers
  obtain ⟨env9,exec9,known9⟩ := number_phase9_exec a t8.state.mem begin finish s negative exponent
    lengthBound digits zeros expLo expHi
  refine number_atom_exec numberPhase9 (Or.inl rfl) context8 agree8 exec9 _ ?_
  intro t9 context9 agree9
  have input9 := number_known_inputs agree9 known9
  have orderBound := number_order_bound (finish-begin) (s.integerDigits : Int) (s.zeros : Int) exponent
    (by omega) (by omega) (by omega) (by omega) expLo expHi
  change -(Int.ofNat (finish-begin))-655359 ≤ numberOrder s exponent ∧
    numberOrder s exponent ≤ Int.ofNat (finish-begin)+655359 at orderBound
  by_cases same : numberOrder s exponent = 309
  · simp only [same,ite_true]
    apply tail_exact_wp context9 input9 (by omega) cmpLo cmpHi post
    intro t ctx
    simpa only [answer_order same,tailAnswer] using continue_ t ctx
  · simp only [same,ite_false]
    simpa only [numberPipeline,List.foldr,numberThen,numberAnswer,show (numberOrder s exponent != 309) = true by simp [same],ite_true] using continue_ t9 context9

#print axioms answer_order
#print axioms order_exact_wp
end S6.Pilot.NumberJoint
