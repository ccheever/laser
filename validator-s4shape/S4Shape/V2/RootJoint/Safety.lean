import S4Shape.V2.RootJoint.Authority

-- @ref LLP 0002.003#118-s4-the-route — recover protection on the same concrete root byte path.
namespace S4Shape.V2.RootJoint.Authority
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem todo_cons : TodoSafe (task :: rest) ↔ TaskSafe task ∧ TodoSafe rest := by
  simp [TodoSafe]

theorem loop_exit (safe : TodoSafe tasks) (exited : loopExit mode tasks = .ok after) : TodoSafe after := by
  induction tasks with
  | nil => simp [loopExit] at exited
  | cons task rest ih =>
    have head := (todo_cons.mp safe).1
    have tail := (todo_cons.mp safe).2
    cases task with
    | loopNext prep cond ann body rank =>
      cases mode <;> cases exited <;> simp_all [loopExit,todo_cons,TaskSafe]
    | _ => all_goals exact ih tail exited

theorem ordinary_todo (safe : TodoSafe c.todo) (noTransfer : ¬ FrameTransfer c)
    (next : step p c = .next t) : TodoSafe t.todo := by
  have ok : perform p c = .ok (.next t) := by
    unfold step at next
    cases h : perform p c <;> simp_all
  cases c with
  | mk state frame todo callers =>
    cases todo with
    | nil => exact False.elim (noTransfer trivial)
    | cons task rest =>
      obtain ⟨head,tail⟩ := todo_cons.mp safe
      cases task with
      | stmt statement =>
        cases statement with
        | call dst callee args site => exact False.elim (noTransfer trivial)
        | ret expressions => exact False.elim (noTransfer trivial)
        | breakLoop | continueLoop =>
          all_goals simp only [perform,performStmt] at ok
          all_goals obtain ⟨tasks,exited,ok⟩ := (Statements.bind_ok _ _ _).mp ok
          all_goals cases ok
          all_goals exact loop_exit tail exited
        | _ =>
          all_goals simp only [perform,performStmt,bind,Except.bind,pure,Except.pure] at ok
          all_goals repeat' (first | split at ok | simp only [bind,Except.bind,pure,Except.pure,
            Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at ok)
          all_goals try contradiction
          all_goals cases ok <;> simp_all [TodoSafe,TaskSafe,stmtSafe,Bool.and_eq_true]
      | _ =>
        all_goals simp only [perform,bind,Except.bind,pure,Except.pure] at ok
        all_goals repeat' (first | split at ok | simp only [bind,Except.bind,pure,Except.pure,
          Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at ok)
        all_goals try contradiction
        all_goals cases ok <;> simp_all [TodoSafe,TaskSafe,stmtSafe,Bool.and_eq_true]

theorem returning (h : returnValues c values = .ok (.next t)) (inv : Invariant p a c) :
    Invariant p a t := by
  obtain ⟨caller,older,stack,_,_,assigned,frame,rest,callers⟩ := Frames.returnValues_next c t values h
  have saved := inv.2.2 caller (by simp [stack])
  refine ⟨by simpa only [frame] using saved.1,by simpa only [rest] using saved.2,?_⟩
  intro old member
  exact inv.2.2 old (by simp [stack,callers] at member ⊢; exact Or.inr member)

theorem invariant_step (bodies : BodiesSafe p) (next : step p c = .next t)
    (inv : Invariant p a c) : Invariant p a t := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst callee args site rest todo prepared =>
      have source := inv.2.1
      rw [todo] at source
      obtain ⟨head,tail⟩ := todo_cons.mp source
      exact call (c := {c with todo := rest}) bodies prepared ⟨inv.1,tail,inv.2.2⟩ head
    | returned es vs rest todo evaluated returned =>
      exact returning (c := {c with todo := rest}) returned
        ⟨inv.1,fun _ h => inv.2.1 _ (todo ▸ List.mem_cons_of_mem _ h),inv.2.2⟩
    | implicit todo void returned => exact returning returned inv
  · obtain ⟨frame,callers,_⟩ := Statements.preserves_frame transfer next
    exact ⟨by simpa only [frame] using inv.1,ordinary_todo inv.2.1 transfer next,
      by simpa only [callers] using inv.2.2⟩

theorem safe_step (next : step p c = .next t) (inv : Invariant p a c) :
    SafeTransition p a c.state t.state := by
  by_cases transfer : FrameTransfer c
  · apply Or.inl
    cases Frames.sourceTransfer p c t transfer next with
    | call dst callee args site rest todo prepared =>
      exact (Frames.prepareCall_preserves p _ _ _ _ _ prepared).2.2.1
    | returned es vs rest todo evaluated returned =>
      exact (Frames.returnValues_preserves _ _ _ returned).2.2.1
    | implicit todo void returned => exact (Frames.returnValues_preserves _ _ _ returned).2.2.1
  · have ok : perform p c = .ok (.next t) := by
      unfold step at next
      cases h : perform p c <;> simp_all
    cases c with
    | mk state frame todo callers =>
      cases todo with
      | nil => exact False.elim (transfer trivial)
      | cons task rest =>
        have head := (todo_cons.mp inv.2.1).1
        cases task with
        | stmt statement =>
          cases statement with
          | load dst buf idx field check =>
            obtain ⟨b,fld,addr,s,address,write,rfl⟩ := Statements.load_source p ⟨state,frame,[],callers⟩ t rest dst buf idx field check next
            have permitted := (S4Shape.Callee.accessAddress_allowed (site := check.site)
              (fun b found => lookup inv.1 (by simpa [TaskSafe,stmtSafe] using head) found) address).2
            have accesses := (Frames.write_preserves _ _ _ _ _ write).2.2.1
            exact Or.inr ⟨_,by simpa only [recordAccess,accesses,Ty.bytes],permitted⟩
          | store buf idx field expr check =>
            obtain ⟨b,fld,addr,value,address,evaluated,typed,rfl⟩ := Statements.store_source p ⟨state,frame,[],callers⟩ t rest buf idx field expr check next
            have permitted := (S4Shape.Callee.accessAddress_allowed (site := check.site)
              (fun b found => lookup inv.1 (by simpa [TaskSafe,stmtSafe] using head) found) address).2
            exact Or.inr ⟨_,rfl,permitted⟩
          | loadLane dst buf offset check =>
            simp only [perform,performStmt] at ok
            obtain ⟨tuple,address,ok⟩ := (Statements.bind_ok _ _ _).mp ok
            rcases tuple with ⟨b,addr,allowed⟩
            cases allowed with
            | false => cases ok
            | true =>
              simp only [Bool.not_true,Bool.false_eq_true,ite_false] at ok
              obtain ⟨s,write,ok⟩ := (Statements.bind_ok _ _ _).mp ok
              cases ok
              have permitted := (S4Shape.Callee.laneAddress_allowed (site := check.site)
                (fun b found => lookup inv.1 (by simpa [TaskSafe,stmtSafe] using head) found) address).2
              have accesses := (Frames.write_preserves _ _ _ _ _ write).2.2.1
              exact Or.inr ⟨_,by simpa only [recordAccess,accesses,Ty.bytes],permitted⟩
          | storeLane buf offset expr check =>
            simp only [perform,performStmt] at ok
            obtain ⟨tuple,address,ok⟩ := (Statements.bind_ok _ _ _).mp ok
            rcases tuple with ⟨b,addr,allowed⟩
            cases allowed with
            | false => cases ok
            | true =>
              simp only [Bool.not_true,Bool.false_eq_true,ite_false] at ok
              obtain ⟨value,evaluated,ok⟩ := (Statements.bind_ok _ _ _).mp ok
              split at ok
              · cases ok
              · cases ok
                have permitted := (S4Shape.Callee.laneAddress_allowed (site := check.site)
                  (fun b found => lookup inv.1 (by simpa [TaskSafe,stmtSafe] using head) found) address).2
                exact Or.inr ⟨_,rfl,permitted⟩
          | assign dst expr =>
            obtain ⟨v,s,_,write,rfl⟩ := Statements.assign_source p ⟨state,frame,[],callers⟩ t rest dst expr next
            exact Or.inl (Frames.write_preserves _ _ _ _ _ write).2.2.1
          | call dst callee args site => exact False.elim (transfer trivial)
          | ret expressions => exact False.elim (transfer trivial)
          | _ =>
            all_goals apply Or.inl
            all_goals simp only [perform,performStmt,bind,Except.bind,pure,Except.pure] at ok
            all_goals repeat' (first | split at ok | simp only [bind,Except.bind,pure,Except.pure,
              Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at ok)
            all_goals try contradiction
            all_goals cases ok <;> rfl
        | _ =>
          all_goals apply Or.inl
          all_goals simp only [perform,bind,Except.bind,pure,Except.pure] at ok
          all_goals repeat' (first | split at ok | simp only [bind,Except.bind,pure,Except.pure,
            Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at ok)
          all_goals try contradiction
          all_goals cases ok <;> rfl

theorem steps (bodies : BodiesSafe p) (path : Steps p count c t) (inv : Invariant p a c) :
    AccessSafe p a count c ∧ Invariant p a t := by
  induction path with
  | refl _ => exact ⟨trivial,inv⟩
  | cons next _ ih =>
    have after := invariant_step bodies next inv
    have tail := ih after
    exact ⟨by simp only [AccessSafe,next]; exact ⟨safe_step next inv,tail.1⟩,tail.2⟩

#print axioms steps
end S4Shape.V2.RootJoint.Authority
