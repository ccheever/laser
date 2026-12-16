import Std

/- @ref LLP 0038#reusing-font-directories — one immutable input, one
   code point. Each visit is keyed by format and row base. Only none
   permits another lookup. A missing load or a terminal zero can
   both return some 0. The K decoder, eligibility and binary search
   must supply a stable visit for this argument to apply. -/
namespace DirectoryCache

abbrev Entry := Bool × Nat
abbrev Visit := Entry → Option Nat
abbrev Slots := Bool → Option Nat

def linear (visit : Visit) : List Entry → Option Nat
  | [] => none
  | x :: xs =>
    match visit x with
    | some v => some v
    | none => linear visit xs

def remember (slots : Slots) (x : Entry) : Slots :=
  fun f => if f = x.1 then some x.2 else slots f

def search (visit : Visit) (slots : Slots) : List Entry → Option Nat
  | [] => none
  | x :: xs =>
    if slots x.1 = some x.2 then search visit slots xs
    else
      match visit x with
      | some v => some v
      | none => search visit (remember slots x) xs

def Misses (visit : Visit) (slots : Slots) : Prop :=
  ∀ x : Entry, slots x.1 = some x.2 → visit x = none

theorem from_misses (visit : Visit) (slots : Slots) (xs : List Entry)
    (safe : Misses visit slots) : search visit slots xs = linear visit xs := by
  induction xs generalizing slots with
  | nil => rfl
  | cons x xs ih =>
    rw [search, linear]
    by_cases h : slots x.1 = some x.2
    · rw [ite_eq_left h, safe x h]
      exact ih slots safe
    · rw [ite_eq_right h]
      cases hv : visit x with
      | some v => rfl
      | none =>
        apply ih
        intro y hy
        by_cases same : y.1 = x.1
        · have base : x.2 = y.2 := by simpa [remember, same] using hy
          have eq : y = x := Prod.ext same base.symm
          rw [eq, hv]
        · apply safe
          simpa [remember, same] using hy

theorem from_empty (visit : Visit) (xs : List Entry) :
    search visit (fun _ => none) xs = linear visit xs := by
  apply from_misses
  intro x h
  contradiction

#print axioms from_empty
end DirectoryCache
