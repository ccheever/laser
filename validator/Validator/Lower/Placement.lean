import Validator.Lower.Contract
import Validator.Showcase.MemoryLemmas

/-!
[inferred] Byte frames turn placement into evolving fetch facts.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — code is ordinary memory.
-/
namespace Validator.Lower
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

def Region.Contains (r : Region) (x : Addr) : Prop :=
  r.base.toNat ≤ x.toNat ∧ x.toNat < r.base.toNat + r.bytes

def OutsideEq (r : Region) (m t : Mem) : Prop :=
  ∀ x, ¬r.Contains x → t x = m x

theorem add_toNat (a : Addr) (n : Nat) (h : a.toNat + n < 2^64) :
    (a + BitVec.ofNat 64 n).toNat = a.toNat + n := by
  simp only [BitVec.toNat_add, BitVec.toNat_ofNat]
  omega

theorem readLE_congr (m t : Mem) (a : Addr) (n : Nat)
    (h : ∀ i, i < n → m (a + BitVec.ofNat 64 i) = t (a + BitVec.ofNat 64 i)) :
    m.readLE a n = t.readLE a n := by
  induction n generalizing a with
  | zero => rfl
  | succ n ih =>
    simp only [Mem.readLE]
    congr 2
    · apply ih
      intro i hi
      have ha : (a+1) + BitVec.ofNat 64 i = a + BitVec.ofNat 64 (i+1) := by
        rw [BitVec.ofNat_add, BitVec.add_assoc, BitVec.add_comm 1]
        rfl
      rw [ha]
      exact h (i+1) (by omega)
    · simpa using h 0 (by omega)

theorem placed_frame (m t : Mem) (a : Showcase.Spec.Args) (code : Addr)
    (hp : Placed m code) (hn : (imageRegion code).NoWrap)
    (hd : (imageRegion code).Disjoint (outputRegion a))
    (hf : OutsideEq (outputRegion a) m t) : Placed t code := by
  change code.toNat + 4*IdentImage.words.length < 2^64 at hn
  intro j hj
  rw [← hp j hj]
  apply readLE_congr
  intro i hi
  apply hf
  have hjb : 4*j+i < 4*IdentImage.words.length := by omega
  have hx : (code + BitVec.ofNat 64 (4*j) + BitVec.ofNat 64 i).toNat = code.toNat + (4*j+i) := by
    rw [BitVec.add_assoc, ← BitVec.ofNat_add]
    exact add_toNat code _ (by exact Nat.lt_trans (by omega) hn)
  change ¬(a.out.toNat ≤ (code + BitVec.ofNat 64 (4*j) + BitVec.ofNat 64 i).toNat ∧
    (code + BitVec.ofNat 64 (4*j) + BitVec.ofNat 64 i).toNat < a.out.toNat+16)
  dsimp [Region.Disjoint, imageRegion, outputRegion] at hd
  rw [hx]
  omega

theorem writeLE_outside (m : Mem) (out : Addr) (n off : Nat) (v : BitVec (8*n))
    (hn : out.toNat + 16 < 2^64) (hb : off+n ≤ 16) :
    OutsideEq ⟨out,16⟩ m (m.writeLE (out + BitVec.ofNat 64 off) n v) := by
  intro x hx
  apply Showcase.writeLE_frame
  intro i hi he
  apply hx
  rw [he, BitVec.add_assoc, ← BitVec.ofNat_add]
  change out.toNat ≤ (out + BitVec.ofNat 64 (off+i)).toNat ∧
    (out + BitVec.ofNat 64 (off+i)).toNat < out.toNat+16
  rw [add_toNat out (off+i) (by omega)]
  omega

theorem placed_decode (m : Mem) (code : Addr) (hp : Placed m code)
    (j : Nat) (hj : j < IdentImage.words.length) :
    Arm64.decode (m.readLE (code + BitVec.ofNat 64 (4*j)) 4) =
      some (IdentImage.intended[j]'(by simpa [IdentImage.words, IdentImage.intended] using hj)) := by
  rw [hp j hj]
  have h := congrArg (fun xs => xs[j]?) IdentImage.decodes
  simpa [List.getElem?_map, List.getElem?_eq_getElem hj,
    List.getElem?_eq_getElem (show j < IdentImage.intended.length by simpa [IdentImage.words, IdentImage.intended] using hj)] using h

#print axioms add_toNat
#print axioms readLE_congr
#print axioms placed_frame
#print axioms writeLE_outside
#print axioms placed_decode
end Validator.Lower
