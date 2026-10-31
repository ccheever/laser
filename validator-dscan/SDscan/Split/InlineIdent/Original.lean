import SDscan.Split.InlineIdent.Origins.Shaped
import SShape.SourceWitness

/-! [inferred] Recover an actual original shaped execution for every frozen Run.
Its observation is retained separately until the changed helper is simulated.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — predecessor witnesses come from admission and the closed predecessor theorem.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def originalInitial (run : Run 1) : FragmentV1Machine.State :=
  Reference.state 0 run.a (Reference.state 1 run.a run.target)

theorem original_entry (run : Run 1) : ArtifactEntryFor lexerS3 SShape.shapedImage.toArtifact run.a (originalInitial run) := by
  exact Reference.artifact 0 run.a (Reference.state 1 run.a run.target)
    (Reference.artifact 1 run.a run.target run.entry)

theorem original_contract (run : Run 1) : InputContract lexerS3 run.a (originalInitial run).machine.mem := by
  have first := Reference.admitted 1 run.a run.memory run.target run.contract run.machine run.entry
  exact Reference.admitted 0 run.a _ (Reference.state 1 run.a run.target) first
    (Reference.machine 1 run.a run.memory run.target run.machine)
    (Reference.artifact 1 run.a run.target run.entry)

theorem original_machine (run : Run 1) :
    MachineEntry lexerS3 SShape.shapedImage.machine.mem SShape.shapedImage.machine.initialized
      SShape.shapedImage.machine.reg run.a (originalInitial run).machine.mem (originalInitial run) := by
  exact Reference.machine 0 run.a _ (Reference.state 1 run.a run.target)
    (Reference.machine 1 run.a run.memory run.target run.machine)

theorem original_run (run : Run 1) :
    ∃ old : SShape.Run, old.a = run.a ∧ old.target = originalInitial run := by
  obtain ⟨old,input,_memory,target,_ir⟩ := SShape.SourceWitness.paired run.a _ (originalInitial run)
    (original_contract run) (original_machine run) (original_entry run)
  exact ⟨old,input,target⟩

theorem original_registers (run : Run 1) : (originalInitial run).machine.x = run.target.machine.x := rfl

#print axioms original_run
end SDscan.Split.InlineIdent
