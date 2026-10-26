import S4Shape.V2.Prep.RootCallUniqueness
import S4Shape.V2.Prep.RootActivation

-- @ref LLP 0002.003#118-s4-the-route — localize actual bounded source prefixes to isolated S3 stage executions while preserving complete configurations.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

theorem root_steps_take (path : Steps p total initial final) (bound : count ≤ total) :
    ∃ c, Steps p count initial c := by
  induction count generalizing total initial with
  | zero => exact ⟨initial,.refl _⟩
  | succ count ih =>
    cases path with
    | refl => omega
    | cons first tail =>
      obtain ⟨c,prefix_⟩ := ih tail (by omega)
      exact ⟨c,.cons first prefix_⟩

theorem root_localize_prefix
    (localPath : Steps lexerS3 total initial final)
    (actual : Steps lexerS3 count (outerSuffix suffix initial) c) (bound : count ≤ total) :
    ∃ localC, Steps lexerS3 count initial localC ∧ c = outerSuffix suffix localC := by
  obtain ⟨localC,prefix_⟩ := root_steps_take localPath bound
  exact ⟨localC,prefix_,source_same_count actual (steps_outerSuffix prefix_)⟩

theorem root_outerSuffix_callers (equal : (outerSuffix suffix c).callers = []) : c.callers = [] := by
  cases callers : c.callers with
  | nil => rfl
  | cons saved older => cases older <;> simp [outerSuffix,callers,outerCallers] at equal

theorem root_outerSuffix_call
    (callers : (outerSuffix (task :: suffix) c).callers = [])
    (notCall : ∀ dst name args site, task ≠ .stmt (.call dst name args site))
    (pending : (outerSuffix (task :: suffix) c).todo = .stmt (.call dst name args site) :: rest) :
    ∃ tail, c.todo = .stmt (.call dst name args site) :: tail := by
  have scope := root_outerSuffix_callers callers
  simp only [outerSuffix,scope,List.isEmpty_nil,ite_true] at pending
  cases todo : c.todo with
  | nil =>
    have head := (List.cons.inj (by simpa only [todo,List.nil_append] using pending)).1
    exact False.elim (notCall _ _ _ _ head)
  | cons first tail =>
    have head := (List.cons.inj (by simpa only [todo,List.cons_append] using pending)).1
    exact ⟨tail,by rw [head]⟩

theorem root_local_pending_prefix
    (localPath : Steps lexerS3 total initial final)
    (actual : Steps lexerS3 count (outerSuffix suffix initial) c) (bound : count < total)
    (callers : c.callers = [])
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    ∃ localC tail, Steps lexerS3 count initial localC ∧ c = outerSuffix suffix localC ∧ localC.callers = [] ∧
      localC.todo = .stmt (.call dst name args site) :: tail := by
  obtain ⟨localC,prefix_,equal⟩ := root_localize_prefix localPath actual (Nat.le_of_lt bound)
  have scope : localC.callers = [] := root_outerSuffix_callers (equal ▸ callers)
  have nonempty : localC.todo ≠ [] := by
    intro empty
    have remaining := cancel_prefix prefix_ localPath (Nat.le_of_lt bound)
    obtain ⟨after_,next⟩ := next_of_steps_positive (by omega) remaining
    have performed := perform_of_next next
    simp only [perform,empty,scope,List.isEmpty_nil,ite_true] at performed
    split at performed <;> cases performed
  obtain ⟨first,tail,todo⟩ := List.exists_cons_of_ne_nil nonempty
  have head : first = .stmt (.call dst name args site) := by
    have tasks := congrArg Config.todo equal
    simp only [outerSuffix,scope,List.isEmpty_nil,ite_true,todo,List.cons_append,pending] at tasks
    exact (List.cons.inj tasks).1.symm
  exact ⟨localC,tail,prefix_,equal,scope,by rw [todo,head]⟩

theorem root_local_call_policy
    (old : OldActivation lexerS3 initial.frame limit) (bound : limit ≤ initial.state.nextCell)
    (callers : initial.callers = []) (scope : c.callers = [])
    (certificate : FlowTasks allowed (initial.todo ++ sentinel))
    (reached : Steps lexerS3 n initial c) (same : c.frame = initial.frame)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) : allowed ⟨dst,name,args,site⟩ = true := by
  have start : ScopeInvariant initial.frame [] (FlowTasks allowed) (outerSuffix sentinel initial) := by
    refine ⟨fun _ => ⟨initial.todo ++ sentinel,?_,certificate⟩,?_⟩
    · simp only [outerSuffix,callers,List.isEmpty_nil,ite_true,List.append_nil]
    · intro saved member _
      simp only [outerSuffix,callers,outerCallers,List.not_mem_nil] at member
  have endScope := ScopeInvariant.steps (c := outerSuffix sentinel initial) old bound start (fun _ => flowTasks_nonempty)
    (fun _ _ _ _ _ h => (flowTasks_call_tail h).1)
    (fun _ _ _ h todo transfer next => flowTasks_perform h todo transfer next)
    (steps_outerSuffix (suffix := sentinel) reached)
  obtain ⟨active,todo,valid⟩ := endScope.current same
  have pending' : (outerSuffix sentinel c).todo = .stmt (.call dst name args site) :: (rest ++ sentinel) := by
    simp only [outerSuffix,scope,List.isEmpty_nil,ite_true,pending,List.cons_append]
  cases active with
  | nil => exact False.elim (flowTasks_nonempty valid rfl)
  | cons task tail =>
    have heads := List.cons.inj (todo.symm.trans pending')
    rw [heads.1] at valid
    exact (flowTasks_call_tail valid).2

#print axioms root_localize_prefix
end S4Shape.Callee
