import SClean.Split.Memory.ReplayLoadRegisters

/-!
[inferred] The source's sole memory instruction inside its pool-pointer
corridor is the byte read at 4996. All stores use ordinary register values.
-- @ref LLP 0002.003#34-producers — separate pool reads from actual common-address memory rows.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source

theorem memory_near (index : Nat) (near : 4994 ≤ index ∧ index ≤ 5000)
    (load : Bool) (size : Arm64.Size) (input base : Arm64.Reg) (offset : Addr)
    (actual : Position.source index = .memory load size input base (.offset offset)) : index = 4996 := by
  have instruction := corridor_instruction index near.1 near.2
  rw [actual] at instruction
  have casesIndex : index=4994 ∨ index=4995 ∨ index=4996 ∨ index=4997 ∨ index=4998 ∨ index=4999 ∨ index=5000 := by omega
  rcases casesIndex with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> first | rfl | cases instruction

theorem store_far (index : Nat) (size : Arm64.Size) (input base : Arm64.Reg) (offset : Addr)
    (actual : Position.source index = .memory false size input base (.offset offset)) :
    ¬(4994 ≤ index ∧ index ≤ 5000) := by
  intro near
  have indexEq := memory_near index near false size input base offset actual
  subst index
  have instruction := corridor_instruction 4996 (by decide) (by decide)
  rw [actual] at instruction
  cases instruction

theorem memory_register (a : EntryInput) (leftBase rightBase host : Addr) (index : Nat)
    (source target : FragmentV1Machine.State)
    (related : Related a leftBase rightBase host index source target)
    (load : Bool) (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (actual : Position.source index = .memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset))
    (ordinary : index ≠ 4996) (r : Fin 31) (notLink : r.val ≠ 30) :
    source.machine.x r = target.machine.x r := by
  have far : ¬(4994 ≤ index ∧ index ≤ 5000) := fun near => ordinary
    (memory_near index near load size (Recipe.reg input) (Recipe.reg base) offset actual)
  exact related.registers.data r (by unfold ignored; omega)

theorem memory_related (a : EntryInput) (leftBase rightBase host : Addr) (index next : Nat)
    (source target : FragmentV1Machine.State) (bound : index < 8985) (nextBound : next < 8985)
    (related : Related a leftBase rightBase host index source target)
    (load : Bool) (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (actual : Position.source index = .memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset))
    (destination : (Word.exec (Position.source index) source).machine.pc = leftBase+BitVec.ofNat 64 (4*next))
    (read : load = true → ¬ignored next input.val → LoadInterpretation.value source.machine size base offset =
      LoadInterpretation.value target.machine size base offset)
    (link : Tagged leftBase rightBase host
      ((Word.exec (Position.source index) source).machine.x 30)
      ((Word.exec (Position.source index) target).machine.x 30))
    (fields : MemoryFields a leftBase rightBase host
      (Word.exec (Position.source index) source) (Word.exec (Position.source index) target)) :
    Related a leftBase rightBase host next
      (Word.exec (Position.source index) source) (Word.exec (Position.source index) target) := by
  have sequential : Recipe.sequential (Position.source index) = true := by rw [actual]; rfl
  have sourceNext : source.machine.pc+4 = leftBase+BitVec.ofNat 64 (4*next) := by
    rw [←Recipe.sequential_pc _ source.machine sequential]
    exact destination
  have nextEq := sequential_index leftBase index next source.machine bound nextBound related.sourcePC sourceNext
  apply related_next a leftBase rightBase host index next source target bound related destination
    (sequential_target leftBase rightBase index next source.machine target.machine related.sourcePC related.targetPC
      _ sequential destination) ?_ link fields
  change Registers _ (Arm64.exec _ _) (Arm64.exec _ _)
  rw [actual]
  cases load with
  | true =>
    apply load_registers source.machine target.machine _ _ related.registers size input base offset scalar (read rfl)
    rw [nextEq]
    exact load_carry index bound size input base offset actual
  | false =>
    apply store_registers source.machine target.machine _ _ related.registers size input base offset scalar
    have far := store_far index size (Recipe.reg input) (Recipe.reg base) offset actual
    intro r tracked
    unfold ignored at *
    omega

#print axioms memory_related
end SClean.Split.Memory.Replay
