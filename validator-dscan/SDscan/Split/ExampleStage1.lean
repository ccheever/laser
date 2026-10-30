import SDscan.Split.ExampleStage0

/-! [observed] One finite empty-input completion, compiled separately to bound memory.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual encoded non-vacuity evidence, independent of open rows.
-/
namespace SDscan.Split.ExampleStage1
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine ExampleData SDscan.Fetch
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem safe : Word.Safe instructions (Vacuity.target 1) := by decide +kernel
theorem checked : decodeCheck (imageAt 1) instructions (Vacuity.target 1) = true := by decide +kernel
theorem inCode : Word.InCode (imageAt 1).toArtifact instructions (Vacuity.target 1) := by decide +kernel
theorem returned : (final 1).machine.pc = (Vacuity.target 1).entry.machine.x 30 := by decide +kernel
theorem observed : (imageAt 1).machine.observation Vacuity.input (final 1) = some observation := by decide +kernel
theorem abi : ABIFrame (Vacuity.target 1).entry.machine (final 1).machine := by decide +kernel

theorem completion : MachineCompletion (imageAt 1) Vacuity.input (Vacuity.target 1) observation :=
  complete 1 safe checked inCode returned observed abi

#print axioms completion
end SDscan.Split.ExampleStage1
