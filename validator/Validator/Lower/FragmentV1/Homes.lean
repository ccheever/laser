import Validator.Lower.FragmentV1.Locations
import Validator.Lower.Conditions

/-!
[inferred] Typed home reads use the frozen relation's target address, including
the extra pointer load for inout. Arbitrary nonzero boolean bytes normalize.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — scalar values are zero-extended at location boundaries.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false

def scalarSize : Ty → Arm64.Size
  | .bool => .b
  | .int .w8 .. => .b
  | .int .w16 .. => .h
  | .int .w32 .. => .w
  | .int .w64 .. => .x
  | .lane128 => .q

theorem scalarSize_ne_q (ty : Ty) (h : ty ≠ .lane128) : scalarSize ty ≠ .q := by
  cases ty with
  | bool => decide
  | int w _ _ => cases w <;> simp [scalarSize]
  | lane128 => exact False.elim (h rfl)

def compareZero (src : Fin 31) : Arm64.Instr :=
  .addSub .x64 true true 31 (reg src) (.imm 0)

def booleanize (dst src : Fin 31) : List Arm64.Instr :=
  [compareZero src, .select .x64 .csinc (reg dst) 31 31 0]

@[simp] theorem exec_csinc (s : Arm64.State) (d a b : Arm64.Reg) (cond : BitVec 4) :
    Arm64.exec (.select .x64 .csinc d a b cond) s =
      {s.write .x64 d (if Arm64.condition s.flags cond then s.read .x64 a else s.read .x64 b+1)
        with pc := s.pc+4} := rfl

theorem compareZero_correct (s : Arm64.State) (src : Fin 31) :
    Arm64.exec (compareZero src) s =
      {s with
        flags := (Arm64.addWithCarry (s.x src) (~~~(0 : Addr)) true).2
        pc := s.pc+4} := by
  simp [compareZero, Arm64.execAdd, Arm64.operand, Arm64.State.read,
    Arm64.State.write, Arm64.Width.bits, Arm64.State.writeX]

theorem csinc_bool (s : Arm64.State) (dst : Fin 31) :
    (Arm64.exec (.select .x64 .csinc (reg dst) 31 31 0) s).x dst =
      if s.flags.z then 0 else 1 := by
  simp [Arm64.State.read, Arm64.State.write, Arm64.Width.bits,
    Arm64.State.readX, Arm64.condition]

theorem compareZero_z (s : Arm64.State) (src : Fin 31) :
    (Arm64.exec (compareZero src) s).flags.z = (s.x src == 0) := by
  rw [compareZero_correct]
  exact Lower.sub_zero (s.x src) 0

theorem booleanize_correct (s : Arm64.State) (dst src : Fin 31) :
    (Lower.execList (booleanize dst src) s).x dst =
      if s.x src = 0 then 0 else 1 := by
  change (Arm64.exec (.select .x64 .csinc (reg dst) 31 31 0)
    (Arm64.exec (compareZero src) s)).x dst = _
  rw [csinc_bool, compareZero_z]
  by_cases h : s.x src = 0
  all_goals simp [h]

theorem booleanize_mem (s : Arm64.State) (dst src : Fin 31) :
    (Lower.execList (booleanize dst src) s).mem = s.mem := by
  have hm (t : Arm64.State) :
      (Arm64.exec (.select .x64 .csinc (reg dst) 31 31 0) t).mem = t.mem := by
    simp [Arm64.State.write, Arm64.Width.bits]
  change (Arm64.exec (.select .x64 .csinc (reg dst) 31 31 0)
    (Arm64.exec (compareZero src) s)).mem = _
  rw [hm, compareZero_correct]

def typedLoad (ty : Ty) (dst base scratch : Fin 31) (offset : Nat) : List Arm64.Instr :=
  memoryAt true (scalarSize ty) dst base scratch offset ++
    if ty = .bool then booleanize dst dst else []

private theorem byte_read (m : Mem) (addr : Addr) :
    m.readLE addr 1 = m addr := by
  change (0#0 ++ m addr) = m addr
  exact BitVec.append_of_zero_width _ _ rfl

private theorem byte_extend_zero (b : Byte) : b.setWidth 64 = 0#64 ↔ b = 0#8 := by
  constructor
  · intro h
    have hh := congrArg (BitVec.setWidth 8) h
    simpa [BitVec.setWidth_setWidth_of_le] using hh
  · intro h
    simp [h]

theorem typedLoad_value (s : Arm64.State) (ty : Ty) (dst base scratch : Fin 31)
    (offset : Nat) (ht : ty ≠ .lane128) (hb : base ≠ scratch) :
    (Lower.execList (typedLoad ty dst base scratch offset) s).x dst =
      valueBits (ty.read s.mem (s.x base+BitVec.ofNat 64 offset)) := by
  cases ty with
  | lane128 => exact False.elim (ht rfl)
  | bool =>
    simp [typedLoad, scalarSize, booleanize_correct, memoryAt_load, hb,
      Ty.read, valueBits, Arm64.Size.bytes, byte_read]
    split <;> simp_all [byte_extend_zero]
  | int w sign kind =>
    cases w <;> simp [typedLoad, scalarSize, memoryAt_load, hb,
      Ty.read, valueBits, Arm64.Size.bytes, Width.bits]

theorem typedLoad_mem (s : Arm64.State) (ty : Ty) (dst base scratch : Fin 31)
    (offset : Nat) (ht : ty ≠ .lane128) :
    (Lower.execList (typedLoad ty dst base scratch offset) s).mem = s.mem := by
  simp [typedLoad, memoryAt_load_mem, scalarSize_ne_q ty ht, booleanize_mem]
  split <;> simp [memoryAt_load_mem, scalarSize_ne_q ty ht, booleanize_mem]

def readHome (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (dst pointer scratch : Fin 31) : List Arm64.Instr :=
  if home.indirect then
    memoryAt true .x pointer 6 scratch (layout.offset+home.offset) ++
      typedLoad home.ty dst pointer scratch 0
  else match home.register with
    | some r => [move dst r]
    | none => typedLoad home.ty dst 6 scratch (layout.offset+home.offset)

/-- The pointer slot is never used as the referent's address. -/
theorem readHome_indirect (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (dst pointer scratch : Fin 31) (s : Arm64.State)
    (hi : home.indirect = true) (ht : home.ty ≠ .lane128)
    (hb : (6 : Fin 31) ≠ scratch) (hp : pointer ≠ scratch) (hf : s.x 6 = a.frames) :
    (Lower.execList (readHome a layout home dst pointer scratch) s).x dst =
      valueBits (home.ty.read s.mem (s.mem.readLE (homeAddress a layout home) 8)) := by
  simp [readHome, hi, typedLoad_value, ht, hp, memoryAt_load, hb,
    memoryAt_load_mem, hf, homeAddress, Arm64.Size.bytes, BitVec.add_zero]

theorem readHome_register (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (dst pointer scratch r : Fin 31) (s : Arm64.State)
    (hi : home.indirect = false) (hr : home.register = some r) :
    (Lower.execList (readHome a layout home dst pointer scratch) s).x dst = s.x r := by
  simp [readHome, hi, hr, move_correct]

theorem readHome_frame (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (dst pointer scratch : Fin 31) (s : Arm64.State)
    (hi : home.indirect = false) (hr : home.register = none) (ht : home.ty ≠ .lane128)
    (hb : (6 : Fin 31) ≠ scratch) (hf : s.x 6 = a.frames) :
    (Lower.execList (readHome a layout home dst pointer scratch) s).x dst =
      valueBits (home.ty.read s.mem (homeAddress a layout home)) := by
  simp [readHome, hi, hr, typedLoad_value, ht, hb, hf, homeAddress]

#print axioms booleanize_correct
#print axioms typedLoad_value
#print axioms readHome_indirect
end Recipe
end Validator.Lower.FragmentV1
