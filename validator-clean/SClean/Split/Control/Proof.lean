import SClean.Split.Control.Trace

/-!
[inferred] Closed control row for the frozen source-PC projection. Its
proof uses only independently closed local helpers in this directory and
pre-existing certified source semantics, not another split row's proof.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — establish the actual located clean path and its host return.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem proof : SClean.Split.ControlRow := by
  intro run
  exact trace run run.instructions (reference run) run.target (initial_heap run)
    (Or.inl (initial_active run)) run.located (run.returned.trans (host_initial run).symm)

#print axioms SClean.Split.Control.proof
end SClean.Split.Control
