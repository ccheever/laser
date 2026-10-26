import S4Shape.V2.ScanMemory.ReturnBarrier

-- @ref LLP 0002.003#118-s4-the-route — retain the actual source frame below nested calls, with no caller-stack well-formedness assumption.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

inductive FrameScope (base : Frame) : Frame → List Caller → Prop where
  | root : FrameScope base base []
  | push (inside : FrameScope base frame prefix_) :
      FrameScope base callee (⟨frame,rest,dst⟩ :: prefix_)

theorem FrameScope.empty (h : FrameScope base frame []) : frame = base := by
  cases h
  rfl

theorem FrameScope.pop (h : FrameScope base frame (caller :: prefix_)) :
    FrameScope base caller.frame prefix_ := by
  cases h with
  | push inside => exact inside

def InScope (base current : Config) : Prop :=
  ∃ prefix_, current.callers = prefix_ ++ base.callers ∧
    FrameScope base.frame current.frame prefix_

theorem InScope.refl (c : Config) : InScope c c := ⟨[],rfl,.root⟩

theorem InScope.frame (inside : InScope c t) (scope : t.callers = c.callers) : t.frame = c.frame := by
  obtain ⟨prefix_,callers,frames⟩ := inside
  have length := congrArg List.length (callers.symm.trans scope)
  cases prefix_ with
  | nil => exact frames.empty
  | cons head tail => simp only [List.length_append,List.length_cons] at length; omega

theorem InScope.same (inside : InScope base c) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) : InScope base t := by
  obtain ⟨prefix_,scope,frames⟩ := inside
  exact ⟨prefix_,callers.trans scope,frame ▸ frames⟩

theorem InScope.call (inside : InScope base c)
    (prepared : prepareCall p {c with todo := tasks} dst name args = .ok t) : InScope base t := by
  obtain ⟨prefix_,scope,frames⟩ := inside
  obtain ⟨_,_,_,_,_,_,_,_,_,callers⟩ := Frames.prepareCall_preserves p _ t dst name args prepared
  refine ⟨⟨c.frame,tasks,dst⟩ :: prefix_,?_,.push frames⟩
  simp only [callers,scope,List.cons_append]

theorem InScope.returned (inside : InScope base c)
    (returned : returnValues {c with todo := tasks} vs = .ok (.next t))
    (cannotRoot : c.callers = base.callers → False) : InScope base t := by
  obtain ⟨prefix_,callers,frames⟩ := inside
  cases prefix_ with
  | nil => exact False.elim (cannotRoot callers)
  | cons head prefix_ =>
    obtain ⟨caller,older,scope,_,_,_,target,_,tail⟩ := Frames.returnValues_next _ t vs returned
    have eq : caller = head ∧ older = prefix_ ++ base.callers := by
      exact List.cons.inj (scope.symm.trans callers)
    obtain ⟨rfl,rfl⟩ := eq
    exact ⟨prefix_,tail,target ▸ frames.pop⟩

/-- The remaining suffix is essential: it prevents executing the enclosing
return while this invariant is being propagated through a nested call. -/
theorem path_in_scope (inside : InScope base c) (nonvoid : base.frame.results ≠ [])
    (path : Steps p n c t) (scope : t.callers = base.callers) : InScope base t := by
  induction path with
  | refl => exact inside
  | @cons c middle n t next path ih =>
    refine ih ?_ scope
    by_cases transfer : FrameTransfer c
    · cases Frames.sourceTransfer p c middle transfer next with
      | call dst name args site rest tasks prepared => exact inside.call prepared
      | returned es vs rest tasks evaluated returned =>
        apply inside.returned returned
        intro root
        exact ControlOrder.return_barrier tasks next path (scope.trans root.symm)
      | implicit tasks void returned =>
        apply inside.returned returned
        intro root
        have frame := inside.frame root
        exact nonvoid ((congrArg Frame.results frame).symm.trans void)
    · obtain ⟨frame,callers,_⟩ := Statements.preserves_frame transfer next
      exact inside.same frame callers

theorem segment_frame (segment : Segment p stmt c .returned vs t n)
    (nonvoid : c.frame.results ≠ []) : t.frame = c.frame := by
  have scope : t.callers = c.callers := by cases segment <;> assumption
  exact (path_in_scope (.refl {c with todo := .stmt stmt :: c.todo}) nonvoid segment.path scope).frame scope

theorem variant_frame (entries : EntryPair LaserFragment.fn_934 shapeScan visible c d)
    (runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d) : runs.variantExit.frame = d.frame := by
  apply segment_frame runs.variantRun
  rw [entries.variantReady.2.1]
  decide

#print axioms segment_frame
#print axioms variant_frame
end S4Shape.V2.ScanMemory
