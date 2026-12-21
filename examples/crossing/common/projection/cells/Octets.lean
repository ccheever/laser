-- @ref LLP 0049.017.014#chunk-contracts
import Route
import Std

-- One underlying byte function. Overlapping writes to different
-- widths are observable. Events give byte length and address.
namespace Octets
open Route
set_option maxRecDepth 12000
set_option maxHeartbeats 1000000

abbrev Mem := Nat → UInt8

def get4 (m : Mem) (a : Nat) : BitVec 32 :=
  (m (a+3)).toBitVec ++ (m (a+2)).toBitVec ++ (m (a+1)).toBitVec ++ (m a).toBitVec

def get8 (m : Mem) (a : Word) : Word :=
  get4 m (a+4).toNat ++ get4 m a.toNat

def put4 (m : Mem) (a : Nat) (x : BitVec 32) (i : Nat) :=
  if a ≤ i ∧ i < a+4 then UInt8.ofBitVec (x.extractLsb' (8*(i-a)) 8) else m i

def put8 (m : Mem) (a v : Word) :=
  put4 (put4 m a.toNat (v.setWidth 32)) (a+4).toNat (v.extractLsb' 32 32)

theorem splitCopy (m : Mem) (s d : Word) :
    put8 m d (get8 m s) =
      put4 (put4 m d.toNat (get4 m s.toNat)) (d+4).toNat (get4 m (s+4).toNat) := by
  have eq (x y : BitVec 32) :
      ((x++y).setWidth 32, (x++y).extractLsb' 32 32) = (y,x) := by bv_decide
  obtain ⟨x,y⟩ := Prod.mk.inj (eq (get4 m (s+4).toNat) (get4 m s.toNat))
  rw [put8,get8,x,y]

theorem part (m : Mem) (s a i : Nat) :
    put4 m a (get4 m s) i =
      if a ≤ i ∧ i < a+4 then m (s+(i-a)) else m i := by
  rw [put4]
  split
  · have h : i-a = 0 ∨ i-a = 1 ∨ i-a = 2 ∨ i-a = 3 := by omega
    rcases h with h|h|h|h <;> rw [h] <;> apply UInt8.toBitVec_inj.mp <;>
      simp only [get4,Nat.add_zero] <;> bv_decide
  rfl

theorem plus (p : Word) (i : Nat) (ok : p.toNat+i < 2^64) :
    (p+BitVec.ofNat 64 i).toNat = p.toNat+i := by
  rw [BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show i < 2^64 by omega),
    Nat.mod_eq_of_lt ok]

def copied (m : Mem) (s d : Word) := put8 m d (get8 m s)

theorem patch (m : Mem) (s d : Word) (a : s.toNat+8 ≤ 2^64)
    (b : d.toNat+8 ≤ 2^64) (i : Nat) :
    copied m s d i =
      if d.toNat ≤ i ∧ i < d.toNat+8 then m (s.toNat+(i-d.toNat)) else m i := by
  have hs : (s+4).toNat = s.toNat+4 := plus s 4 (by omega)
  have hd : (d+4).toNat = d.toNat+4 := plus d 4 (by omega)
  rw [copied,splitCopy,hs,hd,put4]
  split
  · rename_i h
    rw [ite_eq_left (by omega)]
    have p := part m (s.toNat+4) (d.toNat+4) i
    rw [put4,ite_eq_left h,ite_eq_left h] at p
    rw [p,show s.toNat+4+(i-(d.toNat+4)) = s.toNat+(i-d.toNat) by omega]
  rw [part]
  split <;> split <;> first | rfl | omega

-- The trace distinguishes a wide load from two separately
-- addressed words, even when their resulting bytes coincide.
inductive Cell
  | read (p : Nat)
  | write (p : Nat)
  | read8 (p : Nat)
  | write8 (p : Nat)
  deriving DecidableEq

structure View where
  mem : Mem
  cells : List Cell := []

def seen (a : Word) (xs : List Cell) :=
  Cell.read (a+4).toNat :: Cell.read a.toNat :: xs
def sent (a : Word) (xs : List Cell) :=
  Cell.write (a+4).toNat :: Cell.write a.toNat :: xs

def chunk (pair : Bool) (s d : Word) (xs : List Cell) :=
  if pair then sent d (seen s xs) else .write8 d.toNat :: .read8 s.toNat :: xs

def copy (pair : Bool) (s d : Word) (v : View) : View :=
  ⟨copied v.mem s d,chunk pair s d v.cells⟩

def write (a value : Word) (v : View) : View :=
  ⟨put8 v.mem a value,.write8 a.toNat :: v.cells⟩

abbrev Out := State × Word × View

def watch : Policy View Out where
  fetch := extended
  call _ _ _ _ := none
  load a v := some ((get4 v.mem a.toNat).setWidth 64,⟨v.mem,.read a.toNat :: v.cells⟩)
  store a w v := some ⟨put4 v.mem a.toNat (w.setWidth 32),.write a.toNat :: v.cells⟩
  load64 a v := some (get8 v.mem a,⟨v.mem,.read8 a.toNat :: v.cells⟩)
  store64 a w v := some (write a w v)
  done s v lr := some (s,lr,v)

-- A successful iteration extends the ordered footprint by reads
-- and writes. Earlier iterations are preserved verbatim.
def move (pair : Bool) : Nat → Word → Word → View → View
  | 0, _, _, v => v
  | n+1, s, d, v => move pair n (s+8) (d+8) (copy pair s d v)

theorem left (m : Mem) (d x : Word) (ok : d.toNat+8 ≤ 2^64) {j : Nat}
    (out : j < d.toNat ∨ d.toNat+8 ≤ j) : put8 m d x j = m j := by
  have hd : (d+4).toNat = d.toNat+4 := plus d 4 (by omega)
  simp only [put8,hd,put4]
  split <;> first | omega | (split <;> first | omega | rfl)

theorem apartStep (a : Word) (n : Nat) (size : a.toNat+8*(n+1) < 2^64) :
    (a+8).toNat = a.toNat+8 := plus a 8 (by omega)

def Apart (a n b k : Nat) := a+n ≤ b ∨ b+k ≤ a

-- Preserve every other byte. A disjoint read is independent of all
-- previous stores, including high halves of the same iteration.
theorem transport (pair : Bool) (n : Nat) (s d : Word) (v : View)
    (src : s.toNat+8*n < 2^64) (dst : d.toNat+8*n < 2^64)
    (gap : Apart s.toNat (8*n) d.toNat (8*n)) (i : Nat) :
    (move pair n s d v).mem i = if d.toNat ≤ i ∧ i < d.toNat+8*n
      then v.mem (s.toNat+(i-d.toNat)) else v.mem i := by
  unfold Apart at gap
  induction n generalizing s d v with
  | zero => simp [move]; intros; omega
  | succ n ih =>
    have hs := apartStep _ _ src
    have hd := apartStep _ _ dst
    rw [move,ih _ _ _ (by omega) (by omega) (by omega),hs,hd]
    simp only [copy]
    split
    · rename_i hi
      rw [patch _ _ _ (by omega) (by omega),ite_eq_right (by omega),ite_eq_left (by omega),
        show s.toNat+8+(i-(d.toNat+8)) = s.toNat+(i-d.toNat) by omega]
    rw [patch _ _ _ (by omega) (by omega)]
    split <;> split <;> first | omega | rfl

end Octets
