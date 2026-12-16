-- @ref LLP 0036.003#revised-boundary — an abstract model of the independent
-- checked writer. No correspondence claim about the compiler or native code.
import Std

namespace Laser.OutputPrefix

structure State where
  written : Nat
  initialized : Nat → Prop

def start : State := ⟨0, fun _ => False⟩

def store (limit index : Nat) (s : State) : Option State :=
  if index = s.written ∧ s.written < limit then
    some ⟨s.written + 1, fun i => i = s.written ∨ s.initialized i⟩
  else none

-- Successful stores on a path, ignoring steps that cannot access the writer.
inductive Reached (limit : Nat) : State → Prop
  | empty : Reached limit start
  | next {s t : State} {i : Nat} : Reached limit s → store limit i s = some t → Reached limit t

theorem initializedPrefix {limit : Nat} {s : State} (h : Reached limit s) :
    s.written ≤ limit ∧ ∀ i, i < s.written → s.initialized i := by
  induction h with
  | empty => simp [start]
  | @next s t i _ step ih =>
    unfold store at step
    split at step
    · rename_i ok
      cases step
      refine ⟨ok.2, ?_⟩
      intro j hj
      change j < s.written + 1 at hj
      by_cases eq : j = s.written
      · exact Or.inl eq
      · exact Or.inr (ih.2 j (by omega))
    · contradiction

theorem publish {limit base capacity count : Nat} {s : State}
    (h : Reached limit s) (accept : count = 0 ∨ count = s.written)
    (space : base + limit ≤ capacity) (width : limit < 2^32) :
    base + count ≤ capacity ∧ count < 2^32 ∧ ∀ i, i < count → s.initialized i := by
  obtain ⟨bounded, initialized⟩ := initializedPrefix h
  exact ⟨by omega, by omega, fun i hi => initialized i (by omega)⟩

-- @ref LLP 0036.004#revised-trial — on the success arm, successive
-- stores are total and the visible memory agrees with a range fill.
-- Each checked transition models both the store and the cursor increment. v gives the values of any
-- completed prefix, including one ending just before a value traps.
abbrev Memory := Nat → Nat

def fill (m : Memory) (v : Nat → Nat) (first k : Nat) : Memory :=
  fun i => if first ≤ i ∧ i < first + k then v (i - first) else m i

inductive Steps (limit : Nat) (v : Nat → Nat) (s : State) (m : Memory) :
    Nat → State → Memory → Prop
  | zero : Steps limit v s m 0 s m
  | next {j : Nat} {t u : State} {a : Memory} :
      Steps limit v s m j t a →
      s.written + j + 1 < 2^32 →
      store limit (s.written + j) t = some u →
      Steps limit v s m (j+1) u
        (fun i => if i = s.written + j then v j else a i)

theorem checkedRange {limit n k : Nat} {s : State} (v : Nat → Nat) (m : Memory)
    (prior : Reached limit s) (same : n = s.written)
    (space : s.written + k ≤ limit) (width : limit < 2^32) :
    ∃ t, Reached limit t ∧ t.written = n + k ∧
      Steps limit v s m k t (fill m v n k) := by
  subst n
  induction k with
  | zero =>
    have h : fill m v s.written 0 = m := by
      funext i
      unfold fill
      split <;> first | omega | rfl
    exact ⟨s, prior, rfl, by rw [h]; exact Steps.zero⟩
  | succ j ih =>
    obtain ⟨t, reached, count, steps⟩ := ih (by omega)
    let u : State := ⟨t.written+1, fun i => i = t.written ∨ t.initialized i⟩
    have good : store limit (s.written + j) t = some u := by
      unfold store
      split <;> first | rfl | omega
    refine ⟨u, .next reached good, by change t.written + 1 = _; omega, ?_⟩
    have bytes : fill m v s.written (j + 1) =
        (fun i => if i = s.written + j then v j else fill m v s.written j i) := by
      funext i
      unfold fill
      repeat' split
      all_goals first | omega | (congr 1 <;> omega)
    rw [bytes]
    exact Steps.next steps (by omega) good

end Laser.OutputPrefix
#print axioms Laser.OutputPrefix.initializedPrefix
#print axioms Laser.OutputPrefix.publish
#print axioms Laser.OutputPrefix.checkedRange
