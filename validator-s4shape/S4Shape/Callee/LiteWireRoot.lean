import S4Shape.Callee.LiteWireEntry

-- @ref LLP 0002.003.001#3-how-v2s-semantic-rows-are-proved-decision-10-and-the-method-panel — close terminal root replay for the V2-lite floor.
namespace S4Shape.Callee.LiteWire
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- Scope-local replay starts above an empty continuation. The original root
entry, including its complete input contract, is retained in this predicate. -/
def ScopeRootPre (a : EntryInput) (c : Config) : Prop :=
  ∃ original, RootPre a original ∧ c = {original with todo := []}

theorem root_todo (pre : RootPre a c) : c.todo = [.stmt LaserFragment.fn_935.body] := by
  obtain ⟨_,m,contract,entry⟩ := pre
  rw [RootSplit.Init.entry_config entry]
  rfl

theorem root_callers (ready : FrameReady LaserFragment.fn_935 c) : c.callers = [] := by
  have bound : ∀ name, callRank name ≤ 4 := by
    intro name
    unfold callRank
    split <;> omega
  cases callers : c.callers with
  | nil => rfl
  | cons caller rest =>
    have impossible := ready.2.2.2.2.2.2.2.2.2 caller (by rw [callers]; simp)
    have upper := bound caller.frame.function
    change 4 < callRank caller.frame.function at impossible
    omega

def scopeInvocation (i : RootInvocation q LaserFragment.fn_935) :
    Invocation q LaserFragment.fn_935 LaserFragment.fn_935 ScopeRootPre :=
  ⟨i.af,i.av,{i.frozen with todo := []},{i.variant with todo := []},
    ⟨i.frozen,i.pre,rfl⟩,entryPair_todo i.entries [] [],i.same,i.contract,i.pools⟩

def rootRelation : RootRelated q LaserFragment.fn_935 :=
  fun i => Sync (fun a _ => rootWrites a) [] (scopeInvocation i)

theorem scope_root_frozen : FrozenReturns LaserFragment.fn_935 ScopeRootPre
    (fun a _ => rootWrites a) [] := by
  intro a base pre
  obtain ⟨c,pre,rfl⟩ := pre
  obtain ⟨frozen⟩ := V2.RootProgress.frozen_completion a c pre
  have complete : (run lexerS3 frozen.fuel c).outcome ≠ .exhausted := by
    rw [frozen.run,frozen.returned]
    intro impossible
    cases impossible
  obtain ⟨n,before,out,final,bound,path,halt,result⟩ := completed_path lexerS3 frozen.fuel c complete
  have resultEq : (⟨out,final⟩ : Result) = frozen.result := result.symm.trans frozen.run
  have returned : out = .returned frozen.values :=
    (congrArg Result.outcome resultEq).trans frozen.returned
  subst out
  obtain ⟨es,rest,pending,evaluated,callers,finalEq⟩ := Boundary.step_returned lexerS3 before final frozen.values halt
  have effect := V2.RootMemory.frozen_effect a c frozen.fuel frozen.result pre frozen.run frozen.values frozen.returned
  have resultConfig : frozen.result.config = final := (congrArg Result.config resultEq).symm
  rw [resultConfig,finalEq] at effect
  have initial : {{c with todo := []} with todo := [.stmt LaserFragment.fn_935.body]} = c := by
    rw [← root_todo pre]
  have entryCallers : c.callers = [] := by
    obtain ⟨_,m,contract,entry⟩ := pre
    rw [RootSplit.Init.entry_config entry]
    rfl
  refine ⟨⟨frozen.values,before,n,.returned (initial ▸ path) pending
    (callers.trans entryCallers.symm) evaluated,?_,?_,?_⟩⟩
  · rw [initial]
    exact access_safe_take path (Nat.le_of_lt bound) frozen.safe
  · simpa only [resultConfig,finalEq] using frozen.immutable
  · exact effect

theorem scope_pre_restored (pre : ScopeRootPre a c) :
    RootPre a {c with todo := [.stmt LaserFragment.fn_935.body]} := by
  obtain ⟨original,pre,rfl⟩ := pre
  have restored : {original with todo := [.stmt LaserFragment.fn_935.body]} = original := by
    rw [← root_todo pre]
  exact restored.symm ▸ pre

def restoredInvocation (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 ScopeRootPre) :
    RootInvocation q LaserFragment.fn_935 :=
  ⟨i.af,i.av,{i.frozen with todo := [.stmt LaserFragment.fn_935.body]},i.variant,
    scope_pre_restored i.pre,entryPair_todo i.entries [.stmt LaserFragment.fn_935.body] i.variant.todo,
    i.same,i.contract,i.pools⟩

theorem scope_root_body (interface : SameInterface q) :
    BodyRows q LaserFragment.fn_935 LaserFragment.fn_935 ScopeRootPre
      (fun a _ => rootWrites a) [] (Sync (fun a _ => rootWrites a) []) := by
  apply body_rows_of_ordinary interface Round2.root_supported
  · intro i
    exact Round3.root_regions interface (restoredInvocation i)
  · intro i
    apply ordinarySource_of_bound_coverage (fun a _ => rootWrites a) [] i scope_root_frozen
      (localPrefixBound_of_oldActivation _ _ i (root_oldActivation i.entries.frozenReady))
    exact boundedOrdinarySource_of_syntax i Round2.root_syntax Round3.root_continuation.1
      Round3.root_continuation.2 (root_oldActivation i.entries.frozenReady)
      (Round3.root_descriptors (restoredInvocation i))
      (Round3.root_authority (restoredInvocation i))

theorem scope_halt_localStop (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 ScopeRootPre)
    (reached : Steps lexerS3 count {i.frozen with todo := .stmt LaserFragment.fn_935.body :: i.frozen.todo} final)
    (halt : Halted lexerS3 final) : LocalStop i final := by
  obtain ⟨frozen⟩ := scope_root_frozen i.af i.frozen i.pre
  have pending : ∃ es rest, frozen.exit.todo = .stmt (.ret es) :: rest := by
    cases frozen.segment with
    | returned _ pending _ _ => exact ⟨_,_,pending⟩
  have stopped : Halted lexerS3 frozen.exit :=
    pending_return_halted pending (frozen.effect.2.1.trans (root_callers i.entries.frozenReady))
  obtain ⟨outF,finalF,haltF⟩ := stopped
  obtain ⟨outV,finalV,haltV⟩ := halt
  have upper := prefix_bound_of_halt frozen.segment.path haltF reached
  have lower := prefix_bound_of_halt reached haltV frozen.segment.path
  have same : Steps lexerS3 0 frozen.exit final := by
    simpa only [Nat.sub_eq_zero_of_le upper] using cancel_prefix frozen.segment.path reached lower
  cases same
  exact ⟨frozen.effect.1,frozen.effect.2.1,pending⟩

theorem root_internal (interface : SameInterface q) (i : RootInvocation q LaserFragment.fn_935) :
    InternalReplay lexerS3 q i.av (rootRelation i) (Halted lexerS3) := by
  intro n c d t final paired noCall next suffix_ halt
  have stopped := scope_halt_localStop (scopeInvocation i)
    (paired.reached.choose_spec.trans ((Steps.single next).trans suffix_)) halt
  exact (scope_root_body interface).internal (scopeInvocation i) n c d t final paired noCall next suffix_ stopped

theorem root_initial (i : RootInvocation q LaserFragment.fn_935)
    (started : i.variant.todo = [.stmt LaserFragment.fn_935.body]) : rootRelation i i.frozen i.variant := by
  exact (show { {i.frozen with todo := []} with todo := [.stmt LaserFragment.fn_935.body]} = i.frozen by
    rw [← root_todo i.pre]) ▸
    (show { {i.variant with todo := []} with todo := [.stmt LaserFragment.fn_935.body]} = i.variant by
      rw [← started]) ▸ sync_initial Round2.root_supported (fun a _ => rootWrites a) [] (scopeInvocation i)

theorem returned_types (pending : beforeF.todo = .stmt (.ret es) :: rest)
    (evaluated : evalList beforeF.frame beforeF.state es = .ok values)
    (halt : step p beforeF = .halt (.returned values) finalF) :
    values.length = beforeF.frame.results.length ∧
      (beforeF.frame.results.zip values).all (fun (ty,v) => ty.accepts v) = true := by
    cases bad : (values.length != beforeF.frame.results.length ||
        !(beforeF.frame.results.zip values).all (fun (ty,v) => ty.accepts v)) with
    | false =>
      simp only [Bool.or_eq_false_iff,Bool.not_eq_false'] at bad
      exact ⟨by simpa using bad.1,bad.2⟩
    | true =>
      simp only [step,perform,pending,performStmt,evaluated,returnValues,bad,
        Bind.bind,Except.bind,Pure.pure,Except.pure,ite_true] at halt
      change Transition.halt (.malformed "return type/arity") beforeF = .halt (.returned values) finalF at halt
      cases halt

theorem root_returned (i : RootInvocation q LaserFragment.fn_935)
    (paired : rootRelation i beforeF beforeV)
    (halt : step lexerS3 beforeF = .halt (.returned values) finalF) :
    Nonempty (RootFinish i beforeF beforeV finalF values) := by
  obtain ⟨es,rest,pending,evaluated,callers,finalEq⟩ := Boundary.step_returned _ _ _ _ halt
  obtain ⟨active,nonempty,todoF,todoV,supported⟩ := paired.control
  change beforeF.todo = active ++ [] at todoF
  change beforeV.todo = active ++ [] at todoV
  simp only [List.append_nil] at todoF todoV
  have pendingV : beforeV.todo = .stmt (.ret es) :: rest := todoV.trans (todoF.symm.trans pending)
  have lengths : ∀ name ∈ es.flatMap V2.ScanValues.exprBuffers,
      eval beforeF.frame beforeF.state (.len name) = eval beforeV.frame beforeV.state (.len name) := by
    intro name member
    have declared := supported (.stmt (.ret es)) (by rw [← todoF,pending]; simp) name member
    have equal := entry_declared_lengths (scopeInvocation i).entries name declared
    simpa only [eval,paired.frozenEffect.1,paired.variantEffect.1] using equal
  have evaluatedV : evalList beforeV.frame beforeV.state es = .ok values :=
    (evalList_supported_congr _ _ _ _ paired.reads es lengths).symm.trans evaluated
  have checked := returned_types pending evaluated halt
  have results : beforeV.frame.results = beforeF.frame.results := by
    rw [paired.variantEffect.1,paired.frozenEffect.1]
    exact i.entries.variantReady.2.1.trans i.entries.frozenReady.2.1.symm
  refine ⟨⟨es,rest,pendingV,evaluatedV,?_,?_,?_,?_,paired.variantEffect⟩⟩
  · rw [results]; exact checked.1
  · rw [results]; exact checked.2
  · exact paired.variantEffect.2.1.trans (root_callers i.entries.variantReady)
  · rw [finalEq]
    exact paired.memory

theorem root_body (interface : SameInterface q) :
    RootBodyRows q LaserFragment.fn_935 rootRelation :=
  ⟨root_initial,root_internal interface,fun i _ _ _ _ => root_returned i⟩

theorem terminal_sites_of_call_sites
    (ι : Type) (family : ι → Row) (allowed : ι → Prop)
    (sites : CallSites q ⟨LaserFragment.fn_935,LaserFragment.fn_935,ScopeRootPre,
      (fun a _ => rootWrites a),[]⟩ (Sync (fun a _ => rootWrites a) []) ι family allowed) :
    TerminalCallSites q (rootRow LaserFragment.fn_935) rootRelation ι family allowed := by
  intro i budget c d final paired call positive path halt
  have stopped := scope_halt_localStop (scopeInvocation i)
    (paired.reached.choose_spec.trans path) halt
  obtain ⟨key,permitted,setup,same,resume⟩ :=
    sites (scopeInvocation i) budget c d final paired call positive path stopped
  refine ⟨key,permitted,setup,same,?_⟩
  intro vs t u n k frozen variant exit_
  obtain ⟨resumedF,resumedV,returnedF,returnedV,related,_⟩ := resume vs t u n k frozen variant exit_
  exact ⟨resumedF,resumedV,returnedF,returnedV,related⟩

#print axioms root_body
#print axioms terminal_sites_of_call_sites

end S4Shape.Callee.LiteWire
