import S4Shape.V2.Prep.FlowTailSyntax

-- @ref LLP 0002.003#118-s4-the-route — turn a certified call continuation into a head invariant after its real source preparation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384

 theorem flow_afterTarget_heads
    (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (discipline : ScopeInvariant frame suffix (FlowTailTasks target future) c)
    (same : c.frame = frame) (exclude : ∀ saved ∈ c.callers, saved.frame ≠ frame)
    (pending : c.todo = .stmt (.call dst name args site) :: rest)
    (selected : target (.call dst name args site) = true)
    (positive : 0 < n) (path : Steps p n c d) (sameD : d.frame = frame)
    (head : d.todo = .stmt stmt :: restD) : stmtHeads future stmt = true := by
  obtain ⟨active,todo,valid⟩ := discipline.current same
  cases active with
  | nil => exact False.elim (flowTasks_nonempty valid.1 rfl)
  | cons task tail =>
    have eqs := List.cons.inj (todo.symm.trans pending)
    rw [eqs.1] at valid
    have tailHeads : HeadTasks future tail := by
      refine ⟨(flowTasks_call_tail valid.1).1.1,?_⟩
      have checked : (if target (.call dst name args site) then tail.all (taskHeads future) else true) = true ∧
          tasksTails target future tail = true := by
        simpa only [tasksTails,taskTails,stmtTails,Bool.and_eq_true] using valid.2
      simpa only [selected,ite_true] using checked.1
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
        have initial : ScopeInvariant frame suffix (HeadTasks future) nextConfig := by
          refine ⟨fun equal => False.elim (absent equal),?_⟩
          intro saved member savedFrame
          rw [callers] at member
          rcases List.mem_cons.mp member with rfl | member
          · exact ⟨tail,eqs.2.symm,tailHeads⟩
          · exact False.elim (exclude saved member savedFrame)
        have final := (headSyntax_steps old (Nat.le_trans bound (step_nextCell_mono first)) initial remaining).current sameD
        obtain ⟨last,lastTodo,lastValid⟩ := final
        cases last with
        | nil => exact False.elim (headTasks_nonempty lastValid rfl)
        | cons current tail =>
          have headEq := (List.cons.inj (lastTodo.symm.trans head)).1
          have checks : taskHeads future current = true ∧ tail.all (taskHeads future) = true := by
            simpa only [List.all_cons,Bool.and_eq_true] using lastValid.2
          simpa only [headEq,taskHeads] using checks.1
      | returned es values tail todo evaluated returned => cases (List.cons.inj (pending.symm.trans todo)).1
      | implicit todo void returned => simp only [pending,List.cons_ne_nil] at todo

end S4Shape.Callee
