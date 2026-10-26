import S4Homes.R3.HomeTransport
import S4Homes.R3.Data.CellWrite

/-!
[inferred] Full-width writes establish canonical live values from arbitrary
backing bytes. S3's byte-frame, register and scalar-read lemmas are reused;
neither destination initialization nor an old canonical value is required.
-- @ref LLP 0002.003#118-s4-the-route — first home writes initialize the full scalar slot.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Data
open Showcase.FragmentV1 Recipe Simulation.Frames
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

theorem writeHome_linear (layout : FunctionFrame) (home : Home) :
    linear (writeHomeCode layout home) = true := by
  unfold writeHomeCode
  split
  · simp [linear_append, compactMemoryAt_linear]
  · cases home.register with
    | none => exact compactMemoryAt_linear _ _ _ _ _
    | some r => rfl

theorem writeHome_memory (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : FragmentV1Machine.State) (base : s.machine.x 6 = a.frames)
    (stored : home.indirect = true ∨ home.register = none) :
    (Lower.execList (writeHomeCode layout home) s.machine).mem =
      s.machine.mem.writeLE (resultTarget a s layout home) 8 (s.machine.x 0) := by
  cases indirect : home.indirect with
  | true =>
    simp only [writeHomeCode, indirect, ite_true, Lower.execList_append]
    rw [compactMemoryAt_store _ .x 0 16 0 (by decide) (by decide) (by decide),
      compactMemoryAt_load_mem _ .x 16 6 _ (by decide),
      compactMemoryAt_load_other _ .x 16 6 0 _ (by decide) (by decide) (by decide),
      compactMemoryAt_load _ .x 16 6 _ (by decide) (by decide)]
    simp only [resultTarget, indirect, ite_true, base, homeAddress, Arm64.Size.bytes,
      BitVec.setWidth_eq, BitVec.add_zero]
  | false =>
    have register : home.register = none := stored.resolve_left (by simp [indirect])
    simp only [writeHomeCode, indirect, Bool.false_eq_true, ite_false, register]
    rw [compactMemoryAt_store _ .x 0 6 _ (by decide) (by decide) (by decide)]
    simp only [resultTarget, indirect, Bool.false_eq_true, ite_false, base, homeAddress,
      Arm64.Size.bytes, BitVec.setWidth_eq]

theorem writeHome_bits (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : FragmentV1Machine.State) (value : Value) (base : s.machine.x 6 = a.frames)
    (valueAt : s.machine.x 0 = valueBits value)
    (stored : home.indirect = true ∨ home.register = none) :
    (Word.execute (writeHomeCode layout home) s).machine.mem.readLE
      (resultTarget a s layout home) 8 = valueBits value := by
  rw [Word.execute_machine, writeHome_memory a layout home s base stored, valueAt]
  exact readLE_writeLE _ _ 8 _ (by decide)

theorem writeHome_read (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : FragmentV1Machine.State) (value : Value) (scalar : home.ty ≠ .lane128)
    (base : s.machine.x 6 = a.frames) (typed : home.ty.accepts value = true)
    (valueAt : s.machine.x 0 = valueBits value)
    (stored : home.indirect = true ∨ home.register = none) :
    home.ty.read (Word.execute (writeHomeCode layout home) s).machine.mem
      (resultTarget a s layout home) = value :=
  scalar_read_of_bits home.ty value _ _ scalar typed (writeHome_bits a layout home s value base valueAt stored)

theorem writeHome_outside (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : FragmentV1Machine.State) (base : s.machine.x 6 = a.frames) (addr : Addr)
    (outside : ∀ j, j < 8 → addr ≠ resultTarget a s layout home + BitVec.ofNat 64 j) :
    (Word.execute (writeHomeCode layout home) s).machine.mem addr = s.machine.mem addr ∧
    (Word.execute (writeHomeCode layout home) s).initialized addr = s.initialized addr := by
  unfold writeHomeCode
  split
  · rename_i indirect
    rw [Word.execute_append]
    let middle := Word.execute (compactMemoryAt true .x 16 6 (layout.offset+home.offset)) s
    have memory : middle.machine.mem = s.machine.mem := by
      rw [Word.execute_machine]
      exact compactMemoryAt_load_mem _ _ _ _ _ (by decide)
    have initialized : middle.initialized = s.initialized :=
      execute_no_stores _ _ (compactLoad_no_stores 16 6 _)
    have address : middle.machine.x 16 = resultTarget a s layout home := by
      rw [Word.execute_machine, compactMemoryAt_load _ .x 16 6 _ (by decide) (by decide)]
      simp only [resultTarget, indirect, ite_true, base, homeAddress, Arm64.Size.bytes, BitVec.setWidth_eq]
    have framed := compactStore_outside middle 0 16 0 (by decide) (by decide) addr
      (fun j hj => by simpa only [address, BitVec.add_zero] using outside j hj)
    exact ⟨framed.1.trans (congrFun memory addr), framed.2.trans (congrFun initialized addr)⟩
  · rename_i direct
    cases register : home.register with
    | none =>
      exact compactStore_outside s 0 6 _ (by decide) (by decide) addr (fun j hj => by
        simpa only [resultTarget, direct, Bool.false_eq_true, ite_false, base, homeAddress] using outside j hj)
    | some r =>
      constructor
      · rw [Word.execute_machine]; simp [move_correct]
      · simp [Word.execute, Word.exec, FragmentV1Machine.written, Arm64.Conformance.stores, move]

theorem writeHome_initializes (homes : HomeLaws) (a : EntryInput)
    (layout : FunctionFrame) (home : Home) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = a.frames) (stored : home.indirect = true ∨ home.register = none) :
    SlotInitialized (Word.execute (writeHomeCode layout home) s) (resultTarget a s layout home) := by
  unfold writeHomeCode
  split
  · rename_i indirect
    rw [Word.execute_append]
    let middle := Word.execute (compactMemoryAt true .x 16 6 (layout.offset+home.offset)) s
    have address : middle.machine.x 16 + BitVec.ofNat 64 0 = resultTarget a s layout home := by
      rw [Word.execute_machine, compactMemoryAt_load _ .x 16 6 _ (by decide) (by decide)]
      simp only [resultTarget, indirect, ite_true, base, homeAddress, Arm64.Size.bytes,
        BitVec.setWidth_eq, BitVec.add_zero]
    rw [← address]
    exact homes.initializes middle 0 16 0 (by decide)
  · rename_i direct
    have register : home.register = none := stored.resolve_left direct
    rw [register]
    simpa only [wideStore, resultTarget, direct, Bool.false_eq_true, ite_false, base, homeAddress] using
      homes.initializes s 0 6 (layout.offset+home.offset) (by decide)

theorem writeHome_other (layout : FunctionFrame) (home : Home) (s : Arm64.State) (r : Fin 31)
    (nonpointer : r ≠ 16) (nonscratch : r ≠ 17)
    (unassigned : ∀ assigned, home.register = some assigned → r ≠ assigned) :
    (Lower.execList (writeHomeCode layout home) s).x r = s.x r := by
  unfold writeHomeCode
  split
  · rw [Lower.execList_append, compactMemoryAt_store_other _ .x _ _ _ _ (by decide) nonscratch]
    exact compactMemoryAt_load_other _ _ _ _ _ _ (by decide) nonpointer nonscratch
  · cases register : home.register with
    | none => exact compactMemoryAt_store_other _ .x _ _ _ _ (by decide) nonscratch
    | some assigned => simp [move_correct, write_reg_other, unassigned assigned register]

#print axioms writeHome_bits
#print axioms writeHome_initializes
end Validator.Lower.FragmentV1.S4Homes.R3.Data
