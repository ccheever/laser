-- @ref LLP 0049.017.014#chunk-contracts
import Wide
import ScanLaw

namespace Masks
open Route Wide ByteLeaf

theorem packBound (v : Q) (i n : Nat) : packAt v i n < 256^n := by
  induction n generalizing i with
  | zero => simp [packAt]
  | succ n ih =>
    rw [Nat.pow_succ,packAt]
    have := ih (i+1)
    have := (get v i).toNat_lt
    omega

theorem packZero (v : Q) (i n : Nat) :
    packAt v i n = 0 ↔ ∀ j, i ≤ j → j < i+n → get v j = 0 := by
  induction n generalizing i with
  | zero => simp [packAt];omega
  | succ n ih =>
    rw [packAt,Nat.add_eq_zero_iff,Nat.mul_eq_zero,ih]
    have e : (get v i).toNat = 0 ↔ get v i = 0 := by
      change (get v i).toNat = (0 : UInt8).toNat ↔ _
      exact UInt8.toNat_inj
    rw [e]
    constructor
    · rintro ⟨h,h'⟩ j lo hi
      by_cases eq : i = j
      · exact eq ▸ h
      exact h'.resolve_left (by decide) j (by omega) (by omega)
    · intro h
      exact ⟨h i (Nat.le_refl _) (by omega),.inr (fun j lo hi => h _ (by omega) (by omega))⟩

def BooleanLanes (v : Q) := ∀ i, v i = 0 ∨ v i = 255

theorem pairZero {v : Q} (ok : BooleanLanes v) {j : Nat} (h : j < 8) :
    get (shrink v) j = 0 ↔ get v (2*j) = 0 ∧ get v (2*j+1) = 0 := by
  have either (k : Nat) (hk : k < 16) : get v k = 0 ∨ get v k = 255 := by
    simp only [Wide.get,dite_eq_left hk]; exact ok _
  rw [Wide.get,dite_eq_left (show j < 16 by omega)]
  simp only [shrink,h,ite_true]
  rcases either (2*j) (by omega) with e|e <;>
    rcases either (2*j+1) (by omega) with f|f <;> rw [e,f] <;> decide

theorem clear {v : Q} (ok : BooleanLanes v) :
    moveD (shrink v) = 0 ↔ ∀ i, v i = 0 := by
  have bound : packAt (shrink v) 0 8 < 2^64 := packBound _ _ 8
  have eq : moveD (shrink v) = 0 ↔ packAt (shrink v) 0 8 = 0 := by
    constructor
    · intro h
      have e := congrArg BitVec.toNat h
      simpa [moveD,Nat.mod_eq_of_lt bound] using e
    · intro h;rw [moveD,h];rfl
  rw [eq,packZero]
  constructor
  · intro pass i
    have h : i.val/2 < 8 := by omega
    obtain ⟨x,y⟩ := (pairZero ok h).mp (pass _ (by omega) h)
    have e : get v i.val = 0 := by
      rcases (show i.val = 2*(i.val/2) ∨ i.val = 2*(i.val/2)+1 by omega) with e|e
      · exact e.symm ▸ x
      · exact e.symm ▸ y
    simpa [Wide.get] using e
  · intro pass i _ hi
    apply (pairZero ok hi).mpr
    simp [Wide.get,pass]

inductive Mode | mixed | delegate deriving DecidableEq

def cmp : Mode → Binary | .mixed => .above | .delegate => .greater
def paint (k : Mode) (a b c v : Q) :=
  let xy := Wide.zip .union (Wide.zip (cmp k) a v) (Wide.zip .equal v b)
  let z := Wide.zip .equal v c
  match k with
  | .mixed => Wide.zip .union xy z
  | .delegate => Wide.zip .union z xy

def fill (n : Nat) : Q := fun _ => UInt8.ofNat n
def colors (k : Mode) (v : Q) := paint k (fill 32) (fill 34) (fill 92) v
def result (k : Mode) (v : Q) := moveD (shrink (colors k v))

def allowed (k : Mode) (b : UInt8) : Prop :=
  ¬ScanLaw.stop b ∧ (k = .delegate → b < 128)

theorem byte (k : Mode) :
    ∀ b : UInt8, let c := colors k (fun _ => b) 0
      (c = 0 ∨ c = 255) ∧ (c = 0 ↔ allowed k b) := by
  unfold allowed ScanLaw.stop
  cases k <;> decide +kernel

theorem dispatch (k : Mode) (v : Q) :
    result k v = 0 ↔ ∀ b ∈ List.ofFn v, allowed k b := by
  have each (i : Fin 16) : ((colors k v i = 0 ∨ colors k v i = 255) ∧
      (colors k v i = 0 ↔ allowed k (v i))) := by
    cases k
    · exact byte .mixed (v i)
    · exact byte .delegate (v i)
  unfold result
  rw [clear (fun i => (each i).1)]
  constructor
  · intro good b mem
    obtain ⟨i,rfl⟩ := List.mem_ofFn.mp mem
    exact (each i).2.mp (good i)
  · intro good i
    exact (each i).2.mpr (good _ (List.mem_ofFn.mpr ⟨i,rfl⟩))

theorem pass (k : Mode) (xs : List UInt8) :
    (∀ b ∈ xs, allowed k b) ↔
      (Prefix.scan xs).count = xs.length ∧ (k = .delegate → (Prefix.scan xs).ascii = true) := by
  induction xs with
  | nil => simp [Prefix.scan]
  | cons b bs ih =>
    rw [List.forall_mem_cons,ih,Prefix.scan]
    unfold allowed ScanLaw.stop
    split
    · next h => simp [h]
    · next h => simp [h,Prefix.cat,Nat.add_comm 1];grind only

def Clean (v : Q) := ∀ i, v i < 128

theorem merge (u v : Q) : Clean (Wide.zip .union u v) ↔ Clean u ∧ Clean v := by
  have bit (a b : UInt8) : a ||| b < 128 ↔ a < 128 ∧ b < 128 := by
    change (a.toNat ||| b.toNat) < 2^7 ↔ a.toNat < 2^7 ∧ b.toNat < 2^7
    exact ⟨fun h => ⟨Nat.lt_of_le_of_lt Nat.left_le_or h,Nat.lt_of_le_of_lt Nat.right_le_or h⟩,
      fun h => Nat.or_lt_two_pow h.1 h.2⟩
  simp only [Clean,Wide.zip,lane,bit,forall_and]

theorem ascii {xs : List UInt8} (full : (Prefix.scan xs).count = xs.length) :
    (Prefix.scan xs).ascii = true ↔ ∀ b ∈ xs, b < 128 := by
  induction xs with
  | nil => simp [Prefix.scan]
  | cons b bs ih =>
    rw [Prefix.scan] at full ⊢
    split at full
    · simp at full
    · next h =>
      rw [ite_eq_right h]
      simp [Prefix.cat,Nat.add_comm 1] at full
      simp [Prefix.cat,ih full]

end Masks
