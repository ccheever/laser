/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedDataAssignment.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExpressions
import SClean.Split.Values.Source.ScopedDataHome
import SClean.Split.Values.Source.ScopedDataContinuation
import S4Homes.Recipe.Data.Assignment

/-!
[inferred] Assignment uses the closed scoped expression row, the strengthened
first-write home recipe and the unchanged compiler's source/slice evidence.
-- @ref LLP 0002.003#34-producers — compose exact assignment paths with public scope.
-/
namespace SClean.Split.Values.Source.ScopedData
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.Data
open Validator.Lower.FragmentV1.Recipe
open Simulation.Statements (mapM_source)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem assignment_data (frame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : S4Homes.Recipe.Static S4Homes.atomicWide p candidate image) (homes : HomeLaws) (expressions : ScopedExpressions.Correct frame codeBase p image)
    (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64)
    {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir s) (destination : Name) (expr : Expr) (rest : List Task)
    (todo : ir.todo = .stmt (.assign destination expr) :: rest) (value : Value) (state : Showcase.FragmentV1.State)
    (evaluated : Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value)
    (written : ir.frame.write ir.state destination value = .ok state) :
    ∃ t node, node ∈ image.nodes ∧ node.function = ir.frame.function ∧
      node.source = .statement (.assign destination expr) ∧ PublicSegments.Segment image frame codeBase s t ∧
      DataRel p image a {ir with state} t ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 (node.code.startByte+4*node.code.wordLength) ∧
      S4Homes.Recipe.Data.SourceAtPath p ir (.assign destination expr) node.path := by
  obtain ⟨stream, ctx, path, exits, continuation, fresh, output, before, after,
    context, run, items, included, pc, sourceAtPath⟩ := S4Homes.Recipe.Data.statement_entry static related (.assign destination expr) rest todo
  obtain ⟨isolated, home, exprRun, selected, shape⟩ := S4Homes.Recipe.Data.assignment_shape static homes context run
  have names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name) := by
    rw [context.2.1]
    exact static.placement.1.2.2.2.2.2.1
  have exprItems : stream.symbolic.items = (before++[.label (S4Homes.Recipe.Data.labelAt fresh)]) ++ isolated.items.reverse ++
      ((writeHomeCode ctx.frame home).map Validator.Lower.FragmentV1.Encode.Item.instruction ++ [.label (S4Homes.Recipe.Data.labelAt (fresh+1))] ++ after) := by
    simp only [items, shape, List.append_assoc, List.cons_append, List.nil_append]
  have slice := S4Homes.Recipe.Data.expressionSlice_of_certificate static stream ctx 0 expr (fresh+2) isolated
    (before++[.label (S4Homes.Recipe.Data.labelAt fresh)]) _ exprRun exprItems names
  simp only [S4Homes.Recipe.Data.itemBytes_append, itemBytes, Nat.add_zero] at slice
  have data : DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨middle, pathExpr, exprPC, valueAt, data, _, _⟩ := expressions a ir s ctx 0 expr _ _ value context data slice pc evaluated
  let homeBefore := before ++ [.label (S4Homes.Recipe.Data.labelAt fresh)] ++ isolated.items.reverse
  have homeItems : stream.symbolic.items = homeBefore ++ (writeHomeCode ctx.frame home).map Validator.Lower.FragmentV1.Encode.Item.instruction ++
      ([.label (S4Homes.Recipe.Data.labelAt (fresh+1))] ++ after) := by
    simp only [homeBefore, items, shape, List.append_assoc, List.cons_append, List.nil_append]
  have codeSlice := S4Homes.Recipe.Data.codeSlice_of_stream static stream homeBefore _ _ homeItems
  have homeStart : itemBytes homeBefore = itemBytes before+itemBytes isolated.items.reverse := by
    simp only [homeBefore, S4Homes.Recipe.Data.itemBytes_append, itemBytes, Nat.add_zero]
  have located := codeSlice.located (writeHome_linear ctx.frame home) (by obtain ⟨_, h⟩ := data; exact h.snapshot.1)
    (by simpa only [homeStart] using exprPC)
  obtain ⟨pathHome, dataHome⟩ := write_home frame codeBase p candidate image static homes smallFrame smallImage a ir middle data ctx context destination home selected value state written valueAt located
  have root := (S4Homes.Recipe.Data.statement_root (.assign ..) run).1
  obtain ⟨node, nodeMember, resolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes (included _ root)
  have start : stream.labels.get? (S4Homes.Recipe.Data.labelAt fresh) = some (itemBytes before) := by
    exact gatherLabels_mark before _ _ stream.labels stream.endByte
      (by simpa only [items, shape, List.append_assoc, List.cons_append] using stream.gathered)
  have finish : stream.labels.get? (S4Homes.Recipe.Data.labelAt (fresh+1)) =
      some (itemBytes homeBefore+4*(writeHomeCode ctx.frame home).length) := by
    have located := gatherLabels_mark (homeBefore++(writeHomeCode ctx.frame home).map Validator.Lower.FragmentV1.Encode.Item.instruction)
      after (S4Homes.Recipe.Data.labelAt (fresh+1)) stream.labels stream.endByte
      (by simpa only [homeItems, List.append_assoc, List.singleton_append] using stream.gathered)
    simpa only [S4Homes.Recipe.Data.itemBytes_append, S4Homes.Recipe.Data.itemBytes_instructions, Std.TreeMap.Raw.get?_eq_getElem?] using located
  have nodeStart : node.code.startByte = itemBytes before := Option.some.inj ((S4Homes.Recipe.Data.resolveNode_start resolved).symm.trans start)
  have nodeFinish := Option.some.inj ((S4Homes.Recipe.Data.resolveNode_finish resolved).symm.trans finish)
  refine ⟨_, node, nodeMember, ?_, ?_, PublicSegments.trans pathExpr pathHome, dataHome, ?_, ?_⟩
  · have key := congrArg Prod.fst (S4Homes.Recipe.Data.resolveNode_key resolved)
    exact key.trans context.2.2.2.2.1
  · exact congrArg (fun key : Simulation.Statements.NodeKey => key.2.2) (S4Homes.Recipe.Data.resolveNode_key resolved)
  · rw [Word.execute_machine, linear_pc _ _ (writeHome_linear ctx.frame home), exprPC]
    rw [← homeStart, nodeFinish, BitVec.ofNat_add, BitVec.add_assoc]
  · have pathEq := congrArg (fun key : Simulation.Statements.NodeKey => key.2.1) (S4Homes.Recipe.Data.resolveNode_key resolved)
    have nodePath : node.path = path := pathEq
    rw [nodePath]
    exact sourceAtPath

theorem assign_step (frame codeBase : Addr) {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : S4Homes.Recipe.Static S4Homes.atomicWide p candidate image) (homes : HomeLaws)
    (expressions : ScopedExpressions.Correct frame codeBase p image)
    (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64)
    {a : EntryInput} {ir next : Config} {source : FragmentV1Machine.State}
    (related : S4Homes.StateRel p image a ir source) (destination : Name) (expr : Expr) (rest : List Task)
    (todo : ir.todo = .stmt (.assign destination expr)::rest) (stepped : step p ir = .next next) :
    ∃ target, PublicSegments.Segment image frame codeBase source target ∧ S4Homes.StateRel p image a next target := by
  obtain ⟨value,state,evaluated,written,nextEq⟩ := Simulation.Statements.assign_source p ir next rest destination expr
    (by simpa only [←todo] using stepped)
  obtain ⟨middle,node,member,function,point,segment,data,pc,atSource⟩ :=
    assignment_data frame codeBase static homes expressions smallFrame smallImage related destination expr rest todo value state evaluated written
  obtain ⟨target,suffix,related⟩ := resume_data frame codeBase static (ir := {ir with state}) node member function
    (.assign destination expr) point (.assign ..) atSource rest todo data pc
  exact ⟨target,PublicSegments.trans segment suffix,by simpa only [nextEq] using related⟩

#print axioms assignment_data
#print axioms assign_step
end SClean.Split.Values.Source.ScopedData
