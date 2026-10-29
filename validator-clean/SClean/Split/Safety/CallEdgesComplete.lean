import SClean.Split.Safety.CallEdgeFacts08
import SClean.Split.Safety.CleanupRowFacts

/-!
[inferred] Complete call-child coverage for the actual cleanup source graph.
-- @ref LLP 0002.003#34-producers — ensure actual calls enter a checked child context.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Demand.proposal Position.source

theorem call_edge_chunk_checked (chunk : Nat) (bound : chunk < 135) : callEdgeChunk chunk = true := by
  have choices : chunk/15 = 0 ∨ chunk/15 = 1 ∨ chunk/15 = 2 ∨ chunk/15 = 3 ∨ chunk/15 = 4 ∨ chunk/15 = 5 ∨ chunk/15 = 6 ∨ chunk/15 = 7 ∨ chunk/15 = 8 := by omega
  rcases choices with c0 | c1 | c2 | c3 | c4 | c5 | c6 | c7 | c8
  · have checked := Array.all_eq_true.mp call_edge_facts_00 (chunk%15) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range,show 0+chunk%15 = chunk by omega] at checked
    exact checked
  · have checked := Array.all_eq_true.mp call_edge_facts_01 (chunk%15) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range,show 15+chunk%15 = chunk by omega] at checked
    exact checked
  · have checked := Array.all_eq_true.mp call_edge_facts_02 (chunk%15) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range,show 30+chunk%15 = chunk by omega] at checked
    exact checked
  · have checked := Array.all_eq_true.mp call_edge_facts_03 (chunk%15) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range,show 45+chunk%15 = chunk by omega] at checked
    exact checked
  · have checked := Array.all_eq_true.mp call_edge_facts_04 (chunk%15) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range,show 60+chunk%15 = chunk by omega] at checked
    exact checked
  · have checked := Array.all_eq_true.mp call_edge_facts_05 (chunk%15) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range,show 75+chunk%15 = chunk by omega] at checked
    exact checked
  · have checked := Array.all_eq_true.mp call_edge_facts_06 (chunk%15) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range,show 90+chunk%15 = chunk by omega] at checked
    exact checked
  · have checked := Array.all_eq_true.mp call_edge_facts_07 (chunk%15) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range,show 105+chunk%15 = chunk by omega] at checked
    exact checked
  · have checked := Array.all_eq_true.mp call_edge_facts_08 (chunk%15) (by simp only [Array.size_range]; omega)
    rw [Array.getElem_range,show 120+chunk%15 = chunk by omega] at checked
    exact checked

theorem cleanup_call_child (context index : Nat) (contextBound : context < Demand.proposal.frames.size)
    (lower : (Demand.frame context).entry ≤ index) (upper : index < (Demand.frame context).stop)
    (offset : Addr) (actual : Position.source index = .branch true offset) :
    ∃ child, Demand.child context index = some child := by
  obtain ⟨chunk,position,rows,within,chunkBound,found,lookup,_,_⟩ := SourceRows.stored context index contextBound lower upper
  have checked := call_edge_chunk_checked chunk chunkBound
  unfold callEdgeChunk at checked
  rw [found] at checked
  have row := Array.all_eq_true.mp checked position within
  rw [←lookup] at row
  have coordinates := SourceRows.row context index contextBound lower upper
  unfold callEdgeRow at row
  rw [coordinates.1,coordinates.2.1,actual] at row
  cases childFound : Demand.child context index with
  | none => rw [childFound] at row; contradiction
  | some child => exact ⟨child,rfl⟩

end SClean.Split.Safety
