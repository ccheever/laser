import S6.Helpers.NumberOrderWP

-- @ref LLP 0002.003.001#8-the-s6-pilot — the complete numeric IR result retains a mathematical computation witness.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {before c : Config}

def meaningPost (a : EntryInput) (before : Config) (begin finish : Nat) : NumericPost := fun flow f st callers =>
  ∃ b, flow = .returned [.bool b] ∧ Meaning a before.state.mem begin finish b ∧
    Effect LaserFragment.fn_938 before (numericConfig f st callers) (fun _ => False)

theorem after_mantissa_meaning_wp (shape : NumberShape a before.state.mem begin finish marker expStart)
    (hf : finish ≤ a.n) (ready : FrameReady LaserFragment.fn_938 before)
    (context : NumberContext a before numberMantissaProtected c.frame c.state c.callers)
    (input : Inputs c (mantissaEnv begin finish s)) (bound : s.Bounded begin marker) (spos : s.pos = marker)
    (history : MantissaTrace a before.state.mem marker (numberInitial begin) s) :
    numberWP a numberPhase4 (numberPipeline a [numberPhase5,numberPhase6,numberPhase7,numberPhase8,
      numberPhase9,numberPhase10,numberPhase11,numberPhase12] (meaningPost a before begin finish))
      c.frame c.state c.callers := by
  have hn : a.n ≤ 16777214 := context.facts.source.1.1.1
  have lengthBound : finish-begin ≤ 16777214 := by omega
  have hmarker := shape.marker_lt
  have boundedOriginal := bound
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
    exact ⟨false,rfl,⟨marker,expStart,s,shape,history,spos,boundedOriginal,Or.inl ⟨zero,rfl⟩⟩,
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
    refine exponent_phase_history_wp shape hf context5 (number_known_inputs agree5 known5) spos _ ?_
    intro t6 negative exponent context6 input6 sign boundExp historyExp
    have expBounds := exponent_signed_bound (exponent : Int) (by omega) (by omega) negative
    apply order_exact_wp ready context6 input6 lengthBound digits zeros hcmpLo hcmpHi significant expBounds.1 expBounds.2
    intro last lastContext
    refine ⟨_,rfl,⟨marker,expStart,s,shape,history,spos,boundedOriginal,Or.inr ⟨exponent,zero,historyExp,boundExp,?_⟩⟩,
      number_context_effect ready lastContext⟩
    rw [sign]

#print axioms after_mantissa_meaning_wp
end S6.Pilot.NumberJoint
