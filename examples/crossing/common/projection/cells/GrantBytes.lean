-- @ref LLP 0049.017.014#chunk-contracts
import Roll

namespace Staging
open Octets Route
set_option maxHeartbeats 1400000

-- Images in the host's address space. A destination can include
-- a tail shorter than one u32. It must still survive publication.
def holds (m : Mem) (p : Word) (b : ByteArray) :=
  ∀ (i : Nat) (h : i < b.size), m (p.toNat+i) = b[i]

def bytes (m : Mem) (p : Word) (n : Nat) : ByteArray :=
  ⟨Array.ofFn fun i : Fin n => m (p.toNat+i)⟩

theorem recover {m p b} (h : holds m p b) : bytes m p b.size = b := by
  apply ByteArray.ext
  apply Array.ext
  · simp only [bytes,Array.size_ofFn]; rfl
  intro i _ hi
  simp only [bytes,Array.getElem_ofFn]
  exact h i hi

structure Storage (s : State) (v : View) (src old : ByteArray) : Prop where
  source : holds v.mem (s.r 0) src
  dest : holds v.mem (s.r 2) old
  width : src.size = 4 * count (s.r 1)
  limit : 4 * count (s.r 3) ≤ old.size
  room : (s.r 0).toNat + src.size < 2^64
  space : (s.r 2).toNat + old.size < 2^64
  reply : (s.r 4).toNat + 8 < 2^64
  split : Apart (s.r 0).toNat src.size (s.r 2).toNat old.size
  keepSrc : Apart (s.r 0).toNat src.size (s.r 4).toNat 8
  keepDst : Apart (s.r 2).toNat old.size (s.r 4).toNat 8
  aligned : (s.r 0).toNat % 8 = 0 ∧ (s.r 2).toNat % 8 = 0 ∧ (s.r 4).toNat % 8 = 0

structure Grant (s : State) (v : View) (src old : ByteArray) : Prop
    extends Storage s v src old where
  length : accepts s

variable {s : State} {v : View} {src old : ByteArray}

theorem Grant.span (g : Grant s v src old) : src.size = 8*(count (s.r 1)/2) ∧
    src.size ≤ old.size := by
  have := g.width
  have := g.limit
  have := g.length
  unfold accepts at *
  omega

def output (a : Image) (s : State) (v : View) := write (s.r 4) 1 (prepared a s v)

theorem effect (a : Image) (g : Grant s v src old) (i : Nat)
    (away : i < (s.r 4).toNat ∨ (s.r 4).toNat+8 ≤ i) :
    (output a s v).mem i =
      if (s.r 2).toNat ≤ i ∧ i < (s.r 2).toNat + src.size then
        v.mem ((s.r 0).toNat + (i-(s.r 2).toNat)) else v.mem i := by
  obtain ⟨n,le⟩ := g.span
  have room := g.room
  have space := g.space
  have gap := g.split
  unfold Apart at gap
  rw [output,write]
  dsimp only
  rw [left _ _ _ (Nat.le_of_lt g.reply) away,prepared,n]
  exact transport a.pair _ _ _ _ (by omega) (by omega) (by unfold Apart; omega) _

def install (src old : ByteArray) := src ++ old.extract src.size old.size

theorem size (g : Grant s v src old) : (install src old).size = old.size := by
  have := g.span.2
  simp [install,ByteArray.size_extract]
  omega

theorem copiedBytes (a : Image) (g : Grant s v src old) :
    bytes (output a s v).mem (s.r 2) old.size = install src old := by
  rw [← size g]
  apply recover
  intro i hi
  have eq := size g
  have gap := g.keepDst
  unfold Apart at gap
  rw [effect a g _ (by omega)]
  unfold install at *
  split
  · rw [ByteArray.getElem_append_left (by omega),Nat.add_sub_cancel_left]
    exact g.source i _
  rw [ByteArray.getElem_append_right (by omega),ByteArray.getElem_extract]
  simp only [Nat.add_sub_of_le (show src.size ≤ i by omega)]
  exact g.dest i _

def permits (base n dest answer : Nat) : Cell → Prop
  | .read p => p%4 = 0 ∧ base ≤ p ∧ p+4 ≤ base+n
  | .write p => p%4 = 0 ∧ ((dest ≤ p ∧ p+4 ≤ dest+n) ∨ (answer ≤ p ∧ p+4 ≤ answer+8))
  | .read8 p => p%8 = 0 ∧ base ≤ p ∧ p+8 ≤ base+n
  | .write8 p => p%8 = 0 ∧ ((dest ≤ p ∧ p+8 ≤ dest+n) ∨ (answer ≤ p ∧ p+8 ≤ answer+8))

theorem bounded (pair : Bool) (n : Nat) (a b : Word) (v : View) (answer : Nat)
    (read : a.toNat%8 = 0) (write : b.toNat%8 = 0)
    (src : a.toNat+8*n < 2^64) (dst : b.toNat+8*n < 2^64) :
    ∃ events, (move pair n a b v).cells = events ++ v.cells ∧
      ∀ e ∈ events, permits a.toNat (8*n) b.toNat answer e := by
  induction n generalizing a b v with
  | zero => exact ⟨[],rfl,by simp⟩
  | succ n ih =>
    have hs := apartStep _ _ src
    have hd := apartStep _ _ dst
    have s4 : (a+4).toNat = a.toNat+4 := plus _ 4 (by omega)
    have d4 : (b+4).toNat = b.toNat+4 := plus _ 4 (by omega)
    obtain ⟨es,eq,ok⟩ := ih (a+8) (b+8) (copy pair a b v)
      (by omega) (by omega) (by omega) (by omega)
    refine ⟨es ++ chunk pair a b [],?_,?_⟩
    · rw [move,eq,List.append_assoc]; cases pair <;> rfl
    intro e mem
    rcases List.mem_append.mp mem with left | right
    · have h := ok e left
      cases e <;> simp only [permits] at h ⊢ <;> omega
    cases pair
    · simp [chunk] at right
      rcases right with rfl|rfl <;> simp only [permits] <;> omega
    simp [chunk,sent,seen] at right
    rcases right with rfl|rfl|rfl|rfl <;> simp only [permits] <;> omega

def Limits (s : State) (v w : View) (n : Nat) :=
  ∃ events, w.cells = events ++ v.cells ∧
    ∀ e ∈ events, permits (s.r 0).toNat n (s.r 2).toNat (s.r 4).toNat e

theorem lawful (a : Image) (g : Grant s v src old) : Limits s v (output a s v) src.size := by
  have h := g.span
  have := g.space
  have := g.room
  obtain ⟨es,eq,ok⟩ := bounded a.pair (count (s.r 1)/2) (s.r 0) (s.r 2) v (s.r 4).toNat
    g.aligned.1 g.aligned.2.1 (by omega) (by omega)
  refine ⟨.write8 (s.r 4).toNat :: es,?_,?_⟩
  · simp only [output,write,prepared,eq,List.cons_append]
  intro e he
  rw [h.1]
  rcases List.mem_cons.mp he with rfl|mem
  · exact ⟨g.aligned.2.2,Or.inr ⟨Nat.le_refl _,Nat.le_refl _⟩⟩
  exact ok e mem

-- The result slot is separate from both views. Read the bytes back.
theorem answer (w : View) (x : Word) (p : (s.r 4).toNat+8 < 2^64) :
    get8 (write (s.r 4) x w).mem (s.r 4) = x := by
  have e : (s.r 4+4).toNat = (s.r 4).toNat+4 := plus _ 4 (by omega)
  simp only [write,get8,get4,put8,put4,e]
  simp
  split
  · omega
  bv_decide

def Delivered (a : Image) (s : State) (v : View) (n : Nat) (old : ByteArray)
    (w : View) (dst : ByteArray) :=
  (∀ k, ∃ t, run a 0 (budget s k) s v = some (t,s.r 30,w) ∧ t.r 0 = 0 ∧ keeps a s t) ∧
    Limits s v w n ∧ get8 w.mem (s.r 4) = 1 ∧
    bytes w.mem (s.r 2) old.size = dst ∧
    ∀ i, (i < (s.r 2).toNat ∨ (s.r 2).toNat+n ≤ i) →
      (i < (s.r 4).toNat ∨ (s.r 4).toNat+8 ≤ i) → w.mem i = v.mem i

theorem delivered {a} (law : Laws a) (g : Grant s v src old) :
    Delivered a s v src.size old (output a s v) (install src old) := by
  refine ⟨?_,lawful a g,answer _ _ g.reply,copiedBytes a g,?_⟩
  · intro k
    have run := full law s v k
    rw [ite_eq_left (show count (s.r 1) ≤ _ ∧ _ from g.length)] at run
    exact run
  intro i outside away
  rw [effect a g i away,ite_eq_right (by omega)]

end Staging
