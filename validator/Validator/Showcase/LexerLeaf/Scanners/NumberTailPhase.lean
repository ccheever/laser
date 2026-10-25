import Validator.Showcase.LexerLeaf.Scanners.NumberPipeline

/-!
[inferred] Every final branch proves the exact frozen NumberCounters postcondition.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — final numeric postcondition and read-only footprint.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {before c : Config}

 theorem number_tail_wp (ready : FrameReady LaserFragment.fn_938 before)
    (context : NumberContext a before numberProtected c.frame c.state c.callers)
    (input : Inputs c (finalNumberEnv begin finish s exponent order significant))
    (lengthBound : finish-begin ≤ 16777214) (digits : s.integerDigits ≤ finish-begin) (zeros : s.zeros ≤ finish-begin)
    (cmpLo : -1 ≤ s.comparison) (cmpHi : s.comparison ≤ 1)
    (expLo : -655359 ≤ exponent) (expHi : exponent ≤ 655359)
    (orderLo : -(Int.ofNat (finish-begin))-655359 ≤ order) (orderHi : order ≤ Int.ofNat (finish-begin)+655359)
    (sigBound : significant ≤ max (finish-begin) 309) :
    numberWP a numberPhase10 (numberPipeline a [numberPhase11,numberPhase12]
      (numberResultPost a before (finish-begin))) c.frame c.state c.callers := by
  have counters : ∀ (t : Config) sig, Inputs t (finalNumberEnv begin finish s exponent order sig) →
      sig ≤ max (finish-begin) 309 → NumberCounters t (finish-begin) := by
    intro t sig hin hsig
    exact number_final_counters hin lengthBound digits zeros cmpLo cmpHi expLo expHi orderLo orderHi hsig
  have finishWP : ∀ (d : Config) sig, NumberContext a before numberProtected d.frame d.state d.callers →
      Inputs d (finalNumberEnv begin finish s exponent order sig) → sig ≤ max (finish-begin) 309 →
      numberWP a numberPhase11 (numberPipeline a [numberPhase12] (numberResultPost a before (finish-begin)))
        d.frame d.state d.callers := by
    intro d sig ctx hin hsig
    refine number_atom_exec numberPhase11 (Or.inl rfl) ctx (agrees_of_inputs hin)
      (number_phase11_exec a d.state.mem begin finish s exponent order sig) _ ?_
    intro t11 ctx11 agree11
    change numberWP a numberPhase12 (numberResultPost a before (finish-begin)) t11.frame t11.state t11.callers
    obtain ⟨env12,exec12,known12⟩ := number_phase12_exec a t11.state.mem begin finish s exponent order sig cmpLo cmpHi
    refine number_atom_exec numberPhase12 (Or.inl rfl) ctx11 agree11 exec12 _ ?_
    intro t12 ctx12 agree12
    exact ⟨decide (s.comparison ≥ 0),rfl,counters t12 sig (number_known_inputs agree12 known12) hsig,
      number_context_effect ready ctx12⟩
  apply number_wp_atom _ _ (Or.inr (by intro l r h; cases h))
  intro todo
  let d : Config := ⟨c.state,c.frame,todo,c.callers⟩
  let prepBase := {d with todo := .branch numberPaddingPhaseCond numberPaddingLoop .skip :: d.todo}
  have sigSmall : significant ≤ 16777214 := by omega
  obtain ⟨env,exec,known,cond⟩ := number_padding_admit_exec a d.state.mem begin finish s exponent order significant sigSmall cmpLo cmpHi
  obtain ⟨middle,hprep,frame,effect,agree,_⟩ := number_exec_sound prepBase context.facts.source context.facts.pool context.facts.live
    context.facts.shape context.facts.distinct (agrees_of_inputs input) exec
  have midContext := context.next (c := prepBase) frame (checked_callers hprep) effect
  have midInput : Inputs middle (finalNumberEnv begin finish s exponent order significant) := number_known_inputs agree known
  have test : evalBool middle.frame middle.state numberPaddingPhaseCond = .ok (decide (s.comparison = 0 ∧ significant < 309)) := by
    unfold evalBool
    rw [eval_sound agree (source_lengths midContext.facts.source) _ _ cond]
    rfl
  by_cases more : s.comparison = 0 ∧ significant < 309
  · obtain ⟨flow,t,hloop,frameLoop,effectLoop,post⟩ := number_padding_loop a begin finish s exponent order significant
      {middle with todo := d.todo} significant ⟨midContext.facts,midInput,Nat.le_refl _,by omega⟩
    have weak : AllocReadEffect numberProtected middle.frame middle.state t.state := number_effect_protect effectLoop (by
      intro name hn; simp only [numberPaddingProtected,List.mem_append]; exact Or.inl hn)
    have lastContext := midContext.next (c := {middle with todo := d.todo}) frameLoop (checked_callers hloop) weak
    refine ⟨flow,t,?_,?_⟩
    · rw [number_padding_phase]
      exact checked_ite (b := true) numberPaddingPhaseCond hprep (by simpa [more] using test) hloop
    · rcases post with ⟨rfl,hinv⟩|⟨vs,rfl,hret⟩
      · exact finishWP t 309 lastContext hinv.2.1 (by omega)
      · obtain ⟨rfl,sig,hinv⟩ := hret
        change numberResultPost a before (finish-begin) (.returned [.bool false]) t.frame t.state t.callers
        exact ⟨false,rfl,counters t sig hinv.2.1 (by have := hinv.2.2.2; omega),number_context_effect ready lastContext⟩
  · let t := {middle with todo := d.todo}
    refine ⟨.normal,t,?_,finishWP t significant midContext midInput sigBound⟩
    rw [number_padding_phase]
    exact checked_ite (b := false) numberPaddingPhaseCond hprep (by simpa [more] using test) (checked_skip lexerS3 a t)

#print axioms number_tail_wp
end Validator.Showcase.FragmentV1.Lexer.Scanners
