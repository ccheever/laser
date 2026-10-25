import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.Parameters
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.SourceState

/-!
[inferred] Source argument evaluation sees the caller's unchanged cells.
Supplied names and undefined unsupplied cells are tracked through the actual
left-to-right preparation, independently of any encoded execution theorem.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve argument snapshots and fresh uninitialized locals.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem frame_read_cells (frame : Frame) (left right : State)
    (same : ∀ binding ∈ frame.bindings, left.cells binding.cell = right.cells binding.cell)
    (name : Name) : frame.read left name = frame.read right name := by
  cases found : frame.binding name with
  | error message => simp only [Frame.read, found, bind, Except.bind]
  | ok binding =>
    simp only [Frame.read, found, bind, Except.bind,
      same binding (binding_member frame name binding found)]

mutual
theorem eval_cells (frame : Frame) (left right : State)
    (same : ∀ binding ∈ frame.bindings, left.cells binding.cell = right.cells binding.cell)
    (expr : Expr) : Showcase.FragmentV1.eval frame left expr = Showcase.FragmentV1.eval frame right expr := by
  cases expr with
  | «local» name => exact frame_read_cells frame left right same name
  | lit value | len name => rfl
  | unary op sign arg | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
    all_goals simp only [Showcase.FragmentV1.eval, eval_cells frame left right same arg]
  | binary op sign lhs rhs | andThen lhs rhs | orElse lhs rhs | safe op sign lhs rhs lo hi =>
    all_goals simp only [Showcase.FragmentV1.eval,
      eval_cells frame left right same lhs, eval_cells frame left right same rhs]
  | lane op args => simp only [Showcase.FragmentV1.eval, evalList_cells frame left right same args]
termination_by structural expr

theorem evalList_cells (frame : Frame) (left right : State)
    (same : ∀ binding ∈ frame.bindings, left.cells binding.cell = right.cells binding.cell)
    (exprs : List Expr) : evalList frame left exprs = evalList frame right exprs := by
  cases exprs with
  | nil => rfl
  | cons expr rest =>
    simp only [evalList, eval_cells frame left right same expr, evalList_cells frame left right same rest]
termination_by structural exprs
end

theorem prepareArg_supplied (caller : Frame) (before after : Prepared) (param : Param) (arg : CallArg)
    (run : prepareArg caller before param arg = .ok after) :
    ∀ name, name ∈ after.supplied ↔ name ∈ parameterNames param ∨ name ∈ before.supplied := by
  cases argumentTransfer caller before after param arg run with
  | value name expr value state unsupplied evaluated written =>
    intro actual
    simp only [parameterNames, List.mem_cons, List.not_mem_nil, or_false]
  | inout names actuals targets sources first source target arity head unreserved unshared unsupplied typed =>
    intro actual
    simp only [parameterNames, List.mem_append]
  | buffer spec actual buffer source layout writable unreserved unshared unsupplied =>
    intro name
    simp only [parameterNames, List.not_mem_nil, false_or]

theorem prepareArgs_supplied (caller : Frame) (before after : Prepared)
    (params : List Param) (args : List CallArg)
    (run : prepareArgs caller before params args = .ok after) :
    ∀ name, name ∈ after.supplied ↔ name ∈ params.flatMap parameterNames ∨ name ∈ before.supplied := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases run; intro name; simp
    | cons arg args => simp [prepareArgs] at run
  | cons param params ih =>
    cases args with
    | nil => simp [prepareArgs] at run
    | cons arg args =>
      cases first : prepareArg caller before param arg with
      | error message => simp [prepareArgs, first, bind, Except.bind] at run
      | ok middle =>
        have last : prepareArgs caller middle params args = .ok after := by
          simpa only [prepareArgs, first, bind, Except.bind] using run
        intro name
        rw [ih middle args last name, prepareArg_supplied caller before middle param arg first name]
        simp only [List.flatMap_cons, List.mem_append]
        simp only [or_assoc, or_left_comm]

def UnsuppliedUndefined (prepared : Prepared) : Prop :=
  ∀ binding ∈ prepared.callee.bindings, binding.decl.name ∉ prepared.supplied →
    prepared.state.cells binding.cell = none

theorem allocate_unsupplied (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s) (fn : Function)
    (frame : Frame) (state : State) (run : allocateFrame fn ir.state = .ok (frame, state)) :
    UnsuppliedUndefined {callee := frame, state} := by
  intro binding member _
  have lower := (allocateFrame_cell_bounds fn ir.state state frame run binding member).1
  have effect := (allocateFrame_effect fn ir.state frame state run).2.2.2
  rw [effect]
  exact related.cellShape.2.1 binding.cell lower

#print axioms eval_cells
#print axioms prepareArgs_supplied
#print axioms allocate_unsupplied
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
