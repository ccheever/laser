import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.MemoryRelation
import S4Homes.R3.ExpressionProof.LoadFrame

/-!
[observed] Adapted from `Simulation/Expressions/SpillFrame.lean`; S3 remains unchanged.
[inferred] Compact spill execution has one eight-byte write footprint,
including the ghost initialization monitor and materialized-address path.
-- @ref LLP 0002.003#34-producers — evaluation spill frames are proved over actual machine execution.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

private theorem store_initialized_outside (s : FragmentV1Machine.State) (rt base : Fin 31)
    (off addr : Addr) (h : ∀ j, j < 8 → addr ≠ s.machine.x base+off+BitVec.ofNat 64 j) :
    (Word.exec (.memory false .x (reg rt) (reg base) (.offset off)) s).initialized addr = s.initialized addr := by
  apply exec_initialized_outside
  intro target bytes hm j hj
  have same : (target,bytes) = (s.machine.x base+off,8) := by
    simpa only [Arm64.Conformance.stores,Arm64.address,read_reg,Arm64.Size.bytes,List.mem_singleton] using hm
  cases same
  exact h j hj

theorem compactStore_frame (s : FragmentV1Machine.State) (rt base : Fin 31) (off : Nat) (addr : Addr)
    (hb : base ≠ 17) (hr : rt ≠ 17)
    (h : ∀ j, j < 8 → addr ≠ s.machine.x base+BitVec.ofNat 64 off+BitVec.ofNat 64 j) :
    (Word.execute (compactMemoryAt false .x rt base off) s).machine.mem addr = s.machine.mem addr ∧
    (Word.execute (compactMemoryAt false .x rt base off) s).initialized addr = s.initialized addr := by
  constructor
  · rw [Word.execute_machine,compactMemoryAt_store _ .x rt base off (by decide) hb hr]
    exact Showcase.writeLE_frame _ _ _ _ _ h
  · unfold compactMemoryAt
    split
    · exact store_initialized_outside s rt base _ addr h
    · rw [Word.execute_append]
      let middle := Word.execute (compactAddress 17 base off) s
      have hi : middle.initialized = s.initialized := by
        apply execute_initialized_of_noStores
        intro i hi state
        rcases List.mem_append.mp hi with hi | hi
        · exact compact_noStores _ _ i hi state
        · have he := List.mem_singleton.mp hi; subst i; rfl
      have hx : middle.machine.x 17 = s.machine.x base+BitVec.ofNat 64 off := by
        rw [Word.execute_machine]; exact compactAddress_value _ _ _ _ hb
      have ho : ∀ j, j < 8 → addr ≠ middle.machine.x 17+0+BitVec.ofNat 64 j := by
        intro j hj
        have hz (x : Addr) : x + (0 : Addr) = x := BitVec.add_zero x
        rw [hx,hz]
        exact h j hj
      exact (store_initialized_outside middle rt 17 0 addr ho).trans (congrFun hi addr)

end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
