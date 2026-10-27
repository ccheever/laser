import S6.Helpers.NumberHistoryWP

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact numeric histories survive arbitrary enclosing IR continuations.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {before c : Config}

 theorem exponent_phase_history_wp (shape : NumberShape a before.state.mem begin finish marker expStart) (hf : finish ≤ a.n)
    (context : NumberContext a before numberProtected c.frame c.state c.callers)
    (input : Inputs c (numberRawExponentEnv begin finish s)) (spos : s.pos = marker) (post : NumericPost)
    (continue_ : ∀ (t : Config) (negative : Bool) (exponent : Nat), NumberContext a before numberProtected t.frame t.state t.callers →
      Inputs t (numberSignedEnv begin finish s negative (if negative then -(exponent : Int) else exponent)) →
      negative = numberNegative a before.state.mem (marker+1) → exponent ≤ 655359 →
      ExponentTrace a before.state.mem finish (expStart,0) (finish,exponent) →
      post .normal t.frame t.state t.callers) : numberWP a numberPhase6 post c.frame c.state c.callers := by
  apply number_wp_atom _ _ (Or.inr (by intro l r h; cases h))
  intro todo
  let d : Config := ⟨c.state,c.frame,todo,c.callers⟩
  let prepBase := {d with todo := .branch numberExpPhaseCond numberExponentCode .skip :: d.todo}
  obtain ⟨env,exec,known,lhs,rhs⟩ := number_exp_prep_exec a d.state.mem begin finish s
  obtain ⟨middle,hprep,frame,effect,agree,_⟩ := number_exec_sound prepBase context.facts.source context.facts.pool context.facts.live
    context.facts.shape context.facts.distinct (agrees_of_inputs input) exec
  have middleContext := context.next (c := prepBase) frame (checked_callers hprep) effect
  have hn : a.n ≤ 16777214 := context.facts.source.1.1.1
  have hmarker : marker < finish := shape.marker_lt
  have test : evalBool middle.frame middle.state numberExpPhaseCond = .ok true := by
    unfold evalBool
    simp only [numberExpPhaseCond,Validator.Showcase.FragmentV1.eval,agree _ _ lhs,agree _ _ rhs,Bind.bind,Except.bind]
    simp (disch := omega) [unsigned_lt,u64,Value.asBool,BitVec.toNat_ofNat,Nat.mod_eq_of_lt,Width.bits,Pure.pure,Except.pure,spos,hmarker]
  have branchWP : numberWP a numberExponentCode post middle.frame middle.state middle.callers := by
    rw [number_exponent_pipeline]
    have hfirst : s.pos+1 < finish := by
      rcases shape.sign with ⟨he,_,_⟩|⟨he,_⟩ <;> have h := shape.exp_lt <;> omega
    obtain ⟨env0,exec0,known0⟩ := number_exp_prefix0 a before.state.mem begin finish s hn hfirst hf
    refine number_atom_exec (c := middle) numberExpPhase0 (Or.inl rfl) middleContext
      (agrees_of_inputs (number_known_inputs agree known)) (by simpa only [middleContext.effect.memory] using exec0) _ ?_
    intro t0 context0 agree0
    change numberWP a numberExpPhase1 _ t0.frame t0.state t0.callers
    obtain ⟨env1,exec1,known1⟩ := number_exp_prefix1 a before.state.mem begin finish s
    refine number_atom_exec (c := t0) numberExpPhase1 (Or.inl rfl) context0
      (agrees_of_inputs (number_known_inputs agree0 known0)) (by simpa only [context0.effect.memory] using exec1) _ ?_
    intro t1 context1 agree1
    change numberWP a numberExpPhase2 _ t1.frame t1.state t1.callers
    obtain ⟨env2,exec2,known2⟩ := number_exp_prefix2 a before.state.mem begin finish s hn hfirst hf
    refine number_atom_exec (c := t1) numberExpPhase2 (Or.inl rfl) context1
      (agrees_of_inputs (number_known_inputs agree1 known1)) (by simpa only [context1.effect.memory] using exec2) _ ?_
    intro t2 context2 agree2
    change numberWP a numberExpPhase3 _ t2.frame t2.state t2.callers
    have signStart : numberAfterSign a before.state.mem (s.pos+1) = expStart := by rw [spos]; exact number_after_sign shape
    rw [signStart] at known2
    refine exponent_history_wp shape hf context2 (number_known_inputs agree2 known2) _ ?_
    intro t3 exponent context3 input3 bound3 history
    change numberWP a numberExpPhase4 _ t3.frame t3.state t3.callers
    obtain ⟨env4,exec4,known4⟩ := number_sign_exec a before.state.mem begin finish exponent s
      (numberNegative a before.state.mem (s.pos+1)) bound3
    refine number_atom_exec (c := t3) numberExpPhase4 (Or.inl rfl) context3 (agrees_of_inputs input3)
      (by simpa only [context3.effect.memory] using exec4) _ ?_
    intro t4 context4 agree4
    have bounds := exponent_signed_bound (exponent : Int) (by omega) (by omega) (numberNegative a before.state.mem (s.pos+1))
    exact continue_ t4 _ _ context4 (number_known_inputs agree4 known4) (by rw [spos]) bound3 history
  obtain ⟨flow,t,hbranch,hpost⟩ := number_wp_sound numberExponentCode post {middle with todo := d.todo} branchWP
  refine ⟨flow,t,?_,hpost⟩
  rw [number_exponent_phase]
  exact checked_ite numberExpPhaseCond hprep test hbranch


#print axioms exponent_phase_history_wp
end S6.Pilot.NumberJoint
