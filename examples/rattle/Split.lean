import Std

-- @ref LLP 0050.001.001#two-implications
theorem span (n i : Nat) (cap : n < 2^32) (hi : i ≤ n) (live : 4 ≤ i) :
    i - 4 + 4 = i ∧ 4 ≤ n - (i - 4) ∧ 8*(i - 4) + 32 ≤ 8*n ∧ 8*n < 2^64 := by
  omega

theorem place (pc count bytes slots width : Nat)
    (live : pc < bytes) (fit : bytes < 2^32)
    (out : count ≤ slots) (ok : count ≠ slots)
    (positive : 0 < width) (extent : width ≤ bytes - pc)
    (prior : count ≤ pc) :
    count < slots ∧ count + 1 ≤ pc + width ∧ pc + width ≤ bytes ∧
    pc + width < 2^32 ∧ bytes - (pc + width) < bytes - pc := by
  omega

-- @ref LLP 0050.001.003#a-small-theorem-to-attempt
-- An immutable value model. A segment denotes an action on the entire
-- high suffix. The untouched low prefix is threaded separately.
abbrev Row := Fin 4 → BitVec 64
structure Result where
  carry : Row
  incoming : List Row
  after : List Row

def step (r : Row × Row) (s : Result) : Result :=
  let a := fun j => s.carry j &&& (~~~(r.1 j))
  let x := fun j => a j ||| r.2 j
  ⟨x, x :: s.incoming, a :: s.after⟩

def scan (rows : List (Row × Row)) (s : Result) := rows.foldr step s

theorem cut (lo hi : List (Row × Row)) (s : Result) :
    scan (lo ++ hi) s = scan lo (scan hi s) := by
  simp [scan]

theorem frame (rows : List (Row × Row)) (s : Result) :
    ∃ xs ys : List Row, xs.length = rows.length ∧ ys.length = rows.length ∧
    (scan rows s).incoming = xs ++ s.incoming ∧ (scan rows s).after = ys ++ s.after := by
  induction rows with
  | nil => exact ⟨[], [], rfl, rfl, rfl, rfl⟩
  | cons r rows ih =>
    obtain ⟨xs, ys, hx, hy, ix, ay⟩ := ih
    let a : Row := fun j => (scan rows s).carry j &&& (~~~(r.1 j))
    let x : Row := fun j => a j ||| r.2 j
    exact ⟨x :: xs, a :: ys, congrArg Nat.succ hx, congrArg Nat.succ hy,
      congrArg (List.cons x) ix, congrArg (List.cons a) ay⟩

#print axioms cut
#print axioms frame
