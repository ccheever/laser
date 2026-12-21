-- @ref LLP 0049.017.014#chunk-contracts
import StageCall
import GrantBytes

namespace StageISA
open O2.ISA
set_option maxHeartbeats 1600000

-- Only addresses representable by the machine are observable.
def Represents (m : Mem) (v : Octets.Mem) :=
  ∀ i, i < 2^64 → m.read8 (uv i) = (v i).toBitVec

theorem Represents.load {m v} (r : Represents m v) (p : U) (ok : p.toNat+4 ≤ 2^64) :
    m.read32 p = Octets.get4 v p.toNat := by
  have byte (i : Nat) (h : i < 4) : m.read8 (p+uv i) = (v (p.toNat+i)).toBitVec := by
    rw [←r _ (by omega),uv,uv,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  unfold AsmCore.Mem.read32
  rw [byte 0 (by decide),byte 1 (by decide),byte 2 (by decide),byte 3 (by decide)]
  rfl

theorem Represents.store {m v} (r : Represents m v) (p : U) (x : I)
    (ok : p.toNat+4 ≤ 2^64) :
    Represents (m.write32 p x) (Octets.put4 v p.toNat x) := by
  intro i hi
  have atByte (j : Nat) (h : j < 4) : uv i = p+uv j ↔ i = p.toNat+j := by
    rw [← BitVec.toNat_inj,Octets.plus p j (by omega),uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hi]
  simp only [AsmCore.Mem.write32,read8Write,r i hi,atByte 0 (by decide),atByte 1 (by decide),
    atByte 2 (by decide),atByte 3 (by decide),Octets.put4]
  by_cases bound : p.toNat ≤ i ∧ i < p.toNat+4
  · rw [ite_eq_left bound]
    have eq : i = p.toNat+3 ∨ i = p.toNat+2 ∨ i = p.toNat+1 ∨ i = p.toNat := by omega
    rcases eq with h|h|h|h <;> subst i <;>
      simp only [Nat.add_sub_cancel_left,Nat.sub_self] <;>
      repeat' first | rfl | rw [ite_eq_left (by omega)] | rw [ite_eq_right (by omega)]
  rw [ite_eq_right bound]
  repeat' rw [ite_eq_right (by omega)]

theorem Represents.write {m v} (r : Represents m v) (p x : U) (ok : p.toNat+8 ≤ 2^64) :
    Represents (m.write64 p x) (Octets.put8 v p x) := by
  have h : (p+4).toNat = p.toNat+4 := Octets.plus p 4 (by omega)
  rw [writeHalves]
  exact (r.store p _ (by omega)).store _ _ (by omega)

theorem Represents.copy {m v} (r : Represents m v) (x y : U)
    (a : x.toNat+8 ≤ 2^64) (b : y.toNat+8 ≤ 2^64) :
    Represents (transfer m x y) (Octets.copied v x y) := by
  have h : (x+4).toNat = x.toNat+4 := Octets.plus x 4 (by omega)
  rw [transfer,readHalves,r.load _ (by omega),r.load _ (by omega)]
  exact r.write _ _ b

theorem Represents.move {m} {v : Octets.View} (r : Represents m v.mem) (p : Bool)
    (x y : U) (n : Nat) (a : x.toNat+8*n < 2^64) (b : y.toNat+8*n < 2^64) :
    Represents (moved n x y m) (Octets.move p n x y v).mem := by
  induction n generalizing x y m v with
  | zero => exact r
  | succ n ih =>
    rw [moved,Octets.move]
    have l := Octets.apartStep _ _ a
    have d := Octets.apartStep _ _ b
    exact ih (r.copy _ _ (by omega) (by omega)) _ _ (by omega) (by omega)

theorem Represents.bytes {m v w} (r : Represents m v) (h : Represents m w)
    (x : U) (n : Nat) (bound : x.toNat+n < 2^64) :
    Staging.bytes v x n = Staging.bytes w x n := by
  unfold Staging.bytes
  congr 2
  funext i
  apply UInt8.toBitVec_inj.mp
  exact (r _ (by omega)).symm.trans (h _ (by omega))

end StageISA
