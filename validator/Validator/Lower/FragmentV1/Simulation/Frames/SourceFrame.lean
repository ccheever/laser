import Validator.Lower.FragmentV1.Simulation.Frames.SourceCall

/-!
[inferred] The source half of every successful frame-transfer case preserves
frame declarations, fresh cells, ownership, and the public state. Result
assignment may change caller cells, while a call only adds fresh cells.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — package source preservation for all three frame-transfer forms.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

structure SourceFramePreserved (p : Program) (ir next : Config) : Prop where
  frameShape : ControlContext.FrameShape p next.frame ∧
    ∀ caller ∈ next.callers, ControlContext.FrameShape p caller.frame
  cellShape : ControlContext.CellShape p next
  activeDistinct : (next.frame.function :: next.callers.map (·.frame.function)).Pairwise Ne
  memory : next.state.mem = ir.state.mem
  initialized : next.state.initialized = ir.state.initialized
  accesses : next.state.accesses = ir.state.accesses

theorem source_frame_preserved (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (transfer : FrameTransfer ir) (stepped : step p ir = .next next) :
    SourceFramePreserved p ir next := by
  cases sourceTransfer p ir next transfer stepped with
  | call destinations callee args site tail todo _ =>
    have call := source_call_preserved p candidate image static a ir next s related
      destinations callee args site tail todo stepped
    exact ⟨call.frameShape, call.cellShape, call.activeDistinct, call.memory, call.initialized, call.accesses⟩
  | returned expressions values tail _ _ returned =>
    have effects := returnValues_preserves {ir with todo := tail} next values returned
    exact ⟨returnValues_frameShape p {ir with todo := tail} next values returned related.frameShape.2,
      returnValues_cellShape p {ir with todo := tail} next values returned related.cellShape,
      returnValues_activeDistinct {ir with todo := tail} next values returned related.activeDistinct,
      effects.1, effects.2.1, effects.2.2.1⟩
  | implicit _ _ returned =>
    have effects := returnValues_preserves ir next [] returned
    exact ⟨returnValues_frameShape p ir next [] returned related.frameShape.2,
      returnValues_cellShape p ir next [] returned related.cellShape,
      returnValues_activeDistinct ir next [] returned related.activeDistinct,
      effects.1, effects.2.1, effects.2.2.1⟩

#print axioms source_frame_preserved

end Validator.Lower.FragmentV1.Simulation.Frames
