import SDscan.Split.ExampleStage1

/-! [observed] One finite empty-input completion, compiled separately to bound memory.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual encoded non-vacuity evidence, independent of open rows.
-/
namespace SDscan.Split.ExampleStage2
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine ExampleData SDscan.Fetch
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem safe : Word.Safe instructions (Vacuity.target 2) := by decide +kernel
theorem checked : decodeCheck (imageAt 2) instructions (Vacuity.target 2) = true := by decide +kernel
theorem inCode : Word.InCode (imageAt 2).toArtifact instructions (Vacuity.target 2) := by decide +kernel
theorem returned : (final 2).machine.pc = (Vacuity.target 2).entry.machine.x 30 := by decide +kernel
theorem observed : (imageAt 2).machine.observation Vacuity.input (final 2) = some observation := by decide +kernel
theorem abi : ABIFrame (Vacuity.target 2).entry.machine (final 2).machine := by decide +kernel

theorem completion : MachineCompletion (imageAt 2) Vacuity.input (Vacuity.target 2) observation :=
  complete 2 safe checked inCode returned observed abi

#print axioms completion
end SDscan.Split.ExampleStage2
