import STune.Split.Values.Trace
import STune.Split.Rows

/-!
[observed] The actual clean source trace has safe read footprints and checked
return continuations. [inferred] Interpreting its accepted recipes therefore
establishes the frozen public-register and restored-link obligations.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the tuned values row on actual projected execution.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem proof : STune.Split.ValuesRow := by
  intro run
  obtain ⟨cursor⟩ := initial_cursor run
  have values := trace_values run run.instructions (Reference.state run.a run.target) run.target cursor
    run.located run.safe (SourceReads.source_reads run) (SourceReads.source_returns run) run.returned
  refine ⟨values.1,values.2.1,?_⟩
  exact values.2.2.trans (congrArg (fun state : Arm64.State => state.x 30) (PathCompletion.snapshot run.a run.target run.entry).2.2).symm

#print axioms proof
end STune.Split.Values
