import Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough.Traversal

/-!
[inferred] An erased preparation or body statement resumes at the actual
test or next marker, respectively. No loop-test outcome or rank property is
assumed; those belong to later source transitions.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve loop markers in complete continuations.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

theorem traverses_while {image : Image} {stream : Stream image} {before : List Item}
    {ctx : Context} {prep body : Stmt} {condition : Expr} {ann : LoopAnn}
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
    statement ctx (path++[1]) inner (.loopTest prep condition ann body) prep
    mark testLabel
    addNode ctx (path++[2]) (.loopTest prep condition ann body) testLabel bodyLabel inner
    expression ctx 0 condition
    emit (.compareBranch .x64 false 0 breakLabel)
    mark bodyLabel
    statement ctx (path++[3]) inner (.loopNext prep condition ann body) body
    mark nextLabel
    addNode ctx (path++[4]) (.loopNext prep condition ann body) nextLabel breakLabel inner
    emit (.branch false headLabel)
    mark breakLabel
    addNode ctx (path++[5]) (.loopBreak ann) breakLabel breakLabel exits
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
  have breakAddedEmbedded := embedded_before (tail_emit _) finishRun embedded
  have breakMarkedEmbedded := embedded_before (tail_addNode _ _ _ _ _ _) breakAddRun breakAddedEmbedded
  have jumpedEmbedded := embedded_before (tail_emit _) breakMarkRun breakMarkedEmbedded
  have nextAddedEmbedded := embedded_before (tail_emit _) jumpRun jumpedEmbedded
  have nextMarkedEmbedded := embedded_before (tail_addNode _ _ _ _ _ _) nextAddRun nextAddedEmbedded
  have bodyEndEmbedded := embedded_before (tail_emit _) nextMarkRun nextMarkedEmbedded
  have bodyStartEmbedded := embedded_before (tail_statement _ _ _ _ _) bodyRun bodyEndEmbedded
  have testedEmbedded := embedded_before (tail_emit _) bodyMarkRun bodyStartEmbedded
  have evaluatedEmbedded := embedded_before (tail_emit _) testRun testedEmbedded
  have testAddedEmbedded := embedded_before (tail_expression _ _ _) evalRun evaluatedEmbedded
  have testMarkedEmbedded := embedded_before (tail_addNode _ _ _ _ _ _) testAddRun testAddedEmbedded
  have prepEndEmbedded := embedded_before (tail_emit _) testMarkRun testMarkedEmbedded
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
  have testTarget : Target image ctx.fn ⟨path++[2], .loopTest prep condition ann body, tail⟩
      (position before prepEnd) :=
    target_label (testAddedEmbedded.2 _ testMember) rfl rfl rfl (embedded_mark testMarkRun testMarkedEmbedded)
  have nextTarget : Target image ctx.fn ⟨path++[4], .loopNext prep condition ann body, tail⟩
      (position before bodyEnd) :=
    target_label (nextAddedEmbedded.2 _ nextMember) rfl rfl rfl (embedded_mark nextMarkRun nextMarkedEmbedded)
  have prepDone := prepIH prepRun prepEndEmbedded prepIncluded (resume_target testIncluded testTarget)
  have bodyDone := bodyIH bodyRun bodyEndEmbedded bodyIncluded (resume_target nextIncluded nextTarget)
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
end Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough
