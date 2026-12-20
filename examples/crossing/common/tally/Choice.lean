-- @ref LLP 0049.017.014#grouped-updates
import Groups
import Slot

namespace Choice
open Route Lap Envelope Rows Groups

-- The consumer needs no extrema below the dispatch threshold.
structure Input (r : Regs) (m : Memory) : Prop where
  ok : Rights r m
  bounds : 64 ≤ (low (r 1)).toNat →
    Part (data m (r 0)) 0 (low (r 1)).toNat (low (r 4)) (low (r 5)) ∧
    low (r 5) < low (r 3)

theorem received {caller m r} (sent : Slot.Transport caller m r) : Input r m := by
  have len : low (r 1) = low (caller 2) := sent.split.size.trans (Calls.low_low _)
  have bins : low (r 3) = low (caller 1 - caller 2) := sent.split.limit.trans (Calls.low_low _)
  have base : r 0 = caller 0 := sent.split.ptr
  refine ⟨sent.rights,?_⟩
  rw [len,bins,base]
  intro count
  obtain ⟨p,hi⟩ := sent.extrema (by rw [BitVec.lt_def];change 63 < _;omega)
  change Part _ _ _ (r 4) (r 5) at p
  rw [(narrow p).1,(narrow p).2]
  exact ⟨p,hi⟩

def compare (r : Regs) := change r 8 (low (r 5-r 4))

def ordinary (a : Image) (r : Regs) (m : Memory) :=
  if low (r 3) = 0 then jump a 100 r m
  else if low (r 1) < 8 then jump a 87 r m else jump a 30 r m

def decision (a : Image) (r : Regs) (m : Memory) :=
  if low (r 1) < 64 then ordinary a r m
  else if low (r 5) < low (r 3) then
    let t := compare r
    if low (r 5) = low (r 4) then jump a 7 t m
    else if low (r 4) < low (r 5) then
      if 3 < low (t 8) then jump a 30 t m else jump a 22 t m
    else jump a 30 t m
  else ordinary a r m

def dispatch (a : Image) := a.block 1 21 [7,22,30,87,100]

def address (r : Regs) := r 2 + low (r 5)*4
def sum (r : Regs) (m : Memory) := low (low (m (address r)) + r 1)
def done (r : Regs) (m : Memory) :=
  change (change (change r 10 (r 1)) 8 (low (m (address r)))) 8 (sum r m)
def output (r : Regs) (m : Memory) := put m (address r) (sum r m)
def effects (r : Regs) (m : Memory) : Log :=
  ⟨output r m,[.write (address r) (sum r m),.read (address r)]⟩

structure Checked (a : Image) : Prop where
  choose : ∀ r m, dispatch a r m = decision a r m
  uniform : ∀ r m, a.block 7 4 [11] r m = Segment.endAt (a.pc 11) (done r m) (effects r m)

def Pending (r : Regs) :=
  64 ≤ (low (r 1)).toNat ∧ low (r 4) < low (r 5) ∧ low (r 5-r 4) ≤ 3

-- The pending destination is explicit. It cannot produce an update
-- proof through any of the other branches.
inductive Selected (a : Image) (r : Regs) (m : Memory) : Prop
  | empty : dispatch a r m = jump a 100 r m → low (r 1) = 0 → Selected a r m
  | small : dispatch a r m = jump a 87 r m → (low (r 1)).toNat < 8 → Selected a r m
  | many {t} : dispatch a r m = jump a 30 t m → Keep r t →
    8 ≤ (low (r 1)).toNat → Selected a r m
  | equal : dispatch a r m = jump a 7 (compare r) m →
    64 ≤ (low (r 1)).toNat → low (r 5) = low (r 4) → Selected a r m
  | pending : dispatch a r m = jump a 22 (compare r) m → Pending r → Selected a r m

theorem kept (r : Regs) : Keep r (compare r) := by
  intro i h
  simp [compare,change,show i ≠ 8 by omega]

theorem select {a r m} (check : Checked a) (input : Input r m) : Selected a r m := by
  have edge := check.choose r m
  unfold decision at edge
  by_cases short : low (r 1) < 64
  · rw [ite_eq_left short,ordinary] at edge
    by_cases empty : low (r 3) = 0
    · rw [ite_eq_left empty] at edge
      apply Selected.empty edge
      apply Classical.byContradiction
      intro pos
      have bad := input.ok.valid 0 (by
        rw [BitVec.lt_def]
        exact Nat.pos_of_ne_zero (fun h => pos (BitVec.eq_of_toNat_eq h)))
      rw [empty] at bad
      exact Nat.not_lt_zero _ bad
    rw [ite_eq_right empty] at edge
    split at edge
    next h => exact .small edge h
    next h => exact .many edge (fun _ _ => rfl) (Nat.le_of_not_lt h)
  · have big : 64 ≤ (low (r 1)).toNat := Nat.le_of_not_lt short
    rw [ite_eq_right short,ite_eq_left (input.bounds big).2] at edge
    dsimp only [compare] at edge
    split at edge
    next same => exact .equal edge big same
    split at edge
    next less =>
      have size : low (change r 8 (low (r 5-r 4)) 8) = low (r 5-r 4) := Calls.low_low _
      rw [size] at edge
      split at edge
      · exact .many edge (kept r) (by omega)
      next h => exact .pending edge ⟨big,less,Nat.le_of_not_lt h⟩
    · exact .many edge (kept r) (by omega)

end Choice

namespace Choice
open Route Lap Envelope Rows Groups Scatter

-- Collapse a whole run of equal destinations into one write.
-- No machine operations, thresholds or physical registers enter this law.
theorem repeatHit {t : Targets} {base : Word} {n : Nat}
    (all : ∀ i, i < n → t i = base) (a : Word) :
    hits t a 0 n = if base = a then n else 0 := by
  suffices ∀ i k, i+k ≤ n → hits t a i k = if base = a then k else 0 from
    this 0 n (by omega)
  intro i k
  induction k generalizing i with
  | zero => intro; simp [hits]
  | succ k ih =>
    intro lt
    rw [hits,all _ (by omega),ih (i+1) (by omega)]
    split <;> rfl

theorem coalesce {t : Targets} {base : Word} {n : Nat}
    (all : ∀ i, i < n → t i = base) (m : Memory) :
    Result t 0 n m (put m base (Scatter.add (m base) n)) := by
  intro a
  rw [repeatHit all]
  by_cases h : base = a
  · subst a
    rw [read_back,ite_eq_left rfl]
  · rw [frame _ _ _ _ (Ne.symm h),ite_eq_right h]
    rfl

theorem uniform {r m} (input : Input r m) (large : 64 ≤ (low (r 1)).toNat)
    (eq : low (r 5) = low (r 4)) :
    Within (r 2) (low (r 3)) (address r) ∧
    Result (projectTargets r m) 0 (low (r 1)).toNat m (output r m) := by
  obtain ⟨part,bound⟩ := input.bounds large
  refine ⟨offset input.ok.bins bound,?_⟩
  have all (i) (lt : i < (low (r 1)).toNat) : projectTargets r m i = address r := by
    obtain ⟨bot,top⟩ := part.between i lt
    rw [Nat.zero_add,←eq] at bot
    rw [Nat.zero_add] at top
    have key : data m (r 0) i = low (r 5) := BitVec.le_antisymm top bot
    exact congrArg (fun x => r 2 + x*4) key
  have total : sum r m = Scatter.add (m (address r)) (low (r 1)).toNat := by
    rw [Scatter.add,ite_eq_right (by omega : (low (r 1)).toNat ≠ 0)]
    rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
    simp [sum,low,BitVec.setWidth_add]
  rw [output,total]
  exact coalesce all m

end Choice
