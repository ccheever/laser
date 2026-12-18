-- @ref LLP 0049.019.004#carry-a-prefix-through-an-edit
import Image
namespace Laser.Portable

def Outcome.answer : Outcome → Option Nat
  | .value n => some n
  | .wrote _ _ rest => rest.answer
  | _ => none

-- Replay includes intermediate steps on failure. Only a successful
-- return justifies using the resulting memory for a caller.
def Outcome.replay (mem : Memory) : Outcome → Memory
  | .wrote p x rest => rest.replay (update mem p x)
  | _ => mem

def Outcome.avoids (q : Nat) : Outcome → Prop
  | .wrote p _ rest => q ≠ p ∧ rest.avoids q
  | _ => True

theorem Outcome.frame (t : Outcome) (mem : Memory) {q} (h : t.avoids q) :
    t.replay mem q = mem q := by
  induction t generalizing mem with
  | wrote p x rest ih =>
    rw [Outcome.avoids] at h
    rw [replay, ih _ h.2, update, ite_eq_right h.1]
  | _ => rfl

-- Successful runs in a second, budget-free presentation. The recursive
-- premise of store sees the write before the next statement executes.
inductive Returns : Memory → Locals → List Stmt → Nat → Memory → Prop
  | done : tick m s c = some (.done n) → Returns m s c n m
  | next : tick m s c = some (.next u d) → Returns m u d n out → Returns m s c n out
  | store : tick m s c = some (.write p x d) →
      Returns (update m p x) s d n out → Returns m s c n out

theorem returns_of_run {m k s c n} (h : (run m k s c).answer = some n) :
    Returns m s c n ((run m k s c).replay m) := by
  induction k generalizing m s c with
  | zero => contradiction
  | succ k ih =>
    rw [run] at h ⊢
    cases e : tick m s c with
    | none => rw [e] at h; contradiction
    | some step =>
      rw [e] at h
      cases step with
      | done x =>
        change some x = some n at h
        cases h
        exact .done e
      | next u d => exact .next e (ih h)
      | write p x d => exact .store e (ih h)
end Laser.Portable
