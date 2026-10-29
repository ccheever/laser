import SShape.Split.Control.Progress
import SShape.Split.Rows

/-! [inferred] Closed control row for the frozen shaped projection. The
actual returning source trace supplies history, location and source safety;
all target locations, branch choices and the host PC follow from local replay.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the independent shape control premise.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem proof : SShape.Split.ControlRow := by
  intro run
  exact trace_of_deferred run (Boundary run) (boundary_entry run) (boundary_finish run) (progress run)
    run.instructions (Reference.state run.a run.target) run.target (initial_history run)
    (defer_ready _ _ _ (initial_boundary run)) run.located run.safe (run.returned.trans (source_host run))

end SShape.Split.Control
