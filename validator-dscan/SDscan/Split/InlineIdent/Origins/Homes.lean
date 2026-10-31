import SDscan.Split.InlineIdent.Origins.CoreWrite
import SDscan.Split.InlineIdent.Scalar.PrivateWords

/-! [inferred] Update tracked private words through a real aligned word store.
-- @ref LLP 0002.003#34-producers — word facts use byte-level non-aliasing.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

abbrev OriginHomesHold (a : EntryInput) (host : Addr) (facts : OriginState) (memory : Mem) : Prop :=
  ∀ offset fact, (offset,fact) ∈ facts.homes → fact.Holds a host (memory.readLE (a.frames+BitVec.ofNat 64 offset) 8)

theorem origin_homes_transport (a : EntryInput) (host : Addr) (facts : OriginState) (source target : Mem)
    (holds : OriginHomesHold a host facts source)
    (equal : ∀ offset fact, (offset,fact) ∈ facts.homes →
      target.readLE (a.frames+BitVec.ofNat 64 offset) 8 = source.readLE (a.frames+BitVec.ofNat 64 offset) 8) :
    OriginHomesHold a host facts target := by
  intro offset fact member
  rw [equal offset fact member]
  exact holds offset fact member

theorem origin_write_home_holds (a : EntryInput) (host : Addr) (facts : OriginState) (memory : Mem)
    (holds : OriginHomesHold a host facts memory) (offset : Nat) (fact : OriginFact) (value : Addr)
    (valueHolds : fact.Holds a host value) (nowrap : a.frames.toNat+25904 ≤ 2^64)
    (writeAligned : offset%8 = 0) (writeBound : offset+8 ≤ 25904)
    (valid : ∀ home fact, (home,fact) ∈ facts.homes → home%8 = 0 ∧ home+8 ≤ 25904) :
    OriginHomesHold a host (originWriteHome facts offset fact)
      (memory.writeLE (a.frames+BitVec.ofNat 64 offset) 8 value) := by
  intro home information member
  have offsetSmall : offset < 2^64 := by omega
  have encoded : (BitVec.ofNat 64 offset).toNat = offset := by
    rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt offsetSmall]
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
    have homeSmall : home < 2^64 := by omega
    have homeEncoded : (BitVec.ofNat 64 home).toNat = home := by
      rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt homeSmall]
    rw [private_read_write memory a.frames (BitVec.ofNat 64 offset) (BitVec.ofNat 64 home) value nowrap
      (by rw [encoded]; exact writeAligned) (by rw [homeEncoded]; exact aligned)
      (by rw [encoded]; exact writeBound) (by rw [homeEncoded]; exact bounded)]
    have notEqual : BitVec.ofNat 64 offset ≠ BitVec.ofNat 64 home := by
      intro same
      have numeric := congrArg BitVec.toNat same
      rw [encoded,homeEncoded] at numeric
      exact different numeric.symm
    rw [if_neg notEqual]
    exact holds home information member

#print axioms origin_write_home_holds
end SDscan.Split.InlineIdent
