import S4Shape.V2.Prep.CallShapes
import S4Shape.V2.Prep.VendorSource
import S4Shape.V2.Entry

-- @ref LLP 0002.003#118-s4-the-route — derive finite source call policies directly from the original precondition and prefix, independently of any paired target.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384

 theorem source_seq_step {left right : Stmt} (pending : c.todo = .stmt (.seq left right) :: rest) :
    step lexerS3 c = .next {c with todo := .stmt left :: .stmt right :: rest} := by
  have law := step_seq lexerS3 {c with todo := rest} left right
  rwa [Split.restore_todo pending] at law

 theorem source_flow_call_syntax
    (ready : FrameReady fn entry) (old : OldActivation lexerS3 entry.frame entry.state.nextCell)
    (returns : stmtReturns fn.body = true) (calls : flowCalls allowed fn.body = true)
    (scopeValid : prepStmtScoped 0 fn.body = true)
    (reached : Steps lexerS3 count {entry with todo := .stmt fn.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    allowed ⟨dst,name,args,site⟩ = true ∧ ∃ tail, tail ≠ [] ∧ rest = tail ++ entry.todo := by
  have initial : ScopeInvariant entry.frame entry.todo (FlowTasks allowed)
      {entry with todo := .stmt fn.body :: entry.todo} := by
    refine ⟨fun _ => ⟨[.stmt fn.body],rfl,?_⟩,?_⟩
    · simpa [FlowTasks,List.any_cons,List.all_cons,prepTaskReturns,flowTaskCalls,tasksScoped,prepTaskScoped,loopDepth,loopReturns]
        using And.intro returns (And.intro calls scopeValid)
    · intro saved member same
      exact False.elim (ready_callers_exclude ready saved member same)
  have current := (ScopeInvariant.steps (c := {entry with todo := .stmt fn.body :: entry.todo}) old (Nat.le_refl _) initial
    (fun _ => flowTasks_nonempty) (fun _ _ _ _ _ h => (flowTasks_call_tail h).1)
    (fun _ _ _ h todo transfer next => flowTasks_perform h todo transfer next) reached).current same
  obtain ⟨active,todo,valid⟩ := current
  cases active with
  | nil => exact False.elim (flowTasks_nonempty valid rfl)
  | cons task tail =>
    have heads := List.cons.inj (todo.symm.trans pending)
    rw [heads.1] at valid
    have facts := flowTasks_call_tail valid
    exact ⟨facts.2,tail,flowTasks_nonempty facts.1,heads.2.symm⟩

 theorem root_pre_ready (pre : RootPre a entry) : FrameReady LaserFragment.fn_935 entry := by
  obtain ⟨_,m,contract,started⟩ := pre
  obtain ⟨c,started',prepared⟩ := V2.frozen_prepared a m
  have same : c = entry := Except.ok.inj (started'.symm.trans started)
  subst c
  exact prepared.ready

 theorem root_source_policy (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame) : SourceCallPolicy LaserFragment.fn_935 [] rootCallNames entry c := by
  have ready := root_pre_ready pre
  intro dst name args site rest pending
  exact source_flow_call_syntax ready (root_oldActivation ready) root_returns_certificate root_call_policy_certificate root_scoped_certificate reached same pending

 theorem scan_source_policy (pre : ScanPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} c)
    (same : c.frame = entry.frame) : SourceCallPolicy LaserFragment.fn_934 scanMutable scanCallNames entry c := by
  obtain ⟨s,start,finish,available,entryReady,ready,inputs⟩ := pre
  intro dst name args site rest pending
  exact source_flow_call_syntax entryReady.2 (scan_oldActivation entryReady.2) scan_returns_certificate scan_call_policy_certificate
    scan_scoped_certificate reached same pending

#print axioms root_source_policy
#print axioms scan_source_policy
end S4Shape.Callee
