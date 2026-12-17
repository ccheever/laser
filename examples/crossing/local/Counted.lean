-- @ref LLP 0049.005#revision — establish a property of any
-- counted command from the exit and a single body step. The
-- continuation can include a return, trap or any remaining loop.
namespace Laser.Values.K

theorem countedFrom (body : Cmd) (iv total : Nat) (P : Nat → Cmd → Prop)
    (done : P total Result.more)
    (step : ∀ i, i < total → ∀ rest, P (i+1) rest →
      P i (fun s => follow rest (body (s.set iv (word i))))) :
    P 0 (iterations body iv total 0) := by
  suffices all : ∀ n i, i+n = total → P i (iterations body iv n i) from
    all total 0 (Nat.zero_add _)
  intro n
  induction n with
  | zero =>
    intro i h
    simp only [Nat.add_zero] at h
    subst i
    exact done
  | succ n ih =>
    intro i h
    exact step i (by omega) _ (ih (i+1) (by omega))

end Laser.Values.K
