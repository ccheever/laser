import Validator.Showcase.LexerCore.RootObservation.Code
import Validator.Showcase.LexerCore.Rules.LocalRestrict

/-!
[inferred] Owned prefix: RootObservation/. Actual result setup/return and observeChecked, including empty input.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — independent root composition stage.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit
open Hoare Hoare.CoreRules
set_option maxRecDepth 8192

private theorem resources_of_local (resources : RootResources a c s count)
    (frame : t.frame = c.frame)
    (effect : LocalEffect c.frame Observation.keep c.state t.state) :
    RootResources a t s count := by
  rcases resources with ⟨buffers,bounded,inputs,tokens,credit,refs,levels⟩
  refine ⟨⟨context_of_same_bytes buffers.1 frame effect.2.1 effect.2.2.1,
    frame ▸ buffers.2⟩,bounded,?_,
    tokenPrefix_of_same_bytes tokens effect.2.1 effect.2.2.1,credit,?_,?_⟩
  · intro nv member
    rw [frame,effect.2.2.2.2.2 nv.1 (by
      simp [LexState.values] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
        simp [Observation.keep])]
    exact inputs nv member
  · simpa only [RefusalPrefix,Initialized,effect.2.1,effect.2.2.1] using refs
  · have eq : levelIndent t a.scratch = levelIndent c a.scratch := by
      funext i; simp only [levelIndent,effect.2.1]
    simpa only [IndentStack,LevelPrefix,Initialized,eq,effect.2.2.1] using levels

private theorem checked_visible (resources : RootResources a c s count)
    (bound : consumed ≤ a.n) :
    observeChecked a c.state.mem c.state.initialized (Observation.visibleCount s) s.nref consumed =
      some (observe a c.state.mem (Observation.visibleCount s) s.nref consumed) := by
  rcases resources with ⟨_,bounded,_,tokens,_,refs,_⟩
  have capacity : Observation.visibleCount s ≤ a.tokenCapacity := by
    unfold Observation.visibleCount
    split
    · exact tokens.1
    · exact Nat.zero_le _
  have initialized : observedInitialized a c.state.initialized (Observation.visibleCount s) s.nref = true := by
    unfold observedInitialized Observation.visibleCount
    by_cases zero : s.nref = 0
    · simp only [zero,↓reduceIte]
      apply List.all_eq_true.mpr
      intro i member
      have hi := List.mem_range.mp member
      simpa using tokens.2.1 i hi
    · simp only [zero,↓reduceIte]
      apply List.all_eq_true.mpr
      intro i member
      have hi := List.mem_range.mp member
      simpa using refs.2.1 i hi
  simp [observeChecked,capacity,bounded.2.1,bound,initialized]

theorem checked_observation_step (a : EntryInput) :
    ObservationCorrect a := by
  intro before c ready accumulated
  obtain ⟨s,count,consumed,live,callers,resources,bound,full,consumedRead,todo⟩ := ready
  have inputs : Inputs c (Observation.env s consumed) := by
    intro nv member
    simp only [Observation.env,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact resources.2.2.1 _ (by simp [LexState.values])
    · exact resources.2.2.1 _ (by simp [LexState.values])
    · exact consumedRead _ (by simp)
  obtain ⟨t,checked,frame,localEffect,agree⟩ := Symbolic.exec_sound lexerS3 a returnSetup
    { c with todo := [] } live.shape live.distinct (agrees_of_inputs inputs)
    (Symbolic.noLengths_sound c.frame c.state)
    (Observation.setup_exec s consumed (by have := resources.2.1.2.1; omega))
  have tcallers : t.callers = c.callers := by cases checked.segment <;> assumption
  have finalResources : RootResources a t s count := resources_of_local resources frame localEffect
  have effect : Effect LaserFragment.fn_935 c t (rootWrites a) :=
    (effect_of_local live frame tcallers (localEffect.restrict (by
      intro name member
      simp [LaserFragment.fn_935,paramNames] at member
      rcases member with rfl | rfl <;> simp [Observation.keep]))).weaken
        (fun _ impossible => impossible.elim)
  have pathToReturn : Steps lexerS3 checked.count c t := by
    have eq : { c with todo := [.stmt returnSetup] } = c := Split.restore_todo todo
    simpa only [eq] using checked.segment.path
  have safe : AccessSafe lexerS3 a checked.count c := by
    have eq : { c with todo := [.stmt returnSetup] } = c := Split.restore_todo todo
    simpa only [eq] using checked.safe
  cases segment : checked.segment with
  | returned path pending scope values =>
    rename_i rest es
    let final := { t with todo := rest }
    let vs := [u64 (Observation.visibleCount s),u64 s.nref,u64 consumed]
    have returned : returnValues final vs = .ok (.halt (.returned vs) final) := by
      have results : t.frame.results = LaserFragment.fn_935.results := frame ▸ live.results
      simp [returnValues,final,vs,results,tcallers,callers,LaserFragment.fn_935,Ty.accepts,u64,BEq.beq,instBEqWidth.beq,Pure.pure,Except.pure]
    have halt : step lexerS3 t = .halt (.returned vs) final := by
      have ht := step_return lexerS3 final es vs (.halt (.returned vs) final) values returned
      have eq : { final with todo := .stmt (.ret es) :: final.todo } = t := Split.restore_todo pending
      simpa only [eq] using ht
    refine ⟨checked.count+1,⟨.returned vs,final⟩,?_,?_,?_,checked.immutable⟩
    · rw [pathToReturn.run_eq 1,run,halt]
    · change RootReturned a before vs final
      refine ⟨s,count,Observation.visibleCount s,consumed,finalResources,rfl,rfl,?_,bound,full,
        checked_visible finalResources bound,accumulated.trans effect⟩
      unfold Observation.visibleCount
      split
      · have credit := finalResources.2.2.2.2.1.1; omega
      · omega
    · apply access_safe_append pathToReturn safe
      simp only [AccessSafe,halt]
      exact Or.inl rfl

#print axioms checked_observation_step

end Validator.Showcase.FragmentV1.Lexer.RootSplit
