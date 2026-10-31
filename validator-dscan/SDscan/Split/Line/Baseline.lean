import SDscan.Split.Line.Source
import SShape.SourceWitness
import SShape.Headline

/-! [inferred] An admitted scalar shaped caller can be reconstructed from
any frozen line Run without assuming one of the other dscan rows. Relating
its prefixes to the before-3 trace remains a separate semantic obligation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — reconstruct the independent proved predecessor before attempting prefix inheritance.
-/
namespace SDscan.Split.Line
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

namespace Baseline

def third (run : Run 3) := Reference.state 3 run.a run.target
def second (run : Run 3) := Reference.state 2 run.a (third run)
def first (run : Run 3) := Reference.state 1 run.a (second run)
def scalar (run : Run 3) := Reference.state 0 run.a (first run)

theorem admitted (run : Run 3) :
    InputContract lexerS3 run.a (scalar run).machine.mem ∧
    MachineEntry lexerS3 SShape.shapedImage.machine.mem SShape.shapedImage.machine.initialized
      SShape.shapedImage.machine.reg run.a (scalar run).machine.mem (scalar run) ∧
    ArtifactEntryFor lexerS3 SShape.shapedImage.toArtifact run.a (scalar run) := by
  have entry3 := Reference.artifact 3 run.a run.target run.entry
  have machine3 := Reference.machine 3 run.a run.memory run.target run.machine
  have contract3 := Reference.admitted 3 run.a run.memory run.target run.contract run.machine run.entry
  have entry2 := Reference.artifact 2 run.a (third run) entry3
  have machine2 := Reference.machine 2 run.a (third run).machine.mem (third run) machine3
  have contract2 := Reference.admitted 2 run.a (third run).machine.mem (third run) contract3 machine3 entry3
  have entry1 := Reference.artifact 1 run.a (second run) entry2
  have machine1 := Reference.machine 1 run.a (second run).machine.mem (second run) machine2
  have contract1 := Reference.admitted 1 run.a (second run).machine.mem (second run) contract2 machine2 entry2
  have entry0 := Reference.artifact 0 run.a (first run) entry1
  have machine0 := Reference.machine 0 run.a (first run).machine.mem (first run) machine1
  have contract0 := Reference.admitted 0 run.a (first run).machine.mem (first run) contract1 machine1 entry1
  exact ⟨contract0,machine0,entry0⟩

theorem witness (run : Run 3) : ∃ old : SShape.Run,
    old.a = run.a ∧ old.target = scalar run := by
  have facts := admitted run
  obtain ⟨old,input,_memory,target,_rest⟩ := SShape.SourceWitness.paired run.a (scalar run).machine.mem (scalar run)
    facts.1 facts.2.1 facts.2.2
  exact ⟨old,input,target⟩

theorem completion (run : Run 3) : ∃ old : SShape.Run,
    old.a = run.a ∧ old.target = scalar run ∧
    Word.Located SShape.shapedImage old.shaped old.target ∧ Word.Safe old.shaped old.target ∧
    old.targetFinal.machine.pc = old.target.entry.machine.x 30 := by
  obtain ⟨old,input,target⟩ := witness run
  have control := SShape.Split.Control.proof old
  exact ⟨old,input,target,control.1,SShape.Split.Safety.proof old,control.2⟩

#print axioms witness
#print axioms completion
end Baseline
end SDscan.Split.Line
