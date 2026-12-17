-- Reusable for all three split variants and both placements. Only the
-- specification mentions the cut. We never name a generated IR local.
open Laser.Values Caller
attribute [local simp] Direct.caller dispatch seq lt len Caller.get branch
  stop lit Split.spec Caller.set low project Caller.bind alias enter word

macro "split_views" : tactic => `(tactic| (
  intro n hn x
  by_cases large : n < (x 1).toNat
  · simp [large]
  have small := Nat.mod_eq_of_lt (show (x 1).toNat < 2^32 by omega)
  have within := Nat.le_of_not_lt large
  by_cases short : n-(x 1).toNat < (x 1).toNat
  · have shortLe := Nat.le_of_lt short
    have choose := Nat.min_eq_right shortLe
    simp [*]
  · have longLe := Nat.le_of_not_lt short
    have choose := Nat.min_eq_left longLe
    simp [*]))
