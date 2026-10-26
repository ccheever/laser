import S4Shape.Callee.PrepResume

/-!
[observed] The parent EntryPair bounds mapped source caller cells, but does not
bound every target caller cell. Adding an unallocated target-only caller binding
preserves the parent relation. A fresh nested allocation may then collide with it.
-- @ref LLP 0002.003#118-s4-the-route — expose the target caller freshness condition needed by nested prepared entries.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def futureBinding (cell : Nat) : Binding :=
  ⟨⟨"$unallocated-caller-cell",.bool,"$unallocated-caller-cell"⟩,cell,cell⟩

def padCaller (cell : Nat) (caller : Caller) : Caller :=
  {caller with frame := {caller.frame with bindings := caller.frame.bindings ++ [futureBinding cell]}}

def padCallers (cell : Nat) (c : Config) : Config :=
  {c with callers := c.callers.map (padCaller cell)}

theorem frameReady_padCallers (ready : FrameReady fn c) : FrameReady fn (padCallers cell c) := by
  obtain ⟨function,results,shape,distinct,bounds,roots,formals,private_,fresh,ranks⟩ := ready
  refine ⟨function,results,shape,distinct,bounds,roots,formals,private_,fresh,?_⟩
  intro caller member
  obtain ⟨old,oldMember,rfl⟩ := List.mem_map.mp member
  exact ranks old oldMember

def entryPair_padCallers (entries : EntryPair fn vn visible c d)
    (future : d.state.nextCell ≤ cell) : EntryPair fn vn visible c (padCallers cell d) where
  frozenReady := entries.frozenReady
  variantReady := frameReady_padCallers entries.variantReady
  parameterModes := entries.parameterModes
  frozenBindings := entries.frozenBindings
  variantBindings := entries.variantBindings
  variantBufferDistinct := entries.variantBufferDistinct
  variantPrivateFresh := by
    intro caller member owned ownedMember private_ privateMember outside
    obtain ⟨old,oldMember,rfl⟩ := List.mem_map.mp member
    rcases List.mem_append.mp ownedMember with original | extra
    · exact entries.variantPrivateFresh old oldMember owned original private_ privateMember outside
    · have same := List.mem_singleton.mp extra
      subst owned
      have bound := (entries.variantReady.2.2.2.2.1 private_ privateMember).1
      change private_.cell ≠ cell
      omega
  formals := entries.formals
  buffers := entries.buffers
  constants := entries.constants
  cells := {
    owns := entries.cells.owns
    rename := entries.cells.rename
    injective := entries.cells.injective
    callers := entries.cells.callers
    inouts := entries.cells.inouts
    bounds := entries.cells.bounds
    values := entries.cells.values
    publicOnly := entries.cells.publicOnly
    frozenSeparation := entries.cells.frozenSeparation
    variantSeparation := entries.cells.variantSeparation }
  aliases := entries.aliases
  memory := entries.memory

def Invocation.padCallers (i : Invocation q fn fn P) (future : i.variant.state.nextCell ≤ cell) :
    Invocation q fn fn P :=
  ⟨i.af,i.av,i.frozen,Callee.padCallers cell i.variant,i.pre,entryPair_padCallers i.entries future,
    i.same,i.contract,i.pools⟩

theorem effect_padCallers {writes : Addr → Prop} (effect : Effect fn c d writes mutable) :
    Effect fn (padCallers cell c) (padCallers cell d) writes mutable := by
  obtain ⟨frame,callers,grows,fresh,outside,initialized,cells,params,delta,log,written⟩ := effect
  exact ⟨frame,congrArg (List.map (padCaller cell)) callers,grows,fresh,outside,initialized,
    cells,params,delta,log,written⟩

theorem sync_padCallers {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (future : i.variant.state.nextCell ≤ cell)
    (paired : Sync writes mutable i c d) :
    Sync writes mutable (i.padCallers future) c (padCallers cell d) :=
  ⟨paired.control,paired.reached,paired.reads,paired.memory,paired.frozenEffect,
    effect_padCallers paired.variantEffect⟩

theorem no_preparedPair_of_variantCallerCollision
    (second : step q d = .next entered)
    (target : entered.frame.binding name = .ok private_)
    (notInout : name ∉ inoutNames vn)
    (callerMember : saved ∈ entered.callers) (ownedMember : owned ∈ saved.frame.bindings)
    (collision : private_.cell = owned.cell) : ¬ Nonempty (PreparedPair q fn vn P c d) := by
  rintro ⟨setup⟩
  have same := Transition.next.inj (second.symm.trans setup.variant.step)
  have frameEq := congrArg Config.frame same
  have callersEq := congrArg Config.callers same
  have binding : setup.entry.variant.frame.binding name = .ok private_ := by simpa only [frameEq] using target
  have member : saved ∈ setup.entry.variant.callers := by simpa only [callersEq] using callerMember
  have privateName : private_.decl.name = name := Hoare.binding_name binding
  have different := setup.entry.entries.variantPrivateFresh saved member owned ownedMember
    private_ (Hoare.binding_member binding) (by simpa only [privateName] using notInout)
  exact different collision

#print axioms entryPair_padCallers
#print axioms sync_padCallers
#print axioms no_preparedPair_of_variantCallerCollision
end S4Shape.Callee
