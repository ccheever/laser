import SClean.Split.Safety.CleanupControlMap

/-!
[inferred] A bounded actual graph node packages the common row coordinates
used by local control and origin rules.
-- @ref LLP 0002.003#34-producers — consume checked graph facts at an actual bounded source coordinate.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Demand.proposal Position.source Links.proposal

structure CleanupNode where
  context : Nat
  index : Nat
  contextBound : context < Demand.proposal.frames.size
  lower : (Demand.frame context).entry ≤ index
  upper : index < (Demand.frame context).stop
  codeBound : index < 8985

def CleanupNode.row (node : CleanupNode) := Demand.rowAt node.context node.index
def CleanupNode.facts (node : CleanupNode) := Links.atRow node.context node.index

theorem CleanupNode.coordinates (node : CleanupNode) : node.row.context = node.context ∧ node.row.index = node.index := by
  have checked := SourceRows.row node.context node.index node.contextBound node.lower node.upper
  exact ⟨checked.1,checked.2.1⟩

theorem CleanupNode.valid (node : CleanupNode) : DemandSound.Valid node.row (Position.source node.index) :=
  DemandSound.valid _ _ (SourceRows.row node.context node.index node.contextBound node.lower node.upper).2.2

theorem CleanupNode.links (node : CleanupNode) : Links.rowCheck node.facts node.row = true :=
  LinkRows.checked node.context node.index node.contextBound node.lower node.upper

theorem CleanupNode.forms (node : CleanupNode) : Links.forms node.index = true :=
  LinkRows.forms node.context node.index node.contextBound node.lower node.upper

theorem CleanupNode.edge (node : CleanupNode) (reachable : node.facts.reachable = true) :
    Links.edgeCheck node.facts node.row (Position.source node.index) = true := by
  have checked := cleanup_edge_check node.facts node.row node.links reachable
  rw [node.coordinates.2] at checked
  exact checked

def CleanupBlock.node (block : CleanupBlock) (offset : Nat) (bound : offset < block.block.source.size) : CleanupNode :=
  let bounds := BlockShapeSound.in_code block.block (cleanup_block_shape block) (cleanup_block_flow block) offset bound
  ⟨block.block.context,block.block.start+offset,(cleanup_block_flow block).context,bounds.1,bounds.2.1,bounds.2.2⟩

end SClean.Split.Safety
