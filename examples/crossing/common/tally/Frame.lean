-- @ref LLP 0049.017.014#frozen-counter-trial
import Lap
open Route
namespace Lap

def Within (base count addr : Word) : Prop :=
  base.toNat ≤ addr.toNat ∧ addr.toNat + 4 ≤ base.toNat + count.toNat * 4

def Fits (base count : Word) : Prop := base.toNat + count.toNat * 4 ≤ 2^64

theorem offset {a n i : Word} (fit : Fits a n) (lt : i < n) :
    Within a n (a+i*4) := by
  unfold Fits at fit
  rw [BitVec.lt_def] at lt
  unfold Within
  rw [BitVec.toNat_add, BitVec.toNat_mul]
  change a.toNat ≤ (a.toNat + i.toNat*4 % 2^64) % 2^64 ∧
    (a.toNat + i.toNat*4 % 2^64) % 2^64 + 4 ≤ a.toNat + n.toNat * 4
  rw [Nat.mod_eq_of_lt (show i.toNat*4 < 2^64 by omega),
      Nat.mod_eq_of_lt (show a.toNat+i.toNat*4 < 2^64 by omega)]
  omega

structure Rights (r : Regs) (m : Memory) : Prop where
  keys : Fits (r 0) (low (r 1))
  bins : Fits (r 2) (low (r 3))
  split : (r 0).toNat + (low (r 1)).toNat*4 ≤ (r 2).toNat
  valid : ∀ i, i < low (r 1) → low (m (r 0 + i*4)) < low (r 3)

theorem preserve {r : Regs} {m : Memory} (ok : Rights r m)
    (more : low (r 10) < low (r 1)) :
    let addr := r 0 + low (r 10)*4
    let bin := r 2 + low (m addr)*4
    Within (r 0) (low (r 1)) addr ∧ Within (r 2) (low (r 3)) bin ∧
    ∀ value, Rights r (put m bin value) := by
  have k := offset ok.keys more
  have b := offset ok.bins (ok.valid _ more)
  refine ⟨k,b,fun value => ⟨ok.keys,ok.bins,ok.split,?_⟩⟩
  intro i hi
  rw [frame]
  · exact ok.valid _ hi
  · have inside := offset ok.keys hi
    have split := ok.split
    unfold Within at b inside
    intro eq
    rw [eq] at inside
    omega

theorem progress {k i : Word} (h : low i < low k) :
    (low (low (i+1))).toNat = (low i).toNat + 1 := by
  rw [Calls.low_low]
  rw [BitVec.lt_def] at h
  simp [low,BitVec.toNat_add] at *
  omega

theorem stable {m : Memory} {r : Regs} (ok : Rights r m) (d : Nat) (w : Word)
    (away : 3 < d) : Rights (change r d w) m := by
  have a : 0 ≠ d := by omega
  have b : 1 ≠ d := by omega
  have c : 2 ≠ d := by omega
  have e : 3 ≠ d := by omega
  constructor <;> simp [change,a,b,c,e] <;>
    first | exact ok.keys | exact ok.bins | exact ok.split | exact ok.valid

-- A single transaction with a common meaning across two unrelated
-- register schedules. This includes the order and cost of the reads.
def effect (r : Regs) (m : Memory) : Log :=
  let addr := r 0 + low (r 10)*4
  let bin := r 2 + low (m addr)*4
  let v := low (low (m bin)+1)
  ⟨put m bin v,[.write bin v,.read bin,.read addr]⟩

theorem effect_rights {r : Regs} {m : Memory} (ok : Rights r m)
    (more : low (r 10) < low (r 1)) :
    Rights r (effect r m).mem := (preserve ok more).2.2 _

-- The K entry uses x9 as index. This cut is after its tail setup.
def project (r : Regs) := change r 10 (r 9)

def tailPolicy (pc : Nat) : Policy Log Outcome :=
  { tracing pc false with
    exits := [pc,pc+36]
    done := fun _ _ _ => none
    obs := fun s l a => match a with
      | .exit dst => some (.done s.r (BitVec.ofNat 64 dst) l)
      | _ => none }

def tailResult (pc : Nat) (r : Regs) (m : Memory) : Outcome :=
  let addr := r 0 + r 9*4
  let key := low (m addr)
  let bin := r 2 + key*4
  let v := low (low (m bin)+1)
  let t := change (change (change r 10 key) 11 v) 9 (r 9+1)
  .done t (BitVec.ofNat 64 (if r 9+1 < r 8 then pc else pc+36)) (effect (project r) m)

-- The same interval argument which gives permission to store makes the
-- private selection in the K loop the identity for every valid key.
theorem selected {r : Regs} {m : Memory} (ok : Rights (project r) m)
    (more : r 9 < low (r 1)) :
    low (m (r 0 + r 9*4)) < low (r 3) := by
  have h := ok.valid (r 9) more
  exact h

abbrev Step := Regs → Memory → Option Outcome

-- Every nonterminal transition is the exact authorized transaction.
-- No uncharged steps, failure exits or implicit accesses in this model.
inductive Completed (step : Step) : Regs → Memory → Nat → Memory → Prop
  | done {r m} :
    step r m = some (.done (change r 10 (low (r 1))) (r 30) ⟨m,[]⟩) →
    Completed step r m 0 m
  | next {r m t n final} :
    step r m = some (.next t (effect r m)) →
    Within (r 0) (low (r 1)) (r 0 + low (r 10)*4) →
    Within (r 2) (low (r 3)) (r 2 + low (m (r 0 + low (r 10)*4))*4) →
    Completed step t (effect r m).mem n final →
    Completed step r m (n+1) final

theorem finish {step : Step}
    (rule : ∀ r m, step r m = some (law r m))
    (r : Regs) (m : Memory) (ok : Rights r m) :
    ∃ final, Completed step r m ((low (r 1)).toNat - (low (r 10)).toNat) final := by
  by_cases more : low (r 10) < low (r 1)
  · let key := low (m (r 0 + low (r 10)*4))
    let v := low (low (m (r 2 + key*4))+1)
    let t := change (change (change r 8 key) 9 v) 10 (low (r 10 + 1))
    have rights : Rights t (effect r m).mem :=
      stable (stable (stable (effect_rights ok more) 8 key (by decide)) 9 v (by decide))
        10 _ (by decide)
    have decr : (low (t 1)).toNat - (low (t 10)).toNat + 1 =
        (low (r 1)).toNat - (low (r 10)).toNat := by
      change (low (r 1)).toNat - (low (low (r 10 + 1))).toNat + 1 = _
      rw [progress more]
      rw [BitVec.lt_def] at more
      omega
    obtain ⟨final,path⟩ := finish rule t (effect r m).mem rights
    rw [← decr]
    refine ⟨final, .next ?_ (preserve ok more).1 (preserve ok more).2.1 path⟩
    rw [rule,law,ite_eq_left more]
    rfl
  · rw [show (low (r 1)).toNat - (low (r 10)).toNat = 0 by
           rw [BitVec.lt_def] at more
           omega]
    exact ⟨_, .done (by rw [rule,law,ite_eq_right more])⟩
termination_by (low (r 1)).toNat - (low (r 10)).toNat
decreasing_by exact Nat.lt_of_succ_le (Nat.le_of_eq decr)

#print axioms finish
#print axioms preserve
end Lap

namespace Lap
open Route

-- Thread the actual final registers back to the caller. A successful
-- transition trace alone is insufficient for resuming a saved link.
inductive Returns (step : Step) : Regs → Memory → Memory → Regs → Prop
  | done {r t m} :
    step r m = some (.done t (r 30) ⟨m,[]⟩) → Returns step r m m t
  | next {r s m final t} :
    step r m = some (.next s (effect r m)) →
    Returns step s (effect r m).mem final t → Returns step r m final t

def Preserves (r t : Regs) :=
  ∀ i, i ≠ 8 → i ≠ 9 → i ≠ 10 → t i = r i

theorem returns {step : Step} (rule : ∀ r m, step r m = some (law r m))
    {r m n final} (path : Completed step r m n final) :
    ∃ t, Returns step r m final t ∧ Preserves r t := by
  induction path with
  | done endStep =>
    refine ⟨_,.done endStep,?_⟩
    intro i _ _ a
    simp [change,a]
  | next one _ _ _ rest =>
    obtain ⟨t,path,saved⟩ := rest
    refine ⟨t,.next one path,?_⟩
    intro i a b c
    rw [saved i a b c]
    rw [rule,law] at one
    split at one
    · unfold update at one
      cases one
      simp [change,a,b,c]
    · cases one
end Lap
