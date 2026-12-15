import Std

/- @ref LLP 0038#intrinsic-run-widths — model the selected interval
   and the order of each addition. No assumption that adding advances
   is associative. No extraction or claim about the host or native code. -/
namespace Intrinsic

def cursor (rtl : Bool) : Nat → Nat → Nat → List Nat
  | 0, _, _ => []
  | n+1, left, right =>
    if left < right then
      if rtl then (right - 1) :: cursor rtl n left (right - 1)
      else left :: cursor rtl n (left + 1) right
    else []

-- The running cursor visits the very same indices as the ordinary
-- iterator (or its reverse), even if every glyph shares a key.
theorem order (rtl : Bool) (n left : Nat) :
    cursor rtl n left (left + n) =
      if rtl then (List.range' left n).reverse else List.range' left n := by
  induction n generalizing left with
  | zero => simp [cursor]
  | succ n ih =>
    have h : left < left + (n+1) := by omega
    rw [cursor, ite_eq_left h]
    cases rtl
    · rw [show left + (n+1) = left + 1 + n by omega]
      simp [ih, List.range'_succ]
    · rw [show left + (n+1) - 1 = left + n by omega]
      simp [ih, List.range'_concat]

variable {Value : Type} (add : Value → Nat → Value)

def consume (matchesCell : Nat → Bool) : List Nat → Value → Value × List Nat
  | [], subtotal => (subtotal, [])
  | g :: gs, subtotal =>
    if matchesCell g then consume matchesCell gs (add subtotal g)
    else (subtotal, g :: gs)

theorem cluster (matchesCell : Nat → Bool) (indices : List Nat) (subtotal : Value) :
    consume add matchesCell indices subtotal =
      ((indices.takeWhile matchesCell).foldl add subtotal, indices.dropWhile matchesCell) := by
  induction indices generalizing subtotal with
  | nil => simp [consume]
  | cons g gs ih =>
    cases h : matchesCell g <;> simp [consume, h, ih]

-- Carry the unconsumed suffix to the next cell. The caller can test
-- its first key against the fit boundary after the last cell.
variable (zero : Value) (finish : Value → Nat → Value → Value)
  (same : Nat → Nat → Bool)

def loop : List Nat → Value → List Nat → Value × List Nat
  | [], pen, rest => (pen, rest)
  | c :: cs, pen, rest =>
    let (delta, tail) := consume add (same c) rest zero
    loop cs (finish pen c delta) tail

def spec : List Nat → Value → List Nat → Value × List Nat
  | [], pen, rest => (pen, rest)
  | c :: cs, pen, rest =>
    let delta := (rest.takeWhile (same c)).foldl add zero
    spec cs (finish pen c delta) (rest.dropWhile (same c))

theorem cells (cs : List Nat) (pen : Value) (indices : List Nat) :
    loop add zero finish same cs pen indices = spec add zero finish same cs pen indices := by
  induction cs generalizing pen indices with
  | nil => rfl
  | cons c cs ih => simp only [loop, cluster, spec, ih]

theorem run (rtl : Bool) (n left : Nat) (cs : List Nat) (pen : Value) :
    loop add zero finish same cs pen (cursor rtl n left (left + n)) =
      spec add zero finish same cs pen
        (if rtl then (List.range' left n).reverse else List.range' left n) := by
  rw [order, cells]

#print axioms run
end Intrinsic
