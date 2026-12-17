namespace Split
open Laser.Values Caller

theorem supplies (left right : Bool) : Supplies (spec left right) (Pairs.fits left) := by
  intro v valid x vs h
  have ok := safe left right v.len valid.1 x
  rw [h] at ok
  refine ⟨ready valid ok,?_⟩
  intro l
  subst left
  simp only [spec] at h
  split at h
  · contradiction
  · cases h
    cases right <;> simp [args,List.getD] <;> omega

theorem connect (left right : Bool) (p : Proof.Pins)
    (image : Arm.decode Direct.trial.words = some (Pairs.code left p))
    (routes : Routes Direct.caller (spec left right)) :
    Direct.ConnectedTo (spec left right) :=
  compose (Pairs.covers left p image) routes (live left right) (safe left right) (supplies left right)

end Split
