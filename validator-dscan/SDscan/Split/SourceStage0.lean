import SDscan.Split.ExampleStage4

/-! [observed] Exact concrete predecessor overlay, without an extensional state-equality adapter.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check the source completion that Run actually requires.
-/
namespace SDscan.Split.SourceStage0
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine ExampleData SDscan.Fetch
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def initial : FragmentV1Machine.State := Reference.state 0 Vacuity.input (Vacuity.target 1)
def final : FragmentV1Machine.State := Word.execute instructions initial

theorem safe : Word.Safe instructions initial := by decide +kernel
theorem checked : decodeCheck (before 0) instructions initial = true := by decide +kernel
theorem inCode : Word.InCode (before 0).toArtifact instructions initial := by decide +kernel
theorem returned : final.machine.pc = initial.entry.machine.x 30 := by decide +kernel
theorem observed : (before 0).machine.observation Vacuity.input final = some observation := by decide +kernel
theorem abi : ABIFrame initial.entry.machine final.machine := by decide +kernel

theorem completion : MachineCompletion (before 0) Vacuity.input initial observation :=
  completeAt (before 0) initial
    (Reference.admitted 0 Vacuity.input (Vacuity.target 1).machine.mem (Vacuity.target 1)
      (Vacuity.contract 1) (Vacuity.machine 1) (Vacuity.entry 1))
    (Reference.artifact 0 Vacuity.input (Vacuity.target 1) (Vacuity.entry 1))
    safe checked inCode returned observed abi

#print axioms completion
end SDscan.Split.SourceStage0
