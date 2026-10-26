import S4Shape.Callee.Family
import S4Shape.V2.Root.ProgressOutput
import S4Shape.V2.RootMemory.Observation
import Validator.Lower.FragmentV1.Simulation.Boundary.Source

/-!
[inferred] Root counterpart of the local replay assembly. S3 supplies the
completed frozen run, checked observation and footprint. The target output
initialization and exact observation follow from public bytes and equal return
values; no second lexer resource contract is needed.
-- @ref LLP 0002.003#118-s4-the-route — carry the reusable callee replay to the actual root return and observation.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

abbrev RootInvocation (q : Program) (root : Function) :=
  Invocation q LaserFragment.fn_935 root RootPre

abbrev RootRelated (q : Program) (root : Function) :=
  RootInvocation q root → Config → Config → Prop

/-- Final control and effect data only. Prefix execution and safety are
constructed by terminal replay, and checked observation is derived below. -/
structure RootFinish (i : RootInvocation q root) (beforeF beforeV finalF : Config)
    (values : List Value) where
  expressions : List Expr
  rest : List Task
  pending : beforeV.todo = .stmt (.ret expressions) :: rest
  evaluated : evalList beforeV.frame beforeV.state expressions = .ok values
  arity : values.length = beforeV.frame.results.length
  typed : (beforeV.frame.results.zip values).all (fun (ty,v) => ty.accepts v) = true
  callers : beforeV.callers = []
  bytes : PublicEqual (Public i.af) finalF beforeV
  effect : Effect root i.variant {beforeV with todo := rest} (rootWrites i.af) []

structure RootBodyRows (q : Program) (root : Function) (R : RootRelated q root) : Prop where
  initial : ∀ i, i.variant.todo = [.stmt root.body] → R i i.frozen i.variant
  internal : ∀ i, InternalReplay lexerS3 q i.av (R i) (Halted lexerS3)
  returned : ∀ i beforeF beforeV finalF values,
    R i beforeF beforeV → step lexerS3 beforeF = .halt (.returned values) finalF →
    Nonempty (RootFinish i beforeF beforeV finalF values)

structure RootTerminalRows (q : Program) (root : Function) (R : RootRelated q root)
    extends RootBodyRows q root R : Prop where
  calls : ∀ i, CallsReplayToHalt lexerS3 q i.av (R i)

theorem rootRefines_of_terminalRows (q : Program) (root : Function) (interface : SameInterface q)
    (R : RootRelated q root) (rows : RootTerminalRows q root R) : RootRefines q root := by
  intro af av c d pre entries same contract pools started
  let i : RootInvocation q root := ⟨af,av,c,d,pre,entries,same,contract,pools⟩
  obtain ⟨frozen⟩ := V2.RootProgress.frozen_completion af c pre
  have complete : (run lexerS3 frozen.fuel c).outcome ≠ .exhausted := by
    rw [frozen.run,frozen.returned]
    intro impossible
    cases impossible
  obtain ⟨n,beforeF,out,finalF,_bound,path,halt,result⟩ :=
    completed_path lexerS3 frozen.fuel c complete
  have resultEq : (⟨out,finalF⟩ : Result) = frozen.result := result.symm.trans frozen.run
  have returned : out = .returned frozen.values :=
    (congrArg Result.outcome resultEq).trans frozen.returned
  subst out
  obtain ⟨beforeV,⟨prefix_⟩,related⟩ := replay_path_to_halt lexerS3 q av (R i)
    (rows.internal i) (rows.calls i) path (rows.initial i started) ⟨_,_,halt⟩
  obtain ⟨finish⟩ := rows.returned i beforeF beforeV finalF frozen.values related halt
  let finalV : Config := {beforeV with todo := finish.rest}
  let variant : Result := ⟨.returned frozen.values,finalV⟩
  have ret : returnValues finalV frozen.values = .ok (.halt (.returned frozen.values) finalV) := by
    simp [returnValues,finalV,finish.arity,finish.typed,finish.callers,Pure.pure,Except.pure]
  have next : step q beforeV = .halt (.returned frozen.values) finalV := by
    have h := step_return q finalV finish.expressions frozen.values _ finish.evaluated ret
    have restore : {finalV with todo := .stmt (.ret finish.expressions) :: finalV.todo} = beforeV := by
      have pending := finish.pending
      cases beforeV
      simp_all [finalV]
    exact restore ▸ h
  have runV : run q (prefix_.count+1) d = variant := by
    rw [prefix_.steps.run_eq]
    simp only [run,next]
    rfl
  have safeV : AccessSafe q av (prefix_.count+1) d := by
    apply access_safe_append prefix_.steps prefix_.safe
    simp only [AccessSafe,next]
    exact Or.inl rfl
  have bytes : PublicEqual (Public af) frozen.result.config variant.config := by
    intro addr visible
    have configs := congrArg Result.config resultEq
    simpa only [← configs,variant,finalV] using finish.bytes addr visible
  have effectsF := V2.RootMemory.frozen_effect af c frozen.fuel frozen.result pre
    frozen.run frozen.values frozen.returned
  have effectsV : Effect root d variant.config (rootWrites af) [] := finish.effect
  have formals : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames,
      frozen.result.config.frame.read frozen.result.config.state name =
        variant.config.frame.read variant.config.state name := by
    intro name member
    have source := effectsF.2.2.2.2.2.2.2.1 name member (by simp)
    have memberV : name ∈ root.params.flatMap paramNames := by
      rw [entries.parameterModes]
      exact member
    have target := effectsV.2.2.2.2.2.2.2.1 name memberV (by simp)
    exact source.trans ((entries.formals name member).trans target.symm)
  obtain ⟨_self,m,input,_start⟩ := pre
  have output := V2.RootProgress.output_ready_of_replay af av m frozen.result variant input same
    frozen.returned.symm (V2.RootProgress.public_initialized_of_equal bytes)
    (V2.RootProgress.output_ready_of_observed af frozen.result frozen.observation frozen.observed)
  have contractV2 : InputContract V2.shapeProgram av d.state.mem := by
    rw [V2.input_contract_eq,← interface.contract]
    exact contract
  obtain ⟨observation,observedV⟩ :=
    V2.RootProgress.observation_of_output_ready av d.state.mem variant contractV2 output
  have observations := V2.RootMemory.result_observation_equal input same frozen.result variant bytes
    frozen.returned frozen.observation observation frozen.observed observedV
  rw [← observations] at observedV
  exact ⟨frozen.values,frozen.result,variant,frozen.fuel,prefix_.count+1,frozen.observation,
    frozen.run,runV,frozen.returned,rfl,frozen.observed,observedV,frozen.safe,safeV,
    frozen.immutable,prefix_.immutable,bytes,formals,
    caller_cells_equal entries effectsF effectsV formals,effectsF,effectsV⟩

def rootRow (root : Function) : Row :=
  ⟨LaserFragment.fn_935,root,RootPre,(fun a _ => rootWrites a),[]⟩

theorem rootRefines_of_bodyRows_terminalCallSites (q : Program) (root : Function)
    (interface : SameInterface q) (R : RootRelated q root)
    (body : RootBodyRows q root R)
    (ι : Type) (family : ι → Row) (allowed : ι → Prop)
    (sites : TerminalCallSites q (rootRow root) R ι family allowed)
    (callees : ∀ key, allowed key → (family key).Refines q) : RootRefines q root :=
  rootRefines_of_terminalRows q root interface R
    ⟨body,terminalCallsReplay_of_callSites q (rootRow root) R ι family allowed sites callees⟩

#print axioms rootRefines_of_terminalRows
#print axioms rootRefines_of_bodyRows_terminalCallSites
end S4Shape.Callee
