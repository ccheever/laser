import SDscan.Split.SourceStage1

/-! [observed] Exact concrete predecessor overlay, without an extensional state-equality adapter.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check the source completion that Run actually requires.
-/
namespace SDscan.Split.SourceStage2
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine ExampleData SDscan.Fetch
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def initial : FragmentV1Machine.State := Reference.state 2 Vacuity.input (Vacuity.target 3)
def final : FragmentV1Machine.State := Word.execute instructions initial

theorem safe : Word.Safe instructions initial := by decide +kernel
theorem checked : decodeCheck (before 2) instructions initial = true := by decide +kernel
theorem inCode : Word.InCode (before 2).toArtifact instructions initial := by decide +kernel
theorem returned : final.machine.pc = initial.entry.machine.x 30 := by decide +kernel
theorem observed : (before 2).machine.observation Vacuity.input final = some observation := by decide +kernel
theorem abi : ABIFrame initial.entry.machine final.machine := by decide +kernel

theorem completion : MachineCompletion (before 2) Vacuity.input initial observation :=
  completeAt (before 2) initial
    (Reference.admitted 2 Vacuity.input (Vacuity.target 3).machine.mem (Vacuity.target 3)
      (Vacuity.contract 3) (Vacuity.machine 3) (Vacuity.entry 3))
    (Reference.artifact 2 Vacuity.input (Vacuity.target 3) (Vacuity.entry 3))
    safe checked inCode returned observed abi

#print axioms completion
end SDscan.Split.SourceStage2
