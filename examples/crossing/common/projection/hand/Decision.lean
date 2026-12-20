-- @ref LLP 0049.017.014#chunk-contracts
import Handoff

namespace Binding
open Route Lap Pause Rows Walking Handoff
set_option maxRecDepth 12000
set_option maxHeartbeats 1600000

-- Machine result as returned by MOVK. A rejected request leaves
-- the credit intact. No caller data is used after the eight inputs.
def markTag (t : Nat) (w : Word) :=
  (w &&& ~~~((0xffff : Word) <<< (32 : Nat))) ||| (BitVec.ofNat 64 t <<< (32 : Nat))

def first (r : Regs) :=
  let other := if r 7 < r 6 then r 7 else markTag 4 (r 7 - r 6)
  let fallback := if r 4 = 0 then other
    else if r 7 < r 5 then other else markTag 3 (r 7 - r 5)
  if r 0 < r 1 then
    if r 0 = r 2 then
      if r 7 < r 3 then fallback else markTag 2 (r 7 - r 3)
    else fallback
  else markTag 1 (r 7)

def Answers (s : State) (v : View) (z : Option Result) :=
  ∃ t, z = some (t,s.r 30,v) ∧ t.r = change s.r 0 (first s.r)

def Decides (a : Image) (b : Sites) :=
  ∀ s v n, Answers s v (execute (code a) policy (n+24) b.leaf s v)

def stop (s : State) (v : View) (i j w : Word) :=
  some (({s with flags:=some (i,j),zero:=none,wordFlags:=false} : State).set 0 w,s.r 30,v)

def pack (s : State) (v : View) (i j : Word) (k : Nat) (w : Word) :=
  stop (s.set 0 w) v i j (markTag k w)

def path (s : State) (v : View) :=
  let r := s.r
  let tag := fun i j => stop s v i j
  let send := pack s v
  let other := if r 7 < r 6 then tag (r 6) (r 7) (r 7)
    else send (r 6) (r 7) 4 (r 7-r 6)
  let fallback := if r 4 = 0 then other
    else if r 7 < r 5 then other else send (r 5) (r 7) 3 (r 7-r 5)
  if r 0 < r 1 then
    if r 0 = r 2 then
      if r 7 < r 3 then fallback else send (r 3) (r 7) 2 (r 7-r 3)
    else fallback
  else send (r 0) (r 1) 1 (r 7)

theorem answers (s : State) (v : View) : Answers s v (path s v) := by
  unfold path Answers first
  dsimp only
  (repeat' split) <;> refine ⟨_,rfl,?_⟩ <;>
    funext i <;> by_cases h : i = 0 <;> simp [State.set,change,h]

-- Stage A, expressed over ordinary numbers. The uint32 inputs need
-- not be distinct. The tag is in the high half, balance in the low.
def price (f : Nat → Nat) : Nat × Nat :=
  let funds := f 7
  if f 0 ≥ f 1 then (1,funds)
  else if f 0 = f 2 ∧ f 3 ≤ funds then (2,funds - f 3)
  else if f 4 ≠ 0 ∧ f 5 ≤ funds then (3,funds - f 5)
  else if f 6 ≤ funds then (4,funds - f 6)
  else (0,funds)

def answer (r : Regs) : Nat :=
  let p := price (fun i => (low (r i)).toNat)
  2^32*p.1+p.2

theorem marked (k : Nat) (bound : k < 5) (w : Word) (small : w.toNat < 2^32) :
    (markTag k w).toNat = 2^32*k + w.toNat := by
  have cut : w &&& ~~~((0xffff : Word) <<< (32 : Nat)) = w := by
    have eq : w = low w := BitVec.eq_of_toNat_eq (by rw [Batch.low_nat,Nat.mod_eq_of_lt small])
    rw [eq]
    ext i hi
    by_cases lt : i < 32
    · rw [BitVec.getElem_and,BitVec.getElem_not,BitVec.getElem_shiftLeft]
      simp [lt]
    · simp [low,lt]
  rw [markTag,cut,BitVec.toNat_or,BitVec.toNat_shiftLeft,
      BitVec.toNat_ofNat,Nat.shiftLeft_eq,Nat.mod_eq_of_lt (by omega : k < 2^64),
      Nat.mul_comm, Nat.mod_eq_of_lt (by omega : 2^32*k < 2^64),
      Nat.or_comm,←Nat.two_pow_add_eq_or_of_lt small]

theorem value {r t : Regs} (eq : ∀ i, i < 8 → t i = low (r i)) :
    (first t).toNat = answer r := by
  have funds : (t 7).toNat < 2^32 := by rw [eq 7 (by decide),Batch.low_nat]; omega
  have fits (i) (ok : ¬ t 7 < t i) : (t 7-t i).toNat < 2^32 := by
    rw [BitVec.toNat_sub_of_le (BitVec.not_lt.mp ok)]; omega
  unfold first
  dsimp only
  (repeat' split) <;>
    first | rw [marked _ (by decide) _ (fits _ (by assumption))]
          | rw [marked _ (by decide) _ funds]
          | skip
  all_goals
    try rw [BitVec.toNat_sub_of_le (BitVec.not_lt.mp (by assumption))]
    unfold answer price
    simp only [eq 0 (by decide),eq 1 (by decide),eq 2 (by decide),eq 3 (by decide),
      eq 4 (by decide),eq 5 (by decide),eq 6 (by decide),eq 7 (by decide),
      ←BitVec.toNat_inj,BitVec.lt_def] at *
    have hz : (0 : Word).toNat = 0 := rfl
    (repeat' split) <;> omega

end Binding
