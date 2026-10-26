import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.FlowConditional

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

theorem flow_while {p : Program} {image : Image} {spec : SyntaxImage p image} {ctx : Context}
    (prep : Stmt) (condition : Expr) (annotation : LoopAnn) (bodyStmt : Stmt)
    (prepIH : FlowCorrect spec ctx prep) (bodyIH : FlowCorrect spec ctx bodyStmt) :
    FlowCorrect spec ctx (.while prep condition annotation bodyStmt) := by
  intro path tail exits source destinations name args location member recipeCall slice cover _target
  have expanded : S4Homes.recipeStatement ctx path exits (tail.headD .endFunction) (.while prep condition annotation bodyStmt) =
      headed ctx path (.statement (.while prep condition annotation bodyStmt)) exits (fun _ finish => do
        let headLabel ← freshLabel
        let testLabel ← freshLabel
        let nextLabel ← freshLabel
        let breakLabel ← freshLabel
        let bodyLabel ← freshLabel
        let innerExits := {exits with broken := breakLabel, continued := headLabel}
        mark headLabel
        addNode ctx (path++[0]) (.loopHead prep condition annotation bodyStmt) headLabel testLabel exits
        S4Homes.recipeStatement ctx (path++[1]) innerExits (.loopTest prep condition annotation bodyStmt) prep
        mark testLabel
        addNode ctx (path++[2]) (.loopTest prep condition annotation bodyStmt) testLabel bodyLabel innerExits
        recipeExpression ctx 0 condition
        emit (.compareBranch .x64 false 0 breakLabel)
        mark bodyLabel
        S4Homes.recipeStatement ctx (path++[3]) innerExits (.loopNext prep condition annotation bodyStmt) bodyStmt
        mark nextLabel
        addNode ctx (path++[4]) (.loopNext prep condition annotation bodyStmt) nextLabel breakLabel innerExits
        emit (.branch false headLabel)
        mark breakLabel
        addNode ctx (path++[5]) (.loopBreak annotation) breakLabel breakLabel exits
        mark finish) := by rw [S4Homes.recipeStatement.eq_def]; rfl
  obtain ⟨start, finish, body, bodyStart, bodyEnd, _, _⟩ :=
    (slice.castAction expanded).header ctx path (.statement (.while prep condition annotation bodyStmt)) exits _ (by intro _ _; flow_tail)
  obtain ⟨headLabel, s1, _, _⟩ := body.freshBind
  obtain ⟨testLabel, s2, _, _⟩ := s1.freshBind
  obtain ⟨nextLabel, s3, _, _⟩ := s2.freshBind
  obtain ⟨breakLabel, s4, _, _⟩ := s3.freshBind
  obtain ⟨bodyLabel, s5, _, _⟩ := s4.freshBind
  let innerExits := {exits with broken := breakLabel, continued := headLabel}
  obtain ⟨markHead, r1, _, _, _⟩ := s5.split (by intro _; flow_tail)
  obtain ⟨nodeHead, r2, _, _, _⟩ := r1.split (by intro _; flow_tail)
  obtain ⟨prepSlice, r3, _, adjacent3, _⟩ := r2.split (by intro _; flow_tail)
  obtain ⟨markTest, r4, start4, _, _⟩ := r3.split (by intro _; flow_tail)
  obtain ⟨nodeTest, r5, _, _, _⟩ := r4.split (by intro _; flow_tail)
  obtain ⟨tested, r6, _, _, _⟩ := r5.split (by intro _; flow_tail)
  obtain ⟨branched, r7, _, _, _⟩ := r6.split (by intro _; flow_tail)
  obtain ⟨markBody, r8, _, _, _⟩ := r7.split (by intro _; flow_tail)
  obtain ⟨bodySlice, r9, _, adjacent9, _⟩ := r8.split (by intro _; flow_tail)
  obtain ⟨markNext, r10, start10, _, _⟩ := r9.split (by intro _; flow_tail)
  obtain ⟨nodeNext, r11, _, _, _⟩ := r10.split (by intro _; flow_tail)
  have testMark := markTest.mark testLabel
  have testNode := nodeTest.addNode ctx (path++[2]) (.loopTest prep condition annotation bodyStmt) testLabel bodyLabel innerExits
  have nextMark := markNext.mark nextLabel
  have nextNode := nodeNext.addNode ctx (path++[4]) (.loopNext prep condition annotation bodyStmt) nextLabel breakLabel innerExits
  have prepTarget : FlowTarget p image ctx.fn (.loopTest prep condition annotation bodyStmt :: tail) prepSlice.finish := by
    have sourceMember : (⟨path++[2], .loopTest prep condition annotation bodyStmt, tail⟩ : ControlContext.Node) ∈ ControlContext.function ctx.fn :=
      cover _ (by simp [ControlContext.statement])
    have atTest := FlowTarget.label ctx.fn ⟨path++[2], .loopTest prep condition annotation bodyStmt, tail⟩ sourceMember _ testNode.1
      rfl rfl rfl markTest.start testMark.1
    have position : markTest.start = prepSlice.finish := start4.trans adjacent3.symm
    simpa only [nodeTasks, position] using atTest
  have bodyTarget : FlowTarget p image ctx.fn (.loopNext prep condition annotation bodyStmt :: tail) bodySlice.finish := by
    have sourceMember : (⟨path++[4], .loopNext prep condition annotation bodyStmt, tail⟩ : ControlContext.Node) ∈ ControlContext.function ctx.fn :=
      cover _ (by simp [ControlContext.statement])
    have atNext := FlowTarget.label ctx.fn ⟨path++[4], .loopNext prep condition annotation bodyStmt, tail⟩ sourceMember _ nextNode.1
      rfl rfl rfl markNext.start nextMark.1
    have position : markNext.start = bodySlice.finish := start10.trans adjacent9.symm
    simpa only [nodeTasks, position] using atNext
  have prepCover : ∀ node ∈ ControlContext.statement (path++[1]) (.loopTest prep condition annotation bodyStmt :: tail) prep,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply cover node
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false]
    exact Or.inr (Or.inl (Or.inl (Or.inl (Or.inr member))))
  have bodyCover : ∀ node ∈ ControlContext.statement (path++[3]) (.loopNext prep condition annotation bodyStmt :: tail) bodyStmt,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply cover node
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false]
    exact Or.inr (Or.inl (Or.inr member))
  simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false] at member
  rcases member with rfl | (((rfl | inPrep) | rfl) | inBody) | (rfl | rfl)
  · cases recipeCall
  · cases recipeCall
  · exact prepIH _ _ innerExits source destinations name args location inPrep recipeCall prepSlice prepCover prepTarget
  · cases recipeCall
  · exact bodyIH _ _ innerExits source destinations name args location inBody recipeCall bodySlice bodyCover bodyTarget
  · cases recipeCall
  · cases recipeCall

theorem flow_statement (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (spec : SyntaxImage p image) (ir : Config) (ctx : Context)
    (context : CallRows.ContextAt p image ir ctx) (stmt : Stmt) : FlowCorrect spec ctx stmt := by
  induction stmt with
  | seq first second firstIH secondIH => exact flow_seq first second firstIH secondIH
  | ite prep condition yes no prepIH yesIH noIH => exact flow_ite prep condition yes no prepIH yesIH noIH
  | «while» prep condition annotation body prepIH bodyIH => exact flow_while prep condition annotation body prepIH bodyIH
  | call destinations name args location => exact flow_call p candidate image static spec ir ctx context destinations name args location
  | skip | assign | guard | fact | invariant | checkAccess | loadLane | storeLane |
      load | store | ret | breakLoop | continueLoop =>
    all_goals
      intro path tail exits source destinations name args location member recipeCall
      simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
      subst source
      cases recipeCall

#print axioms flow_while
#print axioms flow_statement

end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
