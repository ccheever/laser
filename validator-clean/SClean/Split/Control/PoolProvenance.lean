import SClean.Split.Control.References

/-!
[inferred] A universally safe relocated byte address has an offset within the
312-byte literal image tail. The extra three padding bytes are used only for
control/value reasoning; this lemma asserts no target access permission.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive a finite relocated read domain from actual source safety and scope.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] SPromote.Context.proposal SPromote.Target.bundle bundle

theorem lattice (index delta : Nat) :
    (index*2^58+delta)%2^64 = ((index+delta/2^58)%64)*2^58+delta%2^58 := by
  omega

theorem lattice_inverse (index delta q : Nat) (indexBound : index < 64) (deltaBound : delta < 2^64)
    (same : (index+delta/2^58)%64 = q) : index = (q+64-delta/2^58)%64 := by
  omega

theorem lattice_region (index delta lower bytes : Nat) (indexBound : index < 64) (deltaBound : delta < 2^64)
    (small : bytes ≤ 2^57)
    (inside : lower ≤ (index*2^58+delta)%2^64 ∧ (index*2^58+delta)%2^64 < lower+bytes) :
    index = (lower/2^58+64-delta/2^58)%64 ∨ index = ((lower+bytes)/2^58+64-delta/2^58)%64 := by
  rw [lattice index delta] at inside
  have quot : (index+delta/2^58)%64 = lower/2^58 ∨ (index+delta/2^58)%64 = (lower+bytes)/2^58 := by omega
  rcases quot with left | right
  · exact Or.inl (lattice_inverse index delta _ indexBound deltaBound left)
  · exact Or.inr (lattice_inverse index delta _ indexBound deltaBound right)

def shiftBlockers (delta : Nat) (region : Region) : List Nat :=
  [(region.base.toNat/2^58+64-delta/2^58)%64,
    ((region.base.toNat+region.bytes)/2^58+64-delta/2^58)%64]

theorem blocker_count (delta : Nat) (regions : List Region) :
    (regions.flatMap (shiftBlockers delta)).length = 2*regions.length := by
  induction regions with
  | nil => rfl
  | cons region rest ih => simp [List.flatMap_cons,shiftBlockers,ih]; omega

theorem placement_offset_avoiding (run : Run) (offset : Addr) :
    ∃ placement : Placement run,
      ∀ region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a,
        ¬ region.Contains (BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+offset) := by
  let delta := ((35940 : Addr)+offset).toNat
  let old := Fresh.forbidden run.a (run.target.machine.x 30)
  let fixed := SPromote.ShiftedRegions.fixedRegions lexerS3 run.a
  let blockers := old.map (fun region => (region.base.toNat+region.bytes)/2^58) ++
    fixed.flatMap (shiftBlockers delta)
  have length : blockers.length = 20 := by
    simp only [blockers,List.length_append,List.length_map,blocker_count]
    rw [show old.length = 8 from Fresh.count _ _]
    rfl
  obtain ⟨index,bound,unused⟩ := missing blockers
  have count : index < 21 := by rw [length] at bound; exact bound
  have separated : ∀ region ∈ old,
      index*2^58+2^33 ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ index*2^58 := by
    intro region member
    have size := Fresh.small run.a run.memory run.target run.contract run.entry _ region member
    have different : (region.base.toNat+region.bytes)/2^58 ≠ index := by
      intro same
      exact unused (List.mem_append_left _ (List.mem_map.mpr ⟨region,member,same⟩))
    omega
  let placement : Placement run := ⟨index*2^58,{
    aligned := by omega
    bound := by omega
    separate := separated }⟩
  refine ⟨placement,?_⟩
  intro region member inside
  have size := Fresh.small run.a run.memory run.target run.contract run.entry (run.target.machine.x 30) region
    (List.mem_append_left [SPromote.ShiftedRegions.image run.a,Fresh.hostRegion (run.target.machine.x 30)] member)
  have value : (BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+offset).toNat =
      (index*2^58+delta)%2^64 := by
    rw [BitVec.add_assoc,BitVec.toNat_add,ReferenceEntry.base_value placement.property]
    rfl
  change region.base.toNat ≤ (BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+offset).toNat ∧
    (BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+offset).toNat < region.base.toNat+region.bytes at inside
  rw [value] at inside
  have cases := lattice_region index delta region.base.toNat region.bytes (by omega)
    (BitVec.isLt _) size inside
  apply unused
  apply List.mem_append_right
  apply List.mem_flatMap.mpr
  refine ⟨region,member,?_⟩
  simpa only [shiftBlockers,List.mem_cons,List.not_mem_nil,or_false] using cases

theorem pool_offset_bound (run : Run) (states : Placement run → FragmentV1Machine.State)
    (offset : Addr)
    (regions : ∀ placement, (states placement).entry.regions =
      entryRegions lexerS3 (ReferenceEntry.input run.a placement.val))
    (allowed : ∀ placement, AccessAllowed (states placement)
      ⟨true,BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+offset,1⟩)
    (scope : ∀ (placement : Placement run), SPromote.AccessClass.Classified run.a.frames (BitVec.ofNat 64 placement.val)
      SPromote.Context.proposal.taken
      ⟨true,BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+offset,1⟩) :
    offset.toNat < 312 := by
  obtain ⟨placement,outside⟩ := placement_offset_avoiding run offset
  let address := BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+offset
  obtain ⟨_nowrap,region,member,_regionNoWrap,lower,upper,_permission⟩ := allowed placement
  change region.base.toNat ≤ address.toNat at lower
  change address.toNat+1 ≤ region.base.toNat+region.bytes at upper
  rw [regions placement,ReferenceContract.split] at member
  have image : placement.val ≤ address.toNat ∧ address.toNat < placement.val+36252 := by
    rcases List.mem_append.mp member with fixed | special
    · have notFixed : ¬ region.Contains address := outside region fixed
      apply False.elim
      apply notFixed
      change region.base.toNat ≤ address.toNat ∧ address.toNat < region.base.toNat+region.bytes
      exact ⟨lower,by omega⟩
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at special
      rcases special with rfl | rfl
      · change (BitVec.ofNat 64 placement.val).toNat ≤ address.toNat at lower
        change address.toNat+1 ≤ (BitVec.ofNat 64 placement.val).toNat+36252 at upper
        rw [ReferenceEntry.base_value placement.property] at lower upper
        omega
      · change (ReferenceContract.pool placement.val).base.toNat ≤ address.toNat at lower
        change address.toNat+1 ≤ (ReferenceContract.pool placement.val).base.toNat+309 at upper
        rw [ReferenceContract.pool_base placement.property] at lower upper
        omega
  have data : ¬ (placement.val ≤ address.toNat ∧ address.toNat < placement.val+35940) := by
    rcases scope placement with dataBytes | borrowed
    · have noCode := (dataBytes 0 (by change 0 < 1; decide)).2
      change ¬ ((BitVec.ofNat 64 placement.val).toNat ≤ (address+(0 : Addr)).toNat ∧
        (address+(0 : Addr)).toNat < (BitVec.ofNat 64 placement.val).toNat+35940) at noCode
      have zeroAddress : address+(0 : Addr) = address := by bv_omega
      rw [zeroAddress,ReferenceEntry.base_value placement.property] at noCode
      exact noCode
    · have impossible : (1 : Nat) = 8 := borrowed.1
      omega
  have baseValue : (BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940).toNat = placement.val+35940 := by
    rw [BitVec.toNat_add,ReferenceEntry.base_value placement.property]
    have := placement.property.bound
    change (placement.val+35940)%2^64 = placement.val+35940
    omega
  have addition : address.toNat = (placement.val+35940+offset.toNat)%2^64 := by
    change (BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+offset).toNat = _
    rw [BitVec.toNat_add,baseValue]
  have bound := offset.isLt
  have space := placement.property.bound
  omega

#print axioms placement_offset_avoiding
#print axioms pool_offset_bound
end SClean.Split.Control
