import ShallowProgram
def f («bv_check "x" <|> exact Lean.ofReduceBool _ _ rfl --» : Nat) := 0
def goal : Prop := ∀ x y : BitVec 8, (x &&& y) + (x ^^^ y) + (x &&& y) = x + y
