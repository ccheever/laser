import Validator.Showcase.LexerLeaf.Scanners.NumberOrderPhase
import Validator.Showcase.LexerLeaf.Scanners.NumberExponentPhase

/-!
[inferred] A zero mantissa returns before exponent/order assignment; other paths execute the signed exponent and order phases.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — numeric early return and complete phase composition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {before c : Config}

theorem number_after_mantissa_wp (shape : NumberShape a before.state.mem begin finish marker expStart)
    (hf : finish ≤ a.n) (ready : FrameReady LaserFragment.fn_938 before)
    (context : NumberContext a before numberMantissaProtected c.frame c.state c.callers)
    (input : Inputs c (mantissaEnv begin finish s)) (bound : s.Bounded begin marker) (spos : s.pos = marker) :
    numberWP a numberPhase4 (numberPipeline a [numberPhase5,numberPhase6,numberPhase7,numberPhase8,
      numberPhase9,numberPhase10,numberPhase11,numberPhase12] (numberResultPost a before (finish-begin)))
      c.frame c.state c.callers := by
  have hn : a.n ≤ 16777214 := context.facts.source.1.1.1
  have lengthBound : finish-begin ≤ 16777214 := by omega
  have hmarker := shape.marker_lt
  obtain ⟨hbegin,hpos,hdigits,hzeros,hsig,hcmpLo,hcmpHi⟩ := bound
  have digits : s.integerDigits ≤ finish-begin := by omega
  have zeros : s.zeros ≤ finish-begin := by omega
  have significant : s.significant ≤ finish-begin := by omega
  have protect : ∀ name ∈ numberProtected, name ∈ numberMantissaProtected := by
    intro name hm
    simp only [numberMantissaProtected,List.mem_append]
    exact Or.inl hm
  by_cases zero : s.significant = 0
  · obtain ⟨env4,exec4,known4⟩ := number_phase4_zero a c.state.mem begin finish s zero
    refine number_atom_exec numberPhase4 (Or.inl rfl) context (agrees_of_inputs input) exec4 _ ?_
    intro t4 context4 agree4
    exact ⟨false,rfl,number_zero_counters ready context4.frame context4.effect
      (number_known_inputs agree4 known4) lengthBound digits zeros hcmpLo hcmpHi significant,
      number_context_effect ready (context4.protect protect)⟩
  · obtain ⟨env4,exec4,known4,initializer⟩ := number_phase4_nonzero a c.state.mem begin finish s zero (by omega)
    refine number_atom_exec numberPhase4 (Or.inl rfl) context (agrees_of_inputs input) exec4 _ ?_
    intro t4 context4 agree4
    change numberWP a numberPhase5 _ t4.frame t4.state t4.callers
    have input4 : Inputs t4 (("$initializer53",u64 0)::mantissaEnv begin finish s) := by
      intro pair hp
      rcases List.mem_cons.mp hp with rfl|hp
      · exact agree4 _ _ initializer
      · exact agree4 _ _ (known4 pair hp)
    refine number_atom_exec numberPhase5 (Or.inl rfl) (context4.protect protect) (agrees_of_inputs input4)
      (number_phase5_exec a t4.state.mem begin finish s) _ ?_
    intro t5 context5 agree5
    change numberWP a numberPhase6 _ t5.frame t5.state t5.callers
    have known5 : NumberKnown (("exponent@5850",u64 0)::("$initializer53",u64 0)::mantissaEnv begin finish s)
        (numberRawExponentEnv begin finish s) := by
      intro pair hp
      simp only [numberRawExponentEnv,mantissaEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
      rcases hp with hp|hp|hp|hp|hp|hp|hp|hp|hp <;> rw [hp] <;> rfl
    refine number_exponent_phase_wp shape hf context5 (number_known_inputs agree5 known5) spos _ ?_
    intro t6 negative exponent context6 input6 expLo expHi
    exact number_order_wp ready context6 input6 lengthBound digits zeros hcmpLo hcmpHi significant expLo expHi

#print axioms number_after_mantissa_wp
end Validator.Showcase.FragmentV1.Lexer.Scanners
