import SPromote.Placement

/-!
[inferred] A call changes which frame's private cells reside in registers.
Validate sequential saves/reloads by symbolic execution on location names;
the theorem then applies to every word-valued target store.
-- @ref LLP 0002.003#118-s4-the-route — validate frame-switch copies independently of the allocator.
-/
namespace SPromote.Transfer
open Placement

def execute [DecidableEq Location] (copies : List (Location × Location))
    (state : Store Location Value) : Store Location Value :=
  copies.foldl (fun state pair => copy pair.1 pair.2 state) state

def origins [DecidableEq Location] (copies : List (Location × Location)) : Location → Location :=
  execute copies id

theorem execute_origin [DecidableEq Location] (copies : List (Location × Location))
    (state : Store Location Value) (location : Location) :
    execute copies state location = state (origins copies location) := by
  suffices ∀ (names : Location → Location),
      execute copies (fun q => state (names q)) location = state (execute copies names location) by
    exact this id
  intro names
  induction copies generalizing names with
  | nil => rfl
  | cons head tail ih =>
    change execute tail (copy head.1 head.2 (fun q => state (names q))) location = _
    have same : copy head.1 head.2 (fun q => state (names q)) =
        fun q => state (copy head.1 head.2 names q) := by
      funext q
      by_cases equal : q = head.1 <;> simp [copy,write,equal]
    rw [same,ih]
    rfl

def check [DecidableEq Target] (beforePlan afterPlan : Source → Target)
    (live : List Source) (copies : List (Target × Target)) : Bool :=
  live.all (fun q => decide (origins copies (afterPlan q) = beforePlan q))

theorem checked [DecidableEq Target] (beforePlan afterPlan : Source → Target)
    (live : List Source) (copies : List (Target × Target))
    (source : Store Source Value) (target : Store Target Value)
    (valid : check beforePlan afterPlan live copies = true)
    (related : Related beforePlan live source target) :
    Related afterPlan live source (execute copies target) := by
  intro q member
  rw [execute_origin]
  have origin := List.all_eq_true.mp valid q member
  rw [of_decide_eq_true origin]
  exact related q member

/-- A dead result may differ between the two machines. Its write still must
avoid the placement of every other live value. -/
theorem write_demand [DecidableEq Source] [DecidableEq Target]
    (plan : Source → Target) (before after : List Source)
    (source : Store Source Value) (target : Store Target Value)
    (destination : Source) (left right : Value)
    (related : Related plan before source target)
    (carried : ∀ q ∈ after, q ≠ destination → q ∈ before)
    (safe : WriteSafe plan destination after)
    (demanded : destination ∈ after → left = right) :
    Related plan after (write source destination left) (write target (plan destination) right) := by
  intro q member
  by_cases equal : q = destination
  · subst q
    simpa using demanded member
  · rw [write_other _ _ _ _ equal,write_other _ _ _ _ (safe q member equal)]
    exact related q (carried q member equal)

theorem copy_demand [DecidableEq Source] [DecidableEq Target]
    (plan : Source → Target) (before after : List Source)
    (source : Store Source Value) (target : Store Target Value)
    (destination input : Source)
    (related : Related plan before source target)
    (carried : ∀ q ∈ after, q ≠ destination → q ∈ before)
    (safe : WriteSafe plan destination after)
    (needed : destination ∈ after → input ∈ before) :
    Related plan after (copy destination input source)
      (copy (plan destination) (plan input) target) := by
  apply write_demand plan before after source target destination _ _ related carried safe
  intro demanded
  exact related input (needed demanded)

#print axioms checked
#print axioms write_demand
end SPromote.Transfer
