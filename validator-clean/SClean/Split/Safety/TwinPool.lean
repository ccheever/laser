import SClean.Split.Safety.TwinMemory

/-!
[inferred] Both admitted source executions preserve their own readonly pool.
This byte correspondence justifies the one relocated source/source load.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve actual canonical pool bytes through safe stores.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem twin_compatible (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) : Word.CompatibleRegions source ∧ Word.CompatibleRegions other := by
  have regions := twin_source_regions run index source other related
  have contract := ReferenceContract.admitted run.a run.memory run.target run.contract run.machine run.entry run.space
  constructor
  · rw [Word.CompatibleRegions,regions.1]
    exact contract.2.2.2.2.2.2.2.1
  · rw [Word.CompatibleRegions,regions.2]
    exact shadow_pairs run

theorem twin_pool_members (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) :
    ReferenceContract.pool run.base ∈ source.entry.regions ∧
      ReferenceContract.pool (shadowBase run) ∈ other.entry.regions := by
  have regions := twin_source_regions run index source other related
  constructor
  · rw [regions.1,ReferenceContract.split]
    exact List.mem_append_right _ (List.mem_cons_of_mem _ List.mem_cons_self)
  · rw [regions.2]
    change ReferenceContract.pool (shadowBase run) ∈ entryRegions lexerS3 (ReferenceEntry.input run.a (shadowBase run))
    rw [ReferenceContract.split]
    exact List.mem_append_right _ (List.mem_cons_of_mem _ List.mem_cons_self)

theorem twin_pool_step (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (instruction : Arm64.Instr) (related : TwinRelated run index source other)
    (sourceSafe : ∀ event ∈ Lower.accesses instruction source.machine, FragmentV1Machine.AccessAllowed source event)
    (otherSafe : ∀ event ∈ Lower.accesses instruction other.machine, FragmentV1Machine.AccessAllowed other event) :
    ∀ byte, byte < 309 →
      (Word.exec instruction source).machine.mem (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte) =
        (Word.exec instruction other).machine.mem (BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 35940+BitVec.ofNat 64 byte) := by
  have compatible := twin_compatible run index source other related
  have members := twin_pool_members run index source other related
  have leftImmutable := Word.exec_immutable instruction source compatible.1 sourceSafe
  have rightImmutable := Word.exec_immutable instruction other compatible.2 otherSafe
  have initial := Boundary.initial run.a run.base run.memory run.target run.contract run.machine run.entry run.space
  have otherMember : ReferenceContract.pool (shadowBase run) ∈ entryRegions lexerS3 (shadowInput run) := by
    change ReferenceContract.pool (shadowBase run) ∈ entryRegions lexerS3 (ReferenceEntry.input run.a (shadowBase run))
    rw [ReferenceContract.split]
    exact List.mem_append_right _ (List.mem_cons_of_mem _ List.mem_cons_self)
  have otherNoWrap := (shadow_regions run _ otherMember).1
  intro byte bound
  have leftInside := Hoare.CoreRules.region_offset_contains (ReferenceContract.pool run.base)
    initial.sourcePoolNoWrap byte bound
  have rightInside := Hoare.CoreRules.region_offset_contains (ReferenceContract.pool (shadowBase run))
    otherNoWrap byte bound
  have leftEqual := leftImmutable _ members.1 rfl _ leftInside
  have rightEqual := rightImmutable _ members.2 rfl _ rightInside
  dsimp only [ReferenceContract.pool] at leftEqual rightEqual
  rw [leftEqual,rightEqual]
  exact related.pool byte bound

end SClean.Split.Safety
