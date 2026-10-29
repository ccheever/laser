import SClean.Split.Memory.Cleanup.Machine
import SClean.StoreSafety
import SClean.PrivateFrame
import SClean.SafetyShape

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] Readonly pool bytes frame through a pair of permitted stores;
common public bytes frame through no-store rows or bounded private copies.
These are local facts needed for actual load values in this lane.
-- @ref LLP 0002.003#34-producers — preserve concrete read equality across local writes.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem source_compatible (run : Run) (source : FragmentV1Machine.State)
    (regions : source.entry.regions = entryRegions lexerS3 (ReferenceEntry.input run.a run.base)) :
    Word.CompatibleRegions source := by
  rw [Word.CompatibleRegions,regions]
  exact ReferenceContract.pairs run.a run.memory run.target run.contract run.space

theorem target_compatible (run : Run) (target : FragmentV1Machine.State)
    (regions : target.entry.regions = entryRegions lexerS3 run.a) : Word.CompatibleRegions target := by
  rw [Word.CompatibleRegions,regions]
  exact run.contract.2.2.2.2.2.2.2.1

theorem pools_framed (run : Run) (source target : FragmentV1Machine.State) (left right : Arm64.Instr)
    (sourceRegions : source.entry.regions = entryRegions lexerS3 (ReferenceEntry.input run.a run.base))
    (targetRegions : target.entry.regions = entryRegions lexerS3 run.a)
    (sourceSafe : ∀ event ∈ Lower.accesses left source.machine, FragmentV1Machine.AccessAllowed source event)
    (targetSafe : ∀ event ∈ Lower.accesses right target.machine, FragmentV1Machine.AccessAllowed target event)
    (pool : ∀ i, i < 309 → source.machine.mem (sourcePool run.base+BitVec.ofNat 64 i) =
      target.machine.mem (targetPool run.a+BitVec.ofNat 64 i)) :
    ∀ i, i < 309 → (Word.exec left source).machine.mem (sourcePool run.base+BitVec.ofNat 64 i) =
      (Word.exec right target).machine.mem (targetPool run.a+BitVec.ofNat 64 i) := by
  have leftFrame := Word.exec_immutable left source (source_compatible run source sourceRegions) sourceSafe
  have rightFrame := Word.exec_immutable right target (target_compatible run target targetRegions) targetSafe
  intro i bound
  let leftPool := ReferenceContract.pool run.base
  let rightPool : Region := ⟨"$threshold",.constant,targetPool run.a,309,1,false⟩
  have leftMember : leftPool ∈ source.entry.regions := by rw [sourceRegions,ReferenceContract.split]; simp [leftPool]
  have rightMember : rightPool ∈ target.entry.regions := by
    rw [targetRegions,SPromote.ShiftedRegions.split,PoolGeometry.clean_pools run.a run.target run.entry]
    simp [rightPool,targetPool]
  have leftInside : leftPool.Contains (sourcePool run.base+BitVec.ofNat 64 i) :=
    Hoare.CoreRules.region_offset_contains leftPool (source_pool_nowrap run) i bound
  have rightInside : rightPool.Contains (targetPool run.a+BitVec.ofNat 64 i) :=
    Hoare.CoreRules.region_offset_contains rightPool (target_pool_nowrap run) i bound
  exact (leftFrame leftPool leftMember rfl _ leftInside).trans
    ((pool i bound).trans (rightFrame rightPool rightMember rfl _ rightInside).symm)

theorem no_store_frame (instruction : Arm64.Instr) (state : FragmentV1Machine.State)
    (checked : SafetyShape.writes instruction = false) :
    ∀ address, (Word.exec instruction state).machine.mem address = state.machine.mem address ∧
      (Word.exec instruction state).initialized address = state.initialized address := by
  intro address
  exact SPromote.MemoryFrame.no_stores (fun _ => True) instruction state
    (SafetyShape.no_stores instruction checked state.machine) address trivial

#print axioms pools_framed
end SClean.Split.Memory.Cleanup
