import S4Homes.Recipe.CallRows.Contracts
import S4Homes.R3.HomeTransport
import Validator.Lower.FragmentV1.Simulation.Expressions.LoadFrame

/-!
[inferred] Defined cells supply every initialization premise of a wide read.
Direct register reads use no memory. Indirect reads use the initialized
pointer plus the defined canonical ancestor value from BindingRel.
-- @ref LLP 0002.003#118-s4-the-route — derive load safety from defined homes only.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows
open R3
open Showcase.FragmentV1 FragmentV1Machine Validator.Lower.FragmentV1.Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

theorem defined_home_read (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (layout : FunctionFrame)
    (layoutMember : layout ∈ image.allocation.frames)
    (bindings : BindingRel image a ir s ir.frame layout true)
    (binding : Binding) (bindingMember : binding ∈ ir.frame.bindings) (value : Value)
    (defined : ir.state.cells binding.cell = some value) :
    ∃ home ∈ layout.homes, home.name = binding.decl.name ∧ home.ty = binding.decl.ty ∧
      Word.Safe (readHomeCode layout home) s ∧
      (Lower.execList (readHomeCode layout home) s.machine).x 0 = valueBits value := by
  obtain ⟨home, homeMember, name, ty, aliases, values⟩ := bindings binding bindingMember
  obtain ⟨_, stored⟩ := values value defined
  simp only [Bool.true_and] at stored
  have homeValue : HomeValue a layout home s.machine value := by
    unfold HomeValue
    split
    · rename_i reg
      simpa only [reg, ite_true] using stored
    · rename_i mem
      have memory : SlotInitialized s (if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8
          else homeAddress a layout home) ∧
          home.ty.read s.machine.mem (if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8
          else homeAddress a layout home) = value ∧
          s.machine.mem.readLE (if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8
          else homeAddress a layout home) 8 = valueBits value := by
        simpa only [mem, Bool.false_eq_true, ite_false, ty] using stored
      exact memory.2
  refine ⟨home, homeMember, name, ty, ?_, readHome_value a layout home s.machine value related.frameBase homeValue⟩
  have region : frameRegion p a ∈ s.entry.regions := by
    rw [related.snapshot.2]
    exact privateFrameRegion_mem p a
  have slotBound : layout.offset + home.offset + 8 ≤ p.entry.frameBytes :=
    allocation_slot_bound p image.allocation h.allocation layout layoutMember home.offset
      (Simulation.Frames.home_is_slot layout home homeMember)
  unfold readHomeCode
  split
  · rename_i indirect
    have memory : SlotInitialized s (s.machine.mem.readLE (homeAddress a layout home) 8) := by
      simp only [indirect, Bool.not_true, Bool.and_false, Bool.false_eq_true, ite_false, ite_true] at stored
      exact stored.1
    obtain ⟨pointer, caller, _, ancestor, ancestorMember, _, ahome, ahomeMember,
      _, _, _, target, _⟩ := aliases indirect
    apply (Word.safe_append _ _ s).mpr
    refine ⟨compactSlot_safe p a s 16 _ true related.frameBase region related.artifactEntry.frameNoWrap slotBound
      (fun _ => pointer), ?_⟩
    let middle := Word.execute (compactMemoryAt true .x 16 6 (layout.offset+home.offset)) s
    apply Simulation.Expressions.compactLoad_safe middle .x 0 16 0 (by decide) (by decide)
    have middleAddress : middle.machine.x 16 = s.machine.mem.readLE (homeAddress a layout home) 8 := by
      rw [Word.execute_machine, compactMemoryAt_load _ .x _ _ _ (by decide) (by decide), related.frameBase]
      rfl
    have middleInitialized : middle.initialized = s.initialized :=
      Simulation.Expressions.execute_initialized_of_noStores _ _ (Simulation.Expressions.compactLoad_noStores .x 16 6 _)
    have targetEq : s.machine.mem.readLE (homeAddress a layout home) 8 = homeAddress a ancestor ahome := by
      simpa only [indirect, ite_true] using target
    have ancestorInitialized : SlotInitialized s (homeAddress a ancestor ahome) := targetEq ▸ memory
    have allowed := slot_access p a s (ancestor.offset+ahome.offset) true related.frameBase region
      related.artifactEntry.frameNoWrap
      (allocation_slot_bound p image.allocation h.allocation ancestor ancestorMember ahome.offset
        (Simulation.Frames.home_is_slot ancestor ahome ahomeMember)) (fun _ => ancestorInitialized)
    have address : middle.machine.x 16 + BitVec.ofNat 64 0 = homeAddress a ancestor ahome :=
      (BitVec.add_zero (middle.machine.x 16)).trans (middleAddress.trans targetEq)
    have middleEntry : middle.entry = s.entry := Word.execute_entry _ _
    rw [address]
    simpa only [FragmentV1Machine.AccessAllowed, middleEntry, middleInitialized, homeAddress] using allowed
  · rename_i indirect
    have direct : home.indirect = false := Bool.eq_false_iff.mpr indirect
    cases register : home.register with
    | some r =>
      apply Word.safe_of_no_access
      intro instruction member state
      have same := List.mem_singleton.mp member
      subst instruction
      rfl
    | none =>
      have initialized : SlotInitialized s (homeAddress a layout home) := by
        simp only [register, direct, Option.isSome_none, Bool.false_and, Bool.false_eq_true,
          ite_false] at stored
        exact stored.1
      exact compactSlot_safe p a s 0 _ true related.frameBase region related.artifactEntry.frameNoWrap slotBound
        (fun _ => initialized)

#print axioms defined_home_read
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows
