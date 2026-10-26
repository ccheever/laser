import S4Shape.Callee.PrepResume

/-!
[observed] The repaired EntryPair bounds every target caller cell. The bound
persists under Sync and excludes padding by a future allocation cell.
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

theorem effect_padCallers {writes : Addr → Prop} (effect : Effect fn c d writes mutable) :
    Effect fn (padCallers cell c) (padCallers cell d) writes mutable := by
  obtain ⟨frame,callers,grows,fresh,outside,initialized,cells,params,delta,log,written⟩ := effect
  exact ⟨frame,congrArg (List.map (padCaller cell)) callers,grows,fresh,outside,initialized,
    cells,params,delta,log,written⟩

theorem variant_caller_bounds_at_sync
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (paired : Sync writes mutable i c d) :
    ∀ caller ∈ d.callers, ∀ b ∈ caller.frame.bindings, b.cell < d.state.nextCell := by
  intro caller member b owned
  rw [paired.variantEffect.2.1] at member
  exact Nat.lt_of_lt_of_le (i.entries.variantCallerBounds caller member b owned)
    paired.variantEffect.2.2.1

theorem no_entryPair_padCallers (future : d.state.nextCell ≤ cell)
    (member : saved ∈ d.callers) :
    ¬ Nonempty (EntryPair fn vn visible c (padCallers cell d)) := by
  rintro ⟨entries⟩
  have caller : padCaller cell saved ∈ (padCallers cell d).callers :=
    List.mem_map.mpr ⟨saved,member,rfl⟩
  have binding : futureBinding cell ∈ (padCaller cell saved).frame.bindings := by
    simp [padCaller]
  have bound := entries.variantCallerBounds _ caller _ binding
  change cell < d.state.nextCell at bound
  omega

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

#print axioms variant_caller_bounds_at_sync
#print axioms no_entryPair_padCallers
#print axioms no_preparedPair_of_variantCallerCollision
end S4Shape.Callee
