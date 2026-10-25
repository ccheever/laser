import Validator.Showcase.LexerLeaf.Scanners.NumberMantissaPhase

/-!
[inferred] The frozen number_overflows body completes from every unchanged contract-valid input.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — universal numeric helper summary and checked guards.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {c : Config}

theorem number_body_wp (shape : NumberShape a c.state.mem begin finish marker expStart)
    (hf : finish ≤ a.n) (ready : FrameReady LaserFragment.fn_938 c)
    (context : NumberContext a c numberMantissaProtected c.frame c.state c.callers)
    (input : Inputs c (numberParamEnv begin finish)) :
    numberWP a LaserFragment.fn_938.body (numberResultPost a c (finish-begin)) c.frame c.state c.callers := by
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
  refine number_mantissa_wp shape hf context2 (number_known_inputs agree2 (number_initial_known begin finish))
    initialBound _ ?_
  intro t3 result context3 input3 bound3 endPos
  exact number_after_mantissa_wp shape hf ready context3 input3 bound3 endPos

theorem number_overflows (a : EntryInput) : number_overflows_contract a := by
  intro before begin finish fn hfn
  have lookup : lexerS3.function "number_overflows" = .ok LaserFragment.fn_938 := rfl
  rw [lookup] at hfn
  cases hfn
  apply Checked.triple
  intro c hc
  rcases hc with ⟨_,⟨rfl,ready⟩,source,pool,slice,inputs⟩
  have live : Live c := by
    refine ⟨fun b hb => (ready.2.2.2.2.1 b hb).1,ready.2.2.2.2.2.2.2.2.1,?_,?_⟩
    · rw [ready.1]; decide
    · intro caller hc
      exact Nat.lt_trans (by decide) (ready.2.2.2.2.2.2.2.2.2 caller hc)
  have context : NumberContext a c numberMantissaProtected c.frame c.state c.callers :=
    ⟨⟨source,pool,live,ready.2.2.1,ready.2.2.2.1⟩,rfl,rfl,AllocReadEffect.refl _ _ _⟩
  obtain ⟨marker,expStart,shape⟩ := number_slice_shape slice
  have wp := number_body_wp shape slice.2.1 ready context inputs
  obtain ⟨flow,t,body,post⟩ := number_wp_sound LaserFragment.fn_938.body (numberResultPost a c (finish-begin)) c wp
  obtain ⟨b,hflow,counters,effect⟩ := post
  subst flow
  exact ⟨.returned,[.bool b],t,body,⟨b,rfl⟩,counters,effect⟩

#print axioms number_body_wp
#print axioms number_overflows
end Validator.Showcase.FragmentV1.Lexer.Scanners
