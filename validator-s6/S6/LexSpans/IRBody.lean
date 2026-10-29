import S6.LexSpans.IRInit
import Validator.Showcase.LexerCore.Composition
import Validator.Showcase.LexerCore.Helpers

/-!
[inferred] The existing S3 stages provide the complete root IR body on the
joint's allocated frame, without raw-entry cell numbers or output initialization.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — capture the checked return before observing the root.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare
open RootSplit
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem rank_bound (name : Name) : callRank name ≤ 4 := by
  unfold callRank
  split <;> omega

/-- The existing S3 FrameReady rank discipline has no rank above the root.
This is derived here; LexSpansEntry adds no caller-stack hypothesis. -/
theorem root_frame_callers (ready : FrameReady lexSpansFn c) : c.callers = [] := by
  cases hc : c.callers with
  | nil => rfl
  | cons caller rest =>
    have rank := ready.live.callers caller (by simp [hc])
    have upper := rank_bound caller.frame.function
    change 4 < callRank caller.frame.function at rank
    omega

theorem ir_initial_header (ready : FrameReady lexSpansFn c) (buffers : RootBuffers a c)
    (inputs : Inputs c [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]) :
    ∃ h, Path a {c with todo := [.stmt lexSpansFn.body]} h.c ∧ HeaderInv a h ∧
      h.s.base = 0 ∧ h.count = 1 ∧ h.previous = none ∧ h.s = Init.zero ∧
      h.c.state.mem = (Init.model a c.state).mem ∧
      h.c.state.initialized = (Init.model a c.state).initialized := by
  obtain ⟨t,path,live,buf,callers,reads,constants,levels,indent,todo,bytes,initialized⟩ :=
    ir_initialized c ready buffers inputs
  let h : Head := ⟨t,Init.zero,1,none⟩
  have bounded : Init.zero.Bounded a := by simp [Init.zero,LexState.Bounded]
  have tokens : TokenPrefix a t 0 := by
    refine ⟨Nat.zero_le _,?_,?_⟩ <;> intro j hj <;> omega
  have refusals : RefusalPrefix a t 0 := by
    refine ⟨by decide,?_,?_⟩
    · intro j hj; omega
    · intro i hi; omega
  have stack : IndentStack a t a.scratch 1 0 := by
    refine ⟨by decide,by decide,Nat.zero_le _,levels,indent,?_,?_,by decide⟩
    · intro i j hij hj; omega
    · change levelIndent t a.scratch 0 + 0 ≤ 0
      simp only [indent,Nat.add_zero,Nat.le_refl]
  have budget : RootBudget a Init.zero 1 := by
    refine ⟨Nat.zero_le _,by decide,?_,?_⟩
    · simp [Init.zero,pendingNewline]
    · exact ⟨by simp [Init.zero,pendingNewline],buffers.1.1.2.1⟩
  have root : RootInvariant a t Init.zero 1 :=
    ⟨buf,bounded,by decide,by decide,by decide,by decide,reads,tokens,refusals,stack,budget⟩
  have reserve : RecoveryReserve Init.zero 1 := by intro _; decide
  exact ⟨h,path,⟨root,reserve,live,callers.trans (root_frame_callers ready),constants,todo,Or.inl rfl⟩,rfl,rfl,rfl,rfl,bytes,initialized⟩

theorem ir_root_body (ready : FrameReady lexSpansFn c) (buffers : RootBuffers a c)
    (inputs : Inputs c [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]) :
    ∃ (initial finalState : LexState) (count consumed : Nat) (t : Config),
      Checked lexerS3 a lexSpansFn.body {c with todo := []} .returned
        [u64 (Observation.visibleCount finalState),u64 finalState.nref,u64 consumed] t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧ RootResources a t finalState count ∧
      consumed ≤ a.n ∧ (finalState.nref < 20 → consumed = a.n) ∧
      initial = Init.zero := by
  let helpers := helper_summaries a
  obtain ⟨h,prefix_,header,_,_,_,_,_,_⟩ := ir_initial_header ready buffers inputs
  obtain ⟨t,outer,exited⟩ := outer_assembled a
    (physical_line_step a helpers) (snapshot_step a helpers)
    (indentation_scan_step a helpers (scan_line_summary a helpers))
    (refusal_recovery_step a) (structural_success_step a helpers) h header
  obtain ⟨u,eof,finished⟩ := eof_step a helpers t exited
  obtain ⟨state,count,consumed,live,callers,resources,bound,full,consumedRead,todo⟩ := finished
  have returnInputs : Inputs u (Observation.env state consumed) := by
    intro nv member
    simp only [Observation.env,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact resources.2.2.1 _ (by simp [LexState.values])
    · exact resources.2.2.1 _ (by simp [LexState.values])
    · exact consumedRead _ (by simp)
  obtain ⟨v,checked,frame,effect,agree⟩ := CoreRules.Symbolic.exec_sound lexerS3 a returnSetup
    {u with todo := []} live.shape live.distinct (agrees_of_inputs returnInputs)
    (CoreRules.Symbolic.noLengths_sound u.frame u.state)
    (Observation.setup_exec state consumed (by have := resources.2.1.2.1; omega))
  have tail : S6.ScanLine.SafePath a u v := by
    have tail := S6.ScanLine.SafePath.of_checked checked
    simpa only [Split.restore_todo todo] using tail
  have whole := (show S6.ScanLine.SafePath a {c with todo := [.stmt lexSpansFn.body]} h.c from
    ⟨prefix_.count,prefix_.steps,prefix_.safe,prefix_.immutable⟩).trans
    ((show S6.ScanLine.SafePath a h.c t from ⟨outer.count,outer.steps,outer.safe,outer.immutable⟩).trans
      ((show S6.ScanLine.SafePath a t u from ⟨eof.count,eof.steps,eof.safe,eof.immutable⟩).trans tail))
  have accumulated := prefix_.effect.trans (outer.effect.trans eof.effect)
  have vcallers : v.callers = u.callers := by cases checked.segment <;> assumption
  have frameAll : v.frame = c.frame := frame.trans accumulated.1
  have callersAll : v.callers = c.callers := vcallers.trans accumulated.2.1
  have finalResources : RootResources a v state count := by
    obtain ⟨buf,bounded,reads,tokens,credit,refs,levels⟩ := resources
    refine ⟨RootPhysical.root_buffers_same buf frame effect.2.1 effect.2.2.1,bounded,?_,
      tokenPrefix_of_same_bytes tokens effect.2.1 effect.2.2.1,credit,?_,
      RootPhysical.indent_same levels effect.2.1 effect.2.2.1⟩
    · intro nv member
      rw [frame,effect.2.2.2.2.2 nv.1 (by
        simp [LexState.values] at member
        rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [Observation.keep])]
      exact reads nv member
    · exact RootPhysical.refusal_same refs effect.2.1 effect.2.2.1
  refine ⟨Init.zero,state,count,consumed,v,?_,frameAll,callersAll,finalResources,bound,full,rfl⟩
  cases checked.segment with
  | returned path pending scope values =>
    exact S6.ScanLine.SafePath.returned whole pending values callersAll

#print axioms ir_initial_header
#print axioms ir_root_body
end S6.LexSpans
