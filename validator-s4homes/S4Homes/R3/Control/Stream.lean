import S4Homes.R3.Functions
import S4Homes.R3.ResolverTransport
import S4Homes.R3.Control.Labels
import Validator.Lower.FragmentV1.Simulation.Statements.GlobalNodes

/-!
[observed] The configured symbolic resolution comes from successful compilation.
S3's node and item resolver lemmas transport through ResolverTransport.
-- @ref LLP 0002.003#118-s4-the-route — derive actual control metadata without a legacy certificate.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements
set_option backward.isDefEq.respectTransparency false

structure Stream (image : Image) where
  symbolic : BuildState
  labels : Labels
  allLabels : Labels
  endByte : Nat
  gathered : gatherLabels symbolic.items 0 {} = .ok (labels, endByte)
  instructions : resolveItems labels allLabels symbolic.items 0 = .ok image.intentions
  nodes : symbolic.nodes.mapM (resolveNode labels) = .ok image.nodes

theorem static_stream {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : R3.Static p candidate image) :
    ∃ stream : Stream image, S4Homes.lowerProgram nozeroWide p image.allocation = .ok stream.symbolic := by
  obtain ⟨symbolic, labels, bytes, all, lowered, gathered, resolved, nodes, _⟩ := static_resolution h
  exact ⟨⟨symbolic, labels, all, bytes, gathered, resolved, nodes⟩, lowered⟩

theorem resolveNode_key {labels : Labels} {symbolic : SymbolicNode} {node : NodeBoundary}
    (h : resolveNode labels symbolic = .ok node) :
    resolvedKey node = (symbolic.function, symbolic.path, symbolic.source) := by
  exact Simulation.Statements.resolveNode_key (symbolic := toS3Node symbolic)
    (by simpa only [resolveNode_transport] using h)

theorem resolveNode_start {labels : Labels} {symbolic : SymbolicNode} {node : NodeBoundary}
    (h : resolveNode labels symbolic = .ok node) :
    labels.get? symbolic.startLabel = some node.code.startByte := by
  exact Simulation.Statements.resolveNode_start (symbolic := toS3Node symbolic)
    (by simpa only [resolveNode_transport] using h)

theorem itemBytes_append (first second : List Item) :
    itemBytes (first++second) = itemBytes first + itemBytes second := by
  induction first with
  | nil => simp [itemBytes]
  | cons item rest ih => cases item <;> simp [itemBytes, ih, Nat.add_assoc]

theorem resolveItems_split {head tail : List Item} {pc : Nat} {code all : Labels}
    {instructions : List Arm64.Instr}
    (h : resolveItems code all (head++tail) pc = .ok instructions) :
    ∃ first last, resolveItems code all head pc = .ok first ∧
      resolveItems code all tail (pc+itemBytes head) = .ok last ∧ instructions = first++last := by
  have mapped : Certificate.resolveItems code all (head.map toS3Item ++ tail.map toS3Item) pc = .ok instructions := by
    simpa only [← resolveItems_transport, List.map_append] using h
  simpa only [resolveItems_transport, itemBytes_transport] using Simulation.Statements.resolveItems_split mapped

#print axioms static_stream
end Validator.Lower.FragmentV1.S4Homes.R3.Control
