-- @ref LLP 0049.017.014#executing-the-provider
import Journal
namespace ByteLeaf
open Route
abbrev Bytes := Word → UInt8

def View (bytes : Bytes) (a : Word) : List UInt8 → Prop
  | [] => True
  | b::bs => bytes a = b ∧ View bytes (a+1) bs
end ByteLeaf

namespace ByteView
open Route ByteLeaf Journal

-- The aligned four-byte cells of the caller are authoritative.
-- Reading a byte never indexes the cell map at an unaligned key.
def base (a : Word) := BitVec.ofNat 64 (a.toNat/4*4)
def lane (w : Word) (i : Nat) := UInt8.ofNat (w.toNat >>> (8*i))
def read (m : Memory) : Bytes := fun a => lane (m (base a)) (a.toNat%4)

theorem address (a : Word) :
    (base a).toNat = a.toNat/4*4 := by
  have := a.isLt
  exact Nat.mod_eq_of_lt (by omega)

theorem bytesAt {m : Memory} {a : Word} {i : Nat} (aligned : a.toNat % 4 = 0)
    (valid : i < 4) :
    read m (a + BitVec.ofNat 64 i) = lane (m a) i := by
  let b := a + BitVec.ofNat 64 i
  have n : b.toNat = a.toNat+i := by
    unfold b
    rw [BitVec.toNat_add,BitVec.toNat_ofNat,
        Nat.mod_eq_of_lt (show i < 2^64 by omega),Nat.mod_eq_of_lt (by omega)]
  have eq : base b = a := by
    apply BitVec.eq_of_toNat_eq
    rw [address,n]
    omega
  change lane (m (base b)) (b.toNat%4) = _
  rw [eq,show b.toNat%4=i by omega]

-- Separate an entire live interval from one four-byte write.
def Apart (a : Word) (n : Nat) (w : Word) :=
  n = 0 ∨ a.toNat + n ≤ w.toNat ∨ w.toNat + 4 ≤ a.toNat

def Same (m m' : Memory) (a : Word) (n : Nat) :=
  ∀ b : Word, a.toNat ≤ b.toNat → b.toNat < a.toNat+n → read m' b = read m b

-- A footprint can have holes. No bound on the size of the surrounding
-- stack frame is needed. Interpret all accesses at aligned cell starts.
theorem frame {m m' : Memory} {a : Word} {n : Nat} {cells : Word → Prop}
    (outside : ∀ b, ¬cells b → m' b = m b) (apart : ∀ b, cells b → Apart a n b) :
    Same m m' a n := by
  intro b lo hi
  have miss : ¬cells (base b) := by
    intro hit
    have bad := apart _ hit
    unfold Apart at bad
    rw [address] at bad
    omega
  rw [read,outside _ miss]; rfl

theorem Same.view {m m' : Memory} {a : Word} {n : Nat} (same : Same m m' a n)
    {b : Word} {xs : List UInt8} (fit : a.toNat+n < 2^64)
    (lo : a.toNat ≤ b.toNat) (hi : b.toNat+xs.length ≤ a.toNat+n)
    (h : View (read m) b xs) : View (read m') b xs := by
  induction xs generalizing b with
  | nil => trivial
  | cons c cs ih =>
    obtain ⟨head,tail⟩ := h
    simp only [List.length_cons] at hi
    have next : (b+1).toNat = b.toNat+1 := by
      rw [BitVec.toNat_add,show (1 : Word).toNat = 1 by rfl,Nat.mod_eq_of_lt (by omega)]
    exact ⟨(same _ lo (by omega)).trans head,ih (by omega) (by omega) tail⟩

end ByteView
