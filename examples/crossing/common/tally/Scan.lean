-- @ref LLP 0049.017.014#frozen-counter-trial
import Frame
open Route
namespace Scan
open Lap

def key (r : Regs) (m : Memory) (i : Word) := low (m (r 0 + i*4))
def Before (r : Regs) (m : Memory) (j : Word) :=
  ∀ i, i < j → key r m i < low (r 2)

structure First (r : Regs) (m : Memory) (j : Word) : Prop where
  valid : Before r m j
  found : j = low (r 1) ∨ (j < low (r 1) ∧ ¬key r m j < low (r 2))

def law (r : Regs) (m : Memory) : Outcome :=
  let i := low (r 10)
  if i < low (r 1) then
    let w := key r m i
    let t := change r 9 w
    let log : Log := ⟨m,[.read (r 0 + i*4)]⟩
    if w < low (r 2) then .next (change t 10 (low (r 10 + 1))) log
    else .done t (r 30) log
  else .done r (r 30) ⟨m,[]⟩

-- Every lap traverses a real edge to the header or returns through LR.
-- The only allowed memory event is a read inside the key slice.
def Reads (r : Regs) (events : List Event) :=
  events = [] ∨ ∃ a, events = [.read a] ∧ Within (r 0) (low (r 1)) a

inductive Walk (step : Step) (m : Memory) : Regs → Regs → Prop
  | done {r t events} :
    step r m = some (.done t (r 30) ⟨m,events⟩) → Reads r events → Walk step m r t
  | next {r s t events} :
    step r m = some (.next s ⟨m,events⟩) → Reads r events → Walk step m s t → Walk step m r t

def Saved (r t : Regs) := ∀ i, i ≠ 9 → i ≠ 10 → t i = r i

theorem finish {step : Step} (rule : ∀ r m, step r m = some (law r m))
    (r : Regs) (m : Memory) (fit : Fits (r 0) (low (r 1)))
    (le : low (r 10) ≤ low (r 1)) (before : Before r m (low (r 10))) :
    ∃ t, Walk step m r t ∧ Saved r t ∧ First r m (low (t 10)) := by
  by_cases more : low (r 10) < low (r 1)
  · let w := key r m (low (r 10))
    have read : Reads r [.read (r 0 + low (r 10)*4)] := Or.inr ⟨_,rfl,offset fit more⟩
    by_cases good : w < low (r 2)
    · let s := change (change r 9 w) 10 (low (r 10+1))
      have inc : (low (s 10)).toNat = (low (r 10)).toNat + 1 := progress more
      have ext : Before s m (low (s 10)) := by
        intro i lt
        rw [BitVec.lt_def] at lt
        rcases Nat.lt_or_eq_of_le (show i.toNat ≤ (low (r 10)).toNat by omega) with h|h
        · exact before i h
        · rw [BitVec.eq_of_toNat_eq h]
          exact good
      have bound : low (s 10) ≤ low (s 1) := by
        change low (s 10) ≤ low (r 1)
        rw [BitVec.le_def]
        rw [BitVec.lt_def] at more
        omega
      have decr : (low (s 1)).toNat - (low (s 10)).toNat < (low (r 1)).toNat - (low (r 10)).toNat := by
        change (low (r 1)).toNat - (low (s 10)).toNat < _
        rw [BitVec.lt_def] at more
        omega
      obtain ⟨t,path,save,first⟩ := finish rule s m fit bound ext
      refine ⟨t,.next ?_ read path,?_,first.valid,first.found⟩
      · rw [rule,law,ite_eq_left more]
        dsimp only
        rw [ite_eq_left good]
      · intro i a b
        rw [save i a b]
        simp [s,change,a,b]
    · refine ⟨change r 9 w,.done ?_ read,?_,before,.inr ⟨more,good⟩⟩
      · rw [rule,law,ite_eq_left more]
        dsimp only
        rw [ite_eq_right good]
      · intro i a _
        simp [change,a]
  · refine ⟨r,.done ?_ (.inl rfl),fun _ _ _ => rfl,before,.inl ?_⟩
    · rw [rule,law,ite_eq_right more]
    · rw [BitVec.le_def] at le
      rw [BitVec.lt_def] at more
      exact BitVec.eq_of_toNat_eq (by omega)
termination_by (low (r 1)).toNat - (low (r 10)).toNat
decreasing_by exact decr

end Scan

namespace Scan
open Lap

-- Transfer just three live inputs. The caller may reassign every
-- scratch register. Even an empty suffix must have a representable
-- base at this interface.
structure Split (r q : Regs) : Prop where
  ptr : q 0 = r 0
  size : low (q 1) = low (r 1)
  suffix : q 2 = r 0 + low (r 1)*4
  limit : low (q 3) = low (r 2)

def Extent (r : Regs) :=
  (r 0).toNat + (low (r 1)).toNat*4 < 2^64 ∧
  (r 0).toNat + (low (r 1)).toNat*4 + (low (r 2)).toNat*4 ≤ 2^64

theorem transfer {r q : Regs} {m : Memory} (extent : Extent r)
    (all : Before r m (low (r 1))) (split : Split r q) : Rights q m := by
  obtain ⟨a,b,c,d⟩ := split
  have size : (q 2).toNat = (r 0).toNat + (low (r 1)).toNat*4 := by
    rw [c, BitVec.toNat_add, BitVec.toNat_mul]
    change (_ + _ * 4 % 2^64) % 2^64 = _
    have lt := extent.1
    rw [Nat.mod_eq_of_lt (show (low (r 1)).toNat*4 < 2^64 by omega), Nat.mod_eq_of_lt lt]
  constructor
  · rw [a,b]
    exact Nat.le_of_lt extent.1
  · unfold Fits
    rw [size,d]
    exact extent.2
  · rw [a,b,size]
    exact Nat.le_refl _
  · rw [a,b,d]
    exact all

def Handoff (v u : Step) (r : Regs) (m : Memory) :=
  ∃ t, Walk v m (change r 10 0) t ∧ Saved r t ∧ First r m (low (t 10)) ∧
    (low (t 10) = low (r 1) → ∀ q, Split r q →
      ∃ final, Completed u (change q 10 0) m (low (q 1)).toNat final)

theorem bridge {v u : Step} (vrule : ∀ r m, v r m = some (law r m))
    (urule : ∀ r m, u r m = some (Lap.law r m))
    (r : Regs) (m : Memory) (extent : Extent r) : Handoff v u r m := by
  have fit : Fits (r 0) (low (r 1)) := Nat.le_of_lt extent.1
  have start : Before r m 0 := by
    intro i h
    rw [BitVec.lt_def] at h
    exact False.elim (Nat.not_lt_zero i.toNat h)
  obtain ⟨t,path,saved,first⟩ := finish vrule (change r 10 0) m fit
    (Nat.zero_le _) start
  refine ⟨t,path,?_,⟨first.valid,first.found⟩,?_⟩
  · intro i a b
    rw [saved i a b]
    simp [change,b]
  · intro done q same
    have all : Before r m (low (t 10)) := first.valid
    rw [done] at all
    have ok := transfer extent all same
    exact Lap.finish urule (change q 10 0) m (stable ok 10 0 (by decide))

end Scan

namespace Scan
open Lap

-- Allow other storage to change between producer and consumer, e.g.
-- during the grouped part of the scatter. A weaker bound on the keys
-- cannot justify using extrema computed on an earlier snapshot.
def SameKeys (r : Regs) (m after : Memory) :=
  ∀ i, i < low (r 1) → key r after i = key r m i

theorem across {r q : Regs} {m after : Memory} (extent : Extent r)
    (all : Before r m (low (r 1))) (same : SameKeys r m after)
    (split : Split r q) : Rights q after := by
  apply transfer extent _ split
  intro i hi
  rw [same i hi]
  exact all i hi

-- Counterexample to transporting an extremum by range alone.
private def sample : Regs := fun i => if i == 1 then 64 else if i == 2 then 2 else 0
example : Before sample (fun _ => 0) 64 ∧ Before sample (put (fun _ => 0) 0 1) 64 ∧
    ¬ SameKeys sample (fun _ => 0) (put (fun _ => 0) 0 1) := by
  refine ⟨fun _ _ => ?_,fun i _ => ?_,?_⟩
  · exact (by decide : low 0 < low 2)
  · unfold key put
    split
    · exact (by decide : low 1 < low 2)
    · exact (by decide : low 0 < low 2)
  · intro h
    exact (by decide : key sample (put (fun _ => 0) 0 1) 0 ≠ key sample (fun _ => 0) 0)
      (h 0 (by decide))

end Scan
