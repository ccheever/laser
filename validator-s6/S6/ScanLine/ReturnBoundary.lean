import S6.ScanLine.NoFailure
import Validator.Lower.FragmentV1.Simulation.Frames.Source

/-!
[inferred] A local stopped continuation makes a captured pending return unique.
It changes no body instruction, frame, input, shared byte or source permission.
Subsequent adapters transport the body prefix back to its original callers.
-- @ref LLP 0002.003.001#8-the-s6-pilot — normalize the frozen scope-local joint through generic rules.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {c t : Config}

def boundaryStop : Stmt := .guard (.lit (.bool false)) ⟨"S6-context",0,0,[]⟩ "S6_CONTEXT_STOP"
def stoppedCaller (caller : Caller) : Caller := {caller with rest := [.stmt boundaryStop]}
def stoppedCallers (callers : List Caller) : List Caller := callers.map stoppedCaller

theorem boundary_stop (todo : c.todo = [.stmt boundaryStop]) :
    step p c = .halt (.guardFailure ⟨"S6-context",0,0,[]⟩ "S6_CONTEXT_STOP") {c with todo := []} := by
  rw [←Split.restore_todo todo]
  rfl

theorem return_step_fields (pending : c.todo = .stmt (.ret es) :: rest)
    (evaluated : evalList c.frame c.state es = .ok values) (next : step p c = .next t) :
    ∃ caller callers, c.callers = caller::callers ∧ t.todo = caller.rest ∧ t.callers = callers := by
  cases returned : returnValues {c with todo := rest} values with
  | error e => simp [step,perform,pending,performStmt,evaluated,returned,Bind.bind,Except.bind] at next
  | ok transition =>
    have equal : transition = .next t := by
      simpa [step,perform,pending,performStmt,evaluated,returned,Bind.bind,Except.bind] using next
    subst transition
    obtain ⟨caller,callers,stack,_,_,_,_,todo,scope⟩ :=
      Lower.FragmentV1.Simulation.Frames.returnValues_next _ t values returned
    exact ⟨caller,callers,stack,todo,scope⟩

theorem guarded_return_no_later (scope : c.callers = stoppedCallers callers)
    (pending : c.todo = .stmt (.ret es) :: rest)
    (evaluated : evalList c.frame c.state es = .ok values)
    (path : Steps p (count+1) c t) (lastScope : t.callers = stoppedCallers callers) : False := by
  cases path with
  | cons next suffix_ =>
    obtain ⟨caller,older,stack,todo,afterScope⟩ := return_step_fields pending evaluated next
    have stacks := scope.symm.trans stack
    cases callers with
    | nil => simp [stoppedCallers] at stacks
    | cons first tail =>
      have equal : stoppedCaller first = caller ∧ stoppedCallers tail = older := by
        simpa only [stoppedCallers,List.map_cons,List.cons.injEq] using stacks
      obtain ⟨rfl,rfl⟩ := equal
      cases count with
      | zero =>
        cases suffix_
        have lengthEq := congrArg List.length (afterScope.symm.trans lastScope)
        simp [stoppedCallers] at lengthEq
      | succ n =>
        exact steps_no_halt suffix_ (boundary_stop (by simpa only [stoppedCaller] using todo))

theorem pending_values_unique
    (left : c.todo = .stmt (.ret lhs) :: leftRest) (right : c.todo = .stmt (.ret rhs) :: rightRest)
    (leftValues : evalList c.frame c.state lhs = .ok xs) (rightValues : evalList c.frame c.state rhs = .ok ys) : xs = ys := by
  have heads := (List.cons.inj (left.symm.trans right)).1
  have expressions := Stmt.ret.inj (Task.stmt.inj heads)
  subst rhs
  exact Except.ok.inj (leftValues.symm.trans rightValues)

theorem guarded_checked_unique (scope : c.callers = stoppedCallers callers)
    (left : Checked p a stmt c .returned xs t) (right : Checked p a stmt c .returned ys u) :
    t = u ∧ xs = ys := by
  obtain ⟨n,left,_,_⟩ := left
  obtain ⟨m,right,_,_⟩ := right
  cases left with
  | returned lp lt lc lv =>
    cases right with
    | returned rp rt rc rv =>
      have same : t = u := by
        by_cases equal : n = m
        · subst m
          exact steps_same_length lp rp
        · by_cases lower : n < m
          · obtain ⟨extra,eq⟩ := Nat.exists_eq_add_of_le (show n+1 ≤ m by omega)
            have reordered : Steps p (n+(extra+1)) {c with todo := .stmt stmt::c.todo} u := by
              simpa only [eq,Nat.add_assoc,Nat.add_comm,Nat.add_left_comm] using rp
            obtain ⟨middle,first,last⟩ := steps_split reordered
            have same := steps_same_length lp first
            subst middle
            exact False.elim (guarded_return_no_later (lc.trans scope) lt lv last (rc.trans scope))
          · obtain ⟨extra,eq⟩ := Nat.exists_eq_add_of_le (show m+1 ≤ n by omega)
            have reordered : Steps p (m+(extra+1)) {c with todo := .stmt stmt::c.todo} t := by
              simpa only [eq,Nat.add_assoc,Nat.add_comm,Nat.add_left_comm] using lp
            obtain ⟨middle,first,last⟩ := steps_split reordered
            have same := steps_same_length rp first
            subst middle
            exact False.elim (guarded_return_no_later (rc.trans scope) rt rv last (lc.trans scope))
      subst u
      exact ⟨rfl,pending_values_unique lt rt lv rv⟩

#print axioms guarded_checked_unique
end S6.ScanLine
