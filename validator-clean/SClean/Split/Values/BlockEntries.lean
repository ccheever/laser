import SClean.Split.Values.Certified

/-!
[inferred] Every checked graph block-entry edge selects an actual certified
block; the root certificate has the literal root coordinate.
-- @ref LLP 0002.003#34-producers — select block witnesses without assuming a second graph.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

set_option maxHeartbeats 0 in
theorem initial_block :
    (BlockData.blocks[0]?.getD default).context = 0 ∧ (BlockData.blocks[0]?.getD default).start = 0 := by decide +kernel

theorem certified_start (context index : Nat) (checked : Flow.starts context index = true) :
    ∃ number block rows, Certified number block rows ∧ block.context = context ∧ block.start = index := by
  unfold Flow.starts at checked
  obtain ⟨number,bound,coordinates⟩ := Array.any_eq_true.mp checked
  have numberBound : number < 901 := by rw [BlockCount.count] at bound; exact bound
  obtain ⟨block,rows,facts⟩ := certified number numberBound
  have same : BlockData.blocks[number] = block :=
    Option.some.inj ((Array.getElem?_eq_getElem bound).symm.trans facts.found)
  exact ⟨number,block,rows,facts,by simpa only [same,decide_eq_true_eq] using coordinates⟩

#print axioms certified_start
end SClean.Split.Values
