import S6.ScanLine.CallerCalls

/-!
[inferred] Append a root continuation only to the live root task list or its
suspended caller. Nested callee task lists and every machine state stay intact.
-- @ref LLP 0002.003.001#8-the-s6-pilot — keep the joint independent of the root observer's continuation.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {c t : Config}

def appendLast (extra : List Task) : List Caller → List Caller
  | [] => []
  | [caller] => [{caller with rest := caller.rest ++ extra}]
  | caller :: next :: rest => caller :: appendLast extra (next::rest)

def appendRoot (extra : List Task) (c : Config) : Config :=
  match c.callers with
  | [] => {c with todo := c.todo ++ extra}
  | _::_ => {c with callers := appendLast extra c.callers}

@[simp] theorem appendLast_cons (nonempty : tail ≠ []) :
    appendLast extra (caller::tail) = caller::appendLast extra tail := by
  cases tail <;> simp_all [appendLast]

@[simp] theorem appendLast_functions :
    (appendLast extra callers).any (·.frame.function == name) = callers.any (·.frame.function == name) := by
  induction callers with
  | nil => rfl
  | cons caller tail ih =>
    cases tail with
    | nil => rfl
    | cons next rest => simpa only [appendLast,List.any_cons] using congrArg (fun b => (caller.frame.function == name) || b) ih

theorem loopExit_append (run : loopExit mode tasks = .ok tail) :
    loopExit mode (tasks ++ extra) = .ok (tail ++ extra) := by
  induction tasks with
  | nil => cases run
  | cons task tasks ih =>
    cases task <;> try exact ih run
    case loopNext prep cond ann body rank =>
      cases mode <;> cases run <;> rfl

def appendTransition (extra : List Task) : Transition → Transition
  | .next c => .next {c with todo := c.todo++extra}
  | .halt out c => .halt out {c with todo := c.todo++extra}

def simpleStatement : Stmt → Prop
  | .call .. | .ret .. | .breakLoop | .continueLoop => False
  | _ => True

theorem simple_statement_append (simple : simpleStatement stmt) :
    performStmt p {c with todo := c.todo++extra} stmt =
      (performStmt p c stmt).map (appendTransition extra) := by
  cases stmt <;> try contradiction
  all_goals simp only [performStmt,except_map_bind,except_map_pure,apply_ite,appendTransition,
    Pure.pure,Except.pure,List.cons_append]
  all_goals first | rfl | (split <;> rfl)

theorem ordinary_statement_append (ordinary : ordinaryStmt stmt)
    (run : performStmt p c stmt = .ok (.next t)) :
    performStmt p {c with todo := c.todo++extra} stmt = .ok (.next {t with todo := t.todo++extra}) := by
  by_cases simple : simpleStatement stmt
  · rw [simple_statement_append simple,run]; rfl
  · cases stmt <;> simp_all only [simpleStatement,ordinaryStmt]
    all_goals
      simp only [performStmt] at run ⊢
      obtain ⟨tasks,read,equal⟩ := CoreRules.Symbolic.bind_ok.mp run
      cases equal
      rw [loopExit_append read]
      rfl

theorem ordinary_append (ordinary : ¬ Lower.FragmentV1.Simulation.FrameTransfer c)
    (next : step p c = .next t) :
    step p {c with todo := c.todo++extra} = .next {t with todo := t.todo++extra} := by
  have original : perform p c = .ok (.next t) := by
    unfold step at next
    cases run : perform p c <;> simp_all
  have performed : perform p {c with todo := c.todo++extra} = .ok (.next {t with todo := t.todo++extra}) := by
    rcases c with ⟨state,frame,tasks,callers⟩
    cases tasks with
    | nil => exact False.elim (ordinary trivial)
    | cons task rest =>
      let base : Config := ⟨state,frame,task::rest,callers⟩
      cases task with
      | stmt stmt =>
        have regular : ordinaryStmt stmt := by
          cases stmt <;> simp_all [ordinaryStmt,Lower.FragmentV1.Simulation.FrameTransfer]
        exact ordinary_statement_append (c := ⟨state,frame,rest,callers⟩) regular original
      | branch condition yes no | loopBreak ann | loopHead prep condition ann body previous
      | loopTest prep condition ann body previous | loopNext prep condition ann body measure =>
        all_goals
          have mapped : perform p {base with todo := base.todo++extra} =
              (perform p base).map (appendTransition extra) := by
            dsimp only [base]
            simp only [perform,except_map_bind,except_map_pure,except_map_error,except_map_option,
              apply_ite,appendTransition,Pure.pure,Except.pure,List.cons_append]
            all_goals simp only [Bind.bind,Except.bind,Except.map]
            all_goals repeat' first
              | (solve | rfl)
              | (split <;> try simp_all only [Bind.bind,Except.bind,Except.map,Pure.pure,Except.pure])
          rw [mapped,original]
          rfl
  unfold step
  rw [performed]

#print axioms loopExit_append
#print axioms ordinary_append
end S6.LexSpans
