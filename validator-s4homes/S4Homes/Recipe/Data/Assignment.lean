import S4Homes.Recipe.Data.HomeSyntax
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Entry
import S4Homes.Recipe.Data.Continuation
import S4Homes.Recipe.Data.ExpressionSlice
import S4Homes.Recipe.Data.Home
import S4Homes.Recipe.Data.Shape

/-!
[observed] Syntax port of `S4Homes/R3/Data/Assignment.lean` to the atomic recipe builder.

[inferred] S3's assignment composition, with the actual configured recipeExpression
and wide-home stream. Extraction and continuation are named syntax sub-rows.
-- @ref LLP 0002.003#34-producers — compose configured recipeExpression and first-write-safe home assignment.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Simulation.Statements (bind_ok mapM_source)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem assignment_shape {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) (homes : HomeLaws) {ir : Config} {ctx : Context}
    (context : ContextAt atomicWide p image ir ctx) {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {destination : Name} {expr : Expr} {fresh : Nat} {output : BuildState}
    (run : (S4Homes.recipeStatement ctx path exits continuation (.assign destination expr)).run {fresh} = .ok ((), output)) :
    ∃ isolated home,
      (recipeExpression ctx 0 expr).run {fresh := fresh+2} = .ok ((), isolated) ∧
      contextHome ctx destination = .ok home ∧
      output.items.reverse = .label (labelAt fresh) :: (isolated.items.reverse ++
        (writeHomeCode ctx.frame home).map Encode.Item.instruction ++ [.label (labelAt (fresh+1))]) := by
  have body := statement_body_run run
  simp only [statementCore, bind_assoc] at body
  rw [StateT.run_bind] at body
  obtain ⟨pair, evaluated, suffix⟩ := (bind_ok _ _ _).mp body
  rcases pair with ⟨unitResult, middle⟩
  cases unitResult
  obtain ⟨isolated, exprRun, middleEq⟩ := isolate (tail_expression ctx 0 expr) evaluated
  have lifted (action : LowerM Home) : (liftM action : Build Home).run middle =
      action.map (fun home => (home, middle)) := by cases action <;> rfl
  rw [StateT.run_bind, lifted] at suffix
  cases selected : contextHome ctx destination with
  | error message => simp [selected, Except.map, bind, Except.bind] at suffix
  | ok home =>
    have recipe := atomic_writeHome_recipe ctx.frame home middle
    rw [context.1] at suffix
    have outputEq : output.items.reverse = middle.items.reverse ++
        (writeHomeCode ctx.frame home).map Encode.Item.instruction ++ [.label (labelAt (fresh+1))] := by
      simp only [selected, Except.map, bind, Except.bind] at suffix
      change (do
        let pair ← (S4Homes.writeHome atomicWide ctx.frame home 0).run middle
        (mark (labelAt (fresh+1))).run pair.2) = .ok ((), output) at suffix
      rw [recipe] at suffix
      cases suffix
      simp [List.reverse_cons, List.reverse_append, ← List.map_reverse]
    refine ⟨isolated, home, exprRun, rfl, ?_⟩
    rw [outputEq, middleEq]
    simp [appendTail, prefixState, List.reverse_append, List.append_assoc]

theorem assignment_data {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) (homes : HomeLaws) (expressions : ExpressionCorrect atomicWide p image)
    {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (destination : Name) (expr : Expr) (rest : List Task)
    (todo : ir.todo = .stmt (.assign destination expr) :: rest) (value : Value) (state : State)
    (evaluated : Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value)
    (written : ir.frame.write ir.state destination value = .ok state) :
    ∃ t node, node ∈ image.nodes ∧ node.function = ir.frame.function ∧
      node.source = .statement (.assign destination expr) ∧ Word.Segment image s t ∧
      DataRel p image a {ir with state} t ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 (node.code.startByte+4*node.code.wordLength) ∧
      SourceAtPath p ir (.assign destination expr) node.path := by
  obtain ⟨stream, ctx, path, exits, continuation, fresh, output, before, after,
    context, run, items, included, pc, sourceAtPath⟩ := statement_entry static related (.assign destination expr) rest todo
  obtain ⟨isolated, home, exprRun, selected, shape⟩ := assignment_shape static homes context run
  have names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name) := by
    rw [context.2.1]
    exact static.placement.1.2.2.2.2.2.1
  have exprItems : stream.symbolic.items = (before++[.label (labelAt fresh)]) ++ isolated.items.reverse ++
      ((writeHomeCode ctx.frame home).map Encode.Item.instruction ++ [.label (labelAt (fresh+1))] ++ after) := by
    simp only [items, shape, List.append_assoc, List.cons_append, List.nil_append]
  have slice := expressionSlice_of_certificate static stream ctx 0 expr (fresh+2) isolated
    (before++[.label (labelAt fresh)]) _ exprRun exprItems names
  simp only [itemBytes_append, itemBytes, Nat.add_zero] at slice
  have data : DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨middle, pathExpr, exprPC, valueAt, data, _, _⟩ := expressions a ir s ctx 0 expr _ _ value context data slice pc evaluated
  let homeBefore := before ++ [.label (labelAt fresh)] ++ isolated.items.reverse
  have homeItems : stream.symbolic.items = homeBefore ++ (writeHomeCode ctx.frame home).map Encode.Item.instruction ++
      ([.label (labelAt (fresh+1))] ++ after) := by
    simp only [homeBefore, items, shape, List.append_assoc, List.cons_append, List.nil_append]
  have codeSlice := codeSlice_of_stream static stream homeBefore _ _ homeItems
  have homeStart : itemBytes homeBefore = itemBytes before+itemBytes isolated.items.reverse := by
    simp only [homeBefore, itemBytes_append, itemBytes, Nat.add_zero]
  have located := codeSlice.located (writeHome_linear ctx.frame home) (by obtain ⟨_, h⟩ := data; exact h.snapshot.1)
    (by simpa only [homeStart] using exprPC)
  obtain ⟨pathHome, dataHome⟩ := writeHome_correct p candidate image static homes a ir middle data ctx context destination home selected value state written valueAt located
  have root := (statement_root (.assign ..) run).1
  obtain ⟨node, nodeMember, resolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes (included _ root)
  have start : stream.labels.get? (labelAt fresh) = some (itemBytes before) := by
    exact gatherLabels_mark before _ _ stream.labels stream.endByte
      (by simpa only [items, shape, List.append_assoc, List.cons_append] using stream.gathered)
  have finish : stream.labels.get? (labelAt (fresh+1)) =
      some (itemBytes homeBefore+4*(writeHomeCode ctx.frame home).length) := by
    have located := gatherLabels_mark (homeBefore++(writeHomeCode ctx.frame home).map Encode.Item.instruction)
      after (labelAt (fresh+1)) stream.labels stream.endByte
      (by simpa only [homeItems, List.append_assoc, List.singleton_append] using stream.gathered)
    simpa only [itemBytes_append, itemBytes_instructions, Std.TreeMap.Raw.get?_eq_getElem?] using located
  have nodeStart : node.code.startByte = itemBytes before := Option.some.inj ((resolveNode_start resolved).symm.trans start)
  have nodeFinish := Option.some.inj ((resolveNode_finish resolved).symm.trans finish)
  refine ⟨_, node, nodeMember, ?_, ?_, pathExpr.trans pathHome, dataHome, ?_, ?_⟩
  · have key := congrArg Prod.fst (resolveNode_key resolved)
    exact key.trans context.2.2.2.2.1
  · exact congrArg (fun key : Simulation.Statements.NodeKey => key.2.2) (resolveNode_key resolved)
  · rw [Word.execute_machine, linear_pc _ _ (writeHome_linear ctx.frame home), exprPC]
    rw [← homeStart, nodeFinish, BitVec.ofNat_add, BitVec.add_assoc]
  · have pathEq := congrArg (fun key : Simulation.Statements.NodeKey => key.2.1) (resolveNode_key resolved)
    have nodePath : node.path = path := pathEq
    rw [nodePath]
    exact sourceAtPath

#print axioms assignment_shape
#print axioms assignment_data
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
