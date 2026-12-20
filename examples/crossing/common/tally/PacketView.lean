-- @ref LLP 0049.017.014#one-memory-at-validation
import Stores
import Boundary

namespace PacketView
open Route Lap Regions Envelope Scatter

-- All observations here refer to the original public packet. In
-- particular, they never refer to registers chosen by an updater.
def target (r : Regs) (m : Memory) (i : Nat) :=
  (r 0 + low (r 2)*4) + data m (r 0) i * 4

def Updated (r : Regs) (m after : Memory) :=
  ∀ a, (packet r).has a →
    after a = Scatter.add (m a) (hits (target r m) a 0 (low (r 2)).toNat)

def Same (r : Regs) (m after : Memory) :=
  ∀ a, (packet r).has a → after a = m a

def Keys (r : Regs) (m after : Memory) :=
  ∀ i, i < (low (r 2)).toNat → data after (r 0) i = data m (r 0) i

theorem keys {r m after} (layout : Layout r) (valid : ¬low (r 1) < low (r 2))
    (same : Same r m after) : Keys r m after := by
  intro i h
  have fit : Fits (r 0) (low (r 1)) := Nat.le_of_lt layout.data
  have index := Nat.lt_of_lt_of_le h (Nat.le_of_not_lt (show ¬ (low (r 1)).toNat <
      (low (r 2)).toNat from valid))
  have inside : (packet r).has (addr (r 0) i) := natural fit index
  rw [data,same _ inside];rfl

theorem callerKeys {r} (layout : Layout r) (valid : ¬low (r 1) < low (r 2)) (m : Memory) :
    Keys r m (Chain.stack r m) :=
  keys layout valid (fun _ h => (Stores.setup layout.frame m).separate layout.localData h)

theorem limit (g : Chain.Program) (r : Regs) :
    low (Chain.entry g r 1 - Chain.entry g r 2) = low (r 1 - r 2) :=
  Slot.sub (Calls.low_low _) rfl

theorem invalid {g r m after w} (same : Keys r m after)
    (bad : Producer.Bad (Chain.entry g r) after w) : Producer.Bad r m w := by
  unfold Producer.Bad at bad
  rw [limit] at bad
  change Short.Failure (data after (r 0)) (low (r 2)).toNat _ _ at bad
  obtain ⟨i,h,before,outside,code⟩ := bad
  rw [same i h] at outside
  refine ⟨i,h,?_,outside,code⟩
  intro j hj
  rw [Nat.zero_add,←same j (Nat.lt_trans hj h)]
  simpa using before j hj

theorem authorized {g r m after} (same : Keys r m after)
    (all : Producer.All (Chain.entry g r) after) : Producer.All r m := by
  unfold Producer.All at all
  rw [limit] at all
  intro i h
  rw [Nat.zero_add,←same i h]
  exact (Nat.zero_add i) ▸ all i h

theorem range {r m after} (same : Keys r m after)
    (span : Chain.Narrow r after) : Chain.Narrow r m := by
  obtain ⟨large,lo,hi,part,lt,small⟩ := span
  refine ⟨large,lo,hi,?_,lt,small⟩
  obtain ⟨j,hj,bot⟩ := part.bottom
  obtain ⟨k,hk,top⟩ := part.top
  refine ⟨?_,⟨j,hj,?_⟩,⟨k,hk,?_⟩⟩
  · intro i h
    simpa only [Nat.zero_add,same i h] using part.between i h
  · simpa only [Nat.zero_add,same j hj] using bot
  · simpa only [Nat.zero_add,same k hk] using top

theorem counted {t u : Targets} {i n : Nat}
    (eq : ∀ j, i ≤ j → j < i+n → t j = u j) (a : Word) :
    hits t a i n = hits u a i n := by
  induction n generalizing i with
  | zero => rfl
  | succ n ih =>
    have tail := ih (i:=i+1) (fun j left right => eq j (by omega) (by omega))
    rw [hits,hits,eq i (by omega) (by omega),tail]

theorem stable {g r q m start final after}
    (layout : Layout r) (valid : ¬low (r 1) < low (r 2))
    (same : Same r m start) (ok : Slot.Transport (Chain.entry g r) start q)
    (result : Result (projectTargets q start) 0 (low (q 1)).toNat start final)
    (ret : Same r final after) : Keys r m after := by
  have ptr : q 0 = r 0 := ok.split.ptr
  have size : low (q 1) = low (r 2) := ok.split.size.trans (Calls.low_low _)
  have unchanged := (retain ok.rights result (Nat.le_refl _)).2.2
  intro j h
  have small := Nat.lt_trans h (low (r 2)).isLt
  have hi : BitVec.ofNat 64 j < low (q 1) := by
    rw [size,BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small]
    exact h
  rw [keys layout valid ret j h,←keys layout valid same j h,←ptr]
  exact unchanged _ hi

theorem update {g r q m start final after}
    (layout : Layout r) (valid : ¬low (r 1) < low (r 2))
    (same : Same r m start) (cut : Scan.Split (Slot.view (Chain.entry g r)) q)
    (result : Result (projectTargets q start) 0 (low (q 1)).toNat start final)
    (ret : Same r final after) : Updated r m after := by
  have ptr : q 0 = r 0 := cut.ptr
  have size : low (q 1) = low (r 2) := cut.size.trans (Calls.low_low _)
  have dest : q 2 = r 0 + low (r 2)*4 := by
    rw [cut.suffix]
    change r 0 + low (low (r 2))*4 = _
    rw [Calls.low_low]
  intro a ha
  rw [ret a ha,result,size,same a ha]
  apply congrArg (Scatter.add (m a))
  apply counted
  intro j _ h
  rw [Nat.zero_add] at h
  rw [projectTargets,ptr,dest,target,←keys layout valid same j h]
  rfl

end PacketView
