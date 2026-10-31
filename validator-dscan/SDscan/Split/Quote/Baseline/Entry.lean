import SDscan.Split.Quote.Source
import SShape.SourceWitness

/-! [inferred] A real shaped entry witness exists for every frozen quote
Run. It is a starting point for a prefix bridge, not evidence that an
arbitrary stage-2 prefix has the shaped execution's memory provenance.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — separate admission of the baseline from actual prefix correspondence.
-/
namespace SDscan.Split.Quote.Baseline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def initial (run : Run 2) : FragmentV1Machine.State :=
  Reference.state 0 run.a (Reference.state 1 run.a (sourceInitial run))

theorem entry (run : Run 2) : ArtifactEntryFor lexerS3 SShape.shapedImage.toArtifact run.a (initial run) := by
  exact Reference.artifact 0 run.a (Reference.state 1 run.a (sourceInitial run))
    (Reference.artifact 1 run.a (sourceInitial run) (Reference.artifact 2 run.a run.target run.entry))

theorem contract (run : Run 2) : InputContract lexerS3 run.a (initial run).machine.mem := by
  have secondEntry := Reference.artifact 2 run.a run.target run.entry
  have secondMachine := Reference.machine 2 run.a run.memory run.target run.machine
  have secondContract := Reference.admitted 2 run.a run.memory run.target run.contract run.machine run.entry
  have firstEntry := Reference.artifact 1 run.a (sourceInitial run) secondEntry
  have firstMachine := Reference.machine 1 run.a (sourceInitial run).machine.mem (sourceInitial run) secondMachine
  have firstContract := Reference.admitted 1 run.a (sourceInitial run).machine.mem (sourceInitial run) secondContract secondMachine secondEntry
  exact Reference.admitted 0 run.a (Reference.state 1 run.a (sourceInitial run)).machine.mem
    (Reference.state 1 run.a (sourceInitial run)) firstContract firstMachine firstEntry

theorem machine (run : Run 2) :
    MachineEntry lexerS3 SShape.shapedImage.machine.mem SShape.shapedImage.machine.initialized
      SShape.shapedImage.machine.reg run.a (initial run).machine.mem (initial run) := by
  exact Reference.machine 0 run.a (Reference.state 1 run.a (sourceInitial run)).machine.mem
    (Reference.state 1 run.a (sourceInitial run))
    (Reference.machine 1 run.a (sourceInitial run).machine.mem (sourceInitial run)
      (Reference.machine 2 run.a run.memory run.target run.machine))

theorem initial_run (run : Run 2) : ∃ old : SShape.Run, old.a = run.a ∧ old.target = initial run := by
  obtain ⟨old,input,_memory,target,_ir⟩ := SShape.SourceWitness.paired run.a (initial run).machine.mem (initial run)
    (contract run) (machine run) (entry run)
  exact ⟨old,input,target⟩

theorem registers (run : Run 2) : (initial run).machine.x = (sourceInitial run).machine.x := rfl

#print axioms initial_run
end SDscan.Split.Quote.Baseline
