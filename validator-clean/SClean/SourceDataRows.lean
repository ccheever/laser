import SClean.SourceRows
import SClean.SourceDataChunksComplete

/-!
[inferred] Every actual source control coordinate has scalar demand disjoint
from LR and saved links. Coordinate coverage turns the bounded chunk facts
into a theorem over real source graph nodes.
-- @ref LLP 0002.003#34-producers — expose checked source data/link separation at graph coordinates.
-/
namespace SClean.SourceDataRows
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Demand.proposal

theorem checked (context index : Nat) (contextBound : context < Demand.proposal.frames.size)
    (lower : (Demand.frame context).entry ≤ index) (upper : index < (Demand.frame context).stop) :
    (Demand.rowAt context index).live.all DataDemand.data = true ∧ (Demand.rowAt context index).out.all DataDemand.data = true := by
  obtain ⟨chunk,offset,rows,rowBound,chunkBound,found,lookup,_chunkEq,_offsetEq⟩ := SourceRows.stored context index contextBound lower upper
  have checked := SourceDataChunksComplete.checked chunk chunkBound
  unfold DataDemand.sourceCheck at checked
  rw [found] at checked
  simp only [Option.getD_some] at checked
  have row := Array.all_eq_true.mp checked offset rowBound
  simpa only [←lookup,Bool.and_eq_true] using row

#print axioms checked
end SClean.SourceDataRows
