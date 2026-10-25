import Validator.Lower.FragmentV1.CompactMemory
import Validator.Lower.FragmentV1.RawIngress

/-!
[inferred] Descriptor-initialization blocks used by B2's ingress. Each value
rule starts with arbitrary private bytes and each initialization rule records
actual full-slot stores, including materialized addresses.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive descriptors from captured raw arguments.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

def constantSlot (target : Nat) (value : Addr) : List Arm64.Instr :=
  compactConstant 0 value ++ compactMemoryAt false .x 0 6 target

def copySlot (target source : Nat) : List Arm64.Instr :=
  compactMemoryAt true .x 0 6 source ++ compactMemoryAt false .x 0 6 target

def addSlot (target source : Nat) (delta : Addr) : List Arm64.Instr :=
  compactMemoryAt true .x 0 6 source ++ compactConstant 1 delta ++
    [add 0 0 1] ++ compactMemoryAt false .x 0 6 target

theorem constantSlot_mem (s : Arm64.State) (target : Nat) (value : Addr) :
    (Lower.execList (constantSlot target value) s).mem =
      s.mem.writeLE (s.x 6+BitVec.ofNat 64 target) 8 value := by
  simp [constantSlot, compactMemoryAt_store, compactConstant_value,
    compactConstant_other, compactConstant_mem, Arm64.Size.bytes]

theorem copySlot_mem (s : Arm64.State) (target source : Nat) :
    (Lower.execList (copySlot target source) s).mem =
      s.mem.writeLE (s.x 6+BitVec.ofNat 64 target) 8
        (s.mem.readLE (s.x 6+BitVec.ofNat 64 source) 8) := by
  simp [copySlot, compactMemoryAt_store, compactMemoryAt_load,
    compactMemoryAt_load_mem, compactMemoryAt_load_other, Arm64.Size.bytes]

theorem addSlot_mem (s : Arm64.State) (target source : Nat) (delta : Addr) :
    (Lower.execList (addSlot target source delta) s).mem =
      s.mem.writeLE (s.x 6+BitVec.ofNat 64 target) 8
        (s.mem.readLE (s.x 6+BitVec.ofNat 64 source) 8+delta) := by
  simp [addSlot, compactMemoryAt_store, compactMemoryAt_load, compactMemoryAt_load_mem,
    compactMemoryAt_load_other, compactConstant_value, compactConstant_other,
    compactConstant_mem, Recipe.add_correct, write_reg_other, Arm64.Size.bytes]

theorem constantSlot_value (s : Arm64.State) (target : Nat) (value : Addr) :
    (Lower.execList (constantSlot target value) s).mem.readLE (s.x 6+BitVec.ofNat 64 target) 8 = value := by
  rw [constantSlot_mem]
  exact readLE_writeLE _ _ 8 _ (by decide)

theorem copySlot_value (s : Arm64.State) (target source : Nat) :
    (Lower.execList (copySlot target source) s).mem.readLE (s.x 6+BitVec.ofNat 64 target) 8 =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 source) 8 := by
  rw [copySlot_mem]
  exact readLE_writeLE _ _ 8 _ (by decide)

theorem addSlot_value (s : Arm64.State) (target source : Nat) (delta : Addr) :
    (Lower.execList (addSlot target source delta) s).mem.readLE (s.x 6+BitVec.ofNat 64 target) 8 =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 source) 8+delta := by
  rw [addSlot_mem]
  exact readLE_writeLE _ _ 8 _ (by decide)

/-- Eight actual stored bytes initialize the target even after address
materialization. No initialized-read assertion is hidden in this statement. -/
theorem compactMemoryAt_initializes (s : FragmentV1Machine.State) (rt base : Fin 31)
    (off : Nat) (hb : base ≠ 17) :
    SlotInitialized (Word.execute (compactMemoryAt false .x rt base off) s)
      (s.machine.x base+BitVec.ofNat 64 off) := by
  unfold compactMemoryAt
  split
  · simpa only [Word.execute, Arm64.address, read_reg] using
      store_slotInitialized s (reg rt) (reg base) (BitVec.ofNat 64 off)
  · rw [Word.execute_append]
    have ha : (Word.execute (compactAddress 17 base off) s).machine.x 17 =
        s.machine.x base+BitVec.ofNat 64 off := by
      rw [Word.execute_machine]
      exact compactAddress_value s.machine 17 base off hb
    have hi := store_slotInitialized (Word.execute (compactAddress 17 base off) s)
      (reg rt) (reg 17) 0
    have haddr : (Arm64.address (Word.execute (compactAddress 17 base off) s).machine (reg 17) (.offset 0)).1 =
        s.machine.x base+BitVec.ofNat 64 off := by
      change (Word.execute (compactAddress 17 base off) s).machine.x 17+0 = _
      exact (BitVec.add_zero _).trans ha
    rw [haddr] at hi
    exact hi

theorem constantSlot_initialized (s : FragmentV1Machine.State) (target : Nat) (value : Addr) :
    SlotInitialized (Word.execute (constantSlot target value) s)
      (s.machine.x 6+BitVec.ofNat 64 target) := by
  rw [constantSlot, Word.execute_append]
  have hi := compactMemoryAt_initializes (Word.execute (compactConstant 0 value) s) 0 6 target (by decide)
  have hb : (Word.execute (compactConstant 0 value) s).machine.x 6 = s.machine.x 6 := by
    rw [Word.execute_machine]
    exact compactConstant_other _ _ _ _ (by decide)
  simpa only [hb] using hi

theorem copySlot_initialized (s : FragmentV1Machine.State) (target source : Nat) :
    SlotInitialized (Word.execute (copySlot target source) s)
      (s.machine.x 6+BitVec.ofNat 64 target) := by
  rw [copySlot, Word.execute_append]
  have hi := compactMemoryAt_initializes (Word.execute (compactMemoryAt true .x 0 6 source) s)
    0 6 target (by decide)
  have hb : (Word.execute (compactMemoryAt true .x 0 6 source) s).machine.x 6 = s.machine.x 6 := by
    rw [Word.execute_machine]
    exact compactMemoryAt_load_other _ _ _ _ _ _ (by decide) (by decide) (by decide)
  simpa only [hb] using hi

#print axioms addSlot_value
#print axioms compactMemoryAt_initializes
#print axioms constantSlot_initialized
end Recipe
end Validator.Lower.FragmentV1
