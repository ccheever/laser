import S4Shape.Callee.TailSteps
import S4Shape.Callee.ClosedSources

-- @ref LLP 0002.003#117-s3-the-generic-verified-lowering-proved — obtain the root's scope-local frozen run from S3's actual terminal execution.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 2000000

theorem root_frozen : FrozenReturns LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) [] := by
  intro a c pre
  obtain ⟨frozen⟩ := V2.RootProgress.frozen_completion a c pre
  have complete : (run lexerS3 frozen.fuel c).outcome ≠ .exhausted := by
    rw [frozen.run,frozen.returned]
    intro impossible
    cases impossible
  obtain ⟨n,before,out,final,bound,path,halt,result⟩ := completed_path lexerS3 frozen.fuel c complete
  have resultEq : (⟨out,final⟩ : Result) = frozen.result := result.symm.trans frozen.run
  have returned : out = .returned frozen.values := (congrArg Result.outcome resultEq).trans frozen.returned
  subst out
  obtain ⟨es,rest,pending,evaluated,callers,finalEq⟩ := Boundary.step_returned lexerS3 before final frozen.values halt
  have effect := V2.RootMemory.frozen_effect a c frozen.fuel frozen.result pre frozen.run frozen.values frozen.returned
  have resultConfig : frozen.result.config = final := (congrArg Result.config resultEq).symm
  rw [resultConfig,finalEq] at effect
  have entryCallers : c.callers = [] := by
    obtain ⟨_,m,contract,entry⟩ := pre
    rw [RootSplit.Init.entry_config entry]
    rfl
  have entryTodo : c.todo = [.stmt LaserFragment.fn_935.body] := by
    obtain ⟨_,m,contract,entry⟩ := pre
    rw [RootSplit.Init.entry_config entry]
    rfl
  have initial : extendOuter c.todo c = {c with todo := .stmt LaserFragment.fn_935.body :: c.todo} := by
    simp only [extendOuter,entryCallers,entryTodo,List.isEmpty_nil,ite_true,extendOuterCallers,
      List.cons_append,List.nil_append]
  have extended : Steps lexerS3 n {c with todo := .stmt LaserFragment.fn_935.body :: c.todo}
      (extendOuter c.todo before) := by
    rw [← initial]
    exact steps_extendOuter path
  refine ⟨⟨frozen.values,extendOuter c.todo before,n,
    .returned (rest := rest ++ c.todo) extended ?_ ?_ evaluated,?_,?_,?_⟩⟩
  · simp only [extendOuter,callers,List.isEmpty_nil,ite_true,pending,List.cons_append]
  · simp only [extendOuter,callers,extendOuterCallers,entryCallers]
  · rw [← initial]
    exact accessSafe_extendOuter_prefix path (Nat.le_of_lt bound) frozen.safe
  · simpa only [extendOuter_state,resultConfig,finalEq] using frozen.immutable
  · simpa only [Effect,extendOuter_state,extendOuter_frame,extendOuter,callers,entryCallers,
      extendOuterCallers] using effect

#print axioms root_frozen
end S4Shape.Callee
