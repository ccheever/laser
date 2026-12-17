private theorem bindTotal {A B : Type} {x : Option A} {k : A → Option B}
    (ha : x.isSome = true) (hk : ∀ a, (k a).isSome = true) :
    (x.bind k).isSome = true := by
  cases x with
  | none => contradiction
  | some a => exact hk a

private theorem someVal {x y : Option Word} (e : x = y) (h : x.isSome = true) :
    x = some (y.getD 0) := by
  subst y
  cases x <;> first | contradiction | rfl
