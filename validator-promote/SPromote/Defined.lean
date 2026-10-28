import SPromote.Placement

/-!
[inferred] Liveness may conservatively include an undefined source cell.
Only successful initialized source reads impose a value obligation; target
physical registers remain arbitrary ordinary machine words throughout.
-- @ref LLP 0002.003#118-s4-the-route — reuse defined-only reasoning without eagerly materializing undefined homes.
-/
namespace SPromote.Defined
open Placement

abbrev SourceStore (Location Value : Type) := Location → Option Value

def Related (plan : Source → Target) (live : List Source)
    (source : SourceStore Source Value) (target : Store Target Value) : Prop :=
  ∀ location ∈ live, ∀ value, source location = some value → target (plan location) = value

theorem related_mono (plan : Source → Target) (before after : List Source)
    (source : SourceStore Source Value) (target : Store Target Value)
    (subset : ∀ location ∈ after, location ∈ before)
    (related : Related plan before source target) : Related plan after source target :=
  fun location member value read => related location (subset location member) value read

theorem write_sound [DecidableEq Source] [DecidableEq Target]
    (plan : Source → Target) (before after : List Source)
    (source : SourceStore Source Value) (target : Store Target Value)
    (destination : Source) (value : Value)
    (related : Related plan before source target)
    (carried : ∀ q ∈ after, q ≠ destination → q ∈ before)
    (safe : WriteSafe plan destination after) :
    Related plan after (write source destination (some value)) (write target (plan destination) value) := by
  intro q member queried read
  by_cases equal : q = destination
  · subst q
    have same : value = queried := Option.some.inj (by simpa only [write_same] using read)
    simp [same]
  · rw [write_other _ _ _ _ equal] at read
    rw [write_other _ _ _ _ (safe q member equal)]
    exact related q (carried q member equal) queried read

theorem copy_sound [DecidableEq Source] [DecidableEq Target]
    (plan : Source → Target) (before after : List Source)
    (source : SourceStore Source Value) (target : Store Target Value)
    (destination input : Source) (value : Value)
    (inputLive : input ∈ before) (read : source input = some value)
    (related : Related plan before source target)
    (carried : ∀ q ∈ after, q ≠ destination → q ∈ before)
    (safe : WriteSafe plan destination after) :
    Related plan after (write source destination (some value))
      (copy (plan destination) (plan input) target) := by
  unfold copy
  rw [related input inputLive value read]
  exact write_sound plan before after source target destination value related carried safe

theorem undefined_admission (plan : Source → Target) (live : List Source)
    (source : SourceStore Source Value) (target : Store Target Value)
    (known : ∀ location ∈ live, ∀ value, source location = some value → target (plan location) = value) :
    Related plan live source target := known

theorem all_undefined (plan : Source → Target) (live : List Source) (target : Store Target Value) :
    Related plan live (fun _ => none) target := by
  intro location member value read
  contradiction

theorem plain_related (plan : Source → Target) (live : List Source)
    (source : Store Source Value) (target : Store Target Value)
    (related : Placement.Related plan live source target) :
    Related plan live (fun location => some (source location)) target := by
  intro location member value read
  have same := Option.some.inj read
  exact (related location member).symm.trans same

theorem initialized_read (plan : Source → Target) (live : List Source)
    (source : SourceStore Source Value) (target : Store Target Value)
    (related : Related plan live source target) (location : Source) (member : location ∈ live)
    (value : Value) (read : source location = some value) : target (plan location) = value :=
  related location member value read

#print axioms copy_sound
end SPromote.Defined
