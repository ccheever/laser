import S4Shape.V2.Prep.AtEntry

-- @ref LLP 0002.003#118-s4-the-route — transport a source task invariant through the distinguished original activation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false

structure ScopeInvariant (frame : Frame) (suffix : List Task) (valid : List Task → Prop) (c : Config) : Prop where
  current : c.frame = frame → ∃ active, c.todo = active ++ suffix ∧ valid active
  suspended : ∀ saved ∈ c.callers, saved.frame = frame →
    ∃ active, saved.rest = active ++ suffix ∧ valid active

theorem ScopeInvariant.next (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (discipline : ScopeInvariant frame suffix valid c)
    (nonempty : ∀ tasks, valid tasks → tasks ≠ [])
    (callTail : ∀ dst name args site tail, valid (.stmt (.call dst name args site) :: tail) → valid tail)
    (ordinaryStep : ∀ before after active, valid active → before.todo = active ++ suffix →
      ¬ FrameTransfer before → step p before = .next after → ∃ after_, after.todo = after_ ++ suffix ∧ valid after_)
    (next : step p c = .next t) :
    ScopeInvariant frame suffix valid t := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest todo prepared =>
      obtain ⟨_,_,_,fn,_,_,_,_,_,callers⟩ := Frames.prepareCall_preserves p {c with todo := rest} t dst name args prepared
      have absent := old.not_prepared (c := {c with todo := rest}) bound prepared
      refine ⟨fun equal => False.elim (absent equal),?_⟩
      intro saved member same
      rw [callers] at member
      rcases List.mem_cons.mp member with rfl | member
      · obtain ⟨active,todoEq,tasks⟩ := discipline.current same
        cases active with
        | nil => exact False.elim (nonempty _ tasks rfl)
        | cons task tail =>
          have heads := List.cons.inj (todoEq.symm.trans todo)
          rw [heads.1] at tasks
          exact ⟨tail,heads.2.symm,callTail _ _ _ _ _ tasks⟩
      · exact discipline.suspended saved member same
    | returned es values rest todo evaluated returned | implicit todo void returned =>
      all_goals obtain ⟨saved,older,scope,_,_,_,frameEq,todoEq,callersEq⟩ := Frames.returnValues_next _ t _ returned
      all_goals refine ⟨?_,?_⟩
      all_goals try {intro same; rw [frameEq] at same; rw [todoEq]; exact discipline.suspended saved (by rw [scope]; simp) same}
      all_goals intro saved' member same
      all_goals apply discipline.suspended saved' _ same
      all_goals rw [scope]
      all_goals rw [callersEq] at member
      all_goals exact List.mem_cons_of_mem _ member
  · obtain ⟨frameEq,callersEq,_⟩ := Statements.preserves_frame transfer next
    refine ⟨?_,?_⟩
    · intro same
      obtain ⟨active,todo,tasks⟩ := discipline.current (frameEq.symm.trans same)
      exact ordinaryStep c t active tasks todo transfer next
    · intro saved member same
      exact discipline.suspended saved (by simpa only [callersEq] using member) same

theorem ScopeInvariant.steps (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (discipline : ScopeInvariant frame suffix valid c)
    (nonempty : ∀ tasks, valid tasks → tasks ≠ [])
    (callTail : ∀ dst name args site tail, valid (.stmt (.call dst name args site) :: tail) → valid tail)
    (ordinaryStep : ∀ before after active, valid active → before.todo = active ++ suffix →
      ¬ FrameTransfer before → step p before = .next after → ∃ after_, after.todo = after_ ++ suffix ∧ valid after_)
    (path : Steps p count c t) :
    ScopeInvariant frame suffix valid t := by
  induction path with
  | refl => exact discipline
  | cons first tail ih => exact ih (Nat.le_trans bound (step_nextCell_mono first)) (discipline.next old bound nonempty callTail ordinaryStep first)

end S4Shape.Callee
