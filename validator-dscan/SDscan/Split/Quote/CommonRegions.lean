import SDscan.Split.Quote.HeapMemory

/-! [inferred] Frame and source bytes are outside the image by the canonical
region separation. This makes the common-byte relation sufficient for all
local quote descriptor, refusal and caller-recovery reads.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive byte equality from the actual entry regions.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem region_common (run : Run 2) (region : Region)
    (member : region ∈ entryRegions lexerS3 run.a) (role : region.role ≠ .constant)
    (address : Addr) (inside : region.Contains address) : commonByte run.a address := by
  have different : region ≠ SPromote.ShiftedRegions.image run.a := by
    intro equal
    exact role (by rw [equal]; rfl)
  have compatible := run.contract.2.2.2.2.2.2.2.1 region member
    (SPromote.ShiftedRegions.image run.a) (SPromote.ShiftedRegions.image_mem lexerS3 run.a) different
  have separate : region.Disjoint (SPromote.ShiftedRegions.image run.a) := by
    rcases compatible with apart | pool | pool
    · exact apart
    · exact False.elim (role pool.2.1)
    · exact False.elim (role pool.2.2.1)
  have extent : run.a.imageBytes = 24420 := by rw [run.entry.extent,show (after 2).words.length = 6105 from word_count 3]
  change region.base.toNat+region.bytes ≤ run.a.imageBase.toNat ∨
    run.a.imageBase.toNat+run.a.imageBytes ≤ region.base.toNat at separate
  rw [extent] at separate
  apply Or.inl
  change ¬ (run.a.imageBase.toNat ≤ address.toNat ∧ address.toNat < run.a.imageBase.toNat+4*(before 2).words.length)
  rw [show (before 2).words.length = 6105 from word_count 2]
  change region.base.toNat ≤ address.toNat ∧ address.toNat < region.base.toNat+region.bytes at inside
  omega

theorem frame_common (run : Run 2) (offset : Nat) (bound : offset < 25904) :
    commonByte run.a (run.a.frames+BitVec.ofNat 64 offset) := by
  have separate := privateFrameRegion_disjoint run.contract
    (SPromote.ShiftedRegions.image_mem lexerS3 run.a) (by change BufferRole.constant ≠ .frames; decide)
  have extent : run.a.imageBytes = 24420 := by rw [run.entry.extent,show (after 2).words.length = 6105 from word_count 3]
  have frameWrap : run.a.frames.toNat+25904 ≤ 2^64 := run.entry.frameNoWrap
  have address := Lower.add_toNat run.a.frames offset (by omega)
  apply Or.inl
  change ¬ (run.a.imageBase.toNat ≤ (run.a.frames+BitVec.ofNat 64 offset).toNat ∧
    (run.a.frames+BitVec.ofNat 64 offset).toNat < run.a.imageBase.toNat+4*(before 2).words.length)
  rw [address,show (before 2).words.length = 6105 from word_count 2]
  change run.a.frames.toNat+25904 ≤ run.a.imageBase.toNat ∨
    run.a.imageBase.toNat+run.a.imageBytes ≤ run.a.frames.toNat at separate
  rw [extent] at separate
  omega

theorem frame_word_common (run : Run 2) (s t : Mem) (same : CommonMemory run.a s t)
    (offset : Nat) (bound : offset+8 ≤ 25904) :
    s.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 =
      t.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 := by
  apply common_read run.a s t same
  intro i hi
  rw [BitVec.add_assoc,←BitVec.ofNat_add]
  exact frame_common run (offset+i) (by omega)

theorem source_common (run : Run 2) (offset : Nat) (bound : offset < run.a.n+64) :
    commonByte run.a (run.a.source+BitVec.ofNat 64 offset) := by
  have member := Contract.source_member run.a
  have sourceWrap := Contract.source_noWrap run.a run.memory run.contract
  have sourceInside := Hoare.CoreRules.region_offset_contains _ sourceWrap offset bound
  have role : (Contract.sourceRegion run.a).role ≠ .constant := by change BufferRole.source ≠ .constant; decide
  have different : Contract.sourceRegion run.a ≠ SPromote.ShiftedRegions.image run.a := by
    intro equal
    exact role (by rw [equal]; rfl)
  have compatible := run.contract.2.2.2.2.2.2.2.1 (Contract.sourceRegion run.a) member
    (SPromote.ShiftedRegions.image run.a) (SPromote.ShiftedRegions.image_mem lexerS3 run.a) different
  have separate : (Contract.sourceRegion run.a).Disjoint (SPromote.ShiftedRegions.image run.a) := by
    rcases compatible with apart | pool | pool
    · exact apart
    · exact False.elim (role pool.2.1)
    · exact False.elim (role pool.2.2.1)
  have extent : run.a.imageBytes = 24420 := by rw [run.entry.extent,show (after 2).words.length = 6105 from word_count 3]
  change run.a.source.toNat+run.a.n+64 ≤ run.a.imageBase.toNat ∨
    run.a.imageBase.toNat+run.a.imageBytes ≤ run.a.source.toNat at separate
  rw [extent] at separate
  change run.a.source.toNat ≤ (run.a.source+BitVec.ofNat 64 offset).toNat ∧
    (run.a.source+BitVec.ofNat 64 offset).toNat < run.a.source.toNat+(run.a.n+64) at sourceInside
  apply Or.inl
  change ¬ (run.a.imageBase.toNat ≤ (run.a.source+BitVec.ofNat 64 offset).toNat ∧
    (run.a.source+BitVec.ofNat 64 offset).toNat < run.a.imageBase.toNat+4*(before 2).words.length)
  rw [show (before 2).words.length = 6105 from word_count 2]
  omega

#print axioms frame_word_common
#print axioms source_common
end SDscan.Split.Quote
