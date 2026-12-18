import Question

-- @ref LLP 0049.017.008#revision — a compositional law independent
-- of the K body, physical convention and emitted code.
namespace Laser.Edit.Prefix

abbrev Action := Word → Option Word

-- The stopping word is still pending. The heap is always the new one.
def walk (f : Action) : Nat → Nat → Nat → Heap → Answer
  | 0, _, _, h => ⟨0,h⟩
  | n+1, s, d, h =>
    match f (h s) with
    | none => ⟨n+1,h⟩
    | some x => walk f n (s+1) (d+1) (write h d x)

variable (f : Action) (n m s d : Nat) (h : Heap)

theorem bound : (walk f n s d h).status ≤ n := by
  induction n generalizing s d h with
  | zero => exact Nat.le_refl _
  | succ n ih =>
    rw [walk]
    split
    · exact Nat.le_refl _
    · exact Nat.le.step (ih _ _ _)

-- No disjointness is needed to sequence the actual states in order.
theorem append :
    walk f (m+n) s d h =
      let left := walk f m s d h
      if left.status = 0 then walk f n (s+m) (d+m) left.heap
      else ⟨left.status+n,left.heap⟩ := by
  induction m generalizing s d h with
  | zero => simp [walk]
  | succ m ih =>
    rw [Nat.succ_add,walk,walk]
    cases e : f (h s) with
    | none => simp [Nat.succ_add]
    | some x =>
      simpa only [Nat.add_assoc,Nat.add_comm 1] using ih (s+1) (d+1) (write h d x)

theorem frame (p : Nat)
    (hp : p < d ∨ d + (n - (walk f n s d h).status) ≤ p) :
    (walk f n s d h).heap p = h p := by
  induction n generalizing s d h with
  | zero => rfl
  | succ n ih =>
    rw [walk] at hp ⊢
    cases e : f (h s) with
    | none => rfl
    | some x =>
      rw [e] at hp
      have le := bound f n (s+1) (d+1) (write h d x)
      change p < d ∨ d + (n+1 - (walk f n (s+1) (d+1) (write h d x)).status) ≤ p at hp
      rw [ih (s+1) (d+1) (write h d x) (by omega)]
      exact ite_eq_right (by omega : p ≠ d)

-- An independent observation in terms of the original source contents.
def Separate (n s d : Nat) := s+n ≤ d ∨ d+n ≤ s

structure Describes (f : Action) (n s d : Nat) (h : Heap) (r : Answer) : Prop where
  pending : r.status ≤ n
  changed : ∀ i, i < n-r.status → f (h (s+i)) = some (r.heap (d+i))
  stopped : r.status ≠ 0 → f (h (s+(n-r.status))) = none
  outside : ∀ p, p < d ∨ d + (n-r.status) ≤ p → r.heap p = h p

theorem describes (sep : Separate n s d) : Describes f n s d h (walk f n s d h) := by
  induction n generalizing s d h with
  | zero => exact ⟨Nat.le_refl _,fun _ e => by simp at e,fun e => False.elim (e rfl),fun _ _ => rfl⟩
  | succ n ih =>
    have outside := frame f (n+1) s d h
    rw [walk] at outside ⊢
    cases e : f (h s) with
    | none =>
      exact ⟨Nat.le_refl _, fun _ hi => by simp at hi, fun _ => by simpa using e, fun _ _ => rfl⟩
    | some x =>
      change Describes f (n+1) s d h (walk f n (s+1) (d+1) (write h d x))
      unfold Separate at sep
      rw [e] at outside
      have rest := ih (s+1) (d+1) (write h d x) (by unfold Separate; omega)
      have le := rest.pending
      have old (i : Nat) (hi : i < n) :
          write h d x (s+1+i) = h (s+(i+1)) := by
        rw [write, ite_eq_right (by omega : s+1+i ≠ d), show s+1+i=s+(i+1) by omega]
      refine ⟨Nat.le.step le, ?_, ?_, outside⟩
      · intro i hi
        cases i with
        | zero =>
          have first := rest.outside d (Or.inl (Nat.lt_succ_self _))
          simpa [first,write] using e
        | succ i =>
          have value := rest.changed i (by omega)
          rw [old i (by omega),show d+1+i=d+(i+1) by omega] at value
          exact value
      · intro nz
        have stop := rest.stopped nz
        rw [old _ (by omega)] at stop
        rw [Nat.succ_sub le]
        exact stop
end Laser.Edit.Prefix

namespace Laser.Edit.Prefix

-- Capacity and allocation bounds are separate from a worker's stop policy.
structure Fits (s d : View) : Prop where
  size : s.len ≤ d.len
  small : d.len < limit
  src : s.base+s.len < 2^62
  dst : d.base+d.len < 2^62
  apart : s.len = 0 ∨ s.base+s.len ≤ d.base ∨ d.base+d.len ≤ s.base

variable {s d : View}
def take (v : View) (k : Nat) : View := ⟨v.base,k⟩
def drop (v : View) (k : Nat) : View := ⟨v.base+k,v.len-k⟩

theorem Fits.head (v : Fits s d) (k : Nat) (hk : k ≤ s.len) :
    Fits (take s k) (take d k) := by
  obtain ⟨a,b,c,e,g⟩ := v
  constructor <;> simp only [take] <;> omega

theorem Fits.tail (v : Fits s d) (k : Nat) (hk : k ≤ s.len) :
    Fits (drop s k) (drop d k) := by
  obtain ⟨a,b,c,e,g⟩ := v
  constructor <;> simp only [drop] <;> omega

def Provides (f : Action) (hook : K.Hook) :=
  ∀ a : Input, Fits (a.views 0) (a.views 1) →
    hook a = some (walk f (a.views 0).len (a.views 0).base (a.views 1).base a.heap)

end Laser.Edit.Prefix
