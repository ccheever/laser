import SDscan.Split.InlineIdent.Origins.Homes

/-! [inferred] Aligned relative word offsets are disjoint even when their base wraps.
-- @ref LLP 0002.003#34-producers — apply cyclic address arithmetic only after checking the offsets.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_relative_word_disjoint (base : Addr) (left right : Nat)
    (leftSmall : left < 2^64) (rightSmall : right < 2^64)
    (leftAligned : left%8 = 0) (rightAligned : right%8 = 0) (different : left ≠ right) :
    ∀ i, i < 8 → ∀ j, j < 8 →
      base+BitVec.ofNat 64 left+BitVec.ofNat 64 i ≠ base+BitVec.ofNat 64 right+BitVec.ofNat 64 j := by
  intro i hi j hj same
  have wordAligned : (2^64)%8 = 0 := by decide +kernel
  have leftSum : left+i < 2^64 := by omega
  have rightSum : right+j < 2^64 := by omega
  have offsets : BitVec.ofNat 64 (left+i) = BitVec.ofNat 64 (right+j) := by
    simp only [BitVec.ofNat_add]
    bv_omega
  have numeric := congrArg BitVec.toNat offsets
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt leftSum,Nat.mod_eq_of_lt rightSum] at numeric
  omega

theorem origin_word_read_write (memory : Mem) (base : Addr) (write read : Nat) (value : Addr)
    (writeSmall : write < 2^64) (readSmall : read < 2^64)
    (writeAligned : write%8 = 0) (readAligned : read%8 = 0) :
    (memory.writeLE (base+BitVec.ofNat 64 write) 8 value).readLE (base+BitVec.ofNat 64 read) 8 =
      if write = read then value else memory.readLE (base+BitVec.ofNat 64 read) 8 := by
  by_cases same : write = read
  · subst read
    simp only [ite_true]
    exact readLE_writeLE memory _ 8 value (by decide)
  · rw [if_neg same]
    apply readLE_writeLE_frame
    exact origin_relative_word_disjoint base read write readSmall writeSmall readAligned writeAligned (Ne.symm same)

theorem origin_write_home_cyclic (a : EntryInput) (host : Addr) (facts : OriginState) (memory : Mem)
    (holds : OriginHomesHold a host facts memory) (offset : Nat) (fact : OriginFact) (value : Addr)
    (valueHolds : fact.Holds a host value)
    (writeAligned : offset%8 = 0) (writeSmall : offset < 2^64)
    (valid : ∀ home information, (home,information) ∈ facts.homes → home%8 = 0 ∧ home < 2^64) :
    OriginHomesHold a host (originWriteHome facts offset fact)
      (memory.writeLE (a.frames+BitVec.ofNat 64 offset) 8 value) := by
  intro home information member
  simp only [originWriteHome,List.mem_append] at member
  rcases member with changed | retained
  · split at changed
    · simp only [List.mem_nil_iff] at changed
    · obtain equal := List.mem_singleton.mp changed
      obtain ⟨rfl,rfl⟩ := Prod.mk.inj equal
      rw [readLE_writeLE memory _ 8 value (by decide)]
      exact valueHolds
  · obtain ⟨member,different⟩ := List.mem_filter.mp retained
    have different : home ≠ offset := bne_iff_ne.mp different
    obtain ⟨aligned,bounded⟩ := valid home information member
    rw [origin_word_read_write memory a.frames offset home value writeSmall bounded writeAligned aligned,
      if_neg (Ne.symm different)]
    exact holds home information member

#print axioms origin_write_home_cyclic
#print axioms origin_word_read_write
end SDscan.Split.InlineIdent
