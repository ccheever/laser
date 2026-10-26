import S4Shape.V2.Prep.RootFlowTails

-- @ref LLP 0002.003#118-s4-the-route — after a selected call, preserve a finite call policy through real break and continue edges.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768

theorem root_flowAfterTarget_call
    (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (discipline : ScopeInvariant frame suffix (RootFlowCallTails target future) c)
    (same : c.frame = frame) (exclude : ∀ saved ∈ c.callers, saved.frame ≠ frame)
    (pending : c.todo = .stmt (.call dst name args site) :: rest)
    (selected : target (.call dst name args site) = true)
    (positive : 0 < n) (path : Steps p n c d) (sameD : d.frame = frame)
    (head : d.todo = .stmt (.call dstD nameD argsD siteD) :: restD) :
    future ⟨dstD,nameD,argsD,siteD⟩ = true := by
  obtain ⟨active,todo,valid⟩ := discipline.current same
  cases active with
  | nil => exact False.elim (flowTasks_nonempty valid.1 rfl)
  | cons task tail =>
    have eqs := List.cons.inj (todo.symm.trans pending)
    rw [eqs.1] at valid
    have base := (flowTasks_call_tail valid.1).1
    have checked : (if target (.call dst name args site) then tail.all (flowTaskCalls future) else true) = true ∧
        rootTasksCallTails target future tail = true := by
      simpa only [rootTasksCallTails,rootTaskCallTails,rootStmtCallTails,Bool.and_eq_true] using valid.2
    have tailFlow : FlowTasks future tail :=
      ⟨base.1,by simpa only [selected,ite_true] using checked.1,base.2.2.1,base.2.2.2⟩
    cases path with
    | refl => omega
    | cons first remaining =>
      rename_i nextConfig remainingCount
      have transfer : FrameTransfer c := by simp only [FrameTransfer,pending]
      cases Frames.sourceTransfer p c _ transfer first with
      | call dst' name' args' site' rest' todo' prepared =>
        have heads := List.cons.inj (pending.symm.trans todo')
        cases heads.1
        cases heads.2
        obtain ⟨_,_,_,fn,_,_,_,_,_,callers⟩ := Frames.prepareCall_preserves p {c with todo := rest} _ dst name args prepared
        have absent := old.not_prepared (c := {c with todo := rest}) bound prepared
        have initial : ScopeInvariant frame suffix (FlowTasks future) nextConfig := by
          refine ⟨fun equal => False.elim (absent equal),?_⟩
          intro saved member savedFrame
          rw [callers] at member
          rcases List.mem_cons.mp member with rfl | member
          · exact ⟨tail,eqs.2.symm,tailFlow⟩
          · exact False.elim (exclude saved member savedFrame)
        have final := ScopeInvariant.steps old (Nat.le_trans bound (step_nextCell_mono first)) initial
          (fun _ => flowTasks_nonempty) (fun _ _ _ _ _ valid => (flowTasks_call_tail valid).1)
          (fun _ _ _ valid todo transfer next => flowTasks_perform valid todo transfer next) remaining
        obtain ⟨last,lastTodo,lastValid⟩ := final.current sameD
        cases last with
        | nil => exact False.elim (flowTasks_nonempty lastValid rfl)
        | cons current tail =>
          have headEq := (List.cons.inj (lastTodo.symm.trans head)).1
          rw [headEq] at lastValid
          exact (flowTasks_call_tail lastValid).2
      | returned es values tail todo evaluated returned => cases (List.cons.inj (pending.symm.trans todo)).1
      | implicit todo void returned => simp only [pending,List.cons_ne_nil] at todo

#print axioms root_flowAfterTarget_call
end S4Shape.Callee
