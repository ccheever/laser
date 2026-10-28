import SClean.Demand

/-!
[inferred] Demand chunks must cover the coordinates consumed by the graph,
not merely contain individually valid rows. Check the concrete frame ranges,
chunk sizes and each frame's context/index coordinates in the kernel.
-- @ref LLP 0002.003#34-producers — bind proposal storage positions to every source control coordinate.
-/
namespace SClean.RowCoverage
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

def rowsShape : Bool := decide (Demand.proposal.rows.size = 135) && (Array.range 135).all (fun chunk =>
  decide ((Demand.proposal.rows[chunk]?.getD #[]).size = min 64 (8625-64*chunk)))

def frameShape (context : Nat) : Bool :=
  decide (context < Demand.proposal.frames.size) &&
  decide ((Demand.frame context).entry ≤ (Demand.frame context).stop) &&
  decide ((Demand.frame context).first+(Demand.frame context).stop-(Demand.frame context).entry ≤ 8625) &&
  (Array.range ((Demand.frame context).stop-(Demand.frame context).entry)).all (fun offset =>
    let row := Demand.rowAt context ((Demand.frame context).entry+offset)
    decide (row.context = context ∧ row.index = (Demand.frame context).entry+offset))

def frameChunk (context chunk : Nat) : Bool :=
  (Array.range (min 64 ((Demand.frame context).stop-(Demand.frame context).entry-64*chunk))).all (fun offset =>
    let index := (Demand.frame context).entry+64*chunk+offset
    let row := Demand.rowAt context index
    decide (row.context = context ∧ row.index = index))

theorem of_chunks (context : Nat)
    (metadata : context < Demand.proposal.frames.size ∧ (Demand.frame context).entry ≤ (Demand.frame context).stop ∧
      (Demand.frame context).first+(Demand.frame context).stop-(Demand.frame context).entry ≤ 8625)
    (chunks : ∀ chunk, chunk < ((Demand.frame context).stop-(Demand.frame context).entry+63)/64 → frameChunk context chunk = true) :
    frameShape context = true := by
  simp only [frameShape,Bool.and_eq_true,decide_eq_true_eq]
  refine ⟨⟨⟨metadata.1,metadata.2.1⟩,metadata.2.2⟩,?_⟩
  apply Array.all_eq_true.mpr
  intro offset bound
  have actualBound : offset < (Demand.frame context).stop-(Demand.frame context).entry := by simpa only [Array.size_range] using bound
  have checked := chunks (offset/64) (by omega)
  unfold frameChunk at checked
  have within : offset%64 < (Array.range (min 64 ((Demand.frame context).stop-(Demand.frame context).entry-64*(offset/64)))).size := by
    simp only [Array.size_range]; omega
  have row := Array.all_eq_true.mp checked (offset%64) within
  rw [Array.getElem_range] at row
  rw [Array.getElem_range]
  have same : (Demand.frame context).entry+64*(offset/64)+offset%64 = (Demand.frame context).entry+offset := by omega
  simpa only [same] using row

set_option maxHeartbeats 0 in
theorem count : Demand.proposal.frames.size = 22 := by decide +kernel

set_option maxHeartbeats 0 in
theorem rows : rowsShape = true := by decide +kernel

end SClean.RowCoverage
