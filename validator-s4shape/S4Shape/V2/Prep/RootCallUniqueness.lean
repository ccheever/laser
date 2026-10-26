import S4Shape.V2.Prep.RootCoverage
import S4Shape.V2.Prep.RootFlowAfterTarget

-- @ref LLP 0002.003#118-s4-the-route — compare source calls in an isolated stage by finite continuation certificates rather than whole-function normalization.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768

theorem root_selected_call_unique
    (old : OldActivation lexerS3 initial.frame limit)
    (bound : limit ≤ initial.state.nextCell)
    (callers : initial.callers = [])
    (certificate : RootFlowCallTails target future initial.todo)
    (first : Steps lexerS3 n initial c) (second : Steps lexerS3 m initial d)
    (frameC : c.frame = initial.frame) (frameD : d.frame = initial.frame)
    (callC : c.todo = .stmt (.call dst name args site) :: rest)
    (callD : d.todo = .stmt (.call dst' name' args' site') :: rest')
    (selectedC : target (.call dst name args site) = true)
    (selectedD : target (.call dst' name' args' site') = true)
    (excludedC : future ⟨dst,name,args,site⟩ = false)
    (excludedD : future ⟨dst',name',args',site'⟩ = false) : c = d := by
  have old' : OldActivation lexerS3 initial.frame initial.state.nextCell := by
    obtain ⟨fn,lookup,b,member,owned,small⟩ := old
    exact ⟨fn,lookup,b,member,owned,Nat.lt_of_lt_of_le small bound⟩
  have exclude : ∀ saved ∈ initial.callers, saved.frame ≠ initial.frame := by simp [callers]
  have start : ScopeInvariant initial.frame [] (RootFlowCallTails target future) initial := by
    refine ⟨fun _ => ⟨initial.todo,by simp,certificate⟩,?_⟩
    simp [callers]
  by_cases less : n < m
  · have discipline := root_flowCallTails_steps old bound start first
    have heads := root_flowAfterTarget_call old
      (Nat.le_trans bound (steps_nextCell_mono first)) discipline frameC
      (current_callers_exclude old' exclude first frameC) callC selectedC
      (by omega) (cancel_prefix first second (by omega)) frameD callD
    rw [excludedD] at heads
    cases heads
  · by_cases greater : m < n
    · have discipline := root_flowCallTails_steps old bound start second
      have heads := root_flowAfterTarget_call old
        (Nat.le_trans bound (steps_nextCell_mono second)) discipline frameD
        (current_callers_exclude old' exclude second frameD) callD selectedD
        (by omega) (cancel_prefix second first (by omega)) frameC callC
      rw [excludedC] at heads
      cases heads
    · have equal : n = m := by omega
      subst m
      exact source_same_count first second

theorem outerSuffix_injective_on_root
    (callersC : c.callers = []) (callersD : d.callers = [])
    (equal : outerSuffix suffix c = outerSuffix suffix d) : c = d := by
  have frames := congrArg Config.frame equal
  have states := congrArg Config.state equal
  have todos := congrArg Config.todo equal
  simp only [outerSuffix,callersC,callersD,List.isEmpty_nil,ite_true] at frames states todos
  have todo : c.todo = d.todo := List.append_cancel_right todos
  cases c
  cases d
  simp_all

theorem root_local_call_unique
    (old : OldActivation lexerS3 initial.frame limit)
    (bound : limit ≤ initial.state.nextCell) (callers : initial.callers = [])
    (certificate : RootFlowCallTails target future (initial.todo ++ sentinel))
    (first : Steps lexerS3 n initial c) (second : Steps lexerS3 m initial d)
    (frameC : c.frame = initial.frame) (frameD : d.frame = initial.frame)
    (callersC : c.callers = []) (callersD : d.callers = [])
    (callC : c.todo = .stmt (.call dst name args site) :: rest)
    (callD : d.todo = .stmt (.call dst' name' args' site') :: rest')
    (selectedC : target (.call dst name args site) = true)
    (selectedD : target (.call dst' name' args' site') = true)
    (excludedC : future ⟨dst,name,args,site⟩ = false)
    (excludedD : future ⟨dst',name',args',site'⟩ = false) : c = d := by
  apply outerSuffix_injective_on_root callersC callersD (suffix := sentinel)
  apply root_selected_call_unique (initial := outerSuffix sentinel initial)
    (c := outerSuffix sentinel c) (d := outerSuffix sentinel d)
    old bound (by simp [outerSuffix,callers,outerCallers])
    (by simpa only [outerSuffix,callers,List.isEmpty_nil,ite_true] using certificate)
    (steps_outerSuffix first) (steps_outerSuffix second) frameC frameD
    (dst := dst) (name := name) (args := args) (site := site)
    (dst' := dst') (name' := name') (args' := args') (site' := site')
    (rest := rest ++ sentinel) (rest' := rest' ++ sentinel)
  · simp only [outerSuffix,callersC,List.isEmpty_nil,ite_true,callC,List.cons_append]
  · simp only [outerSuffix,callersD,List.isEmpty_nil,ite_true,callD,List.cons_append]
  · exact selectedC
  · exact selectedD
  · exact excludedC
  · exact excludedD

#print axioms root_selected_call_unique
#print axioms root_local_call_unique
end S4Shape.Callee
