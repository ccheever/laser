import Validator.Lower.FragmentV1.Homes

/-!
[inferred] A register assignment changes its allocated register; a frame or
inout assignment writes only the scalar bytes and updates initialization.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — typed scalar location writes.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false

def typedStore (ty : Ty) (src base scratch : Fin 31) (offset : Nat) : List Arm64.Instr :=
  memoryAt false (scalarSize ty) src base scratch offset

theorem typedStore_bool (s : Arm64.State) (b : Bool) (src base scratch : Fin 31)
    (offset : Nat) (hb : base ≠ scratch) (hr : src ≠ scratch)
    (hv : s.x src = valueBits (.bool b)) :
    (Lower.execList (typedStore .bool src base scratch offset) s).mem =
      (Value.bool b).write s.mem (s.x base+BitVec.ofNat 64 offset) := by
  rw [typedStore, memoryAt_store s _ _ _ _ _ (by decide) hb hr, hv]
  cases b <;> rfl

theorem typedStore_int (s : Arm64.State) (w : Width) (sg : Signedness) (kind : SourceKind)
    (v : BitVec w.bits) (src base scratch : Fin 31) (offset : Nat)
    (hb : base ≠ scratch) (hr : src ≠ scratch) (hv : s.x src = valueBits (.bits w v)) :
    (Lower.execList (typedStore (.int w sg kind) src base scratch offset) s).mem =
      (Value.bits w v).write s.mem (s.x base+BitVec.ofNat 64 offset) := by
  rw [typedStore, memoryAt_store s _ _ _ _ _ (scalarSize_ne_q _ (by simp)) hb hr, hv]
  cases w <;> simp [scalarSize, valueBits, Value.write, Arm64.Size.bytes, Width.bits,
    BitVec.setWidth_setWidth_of_le]

def writeHome (layout : FunctionFrame) (home : Home)
    (src pointer scratch : Fin 31) : List Arm64.Instr :=
  if home.indirect then
    memoryAt true .x pointer 6 scratch (layout.offset+home.offset) ++
      typedStore home.ty src pointer scratch 0
  else match home.register with
    | some r => [move r src]
    | none => typedStore home.ty src 6 scratch (layout.offset+home.offset)

theorem writeHome_register (layout : FunctionFrame) (home : Home)
    (src pointer scratch r : Fin 31) (s : Arm64.State)
    (hi : home.indirect = false) (hr : home.register = some r) :
    (Lower.execList (writeHome layout home src pointer scratch) s).x r = s.x src ∧
      (Lower.execList (writeHome layout home src pointer scratch) s).mem = s.mem := by
  simp [writeHome, hi, hr, move_correct]

theorem writeHome_frame (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (src pointer scratch : Fin 31) (s : Arm64.State)
    (hi : home.indirect = false) (hr : home.register = none) (ht : home.ty ≠ .lane128)
    (hb : (6 : Fin 31) ≠ scratch) (hs : src ≠ scratch) (hf : s.x 6 = a.frames) :
    (Lower.execList (writeHome layout home src pointer scratch) s).mem =
      s.mem.writeLE (homeAddress a layout home) (scalarSize home.ty).bytes
        ((s.x src).setWidth (8*(scalarSize home.ty).bytes)) := by
  simp [writeHome, hi, hr, typedStore, memoryAt_store, scalarSize_ne_q home.ty ht,
    hb, hs, hf, homeAddress]

theorem writeHome_indirect (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (src pointer scratch : Fin 31) (s : Arm64.State)
    (hi : home.indirect = true) (ht : home.ty ≠ .lane128)
    (hb : (6 : Fin 31) ≠ scratch) (hp : src ≠ pointer) (hs : src ≠ scratch)
    (hps : pointer ≠ scratch) (hf : s.x 6 = a.frames) :
    (Lower.execList (writeHome layout home src pointer scratch) s).mem =
      s.mem.writeLE (s.mem.readLE (homeAddress a layout home) 8) (scalarSize home.ty).bytes
        ((s.x src).setWidth (8*(scalarSize home.ty).bytes)) := by
  simp [writeHome, hi, typedStore, memoryAt_store, memoryAt_load,
    memoryAt_load_mem, memoryAt_load_other, scalarSize_ne_q home.ty ht,
    hb, hp, hs, hps, hf, homeAddress, Arm64.Size.bytes, BitVec.add_zero]

theorem encoded_store (s : FragmentV1Machine.State) (size : Arm64.Size)
    (src base scratch : Fin 31) (offset : Nat) (ht : size ≠ .q)
    (hb : base ≠ scratch) (hs : src ≠ scratch)
    (hd : Word.Decodes (memoryAt false size src base scratch offset) s) :
    ∃ t, FragmentV1Machine.run (memoryAt false size src base scratch offset).length s = some t ∧
      t.machine.mem = s.machine.mem.writeLE (s.machine.x base+BitVec.ofNat 64 offset)
        size.bytes ((s.machine.x src).setWidth (8*size.bytes)) := by
  exact ⟨_, Word.run_of_decodes _ s hd,
    by rw [Word.execute_machine]; exact memoryAt_store _ _ _ _ _ _ ht hb hs⟩

#print axioms typedStore_int
#print axioms writeHome_indirect
#print axioms encoded_store
end Recipe
end Validator.Lower.FragmentV1
