import Validator.Lower.FragmentV1.Locations
import Validator.Lower.FragmentV1.Compact

/-!
[inferred] B2's out-of-range memory recipe uses compact MOVZ/MOVK constants
and x17 for address materialization. These rules cover narrow homes beyond
their scaled immediate range and do not assume a small frame.
-- @ref LLP 0002.003#34-producers — address materialization is part of the checked recipe.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

def compactAddress (dst base : Fin 31) (offset : Nat) : List Arm64.Instr :=
  compactConstant dst (BitVec.ofNat 64 offset) ++ [add dst base dst]

theorem compactAddress_value (s : Arm64.State) (dst base : Fin 31) (offset : Nat) (h : base ≠ dst) :
    (Lower.execList (compactAddress dst base offset) s).x dst = s.x base+BitVec.ofNat 64 offset := by
  simp [compactAddress, Recipe.add_correct, compactConstant_value, compactConstant_other, h]

theorem compactAddress_other (s : Arm64.State) (dst base q : Fin 31) (offset : Nat) (h : q ≠ dst) :
    (Lower.execList (compactAddress dst base offset) s).x q = s.x q := by
  simp [compactAddress, Recipe.add_correct, compactConstant_other, write_reg_other, h]

theorem compactAddress_mem (s : Arm64.State) (dst base : Fin 31) (offset : Nat) :
    (Lower.execList (compactAddress dst base offset) s).mem = s.mem := by
  simp [compactAddress, Recipe.add_correct, compactConstant_mem]

def compactMemoryAt (load : Bool) (size : Arm64.Size) (rt base : Fin 31) (offset : Nat) : List Arm64.Instr :=
  if directOffset size offset then
    [.memory load size (reg rt) (reg base) (.offset (BitVec.ofNat 64 offset))]
  else compactAddress 17 base offset ++ [.memory load size (reg rt) (reg 17) (.offset 0)]

theorem compactMemoryAt_load (s : Arm64.State) (size : Arm64.Size)
    (rt base : Fin 31) (offset : Nat) (hs : size ≠ .q) (hb : base ≠ 17) :
    (Lower.execList (compactMemoryAt true size rt base offset) s).x rt =
      (s.mem.readLE (s.x base+BitVec.ofNat 64 offset) size.bytes).setWidth 64 := by
  unfold compactMemoryAt
  split <;> simp [load_offset, hs, compactAddress_value, hb, compactAddress_mem, BitVec.add_zero]

theorem compactMemoryAt_load_mem (s : Arm64.State) (size : Arm64.Size)
    (rt base : Fin 31) (offset : Nat) (hs : size ≠ .q) :
    (Lower.execList (compactMemoryAt true size rt base offset) s).mem = s.mem := by
  unfold compactMemoryAt
  split <;> simp [load_offset, hs, compactAddress_mem]

theorem compactMemoryAt_load_other (s : Arm64.State) (size : Arm64.Size)
    (rt base q : Fin 31) (offset : Nat) (hs : size ≠ .q) (hr : q ≠ rt) (ht : q ≠ 17) :
    (Lower.execList (compactMemoryAt true size rt base offset) s).x q = s.x q := by
  unfold compactMemoryAt
  split <;> simp [load_offset, hs, write_reg_other, compactAddress_other, hr, ht]

theorem compactMemoryAt_store (s : Arm64.State) (size : Arm64.Size)
    (rt base : Fin 31) (offset : Nat) (hs : size ≠ .q) (hb : base ≠ 17) (hr : rt ≠ 17) :
    (Lower.execList (compactMemoryAt false size rt base offset) s).mem =
      s.mem.writeLE (s.x base+BitVec.ofNat 64 offset) size.bytes
        ((s.x rt).setWidth (8*size.bytes)) := by
  unfold compactMemoryAt
  split <;> simp [store_offset, hs, compactAddress_value, compactAddress_other,
    compactAddress_mem, hb, hr, BitVec.add_zero]

theorem compactMemoryAt_store_other (s : Arm64.State) (size : Arm64.Size)
    (rt base q : Fin 31) (offset : Nat) (hs : size ≠ .q) (h : q ≠ 17) :
    (Lower.execList (compactMemoryAt false size rt base offset) s).x q = s.x q := by
  unfold compactMemoryAt
  split <;> simp [store_offset, hs, compactAddress_other, h]

/-- Forwarding an inout passes the saved ancestor address, not its own slot. -/
def compactHomePointer (layout : FunctionFrame) (home : Home) : List Arm64.Instr :=
  if home.indirect then compactMemoryAt true .x 0 6 (layout.offset+home.offset)
  else compactAddress 0 6 (layout.offset+home.offset)

theorem compactHomePointer_value (s : Arm64.State) (layout : FunctionFrame) (home : Home) :
    (Lower.execList (compactHomePointer layout home) s).x 0 =
      if home.indirect then s.mem.readLE (s.x 6+BitVec.ofNat 64 (layout.offset+home.offset)) 8
      else s.x 6+BitVec.ofNat 64 (layout.offset+home.offset) := by
  unfold compactHomePointer
  split <;> simp [compactMemoryAt_load, compactAddress_value, Arm64.Size.bytes]

#print axioms compactMemoryAt_load
#print axioms compactMemoryAt_store
#print axioms compactHomePointer_value
end Recipe
end Validator.Lower.FragmentV1
