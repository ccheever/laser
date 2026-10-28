import SClean.SourceRows
import SClean.LinkChunksComplete
import SClean.LinkForms

/-!
[inferred] The complete link-origin certificate has a checked row at every
actual source coordinate. Chunk sizes and coordinate storage are consumed
from their kernel-derived interfaces, not from a producer-side dictionary.
-- @ref LLP 0002.003#34-producers — expose saved-link origin checks on the actual return-matched graph.
-/
namespace SClean.LinkRows
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Demand.proposal Links.proposal

theorem checked (context index : Nat) (contextBound : context < Demand.proposal.frames.size)
    (lower : (Demand.frame context).entry ≤ index) (upper : index < (Demand.frame context).stop) :
    Links.rowCheck (Links.atRow context index) (Demand.rowAt context index) = true := by
  obtain ⟨chunk,offset,rows,rowBound,chunkBound,found,lookup,chunkEq,offsetEq⟩ := SourceRows.stored context index contextBound lower upper
  have checked := LinkChunksComplete.checked chunk chunkBound
  unfold Links.blockCheck at checked
  rw [found] at checked
  cases linkFound : Links.proposal.blocks[chunk]? with
  | none => simp only [linkFound] at checked; contradiction
  | some facts =>
    simp only [linkFound,Bool.and_eq_true,decide_eq_true_eq] at checked
    have factBound : offset < facts.size := by rw [checked.1]; exact rowBound
    have row := Array.all_eq_true.mp checked.2 offset (by simpa using rowBound)
    rw [Array.getElem_range] at row
    simp only [Array.getElem?_eq_getElem factBound,Array.getElem?_eq_getElem rowBound,Option.getD_some] at row
    have actual : Links.atRow context index = facts[offset] := by
      unfold Links.atRow
      change (Links.proposal.blocks[((Demand.frame context).first+index-(Demand.frame context).entry)/64]?.getD #[])
        [((Demand.frame context).first+index-(Demand.frame context).entry)%64]?.getD default = _
      rw [←chunkEq,←offsetEq,linkFound]
      simp only [Option.getD_some,Array.getElem?_eq_getElem factBound]
    simpa only [←lookup,←actual] using row

theorem forms (context index : Nat) (contextBound : context < Demand.proposal.frames.size)
    (lower : (Demand.frame context).entry ≤ index) (upper : index < (Demand.frame context).stop) : Links.forms index = true := by
  have actual := checked context index contextBound lower upper
  have coordinates := SourceRows.row context index contextBound lower upper
  have shape := LinkForms.from_row _ _ actual
  simpa only [coordinates.2.1] using shape

#print axioms checked
end SClean.LinkRows
