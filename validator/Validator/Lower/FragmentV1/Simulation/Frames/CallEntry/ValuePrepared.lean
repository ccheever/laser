import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.Ready
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.FormalHomes

/-!
[inferred] A value argument extends prepared binding storage while retaining
earlier supplied values and aliases. Distinct source cells and checked home
offsets justify both halves of that preservation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — match actual source value preparation to its encoded store.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem value_prepared (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (fn : Function) (lookup : p.function fn.name = .ok fn)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (before after : Prepared) (name : Name) (expr : Expr)
    (param : Param.value name ∈ fn.params)
    (source : prepareArg ir.frame before (.value name) (.value expr) = .ok after)
    (invariant : SourcePrepared fn ir.state.nextCell ir.frame ir.state before)
    (ready : PreparedBindings image a ir callee before s) (start finish : Nat)
    (window : Window whole (prepareArgument ctx callee (.value name) (.value expr)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start)
    (callerBound : ∀ binding ∈ ir.frame.bindings, binding.cell < ir.state.nextCell) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      PreparedBindings image a ir callee after t ∧ LiveSlotsSame image a ir s t ∧
      DescriptorSlotsSame a callee s t := by
  cases argumentTransfer ir.frame before after (.value name) (.value expr) source with
  | value dst arg value state unsupplied evaluated written =>
    have notSupplied : name ∉ before.supplied := by simpa using unsupplied
    have evaluation : Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value := by
      rw [← eval_cells ir.frame before.state ir.state
        (fun binding member => invariant.oldCells binding.cell (callerBound binding member)) expr]
      exact evaluated
    obtain ⟨home, t, homeFound, segment, tData, tPC, bits, initialized, preserved, live⟩ :=
      value_setup p candidate image static a ir s ctx context data whole labels all bytes gathered pools resolved
        callee member fresh name expr value start finish window pc evaluation
    obtain ⟨target, targetFound, targetMember, targetName, typed, stateEq⟩ :=
      write_effect before.callee before.state state name value written
    have hm := home_lookup callee name home homeFound
    have homeType := formal_home_type p candidate image static fn (lookup_function lookup).1 callee member function
      before.callee invariant.declarations invariant.names target targetMember home hm.1 (hm.2.trans targetName.symm)
    have direct := value_home_direct p candidate image static fn lookup callee member function name param home homeFound
    refine ⟨t, segment, tData, tPC, ?_, live, ?_⟩
    rotate_left
    · intro descriptor dm
      have slots := live_descriptor callee descriptor dm
      have separate := home_descriptor_ne p image.allocation static.allocation callee member home hm.1 descriptor dm
      exact ⟨preserved descriptor.baseOffset (live_is_slot callee _ slots.1) (Ne.symm separate.1),
        preserved descriptor.lengthOffset (live_is_slot callee _ slots.2) (Ne.symm separate.2)⟩
    intro binding bindingMember supplied
    rcases List.mem_cons.mp supplied with sameName | supplied
    · have same := key_injective (·.decl.name) before.callee.bindings invariant.names binding target
        bindingMember targetMember (sameName.trans targetName.symm)
      subst binding
      apply value_ready image a ir callee state t target home hm.1 (hm.2.trans targetName.symm) homeType
        (home_scalar p candidate image static callee member home hm.1) direct
        value ?_ typed initialized bits
      rw [stateEq]
      simp only [State.setCell, ite_true]
    · have differentName : binding.decl.name ≠ name := by
        intro same
        exact notSupplied (same ▸ supplied)
      have differentCell : binding.cell ≠ target.cell := by
        intro same
        have bindingEq := key_injective (·.cell) before.callee.bindings invariant.cells binding target
          bindingMember targetMember same
        exact differentName ((congrArg (fun binding : Binding => binding.decl.name) bindingEq).trans targetName)
      apply ReadyBinding.transport image a ir callee before.state state s t binding
        (ready binding bindingMember supplied) ?_ ?_
      · rw [stateEq]
        simp only [State.setCell, if_neg differentCell]
      · intro previous previousMember previousName
        apply preserved previous.offset (home_is_slot callee previous previousMember)
        apply home_offsets_ne p candidate image static callee member previous home previousMember hm.1
        rw [previousName, hm.2]
        exact differentName

#print axioms value_prepared
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
