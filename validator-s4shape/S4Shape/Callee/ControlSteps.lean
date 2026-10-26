import S4Shape.Callee.ControlEval

-- @ref LLP 0002.003#118-s4-the-route — unchanged structured control consumes only its own active loop markers.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

inductive ControlStep (fn : Function) (f : Frame) (s : State) : List Task → List Task → Prop where
  | skip : ControlStep fn f s (.stmt .skip :: rest) rest
  | seq : ControlStep fn f s (.stmt (.seq a b) :: rest) (.stmt a :: .stmt b :: rest)
  | ite : ControlStep fn f s (.stmt (.ite prep condition yes no) :: rest)
      (.stmt prep :: .branch condition yes no :: rest)
  | whileLoop : ControlStep fn f s (.stmt (.while prep condition ann body) :: rest)
      (.loopHead prep condition ann body none :: rest)
  | guard (support : ExprSupported fn expr) (test : evalBool f s expr = .ok true) :
      ControlStep fn f s (.stmt (.guard expr site code) :: rest) rest
  | fact (support : ExprSupported fn clause.proposition)
      (test : evalBool f s clause.proposition = .ok true) :
      ControlStep fn f s (.stmt (.fact clause) :: rest) rest
  | invariant (support : ExprSupported fn clause.proposition)
      (test : evalBool f s clause.proposition = .ok true) :
      ControlStep fn f s (.stmt (.invariant clause) :: rest) rest
  | branch (support : ExprSupported fn condition) (test : evalBool f s condition = .ok flag) :
      ControlStep fn f s (.branch condition yes no :: rest) (.stmt (if flag then yes else no) :: rest)
  | loopBreak (support : ClausesSupported fn ann.invariants)
      (checks : checkClauses f s ann.invariants = .ok none) :
      ControlStep fn f s (.loopBreak ann :: rest) rest
  | loopHead (support : ClausesSupported fn ann.invariants)
      (checks : checkClauses f s ann.invariants = .ok none) :
      ControlStep fn f s (.loopHead prep condition ann body previous :: rest)
        (.stmt prep :: .loopTest prep condition ann body previous :: rest)
  | loopFalse (support : ExprSupported fn condition) (test : evalBool f s condition = .ok false) :
      ControlStep fn f s (.loopTest prep condition ann body previous :: rest) rest
  | loopTrue (support : ExprSupported fn condition) (test : evalBool f s condition = .ok true)
      (ready : LoopReady fn f s ann previous values) :
      ControlStep fn f s (.loopTest prep condition ann body previous :: rest)
        (.stmt body :: .loopNext prep condition ann body (values.map Int.toNat) :: rest)
  | loopNext : ControlStep fn f s (.loopNext prep condition ann body rank :: rest)
      (.loopHead prep condition ann body (some rank) :: rest)
  | breakLoop (exited : loopExit false rest = .ok active) :
      ControlStep fn f s (.stmt .breakLoop :: rest) active
  | continueLoop (exited : loopExit true rest = .ok active) :
      ControlStep fn f s (.stmt .continueLoop :: rest) active

theorem loopExit_append (exited : loopExit mode rest = .ok active) (tail : List Task) :
    loopExit mode (rest ++ tail) = .ok (active ++ tail) := by
  induction rest with
  | nil => cases exited
  | cons task rest ih =>
    cases task <;> try {exact ih exited}
    case loopNext prep condition ann body rank =>
      simp only [loopExit] at exited
      cases mode <;> cases exited <;> rfl

theorem ControlStep.actual (control : ControlStep fn c.frame c.state before active)
    (todo : c.todo = before ++ tail) :
    step p c = .next {c with todo := active ++ tail} := by
  cases control with
  | skip | seq | ite | whileLoop | loopNext => simp only [List.cons_append] at todo; simp only [step,perform,performStmt,todo,Pure.pure,Except.pure,List.cons_append]
  | guard support test | fact support test | invariant support test | branch support test =>
    simp only [List.cons_append] at todo
    simp only [step,perform,performStmt,todo,test,Bind.bind,Except.bind,Pure.pure,Except.pure,ite_true]
    try rfl
  | loopBreak support checks | loopHead support checks =>
    simp only [List.cons_append] at todo
    simp only [step,perform,todo,checks,Bind.bind,Except.bind,Pure.pure,Except.pure]
    try rfl
  | loopFalse support test =>
    simp only [List.cons_append] at todo
    simp only [step,perform,todo,test,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Bool.not_false,ite_true]
    try rfl
  | @loopTrue condition ann previous values prep body rest support test ready =>
    simp only [List.cons_append] at todo
    have ranks := ready.ranks
    unfold rankValues at ranks
    simp only [Bind.bind,Except.bind] at ranks
    simp only [step,perform,todo,test,ready.iteration,ready.checks,ranks,ready.nonnegative,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.false_eq_true,ite_false]
    cases previous with
    | none => rfl
    | some old =>
      obtain ⟨arity,decreased⟩ := ready.decreasing old rfl
      simp only [arity,beq_self_eq_true,Bool.not_true,Bool.false_eq_true,ite_false,decreased,
        Bind.bind,Except.bind,Pure.pure,Except.pure]
      simp
  | breakLoop exited | continueLoop exited =>
    simp only [List.cons_append] at todo
    simp only [step,perform,performStmt,todo,loopExit_append exited tail,
      Bind.bind,Except.bind,Pure.pure,Except.pure]

variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}
variable {i : Invocation q fn fn P}

theorem ControlStep.replay (pair : Sync writes mutable i c d)
    (control : ControlStep fn c.frame c.state before active) :
    ControlStep fn d.frame d.state before active := by
  cases control with
  | skip => exact .skip
  | seq => exact .seq
  | ite => exact .ite
  | whileLoop => exact .whileLoop
  | guard support test => exact .guard support ((pair.test support).symm.trans test)
  | fact support test => exact .fact support ((pair.test support).symm.trans test)
  | invariant support test => exact .invariant support ((pair.test support).symm.trans test)
  | branch support test => exact .branch support ((pair.test support).symm.trans test)
  | loopBreak support checks => exact .loopBreak support ((pair.clauseChecks support).symm.trans checks)
  | loopHead support checks => exact .loopHead support ((pair.clauseChecks support).symm.trans checks)
  | loopFalse support test => exact .loopFalse support ((pair.test support).symm.trans test)
  | loopTrue support test ready =>
    exact .loopTrue support ((pair.test support).symm.trans test) (ready.replay pair)
  | loopNext => exact .loopNext
  | breakLoop exited => exact .breakLoop exited
  | continueLoop exited => exact .continueLoop exited

theorem sync_control (pair : Sync writes mutable i c d)
    (control : ControlStep fn c.frame c.state before active)
    (todoF : c.todo = before ++ i.frozen.todo) (todoV : d.todo = before ++ i.variant.todo)
    (nonempty : active ≠ []) (supported : TasksSupported fn active) :
    ∃ t u, step lexerS3 c = .next t ∧ Nonempty (Prefix q i.av d u) ∧ Sync writes mutable i t u := by
  have first := control.actual todoF (p := lexerS3)
  have second := (control.replay pair).actual todoV (p := q)
  obtain ⟨u,prefix_,related⟩ := sync_todo writes mutable i pair active nonempty supported first second
  exact ⟨_,u,first,prefix_,related⟩

#print axioms ControlStep.actual
#print axioms ControlStep.replay
#print axioms sync_control
end S4Shape.Callee
