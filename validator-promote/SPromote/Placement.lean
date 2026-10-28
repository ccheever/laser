import Std

/-!
[inferred] Generic live-value placement. The allocator supplies a plan; the
checker proves only the finite local facts needed to preserve that plan.
This module does not claim that an Arm64 image implements these assignments.
-- @ref LLP 0002.003#118-s4-the-route — shared-register placement needs a new live relation rather than the old whole-function uniqueness rule.
-/
namespace SPromote.Placement

abbrev Store (Location Value : Type) := Location → Value

def write [DecidableEq Location] (s : Store Location Value)
    (destination : Location) (value : Value) : Store Location Value :=
  fun q => if q = destination then value else s q

@[simp] theorem write_same [DecidableEq Location] (s : Store Location Value)
    (destination : Location) (value : Value) : write s destination value destination = value := by
  simp [write]

@[simp] theorem write_other [DecidableEq Location] (s : Store Location Value)
    (destination q : Location) (value : Value) (different : q ≠ destination) :
    write s destination value q = s q := by
  simp [write, different]

/-- Dead source locations impose no constraint, including undefined cells. -/
def Related (plan : Source → Target) (live : List Source)
    (source : Store Source Value) (target : Store Target Value) : Prop :=
  ∀ q ∈ live, source q = target (plan q)

theorem related_mono (plan : Source → Target) (small large : List Source)
    (source : Store Source Value) (target : Store Target Value)
    (subset : ∀ q ∈ small, q ∈ large) (related : Related plan large source target) :
    Related plan small source target := fun q member => related q (subset q member)

theorem reads_eq (plan : Source → Target) (live inputs : List Source)
    (source : Store Source Value) (target : Store Target Value)
    (subset : ∀ q ∈ inputs, q ∈ live) (related : Related plan live source target) :
    inputs.map source = (inputs.map plan).map target := by
  rw [List.map_map]
  apply List.map_congr_left
  intro q member
  exact related q (subset q member)

/-- A write cannot overwrite another value that survives this boundary. -/
def WriteSafe (plan : Source → Target) (destination : Source) (out : List Source) : Prop :=
  ∀ q ∈ out, q ≠ destination → plan q ≠ plan destination

theorem write_sound [DecidableEq Source] [DecidableEq Target]
    (plan : Source → Target) (before after : List Source)
    (source : Store Source Value) (target : Store Target Value)
    (destination : Source) (value : Value)
    (related : Related plan before source target)
    (carried : ∀ q ∈ after, q ≠ destination → q ∈ before)
    (safe : WriteSafe plan destination after) :
    Related plan after (write source destination value) (write target (plan destination) value) := by
  intro q member
  by_cases equal : q = destination
  · subst q
    simp
  · rw [write_other _ _ _ _ equal, write_other _ _ _ _ (safe q member equal)]
    exact related q (carried q member equal)

def copy [DecidableEq Location] (destination input : Location)
    (state : Store Location Value) : Store Location Value :=
  write state destination (state input)

theorem copy_sound [DecidableEq Source] [DecidableEq Target]
    (plan : Source → Target) (before after : List Source)
    (source : Store Source Value) (target : Store Target Value)
    (destination input : Source) (inputLive : input ∈ before)
    (related : Related plan before source target)
    (carried : ∀ q ∈ after, q ≠ destination → q ∈ before)
    (safe : WriteSafe plan destination after) :
    Related plan after (copy destination input source)
      (copy (plan destination) (plan input) target) := by
  unfold copy
  rw [← related input inputLive]
  exact write_sound plan before after source target destination _ related carried safe

structure Assignment (Location Value : Type) where
  destination : Location
  inputs : List Location
  evaluate : List Value → Value

def Assignment.run [DecidableEq Location] (assignment : Assignment Location Value)
    (state : Store Location Value) : Store Location Value :=
  write state assignment.destination (assignment.evaluate (assignment.inputs.map state))

def Assignment.rename (plan : Source → Target) (assignment : Assignment Source Value) :
    Assignment Target Value :=
  ⟨plan assignment.destination, assignment.inputs.map plan, assignment.evaluate⟩

structure AssignmentValid (plan : Source → Target) (before after : List Source)
    (assignment : Assignment Source Value) : Prop where
  inputsLive : ∀ q ∈ assignment.inputs, q ∈ before
  carried : ∀ q ∈ after, q ≠ assignment.destination → q ∈ before
  safe : WriteSafe plan assignment.destination after

def assignmentCheck [DecidableEq Source] [DecidableEq Target]
    (plan : Source → Target) (before after : List Source)
    (assignment : Assignment Source Value) : Bool :=
  assignment.inputs.all (fun q => before.contains q) &&
  after.all (fun q => decide (q = assignment.destination) || before.contains q) &&
  after.all (fun q => decide (q = assignment.destination) || decide (plan q ≠ plan assignment.destination))

theorem assignmentCheck_sound [DecidableEq Source] [DecidableEq Target]
    (plan : Source → Target) (before after : List Source)
    (assignment : Assignment Source Value)
    (checked : assignmentCheck plan before after assignment = true) :
    AssignmentValid plan before after assignment := by
  simp only [assignmentCheck, Bool.and_eq_true, List.all_eq_true] at checked
  refine ⟨?_, ?_, ?_⟩
  · intro q member
    exact List.contains_iff_mem.mp (checked.1.1 q member)
  · intro q member different
    have h := checked.1.2 q member
    simpa only [different, decide_false, Bool.false_or, List.contains_iff_mem] using h
  · intro q member different
    have h := checked.2 q member
    simpa only [different, decide_false, Bool.false_or, decide_eq_true_eq] using h

theorem assignment_sound [DecidableEq Source] [DecidableEq Target]
    (plan : Source → Target) (before after : List Source)
    (assignment : Assignment Source Value)
    (source : Store Source Value) (target : Store Target Value)
    (valid : AssignmentValid plan before after assignment)
    (related : Related plan before source target) :
    Related plan after (assignment.run source) ((assignment.rename plan).run target) := by
  have reads := reads_eq plan before assignment.inputs source target valid.inputsLive related
  unfold Assignment.run Assignment.rename
  rw [← reads]
  exact write_sound plan before after source target assignment.destination _ related valid.carried valid.safe

theorem assignment_checked [DecidableEq Source] [DecidableEq Target]
    (plan : Source → Target) (before after : List Source)
    (assignment : Assignment Source Value)
    (source : Store Source Value) (target : Store Target Value)
    (checked : assignmentCheck plan before after assignment = true)
    (related : Related plan before source target) :
    Related plan after (assignment.run source) ((assignment.rename plan).run target) :=
  assignment_sound plan before after assignment source target
    (assignmentCheck_sound plan before after assignment checked) related

theorem observe_checked [DecidableEq Source] (plan : Source → Target)
    (live inputs : List Source) (source : Store Source Value) (target : Store Target Value)
    (checked : inputs.all (fun q => live.contains q) = true)
    (related : Related plan live source target) :
    inputs.map source = (inputs.map plan).map target := by
  apply reads_eq plan live inputs source target _ related
  intro q member
  exact List.contains_iff_mem.mp (List.all_eq_true.mp checked q member)

#print axioms assignment_checked
end SPromote.Placement
