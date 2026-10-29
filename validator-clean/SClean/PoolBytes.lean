import SClean.PoolEntry

/-!
[inferred] Exact pool-byte correspondence follows from the two admitted input
contracts and their selected canonical descriptors. The same frozen constant
is used on both sides; no byte equality is taken from a Python certificate.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — establish relocated pool equality from canonical input contracts.
-/
namespace SClean.PoolBytes
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem matched (p : Program) (a : EntryInput) (memory : Mem) (checked : poolsMatch p a memory = true)
    (pool : Constant) (member : pool ∈ p.constants) (placement : PoolPlacement)
    (found : a.pools.find? (·.name == pool.name) = some placement) (i : Nat) (bound : i < pool.bytes.length) :
    memory (placement.base+BitVec.ofNat 64 i) = pool.bytes[i] := by
  simp only [poolsMatch,Bool.and_eq_true] at checked
  have bytes := List.all_eq_true.mp checked.2 pool member
  rw [found] at bytes
  have present : (pool.bytes[i],i) ∈ pool.bytes.zipIdx := by
    have item := List.getElem_mem (l := pool.bytes.zipIdx) (n := i) (by simpa using bound)
    simpa only [List.getElem_zipIdx,Nat.zero_add] using item
  exact beq_iff_eq.mp (List.all_eq_true.mp bytes (pool.bytes[i],i) present)

def threshold : Constant := LaserFragment.program.constants[0]

theorem threshold_member : threshold ∈ lexerS3.constants := by change threshold ∈ [threshold]; simp

theorem threshold_size : threshold.bytes.length = 309 := by decide +kernel

theorem reference (a : EntryInput) (base : Nat) (memory sourceMemory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (sourceContract : InputContract lexerS3 (ReferenceEntry.input a base) sourceMemory)
    (entry : FragmentV1Machine.ArtifactEntryFor lexerS3 cleanImage.toArtifact a target)
    (i : Nat) (bound : i < 309) :
    sourceMemory (BitVec.ofNat 64 base+BitVec.ofNat 64 35940+BitVec.ofNat 64 i) =
      memory (a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 i) := by
  have sourceFound : (ReferenceEntry.input a base).pools.find? (·.name == threshold.name) =
      some ⟨threshold.name,BitVec.ofNat 64 base+BitVec.ofNat 64 35940⟩ := rfl
  have targetFound : a.pools.find? (·.name == threshold.name) =
      some ⟨threshold.name,a.imageBase+BitVec.ofNat 64 24108⟩ := by rw [entry.pools]; rfl
  have actualBound : i < threshold.bytes.length := by rw [threshold_size]; exact bound
  have sourceByte := matched lexerS3 (ReferenceEntry.input a base) sourceMemory sourceContract.2.2.2.2.2.2.2.2.2
    threshold threshold_member _ sourceFound i actualBound
  have targetByte := matched lexerS3 a memory contract.2.2.2.2.2.2.2.2.2
    threshold threshold_member _ targetFound i actualBound
  exact sourceByte.trans targetByte.symm

#print axioms matched
#print axioms reference
end SClean.PoolBytes
