import Std

/- @ref LLP 0038#refitting-a-shaped-line — detached model of a single
choice list. A successful probe owns the saved line at a positive low.
The proof assumes only a fit bit for each completed paint, with no
monotonicity assumption. It does not verify the K or Rust source. -/
namespace LineRefit

def mid (lo hi : Nat) := lo + (hi - lo) / 2

def Ready (n lo hi : Nat) (seen : Nat → Prop) (saved : Option Nat) : Prop :=
  lo < hi ∧ hi ≤ n ∧
  (if lo = 0 then saved = none else saved = some lo ∧ seen lo) ∧
  ∀ i, (lo < i ∨ i = 0 ∧ lo = 0) → i < hi → ¬ seen i

-- The initial last choice failed. Exclude it from all following probes.
theorem after_last (n : Nat) (h : 1 < n) :
    Ready n 0 (n - 1) (fun i => i = n - 1) none := by
  unfold Ready
  exact ⟨by omega, by omega, by simp, fun _ _ _ => by omega⟩

-- The emergency list uses a disjoint set of breaks, none yet measured.
theorem after_switch (n : Nat) (h : 0 < n) :
    Ready n 0 n (fun _ => False) none := by
  simp [Ready, h]

theorem probe {n lo hi : Nat} {seen : Nat → Prop} {saved : Option Nat}
    (ok : Ready n lo hi seen saved) (wide : lo + 1 < hi) :
    lo < mid lo hi ∧ mid lo hi < hi ∧ mid lo hi < n ∧ ¬ seen (mid lo hi) := by
  obtain ⟨_, bound, _, fresh⟩ := ok
  unfold mid
  exact ⟨by omega, by omega, by omega, fresh _ (.inl (by omega)) (by omega)⟩

theorem advance {n lo hi : Nat} {seen : Nat → Prop} {saved : Option Nat}
    (ok : Ready n lo hi seen saved) (wide : lo + 1 < hi) (fits : Bool) :
    let i := mid lo hi
    let lo' := if fits then i else lo
    let hi' := if fits then hi else i
    let saved' := if fits then some i else saved
    Ready n lo' hi' (fun j => j = i ∨ seen j) saved' ∧
      hi' - lo' < hi - lo := by
  obtain ⟨left, right, bound, _⟩ := probe ok wide
  obtain ⟨_, top, cache, fresh⟩ := ok
  cases fits <;> simp only [Bool.false_eq_true, ↓reduceIte, Ready]
  · refine ⟨⟨left, Nat.le_of_lt bound, ?_, ?_⟩, by omega⟩
    · split at cache <;> simp_all
    · intro j past below
      exact not_or.mpr ⟨by omega, fresh j past (by omega)⟩
  · refine ⟨⟨right, top, ?_, ?_⟩, by omega⟩
    · simp [show mid lo hi ≠ 0 by omega]
    · intro j past below
      exact not_or.mpr ⟨by omega, fresh j (.inl (by omega)) below⟩

-- At width one the engine either paints zero for the first time or
-- consumes the owner of a line already painted at the winning probe.
theorem finish {n lo hi : Nat} {seen : Nat → Prop} {saved : Option Nat}
    (ok : Ready n lo hi seen saved) (done : hi = lo + 1) :
    lo < n ∧ ((lo = 0 ∧ ¬ seen lo ∧ saved = none) ∨
              (0 < lo ∧ saved = some lo ∧ seen lo)) := by
  obtain ⟨_, top, cache, fresh⟩ := ok
  refine ⟨by omega, ?_⟩
  split at cache
  · exact .inl ⟨by omega, fresh _ (.inr ⟨by omega, by omega⟩) (by omega), cache⟩
  · exact .inr ⟨by omega, cache⟩

#print axioms advance
#print axioms finish
end LineRefit
