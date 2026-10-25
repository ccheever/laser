import Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough.Traversal

/-!
[inferred] The yes arm resumes through the emitted join branch, while the no
arm reaches the same enclosing end position without a word. Preparation
resumes at the branch-test node, preserving its entire pending tail.
-- @ref LLP 0002.003#34-producers — recover and execute the actual conditional join edge.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

theorem traverses_ite {image : Image} {stream : Stream image} {before : List Item}
    {ctx : Context} {prep yes no : Stmt} {condition : Expr}
    (prepIH : StatementTraversal stream before ctx prep)
    (yesIH : StatementTraversal stream before ctx yes)
    (noIH : StatementTraversal stream before ctx no) :
    StatementTraversal stream before ctx (.ite prep condition yes no) := by
  intro path exits continuation input output tail run embedded includes resume
  let start := input.fresh
  let branchLabel := labelAt (start+2)
  let noLabel := labelAt (start+3)
  let joinLabel := labelAt (start+4)
  let branchNode : SymbolicNode := ⟨ctx.fn.name, path++[1], .branch condition yes no,
    branchLabel, noLabel, exits.returned, exits.broken, exits.continued⟩
  let headed := {prefixState ctx path exits (.ite prep condition yes no) input with fresh := start+5}
  have body := statement_body_run run
  simp only [statementCore, bind_assoc] at body
  change (do
    statement ctx (path++[0]) exits (.branch condition yes no) prep
    mark branchLabel
    addNode ctx (path++[1]) (.branch condition yes no) branchLabel noLabel exits
    expression ctx 0 condition
    emit (.compareBranch .x64 false 0 noLabel)
    statement ctx (path++[2]) exits continuation yes
    emit (.branch false joinLabel)
    mark noLabel
    statement ctx (path++[3]) exits continuation no
    mark joinLabel
    mark (labelAt (start+1))).run headed = .ok ((), output) at body
  obtain ⟨prepEnd, prepRun, rest⟩ := split_run body
  obtain ⟨marked, markRun, rest⟩ := split_run rest
  obtain ⟨added, addRun, rest⟩ := split_run rest
  obtain ⟨evaluated, evalRun, rest⟩ := split_run rest
  obtain ⟨tested, testRun, rest⟩ := split_run rest
  obtain ⟨yesEnd, yesRun, rest⟩ := split_run rest
  obtain ⟨jumped, jumpRun, rest⟩ := split_run rest
  obtain ⟨noStart, noMarkRun, rest⟩ := split_run rest
  obtain ⟨noEnd, noRun, rest⟩ := split_run rest
  obtain ⟨joined, joinRun, finishRun⟩ := split_run rest
  have joinedEmbedded := embedded_before (tail_emit _) finishRun embedded
  have noEndEmbedded := embedded_before (tail_emit _) joinRun joinedEmbedded
  have noStartEmbedded := embedded_before (tail_statement _ _ _ _ _) noRun noEndEmbedded
  have jumpedEmbedded := embedded_before (tail_emit _) noMarkRun noStartEmbedded
  have yesEndEmbedded := embedded_before (tail_emit _) jumpRun jumpedEmbedded
  have testedEmbedded := embedded_before (tail_statement _ _ _ _ _) yesRun yesEndEmbedded
  have evaluatedEmbedded := embedded_before (tail_emit _) testRun testedEmbedded
  have addedEmbedded := embedded_before (tail_expression _ _ _) evalRun evaluatedEmbedded
  have markedEmbedded := embedded_before (tail_addNode _ _ _ _ _ _) addRun addedEmbedded
  have prepEndEmbedded := embedded_before (tail_emit _) markRun markedEmbedded
  have prepIncluded : ∀ node ∈ ControlContext.statement (path++[0]) (.branch condition yes no::tail) prep,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply includes node
    rw [ControlContext.statement]
    simp only [List.mem_cons, List.mem_append, member, true_or, or_true]
  have yesIncluded : ∀ node ∈ ControlContext.statement (path++[2]) tail yes,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply includes node
    rw [ControlContext.statement]
    simp only [List.mem_cons, List.mem_append, member, true_or, or_true]
  have noIncluded : ∀ node ∈ ControlContext.statement (path++[3]) tail no,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply includes node
    rw [ControlContext.statement]
    simp only [List.mem_cons, List.mem_append, member, or_true]
  have branchIncluded : (⟨path++[1], .branch condition yes no, tail⟩ : ControlContext.Node) ∈
      ControlContext.function ctx.fn := by
    apply includes
    rw [ControlContext.statement]
    simp
  have branchMember : branchNode ∈ added.nodes := by
    cases addRun
    exact List.mem_cons_self
  have branchTarget : Target image ctx.fn ⟨path++[1], .branch condition yes no, tail⟩
      (position before prepEnd) :=
    target_label (addedEmbedded.2 _ branchMember) rfl rfl rfl (embedded_mark markRun markedEmbedded)
  have prepResume : Resume image ctx.fn (.branch condition yes no::tail) (position before prepEnd) :=
    resume_target branchIncluded branchTarget
  have noResume : Resume image ctx.fn tail (position before noEnd) := by
    simpa only [position_mark finishRun, position_mark joinRun] using resume
  have joinLabelOffset := embedded_mark joinRun joinedEmbedded
  have joinPath := embedded_branch jumpRun jumpedEmbedded joinLabelOffset
  have yesResume := resume_path joinPath noResume
  have prepDone := prepIH prepRun prepEndEmbedded prepIncluded prepResume
  have yesDone := yesIH yesRun yesEndEmbedded yesIncluded yesResume
  have noDone := noIH noRun noEndEmbedded noIncluded noResume
  intro source member erased
  rw [ControlContext.statement] at member
  simp only [List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
  rcases member with root | prepared | branch | chosenYes | chosenNo
  · subst source
    obtain ⟨stmt, point, erased⟩ := erased
    cases point
    cases erased
  · exact prepDone source prepared erased
  · subst source
    obtain ⟨stmt, point, _⟩ := erased
    cases point
  · exact yesDone source chosenYes erased
  · exact noDone source chosenNo erased

#print axioms traverses_ite
end Validator.Lower.FragmentV1.Simulation.Statements.Fallthrough
