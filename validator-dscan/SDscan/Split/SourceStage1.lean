import SDscan.Split.SourceStage0

/-! [observed] Exact concrete predecessor overlay, without an extensional state-equality adapter.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check the source completion that Run actually requires.
-/
namespace SDscan.Split.SourceStage1
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine ExampleData SDscan.Fetch
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def initial : FragmentV1Machine.State := Reference.state 1 Vacuity.input (Vacuity.target 2)
def final : FragmentV1Machine.State := Word.execute instructions initial

theorem safe : Word.Safe instructions initial := by decide +kernel
theorem checked : decodeCheck (before 1) instructions initial = true := by decide +kernel
theorem inCode : Word.InCode (before 1).toArtifact instructions initial := by decide +kernel
theorem returned : final.machine.pc = initial.entry.machine.x 30 := by decide +kernel
theorem observed : (before 1).machine.observation Vacuity.input final = some observation := by decide +kernel
theorem abi : ABIFrame initial.entry.machine final.machine := by decide +kernel

theorem completion : MachineCompletion (before 1) Vacuity.input initial observation :=
  completeAt (before 1) initial
    (Reference.admitted 1 Vacuity.input (Vacuity.target 2).machine.mem (Vacuity.target 2)
      (Vacuity.contract 2) (Vacuity.machine 2) (Vacuity.entry 2))
    (Reference.artifact 1 Vacuity.input (Vacuity.target 2) (Vacuity.entry 2))
    safe checked inCode returned observed abi

#print axioms completion
end SDscan.Split.SourceStage1
