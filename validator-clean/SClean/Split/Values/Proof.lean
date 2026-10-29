import SClean.Split.Values.Walk
import SClean.Split.Values.Initial
import SClean.Split.Values.SourceReads

/-!
[inferred] Closed ValuesRow proof over the frozen Run and projection. The
source monitor, checked tables, actual memory reads, and saved-link origins
are discharged within this lane; no other row theorem is imported.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the required actual endpoint value and caller-link row.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem proof : SClean.Split.ValuesRow := by
  intro run
  obtain ⟨cursor⟩ := initial_cursor run
  exact walk run run.instructions (ReferenceEntry.state run.a run.base run.target) run.target cursor
    run.located run.safe run.scope (source_reads run) run.returned

#print axioms proof
end SClean.Split.Values
