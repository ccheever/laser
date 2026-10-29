import SShape.Split.Memory.Path

/-! [inferred] Complete token capacity and all 240 refusal bytes agree,
including untouched suffixes and initialized ghosts. Private relocated link
payloads are related separately throughout the actual execution proof.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the frozen independent shaped output-memory row.
-/
namespace SShape.Split.Memory
set_option Elab.async false

theorem proof : SShape.Split.MemoryRow := by
  intro run
  exact Bytes.output run run.sourceFinal run.targetFinal (final_memory run)

#print axioms proof
end SShape.Split.Memory
