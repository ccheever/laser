import SClean.Split.Control.References
import SClean.MachineMemory
import SClean.MemoryEquality
import SClean.PrivateFrame

/-!
[inferred] An address shared by every safely executing fresh reference must
belong to a caller region: choose a reference whose image excludes it. This
does not grant permission or equality from a symbolic fresh-load name.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive ordinary read provenance from universally admitted references.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem common_region (run : Run) (states : Placement run → FragmentV1Machine.State)
    (address : Addr) (bytes : Nat) (positive : 0 < bytes)
    (regions : ∀ placement, (states placement).entry.regions =
      entryRegions lexerS3 (ReferenceEntry.input run.a placement.val))
    (allowed : ∀ placement, AccessAllowed (states placement) ⟨true,address,bytes⟩) :
    ∃ region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a,
      region.base.toNat ≤ address.toNat ∧ address.toNat+bytes ≤ region.base.toNat+region.bytes := by
  obtain ⟨placement,outside⟩ := placement_avoiding run address
  obtain ⟨_nowrap,region,member,_regionNoWrap,lower,upper,_permission⟩ := allowed placement
  rw [regions placement,ReferenceContract.split] at member
  rcases List.mem_append.mp member with fixed | image
  · exact ⟨region,fixed,lower,upper⟩
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at image
    apply False.elim
    apply outside
    rcases image with rfl | rfl
    · change (BitVec.ofNat 64 placement.val).toNat ≤ address.toNat at lower
      change address.toNat+bytes ≤ (BitVec.ofNat 64 placement.val).toNat+36252 at upper
      rw [ReferenceEntry.base_value placement.property] at lower upper
      omega
    · change (ReferenceContract.pool placement.val).base.toNat ≤ address.toNat at lower
      change address.toNat+bytes ≤ (ReferenceContract.pool placement.val).base.toNat+309 at upper
      rw [ReferenceContract.pool_base placement.property] at lower upper
      omega

theorem fixed_frames (a : EntryInput) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a)
    (role : region.role = .frames) : region = privateFrameRegion lexerS3 a := by
  change region ∈ [_,_,_,_,_,_] at member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl
  all_goals first | rfl | cases role

theorem region_visible (run : Run) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a)
    (address : Addr) (bytes : Nat) (positive : 0 < bytes)
    (lower : region.base.toNat ≤ address.toNat)
    (upper : address.toNat+bytes ≤ region.base.toNat+region.bytes)
    (data : ¬ (run.a.frames.toNat ≤ address.toNat ∧ address.toNat < run.a.frames.toNat+25904)) :
    ∀ i, i < bytes → MachineMemory.Visible run.a (address+BitVec.ofNat 64 i) := by
  have nowrap := (run.contract.2.2.2.2.2.2.1 region (ReferenceContract.fixed_member run.a region member)).1
  have nonframe : region.role ≠ .frames := by
    intro role
    have same := fixed_frames run.a region member role
    subst region
    change run.a.frames.toNat ≤ address.toNat at lower
    change address.toNat+bytes ≤ run.a.frames.toNat+25904 at upper
    exact data ⟨lower,by omega⟩
  intro i bound
  refine ⟨region,member,nonframe,?_⟩
  change region.base.toNat ≤ (address+BitVec.ofNat 64 i).toNat ∧
    (address+BitVec.ofNat 64 i).toNat < region.base.toNat+region.bytes
  rw [Lower.add_toNat _ _ (by change region.base.toNat+region.bytes ≤ 2^64 at nowrap; omega)]
  omega

theorem common_read (run : Run) (states : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (address : Addr) (bytes : Nat) (positive : 0 < bytes)
    (regions : ∀ placement, (states placement).entry.regions =
      entryRegions lexerS3 (ReferenceEntry.input run.a placement.val))
    (allowed : ∀ placement, AccessAllowed (states placement) ⟨true,address,bytes⟩)
    (data : ¬ (run.a.frames.toNat ≤ address.toNat ∧ address.toNat < run.a.frames.toNat+25904))
    (memory : ∀ placement, MachineMemory.EqualOn (MachineMemory.Visible run.a) (states placement) target) :
    ∀ placement, (states placement).machine.mem.readLE address bytes = target.machine.mem.readLE address bytes := by
  obtain ⟨region,member,lower,upper⟩ := common_region run states address bytes positive regions allowed
  intro placement
  apply Lower.readLE_congr
  intro i bound
  exact (memory placement _ (region_visible run region member address bytes positive lower upper data i bound)).1

#print axioms common_region
#print axioms common_read
end SClean.Split.Control
