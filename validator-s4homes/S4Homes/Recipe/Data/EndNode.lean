import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.LoadShape

/-!
[observed] Syntax port of `S4Homes/R3/Data/EndNode.lean` to the atomic recipe builder.

[inferred] The final mark of a recovered recipeStatement determines the exact
resolved end boundary used by the structural continuation proof.
-- @ref LLP 0002.003#34-producers — match completed data recipes to their resolved source node.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (bind_ok mapM_source)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem end_node {p : Program} {image : Image} (stream : Stream image) {ir : Config}
    (ctx : Context) (context : ContextAt atomicWide p image ir ctx) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) (fresh : Nat) (output : BuildState)
    (selected : DataStatement stmt)
    (run : (S4Homes.recipeStatement ctx path exits continuation stmt).run {fresh} = .ok ((), output))
    (included : ∀ node ∈ output.nodes, node ∈ stream.symbolic.nodes)
    (source : SourceAtPath p ir stmt path) (before after : List Encode.Item)
    (items : stream.symbolic.items = before ++ .label (labelAt (fresh+1)) :: after) :
    ∃ node ∈ image.nodes, node.function = ir.frame.function ∧ node.source = .statement stmt ∧
      node.code.startByte+4*node.code.wordLength = itemBytes before ∧ SourceAtPath p ir stmt node.path := by
  obtain ⟨node, member, resolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes (included _ (statement_root selected run).1)
  have finish : stream.labels.get? (labelAt (fresh+1)) = some (itemBytes before) := by
    simpa only [Std.TreeMap.Raw.get?_eq_getElem?] using
      gatherLabels_mark before after _ stream.labels stream.endByte (by simpa only [items] using stream.gathered)
  have key := resolveNode_key resolved
  have nodePath : node.path = path := congrArg (fun key : Simulation.Statements.NodeKey => key.2.1) key
  exact ⟨node, member, (congrArg Prod.fst key).trans context.2.2.2.2.1,
    congrArg (fun key : Simulation.Statements.NodeKey => key.2.2) key, Option.some.inj ((resolveNode_finish resolved).symm.trans finish),
    by simpa only [nodePath] using source⟩

end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
