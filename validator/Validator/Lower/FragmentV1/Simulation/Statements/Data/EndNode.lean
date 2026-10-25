import Validator.Lower.FragmentV1.Simulation.Statements.Data.LoadShape

/-!
[inferred] The final mark of a recovered statement determines the exact
resolved end boundary used by the structural continuation proof.
-- @ref LLP 0002.003#34-producers — match completed data recipes to their resolved source node.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Data
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem end_node {p : Program} {image : Image} (stream : Stream image) {ir : Config}
    (ctx : Context) (context : ContextAt p image ir ctx) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) (fresh : Nat) (output : BuildState)
    (run : (Certificate.statement ctx path exits continuation stmt).run {fresh} = .ok ((), output))
    (included : ∀ node ∈ output.nodes, node ∈ stream.symbolic.nodes)
    (source : SourceAtPath p ir stmt path) (before after : List Item)
    (items : stream.symbolic.items = before ++ .label (labelAt (fresh+1)) :: after) :
    ∃ node ∈ image.nodes, node.function = ir.frame.function ∧ node.source = .statement stmt ∧
      node.code.startByte+4*node.code.wordLength = itemBytes before ∧ SourceAtPath p ir stmt node.path := by
  obtain ⟨node, member, resolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes (included _ (statement_root run).1)
  have atEnd := gatherLabels_locates (head := before) (labels := ({} : Labels)) Std.TreeMap.Raw.WF.empty
    (by simpa only [items] using stream.gathered)
  have finish : stream.labels.get? (labelAt (fresh+1)) = some (itemBytes before) := by
    simpa only [Nat.zero_add, Std.TreeMap.Raw.get?_eq_getElem?] using atEnd
  have key := resolveNode_key resolved
  have nodePath : node.path = path := congrArg (fun key : NodeKey => key.2.1) key
  exact ⟨node, member, (congrArg Prod.fst key).trans context.2.2.2.1,
    congrArg (fun key : NodeKey => key.2.2) key, Option.some.inj ((resolveNode_finish resolved).symm.trans finish),
    by simpa only [nodePath] using source⟩

end Validator.Lower.FragmentV1.Simulation.Statements.Data
