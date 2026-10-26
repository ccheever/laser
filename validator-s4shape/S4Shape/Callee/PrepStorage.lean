import S4Shape.Callee.PrepEffects
import Validator.Showcase.FragmentV1Rules.Distinct

/-!
[inferred] Derive call storage from successful preparation and the parent's
existing binding/cell facts. No additional preparation execution is assumed.
-- @ref LLP 0002.003#118-s4-the-route — reuse argument alias preservation for the prepared-call Effect bridge.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false

theorem binding_names_nodup (distinct : Hoare.CellDistinct frame)
    (bindings : ∀ b ∈ frame.bindings, frame.binding b.decl.name = .ok b) :
    (frame.bindings.map (·.decl.name)).Nodup := by
  apply List.pairwise_map.mpr
  have cells : frame.bindings.Pairwise (fun b e => b.cell ≠ e.cell) := List.pairwise_map.mp distinct
  apply cells.imp_of_mem
  intro b e memberB memberE different sameName
  have same : b = e := Except.ok.inj ((bindings b memberB).symm.trans (sameName ▸ bindings e memberE))
  exact different (congrArg Binding.cell same)

theorem allocated_names_nodup (allocated : allocateFrame fn s = .ok (frame,state)) :
    (frame.bindings.map (·.decl.name)).Nodup := by
  have unique : distinct (fn.locals.map (·.name)) = true := by
    by_cases checked : distinct (fn.locals.map (·.name)) = true
    · exact checked
    · simp only [allocateFrame,checked,Bool.not_false,ite_true,Bind.bind,Except.bind] at allocated
      contradiction
  have declarations := Frames.allocateFrame_declarations fn s state frame allocated
  have names : frame.bindings.map (·.decl.name) = fn.locals.map (·.name) := by
    simpa only [List.map_map,Function.comp_def] using congrArg (List.map Local.name) declarations
  rw [names]
  exact Hoare.distinct_nodup unique

theorem callStorage_of_prepared (setup : CallSetup p fn caller base)
    (names : (caller.frame.bindings.map (·.decl.name)).Nodup)
    (distinct : Hoare.CellDistinct caller.frame)
    (bounds : ∀ b ∈ caller.frame.bindings, b.cell < caller.state.nextCell) : CallStorage setup := by
  obtain ⟨actual,frame,state,prepared,lookup,allocated,arguments,final⟩ := Frames.prepareCall_effect p
    {caller with todo := setup.rest} {base with todo := [.stmt fn.body]}
    setup.destinations setup.name setup.arguments setup.prepared
  have fresh : Frames.Borrowed caller.state.nextCell caller.frame {callee := frame,state} := by
    intro binding member old
    have lower := (Frames.allocateFrame_cell_bounds actual caller.state state frame allocated binding member).1
    omega
  have aliases := Frames.prepareArgs_aliases caller.state.nextCell caller.frame _ prepared
    actual.params setup.arguments arguments names distinct bounds (allocated_names_nodup allocated)
    (Frames.allocateFrame_cells_nodup actual caller.state state frame allocated) fresh
  have stateEq : base.state = prepared.state := congrArg Config.state final
  have bindingsEq : base.frame.bindings = prepared.callee.bindings :=
    congrArg (fun c : Config => c.frame.bindings) final
  refine ⟨bounds,?_,?_⟩
  · intro cell bound
    rw [stateEq]
    have before := (Frames.allocateFrame_effect actual caller.state frame state allocated).2.2.2
    exact (aliases.2.2.2 cell bound).trans (by rw [before])
  · intro b member bound
    rw [bindingsEq] at member
    obtain ⟨owner,ownerMember,same,_,_⟩ := aliases.2.2.1 b member bound
    exact ⟨owner,ownerMember,same⟩

theorem callStorage_of_sync
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (setup : PreparedPair q fn vn Q c d) : CallStorage setup.frozen ∧ CallStorage setup.variant := by
  have distinctF : Hoare.CellDistinct c.frame := by
    rw [paired.frozenEffect.1]; exact i.entries.frozenReady.2.2.2.1
  have distinctV : Hoare.CellDistinct d.frame := by
    rw [paired.variantEffect.1]; exact i.entries.variantReady.2.2.2.1
  have bindingsF : ∀ b ∈ c.frame.bindings, c.frame.binding b.decl.name = .ok b := by
    rw [paired.frozenEffect.1]
    exact i.entries.frozenBindings
  have bindingsV : ∀ b ∈ d.frame.bindings, d.frame.binding b.decl.name = .ok b := by
    rw [paired.variantEffect.1]
    exact i.entries.variantBindings
  have boundsF : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell := by
    intro b member
    rw [paired.frozenEffect.1] at member
    exact Nat.lt_of_lt_of_le (i.entries.frozenReady.2.2.2.2.1 b member).1 paired.frozenEffect.2.2.1
  have boundsV : ∀ b ∈ d.frame.bindings, b.cell < d.state.nextCell := by
    intro b member
    rw [paired.variantEffect.1] at member
    exact Nat.lt_of_lt_of_le (i.entries.variantReady.2.2.2.2.1 b member).1 paired.variantEffect.2.2.1
  exact ⟨callStorage_of_prepared setup.frozen (binding_names_nodup distinctF bindingsF) distinctF boundsF,
    callStorage_of_prepared setup.variant (binding_names_nodup distinctV bindingsV) distinctV boundsV⟩

theorem callEffectLift_of_sync
    {parentWrites : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync parentWrites parentMutable i c d)
    (setup : PreparedPair q fn vn Q c d)
    (calleeWrites : EntryInput → Config → Addr → Prop) (calleeMutable : List Name)
    (policyF : ReadonlyPolicy setup.frozen caller parentMutable calleeMutable)
    (policyV : ReadonlyPolicy setup.variant caller parentMutable calleeMutable)
    (contained : ∀ addr, calleeWrites setup.entry.af setup.entry.frozen addr → parentWrites i.af i.frozen addr) :
    CallEffectLift i setup parentWrites parentMutable calleeWrites calleeMutable := by
  obtain ⟨storageF,storageV⟩ := callStorage_of_sync i paired setup
  have distinctF : Hoare.CellDistinct c.frame := by
    rw [paired.frozenEffect.1]; exact i.entries.frozenReady.2.2.2.1
  have distinctV : Hoare.CellDistinct d.frame := by
    rw [paired.variantEffect.1]; exact i.entries.variantReady.2.2.2.1
  exact callEffectLift_of_storage i setup storageF storageV distinctF distinctV
    parentWrites parentMutable calleeWrites calleeMutable policyF policyV contained

#print axioms callStorage_of_sync
#print axioms callEffectLift_of_sync
end S4Shape.Callee
