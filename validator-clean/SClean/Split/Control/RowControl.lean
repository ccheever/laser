import SClean.Split.Control.ControlRoutes
import SClean.Split.Control.CursorFacts
import SClean.Split.Control.MemorySteps
import SClean.Split.Control.Origins

/-!
[inferred] Actual non-call control execution preserves every component of
the local control invariant and selects its real checked graph outcome.
-- @ref LLP 0002.003#34-producers — package the concrete control row for source-trace induction.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def nextSources {run : Run} (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State) :
    Placement run → FragmentV1Machine.State :=
  fun placement => Word.exec (Position.source cursor.index) (sources placement)

def nextTarget (cursor : Cursor) (target : FragmentV1Machine.State) : FragmentV1Machine.State :=
  optional (selected cursor.index) target

theorem nextSources_instruction {run : Run} (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (instruction : Arm64.Instr) (actual : Position.source cursor.index = instruction) :
    nextSources cursor sources = (fun placement => Word.exec instruction (sources placement)) := by
  funext placement
  change Word.exec (Position.source cursor.index) (sources placement) = _
  rw [actual]

structure RowInvariant (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) : Prop where
  heap : Heap run sources target
  pcs : PCs run cursor.index sources target
  origins : Origins run cursor.block.context cursor.index sources target
  meaning : Meaning run cursor.row.live cursor.targetRow.live (Tables.interpret cursor.before) sources target

structure RawResult (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (result : Symbolic.Pair) : Prop where
  heap : Heap run (nextSources cursor sources) (nextTarget cursor target)
  meaning : Meaning run cursor.row.out cursor.targetRow.out result (nextSources cursor sources) (nextTarget cursor target)
  origins : AfterOrigins run (Links.atRow cursor.block.context cursor.index) cursor.row (Position.source cursor.index)
    (nextSources cursor sources) (nextTarget cursor target)
  outcome : Routed run cursor.row (nextSources cursor sources) (nextTarget cursor target) ∨
    Finished run (nextSources cursor sources) (nextTarget cursor target)

structure RowResult (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (after : Tables.State) : Prop where
  heap : Heap run (nextSources cursor sources) (nextTarget cursor target)
  meaning : Meaning run cursor.row.out cursor.targetRow.out (Tables.interpret after) (nextSources cursor sources) (nextTarget cursor target)
  origins : AfterOrigins run (Links.atRow cursor.block.context cursor.index) cursor.row (Position.source cursor.index)
    (nextSources cursor sources) (nextTarget cursor target)
  outcome : Routed run cursor.row (nextSources cursor sources) (nextTarget cursor target) ∨
    Finished run (nextSources cursor sources) (nextTarget cursor target)

theorem reify_result (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (result : Symbolic.Pair) (raw : RawResult run cursor sources target result) :
    RowResult run cursor sources target (Tables.reify (Tables.keys cursor.block) result) :=
  ⟨raw.heap,cursor.reify_meaning run result _ _ raw.meaning,raw.origins,raw.outcome⟩

theorem noncall_stores (instruction : Arm64.Instr) (control : ControlRows.NonCall instruction)
    (state : Arm64.State) : Arm64.Conformance.stores instruction state = [] := by
  cases control <;> rfl

theorem heap_no_stores (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (heap : Heap run sources target) (pc : PCs run cursor.index sources target)
    (sourceNone : ∀ state, Arm64.Conformance.stores (Position.source cursor.index) state = [])
    (targetNone : ∀ candidate ∈ (selected cursor.index).toList, ∀ state, Arm64.Conformance.stores candidate state = []) :
    Heap run (nextSources cursor sources) (nextTarget cursor target) := by
  have memory := no_stores_memory run sources target heap (Position.source cursor.index) (selected cursor.index) sourceNone targetNone
  apply heap_advance run sources target heap cursor.index cursor.bounds.2.2 pc.1 memory
  intro instruction selectedEq base bytes stored
  have member : instruction ∈ (selected cursor.index).toList := by rw [selectedEq]; exact List.mem_singleton_self _
  rw [targetNone instruction member] at stored
  contradiction

theorem noncall_checked (index : Nat) (after : List Nat) (instruction : Arm64.Instr)
    (target : Option Arm64.Instr) (values result : Symbolic.Pair)
    (control : ControlRows.NonCall instruction) (checked : Symbolic.step index after instruction target values = some result) :
    Symbolic.branchCheck index instruction target values = true ∧ result = values := by
  cases control
  all_goals
    change (if Symbolic.branchCheck index _ target values then some values else none) = some result at checked
    split at checked
    · rename_i accepted
      exact ⟨accepted,(Option.some.inj checked).symm⟩
    · contradiction

theorem row_control (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (result : Symbolic.Pair) (control : ControlRows.NonCall (Position.source cursor.index))
    (checked : Symbolic.step cursor.index cursor.row.out (Position.source cursor.index) (selected cursor.index)
      (Tables.interpret cursor.before) = some result) :
    RawResult run cursor sources target result := by
  obtain ⟨accepted,same⟩ := noncall_checked cursor.index cursor.row.out (Position.source cursor.index)
    (selected cursor.index) (Tables.interpret cursor.before) result control checked
  subst result
  have route := control_routes run sources target cursor.block.context cursor.index cursor.bounds.2.2
    cursor.row cursor.targetRow cursor.nextDemand cursor.coordinates.1 cursor.coordinates.2 invariant.pcs invariant.origins
    cursor.links (Position.source cursor.index) rfl control cursor.source_valid cursor.target_checked
    (Tables.interpret cursor.before) invariant.meaning accepted
  have memory := no_stores_memory run sources target invariant.heap (Position.source cursor.index) (selected cursor.index)
    (noncall_stores _ control) (fun candidate member => noncall_stores candidate (route.2 candidate member))
  refine ⟨?_,?_,?_,route.1⟩
  · apply heap_advance run sources target invariant.heap cursor.index cursor.bounds.2.2 invariant.pcs.1 memory
    intro instruction selectedEq base bytes stored
    have member : instruction ∈ (selected cursor.index).toList := by rw [selectedEq]; exact List.mem_singleton_self _
    rw [noncall_stores instruction (route.2 instruction member)] at stored
    contradiction
  · exact noncall_meaning run sources target cursor.row cursor.targetRow cursor.nextDemand (Position.source cursor.index)
      (selected cursor.index) (Tables.interpret cursor.before) invariant.meaning cursor.source_valid.checked cursor.target_checked control route.2
  · exact noncall_origins run cursor.block.context cursor.index sources target invariant.origins cursor.row
      (Position.source cursor.index) (selected cursor.index) control route.2

#print axioms row_control
end SClean.Split.Control
