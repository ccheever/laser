import S4Shape.Callee.LiteWireRootRun

-- @ref LLP 0002.003#118-s4-the-route — the local root refinement consumes the prep lane's unchanged RootPre/Sync call-site output directly.
namespace S4Shape.Callee.LiteWire
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

theorem root_refines_of_function (refines : RootFunctionRefines Lite.program LaserFragment.fn_935) :
    RootRefines Lite.program LaserFragment.fn_935 := by
  intro af av c d pre entries same contract pools started
  obtain ⟨frozen⟩ := V2.RootProgress.frozen_completion af c pre
  have complete : (run lexerS3 frozen.fuel c).outcome ≠ .exhausted := by
    rw [frozen.run,frozen.returned]
    intro impossible
    cases impossible
  obtain ⟨count,beforeF,out,finalF,bound,path,halt,result⟩ := completed_path lexerS3 frozen.fuel c complete
  have resultEq : (⟨out,finalF⟩ : Result) = frozen.result := result.symm.trans frozen.run
  have returned : out = .returned frozen.values := (congrArg Result.outcome resultEq).trans frozen.returned
  subst out
  obtain ⟨esF,restF,pendingF,evaluatedF,callersF,finalEq⟩ := Boundary.step_returned _ _ _ _ halt
  have resultConfig : frozen.result.config = finalF := (congrArg Result.config resultEq).symm
  obtain ⟨vs,t,u,n,k,segmentF,segmentV,safeF,safeV,immutableF,immutableV,exit_⟩ :=
    refines af av c d pre entries same contract pools
  have extendedPath : Steps lexerS3 count {c with todo := .stmt LaserFragment.fn_935.body :: c.todo}
      (extendOuter c.todo beforeF) := by
    have startEq : extendOuter c.todo c = {c with todo := .stmt LaserFragment.fn_935.body :: c.todo} := by
      simp only [extendOuter,root_callers entries.frozenReady,root_todo pre,List.isEmpty_nil,
        ite_true,extendOuterCallers,List.cons_append,List.nil_append]
    rw [← startEq]
    exact steps_extendOuter path
  have segmentActual : Segment lexerS3 LaserFragment.fn_935.body c .returned frozen.values
      (extendOuter c.todo beforeF) count := .returned (rest := restF ++ c.todo) extendedPath
    (by simp only [extendOuter,callersF,List.isEmpty_nil,ite_true,pendingF,List.cons_append])
    (by simp only [extendOuter,callersF,extendOuterCallers,root_callers entries.frozenReady]) evaluatedF
  have sameF := V2.ScanValues.Lockstep.halted_endpoints segmentF.path segmentActual.path
    (V2.ScanValues.Lockstep.returned_halts segmentF (root_callers entries.frozenReady))
    (V2.ScanValues.Lockstep.returned_halts segmentActual (root_callers entries.frozenReady))
  have valuesEq : vs = frozen.values := by
    rw [← sameF] at segmentActual
    exact V2.ScanValues.Lockstep.returned_values_unique segmentF segmentActual
  subst vs
  obtain ⟨beforeV,⟨prefix_⟩,stateV,frameV,callersV,esV,restV,pendingV,evaluatedV⟩ :=
    strip_root_segment entries.variantReady started Lite.root_exact segmentV safeV immutableV
  have typesF := returned_types pendingF evaluatedF halt
  have beforeFrameF : beforeF.frame = c.frame := by
    simpa only [sameF,extendOuter_frame] using exit_.2.2.2.1.1
  have beforeFrameV : beforeV.frame = d.frame := frameV.trans exit_.2.2.2.2.1
  have results : beforeV.frame.results = beforeF.frame.results := by
    rw [beforeFrameV,beforeFrameF]
    exact entries.variantReady.2.1.trans entries.frozenReady.2.1.symm
  let finalV : Config := {beforeV with todo := restV}
  let variant : Result := ⟨.returned frozen.values,finalV⟩
  have ret : returnValues finalV frozen.values = .ok (.halt (.returned frozen.values) finalV) := by
    have arity : frozen.values.length = beforeV.frame.results.length := results.symm ▸ typesF.1
    have typed : (beforeV.frame.results.zip frozen.values).all (fun (ty,v) => ty.accepts v) = true := results.symm ▸ typesF.2
    simp [returnValues,finalV,arity,typed,callersV,Pure.pure,Except.pure]
  have next : step Lite.program beforeV = .halt (.returned frozen.values) finalV := by
    have first := step_return Lite.program finalV esV frozen.values _ evaluatedV ret
    have restore : {finalV with todo := .stmt (.ret esV) :: finalV.todo} = beforeV := by
      have todo := pendingV
      cases beforeV
      simp_all [finalV]
    exact restore ▸ first
  have runV : run Lite.program (prefix_.count+1) d = variant := by
    rw [prefix_.steps.run_eq]
    simp only [run,next]
    rfl
  have safe : AccessSafe Lite.program av (prefix_.count+1) d := by
    apply access_safe_append prefix_.steps prefix_.safe
    simp only [AccessSafe,next]
    exact Or.inl rfl
  have bytes : PublicEqual (Public af) frozen.result.config finalV := by
    have stateF : t.state = beforeF.state := by simpa only [extendOuter_state] using congrArg Config.state sameF
    have stateFinal : frozen.result.config.state = beforeF.state := by rw [resultConfig,finalEq]
    intro addr visible
    have equal := exit_.1 addr visible
    change t.state.mem addr = u.state.mem addr ∧ t.state.initialized addr = u.state.initialized addr at equal
    change frozen.result.config.state.mem addr = beforeV.state.mem addr ∧
      frozen.result.config.state.initialized addr = beforeV.state.initialized addr
    rw [stateFinal,stateV]
    rw [stateF] at equal
    exact equal
  have effectsF := V2.RootMemory.frozen_effect af c frozen.fuel frozen.result pre frozen.run frozen.values frozen.returned
  have effectsV : Effect LaserFragment.fn_935 d finalV (rootWrites af) [] := by
    have scope : beforeV.callers = u.callers := callersV.trans
      (exit_.2.2.2.2.2.1.trans (root_callers entries.variantReady)).symm
    simpa only [Effect,finalV,stateV,frameV,scope] using exit_.2.2.2.2
  have formals : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames,
      frozen.result.config.frame.read frozen.result.config.state name = finalV.frame.read finalV.state name := by
    intro name member
    exact (effectsF.2.2.2.2.2.2.2.1 name member (by simp)).trans
      ((entries.formals name member).trans (effectsV.2.2.2.2.2.2.2.1 name member (by simp)).symm)
  obtain ⟨_self,m,input,_start⟩ := pre
  have output := V2.RootProgress.output_ready_of_replay af av m frozen.result variant input same
    frozen.returned.symm (V2.RootProgress.public_initialized_of_equal bytes)
    (V2.RootProgress.output_ready_of_observed af frozen.result frozen.observation frozen.observed)
  have contractV2 : InputContract V2.shapeProgram av d.state.mem := by
    rw [V2.input_contract_eq,← Lite.interface.contract]
    exact contract
  obtain ⟨observation,observedV⟩ := V2.RootProgress.observation_of_output_ready av d.state.mem variant contractV2 output
  have observations := V2.RootMemory.result_observation_equal input same frozen.result variant bytes
    frozen.returned frozen.observation observation frozen.observed observedV
  rw [← observations] at observedV
  exact ⟨frozen.values,frozen.result,variant,frozen.fuel,prefix_.count+1,frozen.observation,
    frozen.run,runV,frozen.returned,rfl,frozen.observed,observedV,frozen.safe,safe,
    frozen.immutable,prefix_.immutable,bytes,formals,
    caller_cells_equal entries effectsF effectsV formals,effectsF,effectsV⟩

#print axioms root_refines_of_function
end S4Shape.Callee.LiteWire
