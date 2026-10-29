import SClean.Split.Memory.Stores
import SClean.JointLoad
import SClean.RegionMemory

/-!
[inferred] Common visible reads use actual byte agreement over a named caller
region. Numeric equality of addresses alone does not establish this footprint.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the exact ordinary-read provenance required by live values.
-/
namespace SClean.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem visible_read (a : EntryInput) (source target : FragmentV1Machine.State)
    (related : EqualOn (Visible a) source target)
    (size : Arm64.Size) (base : Fin 31) (offset : Addr)
    (address : source.machine.x base = target.machine.x base)
    (footprint : ∀ byte, byte < size.bytes →
      Visible a (source.machine.x base+offset+BitVec.ofNat 64 byte)) :
    LoadInterpretation.value source.machine size base offset =
      LoadInterpretation.value target.machine size base offset := by
  unfold LoadInterpretation.value
  rw [←address]
  congr 1
  apply Lower.readLE_congr
  intro byte bound
  exact (related _ (footprint byte bound)).1

theorem region_read (a : EntryInput) (source target : FragmentV1Machine.State)
    (related : EqualOn (Visible a) source target)
    (size : Arm64.Size) (base : Fin 31) (offset : Addr)
    (address : source.machine.x base = target.machine.x base)
    (region : Region) (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a)
    (nonprivate : region.role ≠ .frames) (nowrap : region.NoWrap)
    (lower : region.base.toNat ≤ (source.machine.x base+offset).toNat)
    (upper : (source.machine.x base+offset).toNat+size.bytes ≤ region.base.toNat+region.bytes) :
    LoadInterpretation.value source.machine size base offset =
      LoadInterpretation.value target.machine size base offset := by
  apply visible_read a source target related size base offset address
  intro byte bound
  exact ⟨region,member,nonprivate,
    RegionMemory.region_range region (source.machine.x base+offset) size.bytes
      nowrap lower upper byte bound⟩

#print axioms region_read
end SClean.Split.Memory
