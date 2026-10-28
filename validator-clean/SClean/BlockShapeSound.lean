import SClean.CertificateSound
import SClean.FlowSound
import SClean.SourceRows
import SClean.DemandSound

/-!
[inferred] Expose the literal block certificate as typed per-row facts. Each
source instruction and target optional instruction is tied to the real image
lookup; source-demand lookup is tied to the block's actual control coordinate.
-- @ref LLP 0002.003#34-producers — connect checked finite tables to authoritative source and target rows.
-/
namespace SClean.BlockShapeSound
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks Demand.proposal Position.source Position.target Position.point Position.kept

theorem values (block : BlockData.Block) (checked : Tables.check block = true) :
    Symbolic.shape block = true ∧ ∃ state, Tables.execute block = some state ∧ Symbolic.outputCheck block (Tables.interpret state) = true := by
  unfold Tables.check at checked
  cases ran : Tables.execute block with
  | none => simp only [ran,Bool.and_false] at checked; contradiction
  | some state =>
    simp only [ran,Bool.and_eq_true] at checked
    exact ⟨checked.1,state,rfl,checked.2⟩

theorem sizes (block : BlockData.Block) (checked : Symbolic.shape block = true) :
    block.source.size = block.stop-block.start ∧ block.target.size = block.source.size ∧ block.afters.size = block.source.size := by
  simp only [Symbolic.shape,Bool.and_eq_true,decide_eq_true_eq] at checked
  exact ⟨checked.1.1.1,checked.1.1.2,checked.1.2⟩

theorem row (block : BlockData.Block) (checked : Symbolic.shape block = true) (offset : Nat) (bound : offset < block.source.size) :
    block.source[offset] = Position.source (block.start+offset) ∧
    block.target[offset]?.getD none = (if Position.kept (block.start+offset) then some (Position.target (Position.point (block.start+offset))) else none) := by
  simp only [Symbolic.shape,Bool.and_eq_true] at checked
  have found := Array.all_eq_true.mp checked.2 offset (by simpa only [Array.size_zipIdx] using bound)
  simpa only [Array.getElem_zipIdx,Nat.zero_add,Bool.and_eq_true,decide_eq_true_eq] using found

set_option maxHeartbeats 0 in
theorem frame_code_bounds : Demand.proposal.frames.all (fun frame => decide (frame.stop ≤ 8985)) = true := by decide +kernel

theorem in_code (block : BlockData.Block) (shape : Symbolic.shape block = true) (flow : FlowSound.Valid block) (offset : Nat) (bound : offset < block.source.size) :
    (Demand.frame block.context).entry ≤ block.start+offset ∧ block.start+offset < (Demand.frame block.context).stop ∧ block.start+offset < 8985 := by
  have size := (sizes block shape).1
  have frameUpper := Array.all_eq_true.mp frame_code_bounds block.context flow.context
  have frameEq : Demand.frame block.context = Demand.proposal.frames[block.context]'flow.context := by
    simp only [Demand.frame,Array.getElem?_eq_getElem flow.context,Option.getD_some]
  rw [←frameEq] at frameUpper
  have upper : (Demand.frame block.context).stop ≤ 8985 := of_decide_eq_true frameUpper
  have lower := flow.lower
  have stop := flow.upper
  omega

theorem source_demand (block : BlockData.Block) (shape : Symbolic.shape block = true) (flow : FlowSound.Valid block) (offset : Nat) (bound : offset < block.source.size) :
    DemandSound.Valid (Demand.rowAt block.context (block.start+offset)) block.source[offset] := by
  have bounds := in_code block shape flow offset bound
  have checked := (SourceRows.row block.context (block.start+offset) flow.context bounds.1 bounds.2.1).2.2
  rw [←(row block shape offset bound).1] at checked
  exact DemandSound.valid _ _ checked

#print axioms source_demand
end SClean.BlockShapeSound
