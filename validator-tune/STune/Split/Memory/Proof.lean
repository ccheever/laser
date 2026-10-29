import STune.Split.Memory.Path
import STune.Split.Memory.FiniteFacts

/-!
[inferred] The memory row follows an independent joint invariant over the
actual clean trace and its frozen tuned projection. Complete output buffers,
including initialized ghosts and untouched tails, are retained bytewise.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge the frozen output-memory row independently.
-/
namespace STune.Split.Memory
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem proof : STune.Split.MemoryRow := by
  intro run
  exact Bytes.output run run.sourceFinal run.targetFinal (final_memory Metadata.checked run)

#print axioms proof
end STune.Split.Memory
