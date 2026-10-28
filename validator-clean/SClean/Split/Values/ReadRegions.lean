import SClean.Split.Values.Source.ReadClass
import SClean.Split.Values.Machine

/-!
[inferred] Actual permitted read bytes outside the entire fresh image and
private frame belong to unchanged caller regions. This step uses permission
only to select a real region; equality comes from the machine invariant.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — identify the actual common-memory domain of a reached read.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem fixed_frames (a : EntryInput) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a) (role : region.role = .frames) :
    region = privateFrameRegion lexerS3 a := by
  simp only [SPromote.ShiftedRegions.fixedRegions,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;> first | rfl | cases role

theorem read_visible (run : Run) (source : FragmentV1Machine.State) (event : Lower.Access)
    (regions : source.entry.regions = entryRegions lexerS3 (ReferenceEntry.input run.a run.base))
    (allowed : FragmentV1Machine.AccessAllowed source event)
    (ordinary : ∀ byte, byte < event.bytes → Source.Byte run.a.frames (BitVec.ofNat 64 run.base) (event.addr+BitVec.ofNat 64 byte)) :
    ∀ byte, byte < event.bytes → MachineMemory.Visible run.a (event.addr+BitVec.ofNat 64 byte) := by
  obtain ⟨nowrap,region,member,regionNoWrap,lower,upper,_permission⟩ := allowed
  rw [regions,ReferenceContract.split] at member
  intro byte bound
  have numeric : (event.addr+BitVec.ofNat 64 byte).toNat = event.addr.toNat+byte := Lower.add_toNat event.addr byte (by omega)
  have inside : region.Contains (event.addr+BitVec.ofNat 64 byte) := by
    change region.base.toNat ≤ _ ∧ _ < region.base.toNat+region.bytes
    rw [numeric]
    omega
  have bytes := ordinary byte bound
  have fixed : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a := by
    rcases List.mem_append.mp member with common | special
    · exact common
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at special
      exfalso
      apply bytes.2
      rcases special with rfl | rfl
      · exact inside
      · change (BitVec.ofNat 64 run.base).toNat ≤ _ ∧ _ < (BitVec.ofNat 64 run.base).toNat+36252
        have poolBase := ReferenceContract.pool_base run.space
        change (ReferenceContract.pool run.base).base.toNat ≤ _ ∧ _ < (ReferenceContract.pool run.base).base.toNat+309 at inside
        rw [poolBase] at inside
        rw [ReferenceEntry.base_value run.space]
        omega
  refine ⟨region,fixed,?_,inside⟩
  intro role
  have frame := fixed_frames run.a region fixed role
  rw [frame] at inside
  exact bytes.1 inside

#print axioms read_visible
end SClean.Split.Values
