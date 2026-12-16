-- @ref LLP 0046.037#revision — semantics of the ordered bit equations.
-- One cell per bit of either set. For after, include normal successors
-- in the equation only where the definition mask is clear and include
-- handler bits unless the exception register kills them. For incoming,
-- the seed is uses and the only dependency is the row's after bit.
-- This proof concerns the equations. It makes no claim about code generation.
import Lean

namespace Ibex.Walk
abbrev Bits (α : Type) := α → Prop
def below {α} (s t : Bits α) := ∀ i, s i → t i

structure Equations (α : Type) where
  seed : Bits α
  reads : α → α → Prop

variable {α : Type} (e : Equations α)
def rhs (s : Bits α) (i : α) := e.seed i ∨ ∃ j, e.reads i j ∧ s j
def fixed (s : Bits α) := ∀ i, s i ↔ rhs e s i
def lower (s : Bits α) := below s (rhs e s)
def least (s : Bits α) := ∀ t, fixed e t → below s t

theorem mono {s t : Bits α} (h : below s t) : below (rhs e s) (rhs e t) := by
  rintro i (base | ⟨j, r, b⟩)
  · exact Or.inl base
  · exact Or.inr ⟨j, r, h j b⟩

-- Replace one bit by its equation evaluated in the current state.
def write (i : α) (s : Bits α) : Bits α :=
  fun j => (j = i ∧ rhs e s i) ∨ (j ≠ i ∧ s j)

theorem visit (i : α) (s : Bits α) (h : lower e s) (l : least e s) :
    below s (write e i s) ∧ lower e (write e i s) ∧ least e (write e i s) := by
  have grow : below s (write e i s) := by
    intro j b
    by_cases a : j = i
    · subst j; exact Or.inl ⟨rfl,h i b⟩
    · exact Or.inr ⟨a,b⟩
  refine ⟨grow,?_,?_⟩
  · rintro j (⟨rfl,b⟩ | ⟨_,b⟩)
    · exact mono e grow _ b
    · exact mono e grow _ (h _ b)
  · rintro t sol j (⟨rfl,b⟩ | ⟨_,b⟩)
    · exact (sol _).mpr (mono e (l t sol) _ b)
    · exact l t sol _ b

def sweep (order : List α) (s : Bits α) : Bits α :=
  order.foldl (fun current i => write e i current) s

theorem pass (order : List α) (s : Bits α) (h : lower e s) (l : least e s) :
    let t := sweep e order s
    below s t ∧ lower e t ∧ least e t ∧ ∀ i ∈ order, rhs e s i → t i := by
  induction order generalizing s with
  | nil => exact ⟨fun _ b => b,h,l,by simp⟩
  | cons i rest ih =>
    obtain ⟨u,v,w⟩ := visit e i s h l
    obtain ⟨a,b,c,d⟩ := ih (write e i s) v w
    refine ⟨fun j p => a j (u j p),b,c,?_⟩
    intro j mem p
    rcases List.mem_cons.mp mem with rfl | m
    · exact a _ (Or.inl ⟨rfl,p⟩)
    · exact d j m (mono e u j p)

open Classical in
noncomputable def count (s : Bits α) : List α → Nat
  | [] => 0
  | i :: rest => (if s i then 1 else 0) + count s rest

theorem bounded (s : Bits α) (xs : List α) : count s xs ≤ xs.length := by
  induction xs with
  | nil => simp [count]
  | cons i xs ih => simp only [count, List.length_cons]; split <;> omega

theorem grows (s t : Bits α) (h : below s t) (xs : List α) :
    count s xs ≤ count t xs ∧ (count s xs = count t xs → ∀ i ∈ xs, t i → s i) := by
  induction xs with
  | nil => simp [count]
  | cons i xs ih =>
    obtain ⟨le,same⟩ := ih
    have head := h i
    simp only [count]
    split <;> split
    · exact ⟨by omega, fun eq j m b => by
        rcases List.mem_cons.mp m with rfl | a
        · assumption
        · exact same (by omega) j a b⟩
    · rename_i si nti
      exact False.elim (nti (head si))
    · exact ⟨by omega, by omega⟩
    · exact ⟨by omega, fun eq j m b => by
        rcases List.mem_cons.mp m with rfl | a
        · contradiction
        · exact same (by omega) j a b⟩

def iterate (order : List α) : Nat → Bits α
  | 0 => fun _ => False
  | k+1 => sweep e order (iterate order k)

theorem invariantAt (order : List α) (k : Nat) :
    lower e (iterate e order k) ∧ least e (iterate e order k) := by
  induction k with
  | zero => exact ⟨fun _ b => False.elim b,fun _ _ _ b => False.elim b⟩
  | succ k ih =>
    have p := pass e order _ ih.1 ih.2
    exact ⟨p.2.1,p.2.2.1⟩

-- The solver may stop at its first unchanged pass.
theorem stable (order : List α) (coverAll : ∀ i, i ∈ order) (k : Nat)
    (eq : iterate e order k = iterate e order (k+1)) :
    fixed e (iterate e order k) ∧ least e (iterate e order k) := by
  obtain ⟨h,l⟩ := invariantAt e order k
  have done := (pass e order _ h l).2.2.2
  refine ⟨fun i => ⟨h i,fun b => ?_⟩,l⟩
  have hit : iterate e order (k+1) i := done i (coverAll i) b
  rwa [← eq] at hit

-- No fairness assumption beyond visiting every bit once or more per pass.
-- A schedule with two 256-bit rows per instruction has length 512*n.
theorem convergence (order : List α) (coverAll : ∀ i, i ∈ order) :
    ∃ k ≤ order.length, iterate e order k = iterate e order (k+1) ∧
        fixed e (iterate e order k) ∧ least e (iterate e order k) := by
  classical
  apply Classical.byContradiction
  intro failure
  have inc (k : Nat) (hk : k ≤ order.length) :
      count (iterate e order k) order < count (iterate e order (k+1)) order := by
    obtain ⟨h,l⟩ := invariantAt e order k
    obtain ⟨u,_,_,_⟩ := pass e order _ h l
    obtain ⟨le,same⟩ := grows _ _ u order
    apply Nat.lt_of_le_of_ne le
    intro eq
    have back (i : α) := same eq i (coverAll i)
    apply failure
    have eq : iterate e order k = iterate e order (k+1) :=
      funext fun i => propext ⟨u i,back i⟩
    exact ⟨k,hk,eq,stable e order coverAll k eq⟩
  have lowerBound (k : Nat) (hk : k ≤ order.length + 1) :
      k ≤ count (iterate e order k) order := by
    induction k with
    | zero => omega
    | succ k ih => exact Nat.lt_of_le_of_lt (ih (by omega)) (inc k (by omega))
  have := lowerBound _ (Nat.le_refl _)
  have := bounded (iterate e order (order.length+1)) order
  omega

-- The code compares only after. It also folds in all uses on pass one.
-- For each bit, incoming on later visits is the preceding uses OR after.
theorem stop (first : Prop) (uses before incoming after : Bits α)
    (empty : first → ∀ i, ¬before i ∧ ¬incoming i)
    (prev : ¬first → ∀ i, incoming i ↔ uses i ∨ before i) :
    (before = after ∧ (first → ∀ i, ¬uses i)) ↔
    (before = after ∧ incoming = fun i => uses i ∨ after i) := by
  constructor
  · rintro ⟨eq, noUses⟩
    subst after
    refine ⟨rfl,funext fun i => propext ?_⟩
    by_cases h : first
    · obtain ⟨b,c⟩ := empty h i
      exact ⟨fun x => False.elim (c x),fun x => False.elim (x.elim (noUses h i) b)⟩
    · exact prev h i
  · rintro ⟨eq, unchanged⟩
    refine ⟨eq,?_⟩
    intro h i u
    apply (empty h i).2
    rw [unchanged]
    exact Or.inl u

#print axioms stop
#print axioms convergence
end Ibex.Walk
