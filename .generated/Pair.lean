import Laser
open Laser
example (a : Bool) (s mid : Store) (h : ((Except.ok (Value.bool a) : Except Outcome Value), s) = (.ok (.bool true), mid)) : mid = s := by
  simp only [Prod.mk.injEq, Except.ok.injEq, Value.bool.injEq] at h
  exact h.2.symm
