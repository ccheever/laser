import SShape.Split.Memory.MemoryStatic

/-! [inferred] Every ordinary read uses a real retained-byte footprint from
the preceding tuned proof. Stores preserve bytes and ghosts together and
frame the distinct saved-link slots.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve actual complete output memory through ordinary ISA memory operations.
-/
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem ordinary_memory_link (state : Arm64.State) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (plain : STune.Split.Memory.plain mode)
    (physical : rt.toNat < 31) (ordinary : rt.toNat ≠ 30) :
    (Arm64.exec (.memory load size rt rn mode) state).x 30 = state.x 30 := by
  cases load with
  | false => rw [STune.Split.Memory.store_state state size rt rn mode scalar plain]
  | true =>
    rw [load_state state size rt rn mode scalar plain]
    simp [Arm64.State.writeX,physical,show (30 : Fin 31).val = 30 from rfl,Ne.symm ordinary]

theorem ordinary_memory (run : Run) (head : List Instr) (word : Instr) (tail : List Instr)
    (split : run.instructions = head++word::tail) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (target : FragmentV1Machine.State) (pair : Machine run i (Trace.stateAt run head) target)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (shape : Certificate.source i = .memory load size rt rn mode) (ordinary : rt.toNat ≠ 30) :
    Bytes.Related run.a (Word.exec (.memory load size rt rn mode) (Trace.stateAt run head))
      (Word.exec (.memory load size rt rn mode) target) ∧
    Links.Related run (Word.exec (.memory load size rt rn mode) (Trace.stateAt run head))
      (Word.exec (.memory load size rt rn mode) target) ∧
    After i (Arm64.exec (.memory load size rt rn mode) (Trace.stateAt run head).machine)
      (Arm64.exec (.memory load size rt rn mode) target.machine) := by
  have form := (Demand.ordinary i bound outside normal).1
  rw [shape] at form
  have form := memory_target_form load size rt rn mode form ordinary
  obtain ⟨scalar,physical,_,_,_,plain,_⟩ := STune.Split.Memory.MetadataSound.target_memory load size rt rn mode form
  have actual := (Trace.instruction run head word tail split i bound pair.sourcePC).trans shape
  obtain ⟨front⟩ := source_front run head word tail split
  have domain := SourceFront.ordinary run head word front load size rt rn mode actual ordinary
  have operands := memory_address i bound outside normal (Trace.stateAt run head).machine target.machine pair.shared load size rt rn mode shape ordinary
  have equalRead : load = true →
      STune.Split.Memory.loadValue (Trace.stateAt run head).machine size rn mode =
        STune.Split.Memory.loadValue target.machine size rn mode := by
    intro _
    exact congrArg (BitVec.setWidth 64) (STune.Split.Memory.actual_read (Bytes.Domain run.a) _ _ pair.bytes _ _ size.bytes operands.1 domain)
  have after := memory_after i bound outside normal _ _ pair.shared load size rt rn mode shape ordinary equalRead
  have leftLink := ordinary_memory_link (Trace.stateAt run head).machine load size rt rn mode scalar plain physical ordinary
  have rightLink := ordinary_memory_link target.machine load size rt rn mode scalar plain physical ordinary
  refine ⟨?_,?_,after⟩
  · cases load with
    | false => exact STune.Split.Memory.common_store (Bytes.Domain run.a) _ target size rt rn rt rn mode mode scalar plain plain operands.1 (operands.2 rfl) pair.bytes
    | true =>
      exact SPromote.MemoryFrame.pair_frame _ _ _ _ _ pair.bytes
        (SPromote.MemoryFrame.no_stores _ _ _ rfl) (SPromote.MemoryFrame.no_stores _ _ _ rfl)
  · cases load with
    | true => exact Links.no_stores run _ target _ _ pair.links leftLink rightLink rfl rfl
    | false =>
      apply Links.outside run _ target _ _ pair.links leftLink rightLink
      · intro address bytes member
        simp only [STune.Split.Memory.stores_scalar,List.mem_singleton,Prod.mk.injEq] at member
        obtain ⟨rfl,rfl⟩ := member
        exact fun byte bound => (domain byte bound).2
      · intro address bytes member
        simp only [STune.Split.Memory.stores_scalar,List.mem_singleton,Prod.mk.injEq] at member
        obtain ⟨rfl,rfl⟩ := member
        rw [←operands.1]
        exact fun byte bound => (domain byte bound).2

end SShape.Split.Memory
