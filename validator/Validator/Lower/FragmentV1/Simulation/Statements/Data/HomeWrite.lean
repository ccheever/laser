import Validator.Lower.FragmentV1.Simulation.Frames.CellUpdate
import Validator.Lower.FragmentV1.Simulation.Frames.PrivateStore
import Validator.Lower.FragmentV1.Simulation.Expressions.SpillFrame

/-!
[inferred] Scalar assignments use the same compact home recipe as result
copies. Its value and byte footprint are proved here without a frame-step
or statement-step hypothesis.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve canonical scalar homes on direct and borrowed writes.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Data
open Showcase.FragmentV1 Recipe
open Simulation.Frames
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

theorem writeHome_linear (layout : FunctionFrame) (home : Home) :
    linear (compactWriteHome layout home 0) = true := by
  unfold compactWriteHome
  split
  · simp [linear_append, compactMemoryAt_linear]
  · cases home.register with
    | none => exact compactMemoryAt_linear _ _ _ _ _
    | some r => rfl

theorem writeHome_memory (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : FragmentV1Machine.State) (scalar : home.ty ≠ .lane128) (base : s.machine.x 6 = a.frames)
    (stored : home.indirect = true ∨ home.register = none) :
    (Lower.execList (compactWriteHome layout home 0) s.machine).mem =
      s.machine.mem.writeLE (resultTarget a s layout home)
        (scalarSize home.ty).bytes ((s.machine.x 0).setWidth (8*(scalarSize home.ty).bytes)) := by
  cases indirect : home.indirect with
  | true =>
    simpa only [resultTarget, indirect, ite_true, homeAddress, base] using
      compactWriteHome_indirect s.machine layout home indirect scalar
  | false =>
    have register : home.register = none := stored.resolve_left (by simp [indirect])
    simp only [compactWriteHome, indirect, Bool.false_eq_true, ite_false, register]
    rw [compactMemoryAt_store s.machine _ 0 6 _ (scalarSize_ne_q _ scalar) (by decide) (by decide)]
    simp only [resultTarget, indirect, Bool.false_eq_true, ite_false, homeAddress, base]

theorem writeHome_bits (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : FragmentV1Machine.State) (value : Value)
    (scalar : home.ty ≠ .lane128) (base : s.machine.x 6 = a.frames)
    (typed : home.ty.accepts value = true) (valueAt : s.machine.x 0 = valueBits value)
    (stored : home.indirect = true ∨ home.register = none)
    (canonical : s.machine.mem.readLE (resultTarget a s layout home) 8 =
      valueBits (home.ty.read s.machine.mem (resultTarget a s layout home))) :
    (Word.execute (compactWriteHome layout home 0) s).machine.mem.readLE
      (resultTarget a s layout home) 8 = valueBits value := by
  rw [Word.execute_machine, writeHome_memory a layout home s scalar base stored, valueAt]
  exact canonical_scalar_store home.ty value s.machine.mem _ scalar typed canonical

theorem writeHome_read (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : FragmentV1Machine.State) (value : Value)
    (scalar : home.ty ≠ .lane128) (base : s.machine.x 6 = a.frames)
    (typed : home.ty.accepts value = true) (valueAt : s.machine.x 0 = valueBits value)
    (stored : home.indirect = true ∨ home.register = none) :
    home.ty.read (Word.execute (compactWriteHome layout home 0) s).machine.mem
      (resultTarget a s layout home) = value := by
  rw [Word.execute_machine, writeHome_memory a layout home s scalar base stored, valueAt]
  exact scalar_store_read home.ty value s.machine.mem _ scalar typed

theorem compactStore_outside_scalar (s : FragmentV1Machine.State) (size : Arm64.Size)
    (rt base : Fin 31) (offset : Nat) (scalar : size ≠ .q)
    (nonbase : base ≠ 17) (nonsource : rt ≠ 17) (addr : Addr)
    (outside : ∀ j, j < size.bytes → addr ≠ s.machine.x base + BitVec.ofNat 64 offset + BitVec.ofNat 64 j) :
    (Word.execute (compactMemoryAt false size rt base offset) s).machine.mem addr = s.machine.mem addr ∧
    (Word.execute (compactMemoryAt false size rt base offset) s).initialized addr = s.initialized addr := by
  constructor
  · rw [Word.execute_machine, compactMemoryAt_store _ _ _ _ _ scalar nonbase nonsource]
    exact Showcase.writeLE_frame _ _ _ _ _ outside
  · unfold compactMemoryAt
    split
    · apply exec_initialized_outside
      intro start bytes member j bound
      obtain ⟨rfl, rfl⟩ := List.mem_singleton.mp member
      simpa only [Arm64.address, read_reg] using outside j bound
    · rw [Word.execute_append]
      let middle := Word.execute (compactAddress 17 base offset) s
      have zero (x : Addr) : x + (0 : Addr) = x := BitVec.add_zero x
      have address : middle.machine.x 17 = s.machine.x base + BitVec.ofNat 64 offset := by
        rw [Word.execute_machine]
        exact compactAddress_value _ _ _ _ nonbase
      have initialized : middle.initialized = s.initialized :=
        execute_no_stores _ _ (compactAddress_no_stores 17 base offset)
      change (Word.exec (.memory false size (reg rt) (reg 17) (.offset 0)) middle).initialized addr = _
      rw [← initialized]
      apply exec_initialized_outside
      intro start bytes member j bound
      obtain ⟨rfl, rfl⟩ := List.mem_singleton.mp member
      simpa only [Arm64.address, read_reg, address, zero] using outside j bound

theorem writeHome_outside (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : FragmentV1Machine.State) (scalar : home.ty ≠ .lane128)
    (base : s.machine.x 6 = a.frames) (addr : Addr)
    (outside : ∀ j, j < home.ty.bytes → addr ≠ resultTarget a s layout home + BitVec.ofNat 64 j) :
    (Word.execute (compactWriteHome layout home 0) s).machine.mem addr = s.machine.mem addr ∧
    (Word.execute (compactWriteHome layout home 0) s).initialized addr = s.initialized addr := by
  have size := (scalar_size_bytes home.ty scalar).1
  unfold compactWriteHome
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
    have framed := compactStore_outside_scalar middle (scalarSize home.ty) 0 16 0
      (scalarSize_ne_q _ scalar) (by decide) (by decide) addr (fun j hj => by
        have zero (x : Addr) : x + BitVec.ofNat 64 0 = x := BitVec.add_zero x
        simpa only [address, zero] using outside j (size ▸ hj))
    exact ⟨framed.1.trans (congrFun memory addr), framed.2.trans (congrFun initialized addr)⟩
  · rename_i direct
    cases register : home.register with
    | none =>
      exact compactStore_outside_scalar s (scalarSize home.ty) 0 6 _
        (scalarSize_ne_q _ scalar) (by decide) (by decide) addr (fun j hj => by
          simpa only [resultTarget, direct, Bool.false_eq_true, ite_false, base, homeAddress] using outside j (size ▸ hj))
    | some r =>
      constructor
      · rw [Word.execute_machine]
        simp [move_correct]
      · simp [Word.execute, Word.exec, FragmentV1Machine.written, Arm64.Conformance.stores, move]

#print axioms writeHome_bits
#print axioms writeHome_outside
end Validator.Lower.FragmentV1.Simulation.Statements.Data
