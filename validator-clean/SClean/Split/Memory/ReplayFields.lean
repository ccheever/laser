import SClean.Split.Memory.ReplayLinks
import SClean.ReservedRows
import SClean.Split.Memory.StoreShape

/-!
[inferred] Keep the source replay's heap components together. Nonstores frame
all of them; actual stores use the byte and saved-link rules separately.
-- @ref LLP 0002.003#34-producers — compose source replay from explicit ISA field proofs.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure MemoryFields (a : EntryInput) (leftBase rightBase host : Addr)
    (source target : FragmentV1Machine.State) : Prop where
  memory : ∀ address, CallerData a address → source.machine.mem address = target.machine.mem address
  ghosts : ∀ address, MachineMemory.Ordinary a address → source.initialized address = target.initialized address
  words : LinkPairs a.frames leftBase rightBase host source target
  pool : ∀ byte, byte < 309 →
    source.machine.mem (leftBase+35940+BitVec.ofNat 64 byte) =
      target.machine.mem (rightBase+35940+BitVec.ofNat 64 byte)

theorem Related.memoryFields (a : EntryInput) (leftBase rightBase host : Addr) (index : Nat)
    (source target : FragmentV1Machine.State)
    (related : Related a leftBase rightBase host index source target) :
    MemoryFields a leftBase rightBase host source target :=
  ⟨related.memory,related.ghosts,related.words,related.pool⟩

theorem no_store_fields (a : EntryInput) (leftBase rightBase host : Addr)
    (source target : FragmentV1Machine.State)
    (fields : MemoryFields a leftBase rightBase host source target)
    (instruction : Arm64.Instr) (empty : noStores instruction = true) :
    MemoryFields a leftBase rightBase host (Word.exec instruction source) (Word.exec instruction target) := by
  have frame (state : FragmentV1Machine.State) :
      (Word.exec instruction state).machine.mem = state.machine.mem ∧
        (Word.exec instruction state).initialized = state.initialized := by
    have equal := SPromote.MemoryFrame.no_stores (fun _ => True) instruction state
      (noStores_sound instruction empty state.machine)
    exact ⟨funext (fun address => (equal address trivial).1),
      funext (fun address => (equal address trivial).2)⟩
  have left := frame source
  have right := frame target
  refine ⟨?_,?_,?_,?_⟩
  · intro address member
    rw [left.1,right.1]
    exact fields.memory address member
  · intro address member
    rw [left.2,right.2]
    exact fields.ghosts address member
  · intro offset member initialized
    rw [left.2] at initialized
    rw [left.1,right.1]
    exact fields.words offset member initialized
  · intro byte bound
    rw [left.1,right.1]
    exact fields.pool byte bound

theorem related_next (a : EntryInput) (leftBase rightBase host : Addr) (index next : Nat)
    (source target : FragmentV1Machine.State) (bound : index < 8985)
    (related : Related a leftBase rightBase host index source target)
    (sourcePC : (Word.exec (Position.source index) source).machine.pc = leftBase+BitVec.ofNat 64 (4*next))
    (targetPC : (Word.exec (Position.source index) target).machine.pc = rightBase+BitVec.ofNat 64 (4*next))
    (registers : Registers (ignored next) (Word.exec (Position.source index) source).machine
      (Word.exec (Position.source index) target).machine)
    (link : Tagged leftBase rightBase host
      ((Word.exec (Position.source index) source).machine.x 30)
      ((Word.exec (Position.source index) target).machine.x 30))
    (fields : MemoryFields a leftBase rightBase host
      (Word.exec (Position.source index) source) (Word.exec (Position.source index) target)) :
    Related a leftBase rightBase host next
      (Word.exec (Position.source index) source) (Word.exec (Position.source index) target) :=
  ⟨sourcePC,targetPC,
    (ReservedRows.source index bound source.machine).2.1.trans related.sourceBase,
    (ReservedRows.source index bound target.machine).2.1.trans related.targetBase,
    registers,fields.memory,fields.ghosts,link,fields.words,fields.pool⟩

#print axioms no_store_fields
#print axioms related_next
end SClean.Split.Memory.Replay
