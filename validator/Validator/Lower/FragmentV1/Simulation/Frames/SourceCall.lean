import Validator.Lower.FragmentV1.Simulation.Frames.CallShape
import Validator.Lower.FragmentV1.Simulation.Frames.Private

/-!
[inferred] All source-side stack invariants for the actual small call step.
The pending call is removed before prepareCall saves its caller continuation;
the input StateRel still describes that pending call at its structural path.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — establish the source half of frame push preservation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem call_step_prepare (p : Program) (ir next : Config) (destinations : List Name)
    (callee : Name) (args : List CallArg) (site : Site) (tail : List Task)
    (todo : ir.todo = .stmt (.call destinations callee args site) :: tail)
    (stepped : step p ir = .next next) :
    prepareCall p {ir with todo := tail} destinations callee args = .ok next := by
  cases prepared : prepareCall p {ir with todo := tail} destinations callee args with
  | error message => simp [step, perform, performStmt, todo, prepared, bind, Except.bind] at stepped
  | ok result =>
    have same : result = next := by
      simpa [step, perform, performStmt, todo, prepared, bind, Except.bind, pure, Except.pure] using stepped
    exact congrArg Except.ok same

structure SourceCallPreserved (p : Program) (ir next : Config) : Prop where
  frameShape : ControlContext.FrameShape p next.frame ∧
    ∀ caller ∈ next.callers, ControlContext.FrameShape p caller.frame
  cellShape : ControlContext.CellShape p next
  activeDistinct : (next.frame.function :: next.callers.map (·.frame.function)).Pairwise Ne
  oldCells : ∀ cell, cell < ir.state.nextCell → next.state.cells cell = ir.state.cells cell
  memory : next.state.mem = ir.state.mem
  initialized : next.state.initialized = ir.state.initialized
  accesses : next.state.accesses = ir.state.accesses

theorem source_call_preserved (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (destinations : List Name) (callee : Name) (args : List CallArg) (site : Site)
    (tail : List Task) (todo : ir.todo = .stmt (.call destinations callee args site) :: tail)
    (stepped : step p ir = .next next) : SourceCallPreserved p ir next := by
  have prepared := call_step_prepare p ir next destinations callee args site tail todo stepped
  have privateArgs := current_call_not_private p candidate image static a ir s related
    destinations callee args site tail todo
  have frames := prepareCall_frameShape p candidate image static a {ir with todo := tail} next s related
    destinations callee args prepared privateArgs
  have aliases := prepareCall_aliases p candidate image static a {ir with todo := tail} next s related
    destinations callee args prepared
  have effects := prepareCall_preserves p {ir with todo := tail} next destinations callee args prepared
  exact {
    frameShape := frames
    cellShape := prepareCall_cellShape p {ir with todo := tail} next destinations callee args prepared related.cellShape
    activeDistinct := prepareCall_activeDistinct p {ir with todo := tail} next destinations callee args prepared
      related.activeDistinct
    oldCells := aliases.2
    memory := effects.1
    initialized := effects.2.1
    accesses := effects.2.2.1 }

#print axioms source_call_preserved

end Validator.Lower.FragmentV1.Simulation.Frames
