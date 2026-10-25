import Validator.Lower.FragmentV1.Simulation.Statements.Data.Home
import Validator.Lower.FragmentV1.Simulation.Statements.Data.CodeSlice

/-!
[inferred] Assignment expressions and their following home writes are
located together in the independently resolved statement stream.
-- @ref LLP 0002.003#34-producers — extract and execute an assignment without a successor-state premise.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Data
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

def SourceAtPath (p : Program) (ir : Config) (stmt : Stmt) (path : List Nat) : Prop :=
  ∃ fn, p.function ir.frame.function = .ok fn ∧ ∃ source ∈ ControlContext.function fn,
    source.path = path ∧ source.source = .statement stmt ∧ source.matches ir.todo

theorem resolveNode_finish {labels : Labels} {symbolic : SymbolicNode} {node : NodeBoundary}
    (h : resolveNode labels symbolic = .ok node) :
    labels.get? symbolic.endLabel = some (node.code.startByte+4*node.code.wordLength) := by
  unfold resolveNode at h
  obtain ⟨start, hs, h⟩ := (bind_ok _ _ _).mp h
  obtain ⟨finish, hf, h⟩ := (bind_ok _ _ _).mp h
  have lookup : labels.get? symbolic.endLabel = some finish := by
    unfold labelOffset at hf
    cases hv : labels.get? symbolic.endLabel with
    | none => rw [hv] at hf; cases hf
    | some actual => rw [hv] at hf; cases hf; rfl
  repeat (rw [bind_ok] at h; obtain ⟨_, _, h⟩ := h)
  split at h
  · cases h
  · rename_i valid
    have bounds : start ≤ finish ∧ (finish-start)%4 = 0 := by simpa using valid
    cases h
    have same : start+4*((finish-start)/4) = finish := by omega
    simpa only [same] using lookup

theorem statement_entry {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) (stmt : Stmt) (rest : List Task)
    (todo : ir.todo = .stmt stmt :: rest) :
    ∃ stream : Stream image, ∃ ctx path exits continuation fresh output before after,
      ContextAt p image ir ctx ∧
      (Certificate.statement ctx path exits continuation stmt).run {fresh} = .ok ((), output) ∧
      stream.symbolic.items = before ++ output.items.reverse ++ after ∧
      (∀ node ∈ output.nodes, node ∈ stream.symbolic.nodes) ∧
      s.machine.pc = a.imageBase+BitVec.ofNat 64 (itemBytes before) ∧
      SourceAtPath p ir stmt path := by
  obtain ⟨fn, lookup, source, sourceMember, current, currentMember, currentFunction,
    currentPath, currentSource, matching, pc⟩ := related.completeControl
  have head := source.head_matches ir.todo matching
  rw [todo] at head
  have point : source.source = .statement stmt := point_eq_head _ _ _ head
  have atPath := function_at_node sourceMember point
  obtain ⟨stream, ctx, exits, continuation, fresh, output, before, after,
    context, run, items, included⟩ := statement_of_occurs static lookup atPath
  obtain ⟨rootMember, trailing, shape⟩ := statement_root run
  obtain ⟨parent, parentInImage, parentResolved⟩ :=
    mapM_source (resolveNode stream.labels) stream.nodes (included _ rootMember)
  have sameKey : resolvedKey current = resolvedKey parent := by
    rw [resolveNode_key parentResolved]
    simp only [resolvedKey, nodeKey, rootSymbolic, currentFunction, currentPath, currentSource,
      context.2.2.2.1, point]
  have parentEq := node_unique static currentMember parentInImage sameKey
  have gathered : gatherLabels (before ++ .label (labelAt fresh) :: (trailing++after)) 0 {} =
      .ok (stream.labels, stream.endByte) := by
    simpa only [items, shape, List.reverse_nil, List.nil_append, List.cons_append, List.append_assoc] using stream.gathered
  have located : stream.labels.get? (labelAt fresh) = some (itemBytes before) := by
    simpa only [Std.TreeMap.Raw.get?_eq_getElem?, Nat.zero_add] using gatherLabels_locates Std.TreeMap.Raw.WF.empty gathered
  have parentStart : parent.code.startByte = itemBytes before :=
    Option.some.inj ((resolveNode_start parentResolved).symm.trans located)
  rw [parentEq, parentStart] at pc
  exact ⟨stream, ctx, source.path, exits, continuation, fresh, output, before, after,
    context, run, items, included, pc, fn, lookup, source, sourceMember, rfl, point, matching⟩

theorem assignment_shape {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static p candidate image) {ir : Config} {ctx : Context}
    (context : ContextAt p image ir ctx) {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {destination : Name} {expr : Expr} {fresh : Nat} {output : BuildState}
    (run : (Certificate.statement ctx path exits continuation (.assign destination expr)).run {fresh} = .ok ((), output)) :
    ∃ isolated home,
      (expression ctx 0 expr).run {fresh := fresh+2} = .ok ((), isolated) ∧
      contextHome ctx destination = .ok home ∧
      output.items.reverse = .label (labelAt fresh) :: (isolated.items.reverse ++
        (compactWriteHome ctx.frame home 0).map Item.instruction ++ [.label (labelAt (fresh+1))]) := by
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
    have scalar := Simulation.Expressions.context_home_scalar p candidate image static ir ctx context home
      (Simulation.Expressions.contextHome_member p image ir ctx context destination home selected).1
    have recipe := Simulation.Frames.writeHome_recipe ctx.frame home scalar middle
    have outputEq : output.items.reverse = middle.items.reverse ++
        (compactWriteHome ctx.frame home 0).map Item.instruction ++ [.label (labelAt (fresh+1))] := by
      simp only [selected, Except.map, bind, Except.bind] at suffix
      change (do
        let pair ← (Certificate.writeHome ctx.frame home 0).run middle
        (mark (labelAt (fresh+1))).run pair.2) = .ok ((), output) at suffix
      rw [recipe] at suffix
      cases suffix
      simp [List.reverse_cons, List.reverse_append, ← List.map_reverse]
    refine ⟨isolated, home, exprRun, rfl, ?_⟩
    rw [outputEq, middleEq]
    simp [appendTail, prefixState, List.reverse_append, List.append_assoc]

theorem assignment_data {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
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
  obtain ⟨isolated, home, exprRun, selected, shape⟩ := assignment_shape static context run
  have names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name) := by
    rw [context.1]
    exact static.placement.1.2.2.2.2.2.1
  have refs := expression_references ctx 0 expr image.poolOffsets names exprRun
  have exprItems : stream.symbolic.items = (before++[.label (labelAt fresh)]) ++ isolated.items.reverse ++
      ((compactWriteHome ctx.frame home 0).map Item.instruction ++ [.label (labelAt (fresh+1))] ++ after) := by
    simp only [items, shape, List.append_assoc, List.cons_append, List.nil_append]
  have slice := expressionSlice_of_certificate static stream ctx 0 expr (fresh+2) isolated
    (before++[.label (labelAt fresh)]) _ exprRun exprItems refs.1 refs.2
  simp only [itemBytes_append, itemBytes, Nat.add_zero] at slice
  have data : DataRel p image a ir s := ⟨s.machine.pc, by simpa only [withPC] using related⟩
  obtain ⟨middle, pathExpr, exprPC, valueAt, data, _, _⟩ := expressions a ir s ctx 0 expr _ _ value context data slice pc evaluated
  let homeBefore := before ++ [.label (labelAt fresh)] ++ isolated.items.reverse
  have homeItems : stream.symbolic.items = homeBefore ++ (compactWriteHome ctx.frame home 0).map Item.instruction ++
      ([.label (labelAt (fresh+1))] ++ after) := by
    simp only [homeBefore, items, shape, List.append_assoc, List.cons_append, List.nil_append]
  have codeSlice := codeSlice_of_stream static stream homeBefore _ _ homeItems
  have homeStart : itemBytes homeBefore = itemBytes before+itemBytes isolated.items.reverse := by
    simp only [homeBefore, itemBytes_append, itemBytes, Nat.add_zero]
  have located := codeSlice.located (writeHome_linear ctx.frame home) (by obtain ⟨_, h⟩ := data; exact h.snapshot.1)
    (by simpa only [homeStart] using exprPC)
  obtain ⟨pathHome, dataHome⟩ := writeHome_correct p candidate image static a ir middle data ctx context destination home selected value state written valueAt located
  have root := (statement_root run).1
  obtain ⟨node, nodeMember, resolved⟩ := mapM_source (resolveNode stream.labels) stream.nodes (included _ root)
  have start : stream.labels.get? (labelAt fresh) = some (itemBytes before) := by
    have atStart := gatherLabels_locates (head := before) (name := labelAt fresh)
      (labels := ({} : Labels)) Std.TreeMap.Raw.WF.empty
      (by simpa only [items, shape, List.append_assoc, List.cons_append, List.nil_append] using stream.gathered)
    simpa only [Nat.zero_add, Std.TreeMap.Raw.get?_eq_getElem?] using atStart
  have finish : stream.labels.get? (labelAt (fresh+1)) =
      some (itemBytes homeBefore+4*(compactWriteHome ctx.frame home 0).length) := by
    have gathered := stream.gathered
    rw [homeItems] at gathered
    have atEnd := gatherLabels_locates (head := homeBefore++(compactWriteHome ctx.frame home 0).map Item.instruction)
      (labels := ({} : Labels)) Std.TreeMap.Raw.WF.empty
      (by simpa only [List.append_assoc, List.singleton_append] using gathered)
    have bytes : itemBytes ((compactWriteHome ctx.frame home 0).map Item.instruction) = 4*(compactWriteHome ctx.frame home 0).length := by
      induction compactWriteHome ctx.frame home 0 with
      | nil => rfl
      | cons i code ih => simp [itemBytes, ih]; omega
    simpa only [itemBytes_append, bytes, Nat.zero_add, Std.TreeMap.Raw.get?_eq_getElem?] using atEnd
  have nodeStart : node.code.startByte = itemBytes before := Option.some.inj ((resolveNode_start resolved).symm.trans start)
  have nodeFinish := Option.some.inj ((resolveNode_finish resolved).symm.trans finish)
  refine ⟨_, node, nodeMember, ?_, ?_, pathExpr.trans pathHome, dataHome, ?_, ?_⟩
  · have key := congrArg Prod.fst (resolveNode_key resolved)
    exact key.trans context.2.2.2.1
  · exact congrArg (fun key : NodeKey => key.2.2) (resolveNode_key resolved)
  · rw [Word.execute_machine, linear_pc _ _ (writeHome_linear ctx.frame home), exprPC]
    rw [← homeStart, nodeFinish, BitVec.ofNat_add, BitVec.add_assoc]
  · have pathEq := congrArg (fun key : NodeKey => key.2.1) (resolveNode_key resolved)
    have nodePath : node.path = path := pathEq
    rw [nodePath]
    exact sourceAtPath

#print axioms assignment_data
end Validator.Lower.FragmentV1.Simulation.Statements.Data
