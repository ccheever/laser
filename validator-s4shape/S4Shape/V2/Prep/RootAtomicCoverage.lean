import S4Shape.V2.Prep.RootPhysicalCoverage

-- @ref LLP 0002.003#118-s4-the-route — an isolated named call has exactly one source call cut in the parent activation; reuse its original admission for the entire checked call execution.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

def rootAnyCall : Stmt → Bool
  | .call .. => true
  | _ => false

theorem root_atomic_tail_certificate : RootFlowCallTails rootAnyCall (fun _ => false)
    [.stmt (.call dst name args site),.stmt (.ret [])] := by
  simp [RootFlowCallTails,FlowTasks,rootTasksCallTails,rootTaskCallTails,rootStmtCallTails,
    rootAnyCall,flowTaskCalls,flowCalls,prepTaskReturns,stmtReturns,tasksScoped,prepTaskScoped,
    prepStmtScoped,loopDepth,loopReturns]

theorem root_atomic_call_covered {c t : Config} (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt (.call dst name args site) :: c.todo})
    (callers : c.callers = [])
    (checked : CoreRules.Checked lexerS3 a (.call dst name args site) {c with todo := []} .normal [] t)
    (effect : Effect LaserFragment.fn_935 {c with todo := []} t (rootWrites a))
    (facts : RootCallAdmissions a entry (outerSuffix entry.todo {c with todo := .stmt (.call dst name args site) :: c.todo})) :
    RootCoveredPath a entry {c with todo := .stmt (.call dst name args site) :: c.todo} (outerSuffix c.todo t) := by
  let initial := {c with todo := [.stmt (.call dst name args site)]}
  have cFrame : c.frame = entry.frame := source.choose_spec.2
  have old : OldActivation lexerS3 c.frame entry.state.nextCell := by
    simpa only [cFrame] using root_oldActivation (root_pre_ready pre)
  have bound : entry.state.nextCell ≤ c.state.nextCell := by
    have counter := steps_nextCell_mono source.choose_spec.1
    exact counter
  have entryCallers : entry.callers = [] := by
    obtain ⟨_,m,contract,started⟩ := pre
    rw [RootSplit.Init.entry_config started]
    rfl
  have initialEq : outerSuffix c.todo {c with todo := []} = c := by
    cases c
    simp_all [outerSuffix,outerCallers]
  have actualChecked := root_checked_outerSuffix (suffix := c.todo) checked
  rw [initialEq] at actualChecked
  have actualEffect := root_effect_outerSuffix (suffix := c.todo) effect
  rw [initialEq] at actualEffect
  have steps : Steps lexerS3 checked.count {c with todo := .stmt (.call dst name args site) :: c.todo} (outerSuffix c.todo t) := by
    simpa only [outerSuffix_cons,initialEq] using steps_outerSuffix (suffix := c.todo) checked.segment.path
  refine ⟨⟨actualChecked.count,actualChecked.segment.path,actualChecked.safe,actualChecked.immutable,actualEffect⟩,
    checked.count,steps,?_⟩
  intro current k reached before same scope
  have currentCallers : current.callers = [] := scope.trans entryCallers
  have equalAtCall : ∀ dst' name' args' site' rest, current.todo = .stmt (.call dst' name' args' site') :: rest →
      current = outerSuffix entry.todo {c with todo := .stmt (.call dst name args site) :: c.todo} := by
    intro dst' name' args' site' rest pending
    let suffix := c.todo ++ entry.todo
    obtain ⟨localC,tail,localPath,equal,localCallers,localPending⟩ := root_local_pending_prefix checked.segment.path
      (suffix := suffix)
      (by simpa only [suffix,outerSuffix,callers,outerCallers,List.isEmpty_nil,ite_true,List.cons_append,List.nil_append] using reached)
      before currentCallers pending
    have localEq := root_local_call_unique (initial := initial) (sentinel := [.stmt (.ret [])])
      (target := rootAnyCall) (future := fun _ => false) old bound callers root_atomic_tail_certificate
      localPath (Steps.refl initial) (by simpa only [equal,outerSuffix] using same.trans cFrame.symm)
      rfl localCallers callers localPending (show initial.todo = .stmt (.call dst name args site) :: [] from rfl)
      (by rfl) (by rfl) rfl rfl
    rw [equal,localEq]
    simp only [initial,suffix,outerSuffix,callers,List.isEmpty_nil,ite_true,outerCallers,List.cons_append,List.nil_append]
  constructor
  · intro dst' args' site' rest pending
    rw [equalAtCall _ _ _ _ _ pending]
    exact facts.trimmed _ _ _ _ (equalAtCall _ _ _ _ _ pending ▸ pending)
  · intro dst' args' site' rest pending
    rw [equalAtCall _ _ _ _ _ pending]
    exact facts.declaration _ _ _ _ (equalAtCall _ _ _ _ _ pending ▸ pending)
  · intro dst' args' site' rest pending
    rw [equalAtCall _ _ _ _ _ pending]
    exact facts.scan _ _ _ _ (equalAtCall _ _ _ _ _ pending ▸ pending)
  · intro dst' args' site' rest pending
    rw [equalAtCall _ _ _ _ _ pending]
    exact facts.emit _ _ _ _ (equalAtCall _ _ _ _ _ pending ▸ pending)

#print axioms root_atomic_call_covered
end S4Shape.Callee
