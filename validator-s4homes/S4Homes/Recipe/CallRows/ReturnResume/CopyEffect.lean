import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.CopyCode

/-!
[observed] Wide result copies overwrite and initialize the entire destination
slot. HomeLaws supplies these facts from arbitrary previous memory.
-- @ref LLP 0002.003#118-s4-the-route — eliminate narrow-store canonical-backing premises.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Machine Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option backward.isDefEq.respectTransparency false

theorem copyResult_memory (homes : HomeLaws) (a : EntryInput)
    (s : FragmentV1Machine.State) (result : Nat) (layout : FunctionFrame) (home : Home)
    (value : Value) (base : s.machine.x 6 = a.frames)
    (resultValue : s.machine.mem.readLE (a.frames + BitVec.ofNat 64 result) 8 = valueBits value)
    (destination : home.indirect = true ∨ home.register = none) :
    (Word.execute (copyResult result layout home) s).machine.mem =
      s.machine.mem.writeLE (resultTarget a s layout home) 8 (valueBits value) ∧
    SlotInitialized (Word.execute (copyResult result layout home) s) (resultTarget a s layout home) := by
  let loaded := Word.execute (compactMemoryAt true .x 0 6 result) s
  have memory : loaded.machine.mem = s.machine.mem := by
    rw [Word.execute_machine]
    exact compactMemoryAt_load_mem _ _ _ _ _ (by decide)
  have loadedBase : loaded.machine.x 6 = a.frames := by
    rw [Word.execute_machine]
    exact (compactMemoryAt_load_other _ _ _ _ _ _ (by decide) (by decide) (by decide)).trans base
  have loadedValue : loaded.machine.x 0 = valueBits value := by
    rw [Word.execute_machine, compactMemoryAt_load _ .x _ _ _ (by decide) (by decide), base]
    simpa only [Arm64.Size.bytes, BitVec.setWidth_eq] using resultValue
  rw [copyResult, Word.execute_append]
  change (Word.execute (R3.writeHomeCode layout home) loaded).machine.mem = _ ∧
    SlotInitialized (Word.execute (R3.writeHomeCode layout home) loaded) _
  unfold R3.writeHomeCode
  cases indirect : home.indirect with
  | false =>
    have register : home.register = none := destination.resolve_left (by simp [indirect])
    simp only [Bool.false_eq_true, ite_false, register]
    have addr : loaded.machine.x 6 + BitVec.ofNat 64 (layout.offset + home.offset) =
        resultTarget a s layout home := by
      simp only [resultTarget, indirect, Bool.false_eq_true, ite_false, homeAddress, loadedBase]
    refine ⟨?_, ?_⟩
    · rw [Word.execute_machine]
      exact (homes.store loaded.machine value 0 6 _ (by decide) (by decide) loadedValue).trans
        (by rw [memory, addr])
    · simpa only [wideStore, addr] using homes.initializes loaded 0 6 (layout.offset + home.offset) (by decide)
  | true =>
    simp only [ite_true, Word.execute_append]
    let pointed := Word.execute (compactMemoryAt true .x 16 6 (layout.offset + home.offset)) loaded
    have pointedMemory : pointed.machine.mem = s.machine.mem := by
      rw [Word.execute_machine, compactMemoryAt_load_mem _ _ _ _ _ (by decide), memory]
    have pointedValue : pointed.machine.x 0 = valueBits value := by
      rw [Word.execute_machine]
      exact (compactMemoryAt_load_other _ _ _ _ _ _ (by decide) (by decide) (by decide)).trans loadedValue
    have pointedTarget : pointed.machine.x 16 + BitVec.ofNat 64 0 = resultTarget a s layout home := by
      rw [Word.execute_machine, compactMemoryAt_load _ .x _ _ _ (by decide) (by decide), memory, loadedBase]
      simp only [resultTarget, indirect, ite_true, homeAddress, Arm64.Size.bytes, BitVec.setWidth_eq, BitVec.add_zero]
    change (Word.execute (wideStore 0 16 0) pointed).machine.mem = _ ∧
      SlotInitialized (Word.execute (wideStore 0 16 0) pointed) _
    refine ⟨?_, ?_⟩
    · rw [Word.execute_machine]
      exact (homes.store pointed.machine value 0 16 0 (by decide) (by decide) pointedValue).trans
        (by rw [pointedMemory, pointedTarget])
    · exact pointedTarget ▸ homes.initializes pointed 0 16 0 (by decide)

theorem copyResult_register (s : Arm64.State) (result : Nat) (layout : FunctionFrame) (home : Home)
    (r : Fin 31) (direct : home.indirect = false) (register : home.register = some r) :
    (Lower.execList (copyResult result layout home) s).x r =
      s.mem.readLE (s.x 6 + BitVec.ofNat 64 result) 8 ∧
    (Lower.execList (copyResult result layout home) s).mem = s.mem := by
  simpa only [copyResult, R3.writeHomeCode, Validator.Lower.FragmentV1.Recipe.copyResult, Validator.Lower.FragmentV1.Recipe.compactWriteHome, direct, Bool.false_eq_true, ite_false, register]
    using Validator.Lower.FragmentV1.Recipe.copyResult_register s result layout home r direct register

#print axioms copyResult_memory
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
