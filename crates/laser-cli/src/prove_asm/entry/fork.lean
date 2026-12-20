-- @ref LLP 0049.017.013.007#obligations-at-a-join
namespace Batch
open Local Local.Final Group

-- A path retains its own expressions for all stores, even if two
-- incoming files agree on every physical register.
structure Stored where
  edits : List ((Nat × Nat) × E)

def Stored.read (s : Stored) : Window := fun b j =>
  (s.edits.lookup (b,j)).getD (fresh b j)

inductive Exit where
  | send (pc width : Nat) (cells : Stored) (args : List E)
  | finish (width : Nat) (cells : Stored) (result : E)

inductive Flow where
  | stop (e : Exit)
  | requireSpan (k : Nat) (body : Flow)
  | bit (pc : Nat) (x : E) (k : Nat) (clear set : Flow)
  | branch (x : E) (k : Nat) (yes no : Flow)

def Flow.pick (a m : Inputs) (n : Nat) : Flow → Option Exit
  | .stop e => some e
  | .requireSpan k body => if k ≤ n then body.pick a m n else none
  | .bit _ x k clear set =>
    if (x.eval a m).toNat % (2*k) < k then clear.pick a m n else set.pick a m n
  | .branch x k y z =>
    if (x.eval a m).toNat < k then y.pick a m n else z.pick a m n

-- Only a known count narrows the interval. For SUB followed by a
-- test, the unsigned subtraction has to be exact *before* that test.
def threshold (lo k : Nat) : E → Option Nat
  | .arg 1 => some k
  | .calc .minus (.arg 1) (.lit d) => if d ≤ lo then some (d+k) else none
  | _ => none

theorem threshold_ok {lo k n v : Nat} {x : E} (a m : Inputs)
    (cnt : a 1 = BitVec.ofNat 32 n) (fits : n < 2^32) (lower : lo ≤ n)
    (h : threshold lo k x = some v) : ((x.eval a m).toNat < k ↔ n < v) := by
  unfold threshold at h
  split at h
  · simp only [Option.some.injEq] at h
    simp [E.eval,cnt,BitVec.toNat_ofNat,Nat.mod_eq_of_lt fits,h]
  · rename_i d
    split at h <;> simp only [Option.some.injEq,reduceCtorEq] at h
    simp only [E.eval,operate,cnt]
    change down n d < k ↔ n < v
    rw [decrement (k := d) (by omega) fits]
    omega
  · contradiction

abbrev Predicate := Nat → Nat → Exit → Bool

def Flow.check (p : Predicate) (lo hi : Nat) : Flow → Bool
  | .stop e => p lo hi e
  | .requireSpan k body => decide (k ≤ lo) && body.check p lo hi
  -- @ref LLP 0049.017.013.012#control-flow
  -- A bit is a threshold only within a single period. The proof
  -- below must use the interval reaching this particular branch.
  | .bit _ x k yes no =>
    match threshold lo (2*k) x, threshold lo k x with
    | some upper, some v => decide (hi ≤ upper) &&
        yes.check p lo (min hi v) && no.check p (max lo v) hi
    | _,_ => false
  | .branch x k yes no =>
    match threshold lo k x with
    | some v => yes.check p lo (min hi v) && no.check p (max lo v) hi
    | none => yes.check p lo hi && no.check p lo hi

theorem selects {p : Predicate} (f : Flow) (a m : Inputs) (n : Nat)
    (cnt : a 1 = BitVec.ofNat 32 n) (fits : n < 2^32) (lo hi : Nat)
    (lower : lo ≤ n) (upper : n < hi) (ok : f.check p lo hi) :
    ∃ e l h, f.pick a m n = some e ∧ l ≤ n ∧ n < h ∧ p l h e := by
  induction f generalizing lo hi with
  | stop e => exact ⟨e,lo,hi,rfl,lower,upper,ok⟩
  | requireSpan k f ih =>
    simp only [Flow.check,Bool.and_eq_true,decide_eq_true_eq] at ok
    rw [Flow.pick,ite_eq_left (Nat.le_trans ok.1 lower)]
    exact ih lo hi lower upper ok.2
  | bit _ x k y z left right =>
    simp only [Flow.check] at ok
    split at ok
    · rename_i limit v ht hv
      simp only [Bool.and_eq_true,decide_eq_true_eq] at ok
      have bound := (threshold_ok a m cnt fits lower ht).mpr (show n < limit by omega)
      simp only [Flow.pick,Nat.mod_eq_of_lt bound,threshold_ok a m cnt fits lower hv]
      split
      · exact left lo (min hi v) lower (by omega) ok.1.2
      · exact right (max lo v) hi (by omega) upper ok.2
    · contradiction
  | branch x k y z left right =>
    rw [Flow.check] at ok
    rw [Flow.pick]
    cases test : threshold lo k x with
    | none =>
      simp only [test,Bool.and_eq_true] at ok
      split
      · exact left lo hi lower upper ok.1
      · exact right lo hi lower upper ok.2
    | some v =>
      simp only [test,Bool.and_eq_true] at ok
      simp only [threshold_ok a m cnt fits lower test]
      split
      · exact left lo (min hi v) lower (by omega) ok.1
      · exact right (max lo v) hi (by omega) upper ok.2

end Batch
