import SClean.Split.Memory.FreshRead

/-!
[inferred] A reference copy retains the same caller definitionally. Its
returning source execution comes from the closed promotion theorem.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — query source safety at an independently admitted placement.
-/
namespace SClean.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure SourceCopy (run : Run) where
  base : Nat
  space : ReferenceEntry.Space run.a base run.target
  observation : Observation
  instructions : List Arm64.Instr
  located : Word.Located SPromote.promotedImage instructions (ReferenceEntry.state run.a base run.target)
  safe : Word.Safe instructions (ReferenceEntry.state run.a base run.target)
  scope : SPromote.AccessClass.Path run.a.frames (BitVec.ofNat 64 base)
    SPromote.Context.proposal.taken instructions (ReferenceEntry.state run.a base run.target)
  returned : (Word.execute instructions (ReferenceEntry.state run.a base run.target)).machine.pc = run.target.machine.x 30
  observed : SPromote.promotedImage.machine.observation (ReferenceEntry.input run.a base)
    (Word.execute instructions (ReferenceEntry.state run.a base run.target)) = some observation
  abi : ABIFrame (ReferenceEntry.state run.a base run.target).entry.machine
    (Word.execute instructions (ReferenceEntry.state run.a base run.target)).machine

def SourceCopy.asRun (run : Run) (copy : SourceCopy run) : Run :=
  ⟨run.a,run.memory,run.target,copy.base,copy.observation,copy.instructions,run.contract,
    run.machine,run.entry,copy.space,copy.located,copy.safe,copy.scope,copy.returned,copy.observed,copy.abi⟩

theorem source_copy_avoiding (run : Run) (address : Addr) :
    ∃ copy : SourceCopy run,
      ¬ InsideImage SPromote.promotedImage.words (BitVec.ofNat 64 copy.base) address := by
  obtain ⟨base,space,outside⟩ := fresh_avoiding run address
  have admitted := ReferenceContract.admitted run.a run.memory run.target
    run.contract run.machine run.entry space
  have machine := ReferenceEntry.machine run.a base run.memory run.target run.machine
  have entry := ReferenceEntry.artifact run.a base run.target space run.entry
  obtain ⟨ir,fuel,result,observation,instructions,started,ran,observed,located,safe,
    scope,returned,machineObserved,abi⟩ :=
    PromotionWitness.paired (ReferenceEntry.input run.a base)
      (ReferenceEntry.state run.a base run.target).machine.mem
      (ReferenceEntry.state run.a base run.target) admitted machine entry
  exact ⟨⟨base,space,observation,instructions,located,safe,scope,returned,machineObserved,abi⟩,outside⟩

#print axioms source_copy_avoiding
end SClean.Split.Memory
