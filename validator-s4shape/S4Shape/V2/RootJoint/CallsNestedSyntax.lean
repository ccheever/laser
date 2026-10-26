import S4Shape.V2.RootJoint.CallsNestedCallers
import S4Shape.Callee.LiteWireCallSyntax

-- @ref LLP 0002.003#118-s4-the-route — derive nested caller transport's exclusion condition from literal call syntax, including calls and returns inside scan.
namespace S4Shape.V2.RootJoint.CallsNestedCallers
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open S4Shape.Callee
open S4Shape.Callee.LiteWire (taskCalls)
open Hoare.Symbolic (bind_ok)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def TasksApart (saved : List Caller) (tasks : List Task) : Prop :=
  ∀ task ∈ tasks, ∀ name ∈ taskCalls task, DisjointCall saved name

private theorem tasks_tail (apart : TasksApart saved (task :: rest)) : TasksApart saved rest :=
  fun t member => apart t (List.mem_cons_of_mem _ member)

private theorem tasks_cons : TasksApart saved (task :: rest) ↔
    (∀ name ∈ taskCalls task, DisjointCall saved name) ∧ TasksApart saved rest := by
  constructor
  · intro apart; exact ⟨apart task (by simp),tasks_tail apart⟩
  · rintro ⟨head,tail⟩ t member; rcases List.mem_cons.mp member with rfl|member
    · exact head
    · exact tail t member

private theorem tasks_loopExit (apart : TasksApart saved before) (exited : loopExit mode before = .ok after_) :
    TasksApart saved after_ := by
  induction before with
  | nil => cases exited
  | cons task rest ih =>
    have tail := tasks_tail apart
    cases task <;> try exact ih tail exited
    case loopNext prep cond ann body rank =>
      simp only [loopExit] at exited
      cases mode <;> cases exited
      all_goals simp only [Bool.false_eq_true,Bool.true_eq,ite_false,ite_true]
      · intro task member name used
        rcases List.mem_cons.mp member with rfl|member
        · cases used
        · exact tail task member name used
      · simpa only [tasks_cons,taskCalls] using apart

structure Apart (saved : List Caller) (c : Config) : Prop where
  current : TasksApart saved c.todo
  suspended : ∀ caller ∈ c.callers, TasksApart saved caller.rest

def BodiesApart (p : Program) (saved : List Caller) : Prop :=
  ∀ name fn, p.function name = .ok fn → TasksApart saved [.stmt fn.body]

private theorem returned_apart (apart : Apart saved c) (returned : returnValues c vs = .ok (.next d)) : Apart saved d := by
  obtain ⟨caller,older,scope,_,_,_,_,todo,callers⟩ := Frames.returnValues_next c d vs returned
  refine ⟨todo ▸ apart.suspended caller (by rw [scope]; simp),?_⟩
  intro other member
  exact apart.suspended other (by rw [scope]; rw [callers] at member; exact List.mem_cons_of_mem _ member)

private theorem statement_apart (bodies : BodiesApart p saved) (apart : Apart saved c)
    (allowed : ∀ name ∈ Showcase.FragmentV1.calls stmt, DisjointCall saved name)
    (actual : performStmt p c stmt = .ok (.next d)) : Apart saved d := by
  have current := apart.current
  cases stmt with
  | call dst name args site =>
    obtain ⟨entered,prepared,done⟩ := bind_ok.mp actual
    cases done
    obtain ⟨_,_,_,fn,lookup,_,_,_,todo,callers⟩ := Frames.prepareCall_preserves p c d dst name args prepared
    refine ⟨todo ▸ bodies name fn lookup,?_⟩
    intro caller member
    rw [callers] at member
    rcases List.mem_cons.mp member with rfl|member
    · exact apart.current
    · exact apart.suspended caller member
  | ret es =>
    obtain ⟨values,evaluated,returned⟩ := bind_ok.mp actual
    exact returned_apart apart returned
  | breakLoop | continueLoop =>
    all_goals obtain ⟨tasks,exited,done⟩ := bind_ok.mp actual
    all_goals cases done
    all_goals exact ⟨tasks_loopExit apart.current exited,apart.suspended⟩
  | _ =>
    all_goals simp only [performStmt,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
    all_goals repeat' (split at actual <;> (try contradiction))
    all_goals cases actual
    all_goals refine ⟨?_,apart.suspended⟩
    all_goals simp only [tasks_cons,taskCalls,Showcase.FragmentV1.calls,List.mem_append] at allowed ⊢
    all_goals grind

theorem Apart.next (bodies : BodiesApart p saved) (apart : Apart saved c) (next : step p c = .next d) : Apart saved d := by
  have actual := perform_of_next next
  cases todo : c.todo with
  | nil =>
    have emptyResults : c.frame.results.isEmpty = true := by
      by_cases empty : c.frame.results.isEmpty = true
      · exact empty
      · simp [perform,todo,empty] at actual
    cases callers : c.callers with
    | nil => simp only [perform,todo,emptyResults,callers,List.isEmpty_nil,ite_true] at actual; cases actual
    | cons caller older =>
      have returned : returnValues c [] = .ok (.next d) := by
        simpa only [perform,todo,emptyResults,callers,List.isEmpty_cons,ite_true,Bool.false_eq_true,ite_false] using actual
      exact returned_apart apart returned
  | cons task rest =>
    have tail : Apart saved {c with todo := rest} := ⟨tasks_tail (todo ▸ apart.current),apart.suspended⟩
    have tailCurrent := tail.current
    have head : ∀ name ∈ taskCalls task, DisjointCall saved name := apart.current task (by rw [todo]; simp)
    cases task with
    | stmt stmt =>
      have executed : performStmt p {c with todo := rest} stmt = .ok (.next d) := by simpa only [perform,todo] using actual
      exact statement_apart bodies tail head executed
    | _ =>
      all_goals simp only [perform,todo,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
      all_goals repeat' (split at actual <;> (try contradiction))
      all_goals cases actual
      all_goals refine ⟨?_,apart.suspended⟩
      all_goals simp only [tasks_cons,taskCalls,Showcase.FragmentV1.calls,List.mem_append] at head ⊢
      all_goals grind

theorem Apart.steps (bodies : BodiesApart p saved) (apart : Apart saved c) (path : Steps p n c d) : Apart saved d := by
  induction path with
  | refl => exact apart
  | cons first rest ih => exact ih (apart.next bodies first)

theorem disjoint_through (bodies : BodiesApart p saved) (apart : Apart saved c) : DisjointThrough p saved n c := by
  intro k middle _ prefix_ dst name args site rest pending
  have inv := apart.steps bodies prefix_
  exact inv.current (.stmt (.call dst name args site)) (by rw [pending]; simp) name (by simp [taskCalls,Showcase.FragmentV1.calls])

#print axioms disjoint_through
end S4Shape.V2.RootJoint.CallsNestedCallers
