import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.ContinuationBuild

/-!
[observed] Syntax port of `S4Homes/R3/Data/ConditionalContinuation.lean` to the atomic recipe builder.

[inferred] Conditional continuations follow the actual join branch after
the yes arm and consecutive labels after the no arm. Preparations resume at
the branch-test node with their full source tail.
-- @ref LLP 0002.003#34-producers — derive conditional join paths from the structural recipe.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (bind_ok mapM_source relative_target source_root_mem)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def StatementResumes (stream : Stream image) (ctx : Context) (stmt : Stmt) : Prop :=
  ∀ {path tail exits continuation input output},
    (S4Homes.recipeStatement ctx path exits continuation stmt).run input = .ok ((), output) →
    Embedded stream output →
    (∀ source ∈ ControlContext.statement path tail stmt, source ∈ ControlContext.function ctx.fn) →
    TargetAt stream ctx.fn tail (labelAt (input.fresh+1)) →
    ∀ source ∈ ControlContext.statement path tail stmt, ∀ part,
      source.source = .statement part → DataStatement part → Resumption stream ctx.fn source

theorem conditional_resumptions {stream : Stream image} {ctx : Context}
    {prep : Stmt} {condition : Expr} {yes no : Stmt}
    (prepIH : StatementResumes stream ctx prep) (yesIH : StatementResumes stream ctx yes)
    (noIH : StatementResumes stream ctx no) : StatementResumes stream ctx (.ite prep condition yes no) := by
  intro path tail exits continuation input output run embedded includes target
  obtain ⟨core, coreRun, outputEq⟩ := statement_end run
  have coreEmbedded : Embedded stream core := embedded.before (tail_emit (.label (labelAt (input.fresh+1))))
    (by rw [outputEq]; rfl)
  let branchLabel := labelAt (input.fresh+2)
  let noLabel := labelAt (input.fresh+3)
  let joinLabel := labelAt (input.fresh+4)
  let seeded := {prefixState ctx path exits (.ite prep condition yes no) input with fresh := input.fresh+5}
  change (do
    S4Homes.recipeStatement ctx (path++[0]) exits (.branch condition yes no) prep
    mark branchLabel
    addNode ctx (path++[1]) (.branch condition yes no) branchLabel noLabel exits
    recipeExpression ctx 0 condition
    emit (.compareBranch .x64 false 0 noLabel)
    S4Homes.recipeStatement ctx (path++[2]) exits continuation yes
    emit (.branch false joinLabel)
    mark noLabel
    S4Homes.recipeStatement ctx (path++[3]) exits continuation no
    mark joinLabel).run seeded = .ok ((), core) at coreRun
  rw [StateT.run_bind] at coreRun
  obtain ⟨pair, prepRun, afterPrep⟩ := (bind_ok _ _ _).mp coreRun
  rcases pair with ⟨unitResult, prepEnd⟩
  cases unitResult
  let branchNode : SymbolicNode := ⟨ctx.fn.name, path++[1], .branch condition yes no,
    branchLabel, noLabel, exits.returned, exits.broken, exits.continued⟩
  let tested := {prepEnd with items := .label branchLabel :: prepEnd.items, nodes := branchNode :: prepEnd.nodes}
  change (do
    recipeExpression ctx 0 condition
    emit (.compareBranch .x64 false 0 noLabel)
    S4Homes.recipeStatement ctx (path++[2]) exits continuation yes
    emit (.branch false joinLabel)
    mark noLabel
    S4Homes.recipeStatement ctx (path++[3]) exits continuation no
    mark joinLabel).run tested = .ok ((), core) at afterPrep
  rw [StateT.run_bind] at afterPrep
  obtain ⟨pair, exprRun, afterExpr⟩ := (bind_ok _ _ _).mp afterPrep
  rcases pair with ⟨unitResult, exprEnd⟩
  cases unitResult
  let yesInput := {exprEnd with items := .compareBranch .x64 false 0 noLabel :: exprEnd.items}
  change (do
    S4Homes.recipeStatement ctx (path++[2]) exits continuation yes
    emit (.branch false joinLabel)
    mark noLabel
    S4Homes.recipeStatement ctx (path++[3]) exits continuation no
    mark joinLabel).run yesInput = .ok ((), core) at afterExpr
  rw [StateT.run_bind] at afterExpr
  obtain ⟨pair, yesRun, afterYes⟩ := (bind_ok _ _ _).mp afterExpr
  rcases pair with ⟨unitResult, yesEnd⟩
  cases unitResult
  let noInput := {yesEnd with items := .label noLabel :: .branch false joinLabel :: yesEnd.items}
  change (do S4Homes.recipeStatement ctx (path++[3]) exits continuation no; mark joinLabel).run noInput =
    .ok ((), core) at afterYes
  rw [StateT.run_bind] at afterYes
  obtain ⟨pair, noRun, finalMark⟩ := (bind_ok _ _ _).mp afterYes
  rcases pair with ⟨unitResult, noEnd⟩
  cases unitResult
  have coreEq : core = {noEnd with items := .label joinLabel :: noEnd.items} :=
    (congrArg Prod.snd (Except.ok.inj finalMark)).symm
  have noEndEmbedded := coreEmbedded.before (tail_emit (.label joinLabel)) finalMark
  have noInputEmbedded := noEndEmbedded.before (tail_statement ctx (path++[3]) exits continuation no) noRun
  have yesEndEmbedded : Embedded stream yesEnd := noInputEmbedded.before
    (tail_bind _ _ (tail_emit (.branch false joinLabel)) (fun _ => tail_emit (.label noLabel))) (by rfl)
  have yesInputEmbedded := yesEndEmbedded.before (tail_statement ctx (path++[2]) exits continuation yes) yesRun
  have exprEndEmbedded : Embedded stream exprEnd := yesInputEmbedded.before (tail_emit (.compareBranch .x64 false 0 noLabel)) (by rfl)
  have testedEmbedded := exprEndEmbedded.before (tail_expression ctx 0 condition) exprRun
  have prepEndEmbedded : Embedded stream prepEnd := testedEmbedded.before
    (tail_bind _ _ (tail_emit (.label branchLabel)) (fun _ => tail_addNode ctx (path++[1]) (.branch condition yes no) branchLabel noLabel exits)) (by rfl)
  have prepIncludes : ∀ source ∈ ControlContext.statement (path++[0]) (.branch condition yes no::tail) prep,
      source ∈ ControlContext.function ctx.fn := by
    intro source member
    apply includes source
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, member, true_or, or_true]
  have yesIncludes : ∀ source ∈ ControlContext.statement (path++[2]) tail yes,
      source ∈ ControlContext.function ctx.fn := by
    intro source member
    apply includes source
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, member, true_or, or_true]
  have noIncludes : ∀ source ∈ ControlContext.statement (path++[3]) tail no,
      source ∈ ControlContext.function ctx.fn := by
    intro source member
    apply includes source
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, member, or_true]
  have branchSource : (⟨path++[1], .branch condition yes no, tail⟩ : ControlContext.Node) ∈ ControlContext.function ctx.fn :=
    includes _ (by simp [ControlContext.statement])
  have branchTarget : TargetAt stream ctx.fn (.branch condition yes no::tail) branchLabel :=
    TargetAt.direct ⟨path++[1], .branch condition yes no, tail⟩ branchSource branchNode
      (testedEmbedded.nodes _ (by simp [tested])) rfl rfl rfl rfl _ rfl
      (testedEmbedded.marked branchLabel (by simp [tested]))
  obtain ⟨prepCore, _, prepEq⟩ := statement_end prepRun
  have prepSame : stream.labels.get? (labelAt (seeded.fresh+1)) = stream.labels.get? branchLabel := by
    apply Embedded.next (input := prepEnd) testedEmbedded _ _ prepCore.items (by rw [prepEq])
    exact ⟨[], by simp [tested, List.reverse_cons]⟩
  have prepTarget := TargetAt.same prepSame branchTarget
  have joinSame : stream.labels.get? joinLabel = stream.labels.get? (labelAt (input.fresh+1)) := by
    apply embedded.consecutive joinLabel _ noEnd.items.reverse []
    simp [outputEq, coreEq, List.reverse_cons, List.append_assoc]
  have joinTarget := TargetAt.same joinSame target
  have noTarget := TargetAt.same (Embedded.end_then_mark noRun joinLabel coreEq coreEmbedded) joinTarget
  obtain ⟨yesCore, _, yesEq⟩ := statement_end yesRun
  let branched := {yesEnd with items := .branch false joinLabel :: yesEnd.items}
  have branchedEmbedded : Embedded stream branched := noInputEmbedded.before (tail_emit (.label noLabel)) (by rfl)
  have yesTarget := branchedEmbedded.jump_after_end (labelAt (yesInput.fresh+1)) joinLabel yesCore.items
    (by simp only [branched, yesEq]) joinTarget
  intro source member stmt point data
  simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
  rcases member with root | prepared | testedSource | chosenYes | chosenNo
  · subst source; cases point; cases data
  · exact prepIH prepRun prepEndEmbedded prepIncludes prepTarget source prepared stmt point data
  · subst source; cases point
  · exact yesIH yesRun yesEndEmbedded yesIncludes yesTarget source chosenYes stmt point data
  · exact noIH noRun noEndEmbedded noIncludes noTarget source chosenNo stmt point data

#print axioms conditional_resumptions
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
