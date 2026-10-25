import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.Reload
import Validator.Lower.FragmentV1.Simulation.Frames.CellUpdate

/-!
[inferred] A scalar result copy changes at most its destination's eight-byte
home. This includes the ghost initialization bits for narrow stores.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — frame result writes against other cells, metadata, and later results.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

def StoreFrame (s t : FragmentV1Machine.State) (target : Addr) : Prop :=
  ∀ addr, (∀ j, j < 8 → addr ≠ target + BitVec.ofNat 64 j) →
    t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr

theorem execute_initialized_mono (code : List Arm64.Instr) (s : FragmentV1Machine.State)
    (addr : Addr) (initialized : s.initialized addr = true) : (Word.execute code s).initialized addr = true := by
  induction code generalizing s with
  | nil => exact initialized
  | cons instruction code ih =>
    apply ih
    change (s.initialized addr || written instruction s.machine addr) = true
    rw [initialized]
    rfl

theorem compactStore_narrow_outside (s : FragmentV1Machine.State) (size : Arm64.Size)
    (rt base : Fin 31) (offset : Nat) (scalar : size ≠ .q) (bound : size.bytes ≤ 8)
    (nonbase : base ≠ 17) (nonsource : rt ≠ 17) (addr : Addr)
    (outside : ∀ j, j < 8 → addr ≠ s.machine.x base + BitVec.ofNat 64 offset + BitVec.ofNat 64 j) :
    (Word.execute (compactMemoryAt false size rt base offset) s).machine.mem addr = s.machine.mem addr ∧
    (Word.execute (compactMemoryAt false size rt base offset) s).initialized addr = s.initialized addr := by
  have zero (x : Addr) : x + (0 : Addr) = x := BitVec.add_zero x
  refine ⟨?_, ?_⟩
  · rw [Word.execute_machine, compactMemoryAt_store _ _ _ _ _ scalar nonbase nonsource]
    exact Showcase.writeLE_frame _ _ _ _ _ (fun j hj => outside j (by omega))
  · unfold compactMemoryAt
    split
    · change (Word.exec (.memory false size (reg rt) (reg base) (.offset (BitVec.ofNat 64 offset))) s).initialized addr = _
      apply exec_initialized_outside
      intro start bytes member j hj
      obtain ⟨rfl, rfl⟩ := List.mem_singleton.mp member
      simpa only [Arm64.address, read_reg, zero] using outside j (by omega)
    · rw [Word.execute_append]
      let middle := Word.execute (compactAddress 17 base offset) s
      have address : middle.machine.x 17 = s.machine.x base + BitVec.ofNat 64 offset := by
        rw [Word.execute_machine]
        exact compactAddress_value _ _ _ _ nonbase
      have init : middle.initialized = s.initialized := execute_no_stores _ _ (compactAddress_no_stores 17 base offset)
      change (Word.exec (.memory false size (reg rt) (reg 17) (.offset 0)) middle).initialized addr = _
      rw [← init]
      apply exec_initialized_outside
      intro start bytes member j hj
      obtain ⟨rfl, rfl⟩ := List.mem_singleton.mp member
      simpa only [Arm64.address, read_reg, address, zero] using outside j (by omega)

theorem copyResult_storeFrame (a : EntryInput) (s : FragmentV1Machine.State)
    (result : Nat) (layout : FunctionFrame) (home : Home)
    (base : s.machine.x 6 = a.frames) (scalar : home.ty ≠ .lane128) :
    StoreFrame s (Word.execute (copyResult result layout home) s) (resultTarget a s layout home) := by
  have zero (x : Addr) : x + (0 : Addr) = x := BitVec.add_zero x
  intro addr outside
  let loaded := Word.execute (compactMemoryAt true .x 0 6 result) s
  have loadedMemory : loaded.machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact compactMemoryAt_load_mem _ _ _ _ _ (by decide)
  have loadedInit : loaded.initialized = s.initialized := execute_no_stores _ _ (compactLoad_no_stores 0 6 result)
  have loadedBase : loaded.machine.x 6 = a.frames := by
    rw [Word.execute_machine]
    exact (compactMemoryAt_load_other _ _ _ _ _ _ (by decide) (by decide) (by decide)).trans base
  rw [copyResult, Word.execute_append]
  change (Word.execute (compactWriteHome layout home 0) loaded).machine.mem addr = _ ∧
    (Word.execute (compactWriteHome layout home 0) loaded).initialized addr = _
  have size := scalar_size_bytes home.ty scalar
  unfold compactWriteHome
  cases indirect : home.indirect with
  | false =>
    simp only [indirect, Bool.false_eq_true, ite_false]
    cases register : home.register with
    | some r =>
      have memory : (Word.execute [move r 0] loaded).machine.mem = loaded.machine.mem := by
        rw [Word.execute_machine]
        simp [Lower.execList, move_correct]
      have init := execute_no_stores [move r 0] loaded (by
        intro instruction member state
        have same := List.mem_singleton.mp member
        subst instruction
        rfl)
      refine ⟨?_, ?_⟩
      · exact congrFun (memory.trans loadedMemory) addr
      · exact congrFun (init.trans loadedInit) addr
    | none =>
      have framed := compactStore_narrow_outside loaded (scalarSize home.ty) 0 6
        (layout.offset + home.offset) (scalarSize_ne_q _ scalar) (size.1 ▸ size.2)
        (by decide) (by decide) addr (fun j hj => by
          simpa only [resultTarget, indirect, Bool.false_eq_true, ite_false, homeAddress, loadedBase] using outside j hj)
      exact ⟨framed.1.trans (congrFun loadedMemory addr), framed.2.trans (congrFun loadedInit addr)⟩
  | true =>
    simp only [indirect, ite_true, Word.execute_append]
    let pointed := Word.execute (compactMemoryAt true .x 16 6 (layout.offset + home.offset)) loaded
    have pointedMemory : pointed.machine.mem = s.machine.mem := by
      rw [Word.execute_machine, compactMemoryAt_load_mem _ _ _ _ _ (by decide), loadedMemory]
    have pointedInit : pointed.initialized = s.initialized :=
      (execute_no_stores _ _ (compactLoad_no_stores 16 6 _)).trans loadedInit
    have target : pointed.machine.x 16 = resultTarget a s layout home := by
      rw [Word.execute_machine, compactMemoryAt_load _ _ _ _ _ (by decide) (by decide), loadedMemory, loadedBase]
      simp only [resultTarget, indirect, ite_true, homeAddress, Arm64.Size.bytes, BitVec.setWidth_eq]
    have framed := compactStore_narrow_outside pointed (scalarSize home.ty) 0 16 0
      (scalarSize_ne_q _ scalar) (size.1 ▸ size.2) (by decide) (by decide) addr
      (fun j hj => by
        rw [target]
        change addr ≠ (resultTarget a s layout home + (0#64)) + BitVec.ofNat 64 j
        rw [BitVec.add_zero]
        exact outside j hj)
    exact ⟨framed.1.trans (congrFun pointedMemory addr), framed.2.trans (congrFun pointedInit addr)⟩

theorem slotSame_of_storeFrame (s t : FragmentV1Machine.State) (target saved : Addr)
    (frame : StoreFrame s t target)
    (separate : ∀ i, i < 8 → ∀ j, j < 8 → saved + BitVec.ofNat 64 i ≠ target + BitVec.ofNat 64 j) :
    SlotSame s t saved :=
  ⟨Lower.readLE_congr _ _ _ 8 (fun i hi => (frame _ (separate i hi)).1),
    fun i hi => (frame _ (separate i hi)).2⟩

#print axioms copyResult_storeFrame
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
