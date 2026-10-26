import S4Shape.Callee.PrepResume
import Validator.Lower.FragmentV1.Simulation.Frames.Aliases

/-!
[inferred] Lift a callee Effect using only preparation storage facts, footprint
inclusion, and an entry-time policy for read-only caller formals. This removes
whole caller-Effect conclusions from the remaining call-site hypotheses.
-- @ref LLP 0002.003#118-s4-the-route — preserve caller footprints and read-only formals across actual prepared calls.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

structure CallStorage (setup : CallSetup p fn caller base) : Prop where
  bounds : ∀ b ∈ caller.frame.bindings, b.cell < caller.state.nextCell
  oldCells : ∀ cell, cell < caller.state.nextCell → base.state.cells cell = caller.state.cells cell
  aliases : ∀ b ∈ base.frame.bindings, b.cell < caller.state.nextCell →
    ∃ owner ∈ caller.frame.bindings, b.cell = owner.cell

def ReadonlyPolicy (setup : CallSetup p fn caller base)
    (callerFn : Function) (callerMutable calleeMutable : List Name) : Prop :=
  ∀ name, name ∈ callerFn.params.flatMap paramNames → name ∉ callerMutable →
    name ∉ setup.destinations ∧ ∃ b, caller.frame.binding name = .ok b ∧
      ((∀ e ∈ base.frame.bindings, e.cell ≠ b.cell) ∨
       ∃ alias, alias ∈ fn.params.flatMap paramNames ∧ alias ∉ calleeMutable ∧
         ∃ e, base.frame.binding alias = .ok e ∧ e.cell = b.cell)

theorem read_cells_equal {f : Frame} {s t : State} (binding : f.binding name = .ok b)
    (same : f.read s name = f.read t name) : s.cells b.cell = t.cells b.cell := by
  simp only [Frame.read,binding,Bind.bind,Except.bind] at same
  cases source : s.cells b.cell <;> cases target : t.cells b.cell <;>
    simp_all [Option.toExcept]

theorem call_effect_of_storage (setup : CallSetup p fn caller base)
    (storage : CallStorage setup) (distinct : Hoare.CellDistinct caller.frame)
    (policy : ReadonlyPolicy setup callerFn callerMutable calleeMutable)
    (contained : ∀ addr, calleeWrites addr → callerWrites addr)
    (effect : Effect fn base t calleeWrites calleeMutable)
    (returned : returnValues t vs = .ok (.next resumed)) :
    Effect callerFn caller resumed callerWrites callerMutable := by
  obtain ⟨saved,older,scope,_,_,assigned,frameEq,todoEq,callersEq⟩ :=
    Frames.returnValues_next t resumed vs returned
  have same := List.cons.inj (scope.symm.trans (effect.2.1.trans setup.callers))
  obtain ⟨rfl,rfl⟩ := same
  obtain ⟨memory,initialized,accesses,actual,lookup,counter,_,_,_,_⟩ := Frames.prepareCall_preserves p
    {caller with todo := setup.rest} {base with todo := [.stmt fn.body]}
    setup.destinations setup.name setup.arguments setup.prepared
  change base.state.mem = caller.state.mem at memory
  change base.state.initialized = caller.state.initialized at initialized
  change base.state.accesses = caller.state.accesses at accesses
  have nextBase : caller.state.nextCell ≤ base.state.nextCell := by simp only at counter; omega
  have returnEffect := Frames.returnValues_preserves t resumed vs returned
  have nextBody := effect.2.2.1
  have grow : caller.state.nextCell ≤ t.state.nextCell := Nat.le_trans nextBase nextBody
  have boundsBody : ∀ b ∈ caller.frame.bindings, b.cell < t.state.nextCell :=
    fun b member => Nat.lt_of_lt_of_le (storage.bounds b member) grow
  have cellRestored (cell : Nat) (bound : cell < caller.state.nextCell)
      (outside : ∀ b ∈ caller.frame.bindings, b.cell ≠ cell) :
      resumed.state.cells cell = caller.state.cells cell := by
    have afterReturn := Frames.assignValues_cells_outside caller.frame t.state resumed.state
      setup.destinations vs assigned cell (fun b member _ => (outside b member).symm)
    have outsideCallee : ∀ b ∈ base.frame.bindings, b.cell ≠ cell := by
      intro b member same
      obtain ⟨owner,ownerMember,alias⟩ := storage.aliases b member (by omega)
      exact outside owner ownerMember (alias.symm.trans same)
    exact afterReturn.trans ((effect.2.2.2.2.2.2.1 cell
      (Nat.lt_of_lt_of_le bound nextBase) outsideCallee).trans (storage.oldCells cell bound))
  refine ⟨frameEq,callersEq,by rw [returnEffect.2.2.2]; exact grow,?_,?_,?_,cellRestored,?_,?_⟩
  · exact Frames.assignValues_fresh caller.frame t.state resumed.state setup.destinations vs assigned
      boundsBody effect.2.2.2.1
  · intro addr outside
    have notCallee : ¬ calleeWrites addr := fun h => outside (contained addr h)
    have preserved := effect.2.2.2.2.1 addr notCallee
    exact ⟨(congrFun returnEffect.1 addr).trans (preserved.1.trans (congrFun memory addr)),
      (congrFun returnEffect.2.1 addr).trans (preserved.2.trans (congrFun initialized addr))⟩
  · intro addr before
    rw [returnEffect.2.1]
    apply effect.2.2.2.2.2.1 addr
    simpa only [initialized] using before
  · intro name formal readonly
    obtain ⟨notDestination,b,binding,policyCell⟩ := policy name formal readonly
    have cellOld : t.state.cells b.cell = base.state.cells b.cell := by
      rcases policyCell with outside | ⟨alias,formalAlias,readonlyAlias,e,aliasBinding,sameCell⟩
      · exact effect.2.2.2.2.2.2.1 b.cell
          (Nat.lt_of_lt_of_le (storage.bounds b (Hoare.binding_member binding)) nextBase) outside
      · have read := effect.2.2.2.2.2.2.2.1 alias formalAlias readonlyAlias
        rw [effect.1] at read
        have cells := read_cells_equal aliasBinding read
        simpa only [sameCell] using cells
    have returnOld : resumed.state.cells b.cell = t.state.cells b.cell := by
      apply Frames.assignValues_cells_outside caller.frame t.state resumed.state setup.destinations vs assigned
      intro e member destination
      have named := Hoare.binding_name binding
      have different : e.decl.name ≠ name := by
        intro sameName
        exact notDestination (sameName ▸ destination)
      intro sameCell
      have sameBinding := Hoare.cell_injective distinct member (Hoare.binding_member binding) sameCell.symm
      exact different ((congrArg (fun b : Binding => b.decl.name) sameBinding).trans named)
    simp only [frameEq,Frame.read,binding,Bind.bind,Except.bind]
    rw [returnOld,cellOld,storage.oldCells b.cell (storage.bounds b (Hoare.binding_member binding))]
  · obtain ⟨delta,log,bounded⟩ := effect.2.2.2.2.2.2.2.2
    refine ⟨delta,?_,?_⟩
    · rw [returnEffect.2.2.1,log,accesses]
    · intro event member write j bound
      exact contained _ (bounded event member write j bound)

theorem callEffectLift_of_storage
    (i : Invocation q caller caller P) (setup : PreparedPair q fn vn Q c d)
    (storageF : CallStorage setup.frozen) (storageV : CallStorage setup.variant)
    (distinctF : Hoare.CellDistinct c.frame) (distinctV : Hoare.CellDistinct d.frame)
    (parentWrites : EntryInput → Config → Addr → Prop) (parentMutable : List Name)
    (calleeWrites : EntryInput → Config → Addr → Prop) (calleeMutable : List Name)
    (policyF : ReadonlyPolicy setup.frozen caller parentMutable calleeMutable)
    (policyV : ReadonlyPolicy setup.variant caller parentMutable calleeMutable)
    (contained : ∀ addr, calleeWrites setup.entry.af setup.entry.frozen addr → parentWrites i.af i.frozen addr) :
    CallEffectLift i setup parentWrites parentMutable calleeWrites calleeMutable := by
  intro vs t u n k frozen variant exit_ resumedF resumedV returnedF returnedV
  exact ⟨call_effect_of_storage setup.frozen storageF distinctF policyF contained exit_.2.2.2.1 returnedF,
    call_effect_of_storage setup.variant storageV distinctV policyV contained exit_.2.2.2.2 returnedV⟩

#print axioms call_effect_of_storage
#print axioms callEffectLift_of_storage
end S4Shape.Callee
