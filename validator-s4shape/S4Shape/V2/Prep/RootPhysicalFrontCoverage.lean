import S4Shape.V2.Prep.RootIsolatedSegments
import S4Shape.V2.Prep.RootTrimLocal

-- @ref LLP 0002.003#118-s4-the-route — cover every call in the physical-line front by isolated S3 execution, sharing the proved trim checkpoint and byte-site syntax.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootPhysical Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

def rootPhysicalCalls (sig : CallSignature) : Bool := decide (sig.name = "at" ∨ sig.name = "trimmed_end")

theorem root_physical_call_certificate : FlowTasks rootPhysicalCalls
    ([.stmt (left body)] ++ rootLocalSentinel) := by
  unfold FlowTasks
  repeat' constructor
  all_goals decide +kernel

theorem root_physical_front_covered (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt (left body) :: c.todo})
    (ready : Ready a s count [] c) (line : s.line ≤ s.base) (inside : s.base < a.n) :
    ∃ t exit_ finish next, SegmentRun a (left body) c exit_ t ∧
      RootCoveredPath a entry {c with todo := .stmt (left body) :: c.todo} t ∧
      finish ≤ next ∧ next ≤ a.n ∧ s.base < next ∧ Routed a (raised s) count finish next exit_ t := by
  let base := {c with todo := []}
  obtain ⟨last,exit_,finish,next,localRun,finishNext,nextBound,advance,routed⟩ :=
    front_checked a (helper_summaries a) base s count (ready_stable _ _ ready) line inside
  let t := outerSuffix c.todo last
  have callerC : c.callers = [] := ready.1.2.2.1
  have callerT : last.callers = [] := localRun.callers.trans callerC
  have run : SegmentRun a (left body) c exit_ t := root_segmentRun_extend callerC localRun
  have steps : Steps lexerS3 localRun.checked.count {c with todo := .stmt (left body) :: c.todo} t := by
    simpa only [base,t,outerSuffix,callerC,outerCallers,List.isEmpty_nil,ite_true,List.cons_append,List.nil_append] using
      steps_outerSuffix (suffix := c.todo) localRun.checked.segment.path
  have frameC : c.frame = entry.frame := source.choose_spec.2
  have old : OldActivation lexerS3 c.frame entry.state.nextCell := by
    simpa only [frameC] using root_oldActivation (root_pre_ready pre)
  have initialBound : entry.state.nextCell ≤ c.state.nextCell := by
    have bound := steps_nextCell_mono source.choose_spec.1
    exact bound
  have entryCallers : entry.callers = [] := by
    obtain ⟨_,m,contract,started⟩ := pre
    rw [RootSplit.Init.entry_config started]
    rfl
  have covered : RootPathCovered a entry {c with todo := .stmt (left body) :: c.todo} localRun.checked.count := by
    intro current k reached before same callers
    have scope : current.callers = [] := callers.trans entryCallers
    obtain ⟨globalCount,globalReached⟩ := source.extended pre reached
    let suffix := c.todo ++ entry.todo
    have localize : ∀ dst name args site rest, current.todo = .stmt (.call dst name args site) :: rest →
        ∃ localC tail, Steps lexerS3 k {c with todo := [.stmt (left body)]} localC ∧
          current = outerSuffix suffix localC ∧ localC.callers = [] ∧
          localC.todo = .stmt (.call dst name args site) :: tail := by
      intro dst name args site rest pending
      apply root_local_pending_prefix localRun.checked.segment.path (suffix := suffix) ?_ before scope pending
      simpa only [base,suffix,outerSuffix,callerC,outerCallers,List.isEmpty_nil,ite_true,List.cons_append,List.nil_append] using reached
    have policy : ∀ dst name args site rest, current.todo = .stmt (.call dst name args site) :: rest →
        rootPhysicalCalls ⟨dst,name,args,site⟩ = true := by
      intro dst name args site rest pending
      obtain ⟨localC,tail,path,equal,scope,call⟩ := localize _ _ _ _ _ pending
      exact root_local_call_policy (initial := {c with todo := [.stmt (left body)]})
        (sentinel := rootLocalSentinel) old initialBound callerC scope root_physical_call_certificate
        path (by simpa only [equal,outerSuffix] using same.trans frameC.symm) call
    constructor
    · intro dst args site rest pending
      obtain ⟨localC,tail,path,equal,scope,call⟩ := localize _ _ _ _ _ pending
      obtain ⟨physical,localTail,localTodo,read0,read1,lower,upper⟩ := root_trim_local_arguments ready line inside old initialBound
        path (by simpa only [equal,outerSuffix] using same.trans frameC.symm) scope call
      have actualTodo : current.todo = .stmt trimCall :: (localTail ++ suffix) := by
        simp only [equal,outerSuffix,scope,List.isEmpty_nil,ite_true,localTodo,List.cons_append]
      apply sizeSiteFacts_of_arguments .trim (root_source_policy pre globalReached same)
      refine ⟨"$callArgument67","$callArgument68","$callResult69",⟨"lexer.lsr",215,15,[]⟩,_,s.base,physical,actualTodo,?_,?_,lower,upper⟩
      · simpa only [equal,outerSuffix] using read0
      · simpa only [equal,outerSuffix] using read1
    · intro dst args site rest pending
      have accepted := policy _ _ _ _ _ pending
      cases accepted
    · intro dst args site rest pending
      have accepted := policy _ _ _ _ _ pending
      cases accepted
    · intro dst args site rest pending
      have accepted := policy _ _ _ _ _ pending
      cases accepted
  have routed' : Routed a (raised s) count finish next exit_ t := by
    rcases routed with ⟨exitEq,after⟩ | ⟨exitEq,pos,tab,lower,upper,space,comment,after⟩
    · refine Or.inl ⟨exitEq,?_⟩
      simpa only [t,outerSuffix,callerT,outerCallers,List.isEmpty_nil,ite_true] using ready_stable last (last.todo ++ c.todo) after
    · refine Or.inr ⟨exitEq,pos,tab,lower,upper,space,comment,?_⟩
      simpa only [t,outerSuffix,callerT,outerCallers,List.isEmpty_nil,ite_true] using ready_stable last (last.todo ++ c.todo) after
  exact ⟨t,exit_,finish,next,run,⟨run.path ready.1.2.1,_,steps,covered⟩,finishNext,nextBound,advance,routed'⟩

#print axioms root_physical_front_covered
end S4Shape.Callee
