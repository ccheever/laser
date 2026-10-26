import S4Shape.V2.Prep.OuterSteps
import S4Shape.Callee.Root
import S4Shape.V2.Prep.RootResources

-- @ref LLP 0002.003#118-s4-the-route — obtain the root's scope-local frozen execution by transporting S3's completed run through the existing entry continuation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

 theorem prep_root_frozen : FrozenReturns LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) [] := by
  intro a c pre
  obtain ⟨frozen⟩ := V2.RootProgress.frozen_completion a c pre
  have complete : (run lexerS3 frozen.fuel c).outcome ≠ .exhausted := by
    rw [frozen.run,frozen.returned]
    intro impossible
    cases impossible
  obtain ⟨count,before,out,final,bound,path,halt,result⟩ := completed_path lexerS3 frozen.fuel c complete
  have resultEq : (⟨out,final⟩ : Result) = frozen.result := result.symm.trans frozen.run
  have returned : out = .returned frozen.values := (congrArg Result.outcome resultEq).trans frozen.returned
  subst out
  obtain ⟨es,rest,pending,evaluated,beforeCallers,finalEq⟩ := Boundary.step_returned lexerS3 before final frozen.values halt
  have entryTodo : c.todo = [.stmt LaserFragment.fn_935.body] := by
    obtain ⟨_,m,contract,entry⟩ := pre
    rw [RootSplit.Init.entry_config entry]
    rfl
  have entryCallers : c.callers = [] := by
    obtain ⟨_,m,contract,entry⟩ := pre
    rw [RootSplit.Init.entry_config entry]
    rfl
  have initial : outerSuffix c.todo c = {c with todo := .stmt LaserFragment.fn_935.body :: c.todo} := by
    simp only [outerSuffix,entryCallers,outerCallers,List.isEmpty_nil,ite_true,entryTodo,List.cons_append,List.nil_append]
  let endpoint := outerSuffix c.todo before
  have transported : Steps lexerS3 count {c with todo := .stmt LaserFragment.fn_935.body :: c.todo} endpoint := by
    rw [← initial]
    exact steps_outerSuffix path
  have effect := V2.RootMemory.frozen_effect a c frozen.fuel frozen.result pre frozen.run frozen.values frozen.returned
  have configEq : final = frozen.result.config := congrArg Result.config resultEq
  rw [← configEq,finalEq] at effect
  have endpointEffect : Effect LaserFragment.fn_935 c endpoint (rootWrites a) [] := by
    simpa only [Effect,endpoint,outerSuffix,beforeCallers,outerCallers] using effect
  have immutable : ImmutablePreserved lexerS3 a c.state.mem endpoint.state.mem := by
    have equal : frozen.result.config.state.mem = before.state.mem := by rw [←configEq,finalEq]
    simpa only [endpoint,outerSuffix,equal] using frozen.immutable
  refine ⟨⟨frozen.values,endpoint,count,?_,?_,immutable,endpointEffect⟩⟩
  · refine .returned (rest := rest ++ c.todo) transported ?_ ?_ evaluated
    · change (outerSuffix c.todo before).todo = _
      simp only [outerSuffix,beforeCallers,List.isEmpty_nil,ite_true,pending,List.cons_append]
    · simp only [endpoint,outerSuffix,beforeCallers,outerCallers,entryCallers]
  · rw [←initial]
    exact safe_outerSuffix path (by omega) frozen.safe

#print axioms prep_root_frozen
end S4Shape.Callee
