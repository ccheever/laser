-- @ref LLP 0049.017.009.000#tests-that-could-disprove-the-result
import Consumer
open Laser.Edit Laser.Edit.Prefix ImportLaw
namespace Controls

def s : View := ⟨0,4⟩
def d : View := ⟨4,4⟩
def h : Heap := fun i => match i with | 0 => 7 | 1 => 0 | 2 => 8 | 3 => 9 | _ => 77
def copy : Action := fun x => if x.toNat = 0 then none else some x
def twice : Action := fun x => if x.toNat = 0 then none else some (word (2*x.toNat))

-- The caller actually reaches an exact-fit input. Rejecting it or
-- requiring one spare slot would leave this obligation unfulfilled.
theorem needed {op : Operation} (law : supplies copy op) (n : Nat) :
    op n (actual s d 2) h = some (.done (count copy s d 2 h)) :=
  law n s d 2 h (by constructor <;> decide)

example : ¬ supplies copy (fun _ _ _ => none) := by
  intro law
  have := needed law 0
  contradiction

def spare : Operation := fun _ args a => match args with
  | [.read r,.edit w,.scalar k] =>
    if r.len < w.len then some (.done (count copy r w k a)) else none
  | _ => none

example : ¬ supplies copy spare := by
  intro law
  have bad := needed law 0
  change none = some _ at bad
  contradiction

def see (r : Answer) : Option (Nat × Nat) := do
  let .done a ← K.seq (caller (fun _ _ _ => some (.done r)) 0) (start s d 2 h) | none
  return (a.status,(a.heap 4).toNat)

#guard see (count copy s d 2 h) == some (7,7)
#guard see (count twice s d 2 h) == some (14,14)
#guard see (walk copy 4 0 4 h) == some (77,7)
#guard see ⟨1,h⟩ == some (77,77)
#guard (count copy s d 4294967295 h).status == 0
#guard ((count copy s d 4294967295 h).heap 4).toNat == 77
#guard ((count copy s d 2 h).heap 4).toNat == 7

-- Deliberately independent of the byte decoder. Below written, even
-- the contents of initialized scratch are unspecified on failure.
def published (status count : Nat) (scratch : Nat → Word) :=
  if status = 0 ∧ count > 0 then (scratch (count-1)).toNat else 4294967296

theorem failed (status written count : Nat) (fail : status ≠ 0) (old new : Nat → Word)
    (_frame : ∀ i, written ≤ i → old i = new i) :
    published status count new = 4294967296 ∧ published status count old = 4294967296 := by
  simp [published,fail]

#guard published 4 0 (fun _ => 99) == published 4 0 (fun _ => 1)
def leaksWritten (written : Nat) (scratch : Nat → Word) :=
  if written > 0 then (scratch (written-1)).toNat else 4294967296
#guard published 4 1 (fun _ => 99) == 4294967296
#guard leaksWritten 1 (fun _ => 99) == 99
#guard leaksWritten 1 (fun _ => 1) == 1
end Controls
