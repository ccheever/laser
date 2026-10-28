import SClean.Split.Memory.ReplayPermission
import SClean.Split.Memory.ReplayMemoryRows
import SClean.Split.Memory.Source.PoolAddress
import SClean.Split.Memory.Source.ReadonlyPool

/-!
[inferred] Prefix facts use only the two independently safe source runs.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover real permissions and readonly bytes at actual execution prefixes.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev stateAt (run : Run) (head : List Arm64.Instr) :=
  Word.execute head (ReferenceEntry.state run.a run.base run.target)

theorem prefix_regions (run : Run) (head : List Arm64.Instr) :
    (stateAt run head).entry.regions = entryRegions lexerS3 (ReferenceEntry.input run.a run.base) := by
  rw [Word.execute_entry]
  rfl

theorem prefix_index (run : Run) (head : List Arm64.Instr) (index : Nat) (bound : index < 8985)
    (pc : (stateAt run head).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index)) :
    sourceIndex (stateAt run head) = index := by
  apply sourceIndex_of_pc _ index bound
  rw [Word.execute_entry]
  exact pc

theorem prefix_safe (run : Run) (head : List Arm64.Instr) (instruction : Arm64.Instr) (tail : List Arm64.Instr)
    (split : run.instructions = head++instruction::tail) :
    ∀ event ∈ Lower.accesses instruction (stateAt run head).machine,
      FragmentV1Machine.AccessAllowed (stateAt run head) event := by
  have safe := run.safe
  rw [split,Word.safe_append] at safe
  exact safe.2.1

theorem prefix_scope (run : Run) (head : List Arm64.Instr) (instruction : Arm64.Instr) (tail : List Arm64.Instr)
    (split : run.instructions = head++instruction::tail) :
    SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 run.base)
      SPromote.Context.proposal.taken instruction (stateAt run head) := by
  have scope := run.scope
  rw [split,SPromote.AccessClass.append] at scope
  exact scope.2.1

theorem prefix_pool (run : Run) (twin : SourceTwin run) (head : List Arm64.Instr)
    (sourceTail targetTail : List Arm64.Instr)
    (sourceSplit : run.instructions = head++sourceTail)
    (targetSplit : twin.copy.instructions = head++targetTail) :
    ∀ byte, byte < 309 →
      (stateAt run head).machine.mem (BitVec.ofNat 64 run.base+35940+BitVec.ofNat 64 byte) =
      (stateAt (twin.copy.asRun run) head).machine.mem
        (BitVec.ofNat 64 twin.copy.base+35940+BitVec.ofNat 64 byte) := by
  intro byte bound
  exact (Source.pool_prefix run head sourceTail sourceSplit byte bound).trans
    (Source.pool_prefix (twin.copy.asRun run) head targetTail targetSplit byte bound).symm

theorem common_read_range (run : Run) (twin : SourceTwin run) (head : List Arm64.Instr)
    (sourceTail targetTail : List Arm64.Instr) (index : Nat) (indexBound : index < 8985)
    (related : Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 twin.copy.base)
      (run.target.machine.x 30) index (stateAt run head) (stateAt (twin.copy.asRun run) head))
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (actual : Position.source index = .memory true size (Recipe.reg input) (Recipe.reg base) (.offset offset))
    (ordinary : index ≠ 4996) (notLink : base.val ≠ 30)
    (sourceSplit : run.instructions = head++Position.source index::sourceTail)
    (targetSplit : twin.copy.instructions = head++Position.source index::targetTail) :
    CallerRange run.a ((stateAt run head).machine.x base+offset) size.bytes := by
  have same := memory_register run.a _ _ _ index _ _ related true size input base offset actual ordinary base notLink
  have sourceAllowed := prefix_safe run head _ sourceTail sourceSplit
  have targetAllowed := prefix_safe (twin.copy.asRun run) head _ targetTail targetSplit
  rw [actual,SPromote.MemoryResources.accesses] at sourceAllowed targetAllowed
  apply caller_range_of_twin run twin _ _ ⟨true,(stateAt run head).machine.x base+offset,size.bytes⟩
    (prefix_regions run head) (prefix_regions (twin.copy.asRun run) head)
    (by change 0 < size.bytes; cases size <;> decide)
  · exact sourceAllowed _ (List.mem_singleton.mpr rfl)
  · rw [same]
    exact targetAllowed _ (List.mem_singleton.mpr rfl)

theorem pool_read_prefix (run : Run) (twin : SourceTwin run) (head : List Arm64.Instr)
    (sourceTail targetTail : List Arm64.Instr)
    (related : Related run.a (BitVec.ofNat 64 run.base) (BitVec.ofNat 64 twin.copy.base)
      (run.target.machine.x 30) 4996 (stateAt run head) (stateAt (twin.copy.asRun run) head))
    (sourceSplit : run.instructions = head++Position.source 4996::sourceTail)
    (targetSplit : twin.copy.instructions = head++Position.source 4996::targetTail) :
    LoadInterpretation.value (stateAt run head).machine .b 0 0 =
      LoadInterpretation.value (stateAt (twin.copy.asRun run) head).machine .b 0 0 := by
  have left := Source.source_pool_address run head _ sourceTail sourceSplit
    (prefix_index run head 4996 (by decide) related.sourcePC)
  have right := Source.source_pool_address (twin.copy.asRun run) head _ targetTail targetSplit
    (prefix_index (twin.copy.asRun run) head 4996 (by decide) related.targetPC)
  exact pool_read run.a _ _ _ _ _ related left.1 right.1 left.2

#print axioms common_read_range
#print axioms pool_read_prefix
end SClean.Split.Memory.Replay
