import S4Homes.Recipe.Contracts
import S4Homes.R3.HomeRead
import S4Homes.R3.ExpressionProof.LoadFrame

/-!
[inferred] The new local RHS uses x1 and preserves the already computed x0.
Canonical values, full-slot initialization and alias safety are inherited
from the homes representation, independently of configured compilation.
-- @ref LLP 0002.003#118-s4-the-route — direct operands need no across-instruction cache fact.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 FragmentV1.Recipe
open R3 (ActionCode action_sequence action_memoryAt action_move)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

def homeOperandCode (layout : FunctionFrame) (home : Home) : List Arm64.Instr :=
  if home.indirect then
    compactMemoryAt true .x 16 6 (layout.offset+home.offset) ++ compactMemoryAt true .x 1 16 0
  else match home.register with
    | some r => [FragmentV1.Recipe.move 1 r]
    | none => compactMemoryAt true .x 1 6 (layout.offset+home.offset)

theorem homeOperand_recipe (layout : FunctionFrame) (home : Home) :
    ActionCode (readHome nozeroWide layout home 1) (homeOperandCode layout home) := by
  unfold readHome homeOperandCode
  split
  · change ActionCode (do
      FragmentV1Alloc.slot true 16 layout home.offset
      FragmentV1Alloc.memoryAt true .x 1 16 0) _
    exact action_sequence _ _ _ _ (action_memoryAt true .x 16 6 _) (action_memoryAt true .x 1 16 0)
  · cases register : home.register with
    | some r =>
      change ActionCode (FragmentV1Alloc.move (reg 1) (reg r)) [FragmentV1.Recipe.move 1 r]
      exact action_move 1 r
    | none =>
      change ActionCode (FragmentV1Alloc.memoryAt true .x 1 6 (layout.offset+home.offset)) _
      exact action_memoryAt true .x 1 6 (layout.offset+home.offset)

theorem homeOperand_value (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : Arm64.State) (value : Value) (base : s.x 6 = a.frames)
    (stored : R3.HomeValue a layout home s value) :
    (Lower.execList (homeOperandCode layout home) s).x 1 = valueBits value := by
  unfold homeOperandCode
  split
  · rename_i indirect
    have canonical : s.mem.readLE (s.mem.readLE (homeAddress a layout home) 8) 8 = valueBits value := by
      have whole : home.ty.read s.mem (s.mem.readLE (homeAddress a layout home) 8) = value ∧
          s.mem.readLE (s.mem.readLE (homeAddress a layout home) 8) 8 = valueBits value := by
        simpa only [R3.HomeValue, indirect, Bool.not_true, Bool.and_false, Bool.false_eq_true, ite_false, ite_true]
          using stored
      exact whole.2
    rw [Lower.execList_append, compactMemoryAt_load _ .x _ _ _ (by decide) (by decide),
      compactMemoryAt_load_mem _ .x _ _ _ (by decide),
      compactMemoryAt_load _ .x _ _ _ (by decide) (by decide), base]
    simpa only [Arm64.Size.bytes, BitVec.setWidth_eq, BitVec.add_zero, homeAddress] using canonical
  · rename_i indirect
    have indirect : home.indirect = false := Bool.eq_false_iff.mpr indirect
    cases register : home.register with
    | some r => simpa [R3.HomeValue, register, indirect, move_correct] using stored
    | none =>
      have canonical : s.mem.readLE (homeAddress a layout home) 8 = valueBits value := by
        have whole : home.ty.read s.mem (homeAddress a layout home) = value ∧
            s.mem.readLE (homeAddress a layout home) 8 = valueBits value := by
          simpa [R3.HomeValue, register, indirect] using stored
        exact whole.2
      rw [compactMemoryAt_load _ .x _ _ _ (by decide) (by decide), base]
      simpa only [Arm64.Size.bytes, BitVec.setWidth_eq, homeAddress] using canonical


theorem homeOperand_other (layout : FunctionFrame) (home : Home)
    (s : Arm64.State) (q : Fin 31) (h1 : q ≠ 1) (h16 : q ≠ 16) (h17 : q ≠ 17) :
    (Lower.execList (homeOperandCode layout home) s).x q = s.x q := by
  unfold homeOperandCode
  split
  · rw [Lower.execList_append,
      compactMemoryAt_load_other _ .x 1 16 q 0 (by decide) h1 h17,
      compactMemoryAt_load_other _ .x 16 6 q _ (by decide) h16 h17]
  · cases register : home.register with
    | some r => simp only [Lower.execList_cons, Lower.execList_nil,
        move_correct, write_reg_other _ 1 q _ h1]
    | none => exact compactMemoryAt_load_other _ .x 1 6 q _ (by decide) h1 h17

theorem homeOperand_preserves_left (layout : FunctionFrame) (home : Home) (s : Arm64.State) :
    (Lower.execList (homeOperandCode layout home) s).x 0 = s.x 0 :=
  homeOperand_other layout home s 0 (by decide) (by decide) (by decide)

theorem defined_home_operand (p : Program) (image : Image)
    (allocation : AllocationValid p image.allocation) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (layout : FunctionFrame)
    (layoutMember : layout ∈ image.allocation.frames)
    (bindings : BindingRel image a ir s ir.frame layout true)
    (binding : Binding) (bindingMember : binding ∈ ir.frame.bindings) (value : Value)
    (defined : ir.state.cells binding.cell = some value) :
    ∃ home ∈ layout.homes, home.name = binding.decl.name ∧ home.ty = binding.decl.ty ∧
      Word.Safe (homeOperandCode layout home) s ∧
      (Lower.execList (homeOperandCode layout home) s.machine).x 1 = valueBits value := by
  obtain ⟨home, homeMember, name, ty, aliases, values⟩ := bindings binding bindingMember
  obtain ⟨_, stored⟩ := values value defined
  simp only [Bool.true_and] at stored
  have homeValue : R3.HomeValue a layout home s.machine value := by
    unfold R3.HomeValue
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
  refine ⟨home, homeMember, name, ty, ?_, homeOperand_value a layout home s.machine value related.frameBase homeValue⟩
  have region : frameRegion p a ∈ s.entry.regions := by
    rw [related.snapshot.2]
    exact privateFrameRegion_mem p a
  have slotBound : layout.offset + home.offset + 8 ≤ p.entry.frameBytes :=
    allocation_slot_bound p image.allocation allocation layout layoutMember home.offset
      (Simulation.Frames.home_is_slot layout home homeMember)
  unfold homeOperandCode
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
    apply Simulation.Expressions.compactLoad_safe middle .x 1 16 0 (by decide) (by decide)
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
      (allocation_slot_bound p image.allocation allocation ancestor ancestorMember ahome.offset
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
      exact compactSlot_safe p a s 1 _ true related.frameBase region related.artifactEntry.frameNoWrap slotBound
        (fun _ => initialized)

#print axioms homeOperand_recipe
#print axioms homeOperand_value
#print axioms homeOperand_preserves_left
#print axioms defined_home_operand
end Validator.Lower.FragmentV1.S4Homes.Recipe
