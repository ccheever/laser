import S4Shape.V2.Prep.RootCoverage

-- @ref LLP 0002.003#118-s4-the-route — the original root activation stays at the bottom of the real call stack, so a same-frame source cut has no callers.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def RootBottom (frame : Frame) (c : Config) : Prop :=
  (c.frame = frame → c.callers = []) ∧
    c.callers.Pairwise (fun earlier _ => earlier.frame ≠ frame)

theorem RootBottom.next (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (bottom : RootBottom frame c) (next : step p c = .next d) : RootBottom frame d := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c d transfer next with
    | call dst name args site rest todo prepared =>
      obtain ⟨_,_,_,fn,_,_,_,_,_,callers⟩ := Frames.prepareCall_preserves p {c with todo := rest} _ dst name args prepared
      have absent := old.not_prepared (c := {c with todo := rest}) bound prepared
      refine ⟨fun equal => False.elim (absent equal),?_⟩
      rw [callers,List.pairwise_cons]
      refine ⟨?_,bottom.2⟩
      intro saved member same
      have empty := bottom.1 same
      rw [empty] at member
      contradiction
    | returned es values rest todo evaluated returned | implicit todo void returned =>
      all_goals obtain ⟨saved,older,scope,_,_,_,frameEq,_,callersEq⟩ := Frames.returnValues_next _ d _ returned
      all_goals change c.callers = saved :: older at scope
      all_goals have parts := bottom.2
      all_goals rw [scope,List.pairwise_cons] at parts
      all_goals refine ⟨?_,by simpa only [callersEq] using parts.2⟩
      all_goals intro same
      all_goals rw [callersEq]
      all_goals apply List.eq_nil_iff_forall_not_mem.mpr
      all_goals intro caller member
      all_goals exact parts.1 caller member (frameEq.symm.trans same)
  · obtain ⟨frameEq,callersEq,_⟩ := Statements.preserves_frame transfer next
    exact ⟨fun same => callersEq.trans (bottom.1 (frameEq.symm.trans same)),by simpa only [callersEq] using bottom.2⟩

theorem RootBottom.steps (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (bottom : RootBottom frame c) (path : Steps p n c d) : RootBottom frame d := by
  induction path with
  | refl => exact bottom
  | cons first tail ih => exact ih (Nat.le_trans bound (step_nextCell_mono first)) (bottom.next old bound first)

theorem root_source_callers (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame) : c.callers = [] := by
  have empty : entry.callers = [] := by
    obtain ⟨_,m,contract,started⟩ := pre
    rw [RootSplit.Init.entry_config started]
    rfl
  have initial : RootBottom entry.frame {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} := by
    constructor <;> simp [empty]
  exact (RootBottom.steps (c := {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo})
    (root_oldActivation (root_pre_ready pre)) (Nat.le_refl _) initial reached).1 same

#print axioms root_source_callers
end S4Shape.Callee
