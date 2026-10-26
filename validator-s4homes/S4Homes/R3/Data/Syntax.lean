import S4Homes.R3.Data.Context
import S4Homes.R3.Data.Build
import S4Homes.R3.ResolverTransport
import Validator.Lower.FragmentV1.Simulation.Statements.Data.Continuation

/-!
[inferred] Configured stream interfaces separate syntax from execution and
alias preservation. These interfaces describe the actual builder and
successful compilation, with no machine execution premise.
-- @ref LLP 0002.003#118-s4-the-route — split configured extraction from data-recipe execution.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Data
open Showcase.FragmentV1 FragmentV1Alloc
set_option backward.isDefEq.respectTransparency false

abbrev SourceAtPath := Simulation.Statements.Data.SourceAtPath
abbrev CodeSlice := Simulation.Statements.Data.CodeSlice

structure Stream (image : Image) where
  symbolic : BuildState
  labels : Labels
  allLabels : Labels
  endByte : Nat
  gathered : gatherLabels symbolic.items 0 {} = .ok (labels, endByte)
  pools : withPools labels image.poolOffsets = .ok allLabels
  instructions : resolveItems labels allLabels symbolic.items 0 = .ok image.intentions
  nodes : symbolic.nodes.mapM (resolveNode labels) = .ok image.nodes
  calls : symbolic.calls.mapM (resolveCall labels) = .ok image.calls

theorem itemBytes_append (xs ys : List Encode.Item) : itemBytes (xs ++ ys) = itemBytes xs + itemBytes ys := by
  induction xs with
  | nil => simp [itemBytes]
  | cons item xs ih => cases item <;> simp [itemBytes, ih, Nat.add_assoc]

theorem itemBytes_instructions (code : List Arm64.Instr) :
    itemBytes (code.map Encode.Item.instruction) = 4*code.length := by
  induction code with
  | nil => rfl
  | cons i code ih => simp [itemBytes, ih]; omega

theorem codeSlice_of_stream {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static p candidate image) (stream : Stream image)
    (before after : List Encode.Item) (code : List Arm64.Instr)
    (items : stream.symbolic.items = before ++ code.map Encode.Item.instruction ++ after) :
    CodeSlice image code (itemBytes before) := by
  obtain ⟨front, tail, whole, length⟩ := resolved_instruction_slice image stream.labels stream.allLabels
    before after code (by simpa only [← items] using stream.instructions)
  refine ⟨?_, ?_, ?_⟩
  · rw [← length]; omega
  · rw [← length, static.placement.2.1, whole, List.length_append, List.length_append]; omega
  · rw [← length, whole]
    simp only [List.append_assoc, Nat.mul_div_cancel_left _ (by decide : 0 < 4), List.drop_left, List.take_left]

theorem CodeSlice.located {image : Image} {a : EntryInput} {s : FragmentV1Machine.State}
    {code : List Arm64.Instr} {start : Nat} (slice : CodeSlice image code start)
    (linear : Recipe.linear code = true) (snapshot : s.entry.input = a)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) : Word.Located image code s :=
  Simulation.Statements.Data.CodeSlice.located slice linear snapshot pc

theorem action_items {action : Build Unit} {code : List Arm64.Instr}
    (recipe : ActionCode action code) {input output : BuildState}
    (run : action.run input = .ok ((), output)) :
    output.items.reverse = input.items.reverse ++ code.map Encode.Item.instruction := by
  rw [recipe] at run
  have same := congrArg Prod.snd (Except.ok.inj run)
  dsimp only at same
  rw [← same]
  simp only [List.reverse_append, ← List.map_reverse, List.reverse_reverse]

theorem resolveNode_key {labels : Labels} {symbolic : SymbolicNode} {node : NodeBoundary}
    (h : resolveNode labels symbolic = .ok node) :
    Simulation.Statements.resolvedKey node = Simulation.Statements.nodeKey (toS3Node symbolic) :=
  Simulation.Statements.resolveNode_key (by simpa only [resolveNode_transport] using h)

theorem resolveNode_start {labels : Labels} {symbolic : SymbolicNode} {node : NodeBoundary}
    (h : resolveNode labels symbolic = .ok node) :
    labels.get? symbolic.startLabel = some node.code.startByte :=
  Simulation.Statements.resolveNode_start (labels := labels) (symbolic := toS3Node symbolic)
    (by simpa only [resolveNode_transport] using h)

theorem resolveNode_finish {labels : Labels} {symbolic : SymbolicNode} {node : NodeBoundary}
    (h : resolveNode labels symbolic = .ok node) :
    labels.get? symbolic.endLabel = some (node.code.startByte+4*node.code.wordLength) :=
  Simulation.Statements.Data.resolveNode_finish (labels := labels) (symbolic := toS3Node symbolic) (by simpa only [resolveNode_transport] using h)


#print axioms codeSlice_of_stream
end Validator.Lower.FragmentV1.S4Homes.R3.Data
