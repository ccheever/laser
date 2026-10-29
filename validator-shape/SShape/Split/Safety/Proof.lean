import SShape.Split.Safety.Trace
import SShape.Split.Safety.NewlineChunk
import SShape.Split.Safety.Macro00Sound
import SShape.Split.Safety.Macro01Sound
import SShape.Split.Safety.Macro02Sound
import SShape.Split.Safety.Macro03Sound

/-!
[inferred] The actual frozen shaped projection is safe for every returning,
safe tuned run admitted by Rows. Each fusion has its own actual-state proof;
ordinary words use checked source effects, memory domains and saved-link origins.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the independent universal shape safety row.
-/
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem chunks (i : Nat) (entry : i = 76 ∨ i = 3362 ∨ i = 3390 ∨ i = 1844 ∨ i = 3934) : ChunkSound i := by
  rcases entry with rfl | rfl | rfl | rfl | rfl
  · exact Newline.sound
  · exact macro_chunk 3362 3376 Macro00.sound (by decide) (by decide +kernel)
  · exact macro_chunk 3390 3413 Macro01.sound (by decide) (by decide +kernel)
  · exact macro_chunk 1844 1867 Macro02.sound (by decide) (by decide +kernel)
  · exact macro_chunk 3934 3967 Macro03.sound (by decide) (by decide +kernel)

theorem proof : SShape.Split.SafetyRow := by
  intro run
  have returned : (Word.execute run.instructions (Reference.state run.a run.target)).machine.pc = run.target.entry.machine.x 30 := by
    have host : run.target.machine.x 30 = run.target.entry.machine.x 30 := by rw [run.entry.canonical]; rfl
    exact run.returned.trans host
  exact trace run chunks run.instructions (Reference.state run.a run.target) run.target
    0 (by decide) (by decide +kernel) (initial_related run) run.located run.safe (Monitor.source run) returned

#print axioms proof
end SShape.Split.Safety
