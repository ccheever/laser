import Validator.Lower.FragmentV1.Registers
import Validator.Lower.FragmentV1.Memory

/-!
[inferred] Local memory recipes do not assume that byte and halfword homes
fit the scaled immediate field. B can use these recipes, or establish equality
to them in a separate lowering certificate.
-- @ref LLP 0002.003#34-producers — checked location recipes include materialized offsets and inout dereferences.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
open FragmentV1Machine
namespace Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

@[simp] theorem write_reg_mem (s : Arm64.State) (r : Fin 31) (v : Addr) :
    (s.writeX (reg r) v).mem = s.mem := by
  simp [Arm64.State.writeX, r.isLt]

@[simp] theorem write_reg_sp (s : Arm64.State) (r : Fin 31) (v : Addr) :
    (s.writeX (reg r) v).sp = s.sp := by
  simp [Arm64.State.writeX, r.isLt]

/-- Four wide moves followed by register ADD; valid for every 64-bit offset. -/
def addressCode (dst base : Fin 31) (offset : Nat) : List Arm64.Instr :=
  constant dst (BitVec.ofNat 64 offset) ++ [add dst base dst]

theorem addressCode_value (s : Arm64.State) (dst base : Fin 31) (offset : Nat)
    (h : base ≠ dst) :
    (Lower.execList (addressCode dst base offset) s).x dst =
      s.x base + BitVec.ofNat 64 offset := by
  simp [addressCode, add_correct, constant_value, constant_other, h]

theorem addressCode_other (s : Arm64.State) (dst base q : Fin 31) (offset : Nat)
    (h : q ≠ dst) :
    (Lower.execList (addressCode dst base offset) s).x q = s.x q := by
  simp [addressCode, add_correct, write_reg_other, constant_other, h]

theorem addressCode_mem (s : Arm64.State) (dst base : Fin 31) (offset : Nat) :
    (Lower.execList (addressCode dst base offset) s).mem = s.mem := by
  simp [addressCode, add_correct, constant_mem]

theorem addressCode_pc (s : Arm64.State) (dst base : Fin 31) (offset : Nat) :
    (Lower.execList (addressCode dst base offset) s).pc = s.pc+20 := by
  simp [addressCode, add_correct, constant_pc, BitVec.add_assoc]

def directOffset (size : Arm64.Size) (offset : Nat) : Bool :=
  decide (offset % size.bytes = 0 ∧ offset / size.bytes < 4096)

def memoryAt (load : Bool) (size : Arm64.Size) (rt base scratch : Fin 31)
    (offset : Nat) : List Arm64.Instr :=
  if directOffset size offset then
    [.memory load size (reg rt) (reg base) (.offset (BitVec.ofNat 64 offset))]
  else addressCode scratch base offset ++
    [.memory load size (reg rt) (reg scratch) (.offset 0)]

theorem directOffset_spec (size : Arm64.Size) (offset : Nat) :
    directOffset size offset = true ↔ offset % size.bytes = 0 ∧ offset / size.bytes < 4096 := by
  simp [directOffset]

/-- A checked counterexample to using a scaled byte offset for every home. -/
theorem narrow_offset_4096 : directOffset .b 4096 = false ∧
    directOffset .h 8192 = false ∧ directOffset .w 16384 = false ∧
    directOffset .x 32768 = false := by decide

theorem load_offset (s : Arm64.State) (size : Arm64.Size) (rt base : Fin 31) (off : Addr)
    (hs : size ≠ .q) :
    Arm64.exec (.memory true size (reg rt) (reg base) (.offset off)) s =
      {s.writeX (reg rt) ((s.mem.readLE (s.x base+off) size.bytes).setWidth 64)
        with pc := s.pc+4} := by
  rw [Lower.exec_memory]
  cases size <;> simp_all [Arm64.execMemory, Arm64.address, Arm64.writeback]

theorem store_offset (s : Arm64.State) (size : Arm64.Size) (rt base : Fin 31) (off : Addr)
    (hs : size ≠ .q) :
    Arm64.exec (.memory false size (reg rt) (reg base) (.offset off)) s =
      {s with mem := (s.mem.writeLE (s.x base+off) size.bytes
        ((s.x rt).setWidth (8*size.bytes))), pc := s.pc+4} := by
  rw [Lower.exec_memory]
  cases size <;> simp_all [Arm64.execMemory, Arm64.address, Arm64.writeback]

theorem memoryAt_load (s : Arm64.State) (size : Arm64.Size)
    (rt base scratch : Fin 31) (offset : Nat) (hs : size ≠ .q) (hb : base ≠ scratch) :
    (Lower.execList (memoryAt true size rt base scratch offset) s).x rt =
      (s.mem.readLE (s.x base+BitVec.ofNat 64 offset) size.bytes).setWidth 64 := by
  unfold memoryAt
  split
  · simp [load_offset, hs]
  · simp [load_offset, hs, addressCode_value, hb, addressCode_mem, BitVec.add_zero]

theorem memoryAt_load_mem (s : Arm64.State) (size : Arm64.Size)
    (rt base scratch : Fin 31) (offset : Nat) (hs : size ≠ .q) :
    (Lower.execList (memoryAt true size rt base scratch offset) s).mem = s.mem := by
  unfold memoryAt
  split <;> simp [load_offset, hs, addressCode_mem]

theorem memoryAt_load_other (s : Arm64.State) (size : Arm64.Size)
    (rt base scratch q : Fin 31) (offset : Nat) (hs : size ≠ .q)
    (hr : q ≠ rt) (ht : q ≠ scratch) :
    (Lower.execList (memoryAt true size rt base scratch offset) s).x q = s.x q := by
  unfold memoryAt
  split <;> simp [load_offset, hs, write_reg_other, addressCode_other, hr, ht]

theorem memoryAt_store (s : Arm64.State) (size : Arm64.Size)
    (rt base scratch : Fin 31) (offset : Nat) (hs : size ≠ .q)
    (hb : base ≠ scratch) (hr : rt ≠ scratch) :
    (Lower.execList (memoryAt false size rt base scratch offset) s).mem =
      s.mem.writeLE (s.x base+BitVec.ofNat 64 offset) size.bytes
        ((s.x rt).setWidth (8*size.bytes)) := by
  unfold memoryAt
  split
  · simp [store_offset, hs]
  · simp [store_offset, hs, addressCode_value, addressCode_other, addressCode_mem,
      hb, hr, BitVec.add_zero]

theorem memoryAt_store_other (s : Arm64.State) (size : Arm64.Size)
    (rt base scratch q : Fin 31) (offset : Nat) (hs : size ≠ .q) (ht : q ≠ scratch) :
    (Lower.execList (memoryAt false size rt base scratch offset) s).x q = s.x q := by
  unfold memoryAt
  split <;> simp [store_offset, hs, addressCode_other, ht]

/-- Inout first loads the borrowed address; the second load reads its cell. -/
def indirectLoad (size : Arm64.Size) (dst base pointer scratch : Fin 31)
    (offset : Nat) : List Arm64.Instr :=
  memoryAt true .x pointer base scratch offset ++
    [.memory true size (reg dst) (reg pointer) (.offset 0)]

theorem indirectLoad_value (s : Arm64.State) (size : Arm64.Size)
    (dst base pointer scratch : Fin 31) (offset : Nat) (hs : size ≠ .q)
    (hb : base ≠ scratch) :
    (Lower.execList (indirectLoad size dst base pointer scratch offset) s).x dst =
      (s.mem.readLE (s.mem.readLE (s.x base+BitVec.ofNat 64 offset) 8) size.bytes).setWidth 64 := by
  simp [indirectLoad, load_offset, hs, memoryAt_load, memoryAt_load_mem, hb,
    Arm64.Size.bytes, BitVec.add_zero]

def indirectStore (size : Arm64.Size) (src base pointer scratch : Fin 31)
    (offset : Nat) : List Arm64.Instr :=
  memoryAt true .x pointer base scratch offset ++
    [.memory false size (reg src) (reg pointer) (.offset 0)]

theorem indirectStore_mem (s : Arm64.State) (size : Arm64.Size)
    (src base pointer scratch : Fin 31) (offset : Nat) (hs : size ≠ .q)
    (hb : base ≠ scratch) (hp : src ≠ pointer) (ht : src ≠ scratch) :
    (Lower.execList (indirectStore size src base pointer scratch offset) s).mem =
      s.mem.writeLE (s.mem.readLE (s.x base+BitVec.ofNat 64 offset) 8) size.bytes
        ((s.x src).setWidth (8*size.bytes)) := by
  simp [indirectStore, store_offset, hs, memoryAt_load, memoryAt_load_mem,
    memoryAt_load_other, hb, hp, ht, Arm64.Size.bytes, BitVec.add_zero]

/-- The recipe conclusion is over fetched encoded words, not a second interpreter. -/
theorem encoded_load (s : FragmentV1Machine.State) (size : Arm64.Size)
    (rt base scratch : Fin 31) (offset : Nat) (hs : size ≠ .q) (hb : base ≠ scratch)
    (hd : Word.Decodes (memoryAt true size rt base scratch offset) s) :
    ∃ t, FragmentV1Machine.run (memoryAt true size rt base scratch offset).length s = some t ∧
      t.machine.x rt =
        (s.machine.mem.readLE (s.machine.x base+BitVec.ofNat 64 offset) size.bytes).setWidth 64 := by
  exact ⟨_, Word.run_of_decodes _ s hd, by rw [Word.execute_machine]; exact memoryAt_load _ _ _ _ _ _ hs hb⟩

theorem encoded_indirectLoad (s : FragmentV1Machine.State) (size : Arm64.Size)
    (dst base pointer scratch : Fin 31) (offset : Nat) (hs : size ≠ .q) (hb : base ≠ scratch)
    (hd : Word.Decodes (indirectLoad size dst base pointer scratch offset) s) :
    ∃ t, FragmentV1Machine.run (indirectLoad size dst base pointer scratch offset).length s = some t ∧
      t.machine.x dst = (s.machine.mem.readLE
        (s.machine.mem.readLE (s.machine.x base+BitVec.ofNat 64 offset) 8) size.bytes).setWidth 64 := by
  exact ⟨_, Word.run_of_decodes _ s hd,
    by rw [Word.execute_machine]; exact indirectLoad_value _ _ _ _ _ _ _ hs hb⟩

#print axioms addressCode_value
#print axioms memoryAt_load
#print axioms memoryAt_store
#print axioms indirectStore_mem
#print axioms encoded_indirectLoad
end Recipe
end Validator.Lower.FragmentV1
