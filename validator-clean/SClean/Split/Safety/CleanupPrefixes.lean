import SClean.Split.Safety.CleanupDispatch

/-!
[inferred] Prefix algebra identifies the actual next source instruction and
the zero/one-step target state with the fixed split projection. Source safety
and classification are taken only from Run's actual source path.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — align the local safety result with the deterministic projected trace.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem sourceAt_entry_base (run : Run) (head : List Arm64.Instr) :
    (sourceAt run head).entry.input.imageBase = BitVec.ofNat 64 run.base := by
  rw [sourceAt,Word.execute_entry]
  rfl

theorem sourceAt_snoc (run : Run) (head : List Arm64.Instr) (instruction : Arm64.Instr) :
    sourceAt run (head++[instruction]) = Word.exec instruction (sourceAt run head) := by
  unfold sourceAt
  rw [Word.execute_append]
  rfl

theorem targetAt_snoc (run : Run) (head : List Arm64.Instr) (instruction : Arm64.Instr) (index : Nat)
    (coordinate : sourceIndex (sourceAt run head) = index) :
    targetAt run (head++[instruction]) = execOptional (targetOption index) (targetAt run head) := by
  unfold targetAt
  rw [project_append,Word.execute_append]
  change Word.execute (project [instruction] (sourceAt run head)) (targetAt run head) = _
  change Word.execute (if Position.kept (sourceIndex (sourceAt run head)) then
    [Position.target (Position.point (sourceIndex (sourceAt run head)))] else []) (targetAt run head) = _
  rw [coordinate]
  unfold targetOption
  cases kept : Position.kept index <;> rfl

theorem cleanup_source_coordinate (run : Run) (head : List Arm64.Instr) (index : Nat) (bound : index < 8985)
    (pc : (sourceAt run head).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index)) :
    sourceIndex (sourceAt run head) = index := by
  apply sourceIndex_of_pc _ index bound
  rw [sourceAt_entry_base]
  exact pc

theorem cleanup_actual_instruction (run : Run) (head tail : List Arm64.Instr) (instruction : Arm64.Instr)
    (split : run.instructions = head++instruction::tail) (index : Nat)
    (coordinate : sourceIndex (sourceAt run head) = index) : Position.source index = instruction := by
  have located := run.located
  rw [split,Word.located_append] at located
  obtain ⟨found,bound,actual,pc⟩ := source_instruction (sourceAt run head) instruction located.2.1
  have foundCoordinate := sourceIndex_of_pc (sourceAt run head) found bound pc
  have same : found = index := foundCoordinate.symm.trans coordinate
  rw [same] at actual
  exact actual

theorem cleanup_source_safe (run : Run) (head tail : List Arm64.Instr) (instruction : Arm64.Instr)
    (split : run.instructions = head++instruction::tail) :
    ∀ event ∈ Lower.accesses instruction (sourceAt run head).machine, AccessAllowed (sourceAt run head) event := by
  have safe := run.safe
  rw [split,Word.safe_append] at safe
  exact safe.2.1

theorem cleanup_source_primitive (run : Run) (head tail : List Arm64.Instr) (instruction : Arm64.Instr)
    (split : run.instructions = head++instruction::tail) :
    SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken instruction (sourceAt run head) := by
  have classifiedPath := run.scope
  rw [split,SPromote.AccessClass.append] at classifiedPath
  exact classifiedPath.2.1

theorem cleanup_next_located (run : Run) (head tail : List Arm64.Instr) (instruction : Arm64.Instr)
    (split : run.instructions = head++instruction::tail) :
    ∃ index, index < 8985 ∧ (sourceAt run head).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index) := by
  have located := run.located
  rw [split,Word.located_append] at located
  obtain ⟨index,bound,_actual,pc⟩ := source_instruction (sourceAt run head) instruction located.2.1
  exact ⟨index,bound,by rw [←sourceAt_entry_base run head]; exact pc⟩

end SClean.Split.Safety
