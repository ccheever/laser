-- @ref LLP 0049.017.014#grouped-updates
import Segment
import Batch

namespace Rows
open Route Lap Envelope Scatter

-- PCs for all cuts are derived from a single linked word list.
structure Image where
  base : Nat
  words : List Nat

def Image.pc (a : Image) (i : Nat) := a.base + 4*i

def Image.code (a : Image) (start count : Nat) : Code :=
  ((a.words.drop start).take count).zipIdx start |>.map fun (w,i) => (a.pc i,w)

def Image.block (a : Image) (start count : Nat) (stops : List Nat) : Step :=
  fun r m => execute (a.code start count) (observe (stops.map a.pc))
    (count+1) (a.pc start) {r := r} ⟨m,[]⟩

def chunk (i : Nat) := 35+6*i

def cells (a : Image) : Segment.Plan where
  width := 8
  pc j := a.pc (chunk j)
  step j := a.block (chunk j) 6 [chunk (j+1)]
  ready off r := r 9 = addr (r 0) off + 16
  frame r t := ∀ i, i ≠ 11 → i ≠ 12 → t i = r i

-- Displacement is represented as a wrapping byte offset. The proof
-- below establishes a natural in-range resulting address.
def effective (r : Regs) (j : Nat) := r 9 + BitVec.ofNat 64 (2^64-16+4*j)

def raw (a : Image) (j : Nat) (r : Regs) (m : Memory) :=
  let key := low (m (effective r j))
  let used := if low key < low (r 3) then low key else 0
  let b := r 2 + low used*4
  let v := low (low (m b)+1)
  let t := change (change (change (change r 11 key) 11 used) 12 (low (m b))) 12 v
  Segment.endAt (a.pc (chunk (j+1))) t ⟨put m b (low v),[.write b (low v),.read b,.read (effective r j)]⟩

def Checked (a : Image) :=
  ∀ (j : Fin 8) r m, (cells a).step j.val r m = raw a j.val r m

theorem location {a : Image} {r j off} (ready : (cells a).ready off r) :
    effective r j = addr (r 0) (off+j) := by
  change r 9 = addr (r 0) off + 16 at ready
  rw [effective,ready,←plus]
  rw [BitVec.ofNat_add,BitVec.ofNat_mul,BitVec.mul_comm (BitVec.ofNat 64 4),
      ←BitVec.add_assoc,BitVec.add_assoc (addr (r 0) off)]
  change addr (r 0) off + 0#64 + _ = _
  rw [BitVec.add_zero]
  rfl

theorem rules {a : Image} (checked : Checked a) : Segment.Rules (cells a) := by
  refine ⟨fun _ _ _ _ => rfl,?_,?_⟩
  · intro r t u first last i left right
    exact (last i left right).trans (first i left right)
  intro off j r m h ready ok lt
  have valid : data m (r 0) (off+j) < low (r 3) := by
    apply ok.valid
    rw [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (Nat.lt_trans lt (low (r 1)).isLt)]
    exact lt
  let key := data m (r 0) (off+j)
  let b := r 2 + key*4
  let t := change (change r 11 key) 12 (low (low (m b)+1))
  have saved (i : Nat) (left : i ≠ 11) (right : i ≠ 12) : t i = r i := by
    simp [t,change,left,right]
  refine ⟨t,?_,?_,fun i bound => saved i (by omega) (by omega),saved⟩
  · have step : (cells a).step j r m = raw a j r m := checked ⟨j,h⟩ _ _
    rw [step,raw,location ready]
    unfold data at valid
    simp only [Calls.low_low,ite_eq_left valid,change_twice]
    rfl
  · change t 9 = addr (t 0) off + 16
    rw [saved 9 (by decide) (by decide),saved 0 (by decide) (by decide)]
    exact ready

end Rows
