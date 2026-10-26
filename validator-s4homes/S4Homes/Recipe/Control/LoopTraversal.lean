import S4Homes.Recipe.Control.Conditional
import S4Homes.R3.Control.LoopTraversal
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.Control
open Simulation.Statements
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

theorem traverses_while {image : Image} {stream : R3.Control.Stream image} {before : List Item}
    {ctx : S4Homes.Context} {prep body : Stmt} {condition : Expr} {ann : LoopAnn}
    (prepIH : StatementTraversal stream before ctx prep)
    (bodyIH : StatementTraversal stream before ctx body) :
    StatementTraversal stream before ctx (.while prep condition ann body) := by
  intro path exits continuation input output tail run embedded includes _resume
  let start := input.fresh
  let headLabel := labelAt (start+2)
  let testLabel := labelAt (start+3)
  let nextLabel := labelAt (start+4)
  let breakLabel := labelAt (start+5)
  let bodyLabel := labelAt (start+6)
  let inner : Exits := {exits with broken := breakLabel, continued := headLabel}
  let testNode : SymbolicNode := ⟨ctx.fn.name, path++[2], .loopTest prep condition ann body,
    testLabel, bodyLabel, inner.returned, inner.broken, inner.continued⟩
  let nextNode : SymbolicNode := ⟨ctx.fn.name, path++[4], .loopNext prep condition ann body,
    nextLabel, breakLabel, inner.returned, inner.broken, inner.continued⟩
  let headedPrefix := prefixState ctx path exits (.while prep condition ann body) input
  let headed := {headedPrefix with
    items := .label headLabel :: headedPrefix.items
    nodes := ⟨ctx.fn.name, path++[0], .loopHead prep condition ann body,
      headLabel, testLabel, exits.returned, exits.broken, exits.continued⟩ :: headedPrefix.nodes
    fresh := start+7}
  have runBody := statement_body_run run
  simp only [statementCore, bind_assoc] at runBody
  change (do
    S4Homes.recipeStatement ctx (path++[1]) inner (.loopTest prep condition ann body) prep
    mark testLabel
    S4Homes.addNode ctx (path++[2]) (.loopTest prep condition ann body) testLabel bodyLabel inner
    S4Homes.recipeExpression ctx 0 condition
    emit (.compareBranch .x64 false 0 breakLabel)
    mark bodyLabel
    S4Homes.recipeStatement ctx (path++[3]) inner (.loopNext prep condition ann body) body
    mark nextLabel
    S4Homes.addNode ctx (path++[4]) (.loopNext prep condition ann body) nextLabel breakLabel inner
    emit (.branch false headLabel)
    mark breakLabel
    S4Homes.addNode ctx (path++[5]) (.loopBreak ann) breakLabel breakLabel exits
    mark (labelAt (start+1))).run headed = .ok ((), output) at runBody
  obtain ⟨prepEnd, prepRun, rest⟩ := split_run runBody
  obtain ⟨testMarked, testMarkRun, rest⟩ := split_run rest
  obtain ⟨testAdded, testAddRun, rest⟩ := split_run rest
  obtain ⟨evaluated, evalRun, rest⟩ := split_run rest
  obtain ⟨tested, testRun, rest⟩ := split_run rest
  obtain ⟨bodyStart, bodyMarkRun, rest⟩ := split_run rest
  obtain ⟨bodyEnd, bodyRun, rest⟩ := split_run rest
  obtain ⟨nextMarked, nextMarkRun, rest⟩ := split_run rest
  obtain ⟨nextAdded, nextAddRun, rest⟩ := split_run rest
  obtain ⟨jumped, jumpRun, rest⟩ := split_run rest
  obtain ⟨breakMarked, breakMarkRun, rest⟩ := split_run rest
  obtain ⟨breakAdded, breakAddRun, finishRun⟩ := split_run rest
  have breakAddedEmbedded := R3.Control.embedded_before (R3.Control.tail_emit _) finishRun embedded
  have breakMarkedEmbedded := R3.Control.embedded_before (R3.Control.tail_addNode _ _ _ _ _ _) breakAddRun breakAddedEmbedded
  have jumpedEmbedded := R3.Control.embedded_before (R3.Control.tail_emit _) breakMarkRun breakMarkedEmbedded
  have nextAddedEmbedded := R3.Control.embedded_before (R3.Control.tail_emit _) jumpRun jumpedEmbedded
  have nextMarkedEmbedded := R3.Control.embedded_before (R3.Control.tail_addNode _ _ _ _ _ _) nextAddRun nextAddedEmbedded
  have bodyEndEmbedded := R3.Control.embedded_before (R3.Control.tail_emit _) nextMarkRun nextMarkedEmbedded
  have bodyStartEmbedded := R3.Control.embedded_before (tail_statement _ _ _ _ _) bodyRun bodyEndEmbedded
  have testedEmbedded := R3.Control.embedded_before (R3.Control.tail_emit _) bodyMarkRun bodyStartEmbedded
  have evaluatedEmbedded := R3.Control.embedded_before (R3.Control.tail_emit _) testRun testedEmbedded
  have testAddedEmbedded := R3.Control.embedded_before (tail_expression _ _ _) evalRun evaluatedEmbedded
  have testMarkedEmbedded := R3.Control.embedded_before (R3.Control.tail_addNode _ _ _ _ _ _) testAddRun testAddedEmbedded
  have prepEndEmbedded := R3.Control.embedded_before (R3.Control.tail_emit _) testMarkRun testMarkedEmbedded
  have prepIncluded : ∀ node ∈ ControlContext.statement (path++[1]) (.loopTest prep condition ann body::tail) prep,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply includes node
    rw [ControlContext.statement]
    simp only [List.mem_cons, List.mem_append, member, true_or, or_true]
  have bodyIncluded : ∀ node ∈ ControlContext.statement (path++[3]) (.loopNext prep condition ann body::tail) body,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply includes node
    rw [ControlContext.statement]
    simp only [List.mem_cons, List.mem_append, member, true_or, or_true]
  have testIncluded : (⟨path++[2], .loopTest prep condition ann body, tail⟩ : ControlContext.Node) ∈
      ControlContext.function ctx.fn := by
    apply includes
    rw [ControlContext.statement]
    simp
  have nextIncluded : (⟨path++[4], .loopNext prep condition ann body, tail⟩ : ControlContext.Node) ∈
      ControlContext.function ctx.fn := by
    apply includes
    rw [ControlContext.statement]
    simp
  have testMember : testNode ∈ testAdded.nodes := by
    cases testAddRun
    exact List.mem_cons_self
  have nextMember : nextNode ∈ nextAdded.nodes := by
    cases nextAddRun
    exact List.mem_cons_self
  have testTarget : R3.Control.Target image ctx.fn ⟨path++[2], .loopTest prep condition ann body, tail⟩
      (R3.Control.position before prepEnd) :=
    R3.Control.target_label (testAddedEmbedded.2 _ testMember) rfl rfl rfl (R3.Control.embedded_mark testMarkRun testMarkedEmbedded)
  have nextTarget : R3.Control.Target image ctx.fn ⟨path++[4], .loopNext prep condition ann body, tail⟩
      (R3.Control.position before bodyEnd) :=
    R3.Control.target_label (nextAddedEmbedded.2 _ nextMember) rfl rfl rfl (R3.Control.embedded_mark nextMarkRun nextMarkedEmbedded)
  have prepDone := prepIH prepRun prepEndEmbedded prepIncluded (R3.Control.resume_target testIncluded testTarget)
  have bodyDone := bodyIH bodyRun bodyEndEmbedded bodyIncluded (R3.Control.resume_target nextIncluded nextTarget)
  intro source member erased
  rw [ControlContext.statement] at member
  simp only [List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
  rcases member with root | header | prepared | test | inBody | next | broken
  · subst source
    obtain ⟨stmt, point, erased⟩ := erased
    cases point
    cases erased
  · subst source
    obtain ⟨stmt, point, _⟩ := erased
    cases point
  · exact prepDone source prepared erased
  · subst source
    obtain ⟨stmt, point, _⟩ := erased
    cases point
  · exact bodyDone source inBody erased
  · subst source
    obtain ⟨stmt, point, _⟩ := erased
    cases point
  · subst source
    obtain ⟨stmt, point, _⟩ := erased
    cases point

#print axioms traverses_while
end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
