import STune.Split.Control.SourceOperands
import STune.Split.Control.Memory

/-!
[inferred] Ordinary clean reads lie in caller data; relocated pool reads
lie in the checked literal tail. This is proved from independent safe source
placements, rather than inferred from a shared symbolic load name.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — establish the actual source read domain.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] SClean.Position.source SClean.Position.target
  SClean.Position.kept SClean.Position.point SClean.Demand.proposal SPromote.Context.proposal

def readByte (a : EntryInput) (address : Addr) : Prop :=
  dataByte a address ∨ ∃ byte, byte < 312 ∧ address = a.imageBase+24108+BitVec.ofNat 64 byte

theorem outside_not_link (frame address : Addr)
    (outside : SPromote.PrivateMemory.Outside frame SPromote.Context.links address) :
    notLinkByte frame address := by
  intro offset member byte bound
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using outside offset member byte bound

theorem old_common_read_domain (old : SClean.Split.Run) (cursor : Old.Cursor)
    (sources : Old.Placement old → FragmentV1Machine.State) (source : FragmentV1Machine.State)
    (invariant : Old.RowInvariant old cursor sources source)
    (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr) (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30)
    (actual : SClean.Position.source cursor.index = .memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (chosen : SClean.Split.Control.selected cursor.index = some (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))
    (same : SClean.Symbolic.same ((SClean.Tables.interpret cursor.before).source rn.val)
      ((SClean.Tables.interpret cursor.before).target rn.val) = true) :
    ∀ byte, byte < size.bytes → dataByte old.a (source.machine.x rn+offset+BitVec.ofNat 64 byte) := by
  have address := old_common_address old cursor sources source invariant true size rt rn offset nonframe ordinary actual chosen same
  have input := SClean.Split.Control.memory_input old cursor sources source invariant true size rt rn offset nonframe actual
  have allowed : ∀ placement, AccessAllowed (sources placement) ⟨true,source.machine.x rn+offset,size.bytes⟩ := by
    intro placement
    simpa only [address placement] using input.1 placement
  have positive : 0 < size.bytes := by cases size <;> decide
  obtain ⟨region,member,lower,upper⟩ := SClean.Split.Control.common_region old sources
    (source.machine.x rn+offset) size.bytes positive invariant.heap.sourceRegions allowed
  have nowrap := (old.contract.2.2.2.2.2.2.1 region (SClean.ReferenceContract.fixed_member old.a region member)).1
  let anchor := SClean.Split.Control.anchor old
  have scope := input.2 anchor
  rw [address anchor] at scope
  have outside := SPromote.ProtectedMemory.classified old.a.frames (BitVec.ofNat 64 anchor.val)
    ⟨true,source.machine.x rn+offset,size.bytes⟩ old.entry.frameNoWrap scope
  intro byte bound
  exact ⟨⟨region,member,SClean.RegionMemory.region_range region _ size.bytes nowrap lower upper byte bound⟩,
    outside_not_link _ _ (outside byte bound)⟩

theorem old_pool_read_domain (old : SClean.Split.Run) (cursor : Old.Cursor)
    (sources : Old.Placement old → FragmentV1Machine.State) (source : FragmentV1Machine.State)
    (invariant : Old.RowInvariant old cursor sources source) (rt rn : Fin 31)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30)
    (actual : SClean.Position.source cursor.index = .memory true .b (Recipe.reg rt) (Recipe.reg rn) (.offset 0))
    (chosen : SClean.Split.Control.selected cursor.index = some (.memory true .b (Recipe.reg rt) (Recipe.reg rn) (.offset 0)))
    (pool : SClean.Symbolic.poolAddress ((SClean.Tables.interpret cursor.before).source rn.val)
      ((SClean.Tables.interpret cursor.before).target rn.val) = true) :
    ∃ byte, byte < 312 ∧ source.machine.x rn = old.a.imageBase+24108+BitVec.ofNat 64 byte := by
  have sourceValid := cursor.source_valid
  rw [actual] at sourceValid
  have targetDemand := cursor.target_checked
  rw [chosen] at targetDemand
  obtain ⟨effect,targetEffects⟩ := SClean.TargetEffects.checked cursor.row cursor.nextDemand cursor.targetRow _ targetDemand
  have sourceNeeds := SClean.UnknownDemand.load cursor.row .b rt rn 0 nonframe ordinary sourceValid.checked
  have targetNeeds := SClean.UnknownDemand.load (SClean.TargetEffects.row cursor.row cursor.targetRow effect)
    .b rt rn 0 nonframe ordinary targetEffects
  let delta : Addr := source.machine.x rn-(old.a.imageBase+24108)
  have sourceAddress : ∀ placement, (sources placement).machine.x rn =
      BitVec.ofNat 64 placement.val+35940+delta := by
    intro placement
    obtain ⟨environment,related,bases⟩ := invariant.meaning placement
    obtain ⟨offset,left,right⟩ := SClean.PoolValues.address environment _ _ _ _ bases pool
    have sourceValue := SClean.Split.Control.register_term _ _ environment old.a.frames
      (sources placement).machine rn related.1 (Or.inl sourceNeeds.1)
    have targetValue := SClean.Split.Control.register_term _ _ environment old.a.frames
      source.machine rn related.2 (Or.inl targetNeeds.1)
    rw [sourceValue] at left
    rw [targetValue] at right
    dsimp only [delta]
    bv_omega
  have input := SClean.Split.Control.memory_input old cursor sources source invariant true .b rt rn 0 nonframe actual
  have allowed : ∀ placement, AccessAllowed (sources placement)
      ⟨true,BitVec.ofNat 64 placement.val+35940+delta,1⟩ := by
    intro placement
    have yes := input.1 placement
    change AccessAllowed (sources placement) ⟨true,(sources placement).machine.x rn+0,1⟩ at yes
    have address : (sources placement).machine.x rn+0 = BitVec.ofNat 64 placement.val+35940+delta := by
      rw [sourceAddress placement]
      bv_omega
    rw [address] at yes
    exact yes
  have scope : ∀ placement : Old.Placement old, SPromote.AccessClass.Classified old.a.frames
      (BitVec.ofNat 64 placement.val) SPromote.Context.proposal.taken
      ⟨true,BitVec.ofNat 64 placement.val+35940+delta,1⟩ := by
    intro placement
    have yes := input.2 placement
    change SPromote.AccessClass.Classified old.a.frames (BitVec.ofNat 64 placement.val)
      SPromote.Context.proposal.taken ⟨true,(sources placement).machine.x rn+0,1⟩ at yes
    have address : (sources placement).machine.x rn+0 = BitVec.ofNat 64 placement.val+35940+delta := by
      rw [sourceAddress placement]
      bv_omega
    rw [address] at yes
    exact yes
  have bound := SClean.Split.Control.pool_offset_bound old sources delta invariant.heap.sourceRegions allowed scope
  refine ⟨delta.toNat,bound,?_⟩
  rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
  dsimp only [delta]
  bv_omega

#print axioms old_common_read_domain
#print axioms old_pool_read_domain
end STune.Split.Control
