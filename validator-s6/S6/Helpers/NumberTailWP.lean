import S6.Helpers.NumberHistoryWP

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact Boolean results of padding and the final comparison.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {before c : Config}

def tailAnswer (s : Mantissa) (significant : Nat) : Bool :=
  if s.comparison = 0 ∧ significant < 309 then false else decide (s.comparison ≥ 0)

theorem tail_exact_wp (context : NumberContext a before numberProtected c.frame c.state c.callers)
    (input : Inputs c (finalNumberEnv begin finish s exponent order significant))
    (sigSmall : significant ≤ 16777214) (cmpLo : -1 ≤ s.comparison) (cmpHi : s.comparison ≤ 1)
    (post : NumericPost)
    (continue_ : ∀ t : Config, NumberContext a before numberProtected t.frame t.state t.callers →
      post (.returned [.bool (tailAnswer s significant)]) t.frame t.state t.callers) :
    numberWP a numberPhase10 (numberPipeline a [numberPhase11,numberPhase12] post) c.frame c.state c.callers := by
  have finishWP (d : Config) (ctx : NumberContext a before numberProtected d.frame d.state d.callers)
      (hin : Inputs d (finalNumberEnv begin finish s exponent order significant))
      (no : ¬(s.comparison = 0 ∧ significant < 309)) :
      numberWP a numberPhase11 (numberPipeline a [numberPhase12] post) d.frame d.state d.callers := by
    refine number_atom_exec numberPhase11 (Or.inl rfl) ctx (agrees_of_inputs hin)
      (number_phase11_exec a d.state.mem begin finish s exponent order significant) _ ?_
    intro t11 ctx11 agree11
    change numberWP a numberPhase12 post t11.frame t11.state t11.callers
    obtain ⟨env12,exec12,known12⟩ := number_phase12_exec a t11.state.mem begin finish s exponent order significant cmpLo cmpHi
    refine number_atom_exec numberPhase12 (Or.inl rfl) ctx11 agree11 exec12 _ ?_
    intro t12 ctx12 agree12
    simpa only [tailAnswer,no,ite_false] using continue_ t12 ctx12
  apply number_wp_atom _ _ (Or.inr (by intro l r h;cases h))
  intro todo
  let d : Config := ⟨c.state,c.frame,todo,c.callers⟩
  let prepBase := {d with todo := .branch numberPaddingPhaseCond numberPaddingLoop .skip :: d.todo}
  obtain ⟨env,exec,known,cond⟩ := number_padding_admit_exec a d.state.mem begin finish s exponent order significant sigSmall cmpLo cmpHi
  obtain ⟨middle,hprep,frame,effect,agree,_⟩ := number_exec_sound prepBase context.facts.source context.facts.pool context.facts.live
    context.facts.shape context.facts.distinct (agrees_of_inputs input) exec
  have midContext := context.next (c := prepBase) frame (checked_callers hprep) effect
  have midInput := number_known_inputs agree known
  have test : evalBool middle.frame middle.state numberPaddingPhaseCond = .ok (decide (s.comparison = 0 ∧ significant < 309)) := by
    unfold evalBool
    rw [eval_sound agree (source_lengths midContext.facts.source) _ _ cond]
    rfl
  by_cases more : s.comparison = 0 ∧ significant < 309
  · obtain ⟨t,hloop,frameLoop,effectLoop,result,inv⟩ := padding_returns_false a begin finish s exponent order significant
      {middle with todo := d.todo} significant ⟨midContext.facts,midInput,Nat.le_refl _,by omega⟩ more.2
    have weak : AllocReadEffect numberProtected middle.frame middle.state t.state := number_effect_protect effectLoop (by
      intro name hn;simp only [numberPaddingProtected,List.mem_append];exact Or.inl hn)
    have lastContext := midContext.next (c := {middle with todo := d.todo}) frameLoop (checked_callers hloop) weak
    refine ⟨.returned [.bool false],t,?_,?_⟩
    · rw [number_padding_phase]
      exact checked_ite (b := true) numberPaddingPhaseCond hprep (by simpa [more] using test) hloop
    · simpa only [numberPipeline,numberThen,List.foldr,tailAnswer,more,and_self,ite_true] using continue_ t lastContext
  · let t := {middle with todo := d.todo}
    refine ⟨.normal,t,?_,finishWP t midContext midInput more⟩
    rw [number_padding_phase]
    exact checked_ite (b := false) numberPaddingPhaseCond hprep (by simpa [more] using test) (checked_skip lexerS3 a t)

#print axioms tail_exact_wp
end S6.Pilot.NumberJoint
