import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.FlowFunction

/-!
[inferred] After administrative joins, the actual PC supplies the complete
control field removed by DataRel; every other relation field is unchanged.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — finish resumption with full StateRel.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem matches_of_nodeTasks (source : ControlContext.Node) (todo : List Task)
    (tasks : todo.map ControlContext.point = nodeTasks source) : source.matches todo := by
  cases point : source.source with
  | endFunction =>
    simp only [ControlContext.Node.matches, point]
    apply List.map_eq_nil_iff.mp
    simpa only [nodeTasks, point] using tasks
  | _ => simpa only [nodeTasks, ControlContext.Node.matches, point] using tasks

theorem stateRel_of_dataRel_current (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (current : ControlContext.Current p image a ir s) : StateRel p image a ir s := by
  obtain ⟨ghost, related⟩ := data
  exact {
    entryContract := related.entryContract
    rawEntry := related.rawEntry
    artifactEntry := related.artifactEntry
    placed := related.placed
    extent := related.extent
    snapshot := related.snapshot
    publicMemory := related.publicMemory
    publicInitialized := related.publicInitialized
    current := related.current
    callers := related.callers
    control := current.head p image a ir s
    completeControl := current
    suspendedControl := related.suspendedControl
    frameShape := related.frameShape
    cellShape := related.cellShape
    homeStorage := related.homeStorage
    activeDistinct := related.activeDistinct
    savedLinks := (savedLinks_withPC p image a s ghost _ _) ▸ related.savedLinks
    savedHost := related.savedHost
    reserved := related.reserved
    constants := related.constants
    frameBase := related.frameBase
    stack := related.stack }

#print axioms stateRel_of_dataRel_current
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
