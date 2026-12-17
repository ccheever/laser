private abbrev k := applyBlock portable

-- A direct callee repeats the u32 length check on a subview.
-- The parent check on the take is preserved, even on failure.
theorem checked_prefix {α : Type} (xs : List Word) (n : Nat)
    (next : List Word → Option α) (small : n < 2^32) :
    (first xs n).bind (fun part =>
      (requireTrue (decide (part.length < 2^32))).bind fun _ => next part) =
    (first xs n).bind next := by
  unfold first
  split
  · simp [requireTrue, show min n xs.length < 4294967296 by omega]
  · rfl

theorem join_some {A : Type} (x : Option A) : x.bind some = x := by cases x <;> rfl
