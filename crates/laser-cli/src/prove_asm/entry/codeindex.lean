-- @ref LLP 0049.017.013.008#one-lookup-law
structure CodeIndex {α : Type} (xs : List α) where
  fetch : Nat → Option α
  valid : ∀ i, fetch i = xs[i]?

namespace CodeIndex
variable {α : Type}

-- Chunking is internal to proof reduction. Neither offsets nor
-- instruction words are regrouped in the selected implementation.
private def rows : Nat → List α → List (List α)
  | 0, _ => []
  | _+1, [] => []
  | fuel+1, xs => xs.take 16 :: rows fuel (xs.drop 16)

private theorem rowExact (xs : List α) (fuel page j : Nat)
    (room : xs.length ≤ fuel) (small : j < 16) :
    ((rows fuel xs)[page]?.bind fun row => row[j]?) = xs[16 * page + j]? := by
  induction fuel generalizing xs page with
  | zero =>
    have : xs = [] := List.length_eq_zero_iff.mp (Nat.eq_zero_of_le_zero room)
    simp [this,rows]
  | succ fuel ih =>
    cases xs with
    | nil => simp [rows]
    | cons x xs =>
      cases page with
      | zero => simp only [rows,List.getElem?_cons_zero,Option.bind_some,
          Nat.mul_zero,Nat.zero_add,List.getElem?_take,ite_eq_left small]
      | succ page =>
        rw [rows,List.getElem?_cons_succ,ih,List.getElem?_drop]
        · rw [Nat.mul_succ, Nat.add_comm (16 * page) 16, Nat.add_assoc]
        · simp only [List.length_drop,List.length_cons]
          simp only [List.length_cons] at room
          exact Nat.sub_le_iff_le_add.mpr (Nat.le_trans room (Nat.add_le_add_left (by decide) fuel))
        · simp

private def pages (xs : List α) := rows xs.length xs

private def direct (xs : List α) : CodeIndex xs :=
  ⟨fun i => xs[i]?, fun _ => rfl⟩

private def layer (xs : List α) (outer : CodeIndex (pages xs)) : CodeIndex xs :=
  ⟨fun i => (outer.fetch (i/16)).bind fun row => row[i%16]?, by
    intro i
    rw [outer.valid]
    unfold pages
    rw [rowExact xs _ _ _ (Nat.le_refl _) (Nat.mod_lt _ (by decide)),Nat.div_add_mod]⟩

def make (xs : List α) : CodeIndex xs :=
  layer xs (direct (pages xs))

def read (xs : List α) := (make xs).fetch

theorem listRead (xs : List α) : read xs = fun i => xs[i]? :=
  funext (make xs).valid

theorem arrayRead (xs : List α) : read xs = fun i => xs.toArray[i]? := by
  simp only [listRead,List.getElem?_toArray]

-- A consumer may return a complete state or a failure. In particular
-- this doesn't just show agreement on the selected branch or result.
theorem through {β : Type} (xs : List α) (use : (Nat → Option α) → β) :
    use (read xs) = use (fun pc => xs.toArray[pc]?) :=
  congrArg use (arrayRead xs)

end CodeIndex
