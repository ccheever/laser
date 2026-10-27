import S6.Helpers.NumberMeaningWP

-- @ref LLP 0002.003.001#8-the-s6-pilot — the complete numeric IR result retains a mathematical computation witness.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {before c : Config}

theorem body_meaning_wp (shape : NumberShape a c.state.mem begin finish marker expStart)
    (hf : finish ≤ a.n) (ready : FrameReady LaserFragment.fn_938 c)
    (context : NumberContext a c numberMantissaProtected c.frame c.state c.callers)
    (input : Inputs c (numberParamEnv begin finish)) :
    numberWP a LaserFragment.fn_938.body (meaningPost a c begin finish) c.frame c.state c.callers := by
  rw [number_body_pipeline]
  refine number_atom_exec numberPhase0 (Or.inl rfl) context (agrees_of_inputs input)
    (number_phase0_exec a c.state.mem begin finish) _ ?_
  intro t0 context0 agree0
  change numberWP a numberPhase1 _ t0.frame t0.state t0.callers
  refine number_atom_exec numberPhase1 (Or.inl rfl) context0 agree0
    (number_phase1_exec a t0.state.mem begin finish) _ ?_
  intro t1 context1 agree1
  change numberWP a numberPhase2 _ t1.frame t1.state t1.callers
  refine number_atom_exec numberPhase2 (Or.inl rfl) context1 agree1
    (number_phase2_exec a t1.state.mem begin finish) _ ?_
  intro t2 context2 agree2
  change numberWP a numberPhase3 _ t2.frame t2.state t2.callers
  have initialBound : (numberInitial begin).Bounded begin marker := by
    have h := shape.begin_lt
    simp only [numberInitial,Mantissa.Bounded]
    omega
  refine mantissa_history_wp shape hf context2 (number_known_inputs agree2 (number_initial_known begin finish))
    initialBound _ ?_
  intro t3 result context3 input3 bound3 endPos history
  exact after_mantissa_meaning_wp shape hf ready context3 input3 bound3 endPos history

theorem ir_meaning (a : EntryInput) (c : Config) (begin finish : Nat)
    (ready : FrameReady LaserFragment.fn_938 c) (source : Source a c) (pool : Pool a c)
    (slice : NumberSlice a c.state.mem begin finish) (inputs : Inputs c (numberParamEnv begin finish)) :
    ∃ result last, Checked lexerS3 a LaserFragment.fn_938.body c .returned [.bool result] last ∧
      last.frame = c.frame ∧ last.callers = c.callers ∧ Meaning a c.state.mem begin finish result ∧
      Effect LaserFragment.fn_938 c last (fun _ => False) := by
  have live : Live c := by
    refine ⟨fun b hb => (ready.2.2.2.2.1 b hb).1,ready.2.2.2.2.2.2.2.2.1,?_,?_⟩
    · rw [ready.1]; decide
    · intro caller hc
      exact Nat.lt_trans (by decide) (ready.2.2.2.2.2.2.2.2.2 caller hc)
  have context : NumberContext a c numberMantissaProtected c.frame c.state c.callers :=
    ⟨⟨source,pool,live,ready.2.2.1,ready.2.2.2.1⟩,rfl,rfl,AllocReadEffect.refl _ _ _⟩
  obtain ⟨marker,expStart,shape⟩ := number_slice_shape slice
  have wp := body_meaning_wp shape slice.2.1 ready context inputs
  obtain ⟨flow,t,body,post⟩ := number_wp_sound LaserFragment.fn_938.body (meaningPost a c begin finish) c wp
  obtain ⟨b,hflow,meaning,effect⟩ := post
  subst flow
  exact ⟨b,t,body,effect.1,effect.2.1,meaning,effect⟩


#print axioms body_meaning_wp
#print axioms ir_meaning
end S6.Pilot.NumberJoint
