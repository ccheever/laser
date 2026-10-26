import S4Shape.V2.ScanMemory.ControlOrder

-- @ref LLP 0002.003#118-s4-the-route — a return barrier follows actual interpreter control steps, without normalizing a function body.
namespace S4Shape.V2.ScanMemory.ControlOrder
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem returned_prefix (h : returnValues c vs = .ok (.next t)) :
    ∃ caller rest, c.callers = caller :: rest ∧
      stack t = rest.reverse.map (fun caller => todo caller.rest) ++ [todo caller.rest] := by
  obtain ⟨caller,rest,scope,_,_,_,_,tasks,callers⟩ := Frames.returnValues_next c t vs h
  exact ⟨caller,rest,scope,by simp only [stack,tasks,callers]⟩

theorem return_decreases (h : returnValues c vs = .ok (.next t)) : StackLT (stack t) (stack c) := by
  obtain ⟨caller,rest,scope,shape⟩ := returned_prefix h
  rw [shape,stack,scope]
  simp only [List.reverse_cons,List.map_append,List.map_cons,List.map_nil,List.append_assoc]
  exact lex_prefix _ (.cons .nil)

theorem call_decreases (tasks : c.todo = .stmt (.call dst name args site) :: rest)
    (h : prepareCall p {c with todo := rest} dst name args = .ok t) : StackLT (stack t) (stack c) := by
  obtain ⟨_,_,_,fn,_,_,_,_,_,callers⟩ := Frames.prepareCall_preserves p _ t dst name args h
  simp only [stack,callers,tasks,List.reverse_cons,List.map_append,List.map_cons,List.map_nil,
    List.append_assoc]
  exact lex_prefix _ (.rel (todo_drop _ _))

theorem loop_exit_smaller (h : loopExit mode tasks = .ok next) : TodoLT (todo next) (todo tasks) := by
  induction tasks with
  | nil => cases h
  | cons task rest ih =>
    cases task <;> simp only [loopExit] at h
    all_goals try exact todo_trans (ih h) (todo_drop _ _)
    case loopNext prep cond ann body rank =>
      cases mode with
      | false =>
        cases h
        exact todo_replace (task_smaller (by simp only [taskSize]; omega)) rest []
      | true =>
        cases h
        apply todo_replace (task := .loopNext prep cond ann body rank)
          (next := .loopHead prep cond ann body (some rank)) (front := [])
        simpa only [key] using (parts_phase (size := weight prep + weight body + 1)
          (rank := some rank) (a := 1) (b := 2) (by decide))

private theorem perform_ok (h : step p c = .next t) : perform p c = .ok (.next t) := by
  unfold step at h
  cases hp : perform p c <;> simp_all

private theorem mapM_cons_nonempty {α β ε : Type} {f : α → Except ε β} {a : α} {as : List α} {values : List β}
    (h : (a :: as).mapM f = .ok values) : values ≠ [] := by
  rw [List.mapM_cons] at h
  obtain ⟨v,_,h⟩ := (Statements.bind_ok _ _ _).mp h
  obtain ⟨vs,_,h⟩ := (Statements.bind_ok _ _ _).mp h
  cases h
  simp

private theorem checked_first_rank (clause : Clause) (clauses : List Clause)
    (ranks : List Int) (old : List Nat) (nonempty : ranks ≠ [])
    (arity : old.length = ranks.length)
    (decreased : ((clause :: clauses).zip (ranks.zip old)).find?
      (fun x => decide (x.2.1.toNat ≥ x.2.2)) = none) :
    (ranks.map Int.toNat).headD 0 < old.headD 0 := by
  cases ranks with
  | nil => exact False.elim (nonempty rfl)
  | cons r rs =>
    cases old with
    | nil => simp at arity
    | cons o os =>
      have first := List.find?_eq_none.mp decreased (clause,r,o) (by simp)
      have smaller : r.toNat < o := by simpa using first
      exact smaller

/-- Every successful transition strictly decreases the nested continuation
order. Calls compare the saved caller tail before comparing callee tasks. -/
theorem step_decreases (next : step p c = .next t) : StackLT (stack t) (stack c) := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest tasks prepared => exact call_decreases tasks prepared
    | returned es vs rest tasks evaluated returned =>
      have h := return_decreases returned
      have short : StackLT (stack {c with todo := rest}) (stack c) := by
        apply stack_same <;> try rfl
        rw [tasks]
        exact todo_drop _ _
      exact stack_trans h short
    | implicit tasks void returned => exact return_decreases returned
  · have hp := perform_ok next
    cases c with
    | mk state frame tasks callers =>
      cases tasks with
      | nil => exact False.elim (transfer trivial)
      | cons task rest =>
        cases task with
        | stmt statement =>
          cases statement with
          | call _ _ _ _ | ret _ => all_goals exact False.elim (transfer trivial)
          | assign dst expr =>
            obtain ⟨v,s,_,_,rfl⟩ := Statements.assign_source p ⟨state,frame,[],callers⟩ t rest dst expr next
            apply stack_same <;> try rfl
            exact todo_drop _ _
          | load dst buf idx field check =>
            obtain ⟨b,fld,addr,s,_,_,rfl⟩ := Statements.load_source p ⟨state,frame,[],callers⟩ t rest dst buf idx field check next
            apply stack_same <;> try rfl
            exact todo_drop _ _
          | store buf idx field expr check =>
            obtain ⟨b,fld,addr,v,_,_,_,rfl⟩ := Statements.store_source p ⟨state,frame,[],callers⟩ t rest buf idx field expr check next
            apply stack_same <;> try rfl
            exact todo_drop _ _
          | skip =>
            cases hp
            apply stack_same <;> try rfl
            exact todo_drop _ _
          | seq a b =>
            cases hp
            apply stack_same <;> try rfl
            apply todo_replace (front := [.stmt a])
            exact task_smaller (by simp only [taskSize,weight]; omega)
          | ite prep cond yes no =>
            cases hp
            apply stack_same <;> try rfl
            apply todo_replace (front := [.stmt prep])
            exact task_smaller (by have := weight_pos prep; simp only [taskSize,weight]; omega)
          | «while» prep cond ann body =>
            cases hp
            apply stack_same <;> try rfl
            apply todo_replace (front := [])
            simpa only [key] using (parts_phase (size := weight prep + weight body + 1)
              (rank := none) (a := 1) (b := 2) (by decide))
          | breakLoop | continueLoop =>
            all_goals simp only [perform,performStmt,bind,Except.bind] at hp
            all_goals obtain ⟨tasks,exited,hp⟩ := (Statements.bind_ok _ _ _).mp hp
            all_goals cases hp
            all_goals apply stack_same <;> try rfl
            all_goals exact todo_trans (loop_exit_smaller exited) (todo_drop _ _)
          | guard _ _ _ | fact _ | invariant _ | checkAccess _ _ _ _ _
          | loadLane _ _ _ _ | storeLane _ _ _ _ =>
            all_goals simp only [perform,performStmt,bind,Except.bind,pure,Except.pure] at hp
            all_goals repeat' (first | split at hp | obtain ⟨_,_,hp⟩ := (Statements.bind_ok _ _ _).mp hp)
            all_goals try contradiction
            all_goals cases hp <;> apply stack_same <;> try rfl
            all_goals exact todo_drop _ _
        | branch cond yes no =>
          simp only [perform,bind,Except.bind] at hp
          obtain ⟨value,_,hp⟩ := (Statements.bind_ok _ _ _).mp hp
          cases hp
          apply stack_same <;> try rfl
          apply todo_replace (front := [])
          exact task_smaller (by cases value <;> simp [taskSize] <;> omega)
        | loopBreak ann =>
          simp only [perform,bind,Except.bind] at hp
          obtain ⟨checked,_,hp⟩ := (Statements.bind_ok _ _ _).mp hp
          cases checked <;> cases hp
          apply stack_same <;> try rfl
          exact todo_drop _ _
        | loopHead prep cond ann body previous =>
          simp only [perform,bind,Except.bind] at hp
          obtain ⟨checked,_,hp⟩ := (Statements.bind_ok _ _ _).mp hp
          cases checked <;> cases hp
          apply stack_same <;> try rfl
          apply todo_replace (front := [.stmt prep])
          exact parts_phase (a := 0) (b := 1) (by decide)
        | loopNext prep cond ann body rank =>
          cases hp
          apply stack_same <;> try rfl
          apply todo_replace (front := [])
          simpa only [key] using (parts_phase (size := weight prep + weight body + 1)
            (rank := some rank) (a := 1) (b := 2) (by decide))
        | loopTest prep cond ann body previous =>
          simp only [perform,bind,Except.bind] at hp
          obtain ⟨condition,_,hp⟩ := (Statements.bind_ok _ _ _).mp hp
          cases condition with
          | false =>
            cases hp
            apply stack_same <;> try rfl
            exact todo_drop _ _
          | true =>
            simp only [Bool.not_true,Bool.false_eq_true,ite_false] at hp
            obtain ⟨checked,_,hp⟩ := (Statements.bind_ok _ _ _).mp hp
            cases checked <;> try cases hp
            obtain ⟨checked,_,hp⟩ := (Statements.bind_ok _ _ _).mp hp
            cases checked <;> try cases hp
            obtain ⟨ranks,evaluated,hp⟩ := (Statements.bind_ok _ _ _).mp hp
            split at hp
            · cases hp
            · cases previous with
              | none =>
                cases hp
                apply stack_same <;> try rfl
                apply todo_replace (front := [.stmt body])
                exact parts_first
              | some old =>
                cases arity : (old.length != ranks.length) with
                | true => simp [arity] at hp
                | false =>
                  simp only [arity,Bool.false_eq_true,ite_false] at hp
                  split at hp
                  · cases hp
                  · rename_i decreased
                    cases hp
                    apply stack_same <;> try rfl
                    apply todo_replace (front := [.stmt body])
                    apply parts_rank
                    exact checked_first_rank _ _ ranks old (mapM_cons_nonempty evaluated)
                      (by simpa using arity) decreased

end S4Shape.V2.ScanMemory.ControlOrder
