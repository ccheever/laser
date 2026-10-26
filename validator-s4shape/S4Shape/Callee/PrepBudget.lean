import S4Shape.Callee.PrepScope
import S4Shape.Callee.Vendor

/-!
[inferred] Derive the missing vendor/scan call-cut bound from the actual local
return. Once that activation returns, freshness prevents recreating its saved
frame. A callee segment still holding that frame cannot extend past the return.
-- @ref LLP 0002.003#118-s4-the-route — bound frozen call cuts at the existing scope-local return.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

theorem invocation_callers_exclude (i : Invocation q fn fn P) :
    ∀ caller ∈ i.frozen.callers, caller.frame ≠ i.frozen.frame := by
  intro caller member same
  have rank := i.entries.frozenReady.2.2.2.2.2.2.2.2.2 caller member
  rw [same,i.entries.frozenReady.1] at rank
  omega

theorem localStop_next_absent (i : Invocation q fn fn P) (stopped : LocalStop i boundary)
    (next : step lexerS3 boundary = .next after) : FrameAbsent i.frozen.frame after := by
  obtain ⟨frame,callers,es,rest,pending⟩ := stopped
  have exclude : ∀ caller ∈ boundary.callers, caller.frame ≠ i.frozen.frame := by
    rw [callers]
    exact invocation_callers_exclude i
  have transfer : FrameTransfer boundary := by simp only [FrameTransfer,pending]
  cases Frames.sourceTransfer lexerS3 boundary after transfer next with
  | call dst name args site tail todo prepared =>
    rw [pending] at todo
    cases (List.cons.inj todo).1
  | implicit todo void returned => simp only [pending,List.cons_ne_nil] at todo
  | returned expressions values tail todo evaluated returned =>
    obtain ⟨caller,older,scope,_,_,_,frameEq,_,callersEq⟩ := Frames.returnValues_next _ after values returned
    refine ⟨?_,?_⟩
    · rw [frameEq]
      exact exclude caller (by rw [scope]; simp)
    · intro olderCaller member
      apply exclude olderCaller
      rw [scope]
      rw [callersEq] at member
      exact List.mem_cons_of_mem _ member

/-- The callee segment may have any step count. Its retained suspended caller
and the allocation counter suffice; no whole-call budget is assumed. -/
theorem call_bound_of_localStop
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (setup : PreparedPair q fn vn Q c d)
    (path : Steps lexerS3 budget c boundary) (stopped : LocalStop i boundary)
    (segment : Segment lexerS3 fn.body setup.entry.frozen .returned vs t n) : n+2 ≤ budget := by
  have segmentPath : Steps lexerS3 n
      {setup.entry.frozen with todo := [.stmt fn.body]} t := by
    simpa only [setup.frozen.empty] using segment.path
  have whole : Steps lexerS3 (n+1) c t := by
    simpa only [Nat.add_comm] using (Steps.single setup.frozen.step).trans segmentPath
  have scope : t.callers = setup.entry.frozen.callers := by cases segment; assumption
  obtain ⟨_,_,_,actual,_,_,_,_,_,callers⟩ := Frames.prepareCall_preserves lexerS3
    {c with todo := setup.frozen.rest} {setup.entry.frozen with todo := [.stmt fn.body]}
    setup.frozen.destinations setup.frozen.name setup.frozen.arguments setup.frozen.prepared
  have held : ∃ suspended ∈ t.callers, suspended.frame = i.frozen.frame := by
    rw [scope,callers]
    exact ⟨⟨c.frame,setup.frozen.rest,setup.frozen.destinations⟩,by simp,paired.frozenEffect.1⟩
  by_cases bounded : n+2 ≤ budget
  · exact bounded
  apply False.elim
  have bound : budget ≤ n+1 := by omega
  have suffix := cancel_prefix path whole bound
  have counter : i.frozen.state.nextCell ≤ boundary.state.nextCell :=
    Nat.le_trans paired.frozenEffect.2.2.1 (steps_nextCell_mono path)
  generalize remainingCount : n+1-budget = remaining at suffix
  cases suffix with
  | refl =>
    obtain ⟨suspended,member,same⟩ := held
    exact invocation_callers_exclude i suspended (by simpa only [stopped.2.1] using member) same
  | cons first rest =>
    have absent := frameAbsent_steps old (Nat.le_trans counter (step_nextCell_mono first))
      (localStop_next_absent i stopped first) rest
    obtain ⟨suspended,member,same⟩ := held
    exact absent.2 suspended member same

theorem next_of_steps_positive (positive : 0 < n) (path : Steps p n c t) :
    ∃ next, step p c = .next next := by
  cases path with
  | refl => omega
  | cons first rest => exact ⟨_,first⟩

theorem pending_return_of_next (pending : PendingReturn vs t)
    (nonempty : t.callers ≠ []) (next : step p t = .next resumed) :
    returnValues t vs = .ok (.next resumed) := by
  obtain ⟨es,rest,todo,evaluated⟩ := pending
  have performed : perform p t = .ok (.next resumed) := by
    unfold step at next
    cases found : perform p t <;> simp_all
  simp only [perform,todo,performStmt,evaluated,Bind.bind,Except.bind] at performed
  cases callers : t.callers with
  | nil => exact False.elim (nonempty callers)
  | cons caller older => simpa only [returnValues,callers] using performed

/-- The successful enclosing frozen suffix checks the callee's actual return.
This removes source return success as a separate resumption premise. -/
theorem frozen_return_of_localStop
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (setup : PreparedPair q fn vn Q c d)
    (path : Steps lexerS3 budget c boundary) (stopped : LocalStop i boundary)
    (segment : Segment lexerS3 fn.body setup.entry.frozen .returned vs t n) :
    ∃ resumed, returnValues t vs = .ok (.next resumed) := by
  have bound := call_bound_of_localStop i paired old setup path stopped segment
  have bodyPath : Steps lexerS3 n {setup.entry.frozen with todo := [.stmt fn.body]} t := by
    simpa only [setup.frozen.empty] using segment.path
  have prefix_ : Steps lexerS3 (n+1) c t := by
    simpa only [Nat.add_comm] using (Steps.single setup.frozen.step).trans bodyPath
  have suffix := cancel_prefix prefix_ path (by omega)
  obtain ⟨resumed,next⟩ := next_of_steps_positive (by omega) suffix
  have scope : t.callers = setup.entry.frozen.callers := by cases segment; assumption
  obtain ⟨_,_,_,actual,_,_,_,_,_,callers⟩ := Frames.prepareCall_preserves lexerS3
    {c with todo := setup.frozen.rest} {setup.entry.frozen with todo := [.stmt fn.body]}
    setup.frozen.destinations setup.frozen.name setup.frozen.arguments setup.frozen.prepared
  have nonempty : t.callers ≠ [] := by rw [scope,callers]; simp
  apply Exists.intro resumed
  apply pending_return_of_next _ nonempty next
  cases segment with
  | returned _ pending _ evaluated => exact ⟨_,_,pending,evaluated⟩

theorem vendor_oldActivation (ready : FrameReady LaserFragment.fn_949 c) :
    OldActivation lexerS3 c.frame c.state.nextCell := by
  obtain ⟨b,binding,decl⟩ := Hoare.CoreRules.binding_of_decl ready.2.2.1
    (show LaserFragment.fn_949.locals.find? (·.name == "start@3890") =
      some ⟨"start@3890",.int .w64 .unsigned .size,"start@3890"⟩ from rfl)
  refine ⟨LaserFragment.fn_949,?_,b,Hoare.CoreRules.binding_member binding,?_,
    (ready.2.2.2.2.1 b (Hoare.CoreRules.binding_member binding)).1⟩
  · rw [ready.1]
    rfl
  · simp only [Frames.owns,decl]
    decide +kernel

theorem scan_oldActivation (ready : FrameReady LaserFragment.fn_934 c) :
    OldActivation lexerS3 c.frame c.state.nextCell := by
  obtain ⟨b,binding,decl⟩ := Hoare.CoreRules.binding_of_decl ready.2.2.1
    (show LaserFragment.fn_934.locals.find? (·.name == "end@1289") =
      some ⟨"end@1289",.int .w64 .unsigned .size,"end@1289"⟩ from rfl)
  refine ⟨LaserFragment.fn_934,?_,b,Hoare.CoreRules.binding_member binding,?_,
    (ready.2.2.2.2.1 b (Hoare.CoreRules.binding_member binding)).1⟩
  · rw [ready.1]
    rfl
  · simp only [Frames.owns,decl]
    decide +kernel

theorem root_oldActivation (ready : FrameReady LaserFragment.fn_935 c) :
    OldActivation lexerS3 c.frame c.state.nextCell := by
  obtain ⟨b,binding,decl⟩ := Hoare.CoreRules.binding_of_decl ready.2.2.1
    (show LaserFragment.fn_935.locals.find? (·.name == "n@4773") =
      some ⟨"n@4773",.int .w64 .unsigned .size,"n@4773"⟩ from rfl)
  refine ⟨LaserFragment.fn_935,?_,b,Hoare.CoreRules.binding_member binding,?_,
    (ready.2.2.2.2.1 b (Hoare.CoreRules.binding_member binding)).1⟩
  · rw [ready.1]
    rfl
  · simp only [Frames.owns,decl]
    decide +kernel

theorem resumeAligned_of_localStop
    {parentWrites : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync parentWrites parentMutable i c d)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (setup : PreparedPair q fn vn Q c d)
    (path : Steps lexerS3 budget c boundary) (stopped : LocalStop i boundary)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (resume : ResumeData setup writes mutable R) : ResumeAligned setup writes mutable R budget := by
  intro vs t u n k frozen variant exit_
  obtain ⟨resumedF,resumedV,returnedF,returnedV,related⟩ := resume vs t u n k frozen variant exit_
  exact ⟨resumedF,resumedV,returnedF,returnedV,related,
    call_bound_of_localStop i paired old setup path stopped frozen⟩

#print axioms call_bound_of_localStop
#print axioms frozen_return_of_localStop
#print axioms vendor_oldActivation
#print axioms scan_oldActivation
#print axioms root_oldActivation
#print axioms resumeAligned_of_localStop
end S4Shape.Callee
