import SClean.RelocatedHeap

/-!
[inferred] The relocated heap invariant holds at the actual frozen IR roots
for every cleaned caller. Fresh source bytes preserve all ordinary regions,
and both entry contracts pin the same threshold bytes at their own bases.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the real initial heap relation before attempting replay.
-/
namespace SClean.HeapEntry
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem public_fixed (a : EntryInput) (base : Nat) (address : Addr)
    (visible : RegionMemory.Public lexerS3 (ReferenceEntry.input a base) address) :
    ∃ region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a, region.Contains address := by
  obtain ⟨region,member,role,inside⟩ := visible
  rw [ReferenceContract.split] at member
  rcases List.mem_append.mp member with ordinary | special
  · exact ⟨region,ordinary,inside⟩
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at special
    rcases special with rfl | rfl
    · exact False.elim (role rfl)
    · exact False.elim (role rfl)

theorem related (a : EntryInput) (base : Nat) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machineEntry : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target)
    (entry : FragmentV1Machine.ArtifactEntryFor lexerS3 cleanImage.toArtifact a target)
    (space : ReferenceEntry.Space a base target) :
    RelocatedHeap.Related (ReferenceEntry.input a base) (BitVec.ofNat 64 base+BitVec.ofNat 64 35940)
      (a.imageBase+BitVec.ofNat 64 24108)
      (Lexer.RootSplit.Init.state (ReferenceEntry.input a base) (ReferenceEntry.state a base target).machine.mem)
      (Lexer.RootSplit.Init.state a memory) := by
  have sourceContract := ReferenceContract.admitted a memory target contract machineEntry entry space
  have sourcePools : poolRegions lexerS3 (ReferenceEntry.input a base) =
      [⟨"$threshold",.constant,BitVec.ofNat 64 base+BitVec.ofNat 64 35940,309,1,false⟩] := rfl
  have targetPools := PoolGeometry.clean_pools a target entry
  let sourceRegion : Region := ⟨"$threshold",.constant,BitVec.ofNat 64 base+BitVec.ofNat 64 35940,309,1,false⟩
  let targetRegion : Region := ⟨"$threshold",.constant,a.imageBase+BitVec.ofNat 64 24108,309,1,false⟩
  have sourceMember : sourceRegion ∈ entryRegions lexerS3 (ReferenceEntry.input a base) := by
    rw [SPromote.ShiftedRegions.split,sourcePools]; simp [sourceRegion]
  have targetMember : targetRegion ∈ entryRegions lexerS3 a := by
    rw [SPromote.ShiftedRegions.split,targetPools]; simp [targetRegion]
  refine ⟨rfl,rfl,?_,(sourceContract.2.2.2.2.2.2.1 sourceRegion sourceMember).1,
    (contract.2.2.2.2.2.2.1 targetRegion targetMember).1,?_,?_,?_⟩
  · intro address visible
    obtain ⟨region,member,inside⟩ := public_fixed a base address visible
    exact ⟨(ReferenceEntry.preserve a base target space region member address inside).trans
        (machineEntry.1 region (ReferenceContract.fixed_member a region member) address inside),
      InitialGhost.reference a base memory target contract sourceContract region member address inside⟩
  · exact RelocatedHeap.pool_initialized (ReferenceEntry.input a base) _ _ sourceContract sourcePools
  · exact RelocatedHeap.pool_initialized a _ memory contract targetPools
  · exact PoolBytes.reference a base memory (ReferenceEntry.state a base target).machine.mem target contract sourceContract entry

#print axioms related
end SClean.HeapEntry
