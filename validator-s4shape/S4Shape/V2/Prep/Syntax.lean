import S4Shape.V2.Prep.AtEntry
import S4Shape.Callee.ControlNext

/-!
[inferred] A return remains above the entry continuation throughout a body
without loop exits. The same invariant records finite call signatures.
-- @ref LLP 0002.003#118-s4-the-route — recover actual vendor call discipline and a nonempty continuation from frozen reachability.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000
set_option linter.unusedSimpArgs false

structure CallSignature where
  destinations : List Name
  name : Name
  arguments : List CallArg
  site : Site

/-- Rightmost sequential statements and both branch arms return. Loop bodies
may return early, while every loop retains the enclosing return afterwards. -/
def stmtReturns : Stmt → Bool
  | .ret _ => true
  | .seq _ b => stmtReturns b
  | .ite _ _ yes no => stmtReturns yes && stmtReturns no
  | _ => false

def prepTaskReturns : Task → Bool
  | .stmt stmt => stmtReturns stmt
  | .branch _ yes no => stmtReturns yes && stmtReturns no
  | _ => false

def stmtCalls (allowed : CallSignature → Bool) : Stmt → Bool
  | .seq a b => stmtCalls allowed a && stmtCalls allowed b
  | .ite prep _ yes no => stmtCalls allowed prep && stmtCalls allowed yes && stmtCalls allowed no
  | .while prep _ _ body => stmtCalls allowed prep && stmtCalls allowed body
  | .call dst name args site => allowed ⟨dst,name,args,site⟩
  | .breakLoop | .continueLoop => false
  | _ => true

def taskCalls (allowed : CallSignature → Bool) : Task → Bool
  | .stmt stmt => stmtCalls allowed stmt
  | .branch _ yes no => stmtCalls allowed yes && stmtCalls allowed no
  | .loopHead prep _ _ body _ | .loopTest prep _ _ body _ | .loopNext prep _ _ body _ =>
    stmtCalls allowed prep && stmtCalls allowed body
  | .loopBreak _ => true

def SyntaxTasks (allowed : CallSignature → Bool) (tasks : List Task) : Prop :=
  tasks.any prepTaskReturns = true ∧ tasks.all (taskCalls allowed) = true

theorem syntaxTasks_nonempty (discipline : SyntaxTasks allowed tasks) : tasks ≠ [] := by
  intro empty
  simp only [SyntaxTasks,empty,List.any_nil,Bool.false_eq_true,false_and] at discipline

theorem syntaxTasks_call_tail (discipline : SyntaxTasks allowed (.stmt (.call dst name args site) :: tail)) :
    SyntaxTasks allowed tail ∧ allowed ⟨dst,name,args,site⟩ = true := by
  simpa [SyntaxTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskCalls,stmtCalls,and_comm,and_left_comm,and_assoc] using discipline

private theorem syntaxTasks_perform
    (discipline : SyntaxTasks allowed active) (todo : c.todo = active ++ suffix)
    (ordinary : ¬ FrameTransfer c) (next : step p c = .next t) :
    ∃ after_, t.todo = after_ ++ suffix ∧ SyntaxTasks allowed after_ := by
  have actual := perform_of_next next
  cases active with
  | nil => exact False.elim (syntaxTasks_nonempty discipline rfl)
  | cons task rest =>
    have good : taskCalls allowed task = true ∧ rest.all (taskCalls allowed) = true := by
      simpa only [SyntaxTasks,List.all_cons,Bool.and_eq_true] using discipline.2
    have returns : prepTaskReturns task = true ∨ rest.any prepTaskReturns = true := by
      simpa only [List.any_cons,Bool.or_eq_true_iff] using discipline.1
    cases task with
    | stmt stmt =>
      cases stmt <;> simp only [taskCalls,stmtCalls,Bool.and_eq_true] at good
      all_goals try {exact False.elim (Bool.noConfusion good.1)}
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
        | solve | refine ⟨rest,rfl,?_,?_⟩ <;> simp_all [SyntaxTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskCalls,stmtCalls,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind
        | solve | refine ⟨_ :: rest,rfl,?_,?_⟩ <;> simp_all [SyntaxTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskCalls,stmtCalls,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind
        | solve | refine ⟨_ :: _ :: rest,rfl,?_,?_⟩ <;> simp_all [SyntaxTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskCalls,stmtCalls,Bool.or_eq_true_iff,Bool.and_eq_true]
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
        | solve | refine ⟨rest,rfl,?_,?_⟩ <;> simp_all [SyntaxTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskCalls,stmtCalls,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind
        | solve | refine ⟨_ :: rest,rfl,?_,?_⟩ <;> simp_all [SyntaxTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskCalls,stmtCalls,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind
        | solve | refine ⟨_ :: _ :: rest,rfl,?_,?_⟩ <;> simp_all [SyntaxTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskCalls,stmtCalls,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind
structure ScopeSyntax (frame : Frame) (suffix : List Task) (allowed : CallSignature → Bool) (c : Config) : Prop where
  current : c.frame = frame → ∃ active, c.todo = active ++ suffix ∧ SyntaxTasks allowed active
  suspended : ∀ saved ∈ c.callers, saved.frame = frame →
    ∃ active, saved.rest = active ++ suffix ∧ SyntaxTasks allowed active

theorem ScopeSyntax.next (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (discipline : ScopeSyntax frame suffix allowed c) (next : step p c = .next t) :
    ScopeSyntax frame suffix allowed t := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest todo prepared =>
      obtain ⟨_,_,_,fn,_,_,_,_,_,callers⟩ := Frames.prepareCall_preserves p {c with todo := rest} t dst name args prepared
      have absent := old.not_prepared (c := {c with todo := rest}) bound prepared
      refine ⟨fun equal => False.elim (absent equal),?_⟩
      intro saved member same
      rw [callers] at member
      rcases List.mem_cons.mp member with rfl | member
      · obtain ⟨active,todoEq,tasks⟩ := discipline.current same
        cases active with
        | nil => exact False.elim (syntaxTasks_nonempty tasks rfl)
        | cons task tail =>
          have heads := List.cons.inj (todoEq.symm.trans todo)
          rw [heads.1] at tasks
          exact ⟨tail,heads.2.symm,(syntaxTasks_call_tail tasks).1⟩
      · exact discipline.suspended saved member same
    | returned es values rest todo evaluated returned | implicit todo void returned =>
      all_goals obtain ⟨saved,older,scope,_,_,_,frameEq,todoEq,callersEq⟩ := Frames.returnValues_next _ t _ returned
      all_goals refine ⟨?_,?_⟩
      all_goals try {intro same; rw [frameEq] at same; rw [todoEq]; exact discipline.suspended saved (by rw [scope]; simp) same}
      all_goals intro saved' member same
      all_goals apply discipline.suspended saved' _ same
      all_goals rw [scope]
      all_goals rw [callersEq] at member
      all_goals exact List.mem_cons_of_mem _ member
  · obtain ⟨frameEq,callersEq,_⟩ := Statements.preserves_frame transfer next
    refine ⟨?_,?_⟩
    · intro same
      obtain ⟨active,todo,tasks⟩ := discipline.current (frameEq.symm.trans same)
      exact syntaxTasks_perform tasks todo transfer next
    · intro saved member same
      exact discipline.suspended saved (by simpa only [callersEq] using member) same

theorem ScopeSyntax.steps (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (discipline : ScopeSyntax frame suffix allowed c) (path : Steps p count c t) :
    ScopeSyntax frame suffix allowed t := by
  induction path with
  | refl => exact discipline
  | cons first tail ih => exact ih (Nat.le_trans bound (step_nextCell_mono first)) (discipline.next old bound first)

theorem sync_call_syntax {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (paired : Sync writes mutable i c d)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (returns : stmtReturns fn.body = true) (calls : stmtCalls allowed fn.body = true)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    allowed ⟨dst,name,args,site⟩ = true ∧ ∃ tail, tail ≠ [] ∧ rest = tail ++ i.frozen.todo := by
  have initial : ScopeSyntax i.frozen.frame i.frozen.todo allowed
      {i.frozen with todo := .stmt fn.body :: i.frozen.todo} := by
    refine ⟨fun _ => ⟨[.stmt fn.body],rfl,?_,?_⟩,?_⟩
    · simpa only [List.any_cons,List.any_nil,Bool.or_false,prepTaskReturns] using returns
    · simpa only [List.all_cons,List.all_nil,Bool.and_true,taskCalls] using calls
    · intro saved member same
      exact False.elim (invocation_callers_exclude i saved member same)
  obtain ⟨count,reached⟩ := paired.reached
  have current := (ScopeSyntax.steps (c := {i.frozen with todo := .stmt fn.body :: i.frozen.todo}) old (Nat.le_refl _) initial reached).current paired.frozenEffect.1
  obtain ⟨active,todo,tasks⟩ := current
  cases active with
  | nil => exact False.elim (syntaxTasks_nonempty tasks rfl)
  | cons task tail =>
    have heads := List.cons.inj (todo.symm.trans pending)
    rw [heads.1] at tasks
    have facts := syntaxTasks_call_tail tasks
    exact ⟨facts.2,tail,syntaxTasks_nonempty facts.1,heads.2.symm⟩

#print axioms sync_call_syntax
end S4Shape.Callee
