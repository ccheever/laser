import S4Shape.Callee.PrepStorage

/-!
[inferred] Every no-inout callee has only fresh scalar cells. For at, ident,
vendor and the other read-only helpers, caller-formal preservation therefore
needs only the finite call-destination check, not a callee execution invariant.
-- @ref LLP 0002.003#118-s4-the-route — discharge read-only caller policies for scalar helper calls from preparation.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false

theorem owns_of_noInouts (empty : inoutNames fn = []) (b : Binding) : Frames.owns fn b = true := by
  have notFormal : Lower.FragmentV1.inoutFormal fn b.decl.name = false := by
    apply Bool.eq_false_iff.mpr
    intro present
    obtain ⟨param,member,named⟩ := List.any_eq_true.mp present
    cases param with
    | value name => cases named
    | buffer spec => cases named
    | inout names =>
      have listed : b.decl.name ∈ names := by simpa using named
      have impossible : b.decl.name ∈ inoutNames fn := List.mem_flatMap.mpr ⟨.inout names,member,listed⟩
      simp only [empty,List.not_mem_nil] at impossible
  simp only [Frames.owns,notFormal,Bool.not_false]

theorem CallSetup.owned_fresh (setup : CallSetup p fn caller base)
    (b : Binding) (member : b ∈ base.frame.bindings)
    (allOwned : ∀ actual, p.function setup.name = .ok actual → Frames.owns actual b = true) :
    caller.state.nextCell ≤ b.cell := by
  obtain ⟨actual,frame,state,prepared,lookup,allocated,arguments,final⟩ := Frames.prepareCall_effect p
    {caller with todo := setup.rest} {base with todo := [.stmt fn.body]}
    setup.destinations setup.name setup.arguments setup.prepared
  have bindingsEq : base.frame.bindings = prepared.callee.bindings :=
    congrArg (fun c : Config => c.frame.bindings) final
  have preparedMember : b ∈ prepared.callee.bindings.filter (Frames.owns actual) :=
    List.mem_filter.mpr ⟨by rw [← bindingsEq]; exact member,allOwned actual lookup⟩
  rw [Frames.prepareArgs_owners actual caller.frame _ prepared actual.params setup.arguments
    (fun _ h => h) arguments] at preparedMember
  exact (Frames.allocateFrame_cell_bounds actual caller.state state frame allocated b
    (List.mem_filter.mp preparedMember).1).1

theorem readonlyPolicy_no_inouts (setup : CallSetup p fn caller base)
    (noInouts : ∀ actual, p.function setup.name = .ok actual → inoutNames actual = [])
    (bounds : ∀ b ∈ caller.frame.bindings, b.cell < caller.state.nextCell)
    (formals : ∀ name ∈ callerFn.params.flatMap paramNames, ∃ b, caller.frame.binding name = .ok b)
    (destinations : ∀ name ∈ callerFn.params.flatMap paramNames, name ∉ callerMutable →
      name ∉ setup.destinations) : ReadonlyPolicy setup callerFn callerMutable calleeMutable := by
  intro name formal readonly
  obtain ⟨b,binding⟩ := formals name formal
  refine ⟨destinations name formal readonly,b,binding,Or.inl ?_⟩
  intro e member same
  have fresh := setup.owned_fresh e member (fun actual lookup => owns_of_noInouts (noInouts actual lookup) e)
  have bound := bounds b (Hoare.binding_member binding)
  omega

theorem frameReady_formal_bindings (ready : FrameReady fn c) :
    ∀ name ∈ fn.params.flatMap paramNames, ∃ b, c.frame.binding name = .ok b := by
  intro name member
  obtain ⟨value,read⟩ := ready.2.2.2.2.2.2.1 name member
  unfold Frame.read at read
  cases binding : c.frame.binding name with
  | error message => simp only [binding,Bind.bind,Except.bind] at read; contradiction
  | ok b => exact ⟨b,rfl⟩

theorem readonlyPolicy_pair_of_sync
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (setup : PreparedPair q fn vn Q c d)
    (frozenNoInouts : ∀ actual, lexerS3.function setup.frozen.name = .ok actual → inoutNames actual = [])
    (variantNoInouts : ∀ actual, q.function setup.variant.name = .ok actual → inoutNames actual = [])
    (destinations : ∀ name ∈ caller.params.flatMap paramNames, name ∉ mutable →
      name ∉ setup.frozen.destinations) :
    ReadonlyPolicy setup.frozen caller mutable calleeMutable ∧
      ReadonlyPolicy setup.variant caller mutable calleeMutable := by
  have boundsF : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell := by
    intro b member
    rw [paired.frozenEffect.1] at member
    exact Nat.lt_of_lt_of_le (i.entries.frozenReady.2.2.2.2.1 b member).1 paired.frozenEffect.2.2.1
  have boundsV : ∀ b ∈ d.frame.bindings, b.cell < d.state.nextCell := by
    intro b member
    rw [paired.variantEffect.1] at member
    exact Nat.lt_of_lt_of_le (i.entries.variantReady.2.2.2.2.1 b member).1 paired.variantEffect.2.2.1
  have formalsF : ∀ name ∈ caller.params.flatMap paramNames, ∃ b, c.frame.binding name = .ok b := by
    rw [paired.frozenEffect.1]
    exact frameReady_formal_bindings i.entries.frozenReady
  have formalsV : ∀ name ∈ caller.params.flatMap paramNames, ∃ b, d.frame.binding name = .ok b := by
    rw [paired.variantEffect.1]
    exact frameReady_formal_bindings i.entries.variantReady
  obtain ⟨_,_,_,_,sameDestinations⟩ := sync_call_continuation i paired setup
  exact ⟨readonlyPolicy_no_inouts setup.frozen frozenNoInouts boundsF formalsF destinations,
    readonlyPolicy_no_inouts setup.variant variantNoInouts boundsV formalsV
      (fun name member readonly => by rw [sameDestinations]; exact destinations name member readonly)⟩

#print axioms readonlyPolicy_pair_of_sync
end S4Shape.Callee
