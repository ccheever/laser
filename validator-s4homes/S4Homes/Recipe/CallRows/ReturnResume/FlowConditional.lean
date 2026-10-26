import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.FlowCorrect

/-!
[observed] Port of S3 return-resumption control proof over configured executable syntax.
-- @ref LLP 0002.003#118-s4-the-route — retain exact continuation routes after widening homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Encode (Item Label)
open Simulation.Frames (lookup_function registerCode)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
local macro "flow_tail" : tactic => `(tactic|
  repeat' first
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_statement _ _ _ _ _
    | exact tail_freshLabel
    | refine tail_bind _ _ ?_ (fun _ => ?_))

theorem flow_ite {p : Program} {image : Image} {spec : SyntaxImage p image} {ctx : Context}
    (prep : Stmt) (condition : Expr) (yes no : Stmt)
    (prepIH : FlowCorrect spec ctx prep) (yesIH : FlowCorrect spec ctx yes) (noIH : FlowCorrect spec ctx no) :
    FlowCorrect spec ctx (.ite prep condition yes no) := by
  intro path tail exits source destinations name args location member recipeCall slice cover target
  have expanded : S4Homes.recipeStatement ctx path exits (tail.headD .endFunction) (.ite prep condition yes no) =
      headed ctx path (.statement (.ite prep condition yes no)) exits (fun _ finish => do
        let branchLabel ← freshLabel
        let noLabel ← freshLabel
        let joinLabel ← freshLabel
        S4Homes.recipeStatement ctx (path++[0]) exits (.branch condition yes no) prep
        mark branchLabel
        addNode ctx (path++[1]) (.branch condition yes no) branchLabel noLabel exits
        recipeExpression ctx 0 condition
        emit (.compareBranch .x64 false 0 noLabel)
        S4Homes.recipeStatement ctx (path++[2]) exits (tail.headD .endFunction) yes
        emit (.branch false joinLabel)
        mark noLabel
        S4Homes.recipeStatement ctx (path++[3]) exits (tail.headD .endFunction) no
        mark joinLabel
        mark finish) := by rw [S4Homes.recipeStatement.eq_def]; rfl
  obtain ⟨start, finish, body, bodyStart, bodyEnd, _, _⟩ :=
    (slice.castAction expanded).header ctx path (.statement (.ite prep condition yes no)) exits _ (by intro _ _; flow_tail)
  obtain ⟨branchLabel, s1, _, end1⟩ := body.freshBind
  obtain ⟨noLabel, s2, _, end2⟩ := s1.freshBind
  obtain ⟨joinLabel, s3, _, end3⟩ := s2.freshBind
  obtain ⟨prepSlice, r1, _, adjacent1, final1⟩ := s3.split (by intro _; flow_tail)
  obtain ⟨markBranch, r2, start2, adjacent2, final2⟩ := r1.split (by intro _; flow_tail)
  obtain ⟨nodeBranch, r3, start3, adjacent3, final3⟩ := r2.split (by intro _; flow_tail)
  obtain ⟨tested, r4, _, _, final4⟩ := r3.split (by intro _; flow_tail)
  obtain ⟨branched, r5, _, _, final5⟩ := r4.split (by intro _; flow_tail)
  obtain ⟨yesSlice, r6, _, adjacent6, final6⟩ := r5.split (by intro _; flow_tail)
  obtain ⟨jump, r7, start7, _, final7⟩ := r6.split (by intro _; flow_tail)
  obtain ⟨markNo, r8, _, _, final8⟩ := r7.split (by intro _; flow_tail)
  obtain ⟨noSlice, r9, _, adjacent9, final9⟩ := r8.split (by intro _; flow_tail)
  obtain ⟨markJoin, markFinish, startJoin, adjacentJoin, finishJoin⟩ := r9.split (by intro _; flow_tail)
  have branchMark := markBranch.mark branchLabel
  have branchNode := nodeBranch.addNode ctx (path++[1]) (.branch condition yes no) branchLabel noLabel exits
  have joinMark := markJoin.mark joinLabel
  have finished := markFinish.mark finish
  have bodyEnd : body.finish = slice.finish := bodyEnd
  have joinEnd : markJoin.start = slice.finish := by omega
  have noEnd : noSlice.finish = slice.finish := by omega
  have jumpStart : jump.start = yesSlice.finish := start7.trans adjacent6.symm
  have branchAt := jump.branch joinLabel markJoin.start joinMark.1
  have joined : JumpRoute image yesSlice.finish slice.finish :=
    .step (by simpa only [jumpStart, joinEnd] using branchAt.1) (.refl _)
  have prepTarget : FlowTarget p image ctx.fn (.branch condition yes no :: tail) prepSlice.finish := by
    have sourceMember : (⟨path++[1], .branch condition yes no, tail⟩ : ControlContext.Node) ∈ ControlContext.function ctx.fn :=
      cover _ (by simp [ControlContext.statement])
    have atBranch := FlowTarget.label ctx.fn ⟨path++[1], .branch condition yes no, tail⟩ sourceMember _ branchNode.1
      rfl rfl rfl markBranch.start branchMark.1
    have position : markBranch.start = prepSlice.finish := start2.trans adjacent1.symm
    simpa only [nodeTasks, position] using atBranch
  have prepCover : ∀ node ∈ ControlContext.statement (path++[0]) (.branch condition yes no :: tail) prep,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply cover node
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false]
    exact Or.inr (Or.inl (Or.inl (Or.inl member)))
  have yesCover : ∀ node ∈ ControlContext.statement (path++[2]) tail yes,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply cover node
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false]
    exact Or.inr (Or.inl (Or.inr member))
  have noCover : ∀ node ∈ ControlContext.statement (path++[3]) tail no,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply cover node
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false]
    exact Or.inr (Or.inr member)
  simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false] at member
  rcases member with rfl | ((inPrep | rfl) | inYes) | inNo
  · cases recipeCall
  · exact prepIH _ _ exits source destinations name args location inPrep recipeCall prepSlice prepCover prepTarget
  · cases recipeCall
  · exact yesIH _ _ exits source destinations name args location inYes recipeCall yesSlice yesCover (target.prepend joined)
  · exact noIH _ _ exits source destinations name args location inNo recipeCall noSlice noCover (by simpa only [noEnd] using target)

#print axioms flow_ite

end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
