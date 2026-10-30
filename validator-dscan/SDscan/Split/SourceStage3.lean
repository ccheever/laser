import SDscan.Split.SourceStage2

/-! [observed] Exact concrete predecessor overlay, without an extensional state-equality adapter.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check the source completion that Run actually requires.
-/
namespace SDscan.Split.SourceStage3
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine ExampleData SDscan.Fetch
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def initial : FragmentV1Machine.State := Reference.state 3 Vacuity.input (Vacuity.target 4)
def final : FragmentV1Machine.State := Word.execute instructions initial

theorem safe : Word.Safe instructions initial := by decide +kernel
theorem checked : decodeCheck (before 3) instructions initial = true := by decide +kernel
theorem inCode : Word.InCode (before 3).toArtifact instructions initial := by decide +kernel
theorem returned : final.machine.pc = initial.entry.machine.x 30 := by decide +kernel
theorem observed : (before 3).machine.observation Vacuity.input final = some observation := by decide +kernel
theorem abi : ABIFrame initial.entry.machine final.machine := by decide +kernel

theorem completion : MachineCompletion (before 3) Vacuity.input initial observation :=
  completeAt (before 3) initial
    (Reference.admitted 3 Vacuity.input (Vacuity.target 4).machine.mem (Vacuity.target 4)
      (Vacuity.contract 4) (Vacuity.machine 4) (Vacuity.entry 4))
    (Reference.artifact 3 Vacuity.input (Vacuity.target 4) (Vacuity.entry 4))
    safe checked inCode returned observed abi

#print axioms completion
end SDscan.Split.SourceStage3
