import SClean.Split.Memory.Cleanup.Path

/-!
[inferred] Closed output-memory row: every token and refusal byte, and its
initialization ghost, agrees after the actual source and projected target
paths finish. Dead private payloads and image bytes remain outside the claim.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge the frozen cleanup memory row without another row's proof.
-/
namespace SClean.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1

theorem proof : SClean.Split.MemoryRow := by
  intro run
  exact output_of_visible run.a run.memory run.contract _ _ (Cleanup.final_memory run)

#print axioms SClean.Split.Memory.proof
end SClean.Split.Memory
