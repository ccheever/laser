import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.ConditionalContinuation

/-!
[observed] Syntax port of `S4Homes/R3/Data/LoopContinuation.lean` to the atomic recipe builder.

[inferred] Data statements in a loop preparation resume at its test node;
those in its body resume at the next marker. Rank values remain source ghosts.
-- @ref LLP 0002.003#34-producers — derive the exact loop-marker destinations from builder states.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (bind_ok mapM_source relative_target source_root_mem)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem loop_resumptions {stream : Stream image} {ctx : Context}
    {prep : Stmt} {condition : Expr} {ann : LoopAnn} {body : Stmt}
    (prepIH : StatementResumes stream ctx prep) (bodyIH : StatementResumes stream ctx body) :
    StatementResumes stream ctx (.while prep condition ann body) := by
  intro path tail exits continuation input output run embedded includes target
  obtain ⟨core, coreRun, outputEq⟩ := statement_end run
  have coreEmbedded : Embedded stream core := embedded.before (tail_emit (.label (labelAt (input.fresh+1))))
    (by rw [outputEq]; rfl)
  let headLabel := labelAt (input.fresh+2)
  let testLabel := labelAt (input.fresh+3)
  let nextLabel := labelAt (input.fresh+4)
  let breakLabel := labelAt (input.fresh+5)
  let bodyLabel := labelAt (input.fresh+6)
  let innerExits := {exits with broken := breakLabel, continued := headLabel}
  let seeded := {prefixState ctx path exits (.while prep condition ann body) input with fresh := input.fresh+7}
  let headNode : SymbolicNode := ⟨ctx.fn.name, path++[0], .loopHead prep condition ann body,
    headLabel, testLabel, exits.returned, exits.broken, exits.continued⟩
  let prepInput := {seeded with items := .label headLabel :: seeded.items, nodes := headNode :: seeded.nodes}
  change (do
    S4Homes.recipeStatement ctx (path++[1]) innerExits (.loopTest prep condition ann body) prep
    mark testLabel
    addNode ctx (path++[2]) (.loopTest prep condition ann body) testLabel bodyLabel innerExits
    recipeExpression ctx 0 condition
    emit (.compareBranch .x64 false 0 breakLabel)
    mark bodyLabel
    S4Homes.recipeStatement ctx (path++[3]) innerExits (.loopNext prep condition ann body) body
    mark nextLabel
    addNode ctx (path++[4]) (.loopNext prep condition ann body) nextLabel breakLabel innerExits
    emit (.branch false headLabel)
    mark breakLabel
    addNode ctx (path++[5]) (.loopBreak ann) breakLabel breakLabel exits).run prepInput = .ok ((), core) at coreRun
  rw [StateT.run_bind] at coreRun
  obtain ⟨pair, prepRun, afterPrep⟩ := (bind_ok _ _ _).mp coreRun
  rcases pair with ⟨unitResult, prepEnd⟩
  cases unitResult
  let testNode : SymbolicNode := ⟨ctx.fn.name, path++[2], .loopTest prep condition ann body,
    testLabel, bodyLabel, innerExits.returned, innerExits.broken, innerExits.continued⟩
  let testInput := {prepEnd with items := .label testLabel :: prepEnd.items, nodes := testNode :: prepEnd.nodes}
  change (do
    recipeExpression ctx 0 condition
    emit (.compareBranch .x64 false 0 breakLabel)
    mark bodyLabel
    S4Homes.recipeStatement ctx (path++[3]) innerExits (.loopNext prep condition ann body) body
    mark nextLabel
    addNode ctx (path++[4]) (.loopNext prep condition ann body) nextLabel breakLabel innerExits
    emit (.branch false headLabel)
    mark breakLabel
    addNode ctx (path++[5]) (.loopBreak ann) breakLabel breakLabel exits).run testInput = .ok ((), core) at afterPrep
  rw [StateT.run_bind] at afterPrep
  obtain ⟨pair, exprRun, afterExpr⟩ := (bind_ok _ _ _).mp afterPrep
  rcases pair with ⟨unitResult, exprEnd⟩
  cases unitResult
  let bodyInput := {exprEnd with items := .label bodyLabel :: .compareBranch .x64 false 0 breakLabel :: exprEnd.items}
  change (do
    S4Homes.recipeStatement ctx (path++[3]) innerExits (.loopNext prep condition ann body) body
    mark nextLabel
    addNode ctx (path++[4]) (.loopNext prep condition ann body) nextLabel breakLabel innerExits
    emit (.branch false headLabel)
    mark breakLabel
    addNode ctx (path++[5]) (.loopBreak ann) breakLabel breakLabel exits).run bodyInput = .ok ((), core) at afterExpr
  rw [StateT.run_bind] at afterExpr
  obtain ⟨pair, bodyRun, afterBody⟩ := (bind_ok _ _ _).mp afterExpr
  rcases pair with ⟨unitResult, bodyEnd⟩
  cases unitResult
  let nextNode : SymbolicNode := ⟨ctx.fn.name, path++[4], .loopNext prep condition ann body,
    nextLabel, breakLabel, innerExits.returned, innerExits.broken, innerExits.continued⟩
  let nextState := {bodyEnd with items := .label nextLabel :: bodyEnd.items, nodes := nextNode :: bodyEnd.nodes}
  change (do
    emit (.branch false headLabel)
    mark breakLabel
    addNode ctx (path++[5]) (.loopBreak ann) breakLabel breakLabel exits).run nextState = .ok ((), core) at afterBody
  have nextEmbedded : Embedded stream nextState := coreEmbedded.before
    (tail_bind _ _ (tail_emit (.branch false headLabel)) (fun _ => tail_bind _ _ (tail_emit (.label breakLabel))
      (fun _ => tail_addNode ctx (path++[5]) (.loopBreak ann) breakLabel breakLabel exits))) afterBody
  have bodyEndEmbedded : Embedded stream bodyEnd := nextEmbedded.before
    (tail_bind _ _ (tail_emit (.label nextLabel)) (fun _ => tail_addNode ctx (path++[4]) (.loopNext prep condition ann body) nextLabel breakLabel innerExits)) (by rfl)
  have bodyInputEmbedded := bodyEndEmbedded.before (tail_statement ctx (path++[3]) innerExits (.loopNext prep condition ann body) body) bodyRun
  have exprEndEmbedded : Embedded stream exprEnd := bodyInputEmbedded.before
    (tail_bind _ _ (tail_emit (.compareBranch .x64 false 0 breakLabel)) (fun _ => tail_emit (.label bodyLabel))) (by rfl)
  have testInputEmbedded := exprEndEmbedded.before (tail_expression ctx 0 condition) exprRun
  have prepEndEmbedded : Embedded stream prepEnd := testInputEmbedded.before
    (tail_bind _ _ (tail_emit (.label testLabel)) (fun _ => tail_addNode ctx (path++[2]) (.loopTest prep condition ann body) testLabel bodyLabel innerExits)) (by rfl)
  have prepIncludes : ∀ source ∈ ControlContext.statement (path++[1]) (.loopTest prep condition ann body::tail) prep,
      source ∈ ControlContext.function ctx.fn := by
    intro source member
    apply includes source
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, member, true_or, or_true]
  have bodyIncludes : ∀ source ∈ ControlContext.statement (path++[3]) (.loopNext prep condition ann body::tail) body,
      source ∈ ControlContext.function ctx.fn := by
    intro source member
    apply includes source
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, member, true_or, or_true]
  have testSource : (⟨path++[2], .loopTest prep condition ann body, tail⟩ : ControlContext.Node) ∈ ControlContext.function ctx.fn :=
    includes _ (by simp [ControlContext.statement])
  have nextSource : (⟨path++[4], .loopNext prep condition ann body, tail⟩ : ControlContext.Node) ∈ ControlContext.function ctx.fn :=
    includes _ (by simp [ControlContext.statement])
  have testTarget : TargetAt stream ctx.fn (.loopTest prep condition ann body::tail) testLabel :=
    TargetAt.direct _ testSource testNode (testInputEmbedded.nodes _ (by simp [testInput]))
      rfl rfl rfl rfl _ rfl (testInputEmbedded.marked testLabel (by simp [testInput]))
  have nextTarget : TargetAt stream ctx.fn (.loopNext prep condition ann body::tail) nextLabel :=
    TargetAt.direct _ nextSource nextNode (nextEmbedded.nodes _ (by simp [nextState]))
      rfl rfl rfl rfl _ rfl (nextEmbedded.marked nextLabel (by simp [nextState]))
  obtain ⟨prepCore, _, prepEq⟩ := statement_end prepRun
  have prepSame : stream.labels.get? (labelAt (prepInput.fresh+1)) = stream.labels.get? testLabel := by
    apply Embedded.next (input := prepEnd) testInputEmbedded _ _ prepCore.items (by rw [prepEq])
    exact ⟨[], by simp [testInput, List.reverse_cons]⟩
  obtain ⟨bodyCore, _, bodyEq⟩ := statement_end bodyRun
  have bodySame : stream.labels.get? (labelAt (bodyInput.fresh+1)) = stream.labels.get? nextLabel := by
    apply Embedded.next (input := bodyEnd) nextEmbedded _ _ bodyCore.items (by rw [bodyEq])
    exact ⟨[], by simp [nextState, List.reverse_cons]⟩
  intro source member stmt point data
  simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
  rcases member with root | header | prepared | tested | bodySource | next | broken
  · subst source; cases point; cases data
  · subst source; cases point
  · exact prepIH prepRun prepEndEmbedded prepIncludes (TargetAt.same prepSame testTarget) source prepared stmt point data
  · subst source; cases point
  · exact bodyIH bodyRun bodyEndEmbedded bodyIncludes (TargetAt.same bodySame nextTarget) source bodySource stmt point data
  · subst source; cases point
  · subst source; cases point

#print axioms loop_resumptions
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
