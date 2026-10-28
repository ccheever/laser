import Validator.Lower.FragmentV1.Memory

/-!
[inferred] Promoted backing bytes may differ; every retained byte still agrees.
The mask is explicit, so an unchanged indirect access needs its own footprint
proof before these lemmas can transport it.
-- @ref LLP 0002.003#118-s4-the-route — preserve public memory and disjoint private cells under ordinary promotion.
-/
namespace SPromote.PrivateMemory
open Validator Showcase.FragmentV1 Lower.FragmentV1

def Outside (base : Addr) (slots : List Nat) (address : Addr) : Prop :=
  ∀ offset ∈ slots, ∀ byte, byte < 8 → address ≠ base + BitVec.ofNat 64 (offset+byte)

def Related (base : Addr) (slots : List Nat) (source target : Mem) : Prop :=
  ∀ address, Outside base slots address → source address = target address

/-- Code bytes and saved code pointers have their own correspondence. Whole
image simulations restrict this relation to retained data bytes explicitly. -/
def Framed (domain : Addr → Prop) (base : Addr) (slots : List Nat) (source target : Mem) : Prop :=
  ∀ address, domain address → Outside base slots address → source address = target address

theorem read_framed (domain : Addr → Prop) (base : Addr) (slots : List Nat) (source target : Mem)
    (related : Framed domain base slots source target) (address : Addr) (bytes : Nat)
    (footprint : ∀ byte, byte < bytes → domain (address+BitVec.ofNat 64 byte) ∧
      Outside base slots (address+BitVec.ofNat 64 byte)) :
    source.readLE address bytes = target.readLE address bytes := by
  apply Lower.readLE_congr
  intro byte bound
  exact related _ (footprint byte bound).1 (footprint byte bound).2

theorem omitted_store_framed (domain : Addr → Prop) (base : Addr) (slots : List Nat) (source target : Mem)
    (related : Framed domain base slots source target) (offset : Nat) (member : offset ∈ slots)
    (value : BitVec 64) :
    Framed domain base slots (source.writeLE (base+BitVec.ofNat 64 offset) 8 value) target := by
  intro address visible outside
  rw [Showcase.writeLE_frame]
  · exact related address visible outside
  · intro byte bound
    simpa only [BitVec.ofNat_add, BitVec.add_assoc] using outside offset member byte bound

theorem common_store (domain : Addr → Prop) (source target : Mem)
    (related : ∀ address, domain address → source address = target address)
    (base : Addr) (bytes : Nat) (value : BitVec (8*bytes)) :
    ∀ address, domain address →
      (source.writeLE base bytes value) address = (target.writeLE base bytes value) address := by
  induction bytes generalizing source target base with
  | zero => exact related
  | succ bytes ih =>
    apply ih
    intro address visible
    by_cases equal : address = base
    · simp [equal]
    · simp only [equal, ↓reduceIte]
      exact related address visible

theorem read_eq (base : Addr) (slots : List Nat) (source target : Mem)
    (related : Related base slots source target) (address : Addr) (bytes : Nat)
    (footprint : ∀ byte, byte < bytes → Outside base slots (address + BitVec.ofNat 64 byte)) :
    source.readLE address bytes = target.readLE address bytes := by
  apply Lower.readLE_congr
  intro byte bound
  exact related _ (footprint byte bound)

theorem omitted_store (base : Addr) (slots : List Nat) (source target : Mem)
    (related : Related base slots source target) (offset : Nat) (member : offset ∈ slots)
    (value : BitVec 64) :
    Related base slots (source.writeLE (base+BitVec.ofNat 64 offset) 8 value) target := by
  intro address outside
  rw [Showcase.writeLE_frame]
  · exact related address outside
  · intro byte bound
    simpa only [BitVec.ofNat_add, BitVec.add_assoc] using outside offset member byte bound

theorem byte_toNat (base : Addr) (offset extent : Nat)
    (nowrap : base.toNat+extent ≤ 2^64) (bound : offset < extent) :
    (base+BitVec.ofNat 64 offset).toNat = base.toNat+offset := by
  simp only [BitVec.toNat_add, BitVec.toNat_ofNat]
  rw [Nat.mod_eq_of_lt (by omega : offset < 2^64), Nat.mod_eq_of_lt (by omega)]

theorem slot_bytes_disjoint (base : Addr) (words : Nat)
    (nowrap : base.toNat+8*words ≤ 2^64) (a b : Fin words) (different : a ≠ b)
    (i j : Nat) (hi : i < 8) (hj : j < 8) :
    base+BitVec.ofNat 64 (8*a.val+i) ≠ base+BitVec.ofNat 64 (8*b.val+j) := by
  intro equal
  have ha := a.isLt
  have hb := b.isLt
  have h := congrArg BitVec.toNat equal
  rw [byte_toNat base _ (8*words) nowrap (by omega),
    byte_toNat base _ (8*words) nowrap (by omega)] at h
  have different' : a.val ≠ b.val := fun same => different (Fin.ext same)
  omega

theorem read_other_slot (base : Addr) (words : Nat) (memory : Mem)
    (nowrap : base.toNat+8*words ≤ 2^64) (a b : Fin words) (different : a ≠ b)
    (value : BitVec 64) :
    (memory.writeLE (base+BitVec.ofNat 64 (8*a.val)) 8 value).readLE
      (base+BitVec.ofNat 64 (8*b.val)) 8 =
      memory.readLE (base+BitVec.ofNat 64 (8*b.val)) 8 := by
  apply readLE_writeLE_frame
  intro i hi j hj
  simpa only [BitVec.ofNat_add, BitVec.add_assoc] using
    slot_bytes_disjoint base words nowrap b a different.symm i j hi hj

theorem outside_of_region (base : Addr) (slots : List Nat) (region : Region)
    (extent : Nat) (nowrap : base.toNat+extent ≤ 2^64)
    (bounds : ∀ offset ∈ slots, offset+8 ≤ extent)
    (separate : region.Disjoint ⟨"promoted-frame", .frames, base, extent, 8, true⟩)
    (address : Addr) (inside : region.Contains address) : Outside base slots address := by
  intro offset member byte bound equal
  have limit := bounds offset member
  have h := byte_toNat base (offset+byte) extent nowrap (by omega)
  have inFrame : base.toNat ≤ address.toNat ∧ address.toNat < base.toNat+extent := by
    rw [equal, h]
    omega
  change region.base.toNat+region.bytes ≤ base.toNat ∨ base.toNat+extent ≤ region.base.toNat at separate
  change region.base.toNat ≤ address.toNat ∧ address.toNat < region.base.toNat+region.bytes at inside
  rcases separate with left | right <;> omega

#print axioms omitted_store
#print axioms read_other_slot
#print axioms outside_of_region
end SPromote.PrivateMemory
