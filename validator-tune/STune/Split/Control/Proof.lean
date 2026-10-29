import STune.Split.Rows
import STune.Split.Control.Trace
import STune.Split.Control.ReplayFacts
import STune.Split.Control.FlowFacts

/-!
[inferred] The closed control row instantiates semantic trace replay with
kernel-checked local certificates. No other tune row is imported or assumed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close actual target location and host return for every frozen Run.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

theorem proof : ControlRow := by
  intro run
  obtain ⟨history⟩ := initial_history run
  have returned := run.returned
  rw [reference_host run] at returned
  exact trace replay_checked call_member flow_checked run run.instructions (Reference.state run.a run.target) run.target
    history (initial_heap run) (Or.inl (initial_active replay_checked run)) run.located run.safe returned

#print axioms proof
end STune.Split.Control
