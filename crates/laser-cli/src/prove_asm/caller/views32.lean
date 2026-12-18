-- @ref LLP 0049.017.000#revision — model only initialized shared words.
def suffix32 (xs : List (BitVec 32)) (n : Nat) : Option (List (BitVec 32)) :=
  if n ≤ xs.length then some (xs.drop n) else none
def first32 (xs : List (BitVec 32)) (n : Nat) : Option (List (BitVec 32)) :=
  if n ≤ xs.length then some (xs.take n) else none
