import SDscan.Split.HelperIdent.AtSourceResources

/-! [inferred] The target byte-at invocation obtains permissions from shared
source bytes and initialized live private homes, including conditional source
loads. Stale unread source homes remain unconstrained.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transfer only actual callee entry resources.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem available_pair (run : Run 0) (source target : FragmentV1Machine.State)
    (regions : source.entry.regions = target.entry.regions) (available : SourceAvailable run.a source)
    (memory : SPromote.MemoryFrame.EqualOn (Contextual.Common run.a) source target) : SourceAvailable run.a target := by
  intro offset width positive upper
  obtain ⟨nowrap,region,member,wrap,lower,limit,initialized⟩ := available offset width positive upper
  refine ⟨nowrap,region,by rw [←regions]; exact member,wrap,lower,limit,?_⟩
  intro byte bound
  change byte < width at bound
  have shared := (memory _ (source_common run (offset+byte) (by omega))).2
  rw [BitVec.ofNat_add,←BitVec.add_assoc] at shared
  rw [←shared]
  exact initialized byte bound

theorem at_target_resources (run : Run 0) (source target : FragmentV1Machine.State)
    (left : AtResources run.a source) (base : target.machine.x 6 = run.a.frames)
    (region : Recipe.frameRegion lexerS3 run.a ∈ target.entry.regions) (available : SourceAvailable run.a target)
    (arg : Contextual.CellPair run.a 2224 source target)
    (pointer : Contextual.CellPair run.a 2272 source target)
    (capacity : Contextual.CellPair run.a 2280 source target) :
    AtResources run.a target ∧ atIndex source.machine = atIndex target.machine := by
  have indexEq : atIndex source.machine = atIndex target.machine := by
    unfold atIndex
    rw [left.base,base]
    exact arg.1
  have capEq : atCapacity source.machine = atCapacity target.machine := by
    unfold atCapacity
    rw [left.base,base]
    exact capacity.1
  have insideEq := at_inside_equal source.machine target.machine indexEq capEq
  refine ⟨⟨base,region,left.nowrap,left.small,available,?_,?_,capEq.symm.trans left.capacity,?_⟩,indexEq⟩
  · intro offset member
    simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · intro byte bound
      rw [←arg.2 byte bound]
      exact left.initialized 2224 (by simp) byte bound
    · intro byte bound
      rw [←capacity.2 byte bound]
      exact left.initialized 2280 (by simp) byte bound
  · intro inside byte bound
    have sourceInside : atInside source.machine = true := insideEq.trans inside
    change target.initialized (run.a.frames+(2272#64)+BitVec.ofNat 64 byte) = true
    rw [←pointer.2 byte bound]
    exact left.sourceInitialized sourceInside byte bound
  · intro inside
    have sourceInside : atInside source.machine = true := insideEq.trans inside
    have word : atSource source.machine = atSource target.machine := by
      unfold atSource
      rw [left.base,base]
      exact pointer.1
    exact word.symm.trans (left.source sourceInside)

#print axioms at_target_resources
end SDscan.Split.HelperIdent
