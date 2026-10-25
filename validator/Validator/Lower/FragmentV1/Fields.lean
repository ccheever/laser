import Validator.Lower.FragmentV1.CompactMemory
import Validator.Lower.FragmentV1.Homes

/-!
[inferred] Mutable-buffer field address calculation and B2's nonzero Boolean
field-load normalization. Descriptor reloads preserve the scaled index; public
field loads normalize arbitrary nonzero bytes unlike canonical private homes.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — field addressing follows the checked layout stride and offset.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 10000
attribute [-simp] Lower.exec_memory

def fieldOffsetCode (offset : Nat) : List Arm64.Instr :=
  if offset != 0 then compactConstant 2 (BitVec.ofNat 64 offset) ++ [add 0 0 2] else []

theorem fieldOffsetCode_value (s : Arm64.State) (off : Nat) :
    (Lower.execList (fieldOffsetCode off) s).x 0 = s.x 0+BitVec.ofNat 64 off := by
  unfold fieldOffsetCode
  split
  · simp [Recipe.add_correct, compactConstant_value, compactConstant_other]
  · rename_i hz
    have hzero : off = 0 := by simpa using hz
    simp [hzero]

theorem fieldOffsetCode_mem (s : Arm64.State) (off : Nat) :
    (Lower.execList (fieldOffsetCode off) s).mem = s.mem := by
  unfold fieldOffsetCode
  split <;> simp [Recipe.add_correct, compactConstant_mem]

def fieldAddressFromDescriptor (baseSlot stride offset : Nat) : List Arm64.Instr :=
  compactConstant 1 (BitVec.ofNat 64 stride) ++ [mul 0 0 1] ++
    compactMemoryAt true .x 1 6 baseSlot ++ [add 0 1 0] ++ fieldOffsetCode offset

theorem fieldAddressFromDescriptor_value (s : Arm64.State) (baseSlot stride offset : Nat) :
    (Lower.execList (fieldAddressFromDescriptor baseSlot stride offset) s).x 0 =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 baseSlot) 8+
        s.x 0*BitVec.ofNat 64 stride+BitVec.ofNat 64 offset := by
  simp [fieldAddressFromDescriptor, fieldOffsetCode_value, Recipe.add_correct, mul_correct,
    compactConstant_value, compactConstant_other, compactConstant_mem,
    compactMemoryAt_load, compactMemoryAt_load_mem, compactMemoryAt_load_other,
    write_reg_other, Arm64.Size.bytes]

theorem fieldAddressFromDescriptor_mem (s : Arm64.State) (baseSlot stride offset : Nat) :
    (Lower.execList (fieldAddressFromDescriptor baseSlot stride offset) s).mem = s.mem := by
  simp [fieldAddressFromDescriptor, fieldOffsetCode_mem, Recipe.add_correct, mul_correct,
    compactMemoryAt_load_mem, compactConstant_mem]

def compareZeroB (src : Fin 31) : Arm64.Instr :=
  .addSub .x64 true true 31 (reg src) (.shifted 31 .lsl 0)

theorem compareZeroB_correct (s : Arm64.State) (src : Fin 31) :
    Arm64.exec (compareZeroB src) s = Arm64.exec (compareZero src) s := by
  simp [compareZeroB, compareZero, Arm64.execAdd, Arm64.operand, Arm64.shift,
    Arm64.State.read, Arm64.State.write, Arm64.Width.bits, Arm64.State.readX]

def booleanizeB (dst src : Fin 31) : List Arm64.Instr :=
  [compareZeroB src,.select .x64 .csinc (reg dst) 31 31 0]

theorem booleanizeB_equiv (s : Arm64.State) (dst src : Fin 31) :
    Lower.execList (booleanizeB dst src) s = Lower.execList (booleanize dst src) s := by
  exact congrArg (fun state => Arm64.exec (.select .x64 .csinc (reg dst) 31 31 0) state)
    (compareZeroB_correct s src)

def fieldLoad (ty : Ty) : List Arm64.Instr :=
  compactMemoryAt true (scalarSize ty) 0 0 0 ++ if ty = .bool then booleanizeB 0 0 else []

theorem directOffset_zero (size : Arm64.Size) : directOffset size 0 = true := by cases size <;> rfl

theorem fieldLoad_equiv (ty : Ty) (s : Arm64.State) :
    Lower.execList (fieldLoad ty) s = Lower.execList (typedLoad ty 0 0 17 0) s := by
  simp only [fieldLoad, typedLoad, compactMemoryAt, memoryAt, directOffset_zero, ite_true,
    Lower.execList_append]
  split
  · exact booleanizeB_equiv _ 0 0
  · rfl

theorem fieldLoad_value (ty : Ty) (s : Arm64.State) (ht : ty ≠ .lane128) :
    (Lower.execList (fieldLoad ty) s).x 0 = valueBits (ty.read s.mem (s.x 0)) := by
  rw [fieldLoad_equiv, typedLoad_value s ty 0 0 17 0 ht (by decide)]
  simp

#print axioms fieldAddressFromDescriptor_value
#print axioms fieldLoad_value
end Recipe
end Validator.Lower.FragmentV1
