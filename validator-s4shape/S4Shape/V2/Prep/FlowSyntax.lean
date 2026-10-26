import S4Shape.V2.Prep.Syntax
import S4Shape.V2.Prep.ScopeInvariant

-- @ref LLP 0002.003#118-s4-the-route — retain call provenance and the enclosing return through break and continue.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def flowCalls (allowed : CallSignature → Bool) : Stmt → Bool
  | .seq a b => flowCalls allowed a && flowCalls allowed b
  | .ite prep _ yes no => flowCalls allowed prep && flowCalls allowed yes && flowCalls allowed no
  | .while prep _ _ body => flowCalls allowed prep && flowCalls allowed body
  | .call dst name args site => allowed ⟨dst,name,args,site⟩
  | _ => true

def flowTaskCalls (allowed : CallSignature → Bool) : Task → Bool
  | .stmt stmt => flowCalls allowed stmt
  | .branch _ yes no => flowCalls allowed yes && flowCalls allowed no
  | .loopHead prep _ _ body _ | .loopTest prep _ _ body _ | .loopNext prep _ _ body _ =>
    flowCalls allowed prep && flowCalls allowed body
  | .loopBreak _ => true

def loopDepth : List Task → Nat
  | [] => 0
  | .loopNext .. :: rest => loopDepth rest + 1
  | _ :: rest => loopDepth rest

def prepStmtScoped (depth : Nat) : Stmt → Bool
  | .breakLoop | .continueLoop => decide (0 < depth)
  | .seq a b => prepStmtScoped depth a && prepStmtScoped depth b
  | .ite prep _ yes no => prepStmtScoped depth prep && prepStmtScoped depth yes && prepStmtScoped depth no
  | .while prep _ _ body => prepStmtScoped depth prep && prepStmtScoped (depth+1) body
  | _ => true

def prepTaskScoped (depth : Nat) : Task → Bool
  | .stmt stmt => prepStmtScoped depth stmt
  | .branch _ yes no => prepStmtScoped depth yes && prepStmtScoped depth no
  | .loopHead prep _ _ body _ | .loopTest prep _ _ body _ | .loopNext prep _ _ body _ =>
    prepStmtScoped depth prep && prepStmtScoped (depth+1) body
  | .loopBreak _ => true

def tasksScoped : List Task → Bool
  | [] => true
  | task :: rest => prepTaskScoped (loopDepth rest) task && tasksScoped rest

def loopReturns : List Task → Bool
  | [] => true
  | .loopNext .. :: rest => rest.any prepTaskReturns && loopReturns rest
  | _ :: rest => loopReturns rest

def FlowTasks (allowed : CallSignature → Bool) (tasks : List Task) : Prop :=
  tasks.any prepTaskReturns = true ∧ tasks.all (flowTaskCalls allowed) = true ∧ tasksScoped tasks = true ∧ loopReturns tasks = true

theorem flowTasks_nonempty (valid : FlowTasks allowed tasks) : tasks ≠ [] := by
  intro empty
  simp [FlowTasks,empty] at valid

theorem flowTasks_call_tail (valid : FlowTasks allowed (.stmt (.call dst name args site) :: tail)) :
    FlowTasks allowed tail ∧ allowed ⟨dst,name,args,site⟩ = true := by
  simpa [FlowTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,flowTaskCalls,flowCalls,
    tasksScoped,prepTaskScoped,prepStmtScoped,loopReturns,and_comm,and_left_comm,and_assoc] using valid

private theorem returns_of_loopTail (loops : loopReturns tasks = true) (depth : 0 < loopDepth tasks) :
    tasks.any prepTaskReturns = true := by
  induction tasks with
  | nil => simp [loopDepth] at depth
  | cons task rest ih =>
    cases task with
    | loopNext prep condition ann body rank =>
      have parts : rest.any prepTaskReturns = true ∧ loopReturns rest = true := by simpa only [loopReturns,Bool.and_eq_true] using loops
      simpa only [List.any_cons,prepTaskReturns,Bool.false_or] using parts.1
    | stmt stmt | branch condition yes no | loopHead prep condition ann body previous
    | loopTest prep condition ann body previous | loopBreak ann =>
      all_goals have tail := ih loops depth
      all_goals simp [List.any_cons,tail]

private theorem loopExit_flow (mode : Bool) (suffix : List Task) (valid : FlowTasks allowed tasks) (depth : 0 < loopDepth tasks) :
    ∃ after_, loopExit mode (tasks ++ suffix) = .ok (after_ ++ suffix) ∧ FlowTasks allowed after_ := by
  induction tasks with
  | nil => simp [loopDepth] at depth
  | cons task rest ih =>
    cases task with
    | loopNext prep condition ann body rank =>
      cases mode <;> refine ⟨_ :: rest,rfl,?_⟩
      all_goals simp_all [FlowTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,flowTaskCalls,flowCalls,
        tasksScoped,prepTaskScoped,prepStmtScoped,loopReturns,loopDepth,Bool.and_eq_true,Bool.or_eq_true_iff]
    | stmt stmt | branch condition yes no | loopHead prep condition ann body previous
    | loopTest prep condition ann body previous | loopBreak ann =>
      all_goals have restLoops : loopReturns rest = true := valid.2.2.2
      all_goals have restDepth : 0 < loopDepth rest := depth
      all_goals have calls : rest.all (flowTaskCalls allowed) = true := (show flowTaskCalls allowed _ = true ∧ rest.all (flowTaskCalls allowed) = true by simpa only [List.all_cons,Bool.and_eq_true] using valid.2.1).2
      all_goals have scopeValid : tasksScoped rest = true := (show prepTaskScoped (loopDepth rest) _ = true ∧ tasksScoped rest = true by simpa only [tasksScoped,Bool.and_eq_true] using valid.2.2.1).2
      all_goals have restValid : FlowTasks allowed rest := ⟨returns_of_loopTail restLoops restDepth,calls,scopeValid,restLoops⟩
      all_goals obtain ⟨after_,exited,afterValid⟩ := ih restValid restDepth
      all_goals exact ⟨after_,exited,afterValid⟩

private theorem flow_exit_perform {p : Program} {c t : Config} {rest suffix : List Task} (mode : Bool)
    (valid : FlowTasks allowed (Task.stmt (if mode then .continueLoop else .breakLoop) :: rest))
    (actual : perform p {c with todo := .stmt (if mode then .continueLoop else .breakLoop) :: (rest ++ suffix)} = .ok (.next t)) :
    ∃ after_, t.todo = after_ ++ suffix ∧ FlowTasks allowed after_ := by
  have depth : 0 < loopDepth rest := by
    have check : 0 < loopDepth rest ∧ tasksScoped rest = true := by
      cases mode <;> simpa [FlowTasks,tasksScoped,prepTaskScoped,prepStmtScoped] using valid.2.2.1
    exact check.1
  have restValid : FlowTasks allowed rest := by
    cases mode <;> simp_all [FlowTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,flowTaskCalls,flowCalls,
      tasksScoped,prepTaskScoped,prepStmtScoped,loopReturns]
  obtain ⟨after_,exited,afterValid⟩ := loopExit_flow mode suffix restValid depth
  cases mode <;> simp only [Bool.false_eq_true,ite_false,ite_true,perform,performStmt,exited,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
  all_goals cases actual; exact ⟨after_,rfl,afterValid⟩

theorem flowTasks_perform
    (valid : FlowTasks allowed active) (todo : c.todo = active ++ suffix)
    (ordinary : ¬ FrameTransfer c) (next : step p c = .next t) :
    ∃ after_, t.todo = after_ ++ suffix ∧ FlowTasks allowed after_ := by
  have actual := perform_of_next next
  cases active with
  | nil => exact False.elim (flowTasks_nonempty valid rfl)
  | cons task rest =>
    cases task with
    | stmt stmt =>
      cases stmt
      case breakLoop =>
        have eta : {c with todo := .stmt .breakLoop :: (rest ++ suffix)} = c := by
          have h : c.todo = .stmt .breakLoop :: (rest ++ suffix) := by simpa only [List.cons_append] using todo
          rw [← h]
        exact flow_exit_perform (p := p) (c := c) false valid (by simpa only [Bool.false_eq_true,ite_false,eta] using actual)
      case continueLoop =>
        have eta : {c with todo := .stmt .continueLoop :: (rest ++ suffix)} = c := by
          have h : c.todo = .stmt .continueLoop :: (rest ++ suffix) := by simpa only [List.cons_append] using todo
          rw [← h]
        exact flow_exit_perform (p := p) (c := c) true valid (by simpa only [ite_true,eta] using actual)
      all_goals simp only [FrameTransfer,todo,List.cons_append] at ordinary
      all_goals try {exact False.elim (ordinary trivial)}
      all_goals simp only [perform,performStmt,todo,List.cons_append,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
      all_goals repeat' first
        | split at actual
        | simp only [Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.not_false,
            Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at actual
      all_goals try contradiction
      all_goals cases actual
      all_goals first
        | solve | refine ⟨rest,rfl,?_⟩; simp_all [FlowTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,flowTaskCalls,flowCalls,tasksScoped,prepTaskScoped,prepStmtScoped,loopReturns,loopDepth,Bool.and_eq_true,Bool.or_eq_true_iff]
        | solve | refine ⟨_ :: rest,rfl,?_⟩; simp_all [FlowTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,flowTaskCalls,flowCalls,tasksScoped,prepTaskScoped,prepStmtScoped,loopReturns,loopDepth,Bool.and_eq_true,Bool.or_eq_true_iff] <;> grind
        | solve | refine ⟨_ :: _ :: rest,rfl,?_⟩; simp_all [FlowTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,flowTaskCalls,flowCalls,tasksScoped,prepTaskScoped,prepStmtScoped,loopReturns,loopDepth,Bool.and_eq_true,Bool.or_eq_true_iff] <;> grind
    | branch condition yes no | loopHead prep condition ann body previous
    | loopTest prep condition ann body previous | loopNext prep condition ann body rank | loopBreak ann =>
      all_goals simp only [perform,todo,List.cons_append,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
      all_goals repeat' first
        | split at actual
        | simp only [Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.not_false,
            Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at actual
      all_goals try contradiction
      all_goals cases actual
      all_goals first
        | solve | refine ⟨rest,rfl,?_⟩; simp_all [FlowTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,flowTaskCalls,flowCalls,tasksScoped,prepTaskScoped,prepStmtScoped,loopReturns,loopDepth,Bool.and_eq_true,Bool.or_eq_true_iff]
        | solve | refine ⟨_ :: rest,rfl,?_⟩; simp_all [FlowTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,flowTaskCalls,flowCalls,tasksScoped,prepTaskScoped,prepStmtScoped,loopReturns,loopDepth,Bool.and_eq_true,Bool.or_eq_true_iff] <;> grind
        | solve | refine ⟨_ :: _ :: rest,rfl,?_⟩; simp_all [FlowTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,flowTaskCalls,flowCalls,tasksScoped,prepTaskScoped,prepStmtScoped,loopReturns,loopDepth,Bool.and_eq_true,Bool.or_eq_true_iff] <;> grind

theorem sync_flow_call_syntax {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (paired : Sync writes mutable i c d)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (returns : stmtReturns fn.body = true) (calls : flowCalls allowed fn.body = true)
    (scopeValid : prepStmtScoped 0 fn.body = true)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    allowed ⟨dst,name,args,site⟩ = true ∧ ∃ tail, tail ≠ [] ∧ rest = tail ++ i.frozen.todo := by
  have initial : ScopeInvariant i.frozen.frame i.frozen.todo (FlowTasks allowed)
      {i.frozen with todo := .stmt fn.body :: i.frozen.todo} := by
    refine ⟨fun _ => ⟨[.stmt fn.body],rfl,?_⟩,?_⟩
    · simpa [FlowTasks,List.any_cons,List.all_cons,prepTaskReturns,flowTaskCalls,tasksScoped,prepTaskScoped,loopDepth,loopReturns] using And.intro returns (And.intro calls scopeValid)
    · intro saved member same
      exact False.elim (invocation_callers_exclude i saved member same)
  obtain ⟨count,reached⟩ := paired.reached
  have current := (ScopeInvariant.steps (c := {i.frozen with todo := .stmt fn.body :: i.frozen.todo}) old (Nat.le_refl _)
    initial (fun _ => flowTasks_nonempty) (fun _ _ _ _ _ h => (flowTasks_call_tail h).1)
    (fun _ _ _ h todo transfer next => flowTasks_perform h todo transfer next) reached).current paired.frozenEffect.1
  obtain ⟨active,todo,valid⟩ := current
  cases active with
  | nil => exact False.elim (flowTasks_nonempty valid rfl)
  | cons task tail =>
    have heads := List.cons.inj (todo.symm.trans pending)
    rw [heads.1] at valid
    have facts := flowTasks_call_tail valid
    exact ⟨facts.2,tail,flowTasks_nonempty facts.1,heads.2.symm⟩

#print axioms sync_flow_call_syntax
end S4Shape.Callee
